//! The `extra_hit` mechanic kind: E-14 and 04 §6 (Xata's Whisper, Toxic Lash and the other extra-hit sources; ids
//! `xh/<source>/<name>`): one extra hit per pellet of a parent direct or radial instance (and per merged beam tick,
//! lingering child tick and Melee Duplicate copy), never from DoT ticks or other extra hits; its forced proc (Toxic
//! Lash) or its Void roll with the parent pellet's SC (Xata's Whisper) belong to the mechanic (ENG-R4); and Xata's
//! detonation extra hit on each Blast host hit of 04 E-4.13a (MC only, `"xd/"` ids). Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, StatusType, View, XhPart, XhStatus, XhTrigger};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass, add_mass, floor_bernoulli, id_at, is_weapon_hit, proc_apply,
    snapshot_for,
};
use crate::EvalCtx;
use crate::ev::kernel::DotReg;
use crate::instance::{DerivedHit, InstanceKind, TierOutcome};
use crate::mc::events::Anchor;
use crate::outputs::SourceKind;
use crate::resolve::{ExtraHitResolved, ResolvedAttack, XhProc};
use crate::status::extra_hit::{
    ExtraHitOut, detonation_extra_hit, elemental_bonus_total, extra_hit,
};

/// The `extra_hit` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtraHit;

/// The resolved extra-hit kind of the instance: `ra.xh[k]` of its slot (p_xh with the melee factor, L3), else built
/// from its parameters with `inst.magnitude` as p_xh (the melee factor applied on melee attacks).
pub fn resolved(inst: &MechInst, ra: &ResolvedAttack) -> ExtraHitResolved {
    if let Some(k) = inst.xh_slot
        && let Some(x) = ra.xh.get(usize::from(k))
        && x.ty.is_some()
    {
        return *x;
    }
    let Mechanic::ExtraHit(p) = &inst.mechanic else {
        return ExtraHitResolved::default();
    };
    ExtraHitResolved {
        p: if ra.melee.is_some() {
            inst.magnitude * p.melee_factor
        } else {
            inst.magnitude
        },
        ty: Some(p.element),
        part: p.part == XhPart::Twice,
        status: match p.status {
            XhStatus::RollWeaponSc => XhProc::Roll,
            XhStatus::Forced => p.element.status().map_or(XhProc::None, XhProc::Forced),
            XhStatus::None => XhProc::None,
        },
        dur_add: p.status_duration_add,
        on_pellet: p.triggers.contains(&XhTrigger::PelletHit),
        on_detonation: p.triggers.contains(&XhTrigger::BlastDetonation),
    }
}

/// The derived instance of one extra hit (weapon side; its class inherited from the parent with `ms_att` 1, 05
/// E-5.20, E-5.21; shield-gate factor 1, 05 E-5.25).
fn derived(
    inst: &MechInst,
    out: &InstanceOutcome,
    xh: &ExtraHitOut,
    crit_scaled: bool,
    weight: f64,
) -> DerivedHit {
    let mut class = out.class;
    class.ms_att = 1.0;
    class.tick = false;
    DerivedHit {
        source: SourceKind::ExtraHit(inst.index),
        kind: InstanceKind::ExtraHit,
        w: xh.per_type(),
        crit_scaled,
        weight,
        status: xh.status,
        class,
        gate_factor: 1.0,
    }
}

/// The parent instance triggers a pellet extra hit: a weapon hit (00 E-14) and the kind has the `pellet_hit` trigger.
fn triggers(xh: &ExtraHitResolved, out: &InstanceOutcome) -> bool {
    xh.p > 0.0 && xh.on_pellet && is_weapon_hit(out.inst.kind)
}

impl MechanicEv for ExtraHit {
    /// 04 §6.3: `E[XH] = E[H_w]·p_xh·(1 + F)` (× Part for Xata): one derived hit per parent at crit factor 1, scaled by
    /// the parent's crit factor in the kernel (`crit_scaled`); a forced DoT proc of e_xh with seed `XH·E[c]` and no
    /// "+1" (00 E-14, 03 §9.8; the inducing hit's expected crit, OQ-017).
    fn ev_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        _st: &PointState,
        out: &InstanceOutcome,
        _view: View,
        acc: &mut EvAcc,
    ) {
        let xh = resolved(inst, ra);
        if !triggers(&xh, out) {
            return;
        }
        let one = extra_hit(&cx.stage, &out.w, &xh);
        acc.hits.push(derived(inst, out, &one, true, 1.0));
        if let XhProc::Forced(s) = xh.status
            && crate::status::dot::is_damaging(s)
        {
            acc.dots.push(DotReg {
                status: s,
                weight: 1.0,
                snap: snapshot_for(cx, ra, out, s, one.damage * out.mean_c(), false, xh.dur_add),
            });
        }
    }

    /// 04 §6.3: a forced extra hit adds one certain proc of e_xh per parent; Xata's Whisper adds SC Void procs (its
    /// roll with the parent pellet's SC).
    fn ev_procs(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        _st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    ) {
        let xh = resolved(inst, ra);
        if !triggers(&xh, out) {
            return;
        }
        match xh.status {
            XhProc::Forced(s) => {
                add_mass(procs, s, 1.0, 1.0);
                procs.certain[s.index()] = procs.certain[s.index()].saturating_add(1);
            }
            XhProc::Roll => {
                if let Some(s) = xh.ty.and_then(|t| t.status()) {
                    add_mass(procs, s, out.sc.max(0.0), out.sc.clamp(0.0, 1.0));
                }
            }
            XhProc::None => {}
        }
    }
}

impl MechanicMc for ExtraHit {
    /// E-14 / 04 E-4.13, E-4.14: the extra hit of the parent's crit-scaled weapon side (c_k rolled), right after the
    /// parent (`sink.hits`); a forced proc of e_xh with seed XH and no "+1", or the Void roll
    /// `floor(SC) + Bernoulli(frac(SC))` with `"xh/<source>/sc_count"` at the parent's anchor.
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        _st: &mut McState,
        _ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let xh = resolved(inst, ra);
        if !triggers(&xh, out) {
            return;
        }
        let c = match out.tier {
            TierOutcome::Rolled { c, .. } => c,
            TierOutcome::Expected { .. } => out.mean_c(),
        };
        let one = extra_hit(&cx.stage, &out.w.scaled(c), &xh);
        sink.hits.push(derived(inst, out, &one, false, 1.0));
        emit_procs(cx, inst, ra, out, &xh, &one, 0, rng, sink);
    }

    /// `"xh/<effect key>/sc_count"` (the Void roll, 08 E-8.16) and `"xd/<effect key>/sc_count"` (the Void roll of a
    /// detonation extra hit, 04 E-4.13a).
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        SmallVec::from_iter([
            format!("xh/{}/sc_count", inst.key.as_str()).into(),
            format!("xd/{}/sc_count", inst.key.as_str()).into(),
        ])
    }
}

/// The procs of one extra hit (ENG-R4): the forced proc of e_xh (seed XH, no "+1", 03 §9.8) or the Void roll with the
/// id `ids[id]` (0 = `"xh/…/sc_count"`, 1 = `"xd/…/sc_count"`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_procs(
    cx: &EvalCtx,
    inst: &MechInst,
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    xh: &ExtraHitResolved,
    one: &ExtraHitOut,
    id: usize,
    rng: &mut McRng,
    sink: &mut McSink,
) {
    match xh.status {
        XhProc::Forced(s) => {
            let snap = snapshot_for(cx, ra, out, s, one.damage, false, xh.dur_add);
            sink.procs
                .push(proc_apply(cx, ra, out, s, 1, Some(snap), xh.dur_add));
        }
        XhProc::Roll => {
            let Some(s) = one.ty.status() else { return };
            let name = if id == 0 { "xh" } else { "xd" };
            let n = floor_bernoulli(
                rng,
                id_at(inst, id, &format!("{name}/{}/sc_count", inst.key.as_str())),
                out.sc,
            );
            if n > 0 {
                let snap = snapshot_for(cx, ra, out, s, one.damage, false, xh.dur_add);
                sink.procs.push(proc_apply(
                    cx,
                    ra,
                    out,
                    s,
                    u8::try_from(n).unwrap_or(u8::MAX),
                    Some(snap),
                    xh.dur_add,
                ));
            }
        }
        XhProc::None => {}
    }
}

/// 04 E-4.13a (MC only): Xata's Whisper's extra hit on one Blast host hit `h_det` (expiry in P2 or detonation in
/// P4b), right after it; its Void roll uses `"xd/<effect key>/sc_count"` at `anchor`, the anchor of the instance whose
/// proc created the stack (`BlastFuse.anchor`; the caller sets `rng` to it). `parent` is the outcome of that
/// instance's attack at the host hit (its SC, class and time); nothing happens for a kind without the
/// `blast_detonation` trigger.
#[allow(clippy::too_many_arguments)]
pub fn on_blast_hit(
    cx: &EvalCtx,
    inst: &MechInst,
    ra: &ResolvedAttack,
    parent: &InstanceOutcome,
    h_det: f64,
    _anchor: Anchor,
    rng: &mut McRng,
    sink: &mut McSink,
) {
    let xh = resolved(inst, ra);
    if xh.p <= 0.0 || !xh.on_detonation {
        return;
    }
    let one = detonation_extra_hit(h_det, &xh, ra.faction, elemental_bonus_total(ra));
    sink.hits.push(derived(inst, parent, &one, false, 1.0));
    emit_procs(cx, inst, ra, parent, &xh, &one, 1, rng, sink);
}

/// Whether the attack has an active extra-hit kind with the pellet trigger, and the first one in slot order: the kind
/// Melee Duplicate's bug path copies (04 E-4.15: "the extra hit of the ability in the earlier ability slot"; the slot
/// order is the order of the `xh.<k>` allocation, the scenario's buff order; OQ-419). Only Toxic Lash and Xata's
/// Whisper apply to melee weapons (04 §6.1), so any active pellet extra hit of a melee attack is one of them.
pub fn first_active(ra: &ResolvedAttack) -> Option<usize> {
    ra.xh
        .iter()
        .position(|x| x.p > 0.0 && x.on_pellet && x.ty.is_some())
}

/// The forced status of an extra-hit kind, if any.
pub fn forced_status(xh: &ExtraHitResolved) -> Option<StatusType> {
    match xh.status {
        XhProc::Forced(s) => Some(s),
        _ => None,
    }
}

impl MechanicImpl for ExtraHit {}
