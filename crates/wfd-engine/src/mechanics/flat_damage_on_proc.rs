//! The `flat_damage_on_proc` mechanic kind: 04 §5.4 (Cascadia Empowered: "+750 flat damage of the status's type per
//! status proc"; no crit; scaled by faction, the type modifier and Viral or Magnetic: the inspiration's model,
//! UNVERIFIED, JS L10240-10253). Each delivered proc of a status of `statuses` (the instance's own and the procs the
//! earlier mechanics of the instance emitted) adds one damage instance of that status's damage type, weapon side
//! `amount·(1 + F)`; its enemy side is E-12 with that type. The amount is the effect's magnitude (a Strength scaling is
//! part of the effect's lowering, `per = ["strength"]`). Breakdown source `FlatOnProc` (08 E-8.22 counts it in
//! `direct_h`). Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, StatusType, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass, carried, deliverable, expected_procs, is_weapon_hit,
};
use crate::EvalCtx;
use crate::instance::{DerivedHit, InstanceKind};
use crate::outputs::SourceKind;
use crate::resolve::{ResolvedAttack, XhProc};

/// The `flat_damage_on_proc` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlatDamageOnProc;

fn hit(
    inst: &MechInst,
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    s: StatusType,
    weight: f64,
) -> Option<DerivedHit> {
    let t = s.damage_type()?;
    let mut w = [0.0; wfd_model::N_DT];
    w[t.index()] = inst.magnitude * (1.0 + ra.faction);
    let mut class = out.class;
    class.ms_att = 1.0;
    Some(DerivedHit {
        source: SourceKind::FlatOnProc(inst.index),
        kind: InstanceKind::ExtraHit,
        w,
        crit_scaled: false,
        weight,
        status: XhProc::None,
        class,
        gate_factor: 1.0,
    })
}

impl MechanicEv for FlatDamageOnProc {
    /// One derived hit per status of `statuses` with the instance's expected procs of it as weight.
    fn ev_instance(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        _st: &PointState,
        out: &InstanceOutcome,
        _view: View,
        acc: &mut EvAcc,
    ) {
        let Mechanic::FlatDamageOnProc(p) = &inst.mechanic else {
            return;
        };
        if !is_weapon_hit(out.inst.kind) {
            return;
        }
        let (mass, _) = expected_procs(out);
        for s in StatusType::ALL.iter().filter(|s| p.statuses.has(**s)) {
            let m = mass[s.index()];
            if m > 0.0
                && let Some(h) = hit(inst, ra, out, *s, m)
            {
                acc.hits.push(h);
            }
        }
    }

    /// No procs of its own.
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
}

impl MechanicMc for FlatDamageOnProc {
    /// One derived hit per delivered proc of a status of `statuses`.
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &mut McState,
        _ev: &McEvent,
        out: &InstanceOutcome,
        _rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Mechanic::FlatDamageOnProc(p) = &inst.mechanic else {
            return;
        };
        if !is_weapon_hit(out.inst.kind) {
            return;
        }
        for s in StatusType::ALL.iter().filter(|s| p.statuses.has(**s)) {
            if !deliverable(cx, st, *s) {
                continue;
            }
            for _ in 0..carried(out, sink, *s) {
                if let Some(h) = hit(inst, ra, out, *s, 1.0) {
                    sink.hits.push(h);
                }
            }
        }
    }

    /// No draws.
    fn mechanic_ids(&self, _inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        SmallVec::new()
    }
}

impl MechanicImpl for FlatDamageOnProc {}
