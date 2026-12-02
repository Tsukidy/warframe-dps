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
//! carries `heat_pending` for an attack with Heat procs until T15b fills them.

use smallvec::SmallVec;
use wfd_model::message::EngineKey;
use wfd_model::{N_ST, StatusType, View};

use crate::EvalCtx;
use crate::ev::dot::ProcCount;
use crate::ev::joint::HeatDist;
use crate::ev::kernel::{EvState, EventEv, PointState, event, fresh_point, tick_side};
use crate::ev::opt_kernel::Workspace;
use crate::ev::poisson::LiveCount;
use crate::mechanics::MechInst;
use crate::resolve::ResolvedAttack;
use crate::schedule::{CycleStats, ShotFlags, ShotRec, grid};
use crate::spec_constants::{
    EV_STEADY_DAMP_FROM, EV_STEADY_MAX_ITER, EV_STEADY_TOL, TIME_GRID_PER_S,
};
use crate::status::CAP_UNBOUNDED;
use crate::status::rules::{duration, heat_down_interval, heat_up_interval, sd_eff};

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
}

impl EventCounts {
    fn of(ev: &EventEv) -> EventCounts {
        EventCounts {
            eta: ev.eta,
            pi: ev.pi,
            certain: ev.certain,
        }
    }

    /// The sustained thinning of 08 E-8.13: every event kept with probability ρ (η → ρη, π → ρπ; certain procs become
    /// random with mean ρ·c).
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
        o
    }

    fn max_change(&self, o: &EventCounts) -> f64 {
        let mut m: f64 = 0.0;
        for s in 0..N_ST {
            for (a, b) in [
                (self.eta[s], o.eta[s]),
                (self.pi[s], o.pi[s]),
                (self.certain[s], o.certain[s]),
            ] {
                m = m.max((a - b).abs() / b.abs().max(1.0));
            }
        }
        m
    }

    fn mix(&self, o: &EventCounts) -> EventCounts {
        let mut r = *self;
        for s in 0..N_ST {
            r.eta[s] = 0.5 * (self.eta[s] + o.eta[s]);
            r.pi[s] = 0.5 * (self.pi[s] + o.pi[s]);
            r.certain[s] = o.certain[s];
        }
        r
    }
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
/// at or after `from` (`i64::MIN`: every earlier occurrence; else the conditional count of E-8.9 step 4b without the
/// seed's window `W_g`), with the external stacks and the cap of the view.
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
    let lo = if d_us == i64::MAX {
        i64::MIN
    } else {
        at - d_us
    };
    for (j, xj) in x.iter().enumerate() {
        if xj.pi[s] <= 0.0 && xj.eta[s] <= 0.0 {
            continue;
        }
        let at_hi = before_slot.is_some_and(|i| j < i);
        let mut k = if lo == i64::MIN {
            // A proc that never expires: every past occurrence (presence 1 for π > 0).
            1_000_000
        } else {
            per.count(j, lo, at, at_hi)
        };
        if let Some((t0, i0)) = from {
            // Only the occurrences at or after the seed's event (t0, slot i0): drop those before it.
            let before = per.count(j, lo, t0, j < i0);
            k = k.saturating_sub(before);
        }
        if k == 0 {
            continue;
        }
        let kf = f64::from(k);
        c += kf * xj.certain[s];
        mu += kf * (xj.eta[s] - xj.certain[s]).max(0.0);
        z *= (1.0 - xj.pi[s]).powf(kf);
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
        if te < tau && tau - te < 4 * h_up {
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
    let p_dead = (-lambda * d).exp();
    let r_ign = lambda * p_dead;
    let w = |j: f64| (-lambda * j * h_dn).exp() - (-lambda * (j + 1.0) * h_dn).exp();
    let steps = f64::from(crate::spec_constants::HEAT_STRIP_STEPS);
    let w0 = (-lambda * steps * h_dn).exp();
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
            parsed.push((grid(t), -(-eta).exp_m1()));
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

/// The inputs of a steady evaluation of one unit on one view: the period, ρ (1 for `dps_burst`), the mechanics.
pub struct SteadyIn<'a> {
    /// The attack.
    pub ra: &'a ResolvedAttack,
    /// Its mechanics (`mechanics::instances`).
    pub mechs: &'a [MechInst],
    /// The period.
    pub period: &'a Period,
    /// The duty ρ (06 E-6.29): 1 for `dps_burst`, the cycle-average rate for `dps_sustained`.
    pub rho: f64,
    /// The view.
    pub view: View,
}

/// The steady evaluation of one unit on one view at one ρ (08 E-8.13, E-8.14).
#[derive(Debug, Clone, PartialEq)]
pub struct SteadyView {
    /// The DPS: `ρ·D_per/T_per + Σ_s λ_s·L_s` (+ H, T15b).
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
    /// The unit has Heat procs: `H_burst`/`H_sust` of E-8.14 are T15b's window walks (E-8.8) and are not in `dps`.
    pub heat_pending: bool,
}

/// The caps of the view (03 E-3.2, 08 §4.5).
fn view_caps(ra: &ResolvedAttack, view: View) -> [u8; N_ST] {
    if view == View::Overguard {
        ra.status.caps_og
    } else {
        ra.status.caps
    }
}

/// The arrival state of slot `i` (08 E-8.13, A-10) from the per-event quantities `x` (thinned already for ρ < 1).
fn arrival(
    cx: &EvalCtx,
    inp: &SteadyIn,
    x: &[EventCounts],
    i: usize,
    d_us: &[i64; N_ST],
    conds: &CondStates,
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
    let mut live = [LiveCount::default(); N_ST];
    let mut own = [0u32; N_ST];
    for s in 0..N_ST {
        live[s] = live_at(
            per,
            x,
            s,
            d_us[s],
            at,
            Some(i),
            None,
            ra.status.n_ext[s],
            caps[s],
        );
        p.mu[s] = live[s].mu;
        p.certain[s] = u8::try_from(live[s].certain).unwrap_or(u8::MAX);
        p.z[s] = live[s].z;
        own[s] = if d_us[s] == i64::MAX {
            0
        } else {
            per.count(i, at - d_us[s], at, false)
        };
    }
    // Heat presence and strip at the arrival (E-8.5, E-8.6 on the periodic list).
    let heat = heat_at(cx, inp, x, at, Some(i), d_us);
    p.heat_present = heat.presence();
    p.heat_strip = heat.strip();
    let mut state = EvState::of(&p, ra, inp.view);
    state.live = live;
    state.heat = heat;
    Arrival { state, own }
}

/// The Heat state at grid time `at` over the periodic list (E-8.5, E-8.6), consumers in P4 (`before_slot`) or P2.
fn heat_at(
    cx: &EvalCtx,
    inp: &SteadyIn,
    x: &[EventCounts],
    at: i64,
    before_slot: Option<usize>,
    d_us: &[i64; N_ST],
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
    let mut evs: Vec<(i64, usize, f64)> = Vec::new();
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
                evs.push((g, j, xj.pi[h]));
            }
        }
    }
    evs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let list: Vec<(i64, f64)> = evs.iter().map(|(t, _, p)| (*t, *p)).collect();
    strip_counter(&list, at, d, h_up, h_dn)
}

/// 08 E-8.13 and E-8.14 for one unit on one view at duty ρ: the fixed point of the per-event quantities at the arrival
/// states, then `ρ·D_per/T_per + Σ_s λ_s·L_s` (Little's law with tick-time states, two-time CO expectations and cap
/// survival, 08 §5.7). Warns `ev.steady.no_convergence` in `ws` after 200 iterations.
pub fn steady_view(cx: &EvalCtx, inp: &SteadyIn, ws: &mut Workspace) -> SteadyView {
    let per = inp.period;
    let ra = inp.ra;
    let n = per.slots.len();
    let d_us = durations_us(cx, ra);
    let rho = inp.rho.clamp(0.0, 1.0);
    // x⁽⁰⁾: the per-event quantities at the fresh target state.
    let fresh = EvState::fresh(ra, inp.view);
    let mut x: Vec<EventCounts> = per
        .slots
        .iter()
        .map(|s| EventCounts::of(&event(cx, inp.mechs, ra, &s.shot, &fresh, inp.view)))
        .collect();
    let mut events: Vec<EventEv> = Vec::with_capacity(n);
    let mut arrivals: Vec<Arrival> = Vec::with_capacity(n);
    let mut converged = false;
    let mut it = 0;
    // The magazine cycle of the reload- and magazine-driven triggers (06 §10), only when a condition needs it.
    let cycle_t = if cx.conditions.is_empty() || ra.melee.is_some() {
        None
    } else {
        let c =
            crate::schedule::ranged::steady_cycle(&cx.stage, ra.attack, ra.roles, &ra.firing).cycle;
        (c.t_rel > 0.0).then_some(c.t_mag + c.t_rel)
    };
    let mut conds = CondStates {
        stacks: [0.0; crate::ev::kernel::MAX_COND_VARS],
        switch_on: crate::ev::kernel::switch_uptimes(cx),
    };
    while it < EV_STEADY_MAX_ITER {
        it += 1;
        let xt: Vec<EventCounts> = x.iter().map(|e| e.thinned(rho)).collect();
        arrivals = (0..n)
            .map(|i| arrival(cx, inp, &xt, i, &d_us, &conds))
            .collect();
        events = per
            .slots
            .iter()
            .zip(&arrivals)
            .map(|(s, a)| event(cx, inp.mechs, ra, &s.shot, &a.state, inp.view))
            .collect();
        let next: Vec<EventCounts> = events.iter().map(EventCounts::of).collect();
        let next_conds = cond_states(cx, inp, &events, rho, &conds, cycle_t);
        let change = x
            .iter()
            .zip(&next)
            .map(|(a, b)| a.max_change(b))
            .fold(0.0, f64::max)
            .max(conds.max_change(&next_conds));
        let damp = it >= EV_STEADY_DAMP_FROM;
        x = if damp {
            x.iter().zip(&next).map(|(a, b)| a.mix(b)).collect()
        } else {
            next
        };
        conds = if damp {
            conds.mix(&next_conds)
        } else {
            next_conds
        };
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
    let xt: Vec<EventCounts> = x.iter().map(|e| e.thinned(rho)).collect();
    let d_per: f64 = events.iter().map(EventEv::damage).sum();
    let mut dot_per = [0.0; N_ST];
    for (i, ev) in events.iter().enumerate() {
        let landed = dot_landed(cx, inp, &xt, i, ev, &d_us);
        for s in 0..N_ST {
            dot_per[s] += landed[s];
        }
    }
    let scale = rho / per.t_per;
    let mut dps_dot = [0.0; N_ST];
    for s in 0..N_ST {
        dps_dot[s] = scale * dot_per[s];
    }
    let dps_direct = scale * d_per;
    let heat_pending = events.iter().any(|e| e.heat_v > 0.0);
    SteadyView {
        dps: dps_direct + dps_dot.iter().sum::<f64>(),
        dps_direct,
        dps_dot,
        d_per,
        dot_per,
        events,
        arrivals,
        converged,
        iterations: it,
        heat_pending,
    }
}

/// The steady states of the build's dynamic conditions (08 E-8.13 fixed-point components): E[stacks] of each class (b)
/// condition (04 E-4.9, 08 E-8.15b) and the on-probability of each switch (u_e), by position in `EvalCtx::conditions`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CondStates {
    stacks: [f64; crate::ev::kernel::MAX_COND_VARS],
    switch_on: [f64; crate::ev::kernel::MAX_COND_VARS],
}

impl CondStates {
    fn max_change(&self, o: &CondStates) -> f64 {
        self.stacks
            .iter()
            .zip(&o.stacks)
            .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
            .fold(0.0, f64::max)
    }

    fn mix(&self, o: &CondStates) -> CondStates {
        let mut r = *o;
        for (r, a) in r.stacks.iter_mut().zip(self.stacks) {
            *r = 0.5 * (*r + a);
        }
        r
    }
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

/// The steady rate λ of successful triggers of a class (b) condition's gain event (04 E-4.9): `on_hit` per hit unit
/// (pellets, shots, instances), `on_crit` and `on_big_crit` per pellet with P(k ≥ 1), P(k ≥ 2), `on_status(s)` the proc
/// rate λ_s, `on_headshot` / `on_weak_point_hit` the direct hits on such a part, `on_fire` the shots, `on_reload` and
/// the first/last shot one per magazine cycle; times the trigger's chance and the duty ρ (events thinned, E-8.13).
/// Other triggers (user-driven classes) have no steady rate here: 0.
fn trigger_rate(
    gain: &wfd_model::Cond,
    inp: &SteadyIn,
    events: &[EventEv],
    rho: f64,
    cycle_t: Option<f64>,
) -> f64 {
    use wfd_model::{HitUnit, TriggerId};
    let Some((trig, chance, unit)) = gain_trigger(gain) else {
        return 0.0;
    };
    let t = inp.period.t_per;
    let ra = inp.ra;
    let sum = |f: &dyn Fn(&crate::ev::kernel::InstanceSummary) -> f64| -> f64 {
        events
            .iter()
            .flat_map(|e| e.instances.iter())
            .map(|i| i.w * f(i))
            .sum::<f64>()
    };
    let shots = events.len() as f64;
    let hits = match unit {
        HitUnit::Shot | HitUnit::Input => shots,
        HitUnit::Pellet | HitUnit::Instance => sum(&|_| 1.0),
    };
    let per_magazine = cycle_t.map_or(0.0, |c| if c > 0.0 { t / c } else { 0.0 });
    let per_period = match trig {
        TriggerId::OnHit => hits,
        TriggerId::OnFire => shots,
        TriggerId::OnCrit => sum(&|i| i.p_crit),
        TriggerId::OnBigCrit => sum(&|i| i.p_big),
        TriggerId::OnStatus(s) => events.iter().map(|e| e.eta[s.index()]).sum(),
        TriggerId::OnHeadshot if ra.part.direct.headshot => hits,
        TriggerId::OnWeakPointHit if ra.part.direct.weak_point => hits,
        TriggerId::OnReload
        | TriggerId::OnReloadFromEmpty
        | TriggerId::FirstShot
        | TriggerId::LastShot => return chance * per_magazine / t,
        _ => 0.0,
    };
    chance * rho * per_period / t
}

/// The next condition states from the events of one fixed-point iteration (04 E-4.9, 08 E-8.15b).
fn cond_states(
    cx: &EvalCtx,
    inp: &SteadyIn,
    events: &[EventEv],
    rho: f64,
    prev: &CondStates,
    cycle_t: Option<f64>,
) -> CondStates {
    let mut out = *prev;
    for (p, id) in cx
        .conditions
        .iter()
        .enumerate()
        .take(crate::ev::kernel::MAX_COND_VARS)
    {
        if let Some(crate::compile::CompiledCondition {
            kind: crate::compile::CondKind::Stacks(sc),
            ..
        }) = cx.cs.conditions.get(usize::from(*id))
        {
            let lambda = trigger_rate(&sc.gain, inp, events, rho, cycle_t);
            out.stacks[p] =
                crate::ev::cond_stacks::steady_stacks(sc.stacks.as_ref(), lambda, None).mean;
        }
    }
    out
}

/// The landed DoT of the procs of slot i's event (08 §5.7, E-8.11): per registration, its ticks at `o_i + δ + m` with
/// the tick-time state of the periodic list, the two-time conditional expectation of each seed group (E-8.9 step 4b)
/// and the survival under the cap; ELE and GAS add their tick group's "+1" at the group's presence.
fn dot_landed(
    cx: &EvalCtx,
    inp: &SteadyIn,
    x: &[EventCounts],
    i: usize,
    ev: &EventEv,
    d_us: &[i64; N_ST],
) -> [f64; N_ST] {
    let ctx = &cx.stage;
    let en = &cx.cs.enemy;
    let ra = inp.ra;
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
    let arm = crate::ev::joint::ArmModel::of(ctx, ra, en, 0.0);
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
                es_c.live[gi] = live_at(
                    per,
                    x,
                    gi,
                    d_us[gi],
                    u,
                    None,
                    Some((at, i)),
                    ra.status.n_ext[gi],
                    caps[gi],
                );
                if g == StatusType::HEA {
                    es_c.heat = HeatDist::default(); // no Heat before the seed: Heat only from the seed's event on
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
            out[si] += tick * r;
        }
    }
    // ELE, GAS: the "+1" of each tick group (E-8.11), once per landing point of the event's ticks, shared by the
    // group's events in proportion to their presence (Decision of E-8.11; cap ∞ on ordinary targets).
    for s in [StatusType::ELE, StatusType::GAS] {
        let si = s.index();
        let Some(d0) = ev
            .dots
            .iter()
            .find(|d| d.status == s && d.group_plus_one > 0.0)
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
    out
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
        heat_at(cx, inp, x, u, before_slot, d_us)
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
            z: (1.0 - xj.pi[s]).powf(kf),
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
}

/// 08 E-8.14 for a ranged unit of one attack: the period of [`Period::of_ranged`] from the steady cycle of 06 §10, the
/// burst state (ρ = 1) and the sustained state (ρ of E-6.29); `None` for a gauge-gated attack (no steady metrics,
/// 08 E-8.14).
pub fn steady_ranged(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    view: View,
    ws: &mut Workspace,
) -> Option<SteadyOut> {
    let cyc =
        crate::schedule::ranged::steady_cycle(&cx.stage, ra.attack, ra.roles, &ra.firing).cycle;
    let period = Period::of_ranged(ra, &cyc)?;
    Some(steady_of(cx, ra, mechs, &period, cyc, view, ws))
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
    Some(steady_of(cx, ra, mechs, &period, cycle, view, ws))
}

/// 08 E-8.14 on a given period and cycle.
pub fn steady_of(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    period: &Period,
    cycle: CycleStats,
    view: View,
    ws: &mut Workspace,
) -> SteadyOut {
    let burst = steady_view(
        cx,
        &SteadyIn {
            ra,
            mechs,
            period,
            rho: 1.0,
            view,
        },
        ws,
    );
    let rho = if cycle.duty > 0.0 { cycle.duty } else { 1.0 };
    let sustained = if rho >= 1.0 {
        burst.clone()
    } else {
        steady_view(
            cx,
            &SteadyIn {
                ra,
                mechs,
                period,
                rho,
                view,
            },
            ws,
        )
    };
    SteadyOut {
        burst,
        sustained,
        cycle,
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
