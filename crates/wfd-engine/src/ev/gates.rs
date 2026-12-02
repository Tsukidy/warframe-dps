//! Gate splitting (engine.md §7.4): a dynamic gate that feeds a nonlinear stage is evaluated once per combination of
//! such gates (≤ 4 binary gates, ≤ 16 resolutions) weighted by their probabilities; beyond 4 the rest are linearized
//! with the warning `ev.approx.gate_split_limit`. Owner: T15a.
//!
//! The gates are those L3 lists in `ResolvedAttack.gates` (`resolve::point::split_gates`, T13b's priority: the
//! conditions of the nonlinear rows first, then the element-only stack and target gates, then the element switches;
//! R-T13-2, R-T13b-2). L3 folds a switch gate at u_e itself but has no mean for a stack gate (08 E-8.15) or a target
//! predicate (08 E-8.9): this module gives each split gate its probability from the evaluator's state and
//! [`resolutions`] re-resolves the attack with `GateAssign::Fixed(mask)` per combination (01 E-1.14). An attack whose
//! gates were linearized (`GateSet.linearized`) or whose element switches were left off (`GateSet.elem_approx`, 01
//! `comp_approx`, treated as a linearized gate; R-T13b-2) is approximate: [`split`] warns `ev.approx.gate_split_limit`.
//! A resolution that still mixes element switches (`GateSet.elem_mixed` under `Fixed`, more switches than the split
//! limit) has a `compose` that does not compose to its outputs: a consumer that recomposes (per strike, per layer) must
//! resolve those states itself (R-T13b-2); the kernel reads only the composed outputs.

use smallvec::SmallVec;
use wfd_model::message::EngineKey;
use wfd_model::{AttackIdx, TargetPred};

use crate::compile::{CompiledScenario, CondKind};
use crate::ev::kernel::PointState;
use crate::ev::opt_kernel::{BuildPoint, Workspace};
use crate::resolve::{GateAssign, ResolvedAttack};
use crate::{Engine, EvalCtx};

/// One resolution of the split gates and its probability.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateCase {
    /// The resolution (`GateAssign::Mean` when the attack has no split gate).
    pub assign: GateAssign,
    /// Its probability Π_k (p_k or 1 − p_k) under independence (engine.md §7.4, 08 A-6).
    pub weight: f64,
}

/// The probability that condition `id` is on at the point (engine.md §7.4): a switch its on-probability
/// (`PointState.switch_on` of the build's condition, else u_e = on/period); a class (b) stack gate the mean-preserving
/// binary state `E[stacks]/m` (exact for a single stack, `P(active)`; the on state of a split gate is the full stack
/// count, `resolve::point` `gate_on_value`, so E[value] is kept for several stacks, Decision of T15a); a target
/// predicate its probability in the non-depleting views (08 §4.5: health thresholds 0 under `simulated`; presence
/// predicates from the live counts are evaluated by the kernel, here P(present) of the point's random part).
pub fn gate_prob(cs: &CompiledScenario, conditions: &[u16], id: u16, st: &PointState) -> f64 {
    let pos = conditions.iter().position(|c| *c == id);
    let Some(c) = cs.conditions.get(usize::from(id)) else {
        return 0.0;
    };
    match &c.kind {
        CondKind::Switch { on, period } => match pos {
            Some(p) if st.switch_on.get(p).is_some_and(|x| *x > 0.0) => st.switch_on[p],
            _ => {
                if *period > 0.0 {
                    (on / period).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            }
        },
        CondKind::Stacks(sc) => {
            let mean = pos
                .and_then(|p| st.cond_stacks.get(p))
                .copied()
                .unwrap_or(0.0);
            let m = sc.stacks.as_ref().map_or(1.0, |m| f64::from(m.max.max(1)));
            (mean / m).clamp(0.0, 1.0)
        }
        CondKind::Target(pred) => match pred {
            TargetPred::HealthBelow(x) => f64::from(u8::from(st.hp_frac < *x)),
            TargetPred::HasStatus(s) => {
                let i = s.index();
                if st.certain[i] > 0 || st.n_ext[i] > 0 {
                    1.0
                } else {
                    1.0 - st.z[i]
                }
            }
            TargetPred::Frozen => 0.0,
            TargetPred::Eximus => 1.0,
            _ => 1.0,
        },
    }
}

/// engine.md §7.4: the combinations of the split gates of `ra` (resolved under `GateAssign::Mean`, whose `gates` list
/// them) with their probabilities at the point; one `Mean` case without split gates. Warns
/// `ev.approx.gate_split_limit` when gates were linearized or element switches left off (R-T13b-2).
pub fn split(
    cs: &CompiledScenario,
    conditions: &[u16],
    ra: &ResolvedAttack,
    st: &PointState,
    ws: &mut Workspace,
) -> SmallVec<[GateCase; 16]> {
    let g = ra.gates;
    if g.linearized || g.elem_approx {
        ws.warn(EngineKey::GateSplitLimit.message());
    }
    let n = usize::from(g.len);
    let mut out: SmallVec<[GateCase; 16]> = SmallVec::new();
    if n == 0 {
        out.push(GateCase {
            assign: GateAssign::Mean,
            weight: 1.0,
        });
        return out;
    }
    let p: SmallVec<[f64; 4]> = g.ids[..n]
        .iter()
        .map(|id| gate_prob(cs, conditions, *id, st))
        .collect();
    for mask in 0u8..(1u8 << n) {
        let mut w = 1.0;
        for (k, pk) in p.iter().enumerate() {
            w *= if mask & (1 << k) != 0 { *pk } else { 1.0 - pk };
        }
        if w > 0.0 {
            out.push(GateCase {
                assign: GateAssign::Fixed(mask),
                weight: w,
            });
        }
    }
    out
}

/// The resolutions of attack `attack` of the build point `x` for the gate split at the point: `(ResolvedAttack,
/// weight)` per combination (engine.md §7.4; `Engine::resolve_point` per `GateAssign::Fixed(mask)`); the evaluator
/// takes `Σ weight·E[metric | resolution]`.
pub fn resolutions(
    engine: &Engine,
    cx: &EvalCtx,
    x: &BuildPoint,
    attack: AttackIdx,
    st: &PointState,
    ws: &mut Workspace,
) -> SmallVec<[(ResolvedAttack, f64); 16]> {
    let mean = engine.resolve_point(cx.cs, x, attack, GateAssign::Mean);
    let cases = split(cx.cs, cx.conditions, &mean, st, ws);
    let mut out: SmallVec<[(ResolvedAttack, f64); 16]> = SmallVec::new();
    for c in cases {
        let ra = match c.assign {
            GateAssign::Mean => mean,
            a => engine.resolve_point(cx.cs, x, attack, a),
        };
        out.push((ra, c.weight));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::{CompiledCondition, StackCond};
    use crate::ev::kernel::fresh_point;
    use crate::resolve::GateSet;

    fn cond(kind: CondKind) -> CompiledCondition {
        CompiledCondition {
            source: crate::stats::EffectRef {
                item: wfd_model::ItemId(0),
                effect: 0,
            },
            key: wfd_model::EffectKey::new("test#c"),
            class: wfd_model::ClassSet::C,
            kind,
        }
    }

    #[test]
    fn a_split_covers_every_combination_with_probability_one() {
        let f = crate::ev::kernel::tests::Fixture::braton();
        let mut cs = f.cs.clone();
        cs.conditions = vec![
            cond(CondKind::Switch {
                on: 3.0,
                period: 12.0,
            }),
            cond(CondKind::Stacks(Box::new(StackCond {
                gain: wfd_model::Cond::Always,
                active: wfd_model::Cond::Always,
                stacks: None,
            }))),
        ];
        let mut ra = f.ra;
        ra.gates = GateSet {
            ids: [0, 1, 0, 0],
            len: 2,
            ..GateSet::default()
        };
        let mut st = fresh_point();
        st.cond_stacks[1] = 0.4;
        let mut ws = Workspace::new();
        let cases = split(&cs, &[0, 1], &ra, &st, &mut ws);
        assert_eq!(cases.len(), 4);
        let total: f64 = cases.iter().map(|c| c.weight).sum();
        assert!((total - 1.0).abs() < 1e-15);
        // Switch u_e = 0.25, single stack P(active) = 0.4: mask 0b11 has 0.1.
        let both = cases
            .iter()
            .find(|c| c.assign == GateAssign::Fixed(3))
            .expect("mask 3");
        assert!((both.weight - 0.1).abs() < 1e-15);
        assert!(ws.warnings().is_empty());
        ra.gates.linearized = true;
        let _ = split(&cs, &[0, 1], &ra, &st, &mut ws);
        assert_eq!(ws.warnings().len(), 1, "ev.approx.gate_split_limit");
    }

    #[test]
    fn no_gate_is_one_mean_resolution() {
        let f = crate::ev::kernel::tests::Fixture::braton();
        let mut ws = Workspace::new();
        let cases = split(&f.cs, &[], &f.ra, &fresh_point(), &mut ws);
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].assign, GateAssign::Mean);
        let engine = Engine::new(f.gd.bundle());
        let cx = f.cx();
        let r = resolutions(
            &engine,
            &cx,
            &f.cb.point(),
            f.ra.attack,
            &fresh_point(),
            &mut ws,
        );
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, f.ra);
    }
}
