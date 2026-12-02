//! The `proc_after_ticks` mechanic kind: 04 §6.5 (Primary Debilitate; draws `deb`, `deb_type`, `deb_comp`, 02
//! E-2.17b). When the instance delivers a proc of a combined status s of `combined` whose live stacks before it reach
//! `stacks_at_least` (CD-04), a Bernoulli of p_deb adds one proc of a component of s: the qualifying type uniform among
//! the qualifying ones, then the component uniform; at most once per instance. Its proc comes from a 0-damage extra
//! hit: seed `S_i·(1 + F_i)` (the inducing instance's E-3.4 seed with c_k and Part_dot, faction a third time), X_p of
//! its own type, no "+1" (03 §9.8; Decision, UNVERIFIED, OQ-313; TV-03-40). Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, ProcAfterTicksParams, StatusType, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, NewProc, PointState, ProcMass, add_mass, bernoulli, carried, deliverable, draw_id,
    expected_procs, is_weapon_hit, p_at_least, proc_apply, snapshot_for, uniform_index, with_dup,
};
use crate::EvalCtx;
use crate::ev::kernel::DotReg;
use crate::instance::TierOutcome;
use crate::mechanics::proc_on_event::components;
use crate::resolve::ResolvedAttack;
use crate::status::distinct::stacks;

/// The `proc_after_ticks` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcAfterTicks;

/// The id strings, in [`MechanicMc::mechanic_ids`] order.
const NAMES: [&str; 3] = ["deb", "deb_type", "deb_comp"];

fn params(inst: &MechInst) -> Option<&ProcAfterTicksParams> {
    match &inst.mechanic {
        Mechanic::ProcAfterTicks(p) => Some(p),
        _ => None,
    }
}

/// The added proc (03 §9.8): seed `S_i·(1 + F_i)` with S_i = seed·c·g (g the instance's `McSink.g_mult` in MC, 1 in
/// EV), no "+1", at time `t`.
fn added(ra: &ResolvedAttack, out: &InstanceOutcome, c: f64, g: f64, t: f64) -> NewProc {
    NewProc {
        plus_one: false,
        ..NewProc::ordinary(out.seed * c * g * (1.0 + ra.faction), c, t)
    }
}

/// EV of 02 E-2.17b: per qualifying type s the probability that the instance carries s (`A_s`) and that n_s ≥ the
/// threshold before it; with several qualifying types the subsets are enumerated with the types taken as independent
/// (the target-state probabilities of 00 §4.2; the carried-type probabilities of one instance are treated the same
/// way, an approximation of the multinomial enumeration of E-2.17b that is exact for one qualifying type), and a
/// success picks each member of the subset with 1/|Q|; each pick adds 1/2 proc of each component.
fn ev_added(
    p: &ProcAfterTicksParams,
    st: &PointState,
    out: &InstanceOutcome,
) -> SmallVec<[(StatusType, f64); 6]> {
    let (_, pres) = expected_procs(out);
    let q: SmallVec<[(StatusType, f64); 6]> = StatusType::ALL
        .iter()
        .copied()
        .filter(|s| p.combined.has(*s))
        .map(|s| (s, pres[s.index()] * p_at_least(st, s, p.stacks_at_least)))
        .filter(|(_, x)| *x > 0.0)
        .collect();
    let n = q.len();
    let mut pick = [0.0; 6];
    for mask in 1u32..(1u32 << n) {
        let mut prob = 1.0;
        for (i, (_, x)) in q.iter().enumerate() {
            prob *= if mask & (1 << i) != 0 { *x } else { 1.0 - x };
        }
        let size = mask.count_ones() as f64;
        for (i, slot) in pick.iter_mut().enumerate().take(n) {
            if mask & (1 << i) != 0 {
                *slot += prob / size;
            }
        }
    }
    q.iter()
        .enumerate()
        .map(|(i, (s, _))| (*s, pick[i]))
        .collect()
}

impl MechanicEv for ProcAfterTicks {
    /// The DoTs of the added components: weight `p_deb·P(pick s)/2` each, seed `S_i·(1 + F_i)` with E[c], no "+1".
    fn ev_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        _view: View,
        acc: &mut EvAcc,
    ) {
        let Some(p) = params(inst) else { return };
        if !is_weapon_hit(out.inst.kind) {
            return;
        }
        let deb = inst.magnitude.clamp(0.0, 1.0);
        for (s, pick) in ev_added(p, st, out) {
            let Some(comp) = components(s) else { continue };
            for t in comp {
                if cx.cs.enemy.immune.has(t) || !crate::status::dot::is_damaging(t) {
                    continue;
                }
                acc.dots.push(DotReg {
                    status: t,
                    weight: deb * pick / 2.0,
                    snap: snapshot_for(cx, ra, out, t, added(ra, out, out.mean_c(), 1.0, st.t)),
                });
            }
        }
    }

    /// 02 E-2.17b EV: `E[added procs of each component of s] = p_deb·P(n_s ≥ 10)·A_s/2` (one qualifying type).
    fn ev_procs(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        _ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    ) {
        let Some(p) = params(inst) else { return };
        if !is_weapon_hit(out.inst.kind) {
            return;
        }
        let deb = inst.magnitude.clamp(0.0, 1.0);
        for (s, pick) in ev_added(p, st, out) {
            let Some(comp) = components(s) else { continue };
            for t in comp {
                if !cx.cs.enemy.immune.has(t) {
                    let x = deb * pick / 2.0;
                    add_mass(procs, t, x, x);
                }
            }
        }
    }
}

impl MechanicMc for ProcAfterTicks {
    /// 02 E-2.17b: Q_i, then `"deb"` Bernoulli(p_deb), `"deb_type"` uniform in Q_i, `"deb_comp"` uniform over the two
    /// components; one proc of the component (dropped at application if immune).
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &mut McState,
        ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Some(p) = params(inst) else { return };
        let TierOutcome::Rolled { c, .. } = out.tier else {
            return;
        };
        if !is_weapon_hit(out.inst.kind) {
            return;
        }
        let q: SmallVec<[StatusType; 6]> = StatusType::ALL
            .iter()
            .copied()
            .filter(|s| {
                p.combined.has(*s)
                    && carried(out, sink, *s) > 0
                    && deliverable(cx, st, *s)
                    && stacks(st, *s) >= p.stacks_at_least
            })
            .collect();
        if q.is_empty() || !bernoulli(rng, draw_id(inst, out, 0, NAMES[0]), inst.magnitude) {
            return;
        }
        let s = q[uniform_index(rng, draw_id(inst, out, 1, NAMES[1]), q.len())];
        let Some(comp) = components(s) else { return };
        let t = comp[uniform_index(rng, draw_id(inst, out, 2, NAMES[2]), 2)];
        let snap = snapshot_for(cx, ra, out, t, added(ra, out, c, sink.g_mult, ev.t));
        sink.procs
            .push(proc_apply(cx, ra, out, t, 1, Some(snap), 0.0));
    }

    /// The fixed ids of 02 E-2.17b: `"deb"`, `"deb_type"`, `"deb_comp"`, then their `"dup/"` forms (`with_dup`).
    fn mechanic_ids(&self, _inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        with_dup(NAMES.iter().map(|n| (*n).into()).collect())
    }
}

impl MechanicImpl for ProcAfterTicks {}
