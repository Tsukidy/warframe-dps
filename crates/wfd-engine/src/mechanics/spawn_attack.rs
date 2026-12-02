//! The `spawn_attack` mechanic kind: 06 §9 and D-074 (Nightwatch Napalm: a spawned attack on the parent's hit or
//! detonation, with the chance as magnitude). The spawned attack's damage per hit is its template's base per type, or
//! the parent's weapon side at crit factor 1 × `fraction` when the base is empty; no crit (`can_crit` is not
//! modelled: the only catalogue user cannot crit, `W:Nightwatch_Napalm`), no further weapon-side multiplier
//! (UNVERIFIED; 06 D-074 states 150 Heat per tick). A lingering template ticks `ceil(D_e·FR_child)` times (06 E-6.25,
//! FR_child 1 when 0); each tick rolls its template status chance over the template's base types (`"eff/<effect
//! key>/sc_count"`, `…/sc_type`) and applies the template's forced procs, with the template's proc duration (Napalm's
//! Heat procs: 3 s base, EC-03-55) scaled by SD.
//!
//! Timing gap (request in CONTRACTS.md "T14"): the run state's events have no carrier for the ticks of a spawned
//! lingering attack (`McEventKind::Child` names schedule records), so the mechanic emits every tick as a derived
//! instance at the parent's time (EV: one derived hit weighted by chance × ticks). No catalogue item of the bundle uses
//! the kind yet. Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, SpawnAttackParams, SpawnEvent, StatusType, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass, add_mass, bernoulli, floor_bernoulli, id_at, is_weapon_hit,
    snapshot_for,
};
use crate::EvalCtx;
use crate::ev::kernel::DotReg;
use crate::instance::{DerivedHit, InstanceKind, ProcApply};
use crate::outputs::SourceKind;
use crate::resolve::{ResolvedAttack, XhProc};
use crate::status::rules::{duration, sd_eff};

/// The `spawn_attack` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpawnAttack;

fn params(inst: &MechInst) -> Option<&SpawnAttackParams> {
    match &inst.mechanic {
        Mechanic::SpawnAttack(p) => Some(p),
        _ => None,
    }
}

/// The parent instance triggers the spawn (`on`: every hit, the detonation of an explosive projectile = a radial
/// instance; a glaive bounce has no catalogue user and no instance kind).
fn triggers(p: &SpawnAttackParams, out: &InstanceOutcome) -> bool {
    match p.on {
        SpawnEvent::Hit => is_weapon_hit(out.inst.kind),
        SpawnEvent::Detonation => out.inst.kind == InstanceKind::Radial,
        SpawnEvent::Bounce => false,
    }
}

/// The spawned attack's damage per hit (weapon side) and its tick count.
fn per_hit(p: &SpawnAttackParams, out: &InstanceOutcome) -> (wfd_model::DamageVec, u32) {
    let mut w = [0.0; wfd_model::N_DT];
    if p.template.base.is_empty() {
        for (x, y) in w.iter_mut().zip(out.w.w) {
            *x = y * p.fraction;
        }
    } else {
        for (t, v) in &p.template.base {
            w[t.index()] = *v;
        }
    }
    let ticks = match &p.template.lingering {
        None => 1,
        Some(l) => {
            let fr = if l.tick_rate > 0.0 { l.tick_rate } else { 1.0 };
            (l.effect_duration * fr).ceil().max(1.0) as u32
        }
    };
    (w, ticks)
}

fn hit(out: &InstanceOutcome, w: wfd_model::DamageVec, weight: f64) -> DerivedHit {
    let mut class = out.class;
    class.ms_att = 1.0;
    DerivedHit {
        source: SourceKind::Child(out.inst.attack),
        kind: InstanceKind::LingeringTick,
        w,
        crit_scaled: false,
        weight,
        status: XhProc::Roll,
        class,
        gate_factor: 1.0,
    }
}

/// D_s of a template proc: the template's proc duration (`proc_duration`, the D0 override of 03 §5, EC-03-55) or the
/// status's own, scaled by SD + SD_s of the attack.
fn proc_duration(cx: &EvalCtx, ra: &ResolvedAttack, p: &SpawnAttackParams, s: StatusType) -> f64 {
    let sd = sd_eff(ra.status.sd, ra.status.sd_type[s.index()]);
    match p.template.proc_duration {
        Some(d0) => d0 * (1.0 + sd),
        None => duration(&cx.stage, s, sd),
    }
}

/// The template's rolled types with their weights (its base composition).
fn roll_weights(w: &wfd_model::DamageVec) -> SmallVec<[(StatusType, f64); 4]> {
    let total: f64 = w.iter().filter(|x| **x > 0.0).sum();
    wfd_model::DamageType::ALL
        .iter()
        .filter_map(|t| {
            let x = w[t.index()];
            (x > 0.0 && total > 0.0)
                .then(|| t.status().map(|s| (s, x / total)))
                .flatten()
        })
        .collect()
}

impl MechanicEv for SpawnAttack {
    /// One derived hit with weight `chance × ticks`; the DoTs of its procs.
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
        let Some(p) = params(inst) else { return };
        if !triggers(p, out) {
            return;
        }
        let (w, ticks) = per_hit(p, out);
        let weight = inst.magnitude.clamp(0.0, 1.0) * f64::from(ticks);
        acc.hits.push(hit(out, w, weight));
        let seed: f64 = w.iter().sum();
        let mut add = |s: StatusType, x: f64| {
            if crate::status::dot::is_damaging(s) && x > 0.0 {
                acc.dots.push(DotReg {
                    status: s,
                    weight: x,
                    snap: snapshot_for(cx, ra, out, s, seed, true, 0.0),
                });
            }
        };
        for s in &p.template.forced {
            add(*s, weight);
        }
        for (s, share) in roll_weights(&w) {
            add(s, weight * p.template.sc * share);
        }
    }

    /// The expected procs of the spawned hits.
    fn ev_procs(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    ) {
        let Some(p) = params(inst) else { return };
        if !triggers(p, out) {
            return;
        }
        let (w, ticks) = per_hit(p, out);
        let weight = inst.magnitude.clamp(0.0, 1.0) * f64::from(ticks);
        for s in &p.template.forced {
            add_mass(procs, *s, weight, inst.magnitude.clamp(0.0, 1.0));
        }
        for (s, share) in roll_weights(&w) {
            let x = weight * p.template.sc * share;
            add_mass(procs, s, x, x.min(1.0));
        }
    }
}

impl MechanicMc for SpawnAttack {
    /// Bernoulli(chance) with `"eff/<effect key>"`; on success every tick of the spawned attack as a derived instance
    /// with its procs.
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
        let Some(p) = params(inst) else { return };
        if !triggers(p, out) {
            return;
        }
        let key = inst.key.as_str();
        if !bernoulli(rng, id_at(inst, 0, &format!("eff/{key}")), inst.magnitude) {
            return;
        }
        let (w, ticks) = per_hit(p, out);
        let seed: f64 = w.iter().sum();
        let weights = roll_weights(&w);
        for _ in 0..ticks {
            sink.hits.push(hit(out, w, 1.0));
            let mut push = |s: StatusType| {
                let snap = crate::status::dot::is_damaging(s)
                    .then(|| snapshot_for(cx, ra, out, s, seed, true, 0.0));
                sink.procs.push(ProcApply {
                    status: s,
                    anchor: out.inst.anchor,
                    source: out.inst.attack,
                    stacks: 1,
                    duration: proc_duration(cx, ra, p, s),
                    snap,
                });
            };
            for s in &p.template.forced {
                push(*s);
            }
            let n = floor_bernoulli(
                rng,
                id_at(inst, 1, &format!("eff/{key}/sc_count")),
                p.template.sc,
            );
            for _ in 0..n {
                if weights.is_empty() {
                    break;
                }
                let u = rng.next_u(id_at(inst, 2, &format!("eff/{key}/sc_type")));
                let mut acc = 0.0;
                let mut pick = weights[weights.len() - 1].0;
                for (s, x) in &weights {
                    acc += x;
                    if u < acc {
                        pick = *s;
                        break;
                    }
                }
                push(pick);
            }
        }
    }

    /// `"eff/<effect key>"` (the spawn draw), `…/sc_count` and `…/sc_type` (the template's status rolls).
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        let key = inst.key.as_str();
        SmallVec::from_iter([
            format!("eff/{key}").into(),
            format!("eff/{key}/sc_count").into(),
            format!("eff/{key}/sc_type").into(),
        ])
    }
}

impl MechanicImpl for SpawnAttack {}
