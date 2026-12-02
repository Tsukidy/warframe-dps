//! Mapping draws to outcomes (08 E-8.17): Bernoulli, floor + Bernoulli, categorical in the enumeration order of
//! overview 2.2, uniform over a list. These are the pure maps of a uniform u ∈ [0, 1) to an outcome; whether a draw
//! is made at all (a certain outcome needs none, 02 E-2.17a) is the caller's (`crate::mechanics::bernoulli` and the
//! simulator draw only for 0 < p < 1 and a nonzero fractional part). Owner: T16.

/// `Bernoulli(p)`: success iff u < p (p ≤ 0 never, p ≥ 1 always; D-017: exact fractions, no rounding of p).
pub fn bernoulli(u: f64, p: f64) -> bool {
    if p <= 0.0 {
        return false;
    }
    if p >= 1.0 {
        return true;
    }
    u < p
}

/// `floor + Bernoulli(f)`: `floor(x) + [u < frac(x)]` (pellets 02 E-2.2, crit tier E-2.6, proc count E-2.12). x ≤ 0
/// or not finite gives 0 (no pellets, no tier, no procs).
pub fn floor_bernoulli(u: f64, x: f64) -> u32 {
    if x <= 0.0 || !x.is_finite() {
        return 0;
    }
    let n = x.floor();
    let f = x - n;
    n as u32 + u32::from(f > 0.0 && u < f)
}

/// `categorical(w)`: the first s (enumeration order of the slice, overview 2.2) with u < Σ_{t ≤ s} w_t; if rounding
/// leaves u ≥ Σ w, the last s with w_s > 0. The weights need not sum to 1 (u is compared with the running sum, as
/// E-8.17 writes it). An empty slice or one without a positive weight gives 0.
pub fn categorical(u: f64, w: &[f64]) -> usize {
    let mut acc = 0.0;
    let mut last = None;
    for (s, x) in w.iter().enumerate() {
        if *x > 0.0 {
            acc += x;
            last = Some(s);
            if u < acc {
                return s;
            }
        }
    }
    last.unwrap_or(0)
}

/// Uniform over a list of length `len`: index floor(u·len), clamped to `len − 1` (u < 1, so the clamp only guards
/// rounding); 0 for an empty list.
pub fn uniform_index(u: f64, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    ((u * len as f64).floor() as usize).min(len - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bernoulli_edges_and_strictness() {
        // E-8.17: success iff u < p; p ≤ 0 never, p ≥ 1 always.
        assert!(!bernoulli(0.0, 0.0));
        assert!(bernoulli(0.999_999, 1.0));
        assert!(bernoulli(0.299_999, 0.3));
        assert!(!bernoulli(0.3, 0.3));
        assert!(!bernoulli(0.0, -1.0));
    }

    #[test]
    fn floor_bernoulli_of_tv_08_02() {
        // TV-08-02: CC = 1.3, u = 0.5926 → tier 1; MS = 1.9, u = 0.8861 → 2 pellets.
        assert_eq!(floor_bernoulli(0.592_643_073_428_041_5, 1.3), 1);
        assert_eq!(floor_bernoulli(0.886_128_808_223_151_4, 1.9), 2);
        assert_eq!(floor_bernoulli(0.5, 2.0), 2);
        assert_eq!(floor_bernoulli(0.5, 0.0), 0);
        assert_eq!(floor_bernoulli(0.5, f64::INFINITY), 0);
    }

    #[test]
    fn categorical_order_and_rounding_fallback() {
        // TV-08-23 weights IMP 0.2, PUN 0.3, SLA 0.5: 0.5712 → SLA, 0.0533 → IMP, 0.3517 → PUN.
        let w = [0.2, 0.3, 0.5];
        assert_eq!(categorical(0.571_201_075_0, &w), 2);
        assert_eq!(categorical(0.053_300_423_9, &w), 0);
        assert_eq!(categorical(0.351_669_540_4, &w), 1);
        // A zero weight is never chosen; u beyond the sum falls back to the last positive weight.
        assert_eq!(categorical(0.1, &[0.0, 0.5, 0.0]), 1);
        assert_eq!(categorical(0.99, &[0.3, 0.3, 0.0]), 1);
        assert_eq!(categorical(0.5, &[]), 0);
    }

    #[test]
    fn uniform_index_of_tv_08_23() {
        // ENC13 index floor(13·u): 0.2850568968 → 3, 0.3523313144 → 4.
        assert_eq!(uniform_index(0.285_056_896_8, 13), 3);
        assert_eq!(uniform_index(0.352_331_314_4, 13), 4);
        assert_eq!(uniform_index(0.999_999_999, 13), 12);
        assert_eq!(uniform_index(0.5, 0), 0);
    }
}
