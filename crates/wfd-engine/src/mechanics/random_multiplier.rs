//! The `random_multiplier` mechanic kind: 04 §3.2 (Devouring Attrition: a chance of a multiplier on tier-0
//! instances; "50 % chance to deal +2000 % damage on non-critical hits", a G member, `W:Phenmor`). MC draws a Bernoulli
//! of the chance on the instances of the tiers of `on` and multiplies the instance's G (`McSink.g_mult`: the
//! simulator applies it to the instance's weapon side and its own procs' seeds; the later mechanics apply it to the
//! derived hits and procs that read the instance's H_w or seed, `crate::mechanics` module doc); EV gives the tier factor
//! `g(k) = 1 + p·(factor − 1)` of 02 E-2.19, which the kernel folds into `E[c·g(k)]` (never E[c]·E[g], TV-02-19,
//! TV-04-38). Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, TierCond, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass, bernoulli, draw_id, is_weapon_hit, with_dup,
};
use crate::EvalCtx;
use crate::instance::TierOutcome;
use crate::resolve::ResolvedAttack;

/// The `random_multiplier` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RandomMultiplier;

/// Whether tier `k` satisfies the tier condition of 04 (`crit_tier_eq`, `crit_tier_at_least`).
pub fn tier_matches(on: TierCond, k: u32) -> bool {
    match on {
        TierCond::CritTierEq(t) => k == u32::from(t),
        TierCond::CritTierAtLeast(t) => k >= u32::from(t),
    }
}

impl MechanicEv for RandomMultiplier {
    /// Nothing beyond the tier factor ([`MechanicEv::ev_tier_factor`]).
    fn ev_instance(
        &self,
        _cx: &EvalCtx,
        _inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &PointState,
        _out: &InstanceOutcome,
        _view: View,
        _acc: &mut EvAcc,
    ) {
    }

    /// No procs.
    fn ev_procs(
        &self,
        _cx: &EvalCtx,
        _inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &PointState,
        _out: &InstanceOutcome,
        _procs: &mut ProcMass,
    ) {
    }

    /// 02 E-2.19 / 04 §3.2: `g(k) = 1 + p·(factor − 1)` on the tiers of `on`, 1 on the others (TV-04-38:
    /// `E[c·DA] = 0.7 × (1 + 0.5 × 20) + 0.3 × 2.0 = 8.3`).
    fn ev_tier_factor(&self, _cx: &EvalCtx, inst: &MechInst, _ra: &ResolvedAttack, k: u32) -> f64 {
        let Mechanic::RandomMultiplier(p) = &inst.mechanic else {
            return 1.0;
        };
        if tier_matches(p.on, k) {
            1.0 + inst.magnitude.clamp(0.0, 1.0) * (p.factor - 1.0)
        } else {
            1.0
        }
    }
}

impl MechanicMc for RandomMultiplier {
    /// 04 §3.2: on an instance of a matching rolled tier, Bernoulli(p) with `"eff/<effect key>"` (a Melee Duplicate
    /// copy: `"dup/eff/<effect key>"`) at the instance's anchor; on success the instance's G is multiplied by `factor` (`sink.g_mult`).
    fn mc_instance(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &mut McState,
        _ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Mechanic::RandomMultiplier(p) = &inst.mechanic else {
            return;
        };
        let TierOutcome::Rolled { k, .. } = out.tier else {
            return;
        };
        if !is_weapon_hit(out.inst.kind) || !tier_matches(p.on, k) {
            return;
        }
        let id = draw_id(inst, out, 0, &eff_id(inst));
        if bernoulli(rng, id, inst.magnitude) {
            sink.g_mult *= p.factor;
        }
    }

    /// `"eff/<effect key>"` (08 E-8.16: a conditional effect's trigger draw), then its `"dup/"` form (`with_dup`).
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        with_dup(SmallVec::from_iter([eff_id(inst).into()]))
    }
}

fn eff_id(inst: &MechInst) -> String {
    format!("eff/{}", inst.key.as_str())
}

impl MechanicImpl for RandomMultiplier {}
