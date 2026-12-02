//! The `convert_damage` mechanic kind: 01 §4.4 and D-009 (Impact-to-Puncture, Chromatic Blade, Reactive Storm:
//! composition, no magnitude slot). The conversion acts on the composition at L3 (T13's `ConvResolved` in
//! `ComposeInputs`, 01 E-1.9, E-1.13), so the kind does nothing per instance in either evaluator and draws nothing.
//! Owner: T14.

use smallvec::SmallVec;
use wfd_model::View;

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass,
};
use crate::EvalCtx;
use crate::resolve::ResolvedAttack;

/// The `convert_damage` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConvertDamage;

impl MechanicEv for ConvertDamage {
    /// Nothing per instance: the conversion is part of the resolved composition (01 §4.4, E-1.9).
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

    /// No procs of its own: the converted type's proc weight is part of the composition (02 E-2.13).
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

impl MechanicMc for ConvertDamage {
    /// Nothing per instance (the composition holds the conversion).
    fn mc_instance(
        &self,
        _cx: &EvalCtx,
        _inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &mut McState,
        _ev: &McEvent,
        _out: &InstanceOutcome,
        _rng: &mut McRng,
        _sink: &mut McSink,
    ) {
    }

    /// No draws.
    fn mechanic_ids(&self, _inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        SmallVec::new()
    }
}

impl MechanicImpl for ConvertDamage {}
