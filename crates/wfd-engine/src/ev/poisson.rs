//! Live-count distributions of the EV evaluator (08 E-8.3; A-3, A-4; overview 4.2): the certain procs, the random part
//! with its exact probability of zero Z and its exact mean μ (a zero-truncated Poisson positive part whose parameter
//! λ° keeps the mean), external stacks and the cap. `E[f(n)]` is a capped sum over the distribution (one `exp` plus a
//! recurrence, in log space so that a large μ cannot underflow), never `f(E[n])` (CD-13). The capped Poisson mean of
//! the plain Poisson count (Z = e^{−μ}, λ° = μ) and the Poisson-binomial law of a sum of independent indicators (08
//! E-8.9 step 4a) live here too. Owner: T15a.

use smallvec::SmallVec;

use crate::spec_constants::{EV_LAMBDA0_REL_TOL, EV_POINT_MASS_EPS, EV_TAIL_EPS};
use crate::status::CAP_UNBOUNDED;

/// 08 E-8.3: `E[min(N, cap)]` for N ~ Poisson(μ); `cap` = [`crate::status::CAP_UNBOUNDED`] means no cap (the
/// result is μ). T15a.
pub fn capped_poisson_mean(mu: f64, cap: u8) -> f64 {
    LiveCount::poisson(mu, cap).mean()
}

/// λ° of 08 E-8.3: the λ ≥ 0 with `λ/(1 − e^{−λ}) = m` (m = μ/(1 − Z) ≥ 1), by Newton on `λ − m·(1 − e^{−λ})` from
/// λ = m to 1e-14 relative; 0 (the point mass at 1) when `m − 1 < 1e-15`.
pub fn zt_lambda(m: f64) -> f64 {
    if m.is_nan() || m - 1.0 < EV_POINT_MASS_EPS {
        return 0.0;
    }
    if !m.is_finite() {
        return m;
    }
    let mut l = m;
    for _ in 0..200 {
        // g(λ) = λ − m·(1 − e^{−λ}) = λ + m·expm1(−λ); g'(λ) = 1 − m·e^{−λ} > 0 on the root's side.
        let g = l + m * libm::expm1(-l);
        let d = 1.0 - m * libm::exp(-l);
        if d <= 0.0 {
            break;
        }
        let next = (l - g / d).max(0.0);
        let done = (next - l).abs() <= EV_LAMBDA0_REL_TOL * next.abs();
        l = next;
        if done {
            break;
        }
    }
    l
}

/// The inputs of 08 E-8.3 for one status at one consumer (E-8.4): certain own procs N_c, the mean μ of the other own
/// procs, the probability Z that none of them is live (read only when N_c = 0), external stacks N_ext (T-43, T-06) and
/// the cap ([`CAP_UNBOUNDED`] = ∞).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveCount {
    /// N_c: certain own procs.
    pub certain: u32,
    /// μ: expected random own procs.
    pub mu: f64,
    /// Z: probability that no random own proc is live (N_c = 0 only).
    pub z: f64,
    /// N_ext: external stacks for the whole window.
    pub n_ext: u8,
    /// cap_s of the view ([`CAP_UNBOUNDED`] = no cap).
    pub cap: u8,
}

impl Default for LiveCount {
    /// No stacks (μ = 0, Z = 1, no cap).
    fn default() -> Self {
        LiveCount {
            certain: 0,
            mu: 0.0,
            z: 1.0,
            n_ext: 0,
            cap: CAP_UNBOUNDED,
        }
    }
}

/// How the own count N is distributed (E-8.3).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Own {
    /// N = 0.
    Zero,
    /// N = shift + Poisson(λ) (certain procs, overview 4.2).
    Poisson { shift: u32, lambda: f64 },
    /// P(N = 0) = z; P(N = k) = (1 − z)·ZTP(λ)(k) for k ≥ 1 (λ = 0: the point mass at 1).
    ZeroTruncated { z: f64, lambda: f64 },
}

impl LiveCount {
    /// A plain Poisson count of mean μ (Z = e^{−μ}, so λ° = μ; 08 TV-08-04) with no certain or external procs.
    pub fn poisson(mu: f64, cap: u8) -> Self {
        LiveCount {
            certain: 0,
            mu,
            z: libm::exp(-mu),
            n_ext: 0,
            cap,
        }
    }

    /// The count of the events of a window (E-8.4) given as `(c, η, π)` per event (certain procs, mean, presence):
    /// `N_c = Σ c`, `μ = Σ (η − c)`, `Z = Π (1 − π)`.
    pub fn of_events<I: IntoIterator<Item = (f64, f64, f64)>>(
        events: I,
        n_ext: u8,
        cap: u8,
    ) -> Self {
        let mut c = 0.0;
        let mut mu = 0.0;
        let mut z = 1.0;
        for (cert, eta, pi) in events {
            c += cert;
            mu += (eta - cert).max(0.0);
            z *= 1.0 - pi;
        }
        LiveCount {
            certain: c.round() as u32,
            mu,
            z,
            n_ext,
            cap,
        }
    }

    fn own(&self) -> Own {
        if self.certain >= 1 {
            return Own::Poisson {
                shift: self.certain,
                lambda: self.mu.max(0.0),
            };
        }
        if self.mu.is_nan() || self.mu <= 0.0 {
            return Own::Zero;
        }
        let one_z = 1.0 - self.z;
        if one_z.is_nan() || one_z <= 0.0 {
            // A mean without any presence (Z rounded to 1): the plain Poisson count.
            return Own::Poisson {
                shift: 0,
                lambda: self.mu,
            };
        }
        Own::ZeroTruncated {
            z: self.z.clamp(0.0, 1.0),
            lambda: zt_lambda(self.mu / one_z),
        }
    }

    /// λ° of E-8.3 (μ itself with certain procs; 0 without a random part).
    pub fn lambda0(&self) -> f64 {
        match self.own() {
            Own::Zero => 0.0,
            Own::Poisson { lambda, .. } | Own::ZeroTruncated { lambda, .. } => lambda,
        }
    }

    /// The free slots of the own count: `cap − N_ext` (`None` = no cap).
    fn free(&self) -> Option<u32> {
        if self.cap == CAP_UNBOUNDED {
            None
        } else {
            Some(u32::from(self.cap.saturating_sub(self.n_ext)))
        }
    }

    /// Visits `(N, P(N))` of the own count with positive probability, in increasing N, up to `limit` (inclusive);
    /// without a limit until the remaining tail is below 1e-15.
    fn visit_own(&self, limit: Option<u32>, f: &mut dyn FnMut(u32, f64)) {
        let within = |k: u32| limit.is_none_or(|l| k <= l);
        // The positive part: values start + j with P = scale·exp(lp_j), lp_{j+1} = lp_j + ln λ − ln(j + 1 + off).
        let (start, lambda, scale, off, mut seen) = match self.own() {
            Own::Zero => {
                f(0, 1.0);
                return;
            }
            Own::Poisson { shift, lambda } => (shift, lambda, 1.0, 0.0, 0.0),
            Own::ZeroTruncated { z, lambda } => {
                if z > 0.0 {
                    f(0, z);
                }
                (1, lambda, 1.0 - z, 1.0, z)
            }
        };
        if lambda <= 0.0 {
            if within(start) {
                f(start, scale);
            }
            return;
        }
        let ln_l = libm::log(lambda);
        let mut lp = if off > 0.0 {
            // ZTP: P(1) = λ·e^{−λ}/(1 − e^{−λ}).
            ln_l - lambda - libm::log(-libm::expm1(-lambda))
        } else {
            -lambda
        };
        let mut j: u32 = 0;
        loop {
            let k = start + j;
            if !within(k) {
                return;
            }
            let p = scale * libm::exp(lp);
            f(k, p);
            seen += p;
            j += 1;
            lp += ln_l - libm::log(f64::from(j) + off);
            if limit.is_none() && f64::from(j) > lambda + 1.0 && 1.0 - seen < EV_TAIL_EPS {
                return;
            }
            if j >= 10_000_000 {
                return;
            }
        }
    }

    /// Visits `(n, P(n))` of the live count `n = N_ext + min(N, cap − N_ext)` (E-8.3) with positive probability, in
    /// increasing n; the mass at the cap is `1 − Σ` of the values below it.
    pub fn for_each(&self, mut f: impl FnMut(u32, f64)) {
        let ext = u32::from(self.n_ext);
        match self.free() {
            Some(0) => f(ext, 1.0),
            Some(free) => {
                let mut below = 0.0;
                self.visit_own(Some(free - 1), &mut |k, p| {
                    below += p;
                    f(ext + k, p);
                });
                let at_cap = (1.0 - below).max(0.0);
                if at_cap > 0.0 {
                    f(ext + free, at_cap);
                }
            }
            None => self.visit_own(None, &mut |k, p| f(ext + k, p)),
        }
    }

    /// E[f(n)] (E-8.3).
    pub fn expect(&self, mut f: impl FnMut(u32) -> f64) -> f64 {
        let mut s = 0.0;
        self.for_each(|n, p| s += p * f(n));
        s
    }

    /// P(n = k).
    pub fn pmf(&self, k: u32) -> f64 {
        let mut out = 0.0;
        self.for_each(|n, p| {
            if n == k {
                out += p;
            }
        });
        out
    }

    /// E[n]; without a cap the exact `N_ext + N_c + μ`.
    pub fn mean(&self) -> f64 {
        if self.free().is_none() {
            return f64::from(self.n_ext) + f64::from(self.certain) + self.mu.max(0.0);
        }
        self.expect(f64::from)
    }

    /// P(n ≥ 1): 1 with external or certain procs, else 1 − Z (E-8.3, exact under A-1).
    pub fn presence(&self) -> f64 {
        if self.n_ext >= 1 || self.certain >= 1 {
            return 1.0;
        }
        if self.free() == Some(0) {
            return 0.0;
        }
        match self.own() {
            Own::Zero => 0.0,
            Own::Poisson { lambda, .. } => -libm::expm1(-lambda),
            Own::ZeroTruncated { z, .. } => 1.0 - z,
        }
    }

    /// P(n = 0) = 1 − P(n ≥ 1).
    pub fn p_zero(&self) -> f64 {
        1.0 - self.presence()
    }

    /// The probability that the count is at its cap (0 without a cap).
    pub fn p_cap(&self) -> f64 {
        match self.free() {
            None => 0.0,
            Some(f) => self.pmf(f + u32::from(self.n_ext)),
        }
    }

    /// The largest value a capped count can take (`None` without a cap).
    pub fn max_n(&self) -> Option<u32> {
        self.free().map(|f| f + u32::from(self.n_ext))
    }
}

/// The distribution of a sum of independent Bernoulli indicators with success probabilities `ps` (the
/// Poisson-binomial law of 08 E-8.9 step 4a): `out[r] = P(Σ = r)`, r = 0 … len.
pub fn poisson_binomial(ps: &[f64]) -> SmallVec<[f64; 18]> {
    let mut out: SmallVec<[f64; 18]> = SmallVec::new();
    out.push(1.0);
    for &p in ps {
        let p = p.clamp(0.0, 1.0);
        out.push(0.0);
        for r in (1..out.len()).rev() {
            out[r] = out[r] * (1.0 - p) + out[r - 1] * p;
        }
        out[0] *= 1.0 - p;
    }
    out
}

/// Stage adapter `live_count` (08 E-8.3; T15a, CONTRACTS.md "T15a"): `{ mu, z?, certain?, n_ext?, cap?, a0?, events? }`
/// → `{ lambda, mean, presence, p: [P(n = 0) …], p_cap, e_vir, e_corr_strip, e_arm? }`. `z` defaults to e^{−μ} (the
/// plain Poisson count); `events` = `[[η, π], …]` (or `[[η, π, c], …]`) replaces `mu`, `z` and `certain` by the sums
/// of E-8.4; `cap` defaults to ∞; `a0` adds `E[1 − DR(A0·(1 − corr_strip(n)))]` (05 E-5.9, E-5.10, no other strip).
pub fn stage_live_count(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::stage_registry::{as_num, bad, num_or, only};
    use serde_json::json;
    only(
        v,
        "live_count",
        &["mu", "z", "certain", "n_ext", "cap", "a0", "events"],
    )?;
    let cap = match v.get("cap") {
        None | Some(serde_json::Value::Null) => CAP_UNBOUNDED,
        Some(x) => u8::try_from(as_num(x, "cap")? as u64).map_err(|_| bad("cap: out of range"))?,
    };
    let n_ext = u8::try_from(num_or(v, "n_ext", 0.0)? as u64).map_err(|_| bad("n_ext"))?;
    let lc = if let Some(evs) = v.get("events") {
        let list = evs.as_array().ok_or_else(|| bad("events: a list"))?;
        let mut parsed = Vec::with_capacity(list.len());
        for e in list {
            let a = e.as_array().ok_or_else(|| bad("events: [η, π] pairs"))?;
            let eta = as_num(a.first().ok_or_else(|| bad("events: η"))?, "η")?;
            let pi = as_num(a.get(1).ok_or_else(|| bad("events: π"))?, "π")?;
            let c = match a.get(2) {
                Some(x) => as_num(x, "c")?,
                None => 0.0,
            };
            parsed.push((c, eta, pi));
        }
        LiveCount::of_events(parsed, n_ext, cap)
    } else {
        let mu = num_or(v, "mu", 0.0)?;
        LiveCount {
            certain: num_or(v, "certain", 0.0)? as u32,
            mu,
            z: num_or(v, "z", libm::exp(-mu))?,
            n_ext,
            cap,
        }
    };
    let mut p: Vec<f64> = Vec::new();
    lc.for_each(|n, q| {
        let n = n as usize;
        if p.len() <= n {
            p.resize(n + 1, 0.0);
        }
        p[n] += q;
    });
    let n8 = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
    let e_vir = lc.expect(|n| crate::enemy::debuff_mult(n8(n)));
    let e_corr = lc.expect(|n| crate::enemy::armor::corr_strip(n8(n), false));
    let mut out = json!({
        "lambda": lc.lambda0(), "mean": lc.mean(), "presence": lc.presence(), "p": p, "p_cap": lc.p_cap(),
        "e_vir": e_vir, "e_corr_strip": e_corr,
    });
    if let Some(a0) = v.get("a0") {
        let a0 = as_num(a0, "a0")?;
        out["e_arm"] = json!(lc.expect(|n| {
            let c = crate::enemy::armor::corr_strip(n8(n), false);
            1.0 - crate::enemy::armor::armor_dr(a0 * (1.0 - c))
        }));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs().max(1e-300)
    }

    fn vir(n: u32) -> f64 {
        crate::enemy::debuff_mult(n as u8)
    }

    #[test]
    fn tv_08_04_capped_mean() {
        // TV-08-04: μ = 9.254705777777776, cap 5: E[n] = 4.929175484660303
        let e = capped_poisson_mean(9.254705777777776, 5);
        assert!((e - 4.929175484660303).abs() <= 1e-9 * 4.929175484660303);
        assert!(capped_poisson_mean(0.0, 10).abs() < 1e-300);
        // No cap (03 §4.1 cap ∞): E[n] = μ.
        let mu = 37.5;
        assert!((capped_poisson_mean(mu, crate::status::CAP_UNBOUNDED) - mu).abs() <= 1e-12 * mu);
        // TV-02-13: E[min(N, 5)], N ~ Poisson(2) = 1.97751200771565.
        assert!(close(capped_poisson_mean(2.0, 5), 1.97751200771565, 1e-12));
    }

    #[test]
    fn tv_08_04_viral_corrosive_and_armor() {
        let e_vir = |mu: f64| LiveCount::poisson(mu, 10).expect(vir);
        assert!(close(e_vir(1.5), 1.957652222708901, 1e-12));
        assert!(close(
            LiveCount::poisson(1.5, 10).presence(),
            0.7768698398515702,
            1e-12
        ));
        assert!(close(e_vir(4.5), 2.864110608302472, 1e-12));
        let corr =
            LiveCount::poisson(7.3, 10).expect(|n| crate::enemy::armor::corr_strip(n as u8, false));
        assert!(close(corr, 0.6224531932124506, 1e-12));
        let lc = LiveCount::poisson(39.038031644444445, 10);
        assert!(close(lc.p_cap(), 0.9999999916927463, 1e-12));
        let arm = lc.expect(|n| {
            1.0 - crate::enemy::armor::armor_dr(
                1355.0 * (1.0 - crate::enemy::armor::corr_strip(n as u8, false)),
            )
        });
        assert!(close(arm, 0.7148684510001223, 1e-12));
    }

    #[test]
    fn tv_08_29_live_count_distribution() {
        // (a) five events, π = 0.5, nothing certain.
        let lc = LiveCount::of_events([(0.0, 0.5, 0.5); 5], 0, CAP_UNBOUNDED);
        assert!(close(lc.lambda0(), 2.3294115733, 5e-11));
        assert!(close(lc.pmf(1), 0.2433825384, 5e-10));
        assert!(close(lc.pmf(2), 0.2834690508, 5e-10));
        assert!(close(lc.pmf(3), 0.2201053626, 5e-10));
        assert!(close(lc.mean(), 2.5, 1e-12));
        let c10 = LiveCount { cap: 10, ..lc };
        assert!(close(c10.mean(), 2.4999563714, 5e-11));
        assert!(close(c10.expect(vir), 2.3515515929, 5e-11));
        let c4 = LiveCount { cap: 4, ..lc };
        assert!(close(c4.mean(), 2.3578089206, 5e-11));
        assert!(close(c4.expect(vir), 2.3160147302, 5e-11));
        // (b) two certain procs, μ = 0.6, cap 4.
        let b = LiveCount {
            certain: 2,
            mu: 0.6,
            z: 1.0,
            n_ext: 0,
            cap: 4,
        };
        assert!(close(b.pmf(2), 0.5488116361, 5e-10));
        assert!(close(b.pmf(3), 0.3292869817, 5e-10));
        assert!(close(b.pmf(4), 0.1219013822, 5e-10));
        assert!(close(b.mean(), 2.5730897462, 5e-11));
        assert!(close(b.presence(), 1.0, 0.0));
        // (c) external stacks 3, own Poisson 1.2, cap 4.
        let c = LiveCount {
            n_ext: 3,
            ..LiveCount::poisson(1.2, 4)
        };
        assert!(close(c.pmf(4), 0.6988057881, 5e-10));
        assert!(close(c.mean(), 3.6988057881, 5e-11));
        assert!(close(c.lambda0(), 1.2, 1e-12));
    }

    #[test]
    fn lambda0_limits() {
        // Z = e^{−μ}: λ° = μ.
        for mu in [0.01_f64, 0.6, 3.0, 40.0, 400.0] {
            assert!(
                close(zt_lambda(mu / -(-mu).exp_m1()), mu, 1e-12),
                "μ = {mu}"
            );
        }
        // m = 1: the point mass at 1.
        assert!(zt_lambda(1.0).abs() < f64::MIN_POSITIVE);
        let lc = LiveCount {
            certain: 0,
            mu: 0.3,
            z: 0.7,
            n_ext: 0,
            cap: CAP_UNBOUNDED,
        };
        assert!(close(lc.pmf(1), 0.3, 1e-12));
        assert!(close(lc.mean(), 0.3, 1e-12));
    }

    #[test]
    fn large_means_do_not_underflow() {
        let lc = LiveCount::poisson(900.0, 10);
        assert!(close(lc.mean(), 10.0, 1e-12));
        let u = LiveCount::poisson(900.0, CAP_UNBOUNDED);
        let (mut s, mut m) = (0.0, 0.0);
        u.for_each(|n, p| {
            s += p;
            m += p * f64::from(n);
        });
        assert!(close(s, 1.0, 1e-9) && close(m, 900.0, 1e-9), "{s} {m}");
    }

    #[test]
    fn poisson_binomial_law() {
        let d = poisson_binomial(&[0.5, 0.2, 1.0]);
        assert_eq!(d.len(), 4);
        assert!(close(d.iter().sum::<f64>(), 1.0, 1e-15));
        assert!(d[0].abs() < 1e-300);
        assert!(close(d[2], 0.5 * 0.8 + 0.5 * 0.2, 1e-15));
        assert!(close(d[3], 0.1, 1e-15));
    }
}
