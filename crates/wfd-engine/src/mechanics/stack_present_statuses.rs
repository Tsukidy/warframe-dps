//! The `stack_present_statuses` mechanic kind: 04 §6.6 E-4.20 (Melee Afflictions: N stacks of every status present on
//! a knocked-down, lifted or ragdolled target, with the averaged seed). Kind added by the contract review (DC-4,
//! CONTRACTS.md). A melee instance that inflicts one of `statuses` (KND, LIF) or a ragdoll (03 E-3.13: a forced
//! "Ragdoll" crowd-control proc, or a LIF proc on a Lifted target) on a target that carries at least one status and
//! allows it (never with overguard; a Frozen target only by ragdoll; no ragdoll on a `cc_immune` target) adds N stacks
//! (the magnitude, rank + 1) of every status type present (caps, timers and replacement per 03). Damaging statuses take
//! the seed `H_aff = (Σ_s avg_s)·(1 + F_melee)` over the present SLA, HEA, TOX, ELE, GAS (avg_s the mean MBD_p of the
//! live procs of s) and tick `H_aff·K_s·(1 + F)·(1 + A_sd + A_sd,s)·(1 + E^dot_s)` with E^dot for TOX and ELE only and
//! no "+1" (TV-04-26); Blast stacks take H = H_aff. MBD_p = `B'·(1 + A)·(1 + F)·(1 + A_sd)·c_k·Part` of the proc's
//! source, without the CO term and the G members (04 Decision, UNVERIFIED, OQ-441), is stored with every proc
//! ([`ProcSnapshot::mbd`]); the Magnetic break proc (no weapon source) is left out of avg_ELE, and an added stack's
//! own MBD is its H_aff (Decisions, UNVERIFIED).
//!
//! Gap (request R-T14-4 of CONTRACTS.md "T14"): the schedule records do not carry the crowd-control names of the
//! weapon and stance data (`MeleeHit` has no such field), so a forced "Ragdoll" proc ([`forced_ragdoll`]) is not seen
//! yet; the ragdoll by a LIF proc on a Lifted target is. Owner: T14.

use smallvec::SmallVec;
use wfd_model::{Mechanic, StatusType, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass, add_mass, carried, deliverable, expected_procs,
    is_weapon_hit, p_present, proc_apply,
};
use crate::EvalCtx;
use crate::ev::kernel::DotReg;
use crate::mc::state::SingleStatus;
use crate::resolve::ResolvedAttack;
use crate::status::apply::ragdoll_immune;
use crate::status::distinct::{count, present};
use crate::status::dot::{ProcSnapshot, mbd_base};
use wfd_model::StackPresentStatusesParams;

/// The `stack_present_statuses` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StackPresentStatuses;

/// The DoT statuses whose live procs carry seeds (E-4.20 H_aff).
const SEEDED: [StatusType; 5] = [
    StatusType::SLA,
    StatusType::HEA,
    StatusType::TOX,
    StatusType::ELE,
    StatusType::GAS,
];

/// avg_s of E-4.20 over the live own procs of s in the run state (their [`ProcSnapshot::mbd`]); `None` without one.
/// Magnetic-break instances (03 E-3.10: no weapon source, no MBD) are left out of avg_ELE (Decision, UNVERIFIED).
pub fn avg_seed(st: &McState, s: StatusType) -> Option<f64> {
    let seeds: SmallVec<[f64; 8]> = if s == StatusType::HEA {
        st.heat.pool.iter().map(|q| q.snap.mbd).collect()
    } else {
        st.stacks[s.index()]
            .iter()
            .filter_map(|e| e.dot)
            .filter_map(|d| st.dots.get(d as usize).copied().flatten())
            .filter(|d| !d.magnetic_break)
            .map(|d| d.snap.mbd)
            .collect()
    };
    (!seeds.is_empty()).then(|| seeds.iter().sum::<f64>() / seeds.len() as f64)
}

/// Whether the instance carries a forced crowd-control proc named "Ragdoll" (03 E-3.13 first bullet, 03 §4.2; 02
/// §4.7.2): the strike's or heavy's `cc` on its melee hit record (`MeleeHit.cc`, added by T16 for request R-T14-4 of
/// CONTRACTS.md "T14"). The weapon data's forced crowd control (`ForcedProcs` names that are not statuses) has no field
/// in the bundle yet, so a ranged record carries none; the ragdoll by a LIF proc on a Lifted target is read from the
/// procs.
pub fn forced_ragdoll(out: &InstanceOutcome) -> bool {
    out.inst
        .shot
        .melee
        .is_some_and(|m| m.cc.has(wfd_model::CrowdControl::Ragdoll))
}

/// The snapshot of an added stack of s with seed `h_aff` (E-4.20): E^dot for TOX and ELE only, no "+1"; Blast
/// stacks take H = H_aff.
fn added_snap(
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    s: StatusType,
    h_aff: f64,
    k: f64,
    t: f64,
) -> ProcSnapshot {
    let i = s.index();
    let elem_dot = match s {
        StatusType::TOX | StatusType::ELE if k > 0.0 => ra.status.dot_k[i] / k - 1.0,
        _ => 0.0,
    };
    if s == StatusType::BLA {
        return ProcSnapshot {
            seed: h_aff,
            elem_dot: 0.0,
            f_tick: 0.0,
            a_sd: 0.0,
            a_sd_type: 0.0,
            v_sd: 1.0,
            m_og: ra.m_og,
            t_proc: t,
            ticks: 0,
            mbd: h_aff,
            plus_one: false,
        };
    }
    ProcSnapshot {
        seed: h_aff,
        elem_dot,
        f_tick: ra.faction,
        a_sd: ra.status.a_sd,
        a_sd_type: ra.status.a_sd_type[i],
        v_sd: out.v_sd,
        m_og: ra.m_og,
        t_proc: t,
        ticks: crate::status::rules::tick_count(crate::status::rules::sd_eff(
            ra.status.sd,
            ra.status.sd_type[i],
        )),
        mbd: h_aff,
        plus_one: false,
    }
}

impl MechanicEv for StackPresentStatuses {
    /// The DoTs of the added stacks: weight `N·P(trigger)·P(s present)`, seed E[H_aff] from this weapon's own expected
    /// proc MBDs, `mbd_base(ra)·E[c]·Part` (E-4.20 EV: single source in the default scenario; no CO term, no G).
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
        let Some(trig) = ev_trigger(cx, inst, ra, st, out) else {
            return;
        };
        let avg = mbd_base(ra) * out.mean_c() * out.part.factor;
        let h_aff: f64 =
            SEEDED.iter().map(|s| p_present(st, *s) * avg).sum::<f64>() * (1.0 + ra.faction);
        let n = inst.magnitude.max(0.0);
        for s in SEEDED.iter().chain([StatusType::BLA].iter()) {
            let x = n * trig * p_present(st, *s);
            if x <= 0.0 || cx.cs.enemy.immune.has(*s) {
                continue;
            }
            let k = crate::status::rules::k_dot(&cx.stage, *s);
            acc.dots.push(DotReg {
                status: *s,
                weight: x,
                snap: added_snap(ra, out, *s, h_aff, k, st.t),
            });
        }
    }

    /// E-4.20 EV: per trigger, `N·P(n_s ≥ 1)` new stacks of every status s.
    fn ev_procs(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    ) {
        let Some(trig) = ev_trigger(cx, inst, ra, st, out) else {
            return;
        };
        let n = inst.magnitude.max(0.0);
        for s in StatusType::ALL {
            if cx.cs.enemy.immune.has(*s) {
                continue;
            }
            let pres = p_present(st, *s);
            if pres > 0.0 {
                add_mass(procs, *s, n * trig * pres, trig * pres);
            }
        }
    }
}

/// The trigger of E-4.20 for one instance, from the probability that the instance delivers each trigger: `q_s` for
/// the statuses of `statuses` it inflicts and `q_rag` for a ragdoll entry (03 E-3.13), with `lifted` the probability
/// that the target is Lifted before it. A LIF proc on a Lifted target ends Lifted and ragdolls instead of lifting (03
/// §8.9), so it counts only as a ragdoll, and not at all on a target immune to ragdoll. Returns P(trigger).
fn trigger_prob(
    p: &StackPresentStatusesParams,
    pres: &[f64; wfd_model::N_ST],
    lifted: f64,
    ragdoll_ok: bool,
    forced_rag: f64,
) -> f64 {
    let lif = pres[StatusType::LIF.index()];
    let mut q_lif = 0.0;
    if p.statuses.has(StatusType::LIF) {
        q_lif += lif * (1.0 - lifted);
    }
    let mut q_rag = 0.0;
    if p.ragdoll && ragdoll_ok {
        q_rag = 1.0 - (1.0 - lif * lifted) * (1.0 - forced_rag);
    }
    let none_other: f64 = StatusType::ALL
        .iter()
        .filter(|s| **s != StatusType::LIF && p.statuses.has(**s))
        .map(|s| 1.0 - pres[s.index()])
        .product();
    let none = none_other * (1.0 - (q_lif + q_rag).min(1.0));
    (1.0 - none).clamp(0.0, 1.0)
}

/// EV trigger probability: a melee weapon hit that delivers a trigger status (the instance's expected presence of KND
/// or LIF, with Lifted before it from `PointState`) or a ragdoll (03 E-3.13; not on `cc_immune` targets), never in the
/// overguard view. The Frozen rule ("a Cold-frozen target only by Ragdoll") is not applied in EV: the point state
/// holds no Frozen probability.
fn ev_trigger(
    cx: &EvalCtx,
    inst: &MechInst,
    ra: &ResolvedAttack,
    st: &PointState,
    out: &InstanceOutcome,
) -> Option<f64> {
    let Mechanic::StackPresentStatuses(p) = &inst.mechanic else {
        return None;
    };
    if ra.melee.is_none() || !is_weapon_hit(out.inst.kind) || st.og_present {
        return None;
    }
    let (_, pres) = expected_procs(out);
    let cc_immune = cx.cs.enemy.flags.contains(wfd_model::EnemyFlags::CC_IMMUNE);
    let ragdoll_ok = !ragdoll_immune(cc_immune, st.og_present);
    let lifted = p_present(st, StatusType::LIF);
    let forced = f64::from(u8::from(forced_ragdoll(out)));
    let t = trigger_prob(p, &pres, lifted, ragdoll_ok, forced);
    (t > 0.0).then_some(t)
}

impl MechanicMc for StackPresentStatuses {
    /// E-4.20 in MC: the trigger against σ_S, then N stacks of every present status with the averaged seed.
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &mut McState,
        ev: &McEvent,
        out: &InstanceOutcome,
        _rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Mechanic::StackPresentStatuses(p) = &inst.mechanic else {
            return;
        };
        if ra.melee.is_none() || !is_weapon_hit(out.inst.kind) {
            return;
        }
        let og = st.og_view || st.pools.og > 0.0;
        if og || count(st) == 0 {
            return;
        }
        let lifted = st.single[SingleStatus::Lif as usize].is_some();
        let inflicts = |s: StatusType| carried(out, sink, s) > 0 && deliverable(cx, st, s);
        let cc_immune = cx.cs.enemy.flags.contains(wfd_model::EnemyFlags::CC_IMMUNE);
        // 03 E-3.13: a ragdoll entry (a forced "Ragdoll" proc, or a LIF proc on a Lifted target) on a target that
        // allows it.
        let ragdoll = p.ragdoll
            && !ragdoll_immune(cc_immune, og)
            && (forced_ragdoll(out) || (inflicts(StatusType::LIF) && lifted));
        // A LIF proc on a Lifted target inflicts no Lifted (03 §8.9).
        let cc = StatusType::ALL
            .iter()
            .any(|s| p.statuses.has(*s) && inflicts(*s) && !(*s == StatusType::LIF && lifted));
        let frozen = st.frozen_until.is_some();
        if !(ragdoll || (cc && !frozen)) {
            return;
        }
        let mut sum = 0.0;
        for s in SEEDED {
            if present(st, s)
                && let Some(a) = avg_seed(st, s)
            {
                sum += a;
            }
        }
        let h_aff = sum * (1.0 + ra.faction);
        let n = inst.magnitude.round().clamp(0.0, f64::from(u8::MAX)) as u8;
        if n == 0 {
            return;
        }
        for s in StatusType::ALL {
            if !present(st, *s) {
                continue;
            }
            let k = crate::status::rules::k_dot(&cx.stage, *s);
            let snap = added_snap(ra, out, *s, h_aff, k, ev.t);
            sink.procs
                .push(proc_apply(cx, ra, out, *s, n, Some(snap), 0.0));
        }
    }

    /// No draws.
    fn mechanic_ids(&self, _inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        SmallVec::new()
    }
}

impl MechanicImpl for StackPresentStatuses {}
