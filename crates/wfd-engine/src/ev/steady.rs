//! Steady metrics (08 E-8.13, E-8.14): the steady fixed point (warning `ev.steady.no_convergence` at n = 200),
//! `dps_burst`, `dps_sustained` via the duty ρ, the Heat window means `H_burst`, `H_sust`. Owner: T15a.
//!
//! The steady period of a unit ([`Period`]: one shot of a constant-rate attack, a burst, a DUPLEX press and release,
//! the melee period of 07 E-7.37) repeats from an infinite past; each consumer reads its live counts over the earlier
//! events of that periodic list at its arrival (A-10; E-8.4 on the 1 µs grid of E-8.0a), the Heat strip law by E-8.5
//! and E-8.6 on the same list, and the per-event quantities solve the joint fixed point of E-8.13. DoT damage follows
//! Little's law (08 §5.7): each registered proc's ticks at their offsets, with the tick-time state of the periodic list,
//! the two-time CO expectations of E-8.9 step 4b and the survival R_s(m) of E-8.11. The Heat pool means `H_burst` and
//! `H_sust` are window walks of E-8.8 on the uninterrupted and real schedules (T15b's `ev::heat`): [`SteadyView`]
//! carries `heat_pending` for an attack with Heat procs until T15b fills `h` through [`SteadyView::with_heat`].
//!
//! The arrival state also carries ρ_RAG (E-8.27), the conditions' steady states (04 E-4.9, 08 E-8.15b), the
//! schedule-driven means of 06 §10.4 ([`ShotMeans`]) and, for flat armor strips, the window mean of E-8.13. With an
//! [`AttackSource`] the evaluator splits the attack's gates and switches (engine.md §7.4, 08 E-8.9 step 4c) and applies
//! the dynamic terms of the rows neither L3 nor the kernel applies by re-resolving the attack with their expectations
//! (08 §5.10) inside the fixed point ([`steady_build`]).

use smallvec::SmallVec;
use wfd_model::message::EngineKey;
use wfd_model::{AttackIdx, N_ST, StatKey, StatusType, View};

use crate::compile::{CompiledScenario, CondKind};
use crate::ev::dot::ProcCount;
use crate::ev::joint::HeatDist;
use crate::ev::kernel::{
    ChildUnit, EvState, EventEv, InstanceSpec, InstanceSummary, MAX_COND_VARS, PointState,
    event_unit, fresh_point, kernel_row, mix_events, tick_side, var_mean,
};
use crate::ev::opt_kernel::{BuildPoint, Workspace};
use crate::ev::poisson::LiveCount;
use crate::mechanics::MechInst;
use crate::resolve::{GateAssign, ResolvedAttack};
use crate::schedule::{CycleStats, ShotFlags, ShotRec, SteadyMeans, grid};
use crate::spec_constants::{
    EV_STEADY_DAMP_FROM, EV_STEADY_MAX_ITER, EV_STEADY_TOL, TIME_GRID_PER_S,
};
use crate::state::StateVar;
use crate::stats::{Coeff, StatVec, to_fixed};
use crate::status::CAP_UNBOUNDED;
use crate::status::rules::{duration, heat_down_interval, heat_up_interval, sd_eff};
use crate::{Engine, EvalCtx};

/// One consumer of a steady period: its offset in the period and its shot record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    /// Offset in [0, T_per) (s).
    pub offset: f64,
    /// The shot (or melee hit) record.
    pub shot: ShotRec,
}

/// The steady period of a unit (08 E-8.13): the slots of one period in processing order (08 §4.3) and its length.
#[derive(Debug, Clone, PartialEq)]
pub struct Period {
    /// T_per (s).
    pub t_per: f64,
    /// The slots of one period.
    pub slots: SmallVec<[Slot; 4]>,
}

impl Period {
    /// One shot per period (constant-rate ranged attacks, T_per = 1/EFR).
    pub fn one(t_per: f64, shot: ShotRec) -> Period {
        let mut slots = SmallVec::new();
        slots.push(Slot { offset: 0.0, shot });
        Period { t_per, slots }
    }

    /// The period of a ranged attack from its steady cycle (08 E-8.13): BURST one burst of BC shots spaced by BD,
    /// T_per = BC/EFR; DUPLEX a press and a release at the same time, T_per = 2/EFR; otherwise one shot, T_per = 1/EFR.
    /// `None` without a rate (gauge-gated attacks, 06 E-6.26).
    pub fn of_ranged(ra: &ResolvedAttack, cycle: &CycleStats) -> Option<Period> {
        let efr = cycle.efr;
        if efr.is_nan() || efr <= 0.0 || !efr.is_finite() || ra.firing.gauge_gated {
            return None;
        }
        let mut shot = blank_shot(ra);
        shot.rate = efr;
        let f = &ra.firing;
        match f.trigger {
            wfd_model::Trigger::Duplex => {
                let mut press = shot;
                press.burst_pos = 0;
                let mut release = shot;
                release.burst_pos = 1;
                release.index = 1;
                release.flags = ShotFlags::RELEASE;
                Some(Period {
                    t_per: 2.0 / efr,
                    slots: smallvec::smallvec![
                        Slot {
                            offset: 0.0,
                            shot: press
                        },
                        Slot {
                            offset: 0.0,
                            shot: release
                        },
                    ],
                })
            }
            _ if f.burst_count > 1 => {
                let bc = u32::from(f.burst_count);
                let mut slots = SmallVec::new();
                for k in 0..bc {
                    let mut s = shot;
                    s.index = k;
                    s.burst_pos = k as u16;
                    let t = f64::from(k) * f.burst_delay;
                    s.fire = t;
                    s.hit = t;
                    slots.push(Slot { offset: t, shot: s });
                }
                Some(Period {
                    t_per: f64::from(bc) / efr,
                    slots,
                })
            }
            _ => Some(Period::one(1.0 / efr, shot)),
        }
    }

    /// The melee period of 07 E-7.37 ([`crate::schedule::melee::MeleeSteady`]): the hits of `[τ_first, τ_repeat)`
    /// (one loop for the closed form) with their offsets. `None` when no period exists.
    pub fn of_melee(st: &crate::schedule::melee::MeleeSteady) -> Option<Period> {
        let (first, rep) = st.period?;
        let t_per = rep - first;
        if t_per.is_nan() || t_per <= 0.0 {
            return None;
        }
        let (gf, gr) = (grid(first), grid(rep));
        let mut slots = SmallVec::new();
        for s in &st.schedule.shots {
            let g = grid(s.hit);
            if g >= gf && g < gr {
                slots.push(Slot {
                    offset: s.hit - first,
                    shot: *s,
                });
            }
        }
        Some(Period { t_per, slots })
    }

    /// The number of occurrences of slot `j` (at times `o_j + k·T_per`, k ∈ ℤ, on the grid of 08 E-8.0a) in the open
    /// interval (lo, hi) of grid times, plus those at `hi` itself when `at_hi` (an earlier slot of the same time, 08
    /// §4.3). `lo` = `i64::MIN` is unbounded below.
    pub fn count(&self, j: usize, lo: i64, hi: i64, at_hi: bool) -> u32 {
        if lo == i64::MIN {
            return u32::MAX;
        }
        let t = self.t_per;
        let o = self.slots[j].offset;
        let at = |k: i64| grid(o + k as f64 * t);
        let inside_hi = |g: i64| g < hi || (at_hi && g == hi);
        // The smallest k above lo and the largest k inside hi, from the real-valued bounds, corrected on the grid.
        let mut k_min = ((lo as f64 / TIME_GRID_PER_S - o) / t).floor() as i64;
        while at(k_min) <= lo {
            k_min += 1;
        }
        while at(k_min - 1) > lo {
            k_min -= 1;
        }
        let mut k_max = ((hi as f64 / TIME_GRID_PER_S - o) / t).ceil() as i64;
        while !inside_hi(at(k_max)) {
            k_max -= 1;
        }
        while inside_hi(at(k_max + 1)) {
            k_max += 1;
        }
        u32::try_from((k_max - k_min + 1).max(0)).unwrap_or(u32::MAX)
    }
}

/// A blank ranged shot record of `ra` at t = 0.
fn blank_shot(ra: &ResolvedAttack) -> ShotRec {
    ShotRec {
        attack: ra.attack,
        index: 0,
        cycle_start: 0.0,
        fire: 0.0,
        hit: 0.0,
        mag: 1,
        mag_index: 0,
        ammo_before: 1.0,
        ammo_after: 0.0,
        cost: ra.firing.ammo_cost,
        flags: ShotFlags::default(),
        burst: 0,
        burst_pos: 0,
        spool_index: 0,
        rate: ra.firing.efr,
        pellets: 1.0,
        peacemaker_burst: 0,
        ramp: 1.0,
        strike_mult: 1.0,
        combo: 0.0,
        weight: 1.0,
        melee: None,
    }
}

/// The per-event quantities of one slot that the arrival state reads (08 E-8.2, E-8.13 fixed-point vector x).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventCounts {
    /// η_{s,e}.
    pub eta: [f64; N_ST],
    /// π_{s,e}.
    pub pi: [f64; N_ST],
    /// c_{s,e}.
    pub certain: [f64; N_ST],
    /// r_e of 08 E-8.27: the probability that the event enters RAG in its P4b (a Lifted proc while the target is Lifted;
    /// the forced "Ragdoll" procs of weapon and stance data are not in the bundle yet, R-T14-4, R-T15a-8).
    pub rag_in: f64,
}

impl EventCounts {
    /// The quantities of `ev` evaluated at the arrival state `st` (r_e reads P_LIF there, E-8.27; 0 when the target
    /// cannot be ragdolled: `rag_ok` false on `cc_immune` targets and in the `overguard` view, 03 E-3.13).
    fn of(cx: &EvalCtx, shot: &ShotRec, ev: &EventEv, st: &EvState, rag_ok: bool) -> EventCounts {
        // E-8.27: r = 1 − (1 − r_forced)·(1 − A_LIF·P_LIF), the forced part from the strike's `MeleeHit.cc` (R-T15a-8,
        // `ev::window_exact::forced_ragdoll`; T15b).
        let rag_in = if rag_ok {
            let lif = (ev.lif * st.presence(StatusType::LIF)).clamp(0.0, 1.0);
            let forced = crate::ev::window_exact::forced_ragdoll(cx, shot, ev);
            1.0 - (1.0 - forced) * (1.0 - lif)
        } else {
            0.0
        };
        EventCounts {
            eta: ev.eta,
            pi: ev.pi,
            certain: ev.certain,
            rag_in,
        }
    }

    /// The sustained thinning of 08 E-8.13: every event kept with probability ρ (η → ρη, π → ρπ, r → ρr; certain procs
    /// become random with mean ρ·c).
    fn thinned(&self, rho: f64) -> EventCounts {
        if rho >= 1.0 {
            return *self;
        }
        let mut o = *self;
        for s in 0..N_ST {
            o.eta[s] *= rho;
            o.pi[s] *= rho;
            o.certain[s] = 0.0;
        }
        o.rag_in *= rho;
        o
    }

    /// The components of x in a fixed order (η, π, c per status, then r).
    fn components(&self) -> impl Iterator<Item = f64> + '_ {
        self.eta
            .iter()
            .chain(self.pi.iter())
            .chain(self.certain.iter())
            .copied()
            .chain(std::iter::once(self.rag_in))
    }

    fn components_mut(&mut self) -> impl Iterator<Item = &mut f64> + '_ {
        self.eta
            .iter_mut()
            .chain(self.pi.iter_mut())
            .chain(self.certain.iter_mut())
            .chain(std::iter::once(&mut self.rag_in))
    }

    /// The largest relative change of a component (E-8.13: |x⁽ⁿ⁺¹⁾ − x⁽ⁿ⁾| ≤ tol·max(1, |x⁽ⁿ⁺¹⁾|)).
    fn max_change(&self, next: &EventCounts) -> f64 {
        self.components()
            .zip(next.components())
            .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
            .fold(0.0, f64::max)
    }

    /// The update of 08 E-8.13 per component: `next`, or the damped `(x + next)/2` for a component whose iteration is
    /// not monotone (its update changed sign since the previous step: a coupling that does not only raise rates) from
    /// n = 50 on. `dx` holds the previous updates and receives the new ones.
    fn step(&mut self, next: &EventCounts, dx: &mut EventCounts, damp: bool) {
        for ((x, n), d) in self
            .components_mut()
            .zip(next.components())
            .zip(dx.components_mut())
        {
            let upd = n - *x;
            let flip = upd * *d < 0.0;
            *d = upd;
            *x = if damp && flip { 0.5 * (*x + n) } else { n };
        }
    }

    const ZERO: EventCounts = EventCounts {
        eta: [0.0; N_ST],
        pi: [0.0; N_ST],
        certain: [0.0; N_ST],
        rag_in: 0.0,
    };
}

/// The durations of the statuses of `ra` on the grid (03 E-3.1 with the attack's SD; MIC and rows without a duration:
/// `i64::MAX`, a proc that never expires).
pub fn durations_us(cx: &EvalCtx, ra: &ResolvedAttack) -> [i64; N_ST] {
    let mut d = [i64::MAX; N_ST];
    for s in StatusType::ALL {
        let i = s.index();
        let x = duration(&cx.stage, *s, sd_eff(ra.status.sd, ra.status.sd_type[i]));
        d[i] = if x.is_finite() { grid(x) } else { i64::MAX };
    }
    d
}

/// The live count of status `s` at grid time `at` over the occurrences of the period with grid time in (at − D, at)
/// (plus those at `at` that precede the consumer, `at_slots`: the slots j < i of the consumer's own time; 08 E-8.4) and
/// at or after `from` (`None`: every earlier occurrence; else the conditional count of E-8.9 step 4b without the
/// seed's window `W_g`), with the external stacks and the cap of the view.
///
/// A status that never expires (`d_us = i64::MAX`, no duration in the rules: 03 E-3.1) has had infinitely many
/// occurrences from the infinite past of A-10 once π > 0: it is represented by its presence only (Z = Π(1 − π)^∞ = 0),
/// at the cap when the cap is finite (the limit of min(cap, N) as N → ∞), else as one certain proc (its mean is
/// infinite; consumers read its presence). Under `from` only the occurrences in [t_seed, at) count, as for any status.
#[allow(clippy::too_many_arguments)]
fn live_at(
    per: &Period,
    x: &[EventCounts],
    s: usize,
    d_us: i64,
    at: i64,
    before_slot: Option<usize>,
    from: Option<(i64, usize)>,
    n_ext: u8,
    cap: u8,
) -> LiveCount {
    let mut c = 0.0;
    let mut mu = 0.0;
    let mut z = 1.0;
    let permanent = d_us == i64::MAX;
    let mut forever = false;
    for (j, xj) in x.iter().enumerate() {
        if xj.pi[s] <= 0.0 && xj.eta[s] <= 0.0 {
            continue;
        }
        let at_hi = before_slot.is_some_and(|i| j < i);
        let k = match (permanent, from) {
            (true, None) => {
                forever |= xj.pi[s] > 0.0;
                continue;
            }
            (true, Some((t0, i0))) => {
                // Occurrences in [t0, at) without those at t0 that precede the seed's slot.
                let all = per.count(j, t0 - 1, at, at_hi);
                all.saturating_sub(per.count(j, t0 - 1, t0, j < i0))
            }
            (false, None) => per.count(j, at - d_us, at, at_hi),
            (false, Some((t0, i0))) => {
                // Only the occurrences at or after the seed's event (t0, slot i0): drop those before it.
                let lo = at - d_us;
                per.count(j, lo, at, at_hi)
                    .saturating_sub(per.count(j, lo, t0, j < i0))
            }
        };
        if k == 0 {
            continue;
        }
        let kf = f64::from(k);
        c += kf * xj.certain[s];
        mu += kf * (xj.eta[s] - xj.certain[s]).max(0.0);
        z *= libm::pow(1.0 - xj.pi[s], kf);
    }
    if forever {
        let n = if cap == CAP_UNBOUNDED {
            1
        } else {
            u32::from(cap)
        };
        return LiveCount {
            certain: n,
            mu: 0.0,
            z: 0.0,
            n_ext,
            cap,
        };
    }
    LiveCount {
        certain: c.round() as u32,
        mu,
        z,
        n_ext,
        cap,
    }
}

/// E-8.6 for a consumer at grid time `tau` (after P1 at τ) over Heat events `(t̂, π)` in processing order, those
/// before the consumer only (08 §4.3): the strip-counter law split into its live and dead parts. `d`, `h_up`, `h_dn`
/// in µs. Every episode ends at k_h = 4 (an episode lasts D ≥ 4·h_up). Exact under A-1 (TV-08-07).
#[allow(clippy::needless_range_loop)] // E-8.6's event indices
pub fn strip_counter(events: &[(i64, f64)], tau: i64, d: i64, h_up: i64, h_dn: i64) -> HeatDist {
    let n = events.len();
    // Z over an index range (events sorted by time and order).
    let z_set = |f: &dyn Fn(usize) -> bool| -> f64 {
        let mut z = 1.0;
        for (g, (_, pi)) in events.iter().enumerate() {
            if f(g) {
                z *= 1.0 - pi;
            }
        }
        z
    };
    // P_H(τ) = 1 − Z({e < τ : t_e > τ − D}).
    let p_h = 1.0 - z_set(&|g| events[g].0 > tau - d);
    // ω_f: the episode whose last proc is f ends at t_f + D.
    let omega = |f: usize| -> f64 {
        let tf = events[f].0;
        events[f].1 * z_set(&|g| g > f && events[g].0 < tf + d)
    };
    // ι_e and the k0 law of an ignition at e.
    let ign = |e: usize| -> f64 {
        let te = events[e].0;
        events[e].1 * z_set(&|g| g < e && events[g].0 > te - d)
    };
    let k0_law = |e: usize| -> [f64; 5] {
        let te = events[e].0;
        let mut law = [0.0; 5];
        let mut pos = 0.0;
        for f in 0..e {
            let ef = events[f].0 + d;
            if ef <= te && te - ef < 4 * h_dn {
                let p = omega(f) * z_set(&|g| g < e && events[g].0 >= ef) * events[e].1;
                let k0 = 4 - ((te - ef) / h_dn) as usize;
                law[k0] += p;
                pos += p;
            }
        }
        law[0] += ign(e) - pos;
        law
    };
    let mut live = [0.0; 5];
    let mut young = 0.0;
    for e in 0..n {
        let te = events[e].0;
        // "each ignition event e < τ" in the order of 08 §4.3: the events passed precede the consumer, so one at τ
        // itself (an instant burst before it) is a young episode at k0 (T15b, CONTRACTS.md "T15b").
        if te <= tau && tau - te < 4 * h_up {
            let law = k0_law(e);
            for (k0, p) in law.iter().enumerate() {
                let x = (k0 + ((tau - te) / h_up) as usize).min(4);
                live[x] += p;
                young += p;
            }
        }
    }
    live[4] += p_h - young;
    let mut dead = [0.0; 5];
    let mut dead_sum = 0.0;
    for f in 0..n {
        let ef = events[f].0 + d;
        if ef <= tau && tau - ef < 4 * h_dn {
            let p = omega(f) * z_set(&|g| events[g].0 >= ef && events[g].0 < tau);
            let x = 4 - ((tau - ef) / h_dn) as usize;
            dead[x] += p;
            dead_sum += p;
        }
    }
    dead[0] += (1.0 - p_h) - dead_sum;
    HeatDist { live, dead }
}

/// E-8.7 (reference): the steady strip-counter law of a continuous-time Poisson Heat stream of rate λ (TV-08-08), live
/// and dead parts.
pub fn steady_strip(lambda: f64, d: f64, h_up: f64, h_dn: f64) -> HeatDist {
    let p_dead = libm::exp(-lambda * d);
    let r_ign = lambda * p_dead;
    let w = |j: f64| libm::exp(-lambda * j * h_dn) - libm::exp(-lambda * (j + 1.0) * h_dn);
    let steps = f64::from(crate::spec_constants::HEAT_STRIP_STEPS);
    let w0 = libm::exp(-lambda * steps * h_dn);
    let mut dead = [0.0; 5];
    for j in 0..4 {
        dead[4 - j] = p_dead * w(j as f64);
    }
    dead[0] = p_dead * w0;
    // W(c): the weight of k0 = c.
    let big_w = |c: usize| if c == 0 { w0 } else { w((4 - c) as f64) };
    let mut live = [0.0; 5];
    let mut acc = 0.0;
    for (y, l) in live.iter_mut().enumerate().take(4) {
        let s: f64 = (0..=y).map(big_w).sum();
        *l = r_ign * h_up * s;
        acc += *l;
    }
    live[4] = (1.0 - p_dead) - acc;
    HeatDist { live, dead }
}

/// Stage adapter `heat_strip_counter` (08 E-8.7 steady, E-8.6 window; T15a, CONTRACTS.md "T15a"; P3-5: one entry).
/// Steady: `{ lambda, d, h_up, h_dn }` → `{ p_kh, dead, live, e_strip }`. Window: `{ d, h_up, h_dn, events: [[t, η], …],
/// tau }` (per-event Poisson Heat counts, π = 1 − e^{−η}, E-8.2) → `{ p_kh, dead, live, e_strip, p_h }`.
pub fn stage_heat_strip_counter(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::stage_registry::{as_num, bad, num, only};
    use serde_json::json;
    only(
        v,
        "heat_strip_counter",
        &["lambda", "d", "h_up", "h_dn", "events", "tau"],
    )?;
    let d = num(v, "d")?;
    let (h_up, h_dn) = (num(v, "h_up")?, num(v, "h_dn")?);
    let h = if let Some(evs) = v.get("events") {
        let list = evs.as_array().ok_or_else(|| bad("events: a list"))?;
        let mut parsed = Vec::with_capacity(list.len());
        for e in list {
            let a = e.as_array().ok_or_else(|| bad("events: [t, η] pairs"))?;
            let t = as_num(a.first().ok_or_else(|| bad("t"))?, "t")?;
            let eta = as_num(a.get(1).ok_or_else(|| bad("η"))?, "η")?;
            parsed.push((grid(t), -libm::expm1(-eta)));
        }
        let tau = grid(num(v, "tau")?);
        let before: Vec<(i64, f64)> = parsed.into_iter().filter(|(t, _)| *t < tau).collect();
        strip_counter(&before, tau, grid(d), grid(h_up), grid(h_dn))
    } else {
        steady_strip(num(v, "lambda")?, d, h_up, h_dn)
    };
    Ok(json!({
        "p_kh": h.strip(), "dead": h.dead, "live": h.live, "e_strip": h.e_strip(), "p_h": h.presence(),
    }))
}

/// The steady state of one consumer slot: its [`EvState`] and the arrival counts K_s of its own slot (08 E-8.13).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arrival {
    /// The state.
    pub state: EvState,
    /// K_s: earlier occurrences of the consumer's own slot inside the window of s (for a one-shot period the arrival
    /// count of 08 §13 and TV-08-32).
    pub own: [u32; N_ST],
}

/// The schedule-driven steady means one steady view applies (08 E-8.13 "schedule-driven factors: steady means of 06
/// §10.4"; E-8.14): `dps_burst` with the beam ramp at 1, Kohm pellets at P_max, `dps_sustained` with η_rmp and
/// η_pel·P_max; both with the first/last-shot fractions, Peacemaker at its steady burst (M_pm = 2.5) and the
/// sniper-combo window mean η_snp of 06 E-6.16a.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShotMeans {
    /// The beam ramp level of every shot (1, or η_rmp; 06 E-6.15).
    pub ramp: f64,
    /// The Kohm base pellets n_k of every shot (P_max, or η_pel·P_max; 06 E-6.18); `None` for other attacks.
    pub kohm_pellets: Option<f64>,
    /// First shots per magazine / N_mag (η_1st = 1 + b_first·this): the probability that a steady shot carries the
    /// first-shot mark.
    pub first: f64,
    /// Last shots per magazine / N_mag.
    pub last: f64,
    /// b_pm of every shot (Peacemaker at `max_bursts`: M_pm = 1 + step·max_bursts, 06 E-6.19; 0 otherwise).
    pub peacemaker_burst: u32,
    /// η_snp (06 E-6.16a, §10.4; 1 without a sniper combo).
    pub sniper: f64,
}

impl ShotMeans {
    /// No schedule-driven factor (melee periods, the stage adapters).
    pub const NONE: ShotMeans = ShotMeans {
        ramp: 1.0,
        kohm_pellets: None,
        first: 0.0,
        last: 0.0,
        peacemaker_burst: 0,
        sniper: 1.0,
    };

    /// The means of a ranged attack's `dps_burst` (`sustained` false) or `dps_sustained` view from its steady cycle's
    /// means (06 §10.4) and η_snp.
    pub fn ranged(ra: &ResolvedAttack, m: &SteadyMeans, sniper: f64, sustained: bool) -> ShotMeans {
        let s = &ra.firing.sched;
        let p_max = f64::from(s.kohm_max_pellets);
        ShotMeans {
            ramp: if sustained { m.ramp } else { 1.0 },
            kohm_pellets: (p_max > 0.0).then_some(if sustained {
                m.pellets * p_max
            } else {
                p_max
            }),
            first: m.first.clamp(0.0, 1.0),
            last: m.last.clamp(0.0, 1.0),
            peacemaker_burst: s.peacemaker.map_or(0, |p| u32::from(p.max_bursts)),
            sniper,
        }
    }

    /// The shot record `shot` with these means applied (the marks are mixed by the evaluator).
    fn apply(&self, mut shot: ShotRec) -> ShotRec {
        if shot.melee.is_none() {
            shot.ramp = self.ramp;
            if let Some(n) = self.kohm_pellets {
                shot.pellets = n;
            }
            shot.peacemaker_burst = self.peacemaker_burst;
        }
        shot
    }
}

/// 06 E-6.16a, §10.4: η_snp, the pellet-weighted mean of M̄_snp,i over the shots of the window schedule [0, t_win]
/// (the same in `dps_burst` and `dps_sustained`): T-12 a fixed multiplier, T-38 not aiming 1, else the exact pmf of
/// [`sniper_pmf`] on the attack's schedule with its decays. 1 for an attack without a sniper combo.
pub fn sniper_mean(cx: &EvalCtx, ra: &ResolvedAttack) -> f64 {
    let Some(sn) = ra.firing.sched.sniper else {
        return 1.0;
    };
    if let Some(m) = sn.fixed {
        return m;
    }
    if !sn.aiming {
        return 1.0;
    }
    let t_win = cx.cs.window;
    let sched = crate::schedule::ranged_schedule(&cx.stage, ra, t_win);
    let hits: Vec<f64> = sched
        .shots
        .iter()
        .filter(|s| s.attack == ra.attack && grid(s.fire) <= grid(t_win))
        .map(|s| s.hit)
        .collect();
    if hits.is_empty() {
        return 1.0;
    }
    let sh = sniper_pmf(&hits, &sched.sniper_decay, ra.ms.max(0.0), sn.min);
    sh.iter().map(|s| s.pellet_weighted).sum::<f64>() / sh.len() as f64
}

/// What the steady evaluator re-resolves the attack from (engine.md §7.4; 08 §5.10, E-8.9 step 4c): the engine (L3),
/// the compiled scenario, the build point and the attack. With it the evaluator splits the attack's gates (L3's
/// `GateSet` with `GateAssign::Fixed`, and every class (c)/(u) switch the build's terms read, on/off with u_e) and
/// applies the expectations of the dynamic terms on the rows neither L3 nor the kernel applies (the `mult` groups, MS,
/// SC, SD, status damage, vulnerabilities, strips …) by re-resolving the attack with them added to their sums
/// (`StatVec::to_f64` doc: "dynamic terms are added to the sum x before the aggregate by the evaluators"). Addition
/// of T15a.
#[derive(Clone, Copy)]
pub struct AttackSource<'a> {
    /// The engine (bundle and rules).
    pub engine: &'a Engine<'a>,
    /// The compiled scenario.
    pub cs: &'a CompiledScenario,
    /// The build point.
    pub x: &'a BuildPoint<'a>,
    /// The attack.
    pub attack: AttackIdx,
}

impl AttackSource<'_> {
    fn k(&self) -> Option<usize> {
        self.x.attacks.iter().position(|a| *a == self.attack)
    }

    /// L3 of the attack for the gate resolution `assign` with the fixed-point deltas `deltas` (slot, 10^-9 units)
    /// added to the attack's stat vector.
    pub fn resolve(&self, assign: GateAssign, deltas: &[(u16, i64)]) -> ResolvedAttack {
        let Some(k) = self.k() else {
            return self
                .engine
                .resolve_point(self.cs, self.x, self.attack, assign);
        };
        if deltas.is_empty() {
            return self
                .engine
                .resolve_point(self.cs, self.x, self.attack, assign);
        }
        let mut sv: SmallVec<[StatVec; 2]> = self.x.sv.iter().copied().collect();
        if let Some(v) = sv.get_mut(k) {
            for (slot, d) in deltas {
                let x = &mut v.0[usize::from(*slot)];
                *x = x.wrapping_add(*d);
            }
        }
        let x = BuildPoint { sv: &sv, ..*self.x };
        self.engine.resolve_point(self.cs, &x, self.attack, assign)
    }

    /// The attack's mechanics with the magnitudes of `ra` (`mechanics::instances`).
    pub fn mechs(&self, ra: &ResolvedAttack) -> SmallVec<[MechInst; 4]> {
        match self.k().and_then(|k| self.x.mech.get(k)) {
            Some(m) => crate::mechanics::instances(self.engine.bundle(), self.cs, m, ra),
            None => SmallVec::new(),
        }
    }
}

/// The inputs of a steady evaluation of one unit on one view: the period, ρ (1 for `dps_burst`), the mechanics, the
/// schedule-driven means and, optionally, the attack's source for gate splitting and dynamic terms.
pub struct SteadyIn<'a> {
    /// The attack at its mean resolution (`GateAssign::Mean`): the period, durations and tick sides.
    pub ra: &'a ResolvedAttack,
    /// Its mechanics (`mechanics::instances`).
    pub mechs: &'a [MechInst],
    /// The period.
    pub period: &'a Period,
    /// The duty ρ (06 E-6.29): 1 for `dps_burst`, the cycle-average rate for `dps_sustained`.
    pub rho: f64,
    /// The view.
    pub view: View,
    /// The schedule-driven steady means of the view (06 §10.4).
    pub means: ShotMeans,
    /// The attack's source; `None`: no L3 gate is split (a gated attack warns `ev.approx.gate_split_limit`) and the
    /// dynamic terms of the rows the evaluator applies are not applied (the stage adapters and pure tests).
    pub src: Option<AttackSource<'a>>,
    /// The zero-delay children of the period's shots (08 §4.2, `ev::kernel::event_unit`): their instances and procs
    /// join every event; their damage is reported per child in [`SteadyView::children`] (the child unit of E-8.13 with
    /// T-22 off: "the parent's period, with n_child instances per parent shot"), not in the parent's `dps`.
    pub children: &'a [ChildUnit<'a>],
    /// The delayed children of the period's shots (R-T15a-12 (b); 06 E-6.24, §9.3 with a delay, 06 E-6.25 lingering
    /// ticks): each an event of its own at the parent slot's offset plus its delay, at the parent's rate with its own
    /// arrival state in the periodic list (08 E-8.13); their damage is reported in [`SteadyView::delayed`]. Addition of
    /// T15b.
    pub delayed: &'a [DelayedChild<'a>],
    /// The period's own shots are the unit's instances (false: a child-only unit with T-22 off, 08 §9, E-8.14: "T_per,
    /// ρ of the parent's firing attack; D_per holds only the child's own instances": the root's shots only place the
    /// child events, its own instances and procs are absent). Addition of T15b.
    pub root_member: bool,
}

/// A delayed child of the shots of a steady period (R-T15a-12 (b): "delayed children in the steady evaluation of a
/// unit, as events at the parent's rate with their own stationary arrival state"): its attack's context, resolution,
/// mechanics and expected instances per parent shot at this delay (06 E-6.24 with the T-41 fractions, as
/// `ev::group::UnitPrep::child_n`), and the delay after the parent's hit. A zero-delay child of a child-only unit is
/// one too (delay 0: its root's instances are absent). Addition of T15b.
#[derive(Clone, Copy)]
pub struct DelayedChild<'a> {
    /// The child unit (context, resolution, mechanics, expected instances per parent shot).
    pub unit: ChildUnit<'a>,
    /// The delay after the parent shot's hit (s, ≥ 0).
    pub delay: f64,
}

/// One slot of the extended steady period: a shot of the period (its index in [`SteadyIn::period`]) or a delayed
/// child's event (its index in [`SteadyIn::delayed`] and its parent slot).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlotKind {
    Root(usize),
    Child { q: usize, parent: usize },
}

impl<'a> SteadyIn<'a> {
    /// A steady input without means or source.
    pub fn new(
        ra: &'a ResolvedAttack,
        mechs: &'a [MechInst],
        period: &'a Period,
        rho: f64,
        view: View,
    ) -> SteadyIn<'a> {
        SteadyIn {
            ra,
            mechs,
            period,
            rho,
            view,
            means: ShotMeans::NONE,
            src: None,
            children: &[],
            delayed: &[],
            root_member: true,
        }
    }
}

/// The steady evaluation of one unit on one view at one ρ (08 E-8.13, E-8.14).
#[derive(Debug, Clone, PartialEq)]
pub struct SteadyView {
    /// The DPS: `ρ·D_per/T_per + Σ_s λ_s·L_s + h`.
    pub dps: f64,
    /// `ρ·D_per/T_per`.
    pub dps_direct: f64,
    /// `λ_s·L_s` per status (SLA, TOX, ELE, GAS, BLA).
    pub dps_dot: [f64; N_ST],
    /// D_per: the expected damage of one period's instances (direct, derived hits, copies).
    pub d_per: f64,
    /// The landed DoT of one period's procs per status (Little's law: λ_s·L_s·T_per/ρ).
    pub dot_per: [f64; N_ST],
    /// The per-slot events at the steady state.
    pub events: Vec<EventEv>,
    /// The arrival states of the slots.
    pub arrivals: Vec<Arrival>,
    /// The fixed point converged within 200 iterations (else `ev.steady.no_convergence` was warned).
    pub converged: bool,
    /// Iterations used.
    pub iterations: u32,
    /// The unit has Heat procs: `H_burst`/`H_sust` of E-8.14 are T15b's window walks (E-8.8); `h` holds them once
    /// [`SteadyView::with_heat`] is applied.
    pub heat_pending: bool,
    /// H_burst or H_sust of E-8.14 (the Heat window mean of this view; 0 until T15b's `ev::heat` fills it through
    /// [`SteadyView::with_heat`]).
    pub h: f64,
    /// Per zero-delay child of [`SteadyIn::children`]: its unit's steady DPS, `ρ·D_per,child/T_per` plus the landed
    /// DoT of its own procs (08 E-8.14 child unit, T-22 off).
    pub children: SmallVec<[f64; 2]>,
    /// Per delayed child of [`SteadyIn::delayed`]: its steady DPS, `ρ·D_per,child/T_per` plus the landed DoT of its
    /// events' procs (R-T15a-12 (b)). Addition of T15b.
    pub delayed: SmallVec<[f64; 2]>,
    /// The delayed children's events at the steady state: `(delay after the parent shot's hit (s), parent slot, delayed
    /// child, event)` (the Heat window means of E-8.14 place them on the schedule). Addition of T15b.
    pub child_events: Vec<(f64, usize, usize, EventEv)>,
    /// The arrival states of the delayed children's events (in the order of [`SteadyView::child_events`]). Addition
    /// of T15b.
    pub child_arrivals: Vec<Arrival>,
    /// The number of shots of one period (the period's own slots; `events` holds them only when the period's shots
    /// are the unit's instances, [`SteadyIn::root_member`]). Addition of T15b.
    pub slots: usize,
    /// T_per of the period.
    pub t_per: f64,
    /// The duty ρ of the view (1 for `dps_burst`).
    pub rho: f64,
}

impl SteadyView {
    /// The extension point of E-8.14's Heat term (T15b): sets `h` = H_burst or H_sust of this view (the EV Heat landed
    /// in [0, t_win] on the uninterrupted or real schedule over t_win) and adds it to `dps`; `heat_pending` clears. The
    /// Heat credit of `hit_infight` is `L_HEA = h/λ_HEA` per Heat proc (08 §10).
    pub fn with_heat(&mut self, h: f64) {
        self.dps += h - self.h;
        self.h = h;
        self.heat_pending = false;
    }

    /// λ_s of the steady state: procs of s per second (`r_per·η_s,per`, E-8.13).
    pub fn lambda(&self, s: StatusType, t_per: f64, rho: f64) -> f64 {
        let eta: f64 = self.events.iter().map(|e| e.eta[s.index()]).sum();
        if t_per > 0.0 { rho * eta / t_per } else { 0.0 }
    }
}

/// The caps of the view (03 E-3.2, 08 §4.5).
fn view_caps(ra: &ResolvedAttack, view: View) -> [u8; N_ST] {
    if view == View::Overguard {
        ra.status.caps_og
    } else {
        ra.status.caps
    }
}

/// The occurrence counts of every slot j inside the window of each status s before the arrival of slot i (08 E-8.4 on
/// the periodic list): computed once per period ([`Period::count`] on the grid), read at every iteration.
struct Windows {
    n: usize,
    /// `[i][s][j]`: occurrences of slot j in (o_i − D_s, o_i), plus those at o_i when j < i; `u32::MAX` for a status
    /// that never expires.
    win: Vec<u32>,
    /// `[i][s]`: K_s of slot i's own earlier occurrences.
    own: Vec<u32>,
    /// `[i][j]`: occurrences of slot j in (o_i − D_RAG, o_i) (E-8.27).
    rag: Vec<u32>,
}

impl Windows {
    fn new(per: &Period, d_us: &[i64; N_ST]) -> Windows {
        let n = per.slots.len();
        let mut win = vec![0u32; n * N_ST * n];
        let mut own = vec![0u32; n * N_ST];
        let mut rag = vec![0u32; n * n];
        let d_rag = grid(crate::spec_constants::RAGDOLL_DURATION);
        for i in 0..n {
            let at = grid(per.slots[i].offset);
            for s in 0..N_ST {
                for j in 0..n {
                    win[(i * N_ST + s) * n + j] = if d_us[s] == i64::MAX {
                        u32::MAX
                    } else {
                        per.count(j, at - d_us[s], at, j < i)
                    };
                }
                own[i * N_ST + s] = if d_us[s] == i64::MAX {
                    0
                } else {
                    per.count(i, at - d_us[s], at, false)
                };
            }
            for j in 0..n {
                rag[i * n + j] = per.count(j, at - d_rag, at, j < i);
            }
        }
        Windows { n, win, own, rag }
    }

    /// The live count of s at slot i's arrival from the per-event quantities `x` (E-8.3, E-8.4).
    fn live(&self, x: &[EventCounts], i: usize, s: usize, n_ext: u8, cap: u8) -> LiveCount {
        let mut c = 0.0;
        let mut mu = 0.0;
        let mut z = 1.0;
        let mut forever = false;
        for (j, xj) in x.iter().enumerate() {
            if xj.pi[s] <= 0.0 && xj.eta[s] <= 0.0 {
                continue;
            }
            let k = self.win[(i * N_ST + s) * self.n + j];
            if k == u32::MAX {
                forever |= xj.pi[s] > 0.0;
                continue;
            }
            if k == 0 {
                continue;
            }
            let kf = f64::from(k);
            c += kf * xj.certain[s];
            mu += kf * (xj.eta[s] - xj.certain[s]).max(0.0);
            z *= libm::pow(1.0 - xj.pi[s], kf);
        }
        if forever {
            return LiveCount {
                certain: if cap == CAP_UNBOUNDED {
                    1
                } else {
                    u32::from(cap)
                },
                mu: 0.0,
                z: 0.0,
                n_ext,
                cap,
            };
        }
        LiveCount {
            certain: c.round() as u32,
            mu,
            z,
            n_ext,
            cap,
        }
    }

    /// ρ_RAG at slot i's arrival (08 E-8.27 over the periodic list).
    fn rag(&self, x: &[EventCounts], i: usize) -> f64 {
        let mut z = 1.0;
        for (j, xj) in x.iter().enumerate() {
            let k = self.rag[i * self.n + j];
            if k > 0 && xj.rag_in > 0.0 {
                z *= libm::pow(1.0 - xj.rag_in.clamp(0.0, 1.0), f64::from(k));
            }
        }
        1.0 - z
    }
}

/// The arrival state of slot `i` (08 E-8.13, A-10) from the per-event quantities `x` (thinned already for ρ < 1), the
/// condition states and the expected flat strip `s_flat`.
#[allow(clippy::too_many_arguments)]
fn arrival(
    cx: &EvalCtx,
    inp: &SteadyIn,
    w: &Windows,
    x: &[EventCounts],
    i: usize,
    d_us: &[i64; N_ST],
    conds: &CondStates,
    s_flat: f64,
) -> Arrival {
    let per = inp.period;
    let ra = inp.ra;
    let caps = view_caps(ra, inp.view);
    let at = grid(per.slots[i].offset);
    let mut p: PointState = fresh_point();
    p.og_present = inp.view == View::Overguard;
    p.n_ext = ra.status.n_ext;
    p.t = per.slots[i].offset;
    p.cond_stacks = conds.stacks;
    p.switch_on = conds.switch_on;
    p.sniper_combo = inp.means.sniper;
    p.s_flat = s_flat;
    p.rag = w.rag(x, i);
    // `counter_bonus`: the steady hit counters, the input and throw counters of the slot's record (07 §7.5).
    p.counters = conds.counters;
    for m in inp.mechs {
        if let (wfd_model::Mechanic::CounterBonus(cp), Some(n)) = (&m.mechanic, m.mech_slot)
            && let Some(c) =
                crate::mechanics::counter_bonus::schedule_count(cp, m.rank, &per.slots[i].shot)
            && let Some(slot) = p.counters.get_mut(usize::from(n))
        {
            *slot = c;
        }
    }
    let mut live = [LiveCount::default(); N_ST];
    let mut own = [0u32; N_ST];
    for s in 0..N_ST {
        live[s] = w.live(x, i, s, ra.status.n_ext[s], caps[s]);
        p.mu[s] = live[s].mu;
        p.certain[s] = u8::try_from(live[s].certain).unwrap_or(u8::MAX);
        p.z[s] = live[s].z;
        own[s] = w.own[i * N_ST + s];
    }
    // Heat presence and strip at the arrival (E-8.5, E-8.6 on the periodic list).
    let heat = heat_at(cx, inp, x, at, Some(i), d_us, None);
    p.heat_present = heat.presence();
    p.heat_strip = heat.strip();
    let mut state = EvState::of(&p, ra, inp.view);
    state.live = live;
    state.heat = heat;
    Arrival { state, own }
}

/// The window W_HEA(t_e) of a DoT seed's two-time Heat factor (08 E-8.9 step 4b): the events of the periodic list in
/// (t_e − D_HEA, t_e), those at t_e before the seed's slot, and the earlier instances of the seed's own event, whose
/// presence `1 − sib_z` is taken out of the event's π.
#[derive(Debug, Clone, Copy, PartialEq)]
struct HeatSkip {
    t0: i64,
    i0: usize,
    sib_z: f64,
}

/// The Heat state at grid time `at` over the periodic list (E-8.5, E-8.6), consumers in P4 (`before_slot`) or P2; with
/// `skip` the conditional state of E-8.9 step 4b (π_f = 0 for the events f in W_HEA(t_e)).
fn heat_at(
    cx: &EvalCtx,
    inp: &SteadyIn,
    x: &[EventCounts],
    at: i64,
    before_slot: Option<usize>,
    d_us: &[i64; N_ST],
    skip: Option<HeatSkip>,
) -> HeatDist {
    let h = StatusType::HEA.index();
    if x.iter().all(|e| e.pi[h] <= 0.0) {
        return HeatDist::default();
    }
    let ra = inp.ra;
    let sd_star = sd_eff(ra.status.sd, ra.status.sd_type[h]);
    let (h_up, h_dn) = (
        grid(heat_up_interval(sd_star)),
        grid(heat_down_interval(sd_star)),
    );
    let d = d_us[h];
    let _ = cx;
    let lo = at - d - 4 * h_dn - 1;
    let per = inp.period;
    let mut evs: SmallVec<[(i64, usize, f64); 32]> = SmallVec::new();
    for (j, xj) in x.iter().enumerate() {
        if xj.pi[h] <= 0.0 {
            continue;
        }
        let o = per.slots[j].offset;
        let t = per.t_per;
        let k_lo = ((lo as f64 / TIME_GRID_PER_S - o) / t).floor() as i64 - 1;
        let k_hi = ((at as f64 / TIME_GRID_PER_S - o) / t).ceil() as i64 + 1;
        for k in k_lo..=k_hi {
            let g = grid(o + k as f64 * t);
            let before = g < at || (g == at && before_slot.is_some_and(|i| j < i));
            if g > lo && before {
                let mut pi = xj.pi[h];
                if let Some(sk) = skip {
                    let inside = (g > sk.t0 - d && g < sk.t0) || (g == sk.t0 && j < sk.i0);
                    if inside {
                        pi = 0.0;
                    } else if g == sk.t0 && j == sk.i0 && sk.sib_z > 0.0 {
                        pi = (1.0 - (1.0 - pi) / sk.sib_z).clamp(0.0, 1.0);
                    }
                }
                if pi > 0.0 {
                    evs.push((g, j, pi));
                }
            }
        }
    }
    evs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let list: SmallVec<[(i64, f64); 32]> = evs.iter().map(|(t, _, p)| (*t, *p)).collect();
    strip_counter(&list, at, d, h_up, h_dn)
}

/// One gate the steady evaluator splits (engine.md §7.4; 08 E-8.9 step 4c): its condition, its position in the
/// build's condition list and how a branch fixes it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SplitGate {
    id: u16,
    pos: Option<usize>,
    /// The full stack count of a class (b) gate (its on state, `resolve::point` `gate_on_value`); `None` otherwise.
    full: Option<f64>,
    switch: bool,
}

/// The cached resolution of one (branch, slot) for its dynamic deltas.
struct Cached {
    key: SmallVec<[(u16, i64); 4]>,
    ra: ResolvedAttack,
    mechs: SmallVec<[MechInst; 4]>,
}

/// The resolutions of one steady evaluation: the split gates (L3's first, in `GateSet` order, then the switches of the
/// build's terms), and per (branch mask, slot) the attack re-resolved with its expected dynamic deltas.
struct Branches {
    gates: SmallVec<[SplitGate; 4]>,
    /// The number of L3 gates (the low bits of a mask are `GateAssign::Fixed` bits).
    l3: usize,
    /// Whether the attack has dynamic terms the evaluator applies by re-resolution.
    deltas: bool,
    /// Whether a term reads the first/last-shot marks.
    marks: bool,
    cache: Vec<Option<Cached>>,
    slots: usize,
}

impl Branches {
    fn new(cx: &EvalCtx, inp: &SteadyIn, ws: &mut Workspace) -> Branches {
        let ra = inp.ra;
        let mut gates: SmallVec<[SplitGate; 4]> = SmallVec::new();
        let mut linearized = false;
        let gate_of = |id: u16| -> SplitGate {
            let pos = cx.conditions.iter().position(|c| *c == id);
            let kind = cx.cs.conditions.get(usize::from(id)).map(|c| &c.kind);
            SplitGate {
                id,
                pos,
                full: match kind {
                    Some(CondKind::Stacks(s)) => {
                        Some(s.stacks.as_ref().map_or(1.0, |m| f64::from(m.max.max(1))))
                    }
                    _ => None,
                },
                switch: matches!(kind, Some(CondKind::Switch { .. })),
            }
        };
        let l3_ids = &ra.gates.ids[..usize::from(ra.gates.len)];
        if inp.src.is_some() {
            for id in l3_ids {
                gates.push(gate_of(*id));
            }
            linearized |= ra.gates.linearized || ra.gates.elem_approx;
        } else if !l3_ids.is_empty() || ra.gates.linearized || ra.gates.elem_approx {
            // Without the source L3 cannot re-resolve the gates: the mean resolution stands (stack and target gates
            // left out, R-T13-2).
            linearized = true;
        }
        let l3 = gates.len();
        // 08 E-8.9 step 4c: every class (c)/(u) switch the build's terms read is used nonlinearly (that is why it is
        // a condition, `compile::conditions`), so its on and off states are evaluated and mixed with u_e.
        let mut switches: SmallVec<[u16; 4]> = SmallVec::new();
        for c in cx.coeffs {
            for v in &c.vars {
                if let StateVar::Switch(id) = v
                    && !switches.contains(id)
                    && !gates.iter().any(|g| g.id == *id)
                {
                    switches.push(*id);
                }
            }
        }
        switches.sort_unstable();
        for id in switches {
            if gates.len() < crate::resolve::MAX_SPLIT_GATES {
                gates.push(gate_of(id));
            } else {
                linearized = true; // beyond the split limit: at u_e (switch_on free)
            }
        }
        if linearized {
            ws.warn(EngineKey::GateSplitLimit.message());
        }
        let deltas = inp.src.is_some() && cx.coeffs.iter().any(evaluator_term);
        let marks = cx.coeffs.iter().any(|c| {
            c.vars
                .iter()
                .any(|v| matches!(v, StateVar::FirstShot | StateVar::LastShot))
        });
        let slots = inp.period.slots.len();
        let n_branches = 1usize << gates.len();
        let mut cache = Vec::new();
        if inp.src.is_some() && (l3 > 0 || deltas) {
            cache.resize_with(n_branches * slots * 4, || None);
        }
        Branches {
            gates,
            l3,
            deltas,
            marks,
            cache,
            slots,
        }
    }

    /// The weight of branch `mask` at the state `es` (independent gates, engine.md §7.4).
    fn weight(&self, cx: &EvalCtx, mask: usize, es: &EvState) -> f64 {
        let mut w = 1.0;
        for (k, g) in self.gates.iter().enumerate() {
            let p = crate::ev::gates::gate_prob(cx.cs, cx.conditions, g.id, es);
            w *= if mask & (1 << k) != 0 { p } else { 1.0 - p };
        }
        w
    }

    /// The state of branch `mask`: its switches on or off, its split stack gates at their full count or 0.
    fn state(&self, mask: usize, es: &EvState) -> EvState {
        let mut o = *es;
        for (k, g) in self.gates.iter().enumerate() {
            let on = mask & (1 << k) != 0;
            if let Some(p) = g.pos.filter(|p| *p < MAX_COND_VARS) {
                if g.switch {
                    o.point.switch_on[p] = f64::from(u8::from(on));
                } else if let Some(full) = g.full {
                    o.point.cond_stacks[p] = if on { full } else { 0.0 };
                }
            }
        }
        o
    }

    /// The expected event of slot `i` (shot `shot`) at the arrival state `es`: the first/last marks mixed with their
    /// steady fractions when a term reads them (06 §10.4: η_1st = 1 + b_first·first/N_mag as the mean over the shots),
    /// and within each the branches mixed with their weights, each with the attack re-resolved for its gates and the
    /// dynamic deltas of its state and shot. `prev` is the slot's event of the previous iteration (its instance outcome
    /// weighs hit-outcome gated terms of re-resolved rows).
    fn event(
        &mut self,
        cx: &EvalCtx,
        inp: &SteadyIn,
        i: usize,
        shot: &ShotRec,
        es: &EvState,
        prev: Option<&EventEv>,
    ) -> EventEv {
        let (pf, pl) = (inp.means.first, inp.means.last);
        if !self.marks || (pf <= 0.0 && pl <= 0.0) {
            return self.branches(cx, inp, i, 0, shot, es, prev);
        }
        let both = (pf + pl - 1.0).max(0.0);
        let cases = [
            (ShotFlags::default(), 1.0 - pf - pl + both),
            (ShotFlags::FIRST, pf - both),
            (ShotFlags::LAST, pl - both),
            (ShotFlags::FIRST.union(ShotFlags::LAST), both),
        ];
        let mut parts: SmallVec<[(f64, EventEv); 4]> = SmallVec::new();
        for (c, (flags, w)) in cases.into_iter().enumerate() {
            if w <= crate::spec_constants::EV_BRANCH_WEIGHT_EPS {
                continue;
            }
            let mut s = *shot;
            s.flags = ShotFlags(s.flags.0 & !(ShotFlags::FIRST.0 | ShotFlags::LAST.0)).union(flags);
            parts.push((w, self.branches(cx, inp, i, c, &s, es, prev)));
        }
        mix_events(parts)
    }

    /// The branches of one shot record (`case` indexes the cache with the mark case).
    #[allow(clippy::too_many_arguments)]
    fn branches(
        &mut self,
        cx: &EvalCtx,
        inp: &SteadyIn,
        i: usize,
        case: usize,
        shot: &ShotRec,
        es: &EvState,
        prev: Option<&EventEv>,
    ) -> EventEv {
        let n = 1usize << self.gates.len();
        if n == 1 && self.cache.is_empty() {
            // No branch and no re-resolution: the event itself (no mixture, no copy of the event).
            return event_unit(cx, inp.mechs, inp.ra, shot, es, inp.view, inp.children);
        }
        let mut parts: SmallVec<[(f64, EventEv); 4]> = SmallVec::new();
        for mask in 0..n {
            let w = if n == 1 {
                1.0
            } else {
                self.weight(cx, mask, es)
            };
            if w <= 0.0 {
                continue;
            }
            let st = if n == 1 { *es } else { self.state(mask, es) };
            let ev = match (inp.src, self.cache.is_empty()) {
                (Some(src), false) => {
                    let key = if self.deltas {
                        dyn_deltas(cx, &st, shot, inp.view, prev)
                    } else {
                        SmallVec::new()
                    };
                    let slot = &mut self.cache[(mask * self.slots + i) * 4 + case];
                    if slot.as_ref().is_none_or(|c| c.key != key) {
                        let assign = if self.l3 > 0 {
                            GateAssign::Fixed((mask & ((1 << self.l3) - 1)) as u8)
                        } else {
                            GateAssign::Mean
                        };
                        let ra = src.resolve(assign, &key);
                        let mechs = src.mechs(&ra);
                        *slot = Some(Cached { key, ra, mechs });
                    }
                    let c = slot.as_ref().expect("cached resolution");
                    event_unit(cx, &c.mechs, &c.ra, shot, &st, inp.view, inp.children)
                }
                _ => event_unit(cx, inp.mechs, inp.ra, shot, &st, inp.view, inp.children),
            };
            parts.push((w, ev));
        }
        mix_events(parts)
    }
}

/// A dynamic term the evaluator applies by re-resolving the attack: not on a kernel row (`ev::kernel::kernel_row`),
/// not on a row L3 folds (the composition and set-override rows per gate resolution, the `ExtraPellet` G members),
/// and not on a schedule row (06/07 timing: the period stays the static resolution's, R-T15a-12(a); the 06 §5.9
/// timing buffs are L3's).
pub fn evaluator_term(c: &Coeff) -> bool {
    use wfd_model::StatKey as K;
    if kernel_row(c.slot) || c.vars.as_slice() == [StateVar::ExtraPellet] {
        return false;
    }
    !matches!(
        StatKey::from_index(usize::from(c.slot)),
        None | Some(
            K::Phys(_)
                | K::ElemNc(_)
                | K::PhoenixTalons
                | K::CcSet
                | K::ScSet
                | K::FireRate
                | K::LockFireRate
                | K::ChargeRate
                | K::Magazine
                | K::MagazineFlat
                | K::ReloadSpeed
                | K::AmmoEff
                | K::InfiniteAmmo
                | K::ProjectileSpeed
                | K::Radius
                | K::SniperComboDur
                | K::AttackSpeed
                | K::InitialCombo
                | K::ComboDur
                | K::ComboDurFlat
                | K::HeavyEff
                | K::WindUp
                | K::ComboAcc
                | K::ComboRc
                | K::ComboCurse
                | K::ComboGainExt
                | K::TennokaiChance
                | K::TennokaiWindow
                | K::TennokaiEvery
                | K::GlaiveVolatileChance
        )
    )
}

/// The expectations of the evaluator's dynamic terms at the state `es` for `shot` (08 §5.10 linear uses: `E[coef·Π
/// vars]`, every variable at its expectation per `ev::kernel` `var_mean`; a hit-outcome gate at P(k ∈ filter)·P(proc
/// outcome) of the slot's first instance in `prev`, R-T15a-12(d)), summed per slot in 10^-9 units, sorted (the cache
/// key). T15b's window walk re-resolves each shot the same way (`AttackSource::resolve(assign, &dyn_deltas(…))`).
pub fn dyn_deltas(
    cx: &EvalCtx,
    es: &EvState,
    shot: &ShotRec,
    view: View,
    prev: Option<&EventEv>,
) -> SmallVec<[(u16, i64); 4]> {
    let (layer, _) = crate::ev::kernel::view_layer(view);
    let spec = InstanceSpec {
        kind: crate::instance::InstanceKind::Direct,
        w: 1.0,
        pellet: 0,
        radial: shot.flags.contains(ShotFlags::RADIAL),
    };
    let sib = crate::ev::distinct::Siblings::default();
    let first = prev.and_then(|e| e.instances.first());
    let mut out: SmallVec<[(u16, f64); 4]> = SmallVec::new();
    for c in cx.coeffs.iter().filter(|c| evaluator_term(c)) {
        let mut v = c.coef;
        for var in &c.vars {
            v *= match var {
                StateVar::Outcome { crit, status } => {
                    first.map_or(0.0, |i| outcome_weight(i, *crit, *status))
                }
                _ => var_mean(cx, var, es, shot, &spec, layer, &sib),
            };
        }
        if v == 0.0 {
            continue;
        }
        match out.iter_mut().find(|(s, _)| *s == c.slot) {
            Some((_, x)) => *x += v,
            None => out.push((c.slot, v)),
        }
    }
    let mut key: SmallVec<[(u16, i64); 4]> = out
        .iter()
        .map(|(s, v)| (*s, to_fixed(*v)))
        .filter(|(_, v)| *v != 0)
        .collect();
    key.sort_unstable();
    key
}

/// P(k ∈ crit filter)·P(proc outcome) of an instance summary (domain-model.md §11.1).
fn outcome_weight(
    i: &InstanceSummary,
    crit: wfd_model::CritOutcome,
    status: wfd_model::ProcOutcome,
) -> f64 {
    use wfd_model::{CritOutcome as C, ProcOutcome as P};
    let pc = match crit {
        C::Any | C::AtLeast(0) => 1.0,
        C::None | C::Exactly(0) => 1.0 - i.p_crit,
        C::Exactly(1) => i.p_tier1,
        C::AtLeast(1) => i.p_crit,
        C::Exactly(_) | C::AtLeast(_) => i.p_big,
    };
    let ps = match status {
        P::Any => 1.0,
        P::None => i.p_none,
        P::Some => 1.0 - i.p_none,
    };
    pc * ps
}

/// The extended steady period of a unit (08 E-8.13; R-T15a-12 (b)): the delayed children's events (each parent slot's
/// offset plus the child's delay) and the period's own shots (when they are the unit's, [`SteadyIn::root_member`]),
/// in processing order for equal grid times (08 §4.3: a child of an earlier shot comes before a later shot, so the
/// child slots precede the shots and the larger delays, whose parents are earlier, come first).
fn extend_period(inp: &SteadyIn) -> (Period, SmallVec<[SlotKind; 8]>) {
    let per = inp.period;
    let mut slots: SmallVec<[Slot; 4]> = SmallVec::new();
    let mut kinds: SmallVec<[SlotKind; 8]> = SmallVec::new();
    let mut child: SmallVec<[(f64, usize, usize); 8]> = SmallVec::new();
    for (q, c) in inp.delayed.iter().enumerate() {
        for j in 0..per.slots.len() {
            child.push((c.delay.max(0.0), q, j));
        }
    }
    child.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    for (delay, q, j) in child {
        let parent = inp.means.apply(per.slots[j].shot);
        let c = &inp.delayed[q].unit;
        let shot = ShotRec {
            attack: c.ra.attack,
            hit: parent.hit + delay,
            pellets: 1.0,
            ..parent
        };
        slots.push(Slot {
            offset: per.slots[j].offset + delay,
            shot,
        });
        kinds.push(SlotKind::Child { q, parent: j });
    }
    if inp.root_member {
        for (j, s) in per.slots.iter().enumerate() {
            slots.push(Slot {
                offset: s.offset,
                shot: inp.means.apply(s.shot),
            });
            kinds.push(SlotKind::Root(j));
        }
    }
    (
        Period {
            t_per: per.t_per,
            slots,
        },
        kinds,
    )
}

/// The expected event of slot `i` of the extended period at the state `es`: a shot of the period through the
/// branches ([`Branches::event`]), a delayed child through `ev::kernel::child_event` with its mean resolution (no gate
/// split, no evaluator terms, as the window walk; CONTRACTS.md "T15b" choice 2).
#[allow(clippy::too_many_arguments)]
fn slot_event(
    br: &mut Branches,
    cx: &EvalCtx,
    inp: &SteadyIn,
    kind: SlotKind,
    shot: &ShotRec,
    es: &EvState,
    prev: Option<&EventEv>,
) -> EventEv {
    match kind {
        SlotKind::Root(j) => br.event(cx, inp, j, shot, es, prev),
        SlotKind::Child { q, .. } => {
            let c = &inp.delayed[q].unit;
            crate::ev::kernel::child_event(&c.cx, c.mechs, c.ra, shot, es, inp.view, c.n)
        }
    }
}

/// 08 E-8.13 and E-8.14 for one unit on one view at duty ρ: the fixed point of the per-event quantities at the arrival
/// states, then `ρ·D_per/T_per + Σ_s λ_s·L_s` (Little's law with tick-time states, two-time CO expectations and cap
/// survival, 08 §5.7). The period holds the unit's shots (unless the unit is child-only) and its delayed children's
/// events (R-T15a-12 (b)): every slot has its arrival state in the periodic list, the children's procs join the status
/// timeline, their damage and DoT go to [`SteadyView::delayed`]. Warns `ev.steady.no_convergence` in `ws` after 200
/// iterations.
pub fn steady_view(cx: &EvalCtx, inp: &SteadyIn, ws: &mut Workspace) -> SteadyView {
    let per = inp.period;
    let ra = inp.ra;
    let d_us = durations_us(cx, ra);
    let rho = inp.rho.clamp(0.0, 1.0);
    let rag_ok = !cx.cs.enemy.flags.contains(wfd_model::EnemyFlags::CC_IMMUNE)
        && inp.view != View::Overguard;
    let (ext, kinds) = extend_period(inp);
    let n = ext.slots.len();
    let xin = SteadyIn {
        ra: inp.ra,
        mechs: inp.mechs,
        period: &ext,
        rho: inp.rho,
        view: inp.view,
        means: inp.means,
        src: inp.src,
        children: inp.children,
        delayed: inp.delayed,
        root_member: inp.root_member,
    };
    let shots: SmallVec<[ShotRec; 4]> = ext.slots.iter().map(|s| s.shot).collect();
    let win = Windows::new(&ext, &d_us);
    let mut br = Branches::new(cx, inp, ws);
    // x⁽⁰⁾: the per-event quantities at the fresh target state (fresh-state effect states, the switches at u_e).
    let mut fresh = EvState::fresh_in(cx, ra, inp.view);
    fresh.point.sniper_combo = inp.means.sniper;
    let mut events: Vec<EventEv> = Vec::with_capacity(n);
    for (i, s) in shots.iter().enumerate() {
        events.push(slot_event(&mut br, cx, inp, kinds[i], s, &fresh, None));
    }
    let mut x: Vec<EventCounts> = events
        .iter()
        .zip(&shots)
        .map(|(e, s)| EventCounts::of(cx, s, e, &fresh, rag_ok))
        .collect();
    let mut dx: Vec<EventCounts> = vec![EventCounts::ZERO; n];
    let mut arrivals: Vec<Arrival> = Vec::with_capacity(n);
    let mut converged = false;
    let mut it = 0;
    // The magazine cycle of the reload- and magazine-driven triggers (06 §10), only when a condition needs it.
    let cycle_t = if cx.conditions.is_empty() || ra.melee.is_some() {
        None
    } else {
        let c = ws
            .steady_cycle(&cx.stage, ra.attack, ra.roles, &ra.firing)
            .cycle;
        (c.t_rel > 0.0).then_some(c.t_mag + c.t_rel)
    };
    let mut conds = CondStates {
        stacks: [0.0; MAX_COND_VARS],
        switch_on: crate::ev::kernel::switch_uptimes(cx),
        counters: steady_counters(cx, inp),
    };
    let mut dconds = [0.0; MAX_COND_VARS];
    let mut xt: Vec<EventCounts> = Vec::with_capacity(n);
    while it < EV_STEADY_MAX_ITER {
        it += 1;
        xt.clear();
        xt.extend(x.iter().map(|e| e.thinned(rho)));
        arrivals.clear();
        for i in 0..n {
            arrivals.push(arrival(cx, &xin, &win, &xt, i, &d_us, &conds, 0.0));
        }
        let mut change: f64 = 0.0;
        let damp = it >= EV_STEADY_DAMP_FROM;
        for i in 0..n {
            let ev = slot_event(
                &mut br,
                cx,
                inp,
                kinds[i],
                &shots[i],
                &arrivals[i].state,
                Some(&events[i]),
            );
            let next = EventCounts::of(cx, &shots[i], &ev, &arrivals[i].state, rag_ok);
            change = change.max(x[i].max_change(&next));
            x[i].step(&next, &mut dx[i], damp);
            events[i] = ev;
        }
        let next_conds = cond_states(cx, &xin, &kinds, &events, rho, &conds, cycle_t);
        change = change.max(conds.max_change(&next_conds));
        conds.step(&next_conds, &mut dconds, damp);
        if change <= EV_STEADY_TOL {
            converged = true;
            break;
        }
    }
    if !converged {
        let view = match inp.view {
            View::Health => "health",
            View::Armor => "armor",
            View::Shield => "shield",
            View::Overguard => "overguard",
            View::Layered => "layered",
        };
        ws.warn(
            EngineKey::SteadyNoConvergence
                .message()
                .arg("attack", u32::from(ra.attack.0))
                .arg("view", view),
        );
    }
    xt.clear();
    xt.extend(x.iter().map(|e| e.thinned(rho)));
    // 08 E-8.13: permanent flat armor strips have no stationary value; every steady quantity's ARM factor is its mean
    // over the shots of [0, t_win] with s_flat at its expected value before each shot (the other states steady).
    let root_events: Vec<EventEv> = kinds
        .iter()
        .zip(&events)
        .filter(|(k, _)| matches!(k, SlotKind::Root(_)))
        .map(|(_, e)| e.clone())
        .collect();
    let flats = s_flat_points(cx, inp, &root_events, rho);
    let mut d_per = 0.0;
    let mut dot_per = [0.0; N_ST];
    let mut child_per: SmallVec<[f64; 2]> = smallvec::smallvec![0.0; inp.children.len()];
    let mut delayed_per: SmallVec<[f64; 2]> = smallvec::smallvec![0.0; inp.delayed.len()];
    let mut best = 0.0;
    let mut out_events = Vec::new();
    let mut out_arrivals = Vec::new();
    for (s_flat, w) in &flats {
        let (evs, arrs) = if *s_flat == 0.0 && flats.len() == 1 {
            (std::mem::take(&mut events), std::mem::take(&mut arrivals))
        } else {
            let arrs: Vec<Arrival> = (0..n)
                .map(|i| arrival(cx, &xin, &win, &xt, i, &d_us, &conds, *s_flat))
                .collect();
            let evs: Vec<EventEv> = (0..n)
                .map(|i| {
                    slot_event(
                        &mut br,
                        cx,
                        inp,
                        kinds[i],
                        &shots[i],
                        &arrs[i].state,
                        Some(&events[i]),
                    )
                })
                .collect();
            (evs, arrs)
        };
        for (i, ev) in evs.iter().enumerate() {
            let ra_i = match kinds[i] {
                SlotKind::Root(_) => ra,
                SlotKind::Child { q, .. } => inp.delayed[q].unit.ra,
            };
            let (landed, child_dot) = dot_landed(cx, &xin, &xt, i, ev, &d_us, *s_flat, ra_i);
            match kinds[i] {
                SlotKind::Root(_) => {
                    d_per += w * ev.damage();
                    for s in 0..N_ST {
                        dot_per[s] += w * landed[s];
                    }
                    for (k, c) in child_per.iter_mut().enumerate() {
                        *c += w
                            * (ev.child.get(k).copied().unwrap_or(0.0)
                                + child_dot.get(k).copied().unwrap_or(0.0));
                    }
                }
                SlotKind::Child { q, .. } => {
                    delayed_per[q] += w * (ev.damage() + landed.iter().sum::<f64>());
                }
            }
        }
        if *w > best {
            best = *w;
            out_events = evs;
            out_arrivals = arrs;
        }
    }
    let scale = rho / per.t_per;
    let mut dps_dot = [0.0; N_ST];
    for s in 0..N_ST {
        dps_dot[s] = scale * dot_per[s];
    }
    let dps_direct = scale * d_per;
    let heat_pending = out_events.iter().any(|e| e.heat_v > 0.0);
    // The period's own shots and the delayed children's events apart (08 E-8.14: D_per holds the unit's instances).
    let mut root_events = Vec::with_capacity(per.slots.len());
    let mut root_arrivals = Vec::with_capacity(per.slots.len());
    let mut child_events = Vec::new();
    let mut child_arrivals = Vec::new();
    for ((k, ev), arr) in kinds.iter().zip(out_events).zip(out_arrivals) {
        match *k {
            SlotKind::Root(_) => {
                root_events.push(ev);
                root_arrivals.push(arr);
            }
            SlotKind::Child { q, parent } => {
                child_events.push((inp.delayed[q].delay.max(0.0), parent, q, ev));
                child_arrivals.push(arr);
            }
        }
    }
    SteadyView {
        dps: dps_direct + dps_dot.iter().sum::<f64>(),
        dps_direct,
        dps_dot,
        d_per,
        dot_per,
        events: root_events,
        arrivals: root_arrivals,
        converged,
        iterations: it,
        heat_pending: heat_pending || child_events.iter().any(|(_, _, _, e)| e.heat_v > 0.0),
        h: 0.0,
        children: child_per.iter().map(|c| scale * c).collect(),
        delayed: delayed_per.iter().map(|c| scale * c).collect(),
        child_events,
        child_arrivals,
        slots: per.slots.len(),
        t_per: per.t_per,
        rho,
    }
}

/// The expected flat strips s_flat(t_i) before the shots of [0, t_win] with their weights (08 E-8.13; 05 E-5.11):
/// `strip_flat_per_hit`·(qualifying hits before t_i) + r_flat·t_i, the qualifying hits being the direct (non-radial)
/// instances of every earlier shot with their existence weights (05 §9.4 as the simulator counts them). The shots are
/// the steady period repeated from t = 0 for `dps_burst` (the uninterrupted schedule) and the real schedule of 06
/// E-6.11 with its reloads for `dps_sustained` (R-T15a-9, T15b). Equal f_flat values merge; `[(0, 1)]` when no strip
/// applies (another view, no armor, `flat_only` immune, no source).
fn s_flat_points(
    cx: &EvalCtx,
    inp: &SteadyIn,
    events: &[EventEv],
    rho: f64,
) -> SmallVec<[(f64, f64); 8]> {
    let mut out: SmallVec<[(f64, f64); 8]> = SmallVec::new();
    let en = &cx.cs.enemy;
    let fph = inp.ra.target.flat_per_hit;
    let r_flat = en.ext.flat_strip_rate;
    let armored = matches!(inp.view, View::Armor | View::Layered)
        && en.armor0 > 0.0
        && !en.is_object
        && !en.flags.contains(wfd_model::EnemyFlags::STRIP_IMMUNE_FLAT);
    let per_shot: SmallVec<[f64; 4]> = events
        .iter()
        .map(|e| {
            e.instances
                .iter()
                .filter(|i| i.kind != crate::instance::InstanceKind::Radial)
                .map(|i| i.w)
                .sum::<f64>()
        })
        .collect();
    let t_win = cx.cs.window;
    if !armored || (fph * per_shot.iter().sum::<f64>() <= 0.0 && r_flat <= 0.0) || t_win <= 0.0 {
        out.push((0.0, 1.0));
        return out;
    }
    let per = inp.period;
    // The shots of [0, t_win] in time order: the uninterrupted schedule (the steady period repeated from t = 0) for
    // `dps_burst`, the real schedule of 06 E-6.11 with its reloads for `dps_sustained` (08 E-8.13; R-T15a-9, T15b), each
    // shot with the slot whose per-event quantities it takes (shot k of the schedule: slot k mod the period's slots).
    let mut times: Vec<(f64, usize)> = Vec::new();
    let n_slots = per.slots.len().max(1);
    if rho < 1.0 && inp.ra.melee.is_none() {
        let sched = crate::schedule::ranged_schedule(&cx.stage, inp.ra, t_win);
        for (k, s) in sched
            .shots
            .iter()
            .filter(|s| s.attack == inp.ra.attack && grid(s.fire) <= grid(t_win))
            .enumerate()
        {
            times.push((s.hit, k % n_slots));
        }
    } else {
        let t_per = per.t_per;
        let mut k = 0u32;
        loop {
            let base = f64::from(k) * t_per;
            if base > t_win {
                break;
            }
            for (j, s) in per.slots.iter().enumerate() {
                let t = base + s.offset;
                if grid(t) <= grid(t_win) {
                    times.push((t, j));
                }
            }
            k += 1;
            if times.len() > 1_000_000 {
                break;
            }
        }
    }
    times.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let n = times.len().max(1) as f64;
    let mut hits = 0.0;
    let mut groups: SmallVec<[(f64, f64, f64); 8]> = SmallVec::new(); // (f_flat, s_flat, weight)
    for (t, j) in &times {
        let s = fph * hits + r_flat * t;
        let f = en.flat_factor(s);
        // Equal f_flat values (the strip saturated at B_A) merge.
        match groups
            .iter_mut()
            .find(|(x, _, _)| x.to_bits() == f.to_bits())
        {
            Some(g) => g.2 += 1.0 / n,
            None => groups.push((f, s, 1.0 / n)),
        }
        hits += per_shot.get(*j).copied().unwrap_or(0.0);
    }
    for (_, s, w) in groups {
        out.push((s, w));
    }
    out
}

/// The steady states of the build's dynamic conditions (08 E-8.13 fixed-point components): E[stacks] of each class (b)
/// condition (04 E-4.9, 08 E-8.15b) and the on-probability of each switch (u_e), by position in `EvalCtx::conditions`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CondStates {
    stacks: [f64; MAX_COND_VARS],
    switch_on: [f64; MAX_COND_VARS],
    /// The steady `counter_bonus` hit counters per `mech.<n>` slot ([`steady_counters`]; input and throw counters are
    /// the slot's schedule record's, set in [`arrival`]).
    counters: [f64; crate::resolve::N_MECH],
}

impl CondStates {
    fn max_change(&self, o: &CondStates) -> f64 {
        self.stacks
            .iter()
            .zip(&o.stacks)
            .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
            .fold(0.0, f64::max)
    }

    /// The update of E-8.13 per component, damped where it is not monotone (see [`EventCounts::step`]).
    fn step(&mut self, next: &CondStates, dx: &mut [f64; MAX_COND_VARS], damp: bool) {
        for ((x, n), d) in self.stacks.iter_mut().zip(next.stacks).zip(dx.iter_mut()) {
            let upd = n - *x;
            let flip = upd * *d < 0.0;
            *d = upd;
            *x = if damp && flip { 0.5 * (*x + n) } else { n };
        }
        self.switch_on = next.switch_on;
        self.counters = next.counters;
    }
}

/// The steady value of each `counter_bonus` hit counter of the period's attack (04 E-4.21, 08 E-8.15b): Secondary
/// Enervate-type counters (`reset_on = crit_tier_at_least`) the renewal-reward mean of E-4.21
/// (`mechanics::counter_bonus::enervate_mean` at CC_E-5 = the attack's CC without Puncture and the counter's
/// crit-chance step: E[h] = (mean CC − CC_E-5)/step, one pellet per unit); `reset_on = reload` the mean count over a
/// magazine's units, `(units per magazine − 1)/2`, capped; any other hit counter its cap (it only grows), 0 when
/// unbounded (no steady value; the window walk has it). Input and throw counters are per slot ([`arrival`]).
fn steady_counters(cx: &EvalCtx, inp: &SteadyIn) -> [f64; crate::resolve::N_MECH] {
    use crate::mechanics::counter_bonus::{enervate_mean, ranked};
    let mut out = [0.0; crate::resolve::N_MECH];
    let ra = inp.ra;
    for m in inp.mechs {
        let wfd_model::Mechanic::CounterBonus(p0) = &m.mechanic else {
            continue;
        };
        let Some(n) = m.mech_slot.map(usize::from).filter(|n| *n < out.len()) else {
            continue;
        };
        let p = ranked(p0, m.rank);
        if p.per_event != wfd_model::CounterEvent::Hit {
            continue;
        }
        let cap = if p.unbounded {
            f64::INFINITY
        } else {
            f64::from(p.max)
        };
        let cr = &ra.crit;
        let step = match p.stat {
            wfd_model::StatKey::CcAbs => m.magnitude * cr.cc_final_mul,
            wfd_model::StatKey::CcRel => m.magnitude * (cr.cc0 + cr.cc_base_add) * cr.cc_final_mul,
            _ => 0.0,
        };
        out[n] = match p.reset_on {
            Some(wfd_model::CounterReset::CritTierAtLeast(_)) if step > 0.0 => {
                let resets = u32::from(p.reset_after.unwrap_or(1).max(1));
                let (mean_cc, _) = enervate_mean(cr.cc, step, resets);
                ((mean_cc - cr.cc) / step).max(0.0).min(cap)
            }
            Some(wfd_model::CounterReset::Reload) if ra.melee.is_none() => {
                let c = crate::schedule::ranged::steady_cycle(
                    &cx.stage, ra.attack, ra.roles, &ra.firing,
                )
                .cycle;
                let per_shot = match p.hit_unit {
                    wfd_model::HitUnit::Pellet | wfd_model::HitUnit::Instance => ra.ms.max(0.0),
                    _ => 1.0,
                };
                let units = c.shots_per_mag * per_shot;
                if units.is_finite() && units > 0.0 {
                    ((units - 1.0) / 2.0).max(0.0).min(cap)
                } else if cap.is_finite() {
                    cap
                } else {
                    0.0
                }
            }
            _ if cap.is_finite() => cap,
            _ => 0.0,
        };
    }
    out
}

/// The first trigger of a gain condition with its chance (domain-model.md §12.1: the gain event holds at most one
/// `Trigger`; the other conjuncts are filters, which the steady rate takes as always true, A-6).
fn gain_trigger(c: &wfd_model::Cond) -> Option<(&wfd_model::TriggerId, f64, wfd_model::HitUnit)> {
    match c {
        wfd_model::Cond::Trigger {
            trigger,
            chance,
            hit_unit,
            ..
        } => Some((trigger, *chance, *hit_unit)),
        wfd_model::Cond::All(v) | wfd_model::Cond::Any(v) => v.iter().find_map(gain_trigger),
        _ => None,
    }
}

/// The trigger units of one steady period (04 E-4.9, 08 E-8.15, as revised by the spec round on the T15a/T16
/// requests): `(offset µs, P(trigger condition))` of every unit of every slot in processing order, without the chance,
/// each weighted by its existence (`ev::window_exact::event_units`: per pellet or instance with extra hits and
/// zero-delay child instances as units of their own, per shot the product over its pellets inside each RAG and gate
/// branch, per input one unit over all its strikes (`ev::window_exact::InputAcc`); a delayed child's event: its
/// instances units of their own; `on_fire`, `on_miss` E[(1 − f_a)^n_p], the first/last-shot marks, throws and input
/// starts). T15b.
fn period_units(
    trig: &wfd_model::TriggerId,
    unit: wfd_model::HitUnit,
    inp: &SteadyIn,
    kinds: &[SlotKind],
    events: &[EventEv],
) -> Vec<(i64, f64)> {
    let mut out = Vec::new();
    let mut acc = crate::ev::window_exact::InputAcc::default();
    let input = unit == wfd_model::HitUnit::Input;
    for ((slot, ev), kind) in inp.period.slots.iter().zip(events).zip(kinds) {
        let mut v: SmallVec<[f64; 8]> = SmallVec::new();
        let o = grid(slot.offset);
        match *kind {
            SlotKind::Root(_) => {
                let shot = slot.shot;
                if input {
                    for (tc, z) in acc.feed(o, ev, &shot, true) {
                        out.push((tc, z.success(trig)));
                    }
                }
                crate::ev::window_exact::event_units(trig, unit, ev, &shot, true, inp.ra, &mut v);
            }
            SlotKind::Child { q, .. } => {
                let c = &inp.delayed[q].unit;
                crate::ev::window_exact::event_units(
                    trig, unit, ev, &slot.shot, false, c.ra, &mut v,
                );
            }
        }
        out.extend(v.into_iter().map(|q| (o, q)));
    }
    if input && let Some((tc, z)) = acc.flush() {
        out.push((tc, z.success(trig)));
    }
    out
}

/// The expected successes of trigger `trig` (its P(trigger condition) per unit, without the chance) per steady period
/// in hit units `unit` (04 E-4.9; 08 E-8.15, E-8.15b): the sum over the period's units ([`period_units`]);
/// `count_within(of, k, Δt)` (and `hits_within`) exact over the units of `of` with earlier periods included, a firing
/// not consuming its hits (`ev::window_exact::count_within_period`, TV-04-52); `next_shot_after(x)` the units of x
/// (the per-use product is the condition's, [`cond_states`]); `combo`, `while_*` and the external class (c) triggers
/// are no events (0). The fractional form of the first/last-shot marks of 06 §10.4 is applied through
/// [`ShotMeans::apply`] on the shot records.
fn trigger_per_period(
    trig: &wfd_model::TriggerId,
    unit: wfd_model::HitUnit,
    inp: &SteadyIn,
    kinds: &[SlotKind],
    events: &[EventEv],
) -> f64 {
    use wfd_model::TriggerId;
    match trig {
        TriggerId::CountWithin { of, n, window } => {
            let units = period_units(of, unit, inp, kinds, events);
            crate::ev::window_exact::count_within_period(
                &units,
                grid(inp.period.t_per),
                *n,
                grid(window.max(0.0)),
            )
        }
        TriggerId::NextShotAfter(x) => trigger_per_period(x, unit, inp, kinds, events),
        TriggerId::FirstShot | TriggerId::LastShot => {
            // One per magazine cycle: the fraction of the steady shots carrying the mark (06 §10.4).
            let frac = if matches!(trig, TriggerId::FirstShot) {
                inp.means.first
            } else {
                inp.means.last
            };
            let shots = kinds
                .iter()
                .filter(|k| matches!(k, SlotKind::Root(_)))
                .count();
            frac * shots as f64
        }
        _ => period_units(trig, unit, inp, kinds, events)
            .iter()
            .map(|(_, q)| *q)
            .sum(),
    }
}

/// The steady rate λ of successful triggers of a class (b) condition's gain event (04 E-4.9, 08 E-8.15b): the
/// successes per period of [`trigger_per_period`] times the chance and the duty ρ over T_per; `on_reload` and
/// `on_reload_from_empty` one per magazine cycle.
fn trigger_rate(
    gain: &wfd_model::Cond,
    inp: &SteadyIn,
    kinds: &[SlotKind],
    events: &[EventEv],
    rho: f64,
    cycle_t: Option<f64>,
) -> f64 {
    use wfd_model::TriggerId;
    let Some((trig, chance, unit)) = gain_trigger(gain) else {
        return 0.0;
    };
    let t = inp.period.t_per;
    let per_magazine = cycle_t.map_or(0.0, |c| if c > 0.0 { t / c } else { 0.0 });
    if matches!(trig, TriggerId::OnReload | TriggerId::OnReloadFromEmpty) {
        return chance * per_magazine / t;
    }
    chance * rho * trigger_per_period(trig, unit, inp, kinds, events) / t
}

/// The next condition states from the events of one fixed-point iteration (04 E-4.9, 08 E-8.15b): the Poisson forms of
/// [`crate::ev::cond_stacks::steady_stacks`] at the rate λ; a single `refresh` stack used up by each use (consume_on
/// next_shot or next_heavy) by the exact per-use product over the period's units, a use consuming only when its shot
/// hits (E-8.15b, TV-04-54; 04 §5.12); `reset_on = (on_miss, count)` by the renewal over the per-shot step with the
/// `shared_lose_all` expiry at the steady shot spacing (E-8.15b, TV-08-34), the ordinary form when no shot misses.
fn cond_states(
    cx: &EvalCtx,
    inp: &SteadyIn,
    kinds: &[SlotKind],
    events: &[EventEv],
    rho: f64,
    prev: &CondStates,
    cycle_t: Option<f64>,
) -> CondStates {
    use wfd_model::{ConsumeOn, Refresh, StackTimer, TriggerId};
    let mut out = *prev;
    // The period's first own shot (none for a child-only unit).
    let root0 = kinds.iter().position(|k| matches!(k, SlotKind::Root(_)));
    for (p, id) in cx.conditions.iter().enumerate().take(MAX_COND_VARS) {
        let Some(crate::compile::CompiledCondition {
            kind: CondKind::Stacks(sc),
            ..
        }) = cx.cs.conditions.get(usize::from(*id))
        else {
            continue;
        };
        let model = sc.stacks.as_ref();
        let gain = gain_trigger(&sc.gain);
        if let (Some(m), Some((trig, chance, unit)), Some(r0)) = (model, gain, root0) {
            let single = m.max <= 1 && !m.unbounded && m.refresh == Refresh::Refresh;
            let shot0 = inp.period.slots[r0].shot;
            if single && matches!(m.consume_on, ConsumeOn::NextShot | ConsumeOn::NextHeavy) {
                let inner = match trig {
                    TriggerId::NextShotAfter(x) => x.as_ref(),
                    t => t,
                };
                let units: Vec<(i64, f64)> = period_units(inner, unit, inp, kinds, events)
                    .into_iter()
                    .map(|(o, q)| (o, rho * chance * q))
                    .collect();
                let uses: Vec<i64> = inp
                    .period
                    .slots
                    .iter()
                    .zip(kinds)
                    .filter(|(s, k)| {
                        matches!(k, SlotKind::Root(_))
                            && (m.consume_on == ConsumeOn::NextShot
                                || s.shot.flags.contains(ShotFlags::HEAVY))
                    })
                    .map(|(s, _)| grid(s.offset))
                    .collect();
                let d = if m.duration > 0.0 {
                    grid(m.duration)
                } else {
                    i64::MAX
                };
                // The sustained thinning keeps each earlier event with probability ρ (E-8.13: the units' p × ρ); the
                // uses are the period's shots, each consuming when it hits (04 §5.12).
                let p_miss = crate::ev::window_exact::shot_miss(&shot0, inp.ra);
                out.stacks[p] = crate::ev::cond_stacks::consume_units(
                    &units,
                    &uses,
                    grid(inp.period.t_per),
                    d,
                    p_miss,
                );
                continue;
            }
            if let Some(r) = &m.reset_on
                && r.on == TriggerId::OnMiss
                && let Some(first) = events.get(r0)
            {
                let ra = inp.ra;
                let x = if shot0.melee.is_some() {
                    1.0
                } else {
                    ra.ms.max(0.0) * shot0.pellets.max(0.0)
                };
                let f_a = (ra.hit_fraction * shot0.weight).clamp(0.0, 1.0);
                let p_h = hits_law(x, f_a);
                let mut q: SmallVec<[f64; 4]> = SmallVec::new();
                if let Some(i) = first.instances.first() {
                    q.push(chance * crate::ev::window_exact::inst_p(trig, i));
                    for xh in &i.unit.xh[..usize::from(i.unit.xh_n)] {
                        q.push(chance * crate::ev::window_exact::xh_p(trig, i, xh));
                    }
                }
                let cap = if m.unbounded {
                    u32::MAX
                } else {
                    u32::from(m.max.max(1))
                };
                // shared_lose_all with D: the stacks expire at the first shot D or more after the last gain (the
                // steady shot spacing T_per / shots; other timers approximated alike).
                let shots = kinds
                    .iter()
                    .filter(|k| matches!(k, SlotKind::Root(_)))
                    .count()
                    .max(1);
                let spacing = inp.period.t_per / shots as f64;
                let expire =
                    (m.duration > 0.0 && spacing > 0.0 && m.stack_timer != StackTimer::Independent)
                        .then(|| {
                            (m.duration / spacing)
                                .ceil()
                                .max(1.0)
                                .min(f64::from(u32::MAX)) as u32
                        });
                if let Some(v) = crate::ev::cond_stacks::reset_shot_cycle_mean(
                    &p_h,
                    &q,
                    u32::from(m.gain.max(1)),
                    cap,
                    u32::from(r.count.max(1)),
                    expire,
                ) {
                    out.stacks[p] = v;
                    continue;
                }
            }
        }
        let lambda = trigger_rate(&sc.gain, inp, kinds, events, rho, cycle_t);
        out.stacks[p] = crate::ev::cond_stacks::steady_stacks(model, lambda, None).mean;
    }
    out
}

/// P(h pellets of a shot hit), h = 0 … n + 1, for a pellet count floor(x) + Bernoulli(frac(x)) each hitting with f_a
/// (08 E-8.15 reset_on = (on_miss, count): `P(h) = Σ_n P(n_p = n)·C(n, h)·f_a^h·(1 − f_a)^(n − h)`).
fn hits_law(x: f64, f_a: f64) -> SmallVec<[f64; 8]> {
    let n = x.max(0.0).floor() as u32;
    let fr = x.max(0.0) - f64::from(n);
    let mut out: SmallVec<[f64; 8]> = SmallVec::from_elem(0.0, n as usize + 2);
    let binom = |nn: u32, w: f64, out: &mut SmallVec<[f64; 8]>| {
        for h in 0..=nn {
            let c = (0..h).fold(1.0, |acc, i| acc * f64::from(nn - i) / f64::from(i + 1));
            out[h as usize] +=
                w * c * libm::pow(f_a, f64::from(h)) * libm::pow(1.0 - f_a, f64::from(nn - h));
        }
    };
    binom(n, 1.0 - fr, &mut out);
    if fr > 0.0 {
        binom(n + 1, fr, &mut out);
    }
    out
}

/// The landed DoT of the procs of slot i's event (08 §5.7, E-8.11): per registration, its ticks at `o_i + δ + m` with
/// the tick-time state of the periodic list, the two-time conditional expectation of each seed group (E-8.9 step 4b:
/// the state without the procs of W_g(t_e), i.e. the earlier events within D_g, those of the same time before the
/// seed's slot and the earlier instances of the seed's own event; Heat by E-8.6 with π_f = 0 for those events) and the
/// survival under the cap; ELE and GAS add their tick group's "+1" at the group's presence. `ra` is the slot's attack
/// (the period's, or a delayed child's: its tick side, caps and flat strip).
#[allow(clippy::too_many_arguments)]
fn dot_landed(
    cx: &EvalCtx,
    inp: &SteadyIn,
    x: &[EventCounts],
    i: usize,
    ev: &EventEv,
    d_us: &[i64; N_ST],
    s_flat: f64,
    ra: &ResolvedAttack,
) -> ([f64; N_ST], SmallVec<[f64; 2]>) {
    let ctx = &cx.stage;
    let mut child: SmallVec<[f64; 2]> = smallvec::smallvec![0.0; inp.children.len()];
    let en = &cx.cs.enemy;
    let per = inp.period;
    let caps = view_caps(ra, inp.view);
    let at = grid(per.slots[i].offset);
    let mut out = [0.0; N_ST];
    let class = crate::enemy::InstanceClass {
        radial: ra.roles.contains(wfd_model::AttackRoles::RADIAL),
        melee: Some(ra.melee.is_some()),
        tick: true,
        ms_att: 1.0,
    };
    let arm = crate::ev::joint::ArmModel::of(ctx, ra, en, s_flat);
    for d in &ev.dots {
        let s = d.status;
        let si = s.index();
        let side = tick_side(ctx, en, ra, s, class, inp.view);
        let groups = side.groups();
        for m in 0..d.ticks {
            let u = at + grid(d.delta + f64::from(m));
            // The tick-time state (P2 at u: occurrences strictly before u; the ELE/GAS tick 0 in P4c of its own shot
            // also sees the slots up to its own, 03 §7.1).
            let p4c = u == at;
            let es_u = state_at(cx, inp, x, u, p4c.then_some(i + 1), d_us, &groups);
            let f = side.factor_with(Some(&arm), &es_u);
            let cond = |g: StatusType| -> f64 {
                let mut es_c = es_u;
                let gi = g.index();
                let sib = d
                    .sib
                    .iter()
                    .find(|(x, _)| *x == g)
                    .map_or(ProcCount::ZERO, |(_, c)| *c);
                if g == StatusType::HEA {
                    es_c.heat = heat_at(
                        cx,
                        inp,
                        x,
                        u,
                        p4c.then_some(i + 1),
                        d_us,
                        Some(HeatSkip {
                            t0: at,
                            i0: i,
                            sib_z: sib.z,
                        }),
                    );
                } else {
                    let c = live_at(
                        per,
                        x,
                        gi,
                        d_us[gi],
                        u,
                        p4c.then_some(i + 1),
                        Some((at, i)),
                        ra.status.n_ext[gi],
                        caps[gi],
                    );
                    es_c.live[gi] = without_siblings(c, sib);
                }
                side.factor_with(Some(&arm), &es_c)
            };
            let tick = d.tick(f, &cond);
            // Later events of s before u (E-8.11): occurrences after the seed's event and before the tick.
            let others = if caps[si] == CAP_UNBOUNDED {
                ProcCount::ZERO
            } else {
                later_procs(per, x, si, at, i, u)
            };
            let r = d.survival(others, caps[si]);
            match usize::from(d.owner).checked_sub(1) {
                Some(k) => {
                    if let Some(c) = child.get_mut(k) {
                        *c += tick * r;
                    }
                }
                None => out[si] += tick * r,
            }
        }
    }
    // ELE, GAS: the "+1" of each tick group (E-8.11), once per landing point of the event's ticks, shared by the
    // group's events in proportion to their presence (Decision of E-8.11; cap ∞ on ordinary targets).
    for s in [StatusType::ELE, StatusType::GAS] {
        let si = s.index();
        let Some(d0) = ev
            .dots
            .iter()
            .find(|d| d.status == s && d.group_plus_one > 0.0 && d.owner == 0)
        else {
            continue;
        };
        let ax = d0.group_plus_one / d0.weight.max(f64::MIN_POSITIVE);
        let side = tick_side(ctx, en, ra, s, class, inp.view);
        for m in 0..d0.ticks {
            let u = at + grid(d0.delta + f64::from(m));
            let groups = side.groups();
            let es_u = state_at(cx, inp, x, u, (u == at).then_some(i + 1), d_us, &groups);
            let f = side.factor_with(Some(&arm), &es_u);
            let (presence, share) = group_presence(per, x, si, i, u, d0);
            out[si] += ax * presence * share * f;
        }
    }
    (out, child)
}

/// The conditional count of 08 E-8.9 step 4b without the earlier instances of the seed's own event (`sib`, the E-8.3
/// form of their procs): their certain part and mean come off, and their probability of no proc divides Z out (when
/// they hold a certain proc the rest's Z is kept).
fn without_siblings(c: LiveCount, sib: ProcCount) -> LiveCount {
    if sib.eta <= 0.0 && sib.certain <= 0.0 {
        return c;
    }
    let cert = sib.certain.round().max(0.0) as u32;
    LiveCount {
        certain: c.certain.saturating_sub(cert),
        mu: (c.mu - (sib.eta - sib.certain).max(0.0)).max(0.0),
        z: if sib.certain <= 0.0 && sib.z > 0.0 {
            (c.z / sib.z).min(1.0)
        } else {
            c.z
        },
        ..c
    }
}

/// The state at grid time `u` for a P2 consumer (occurrences strictly before u), with the live counts of the statuses
/// `need` (every status when empty) and the Heat state when HEA is among them.
fn state_at(
    cx: &EvalCtx,
    inp: &SteadyIn,
    x: &[EventCounts],
    u: i64,
    before_slot: Option<usize>,
    d_us: &[i64; N_ST],
    need: &[StatusType],
) -> EvState {
    let ra = inp.ra;
    let caps = view_caps(ra, inp.view);
    let mut p = fresh_point();
    p.og_present = inp.view == View::Overguard;
    p.n_ext = ra.status.n_ext;
    let mut live = [LiveCount::default(); N_ST];
    for s in 0..N_ST {
        if !need.is_empty() && !need.iter().any(|n| n.index() == s) {
            continue;
        }
        live[s] = live_at(
            inp.period,
            x,
            s,
            d_us[s],
            u,
            before_slot,
            None,
            ra.status.n_ext[s],
            caps[s],
        );
    }
    let heat = if need.is_empty() || need.contains(&StatusType::HEA) {
        heat_at(cx, inp, x, u, before_slot, d_us, None)
    } else {
        HeatDist::default()
    };
    let mut st = EvState::of(&p, ra, inp.view);
    st.live = live;
    st.heat = heat;
    st
}

/// The procs of s of the occurrences after the seed's event (time `at`, slot i) and strictly before u (E-8.11 X_ι(u)
/// without the event's own later instances, which `DotTerm::later` holds).
fn later_procs(per: &Period, x: &[EventCounts], s: usize, at: i64, i: usize, u: i64) -> ProcCount {
    let mut c = ProcCount::ZERO;
    for (j, xj) in x.iter().enumerate() {
        // Occurrences in (at, u), plus those at `at` after slot i in order.
        let mut k = per.count(j, at, u, false);
        if j > i {
            k += per.count(j, at - 1, at, true) - per.count(j, at - 1, at, false);
        }
        if k == 0 {
            continue;
        }
        let kf = f64::from(k);
        c = c.plus(ProcCount {
            certain: kf * xj.certain[s],
            eta: kf * xj.eta[s],
            z: libm::pow(1.0 - xj.pi[s], kf),
        });
    }
    c
}

/// The presence of the ELE/GAS tick group landing at u (E-8.11: `1 − Π_{e ticking at u} (1 − π_{s,e})`, cap ∞) and
/// the share of the registration `d` of slot i in it (`π_i / Σ π` over the group's events).
fn group_presence(
    per: &Period,
    x: &[EventCounts],
    s: usize,
    i: usize,
    u: i64,
    d: &crate::ev::dot::DotTerm,
) -> (f64, f64) {
    let step = grid(1.0);
    let mut z = 1.0;
    let mut sum_pi = 0.0;
    for (j, xj) in x.iter().enumerate() {
        if xj.pi[s] <= 0.0 {
            continue;
        }
        for m in 0..d.ticks {
            let t = u - grid(d.delta) - i64::from(m) * step;
            // Is there an occurrence of slot j at grid time t?
            let k = per.count(j, t - 1, t, true) - per.count(j, t - 1, t, false);
            if k > 0 {
                z *= 1.0 - xj.pi[s];
                sum_pi += xj.pi[s];
            }
        }
    }
    let own = x[i].pi[s];
    let share = if sum_pi > 0.0 { own / sum_pi } else { 0.0 };
    // The registration carries the event's procs of s (its weight); the share converts the group "+1" to it.
    ((1.0 - z), share)
}

/// `dps_burst` and `dps_sustained` of one unit on one view (08 E-8.14).
#[derive(Debug, Clone, PartialEq)]
pub struct SteadyOut {
    /// The burst evaluation (ρ = 1).
    pub burst: SteadyView,
    /// The sustained evaluation (ρ of the cycle); the burst one again when ρ = 1 (attacks without reload).
    pub sustained: SteadyView,
    /// The cycle (EFR, duty …).
    pub cycle: CycleStats,
    /// Kohm family (06 E-6.18, E-6.27; 08 §8.5): the burst evaluation with the pellet mean η_pel·P_max of 06 §10.4
    /// (`dmg_per_mag = N_mag·dmg_per_shot_η`); `None` for other attacks. Addition of T15b.
    pub kohm_eta: Option<SteadyView>,
}

/// The children of a unit's steady evaluation (08 E-8.13, E-8.14, §9; R-T15a-12 (b)): its zero-delay member children
/// (instances of the period's shots), its delayed member children (events of their own) and whether the period's
/// own shots are the unit's (false: a child-only unit with T-22 off). Addition of T15b.
#[derive(Clone, Copy)]
pub struct UnitKids<'a> {
    /// Zero-delay children ([`SteadyIn::children`]).
    pub zero: &'a [ChildUnit<'a>],
    /// Delayed children ([`SteadyIn::delayed`]).
    pub delayed: &'a [DelayedChild<'a>],
    /// [`SteadyIn::root_member`].
    pub root_member: bool,
}

impl UnitKids<'_> {
    /// A unit of the period's own shots alone.
    pub const NONE: UnitKids<'static> = UnitKids {
        zero: &[],
        delayed: &[],
        root_member: true,
    };
}

/// 08 E-8.14 for a ranged unit of one attack: the period of [`Period::of_ranged`] from the steady cycle of 06 §10, the
/// burst state (ρ = 1, burst means) and the sustained state (ρ of E-6.29, sustained means; 06 §10.4); `None` for a
/// gauge-gated attack (no steady metrics, 08 E-8.14). Without a source (no gate split, no evaluator terms; see
/// [`SteadyIn::src`]); [`steady_build`] is the full form.
pub fn steady_ranged(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    view: View,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    steady_ranged_src(cx, ra, mechs, None, view, ws)
}

fn steady_ranged_src(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    src: Option<AttackSource>,
    view: View,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    let sc = ws.steady_cycle(&cx.stage, ra.attack, ra.roles, &ra.firing);
    let period = Period::of_ranged(ra, &sc.cycle)?;
    let snp = sniper_mean(cx, ra);
    let means = (
        ShotMeans::ranged(ra, &sc.means, snp, false),
        ShotMeans::ranged(ra, &sc.means, snp, true),
    );
    Some(steady_of_means(
        cx, ra, mechs, src, &period, sc.cycle, means, view, ws,
    ))
}

/// 08 E-8.14 for the attack of an [`AttackSource`] (engine.md §7.4, 08 §5.10): resolved at its mean, its gates split
/// and its dynamic terms applied in the fixed point; ranged or melee (`b` the bundle of the melee tables). Addition of
/// T15a.
pub fn steady_build(
    cx: &EvalCtx,
    src: AttackSource,
    view: View,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    let ra = src.resolve(GateAssign::Mean, &[]);
    let mechs = src.mechs(&ra);
    if ra.melee.is_some() {
        steady_melee_src(cx, src.engine.bundle(), &ra, &mechs, Some(src), view, ws)
    } else {
        steady_ranged_src(cx, &ra, &mechs, Some(src), view, ws)
    }
}

/// 08 E-8.14 for a ranged unit of an [`AttackSource`] with its zero-delay children (08 §4.2, E-8.13: the child unit on
/// the parent's period, its instances in the parent's events; `SteadyView::children` reports their steady DPS), as
/// [`steady_build`] otherwise. Addition of T15b; [`steady_build_unit`] is the full form (delayed children, child-only
/// units, melee).
pub fn steady_build_children(
    cx: &EvalCtx,
    src: AttackSource,
    view: View,
    children: &[ChildUnit],
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    steady_build_unit(
        cx,
        src,
        view,
        UnitKids {
            zero: children,
            delayed: &[],
            root_member: true,
        },
        ws,
    )
}

/// 08 E-8.14 for the unit of an [`AttackSource`] (its firing attack, ranged or melee) with its children `kids`: the
/// zero-delay ones in the period's events, the delayed ones as events of their own at the parent's rate with their own
/// arrival state (R-T15a-12 (b)), the period's own instances absent for a child-only unit (08 §9, E-8.14 child unit);
/// for the Kohm family also the burst evaluation at the pellet mean η_pel·P_max (08 §8.5, [`SteadyOut::kohm_eta`]).
/// Addition of T15b.
pub fn steady_build_unit(
    cx: &EvalCtx,
    src: AttackSource,
    view: View,
    kids: UnitKids,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    let ra = src.resolve(GateAssign::Mean, &[]);
    let mechs = src.mechs(&ra);
    steady_build_unit_with(cx, src, &ra, &mechs, view, kids, ws)
}

/// [`steady_build_unit`] with the attack already resolved at its mean (`src.resolve(GateAssign::Mean, &[])`) and its
/// mechanics (`src.mechs`): a prepared unit's own (`ev::group::UnitPrep` holds both), so the steady metrics of a unit
/// resolve it once. Addition of T15c.
pub fn steady_build_unit_with(
    cx: &EvalCtx,
    src: AttackSource,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    view: View,
    kids: UnitKids,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    let ra = *ra;
    if ra.melee.is_some() {
        let (period, cycle) = melee_period(cx, src.engine.bundle(), &ra, ws)?;
        return Some(steady_of_unit(
            cx,
            &ra,
            mechs,
            Some(src),
            &period,
            cycle,
            (ShotMeans::NONE, ShotMeans::NONE),
            view,
            kids,
            ws,
        ));
    }
    let sc = ws.steady_cycle(&cx.stage, ra.attack, ra.roles, &ra.firing);
    let period = Period::of_ranged(&ra, &sc.cycle)?;
    let snp = sniper_mean(cx, &ra);
    let m_burst = ShotMeans::ranged(&ra, &sc.means, snp, false);
    let m_sust = ShotMeans::ranged(&ra, &sc.means, snp, true);
    let mut out = steady_of_unit(
        cx,
        &ra,
        mechs,
        Some(src),
        &period,
        sc.cycle,
        (m_burst, m_sust),
        view,
        kids,
        ws,
    );
    if ra.firing.sched.kohm_max_pellets > 0 {
        let eta = ShotMeans {
            kohm_pellets: m_sust.kohm_pellets,
            ..m_burst
        };
        out.kohm_eta = Some(if eta == m_burst {
            out.burst.clone()
        } else {
            steady_view(
                cx,
                &SteadyIn {
                    ra: &ra,
                    mechs,
                    period: &period,
                    rho: 1.0,
                    view,
                    means: eta,
                    src: Some(src),
                    children: kids.zero,
                    delayed: kids.delayed,
                    root_member: kids.root_member,
                },
                ws,
            )
        });
    }
    Some(out)
}

/// The melee period and cycle of 07 E-7.37 (`schedule::melee::melee_steady` on the attack's plan and the scenario's
/// combo tables); `None` without a melee part, a plan or a period; a schedule error goes to `ws`.
fn melee_period(
    cx: &EvalCtx,
    b: &wfd_model::Bundle,
    ra: &ResolvedAttack,
    ws: &mut Workspace,
) -> Option<(Period, CycleStats)> {
    let cm = cx.cs.melee.as_ref()?;
    let plan = cm.plan(ra.attack)?;
    let tables = cm.tables.tables_for(b, &cx.cs.weapon.weapon)?;
    let st = match crate::schedule::melee::melee_steady(&cx.stage, ra, plan, &tables) {
        Ok(st) => st,
        Err(e) => {
            ws.fail(e);
            return None;
        }
    };
    let period = Period::of_melee(&st)?;
    let cycle = CycleStats {
        efr: period.slots.len() as f64 / period.t_per,
        duty: 1.0,
        t_loop: period.t_per,
        ..CycleStats::default()
    };
    Some((period, cycle))
}

/// 08 E-8.14 for a melee unit (07 E-7.37): the period of [`Period::of_melee`] from `schedule::melee::melee_steady` on the
/// attack's plan and the scenario's combo tables (`cs.melee`); `dps_sustained` = `dps_burst` (melee has no reload, 08
/// E-8.14). `None` without a melee part, a plan or a period (the 60 s fallback of E-7.37 is T15b's window walk).
pub fn steady_melee(
    cx: &EvalCtx,
    b: &wfd_model::Bundle,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    view: View,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    steady_melee_src(cx, b, ra, mechs, None, view, ws)
}

fn steady_melee_src(
    cx: &EvalCtx,
    b: &wfd_model::Bundle,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    src: Option<AttackSource>,
    view: View,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    let (period, cycle) = melee_period(cx, b, ra, ws)?;
    Some(steady_of_means(
        cx,
        ra,
        mechs,
        src,
        &period,
        cycle,
        (ShotMeans::NONE, ShotMeans::NONE),
        view,
        ws,
    ))
}

/// 08 E-8.14 on a given period and cycle, without schedule means or source.
pub fn steady_of(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    period: &Period,
    cycle: CycleStats,
    view: View,
    ws: &mut Workspace,
) -> SteadyOut {
    steady_of_means(
        cx,
        ra,
        mechs,
        None,
        period,
        cycle,
        (ShotMeans::NONE, ShotMeans::NONE),
        view,
        ws,
    )
}

/// 08 E-8.14 on a given period and cycle with the burst and sustained means (06 §10.4) and an optional source.
#[allow(clippy::too_many_arguments)]
pub fn steady_of_means(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    src: Option<AttackSource>,
    period: &Period,
    cycle: CycleStats,
    means: (ShotMeans, ShotMeans),
    view: View,
    ws: &mut Workspace,
) -> SteadyOut {
    steady_of_unit(
        cx,
        ra,
        mechs,
        src,
        period,
        cycle,
        means,
        view,
        UnitKids::NONE,
        ws,
    )
}

/// [`steady_of_means`] for a unit with children ([`UnitKids`]).
#[allow(clippy::too_many_arguments)]
fn steady_of_unit(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    src: Option<AttackSource>,
    period: &Period,
    cycle: CycleStats,
    means: (ShotMeans, ShotMeans),
    view: View,
    kids: UnitKids,
    ws: &mut Workspace,
) -> SteadyOut {
    let mk = |rho: f64, means: ShotMeans| SteadyIn {
        ra,
        mechs,
        period,
        rho,
        view,
        means,
        src,
        children: kids.zero,
        delayed: kids.delayed,
        root_member: kids.root_member,
    };
    let burst = steady_view(cx, &mk(1.0, means.0), ws);
    let rho = if cycle.duty > 0.0 { cycle.duty } else { 1.0 };
    let sustained = if rho >= 1.0 && means.1 == means.0 {
        burst.clone()
    } else {
        steady_view(cx, &mk(rho, means.1), ws)
    };
    SteadyOut {
        burst,
        sustained,
        cycle,
        kohm_eta: None,
    }
}

/// 06 E-6.16a: the exact pmf of the sniper-combo counter over the shot sequence (shift by the pellets p_i =
/// floor(MS) + Bernoulli(frac(MS)) of each shot, each decay a shift by −1 clamped at 0) and per shot `E[c after]`,
/// the unconditional `E[M_snp]` and the pellet-weighted `M̄_snp,i`. `hits` are the hit times of the shots, `decays`
/// the decay times (a decay at or before a hit applies before it, 06 E-6.16 on the grid).
pub fn sniper_pmf(hits: &[f64], decays: &[f64], ms: f64, c_min: u32) -> Vec<SniperShot> {
    let n = ms.floor() as usize;
    let f = ms - ms.floor();
    let mut pmf: Vec<f64> = vec![1.0];
    let mut d = 0usize;
    let mut out = Vec::with_capacity(hits.len());
    for h in hits {
        while d < decays.len() && grid(decays[d]) <= grid(*h) {
            let mut next = vec![0.0; pmf.len()];
            for (c, p) in pmf.iter().enumerate() {
                next[c.saturating_sub(1)] += p;
            }
            pmf = next;
            d += 1;
        }
        let mut next = vec![0.0; pmf.len() + n + 1];
        let (mut e_m, mut e_mp, mut e_c) = (0.0, 0.0, 0.0);
        for (c, p) in pmf.iter().enumerate() {
            for (pp, wp) in [(n, 1.0 - f), (n + 1, f)] {
                if wp <= 0.0 {
                    continue;
                }
                let after = c + pp;
                let m = crate::schedule::sniper_combo_mult(after as u64, c_min);
                next[after] += p * wp;
                e_m += p * wp * m;
                e_mp += p * wp * pp as f64 * m;
                e_c += p * wp * after as f64;
            }
        }
        pmf = next;
        out.push(SniperShot {
            mean_counter: e_c,
            mean_mult: e_m,
            pellet_weighted: if ms > 0.0 { e_mp / ms } else { e_m },
        });
    }
    out
}

/// One shot of [`sniper_pmf`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SniperShot {
    /// E[c after the shot].
    pub mean_counter: f64,
    /// E[M_snp] of the shot (unweighted; children with a count independent of the pellets).
    pub mean_mult: f64,
    /// M̄_snp,i (E-6.16a, pellet-weighted; the shot's pellets, DoT seeds and per-projectile children).
    pub pellet_weighted: f64,
}

/// Stage adapter `sniper_combo` (06 E-6.16a, 10.4 η_snp; T15a, R-T09-6, T08a-R5): the inputs of stage `schedule` plus
/// `ms` → `{ sniper_counter_mean[i], m_snp_mean[i], m_snp_pellet_weighted[i], eta_snp }` over the shots of the schedule
/// (η_snp: the mean of M̄_snp,i over the shots fired at or before t_win). The shot times come from T08a's `schedule`
/// adapter; the decays follow 06 E-6.16 (every D_snp of idle time after a hit, grid).
pub fn stage_sniper_combo(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::stage_registry::{bad, num, num_or};
    use serde_json::json;
    let ms = num_or(v, "ms", 1.0)?;
    let c_min = num(v, "sniper_min")? as u32;
    let d_snp = num(v, "sniper_decay")?;
    let t_win = num(v, "t_win")?;
    let mut sched_in = v.clone();
    if let Some(m) = sched_in.as_object_mut() {
        m.remove("ms");
    }
    let s = crate::schedule::ranged::stage_schedule(&sched_in)?;
    let shots: Vec<f64> = s
        .get("shots")
        .and_then(|x| x.as_array())
        .ok_or_else(|| bad("the schedule has no shots"))?
        .iter()
        .filter_map(serde_json::Value::as_f64)
        .collect();
    // 06 E-6.16: decays at h_prev + m·D_snp while ĥ_prev + m·D̂ ≤ ĥ_i.
    let mut decays = Vec::new();
    for w in shots.windows(2) {
        let gap = grid(w[1]) - grid(w[0]);
        let d = grid(d_snp);
        if d > 0 {
            for m in 1..=(gap / d) {
                decays.push(w[0] + m as f64 * d_snp);
            }
        }
    }
    let sh = sniper_pmf(&shots, &decays, ms, c_min);
    let in_win: Vec<&SniperShot> = shots
        .iter()
        .zip(&sh)
        .filter(|(t, _)| grid(**t) <= grid(t_win))
        .map(|(_, s)| s)
        .collect();
    let eta = if in_win.is_empty() {
        1.0
    } else {
        in_win.iter().map(|s| s.pellet_weighted).sum::<f64>() / in_win.len() as f64
    };
    Ok(json!({
        "sniper_counter_mean": sh.iter().map(|s| s.mean_counter).collect::<Vec<_>>(),
        "m_snp_mean": sh.iter().map(|s| s.mean_mult).collect::<Vec<_>>(),
        "m_snp_pellet_weighted": sh.iter().map(|s| s.pellet_weighted).collect::<Vec<_>>(),
        "eta_snp": eta,
    }))
}

/// Stage adapter `steady_period` (08 E-8.13, E-8.14 for a melee period of 07 E-7.37; T15a): `{ period, hits: [{ m }],
/// y, cc, cdm, p_vig?, h? }` → `{ e_damage[i], dps_burst }`: each hit's expected damage `Y·M·E[c]` (02 E-2.7, E-2.8 at
/// the hit's CC; the type sum of q at 1) and `D_per/T_per`.
pub fn stage_steady_period(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::stage_registry::{bad, num, num_or, only};
    use serde_json::json;
    only(
        v,
        "steady_period",
        &["period", "hits", "y", "cc", "cdm", "p_vig", "h"],
    )?;
    let t_per = num(v, "period")?;
    let y = num(v, "y")?;
    let cc = num(v, "cc")?;
    let cdm = num(v, "cdm")?;
    let p_vig = num_or(v, "p_vig", 0.0)?;
    let h = num_or(v, "h", 1.0)?;
    let d = crate::resolve::crit_tiers(cc, p_vig, 0);
    let e_c = d.expected_factor(cdm, h, 0.0);
    let hits = v
        .get("hits")
        .and_then(|x| x.as_array())
        .ok_or_else(|| bad("hits: a list"))?;
    let mut dmg = Vec::with_capacity(hits.len());
    for hit in hits {
        let m = num(hit, "m")?;
        dmg.push(y * m * e_c);
    }
    let d_per: f64 = dmg.iter().sum();
    Ok(json!({ "e_damage": dmg, "dps_burst": d_per / t_per, "e_c": e_c }))
}

#[cfg(test)]
#[path = "steady_tests.rs"]
mod tests;
