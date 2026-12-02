//! The `spawn_attack` mechanic kind: 06 §9 and D-074 (Nightwatch Napalm: a spawned attack on the parent's hit or
//! detonation, with the chance as magnitude). The spawned attack's damage per hit is its template's base per type, or
//! the parent's weapon side at crit factor 1 × `fraction` when the base is empty; no crit (`can_crit` is not
//! modelled: the only catalogue user cannot crit, `W:Nightwatch_Napalm`), no further weapon-side multiplier
//! (UNVERIFIED; 06 D-074 states 150 Heat per tick). A lingering template ticks `ceil(D_e·FR_child)` times (06 E-6.25,
//! FR_child 1 when 0); each tick rolls its template status chance over the template's base types (`"eff/<effect
//! key>/sc_count"`, `…/sc_type`) and applies the template's forced procs, with the template's proc duration (Napalm's
//! Heat procs: 3 s base, EC-03-55) scaled by SD.
//!
//! Timing (request R-T14-1 of CONTRACTS.md "T14", carrier added by T16): MC emits tick 0 at the parent's time and,
//! for a lingering template, one `McEventKind::Spawned { mech, tick }` event per later tick m at `t + m/FR_child`
//! (06 E-6.25) in `McSink.events`; the simulator calls the mechanic again with that event and the parent's outcome,
//! and the mechanic emits that tick's hit and procs (no new spawn draw). EV: one derived hit weighted by chance ×
//! ticks. No catalogue item of the bundle uses the kind yet. Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, SpawnAttackParams, SpawnEvent, StatusType, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McEventKind, McRng, McSink, McState, MechInst, MechanicEv,
    MechanicImpl, MechanicMc, NewProc, PointState, ProcMass, add_mass, bernoulli, draw_id,
    floor_bernoulli, is_weapon_hit, snapshot_for, with_dup,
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

/// A template proc of `s` with seed `seed` at time `t`: no crit (c = 1), the "+1", its MBD the template's damage per
/// hit (04 E-4.20; the spawned attack has no weapon terms of its own), and with a D0 override (EC-03-55) the tick count
/// of its own duration, `floor(D_s + ε)` ticks at one per second (CD-06 with D_s in place of 6·(1 + SD_p)), so the
/// snapshot's ticks and the [`ProcApply`] duration agree.
fn template_proc(p: &SpawnAttackParams, d_s: f64, seed: f64, t: f64) -> NewProc {
    let ticks = p.template.proc_duration.map(|_| {
        let x = (d_s + crate::spec_constants::ARITH_EPS).floor();
        if x.is_finite() && x > 0.0 {
            x as u32
        } else {
            0
        }
    });
    NewProc {
        ticks,
        mbd: Some(seed),
        ..NewProc::ordinary(seed, 1.0, t)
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
        st: &PointState,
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
                    snap: snapshot_for(
                        cx,
                        ra,
                        out,
                        s,
                        template_proc(p, proc_duration(cx, ra, p, s), seed, st.t),
                    ),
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
        ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Some(p) = params(inst) else { return };
        let key = inst.key.as_str();
        // A later tick of a spawned lingering attack (R-T14-1): the carrier event names the mechanic and the tick.
        let tick_only = match ev.kind {
            McEventKind::Spawned { mech, tick } if mech == inst.index => Some(tick),
            McEventKind::Spawned { .. } => return,
            _ => None,
        };
        if tick_only.is_none() {
            if !triggers(p, out) {
                return;
            }
            if !bernoulli(
                rng,
                draw_id(inst, out, 0, &format!("eff/{key}")),
                inst.magnitude,
            ) {
                return;
            }
        }
        let (w, ticks) = per_hit(p, out);
        let seed: f64 = w.iter().sum();
        let weights = roll_weights(&w);
        let mut now = ticks;
        if tick_only.is_some() {
            now = 1;
        } else if let Some(l) = &p.template.lingering
            && ticks > 1
        {
            // 06 E-6.25: tick m at t + m/FR_child; ticks m ≥ 1 land at their own times through the carrier. The
            // offset is put on the grid and added as an integer (08 E-8.0a: t̂ = t̂_p + round(offset·10^6)).
            let fr = if l.tick_rate > 0.0 { l.tick_rate } else { 1.0 };
            for m in 1..ticks {
                let t_us = ev.t_us + crate::schedule::grid(f64::from(m) / fr);
                sink.events.push(McEvent {
                    t: t_us as f64 / crate::spec_constants::TIME_GRID_PER_S,
                    t_us,
                    phase: ev.phase,
                    sub_key: ev.sub_key,
                    seq: 0,
                    kind: McEventKind::Spawned {
                        mech: inst.index,
                        tick: u16::try_from(m).unwrap_or(u16::MAX),
                    },
                    anchor: out.inst.anchor,
                });
            }
            now = 1;
        }
        for _ in 0..now {
            sink.hits.push(hit(out, w, 1.0));
            let mut push = |s: StatusType| {
                let d_s = proc_duration(cx, ra, p, s);
                let snap = crate::status::dot::is_damaging(s)
                    .then(|| snapshot_for(cx, ra, out, s, template_proc(p, d_s, seed, ev.t)));
                sink.procs.push(ProcApply {
                    status: s,
                    anchor: out.inst.anchor,
                    source: out.inst.attack,
                    stacks: 1,
                    duration: d_s,
                    snap,
                });
            };
            for s in &p.template.forced {
                push(*s);
            }
            let n = floor_bernoulli(
                rng,
                draw_id(inst, out, 1, &format!("eff/{key}/sc_count")),
                p.template.sc,
            );
            for _ in 0..n {
                if weights.is_empty() {
                    break;
                }
                let u = rng.next_u(draw_id(inst, out, 2, &format!("eff/{key}/sc_type")));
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

    /// `"eff/<effect key>"` (the spawn draw), `…/sc_count` and `…/sc_type` (the template's status rolls), then their
    /// `"dup/"` forms (`with_dup`).
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        let key = inst.key.as_str();
        with_dup(SmallVec::from_iter([
            format!("eff/{key}").into(),
            format!("eff/{key}/sc_count").into(),
            format!("eff/{key}/sc_type").into(),
        ]))
    }
}

impl MechanicImpl for SpawnAttack {}
