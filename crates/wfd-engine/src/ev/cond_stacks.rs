//! Condition stacks in EV (04 E-4.9 steady, 08 E-8.15 window: refresh, independent timers, exact chains for shared
//! timers), and `counter_bonus` counters on the expected path (gap class G-11). Owner: T15a.
//!
//! T15a holds the steady forms of 04 E-4.9 and 08 E-8.15b (a Poisson stream of successful triggers at rate λ); the
//! window chain of 08 E-8.15 is T15b's (work-breakdown.md T15b, §5.10 window part).

use smallvec::SmallVec;
use wfd_model::{ConsumeOn, Refresh, StackModel, StackTimer};

use crate::spec_constants::EV_RENEWAL_MASS_EPS;

/// 04 E-4.9 single stack with refresh: `P(active) = 1 − e^{−λD}` (D = 0: no expiry, active once any trigger came, 1
/// for λ > 0).
pub fn refresh_single(lambda: f64, d: f64) -> f64 {
    if lambda <= 0.0 {
        return 0.0;
    }
    if d <= 0.0 {
        return 1.0;
    }
    -libm::expm1(-lambda * d)
}

/// 04 E-4.9 independent timers: `E[min(m, g·N)]`, N ~ Poisson(λD).
pub fn independent(lambda: f64, d: f64, m: u32, g: u32) -> f64 {
    let mu = lambda * d;
    if mu <= 0.0 {
        return 0.0;
    }
    if !mu.is_finite() {
        return f64::from(m);
    }
    let lc = crate::ev::poisson::LiveCount::poisson(mu, crate::status::CAP_UNBOUNDED);
    // N reaches min(m, g·N) = m from N = ceil(m/g) on.
    let g = g.max(1);
    let n_full = m.div_ceil(g);
    let mut below = 0.0;
    let mut s = 0.0;
    lc.for_each(|k, p| {
        if k < n_full {
            below += p;
            s += p * f64::from(k * g);
        }
    });
    s + (1.0 - below).max(0.0) * f64::from(m)
}

/// 04 E-4.9 `shared_lose_one` (Markov chain of the post-event state k = 1 … m, `k' = min(m, max(0, k − i) + g)`,
/// `P(i) = q^i·(1 − q)`, q = e^{−λD}): the stationary post-event law π and the time-average E[stacks]
/// `Σ_k π_k·Σ_{i=0..k−1} (k − i)·(q^i − q^{i+1})`.
#[allow(clippy::needless_range_loop)] // the chain of E-4.9 indexed as written
pub fn shared_lose_one(lambda: f64, d: f64, m: u32, g: u32) -> (SmallVec<[f64; 8]>, f64) {
    let m = m.max(1) as usize;
    let g = (g.max(1) as usize).min(m);
    let mut pi: SmallVec<[f64; 8]> = SmallVec::from_elem(0.0, m);
    if lambda <= 0.0 {
        return (pi, 0.0);
    }
    if d <= 0.0 {
        // No expiry: the stacks only grow, every event adds g up to m.
        pi[m - 1] = 1.0;
        return (pi, m as f64);
    }
    let q = libm::exp(-lambda * d);
    // Transition matrix T[k][k'] (0-based states k = 1 … m at index k − 1).
    let mut t = vec![vec![0.0; m]; m];
    for k in 1..=m {
        let mut rest = 1.0; // P(i ≥ current)
        for i in 0..k {
            let p = libm::pow(q, f64::from(i as i32)) * (1.0 - q);
            let next = ((k - i) + g).min(m);
            t[k - 1][next - 1] += p;
            rest -= p;
        }
        // i ≥ k: the stacks reached 0 before the event.
        t[k - 1][g - 1] += rest.max(0.0);
    }
    // Stationary law: π = π·T with Σπ = 1, by Gaussian elimination on (Tᵀ − I) with the last row replaced by ones.
    let mut a = vec![vec![0.0; m + 1]; m];
    for (r, row) in a.iter_mut().enumerate() {
        for (c, x) in row.iter_mut().enumerate().take(m) {
            *x = t[c][r] - if r == c { 1.0 } else { 0.0 };
        }
    }
    for c in 0..m {
        a[m - 1][c] = 1.0;
    }
    a[m - 1][m] = 1.0;
    let sol = solve(a);
    for (k, x) in sol.iter().enumerate() {
        pi[k] = x.max(0.0);
    }
    let mut mean = 0.0;
    for k in 1..=m {
        let mut inner = 0.0;
        for i in 0..k {
            inner += (k - i) as f64
                * (libm::pow(q, f64::from(i as i32)) - libm::pow(q, f64::from(i as i32 + 1)));
        }
        mean += pi[k - 1] * inner;
    }
    (pi, mean)
}

/// Gaussian elimination with partial pivoting of the augmented system `a` (n × (n + 1)).
#[allow(clippy::needless_range_loop)]
fn solve(mut a: Vec<Vec<f64>>) -> Vec<f64> {
    let n = a.len();
    for col in 0..n {
        let piv = (col..n)
            .max_by(|x, y| a[*x][col].abs().total_cmp(&a[*y][col].abs()))
            .unwrap_or(col);
        a.swap(col, piv);
        let d = a[col][col];
        if d == 0.0 {
            continue;
        }
        for r in 0..n {
            if r != col {
                let f = a[r][col] / d;
                if f != 0.0 {
                    for c in col..=n {
                        a[r][c] -= f * a[col][c];
                    }
                }
            }
        }
    }
    (0..n)
        .map(|r| {
            if a[r][r] != 0.0 {
                a[r][n] / a[r][r]
            } else {
                0.0
            }
        })
        .collect()
}

/// 08 E-8.15b `shared_lose_all`: with p = 1 − e^{−λD}, `E[stacks] = p·Σ_{j ≥ 1} p^{j−1}·(1 − p)·min(m, g·j)` (g = 1:
/// `p·(1 − p^m)/(1 − p)`; TV-08-26).
pub fn shared_lose_all(lambda: f64, d: f64, m: u32, g: u32) -> f64 {
    if lambda <= 0.0 {
        return 0.0;
    }
    if d <= 0.0 {
        return f64::from(m);
    }
    let p = -libm::expm1(-lambda * d);
    let g = g.max(1);
    let j_full = m.div_ceil(g).max(1); // min(m, g·j) = m from j_full on
    let mut s = 0.0;
    for j in 1..j_full {
        s += libm::pow(p, f64::from(j as i32 - 1)) * (1.0 - p) * f64::from(g * j);
    }
    s += libm::pow(p, f64::from(j_full as i32 - 1)) * f64::from(m);
    p * s
}

/// 08 E-8.15b `no_refresh_while_active`, single stack: active periods of D alternate with Exp(λ) waits,
/// `P(active) = λD/(1 + λD)`.
pub fn no_refresh_single(lambda: f64, d: f64) -> f64 {
    if lambda <= 0.0 {
        return 0.0;
    }
    if d <= 0.0 {
        return 1.0;
    }
    let x = lambda * d;
    x / (1.0 + x)
}

/// 08 E-8.15b `consume_on`, single stack: at a use, `P(active) = 1 − e^{−λ·min(T_u, D)}` (T_u the time since the
/// previous use; D = 0: no expiry).
pub fn consume_single(lambda: f64, d: f64, t_u: f64) -> f64 {
    if lambda <= 0.0 {
        return 0.0;
    }
    let w = if d > 0.0 { t_u.min(d) } else { t_u };
    -libm::expm1(-lambda * w)
}

/// The steady expected stack count of one class (b) effect with stack model `stacks` (`None` = a single stack that
/// never expires, domain-model.md §12.2) at the rate λ of successful triggers (04 E-4.9, 08 E-8.15b). `t_use` is the
/// time between two uses of a `consume_on` effect in the steady period (`None` when the effect is not consumed).
/// Value decay and `reset_on` cycles have no closed form here: their effects take the no-decay, no-reset form and
/// `exact` is false (T15b's window chain of E-8.15 walks them exactly).
pub fn steady_stacks(stacks: Option<&StackModel>, lambda: f64, t_use: Option<f64>) -> SteadyStacks {
    let Some(s) = stacks else {
        // A single stack without expiry: active once any trigger came (steady state: 1 for λ > 0).
        return SteadyStacks {
            mean: if lambda > 0.0 { 1.0 } else { 0.0 },
            exact: true,
        };
    };
    let m = u32::from(s.max.max(1));
    let g = u32::from(s.gain.max(1));
    let d = s.duration;
    let consumed = !matches!(s.consume_on, ConsumeOn::None);
    let exact = s.reset_on.is_none() && matches!(s.decay, wfd_model::ValueDecay::None);
    let mean = if consumed && m == 1 {
        consume_single(lambda, d, t_use.unwrap_or(f64::INFINITY))
    } else if s.refresh == Refresh::NoRefreshWhileActive && m == 1 {
        no_refresh_single(lambda, d)
    } else if m == 1 {
        refresh_single(lambda, d)
    } else {
        match s.stack_timer {
            StackTimer::Independent => independent(lambda, d, m, g),
            StackTimer::SharedLoseOne => shared_lose_one(lambda, d, m, g).1,
            StackTimer::SharedLoseAll => shared_lose_all(lambda, d, m, g),
        }
    };
    SteadyStacks {
        mean,
        exact: exact && (m == 1 || (!consumed && s.refresh == Refresh::Refresh)),
    }
}

/// The steady state of one condition (04 E-4.9, 08 E-8.15b).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteadyStacks {
    /// E[stacks].
    pub mean: f64,
    /// The form is exact for the model (false: decay, reset cycles or a multi-stack consume or no-refresh chain,
    /// evaluated in their plain form).
    pub exact: bool,
}

/// The per-unit success probability of the `on_plain_hit` trigger for one instance with crit chance `cc` and status
/// chance `sc` whose procs are rolled only (04 §4.1, E-4.9: `P(k = 0)·P(no delivered proc | k = 0)`, CD-03).
pub fn plain_hit(cc: f64, sc: f64) -> f64 {
    (1.0 - cc.clamp(0.0, 1.0)) * (1.0 - sc.clamp(0.0, 1.0))
}

/// The renewal-reward mean of a counter that is reset after `count` reset events, each unit raising it by `gain` up to
/// `cap` and being a reset event with probability `p_reset` (08 E-8.15b "reset_on": forward reach probabilities from
/// the reset state until the remaining mass is below 1e-15): the time-average count over units.
pub fn reset_cycle_mean(gain: f64, cap: f64, p_reset: f64, count: u32) -> f64 {
    if p_reset <= 0.0 {
        return cap;
    }
    // States (h units since the reset, b reset events so far); the reward of a unit is its count before it.
    let count = count.max(1);
    let mut mass = vec![0.0; count as usize];
    mass[0] = 1.0;
    let (mut reward, mut units) = (0.0, 0.0);
    let mut h = 0u32;
    loop {
        let total: f64 = mass.iter().sum();
        if total < EV_RENEWAL_MASS_EPS || h > 10_000_000 {
            break;
        }
        let value = (f64::from(h) * gain).min(cap);
        reward += total * value;
        units += total;
        let mut next = vec![0.0; count as usize];
        for (b, w) in mass.iter().enumerate() {
            // A reset event: b + 1; the cycle ends at `count`.
            if b + 1 < count as usize {
                next[b + 1] += w * p_reset;
            }
            next[b] += w * (1.0 - p_reset);
        }
        mass = next;
        h += 1;
    }
    if units > 0.0 { reward / units } else { 0.0 }
}

/// 08 E-8.15b `consume_on` for a single `refresh` stack (or one without a duration) used up by each use (next_shot,
/// next_heavy): at a use, `P(active) = 1 − Π_j (1 − p_j)` over the trigger units j of the effect (`(offset, p)` in
/// one steady period of length `t_per`, chance included) that land after the previous use (the units of the previous
/// use's own shot included) and before this use, with `t_use − t_j < D` (`d` = `i64::MAX`: no expiry); the steady
/// period repeated from an infinite past (A-10). A use consumes only when its shot hits (04 §5.12 Sagek Prime: the
/// chance "persists through misses"; docs/project/open-items.md §17): with `p_miss` = P(no direct instance of the shot
/// hits) the previous consuming use is k uses back with probability `(1 − p_miss)·p_miss^(k−1)`, and the units since
/// it count. The mean over the period's uses (offsets in µs; 04 E-4.9 `next_shot_after`, TV-04-54). Addition of T15b.
pub fn consume_units(units: &[(i64, f64)], uses: &[i64], t_per: i64, d: i64, p_miss: f64) -> f64 {
    if uses.is_empty() || t_per <= 0 {
        return 0.0;
    }
    let mut sorted: SmallVec<[i64; 8]> = uses.iter().copied().collect();
    sorted.sort_unstable();
    let n = sorted.len() as i64;
    let p_miss = p_miss.clamp(0.0, 1.0);
    // P(no success) over the unit occurrences in [lo, hi) within D of `u`.
    let z_between = |lo: i64, hi: i64, u: i64| -> f64 {
        let mut z = 1.0;
        for (o, p) in units {
            let m_lo = (lo - o).div_euclid(t_per) - 1;
            let m_hi = (hi - o).div_euclid(t_per) + 1;
            for m in m_lo..=m_hi {
                let t = o + m * t_per;
                if t >= lo && t < hi && (d == i64::MAX || u - t < d) {
                    z *= 1.0 - p.clamp(0.0, 1.0);
                }
            }
        }
        z
    };
    // The use k back from use `idx` (in the periodic list).
    let use_back = |idx: i64, k: i64| -> i64 {
        let j = idx - k;
        sorted[j.rem_euclid(n) as usize] + j.div_euclid(n) * t_per
    };
    let mut acc = 0.0;
    for (idx, u) in sorted.iter().enumerate() {
        let idx = idx as i64;
        let mut z = 1.0;
        let mut hi = *u;
        let mut mass = 1.0;
        let mut active = 0.0;
        let mut k = 1;
        loop {
            let lo = use_back(idx, k);
            z *= z_between(lo, hi, *u);
            hi = lo;
            let w = mass * (1.0 - p_miss);
            active += w * (1.0 - z);
            mass *= p_miss;
            // Beyond D (or a negligible remainder) every further use back sees the same units.
            let done =
                mass < EV_RENEWAL_MASS_EPS || (d != i64::MAX && u - lo >= d) || k > 1_000_000;
            if done {
                active += mass * (1.0 - z);
                break;
            }
            k += 1;
        }
        acc += active;
    }
    acc / sorted.len() as f64
}

/// The largest count [`reset_shot_cycle_mean`] tracks (an unbounded counter is bounded here, the result then a lower
/// bound of an ever-growing count).
pub const RESET_CYCLE_CAP: u32 = 4096;

/// The steps [`reset_shot_cycle_mean`] walks before it closes the cycle with the quasi-stationary tail.
const RESET_CYCLE_STEPS: u32 = 5000;

/// 08 E-8.15b `reset_on = (on_miss, count)` with the per-shot step of E-8.15 (TV-08-34 (b)): renewal-reward over reset
/// cycles from the reset state, one step per shot: with `p_h[0]` = P(miss) the shot is a reset event (r ← r + 1; at
/// `count` the stacks reset), otherwise h ≥ 1 pellets hit with `p_h[h]`, each followed by its units, `q[u]` the success
/// probabilities (chance × P(trigger condition | it hits)) of one hitting pellet's units, each success a gain of `g` up
/// to `cap` (bounded by [`RESET_CYCLE_CAP`]). `expire` = the shots after the last gain at which the stacks have
/// expired (`shared_lose_all` with D: the first shot at least D after it, the steady shot spacing; `None` without a
/// duration). The expected count before a shot over the cycle; forward reach probabilities until the remaining mass
/// is below 1e-15, the rest of a long cycle closed with its quasi-stationary state after [`RESET_CYCLE_STEPS`] steps.
/// `None` when P(miss) = 0 (no reset cycle: the ordinary steady form applies). Addition of T15b.
pub fn reset_shot_cycle_mean(
    p_h: &[f64],
    q: &[f64],
    g: u32,
    cap: u32,
    count: u32,
    expire: Option<u32>,
) -> Option<f64> {
    let count = count.max(1) as usize;
    let p_miss = p_h.first().copied().unwrap_or(0.0);
    if p_miss.is_nan() || p_miss <= 0.0 {
        return None;
    }
    let cap = cap.min(RESET_CYCLE_CAP);
    let e_max = expire.unwrap_or(u32::MAX);
    // The law of the gain of one hitting shot with h pellets: the Poisson-binomial of its units' successes.
    let mut gain_law: Vec<(f64, u32)> = Vec::new();
    for (h, ph) in p_h.iter().enumerate().skip(1) {
        if *ph <= 0.0 {
            continue;
        }
        let mut ps: Vec<f64> = Vec::new();
        for _ in 0..h {
            ps.extend_from_slice(q);
        }
        let law = crate::ev::poisson::poisson_binomial(&ps);
        for (n, p) in law.iter().enumerate() {
            if *p > 0.0 {
                gain_law.push((ph * p, g.saturating_mul(n as u32)));
            }
        }
    }
    // States (k, r, j): k stacks, r counted misses, j shots since the last gain (capped at `expire`); the reward of a
    // shot is its k before it (0 once expired).
    type Key = (u32, usize, u32);
    let norm =
        |k: u32, r: usize, j: u32| -> Key { if j >= e_max { (0, r, e_max) } else { (k, r, j) } };
    let mut mass: std::collections::BTreeMap<Key, f64> = std::collections::BTreeMap::new();
    mass.insert((0, 0, 0), 1.0);
    let (mut reward, mut shots) = (0.0, 0.0);
    let mut steps = 0u32;
    let mut last_total = 1.0;
    loop {
        let total: f64 = mass.values().sum();
        if total < EV_RENEWAL_MASS_EPS {
            break;
        }
        if steps >= RESET_CYCLE_STEPS {
            // The rest of the cycle at the quasi-stationary state: it ends at the last step's rate.
            let rate = ((last_total - total) / last_total).max(EV_RENEWAL_MASS_EPS);
            let mean_k: f64 = mass
                .iter()
                .map(|(&(k, _, _), w)| w * f64::from(k))
                .sum::<f64>()
                / total;
            let rest = total / rate;
            reward += rest * mean_k;
            shots += rest;
            break;
        }
        last_total = total;
        steps += 1;
        let mut next: std::collections::BTreeMap<Key, f64> = std::collections::BTreeMap::new();
        for (&(k, r, j), &w) in &mass {
            reward += w * f64::from(k);
            shots += w;
            let j1 = j.saturating_add(1);
            if r + 1 < count {
                *next.entry(norm(k, r + 1, j1)).or_insert(0.0) += w * p_miss;
            }
            for (p, gain) in &gain_law {
                let key = if *gain > 0 {
                    (k.saturating_add(*gain).min(cap), r, 0)
                } else {
                    norm(k, r, j1)
                };
                *next.entry(key).or_insert(0.0) += w * p;
            }
        }
        next.retain(|_, w| *w > 0.0);
        mass = next;
    }
    Some(if shots > 0.0 { reward / shots } else { 0.0 })
}

/// Stage adapter `cond_steady` (04 E-4.9, 08 E-8.15b; T15a, CONTRACTS.md "T15a"): `{ timer, m?, g?, d, lambda? |
/// (rate, p?) | (rate, trigger = "on_plain_hit", cc, sc), extra_rate?, value? }` → `{ mean, mean_fraction, pi?, a_add? }`.
/// `timer` is `refresh` (single stack), `independent`, `shared_lose_one`, `shared_lose_all` or `no_refresh`; λ is
/// `lambda`, or `rate·p` (+ `extra_rate`, units that succeed with probability 1, Xata's Whisper extra hits for
/// `on_plain_hit`, 04 §5.12); `mean_fraction` is mean/m; `a_add` = value·mean when `value` is given.
pub fn stage_cond_steady(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::stage_registry::{bad, num, num_or, only, str_field};
    use serde_json::json;
    only(
        v,
        "cond_steady",
        &[
            "timer",
            "m",
            "g",
            "d",
            "lambda",
            "rate",
            "p",
            "trigger",
            "cc",
            "sc",
            "extra_rate",
            "value",
        ],
    )?;
    let timer = str_field(v, "timer")?;
    let m = num_or(v, "m", 1.0)?.max(1.0) as u32;
    let g = num_or(v, "g", 1.0)?.max(1.0) as u32;
    let d = num(v, "d")?;
    let lambda = if let Some(l) = v.get("lambda") {
        crate::stage_registry::as_num(l, "lambda")?
    } else {
        let rate = num(v, "rate")?;
        let p = match v.get("trigger").and_then(|t| t.as_str()) {
            Some("on_plain_hit") => plain_hit(num(v, "cc")?, num(v, "sc")?),
            Some(t) => return Err(bad(format!("trigger {t:?}"))),
            None => num_or(v, "p", 1.0)?,
        };
        rate * p + num_or(v, "extra_rate", 0.0)?
    };
    let mut out = json!({});
    let mean = match timer {
        "refresh" => refresh_single(lambda, d) * f64::from(m.min(1)),
        "independent" => independent(lambda, d, m, g),
        "shared_lose_one" => {
            let (pi, mean) = shared_lose_one(lambda, d, m, g);
            let mut list = vec![0.0];
            list.extend(pi.iter().copied());
            out["pi"] = json!(list);
            mean
        }
        "shared_lose_all" => shared_lose_all(lambda, d, m, g),
        "no_refresh" => no_refresh_single(lambda, d),
        t => return Err(bad(format!("timer {t:?}"))),
    };
    out["mean"] = json!(mean);
    out["mean_fraction"] = json!(mean / f64::from(m));
    out["lambda"] = json!(lambda);
    if v.get("value").is_some() {
        out["a_add"] = json!(num(v, "value")? * mean);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn tv_04_14_steady_forms() {
        // Single stack, refresh: λ = 0.075, D = 24: 1 − e^{−1.8} = 0.834701.
        assert!((refresh_single(0.075, 24.0) - 0.834701).abs() < 5e-7);
        // shared_lose_one, m = 3, g = 1, λD = 0.5: π = (0.426882, 0.276927, 0.296191), E 0.985851.
        let (pi, mean) = shared_lose_one(0.5, 1.0, 3, 1);
        for (p, w) in pi.iter().zip([0.426882, 0.276927, 0.296191]) {
            assert!((p - w).abs() < 5e-7, "{p} {w}");
        }
        assert!((mean - 0.985851).abs() < 5e-7, "{mean}");
        // independent, m = 5, λD = 3.0: E[min(N, 5)] = 2.865379.
        assert!((independent(3.0, 1.0, 5, 1) - 2.865379).abs() < 5e-7);
    }

    #[test]
    fn tv_04_47_overwhelming_attrition() {
        // 2.0 units/s, CC 0.90, SC 0.50: p = 0.05, λ = 0.10, D = 10, m = 3: π (0.093075, 0.159930, 0.746995),
        // E 2.126111, A += 4.00 × E = 8.504443; with Xata (λ = 2.10): 3.000000, 12.000000.
        let lambda = 2.0 * plain_hit(0.9, 0.5);
        assert!(close(lambda, 0.1, 1e-12));
        let (pi, mean) = shared_lose_one(lambda, 10.0, 3, 1);
        for (p, w) in pi.iter().zip([0.093075, 0.15993, 0.746995]) {
            assert!((p - w).abs() < 5e-7, "{p} {w}");
        }
        assert!((mean - 2.126111).abs() < 5e-7);
        assert!((4.0 * mean - 8.504443).abs() < 5e-7);
        let (_, mx) = shared_lose_one(lambda + 2.0, 10.0, 3, 1);
        assert!((mx - 3.0).abs() < 5e-7);
    }

    #[test]
    fn tv_08_26_shared_lose_all() {
        assert!(close(shared_lose_all(0.3, 12.0, 5, 1), 4.604773216, 5e-11));
        assert!(close(shared_lose_all(0.1, 10.0, 3, 1), 1.2842774175, 5e-11));
        // g = 1 closed form p(1 − p^m)/(1 − p).
        let p = -(-3.6f64).exp_m1();
        assert!(close(
            shared_lose_all(0.3, 12.0, 5, 1),
            p * (1.0 - p.powi(5)) / (1.0 - p),
            1e-14
        ));
    }

    #[test]
    fn single_stack_forms_agree_at_m_1() {
        // The m = 1 case of the shared chain reduces to 1 − q (04 E-4.9).
        let (_, m1) = shared_lose_one(0.4, 2.0, 1, 1);
        assert!(close(m1, refresh_single(0.4, 2.0), 1e-12));
        assert!(close(
            independent(0.4, 2.0, 1, 1),
            refresh_single(0.4, 2.0),
            1e-12
        ));
        assert!(close(
            shared_lose_all(0.4, 2.0, 1, 1),
            refresh_single(0.4, 2.0),
            1e-12
        ));
        assert!(close(no_refresh_single(0.5, 2.0), 0.5, 1e-15));
    }

    #[test]
    fn reset_cycle_mean_of_a_certain_reset() {
        // Reset on every unit (p = 1, count 1): the count before each unit is always 0.
        assert!(reset_cycle_mean(1.0, 10.0, 1.0, 1).abs() < 1e-15);
        // p = 0.5, count 1, gain 1, no cap: geometric cycle, E[h] over units = Σ h·0.5^h/Σ 0.5^h = 1.
        assert!(close(reset_cycle_mean(1.0, 1e9, 0.5, 1), 1.0, 1e-12));
    }

    #[test]
    fn tv_04_54_next_shot_after_per_use() {
        // (a) Longbow Sharpshot: one arrow per shot, every arrow a weak-point hit (p 1): every use active, P = 1, mean
        // factor 1 + 3·1 = 4 (the Poisson use form 1 − e^{−1} = 0.632121 is rejected); (b) on_crit with chance 1 on 2
        // pellets of CC 0.30 per shot: P = 1 − 0.7² = 0.51 (the bound 0.60; Poisson 0.451188); (c) chance 0.06: P =
        // 1 − (1 − 0.018)² = 0.035676.
        let t = crate::schedule::grid(0.8);
        let a = consume_units(&[(0, 1.0)], &[0], t, i64::MAX, 0.0);
        assert!(close(a, 1.0, 1e-15) && close(1.0 + 3.0 * a, 4.0, 1e-15));
        let b = consume_units(
            &[(0, 0.3), (0, 0.3)],
            &[0],
            t,
            crate::schedule::grid(10.0),
            0.0,
        );
        assert!(close(b, 0.51, 1e-15), "{b}");
        let c = consume_units(&[(0, 0.06 * 0.3), (0, 0.06 * 0.3)], &[0], t, i64::MAX, 0.0);
        assert!((c - 0.035676).abs() < 5e-7, "{c}");
        // A unit older than D before the use does not count.
        assert!(close(consume_units(&[(0, 1.0)], &[0], t, t, 0.0), 0.0, 0.0));
    }

    #[test]
    fn a_missed_shot_does_not_consume() {
        // 04 §5.12 (Sagek Prime, Gotva; open-items.md §17): one unit of p 0.3 per shot, the use at every shot, P(miss)
        // 0.5: the previous consuming use is k shots back with 0.5^k, so P(active) = Σ_k 0.5^k·(1 − 0.7^k) =
        // 1 − 0.5·0.7/(1 − 0.35) = 0.4615385 (0.3 when every shot consumes); no expiry.
        let t = crate::schedule::grid(0.5);
        let p = consume_units(&[(0, 0.3)], &[0], t, i64::MAX, 0.5);
        assert!(close(p, 1.0 - 0.35 / 0.65, 1e-12), "{p}");
        assert!(close(
            consume_units(&[(0, 0.3)], &[0], t, i64::MAX, 0.0),
            0.3,
            1e-15
        ));
        // With D = 1.2 s only the units of the last two shots (0.5 and 1.0 s back) count: 0.5·0.3 + 0.5·(1 − 0.7²) =
        // 0.405; with D = 1 s the one 1.0 s back is out (t_use − t_j < D): 0.3.
        let q = consume_units(&[(0, 0.3)], &[0], t, crate::schedule::grid(1.2), 0.5);
        assert!(close(q, 0.405, 1e-12), "{q}");
        let r = consume_units(&[(0, 0.3)], &[0], t, crate::schedule::grid(1.0), 0.5);
        assert!(close(r, 0.3, 1e-12), "{r}");
    }

    #[test]
    fn tv_08_34_steady_miss_reset() {
        // Double Tap-type counter: on_hit per pellet, chance 1, g 1, no cap, reset (on_miss, 1); MS 2, f_a 0.5: per shot
        // P(miss) 0.25, P(h = 1) 0.5, P(h = 2) 0.25: E[k] before a shot = 4 (16 per cycle over 4 shots); at f_a = 1 the
        // count only grows.
        let e =
            reset_shot_cycle_mean(&[0.25, 0.5, 0.25], &[1.0], 1, u32::MAX, 1, None).expect("cycle");
        assert!(close(e, 4.0, 1e-12), "{e}");
        // Independent units (the miss unit after the pellet units) give 3: the per-shot step differs.
        assert!((e - 3.0).abs() > 0.5);
        // Every hitting shot gains, so a D of 2 s at 4 shots/s (expiry 8 shots after the last gain) changes nothing.
        let x = reset_shot_cycle_mean(&[0.25, 0.5, 0.25], &[1.0], 1, u32::MAX, 1, Some(8))
            .expect("cycle");
        assert!(close(x, 4.0, 1e-12), "{x}");
        // At f_a = 1 no shot misses: no reset cycle (the ordinary steady form applies).
        assert!(reset_shot_cycle_mean(&[0.0, 0.0, 1.0], &[1.0], 1, u32::MAX, 1, None).is_none());
    }

    #[test]
    fn reset_cycle_expiry_and_bound() {
        // One pellet, f_a 0.5, a unit that succeeds with 0.5 given the hit: per shot miss 0.5, gain 0.25, nothing 0.25.
        // Without expiry E[k] = Σ_n 0.5^(n+1)·n·0.5 = 0.5; with expiry after 1 shot without a gain the count before a
        // shot is 1 only right after a gaining shot: P(last shot gained and no miss reset) = 0.25, and k counts the run
        // of consecutive gains: E[k] = Σ_n 0.25^n = 1/3.
        let e = reset_shot_cycle_mean(&[0.5, 0.5], &[0.5], 1, u32::MAX, 1, None).expect("cycle");
        assert!(close(e, 0.5, 1e-12), "{e}");
        let x = reset_shot_cycle_mean(&[0.5, 0.5], &[0.5], 1, u32::MAX, 1, Some(1)).expect("cycle");
        assert!(close(x, 1.0 / 3.0, 1e-12), "{x}");
        // A rare miss (10^-4 per shot) with an unbounded count: bounded by RESET_CYCLE_CAP, finite and fast.
        let b = reset_shot_cycle_mean(&[1e-4, 1.0 - 1e-4], &[1.0], 1, u32::MAX, 1, None)
            .expect("cycle");
        assert!(b.is_finite() && b <= f64::from(RESET_CYCLE_CAP), "{b}");
    }
}
