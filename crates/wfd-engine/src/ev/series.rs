//! EV window curves (08 §8.1-§8.4): expected damage per bin, `uptime[s][k]`, `stacks_mean[s][k]`, the window and
//! steady crit-tier distributions. Owner: T15b.
//!
//! Bins (08 §8.1): K = ceil(t_win/b) bins of length b, the last one `t_win − (K − 1)·b`; a landing time τ ≤ t_win + ε
//! goes to bin `min(K − 1, floor(τ̂/b̂))` on the time grid (E-8.0a), so damage at exactly t_win goes to the last bin
//! (TV-08-27). The uptime curves are bin averages of piecewise-constant E-8.3 quantities (08 §8.3): each constant piece
//! adds its value times its duration inside each bin it overlaps.

use wfd_model::N_TIER_BINS;

/// The series bins of a window (08 §8.1).
#[derive(Debug, Clone, PartialEq)]
pub struct Bins {
    /// b̂ (µs).
    pub bin_us: i64,
    /// t̂_win (µs).
    pub t_win_us: i64,
    /// K.
    pub n: usize,
}

impl Bins {
    /// The bins of width `bin_s` over [0, t_win] (a non-positive width gives one bin over the window).
    pub fn new(t_win: f64, bin_s: f64) -> Bins {
        let t_win_us = crate::schedule::grid(t_win).max(0);
        let bin = if bin_s > 0.0 { bin_s } else { t_win.max(1.0) };
        let bin_us = crate::schedule::grid(bin).max(1);
        let n = (((t_win_us + bin_us - 1) / bin_us).max(1)) as usize;
        Bins {
            bin_us,
            t_win_us,
            n,
        }
    }

    /// The bin of a landing time τ̂ ≤ t̂_win; `None` outside the window.
    pub fn of(&self, t_us: i64) -> Option<usize> {
        if t_us < 0 || t_us > self.t_win_us {
            return None;
        }
        Some(((t_us / self.bin_us) as usize).min(self.n - 1))
    }

    /// The length of bin k (s): b, the last one `t_win − (K − 1)·b`.
    pub fn len_s(&self, k: usize) -> f64 {
        let lo = k as i64 * self.bin_us;
        let hi = if k + 1 == self.n {
            self.t_win_us
        } else {
            lo + self.bin_us
        };
        (hi - lo).max(0) as f64 / crate::spec_constants::TIME_GRID_PER_S
    }

    /// Damage per bin to DPS per bin (08 §8.1: "divided by the bin's length within [0, t_win]").
    pub fn to_dps(&self, dmg: &[f64]) -> Vec<f64> {
        dmg.iter()
            .enumerate()
            .map(|(k, x)| {
                let l = self.len_s(k);
                if l > 0.0 { x / l } else { 0.0 }
            })
            .collect()
    }

    /// Adds `value × duration` of the piece [a, b) (grid) to every bin it overlaps (clipped to [0, t_win]).
    pub fn add_piece(&self, acc: &mut [f64], a: i64, b: i64, value: f64) {
        let a = a.max(0);
        let b = b.min(self.t_win_us);
        if b <= a || value == 0.0 {
            return;
        }
        let mut k = ((a / self.bin_us) as usize).min(self.n - 1);
        let mut lo = a;
        while lo < b && k < self.n {
            let bin_hi = if k + 1 == self.n {
                self.t_win_us
            } else {
                (k as i64 + 1) * self.bin_us
            };
            let hi = b.min(bin_hi);
            if hi > lo {
                acc[k] += value * (hi - lo) as f64 / crate::spec_constants::TIME_GRID_PER_S;
            }
            lo = hi;
            k += 1;
        }
    }

    /// Bin averages from the time integrals of [`Bins::add_piece`].
    pub fn averages(&self, acc: &[f64]) -> Vec<f64> {
        self.to_dps(acc)
    }
}

/// The window crit-tier distribution of 08 §8.4 from the summed `Σ w·P(k = x)` and `Σ w` of the window's
/// crit-rolling instances (`EventEv::tiers`, `tier_w`): the existence-weighted mean of P(k = x); zeros without
/// instances.
pub fn crit_tiers(sum: &[f64; N_TIER_BINS], weight: f64) -> [f64; N_TIER_BINS] {
    let mut out = [0.0; N_TIER_BINS];
    if weight > 0.0 {
        for (o, s) in out.iter_mut().zip(sum) {
            *o = s / weight;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::grid;

    #[test]
    fn tv_08_27_series_with_a_partial_last_bin() {
        // t_win 2.5, b 1: bins of 1, 1, 0.5; 100 at 0, 100 at 1.0, 50 at 2.2, 100 at 2.5, 100 at 2.5000000004 (inside),
        // 100 at 2.5000006 (outside): series 100, 100, 500, dps_window 180.
        let b = Bins::new(2.5, 1.0);
        assert_eq!(b.n, 3);
        let mut acc = vec![0.0; b.n];
        let mut landed = 0.0;
        for (t, v) in [
            (0.0, 100.0),
            (1.0, 100.0),
            (2.2, 50.0),
            (2.5, 100.0),
            (2.5000000004, 100.0),
            (2.5000006, 100.0),
        ] {
            if let Some(k) = b.of(grid(t)) {
                acc[k] += v;
                landed += v;
            }
        }
        let s = b.to_dps(&acc);
        assert_eq!(s, vec![100.0, 100.0, 500.0]);
        assert!((landed / 2.5 - 180.0).abs() < 1e-12);
    }

    #[test]
    fn pieces_split_over_bins() {
        let b = Bins::new(2.5, 1.0);
        let mut acc = vec![0.0; b.n];
        b.add_piece(&mut acc, grid(0.5), grid(2.25), 2.0);
        let avg = b.averages(&acc);
        assert!((avg[0] - 1.0).abs() < 1e-12);
        assert!((avg[1] - 2.0).abs() < 1e-12);
        assert!((avg[2] - 1.0).abs() < 1e-12);
    }
}
