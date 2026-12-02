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
use wfd_model::{AttackIdx, N_ST, StatusType, TargetPred};

use crate::compile::{CompiledScenario, CondKind};
use crate::ev::distinct::{Siblings, distinct_law, group_presence};
use crate::ev::kernel::EvState;
use crate::ev::opt_kernel::{BuildPoint, Workspace};
use crate::resolve::{GateAssign, ResolvedAttack};
use crate::spec_constants::COLD_FREEZE_STACKS;
use crate::{Engine, EvalCtx};

/// One resolution of the split gates and its probability.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateCase {
    /// The resolution (`GateAssign::Mean` when the attack has no split gate).
    pub assign: GateAssign,
    /// Its probability Π_k (p_k or 1 − p_k) under independence (engine.md §7.4, 08 A-6).
    pub weight: f64,
}

/// The probability that condition `id` is on at the state `es` (engine.md §7.4), from the same state laws the kernel
/// reads (`ev::kernel` `var_mean`):
///
/// - a switch: its on-probability `PointState.switch_on` of the build's condition (u_e when free, 1 or 0 in a branch
///   of 08 E-8.9 step 4c, an explicit 0 included), else u_e = on/period;
/// - a class (b) stack gate: the binary form of 01 E-1.14 (`binary`, adopted on R-T15a-6): on at its full count m_e
///   with probability `E[stacks]/m` (exact for a single stack, `P(active)`; the on state of a split gate is the full
///   stack count, `resolve::point` `gate_on_value`, so E[value] is kept for several stacks; 08 gap class G-25: the
///   position probability of a combining primary is understated, no `comp_approx`);
/// - a target predicate in the non-depleting views (08 §4.5): `HasStatus(s)` P(present_s) (the Heat episode for
///   HEA), `StatusCountAtLeast(k)` and `DistinctBelow(k)` from the law of the distinct count n (E-8.10, external
///   stacks counted, KND and LIF one group), `Frozen` P(n_COL = 10) on a freezable target (cap ≥ 10, no
///   `no_freeze`, no overguard; A-8), `HealthBelow(x)` 1{HP/HP_max < x}, `Eximus` the scenario's switch; `Marked`,
///   `Incapacitated` and `Debuffed` are not simulated and are true (domain-model.md §12.2: their uptime, when a
///   nonlinear use reads it, is a switch condition of its own; the simulator does the same, `mc::sim::target_pred`).
pub fn gate_prob(cs: &CompiledScenario, conditions: &[u16], id: u16, es: &EvState) -> f64 {
    let st = &es.point;
    let pos = conditions.iter().position(|c| *c == id);
    let Some(c) = cs.conditions.get(usize::from(id)) else {
        return 0.0;
    };
    match &c.kind {
        CondKind::Switch { on, period } => match pos.and_then(|p| st.switch_on.get(p)) {
            Some(x) => x.clamp(0.0, 1.0),
            None => {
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
        CondKind::Target(pred) => {
            let law = || {
                let mut p = [0.0; N_ST];
                let mut ext = [false; N_ST];
                for s in StatusType::ALL {
                    p[s.index()] = es.presence(*s);
                    ext[s.index()] = es.live[s.index()].n_ext >= 1;
                }
                distinct_law(&group_presence(&p), &Siblings::default(), &ext)
            };
            match pred {
                TargetPred::HealthBelow(x) => f64::from(u8::from(st.hp_frac < *x)),
                TargetPred::HasStatus(s) => es.presence(*s),
                TargetPred::StatusCountAtLeast(k) => law()
                    .iter()
                    .enumerate()
                    .filter(|(n, _)| *n >= usize::from(*k))
                    .map(|(_, p)| *p)
                    .sum(),
                TargetPred::DistinctBelow(k) => law()
                    .iter()
                    .enumerate()
                    .filter(|(n, _)| *n < usize::from(*k))
                    .map(|(_, p)| *p)
                    .sum(),
                TargetPred::Frozen => {
                    let col = &es.live[StatusType::COL.index()];
                    let freezable = !st.og_present
                        && !cs.enemy.flags.contains(wfd_model::EnemyFlags::NO_FREEZE)
                        && col.cap != crate::status::CAP_UNBOUNDED
                        && col.cap >= COLD_FREEZE_STACKS;
                    if freezable {
                        col.pmf(u32::from(COLD_FREEZE_STACKS))
                    } else {
                        0.0
                    }
                }
                TargetPred::Eximus => f64::from(u8::from(cs.eximus)),
                TargetPred::Marked | TargetPred::Incapacitated | TargetPred::Debuffed(_) => 1.0,
            }
        }
    }
}

/// engine.md §7.4: the combinations of the split gates of `ra` (resolved under `GateAssign::Mean`, whose `gates` list
/// them) with their probabilities at the point; one `Mean` case without split gates. Warns
/// `ev.approx.gate_split_limit` when gates were linearized or element switches left off (R-T13b-2).
pub fn split(
    cs: &CompiledScenario,
    conditions: &[u16],
    ra: &ResolvedAttack,
    st: &EvState,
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
    st: &EvState,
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
        let mut st = EvState::fresh(&f.ra, wfd_model::View::Health);
        st.point.cond_stacks[1] = 0.4;
        st.point.switch_on[0] = 0.25;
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
        let fresh = EvState::fresh(&f.ra, wfd_model::View::Health);
        let cases = split(&f.cs, &[], &f.ra, &fresh, &mut ws);
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].assign, GateAssign::Mean);
        let engine = Engine::new(f.gd.bundle());
        let cx = f.cx();
        let r = resolutions(&engine, &cx, &f.cb.point(), f.ra.attack, &fresh, &mut ws);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, f.ra);
    }
}
