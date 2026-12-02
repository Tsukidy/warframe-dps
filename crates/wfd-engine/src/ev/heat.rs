//! Heat in EV (08 E-8.5-E-8.8): presence, ignition and end probabilities, the strip-counter distribution (window and
//! steady), pool damage by the per-ignition decomposition, external Heat (T-43). Owner: T15b.
//!
//! E-8.6 on a periodic or explicit list and the steady reference E-8.7 stay in `ev::steady` (R-T15a-3: the steady
//! arrival state needs them); they are re-exported here. The window walk reads E-8.5 and E-8.6 through [`HeatTrack`],
//! the same formulas over the events in the processing order of 08 §4.3 with prefix products of `1 − π` (log space,
//! exact zeros counted), so a consumer costs O(events within D + 4·h_dn) instead of the cubic direct form.
//! [`pool_pulses`] is E-8.8: the per-ignition forward state list of every event k with ι_k > 0, each pulse `t_k + m`
//! valued with the conditional enemy factor the caller supplies; [`external_pulses`] the T-43 episode.

use crate::ev::joint::HeatDist;
use crate::spec_constants::{EV_HEAT_IGNITION_EPS, EV_HEAT_PULSE_STEP_US, HEAT_STRIP_STEPS};

pub use crate::ev::steady::{steady_strip, strip_counter};

/// E-8.5 and E-8.6 over the Heat events of a window walk in the processing order of 08 §4.3 (grid times
/// non-decreasing), each with its exact presence π_e = π_{HEA,e} of E-8.2 (08 §5.4).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeatTrack {
    t: Vec<i64>,
    pi: Vec<f64>,
    /// `lp[i] = Σ_{g < i, π_g < 1} ln(1 − π_g)`.
    lp: Vec<f64>,
    /// `zc[i]` = #{g < i : π_g ≥ 1} (a certain proc makes every Z over it 0).
    zc: Vec<u32>,
    d: i64,
    h_up: i64,
    h_dn: i64,
}

impl HeatTrack {
    /// An empty track with the unit's Heat duration D and strip intervals (µs, 03 E-3.8; 08 §5.4).
    pub fn new(d: i64, h_up: i64, h_dn: i64) -> HeatTrack {
        HeatTrack {
            t: Vec::new(),
            pi: Vec::new(),
            lp: vec![0.0],
            zc: vec![0],
            d,
            h_up: h_up.max(1),
            h_dn: h_dn.max(1),
        }
    }

    /// A track over `events` `(t̂, π)` in processing order.
    pub fn of(events: &[(i64, f64)], d: i64, h_up: i64, h_dn: i64) -> HeatTrack {
        let mut h = HeatTrack::new(d, h_up, h_dn);
        for (t, p) in events {
            h.push(*t, *p);
        }
        h
    }

    /// Appends the next event (its grid time is not before the last one's).
    pub fn push(&mut self, t: i64, pi: f64) {
        let pi = pi.clamp(0.0, 1.0);
        let last_lp = *self.lp.last().unwrap_or(&0.0);
        let last_zc = *self.zc.last().unwrap_or(&0);
        self.t.push(t);
        self.pi.push(pi);
        if pi >= 1.0 {
            self.lp.push(last_lp);
            self.zc.push(last_zc + 1);
        } else {
            self.lp.push(last_lp + libm::log1p(-pi));
            self.zc.push(last_zc);
        }
    }

    /// The number of events.
    pub fn len(&self) -> usize {
        self.t.len()
    }

    /// No event.
    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    /// The grid time of event `i`.
    pub fn time(&self, i: usize) -> i64 {
        self.t[i]
    }

    /// π of event `i`.
    pub fn pi(&self, i: usize) -> f64 {
        self.pi[i]
    }

    /// D (µs).
    pub fn duration(&self) -> i64 {
        self.d
    }

    /// `Z = Π_{lo ≤ g < hi} (1 − π_g)` (E-8.5).
    pub fn z(&self, lo: usize, hi: usize) -> f64 {
        if hi <= lo {
            return 1.0;
        }
        if self.zc[hi] > self.zc[lo] {
            return 0.0;
        }
        libm::exp(self.lp[hi] - self.lp[lo])
    }

    /// The first index in [0, n) whose time is ≥ `t` (n when none).
    pub fn first_at_or_after(&self, t: i64, n: usize) -> usize {
        self.t[..n].partition_point(|x| *x < t)
    }

    /// The first index in [0, n) whose time is > `t` (n when none).
    pub fn first_after(&self, t: i64, n: usize) -> usize {
        self.t[..n].partition_point(|x| *x <= t)
    }

    /// P_H(τ) for a consumer at τ that follows the events [0, n) (E-8.5: `1 − Z({e < τ : t_e > τ − D})`).
    pub fn presence(&self, n: usize, tau: i64) -> f64 {
        let n = n.min(self.len());
        let lo = self.first_after(tau - self.d, n);
        1.0 - self.z(lo, n)
    }

    /// ω_f: the episode whose last proc is f ends at t_f + D (E-8.5: π_f·Z({g > f : t_g < t_f + D})), over the
    /// events of the track (those before t_f + D must be in it).
    pub fn omega(&self, f: usize) -> f64 {
        let n = self.len();
        let hi = self.first_at_or_after(self.t[f] + self.d, n);
        self.pi[f] * self.z(f + 1, hi.max(f + 1))
    }

    /// ι_e: P(e ignites an episode) (E-8.5: π_e·Z({f < e : t_f > t_e − D})).
    pub fn iota(&self, e: usize) -> f64 {
        let lo = self.first_after(self.t[e] - self.d, e);
        self.pi[e] * self.z(lo, e)
    }

    /// The k0 law of an ignition at e (E-8.6): `P(ign at e, k0 = x)`, x = 0 … 4, the residual ramp-down of the
    /// previous episode (03 E-3.8).
    pub fn k0_law(&self, e: usize) -> [f64; 5] {
        let te = self.t[e];
        let mut law = [0.0; 5];
        let mut pos = 0.0;
        let steps = i64::from(HEAT_STRIP_STEPS);
        // f with e_f = t_f + D ≤ t_e and t_e − e_f < 4·h_dn: t_f ∈ (t_e − D − 4·h_dn, t_e − D].
        let lo = self.first_after(te - self.d - steps * self.h_dn, e);
        let hi = self.first_after(te - self.d, e);
        for f in lo..hi {
            let ef = self.t[f] + self.d;
            let p = self.omega(f) * self.z(self.first_at_or_after(ef, e), e) * self.pi[e];
            let k0 = (steps - (te - ef) / self.h_dn).clamp(0, steps) as usize;
            law[k0] += p;
            pos += p;
        }
        law[0] += self.iota(e) - pos;
        law
    }

    /// E-8.6 for a consumer at τ (after P1 at τ) that follows the events [0, n) in the order of 08 §4.3, split into
    /// the live and dead parts (the ARM group state of E-8.9). An ignition at the consumer's own time that precedes it
    /// is a young episode at k0 ("each ignition event e < τ" in the order of 4.3).
    pub fn strip(&self, n: usize, tau: i64) -> HeatDist {
        let n = n.min(self.len());
        if n == 0 {
            return HeatDist::default();
        }
        let steps = i64::from(HEAT_STRIP_STEPS);
        let p_h = self.presence(n, tau);
        let mut live = [0.0; 5];
        let mut young = 0.0;
        let lo = self.first_after(tau - steps * self.h_up, n);
        for e in lo..n {
            let te = self.t[e];
            if te > tau || self.pi[e] <= 0.0 {
                continue;
            }
            let law = self.k0_law(e);
            let up = ((tau - te) / self.h_up) as usize;
            for (k0, p) in law.iter().enumerate() {
                live[(k0 + up).min(4)] += p;
                young += p;
            }
        }
        live[4] += p_h - young;
        let mut dead = [0.0; 5];
        let mut dead_sum = 0.0;
        // f with e_f ≤ τ and τ − e_f < 4·h_dn.
        let lo = self.first_after(tau - self.d - steps * self.h_dn, n);
        let hi = self.first_after(tau - self.d, n);
        for f in lo..hi {
            let ef = self.t[f] + self.d;
            let p = self.omega(f) * self.z(self.first_at_or_after(ef, n), n);
            let x = (steps - (tau - ef) / self.h_dn).clamp(0, steps) as usize;
            dead[x] += p;
            dead_sum += p;
        }
        dead[0] += (1.0 - p_h) - dead_sum;
        HeatDist { live, dead }
    }

    /// E-8.6 with π_f = 0 for the events in [w_lo, w_hi) and π of event `own` replaced (08 E-8.9 step 4b: the
    /// conditional state given no Heat proc in the seed's window W_HEA(t_e), the seed event's earlier instances taken
    /// out of its π), for a consumer at τ after the events [0, n). Only the events after `τ − D − 4·(h_up + h_dn)` enter
    /// E-8.6 at τ ([`HeatTrack::strip`] reads the ignitions within 4·h_up, their k0 laws within D + 4·h_dn before them,
    /// the episode ends within D + 4·h_dn), so the conditional track is rebuilt over those alone: a consumer costs the
    /// events of that span, not the whole walk.
    pub fn strip_without(
        &self,
        n: usize,
        tau: i64,
        w_lo: usize,
        w_hi: usize,
        own: Option<(usize, f64)>,
    ) -> HeatDist {
        let n = n.min(self.len());
        let steps = i64::from(HEAT_STRIP_STEPS);
        let span = self
            .d
            .saturating_add(steps.saturating_mul(self.h_up.saturating_add(self.h_dn)));
        let first = self.first_after(tau.saturating_sub(span).saturating_sub(1), n);
        let mut h = HeatTrack::new(self.d, self.h_up, self.h_dn);
        for i in first..n {
            let mut p = self.pi[i];
            if i >= w_lo && i < w_hi {
                p = 0.0;
            }
            if let Some((j, q)) = own
                && j == i
            {
                p = q;
            }
            h.push(self.t[i], p);
        }
        h.strip(n - first, tau)
    }
}

/// One Heat event of E-8.8: its grid time, π_e, the pool value v of E-8.2 with the seeds' Heat indicator fixed at 0
/// (`v_ign`, the igniting event) and at 1 (`v_live`, a joining event), the expected Heat proc count η (status-capped
/// targets) and X̄_e (X_base,HEA of its procs, no crit factor: the "+1" weight).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HeatEvent {
    /// t̂_e (µs).
    pub t: i64,
    /// π_{HEA,e}.
    pub pi: f64,
    /// v_e^ign.
    pub v_ign: f64,
    /// v_e^live.
    pub v_live: f64,
    /// η_{HEA,e}.
    pub eta: f64,
    /// X̄_e.
    pub x_bar: f64,
}

/// The constants of one unit's Heat pool (08 §5.4, E-8.8): D, h_up, h_dn (µs), the "+1" accumulator a (03 E-3.5)
/// and cap_HEA when the target caps it (status-capped targets).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeatParams {
    /// D (µs).
    pub d: i64,
    /// h_up (µs).
    pub h_up: i64,
    /// h_dn (µs).
    pub h_dn: i64,
    /// a (`dot_acc`).
    pub a: f64,
    /// cap_HEA when finite.
    pub cap: Option<u8>,
}

/// 08 E-8.8, window: the expected pulse damage at each pulse time, `Σ_k ι_k·V_k(g)·E[factor | ignition at k]`, for
/// the pulses of the ignitions of `events` with `g ≤ t_end` (grid). `factor(g, cond)` is the enemy factor of a Heat
/// instance at g with the Heat state `cond` given an ignition at k (live, `k_h = min(4, k0 + floor((g − t_k)/h_up))`
/// over the k0 law of E-8.6); the rest of the state at g is the caller's. The returned pulses `(g, damage)` are in time
/// order with equal times merged. Exact under A-1 and A-11 (TV-08-06); status-capped targets per gap G-7.
pub fn pool_pulses(
    events: &[HeatEvent],
    p: &HeatParams,
    t_end: i64,
    factor: &mut dyn FnMut(i64, &HeatDist) -> f64,
) -> Vec<(i64, f64)> {
    let pairs: Vec<(i64, f64)> = events.iter().map(|e| (e.t, e.pi)).collect();
    let track = HeatTrack::of(&pairs, p.d, p.h_up, p.h_dn);
    let mut out: Vec<(i64, f64)> = Vec::new();
    let steps = i64::from(HEAT_STRIP_STEPS);
    // The forward state list: (t_l, P_l, W_l, N_l).
    let mut list: Vec<(i64, f64, f64, f64)> = Vec::new();
    for k in 0..events.len() {
        let ek = &events[k];
        if ek.pi <= 0.0 {
            continue;
        }
        let iota = track.iota(k);
        if iota < EV_HEAT_IGNITION_EPS {
            continue;
        }
        let law = track.k0_law(k);
        let law_sum: f64 = law.iter().sum();
        list.clear();
        list.push((ek.t, 1.0, ek.v_ign / ek.pi, ek.eta / ek.pi));
        let mut j = k + 1;
        let mut m: i64 = 1;
        loop {
            let g = ek.t + m * EV_HEAT_PULSE_STEP_US;
            if g > t_end {
                break;
            }
            while j < events.len() && events[j].t < g {
                let ej = &events[j];
                list.retain(|(t, ..)| t + p.d > ej.t);
                if ej.pi > 0.0 {
                    let (mut pl, mut wl, mut nl) = (0.0, 0.0, 0.0);
                    for e in &mut list {
                        pl += e.1;
                        wl += e.2;
                        nl += e.3;
                        e.1 *= 1.0 - ej.pi;
                        e.2 *= 1.0 - ej.pi;
                        e.3 *= 1.0 - ej.pi;
                    }
                    if pl > 0.0 {
                        list.push((
                            ej.t,
                            ej.pi * pl,
                            ej.pi * wl + ej.v_live * pl,
                            ej.pi * nl + ej.eta * pl,
                        ));
                    }
                }
                j += 1;
            }
            let (mut pl, mut wl, mut nl) = (0.0, 0.0, 0.0);
            for e in &list {
                if e.0 + p.d >= g {
                    pl += e.1;
                    wl += e.2;
                    nl += e.3;
                }
            }
            if pl <= 0.0 {
                break;
            }
            let w_pool = match p.cap {
                // G-7: (W/N̄)·E[min(Np, cap)] with Np ~ 1 + Poisson(N̄/P − 1) (P the live mass).
                Some(cap) if nl > 0.0 => wl / nl * pl * capped_one_plus_poisson(nl / pl - 1.0, cap),
                _ => wl,
            };
            let v = w_pool + p.a * ek.x_bar * pl;
            // The Heat state given ignition at k (the episode live at g): k_h from the k0 law of E-8.6.
            let up = ((g - ek.t) / p.h_up).min(steps) as usize;
            let mut cond = HeatDist {
                live: [0.0; 5],
                dead: [0.0; 5],
            };
            if law_sum > 0.0 {
                for (k0, q) in law.iter().enumerate() {
                    cond.live[(k0 + up).min(4)] += q / law_sum;
                }
            } else {
                cond.live[4] = 1.0;
            }
            let f = factor(g, &cond);
            out.push((g, iota * v * f));
            list.retain(|(t, ..)| t + p.d >= g);
            m += 1;
        }
    }
    out.sort_by_key(|x| x.0);
    let mut merged: Vec<(i64, f64)> = Vec::with_capacity(out.len());
    for (g, v) in out {
        match merged.last_mut() {
            Some(last) if last.0 == g => last.1 += v,
            _ => merged.push((g, v)),
        }
    }
    merged
}

/// `E[min(1 + Poisson(λ), cap)]` (gap G-7's capped pool count).
fn capped_one_plus_poisson(lambda: f64, cap: u8) -> f64 {
    let lambda = lambda.max(0.0);
    let cap = u32::from(cap.max(1));
    // E[min(1 + N, cap)] = 1 + Σ_{j=1}^{cap−1} P(N ≥ j).
    let mut pmf = libm::exp(-lambda);
    let mut cdf = 0.0;
    let mut out = 1.0;
    for j in 1..cap {
        cdf += pmf;
        pmf *= lambda / f64::from(j);
        out += (1.0 - cdf).max(0.0);
    }
    out
}

/// 08 E-8.8, external Heat (T-43, 03 §6.3): one episode live from t = 0 to the end of the evaluation, never ignited by
/// own procs, pulses at g = 1, 2, … s up to `t_end`; every own Heat proc applied before g is in the pool (no DoT
/// detonation in EV, A-14): `V(g) = Σ_{e before g} v_e^live + a·Σ_{e before g} π_e·Π_{f < e}(1 − π_f)·X̄_e`, with the
/// Heat state live at k_h = 4 (P_kh(4) ≡ 1). Status-capped targets per gap G-7 with P = 1.
pub fn external_pulses(
    events: &[HeatEvent],
    p: &HeatParams,
    t_end: i64,
    factor: &mut dyn FnMut(i64, &HeatDist) -> f64,
) -> Vec<(i64, f64)> {
    let mut out = Vec::new();
    let cond = HeatDist {
        live: [0.0, 0.0, 0.0, 0.0, 1.0],
        dead: [0.0; 5],
    };
    let (mut w, mut n, mut first, mut z) = (0.0, 0.0, 0.0, 1.0);
    let mut j = 0;
    let mut m: i64 = 1;
    loop {
        let g = m * EV_HEAT_PULSE_STEP_US;
        if g > t_end {
            break;
        }
        while j < events.len() && events[j].t < g {
            let e = &events[j];
            w += e.v_live;
            n += e.eta;
            first += e.pi * z * e.x_bar;
            z *= 1.0 - e.pi;
            j += 1;
        }
        let pool = match p.cap {
            Some(cap) if n > 0.0 => w / n * capped_one_plus_poisson(n - 1.0, cap),
            _ => w,
        };
        let v = pool + p.a * first;
        if v != 0.0 {
            out.push((g, v * factor(g, &cond)));
        }
        m += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::grid;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn tv_08_07_strip_counter_matches_the_direct_form() {
        // (a) events at 0, 7.0, 7.5 with η 1.0, 0.5, 0.5, consumer at 8.25; (b) 40 events at 0.25·i with η 0.08.
        let (d, up, dn) = (grid(6.0), grid(0.5), grid(1.5));
        let a: Vec<(i64, f64)> = [(0.0, 1.0), (7.0, 0.5), (7.5, 0.5)]
            .iter()
            .map(|(t, eta)| (grid(*t), -libm::expm1(-eta)))
            .collect();
        let h = HeatTrack::of(&a, d, up, dn).strip(3, grid(8.25));
        let want = [
            0.1353352832,
            0.0877948769,
            0.1447492810,
            0.2325441579,
            0.3995764009,
        ];
        for (x, w) in h.strip().iter().zip(want) {
            assert!(close(*x, w, 5e-10), "{x} {w}");
        }
        let b: Vec<(i64, f64)> = (0..40)
            .map(|i| (grid(0.25 * f64::from(i)), -libm::expm1(-0.08)))
            .collect();
        let track = HeatTrack::of(&b, d, up, dn);
        for (tau, want) in [
            (
                3.3,
                [
                    0.382892886,
                    0.066436078,
                    0.077963460,
                    0.091490968,
                    0.381216608,
                ],
            ),
            (
                7.9,
                [
                    0.090717953,
                    0.015740551,
                    0.018471708,
                    0.036788015,
                    0.838281773,
                ],
            ),
            (
                9.99,
                [
                    0.047834889,
                    0.008299873,
                    0.027390465,
                    0.052824568,
                    0.863650205,
                ],
            ),
        ] {
            let g = grid(tau);
            let n = b.iter().filter(|(t, _)| *t < g).count();
            let fast = track.strip(n, g);
            let direct = strip_counter(&b[..n], g, d, up, dn);
            for (x, w) in want.iter().enumerate() {
                assert!(close(fast.strip()[x], *w, 5e-9), "{tau} {x}");
                assert!(close(fast.live[x], direct.live[x], 1e-12), "{tau} live {x}");
                assert!(close(fast.dead[x], direct.dead[x], 1e-12), "{tau} dead {x}");
            }
        }
    }

    #[test]
    fn a_same_time_ignition_is_a_young_episode() {
        // Two events at the consumer's own time, both before it (an instant burst): an ignition there has k0, not 4
        // (E-8.6 "each ignition event e < τ" in the order of 4.3); the direct form agrees.
        let (d, up, dn) = (grid(6.0), grid(0.5), grid(1.5));
        let ev = [(grid(1.0), 0.5), (grid(1.0), 0.5)];
        let h = HeatTrack::of(&ev, d, up, dn).strip(2, grid(1.0));
        assert!(close(h.live[0], 0.75, 1e-15), "{h:?}");
        assert!(close(h.live[4], 0.0, 1e-15));
        assert!(close(h.dead[0], 0.25, 1e-15));
        let direct = strip_counter(&ev, grid(1.0), d, up, dn);
        assert!(close(direct.live[0], 0.75, 1e-15), "{direct:?}");
    }

    fn events(times: &[f64], pis: &[f64]) -> Vec<HeatEvent> {
        times
            .iter()
            .zip(pis)
            .map(|(t, p)| HeatEvent {
                t: grid(*t),
                pi: *p,
                v_ign: 50.0 * p,
                v_live: 50.0 * p,
                eta: *p,
                x_bar: 0.5,
            })
            .collect()
    }

    fn params(d: f64) -> HeatParams {
        HeatParams {
            d: grid(d),
            h_up: grid(0.5),
            h_dn: grid(1.5),
            a: 1.0,
            cap: None,
        }
    }

    #[test]
    fn tv_08_06_heat_pool() {
        // (a) 21 events at 0, 0.5, …, 10 with π 0.3, S·X 50 per proc (v 15), X̄ 0.5, a = 1, D = 6, t_win 10: EV Heat
        // landed 1574.190682970, dps 157.419068297.
        let p = params(6.0);
        let times: Vec<f64> = (0..21).map(|i| 0.5 * f64::from(i)).collect();
        let ev = events(&times, &[0.3; 21]);
        let pulses = pool_pulses(&ev, &p, grid(10.0), &mut |_, _| 1.0);
        let landed: f64 = pulses.iter().map(|x| x.1).sum();
        assert!(close(landed, 1574.190682970, 1e-11), "{landed}");
        assert!(close(landed / 10.0, 157.419068297, 1e-11));
        // (b) events at 0, 0.7, 1.9, 2.2, 4.0, 8.5, 9.1, 12.0, 13.3 with π given, v = 50·π, T = 16: 1492.343171.
        let ev = events(
            &[0.0, 0.7, 1.9, 2.2, 4.0, 8.5, 9.1, 12.0, 13.3],
            &[0.3, 0.5, 0.2, 0.9, 0.4, 0.35, 0.6, 0.25, 0.5],
        );
        let pulses = pool_pulses(&ev, &p, grid(16.0), &mut |_, _| 1.0);
        let landed: f64 = pulses.iter().map(|x| x.1).sum();
        assert!((landed - 1492.343171).abs() <= 5e-7, "{landed}");
    }

    #[test]
    fn heat_pool_matches_a_brute_force_enumeration() {
        // Every outcome of 6 events against 03 E-3.7: an episode ignites at its first proc, every proc joins the pool
        // and refreshes t_exp = t_last + D while the episode is live; pulses at t_ign + m while g ≤ t_exp; pool value
        // 50 per proc plus a·X̄ = 0.5 of the igniter; episodes that end and re-ignite.
        let p = params(2.0);
        let times = [0.0, 0.5, 1.3, 3.6, 4.0, 7.2];
        let pis = [0.4, 0.7, 0.25, 0.6, 0.5, 0.9];
        let ev = events(&times, &pis);
        let t_end = grid(12.0);
        let got: f64 = pool_pulses(&ev, &p, t_end, &mut |_, _| 1.0)
            .iter()
            .map(|x| x.1)
            .sum();
        let mut want = 0.0;
        for mask in 0u32..64 {
            let mut prob = 1.0;
            for (i, pi) in pis.iter().enumerate() {
                prob *= if mask & (1 << i) != 0 { *pi } else { 1.0 - pi };
            }
            let procs: Vec<i64> = (0..6)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| grid(times[i]))
                .collect();
            let mut total = 0.0;
            let mut i = 0;
            while i < procs.len() {
                let t_ign = procs[i];
                let mut t_exp = t_ign + p.d;
                let mut members = 1usize;
                let mut j = i + 1;
                let mut m = 1;
                loop {
                    let g = t_ign + m * EV_HEAT_PULSE_STEP_US;
                    while j < procs.len() && procs[j] < g && procs[j] < t_exp {
                        members += 1;
                        t_exp = procs[j] + p.d;
                        j += 1;
                    }
                    if g > t_exp || g > t_end {
                        break;
                    }
                    total += 50.0 * members as f64 + 0.5;
                    m += 1;
                }
                while j < procs.len() && procs[j] < t_exp {
                    t_exp = procs[j] + p.d;
                    j += 1;
                }
                i = j;
            }
            want += prob * total;
        }
        assert!(close(got, want, 1e-12), "{got} {want}");
    }

    #[test]
    fn external_heat_pool_counts_every_own_proc() {
        // T-43 external Heat: pulses at 1, 2, 3 s; own procs at 0.5 (π 0.5) and 1.5 (π 1): V(1) = 25 + 0.5·0.5,
        // V(2) = V(3) = 25 + 50 + 0.5·(0.5 + 0.5).
        let p = params(6.0);
        let ev = events(&[0.5, 1.5], &[0.5, 1.0]);
        let pulses = external_pulses(&ev, &p, grid(3.0), &mut |_, _| 1.0);
        assert_eq!(pulses.len(), 3);
        assert!(close(pulses[0].1, 25.25, 1e-15));
        assert!(close(pulses[1].1, 75.5, 1e-15));
        assert!(close(pulses[2].1, 75.5, 1e-15));
    }

    #[test]
    fn tv_08_21_corrosive_and_heat_through_the_track() {
        // TV-08-21 through the window walk's Heat track: the strip-counter law of TV-08-07(a) at τ = 8.25 from
        // `HeatTrack::strip` (the walk's E-8.6) with n_COR capped Poisson(0.8, cap 10), A0 1000: E[1 − DR] 0.5997781264
        // (DR at the expected strips: 0.5949612283, −0.80 %).
        let (d, up, dn) = (grid(6.0), grid(0.5), grid(1.5));
        let ev: Vec<(i64, f64)> = [(0.0, 1.0), (7.0, 0.5), (7.5, 0.5)]
            .iter()
            .map(|(t, eta)| (grid(*t), -libm::expm1(-eta)))
            .collect();
        let heat = HeatTrack::of(&ev, d, up, dn).strip(3, grid(8.25));
        let cor = crate::ev::poisson::LiveCount::poisson(0.8, 10);
        let a = crate::ev::joint::ArmModel {
            a0: 1000.0,
            strips: crate::enemy::ArmorStrips::default(),
            immune: false,
            hydroid: false,
            cor_immune: false,
        };
        let e = crate::ev::joint::arm_expect(&cor, &heat, |n, x, _| a.factor(n, x));
        assert!(close(e, 0.5997781264, 5e-10), "{e}");
        assert!(close(heat.e_strip(), 0.3504253373, 5e-10));
    }

    #[test]
    fn strip_without_over_its_span_equals_the_full_rebuild() {
        // The conditional strip law (08 E-8.9 step 4b) from the events of E-8.6's span alone equals the rebuild over
        // every earlier event: 60 events every 0.35 s, π 0.2 … 0.6, consumers late in the walk with a window removed.
        let (d, up, dn) = (grid(6.0), grid(0.5), grid(1.5));
        let ev: Vec<(i64, f64)> = (0..60)
            .map(|i| {
                (
                    grid(0.35 * f64::from(i)),
                    0.2 + 0.4 * f64::from(i % 5) / 4.0,
                )
            })
            .collect();
        let track = HeatTrack::of(&ev, d, up, dn);
        for (n, tau, lo, hi, own) in [
            (60usize, grid(21.0), 50usize, 57usize, Some((57usize, 0.1))),
            (45, grid(15.9), 30, 44, None),
            (12, grid(4.0), 0, 5, Some((5, 0.05))),
        ] {
            let fast = track.strip_without(n, tau, lo, hi, own);
            let mut full = HeatTrack::new(d, up, dn);
            for (i, (t, p)) in ev.iter().take(n).enumerate() {
                let mut q = *p;
                if i >= lo && i < hi {
                    q = 0.0;
                }
                if let Some((j, x)) = own
                    && j == i
                {
                    q = x;
                }
                full.push(*t, q);
            }
            let want = full.strip(n, tau);
            for x in 0..5 {
                assert!(
                    close(fast.live[x], want.live[x], 1e-12),
                    "{n}: {fast:?} {want:?}"
                );
                assert!(
                    close(fast.dead[x], want.dead[x], 1e-12),
                    "{n}: {fast:?} {want:?}"
                );
            }
        }
    }
}
