//! The `repeat_hit` mechanic kind: 04 E-4.15 and 08 E-8.12 (Melee Duplicate on tier-1 crits; ids `dup/<name>`). On a
//! parent melee instance whose tier satisfies `on`, a chance p_dup creates the copy, which E-8.18 processes "as the
//! next instance" with its own crit and status rolls (the `"dup/…"` ids of 02 4.8) and its own CO count: the mechanic
//! emits it as a [`DerivedHit`] of kind `Duplicate` carrying the parent's weapon side at crit factor 1 (instance.rs
//! module doc). Bug path (04 E-4.15, OQ-419): with Toxic Lash or Xata's Whisper active the trigger creates no copy but
//! one more extra hit of the ability in the earlier slot, the same XH (the parent's tier-1 H_w) and the same status
//! rule. No recursion: a copy triggers nothing. Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, TierCond, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, NewProc, PointState, ProcMass, add_mass, bernoulli, expected_procs,
    floor_bernoulli, id_at, is_weapon_hit, proc_apply, snapshot_for,
};
use crate::EvalCtx;
use crate::ev::kernel::DotReg;
use crate::instance::{DerivedHit, InstanceKind, TierOutcome};
use crate::mechanics::extra_hit::first_active;
use crate::mechanics::random_multiplier::tier_matches;
use crate::outputs::SourceKind;
use crate::resolve::{ResolvedAttack, XhProc};
use crate::status::extra_hit::{ExtraHitOut, extra_hit};

/// The `repeat_hit` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RepeatHit;

/// The per-instance draws of 02 4.8 that the copy repeats under the `"dup/"` prefix (08 E-8.16, E-8.17).
pub const COPY_DRAWS: [&str; 11] = [
    "crit_roll",
    "crit_vig",
    "sc_count",
    "sc_type",
    "cedo_type",
    "aug_type",
    "aug_ele",
    "ib",
    "welt",
    "hm",
    "st",
];

/// Index of `"dup/sc_count"` in [`RepeatHit`]'s ids (the bug path's Void roll).
const SC_COUNT_ID: usize = 3;

fn cond(inst: &MechInst) -> Option<TierCond> {
    match &inst.mechanic {
        Mechanic::RepeatHit(p) => Some(p.on),
        _ => None,
    }
}

/// The parent can trigger: a weapon hit of a melee weapon that is not itself a copy (no recursion, OQ-419).
fn eligible(ra: &ResolvedAttack, out: &InstanceOutcome) -> bool {
    ra.melee.is_some() && is_weapon_hit(out.inst.kind) && out.inst.kind != InstanceKind::Duplicate
}

/// P(tier satisfies `on`) and E[c | tier satisfies `on`] of the instance.
fn match_terms(out: &InstanceOutcome, on: TierCond) -> (f64, f64) {
    let (p, cm) = match on {
        TierCond::CritTierEq(k) => {
            let p = out.p_tier(u32::from(k));
            (p, p * out.c_at(u32::from(k)))
        }
        TierCond::CritTierAtLeast(k) => (
            out.p_tier_at_least(u32::from(k)),
            out.c_mass_at_least(u32::from(k)),
        ),
    };
    (p, if p > 0.0 { cm / p } else { 0.0 })
}

/// The copy: the parent's weapon side at crit factor 1, without the parent's `McSink.g_mult` (the copy is processed as
/// an instance of its own, with its own crit roll and its own `random_multiplier` draw on the `"dup/"` ids); its
/// shield-gate factor is set by the evaluator to the parent's (05 E-5.25; `DerivedHit::gate_factor`), 1 here.
fn copy_hit(out: &InstanceOutcome) -> DerivedHit {
    DerivedHit {
        source: SourceKind::Duplicate,
        kind: InstanceKind::Duplicate,
        w: out.w.w,
        crit_scaled: true,
        weight: 1.0,
        status: XhProc::Roll,
        class: out.class,
        gate_factor: 1.0,
    }
}

fn copied_extra_hit(out: &InstanceOutcome, one: &ExtraHitOut, weight: f64) -> DerivedHit {
    let mut class = out.class;
    class.ms_att = 1.0;
    DerivedHit {
        source: SourceKind::Duplicate,
        kind: InstanceKind::ExtraHit,
        w: one.per_type(),
        crit_scaled: false,
        weight,
        status: one.status,
        class,
        gate_factor: 1.0,
    }
}

impl MechanicEv for RepeatHit {
    /// E-4.15 EV: instances per parent `1 + p_dup·P(k = 1)`: the copy with weight `p_dup·P(on)` at crit factor 1 (the
    /// kernel applies the copy's own E[c]); bug path: the duplicated extra hit `p_dup·P(k = 1)·XH(k = 1)` (the extra
    /// hit of a tier-1 parent, not `p_dup·P(k = 1)·E[XH]`; TV-04-28) with its forced DoT.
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
        let Some(on) = cond(inst) else { return };
        if !eligible(ra, out) {
            return;
        }
        let (p, c_on) = match_terms(out, on);
        let weight = inst.magnitude.clamp(0.0, 1.0) * p;
        if weight <= 0.0 {
            return;
        }
        match first_active(ra) {
            Some(k) => {
                let xh = ra.xh[k];
                let one = extra_hit(&cx.stage, &out.w.scaled(c_on), &xh);
                acc.hits.push(copied_extra_hit(out, &one, weight));
                if let XhProc::Forced(s) = xh.status
                    && crate::status::dot::is_damaging(s)
                {
                    acc.dots.push(DotReg {
                        status: s,
                        weight,
                        snap: snapshot_for(
                            cx,
                            ra,
                            out,
                            s,
                            NewProc::extra_hit(one.damage, c_on, xh.dur_add, st.t),
                        ),
                    });
                }
            }
            None => {
                let mut h = copy_hit(out);
                h.weight = weight;
                acc.hits.push(h);
            }
        }
    }

    /// The copy's own procs have the parent's distribution (same composition, SC and forced procs, own rolls): weight
    /// × the instance's expected procs; bug path: one forced proc (or SC Void procs) per duplicated extra hit.
    fn ev_procs(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        _st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    ) {
        let Some(on) = cond(inst) else { return };
        if !eligible(ra, out) {
            return;
        }
        let (p, _) = match_terms(out, on);
        let weight = inst.magnitude.clamp(0.0, 1.0) * p;
        if weight <= 0.0 {
            return;
        }
        match first_active(ra) {
            Some(k) => match ra.xh[k].status {
                XhProc::Forced(s) => add_mass(procs, s, weight, weight),
                XhProc::Roll => {
                    if let Some(s) = ra.xh[k].ty.and_then(|t| t.status()) {
                        add_mass(procs, s, weight * out.sc, weight * out.sc.clamp(0.0, 1.0));
                    }
                }
                XhProc::None => {}
            },
            None => {
                let (mass, pres) = expected_procs(out);
                for s in wfd_model::StatusType::ALL {
                    let i = s.index();
                    if mass[i] > 0.0 {
                        add_mass(procs, *s, weight * mass[i], weight * pres[i]);
                    }
                }
            }
        }
    }
}

impl MechanicMc for RepeatHit {
    /// E-8.18: on a parent melee instance with a matching rolled tier, Bernoulli(p_dup) with `"dup/<effect key>"`; on
    /// success the copy (kind `Duplicate`, the evaluator rolls its own crit and procs with the `"dup/"` ids), or on the
    /// bug path the copied extra hit with its forced proc or its Void roll (`"dup/sc_count"`).
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        _st: &mut McState,
        ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Some(on) = cond(inst) else { return };
        let TierOutcome::Rolled { k, c } = out.tier else {
            return;
        };
        if !eligible(ra, out) || !tier_matches(on, k) {
            return;
        }
        let trigger = id_at(inst, 0, &format!("dup/{}", inst.key.as_str()));
        if !bernoulli(rng, trigger, inst.magnitude) {
            return;
        }
        let Some(x) = first_active(ra) else {
            sink.hits.push(copy_hit(out));
            return;
        };
        let xh = ra.xh[x];
        // The copied extra hit reads the parent's H_w, G included (× `sink.g_mult`, 00 E-14).
        let one = extra_hit(&cx.stage, &out.w.scaled(c * sink.g_mult), &xh);
        sink.hits.push(copied_extra_hit(out, &one, 1.0));
        match xh.status {
            XhProc::Forced(s) => {
                let snap = snapshot_for(
                    cx,
                    ra,
                    out,
                    s,
                    NewProc::extra_hit(one.damage, c, xh.dur_add, ev.t),
                );
                sink.procs
                    .push(proc_apply(cx, ra, out, s, 1, Some(snap), xh.dur_add));
            }
            XhProc::Roll => {
                let Some(s) = one.ty.status() else { return };
                let n = floor_bernoulli(rng, id_at(inst, SC_COUNT_ID, "dup/sc_count"), out.sc);
                if n > 0 {
                    sink.procs.push(proc_apply(
                        cx,
                        ra,
                        out,
                        s,
                        u8::try_from(n).unwrap_or(u8::MAX),
                        None,
                        xh.dur_add,
                    ));
                }
            }
            XhProc::None => {}
        }
    }

    /// `"dup/<effect key>"` (the trigger draw), then `"dup/<name>"` for every per-instance draw of 02 4.8 the copy
    /// repeats ([`COPY_DRAWS`]; the evaluator draws them for the copy, the bug path's Void roll is `"dup/sc_count"`).
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        let mut v: SmallVec<[Box<str>; 2]> =
            SmallVec::from_iter([format!("dup/{}", inst.key.as_str()).into()]);
        v.extend(COPY_DRAWS.iter().map(|n| format!("dup/{n}").into()));
        v
    }
}

impl MechanicImpl for RepeatHit {}
