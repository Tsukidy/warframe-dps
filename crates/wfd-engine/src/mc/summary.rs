//! Statistics over runs (08 E-8.19: mean, sample sd, normal-approximation CIs, quantiles of Hyndman-Fan type 7, the
//! distribution-free median CI99) and the oracle comparison OC2 of 08 E-8.25. Every function reduces its values in the
//! order given (the run order of 08 §6.5), so results are bit-identical for any thread count. Owner: T16.

use wfd_model::api::Summary;

use crate::spec_constants::{
    MC_CI95_Z, MC_CI99_Z, MC_MEDIAN_CI99_K, MC_Q05, MC_Q25, MC_Q75, MC_Q95, OC2_QUANTUM_DPS,
    OC2_WIDEN,
};

/// The values sorted ascending (+∞ last; NaN, which no run produces, after +∞).
pub fn sorted(x: &[f64]) -> Vec<f64> {
    let mut v = x.to_vec();
    v.sort_by(f64::total_cmp);
    v
}

/// qnt(p) of 08 E-8.19 (Hyndman-Fan type 7) on values sorted ascending: g = (R − 1)·p, l = floor(g),
/// `x_(l) + (g − l)·(x_(l+1) − x_(l))`, `x_(l)` when g = l or l = R − 1; a term involving +∞ gives +∞ (TTK of runs
/// that did not kill). NaN for R = 0.
pub fn quantile_sorted(s: &[f64], p: f64) -> f64 {
    let r = s.len();
    if r == 0 {
        return f64::NAN;
    }
    let g = (r - 1) as f64 * p.clamp(0.0, 1.0);
    let l = g.floor();
    let li = l as usize;
    let frac = g - l;
    if frac == 0.0 || li + 1 >= r {
        return s[li.min(r - 1)];
    }
    let (a, b) = (s[li], s[li + 1]);
    if a.is_infinite() || b.is_infinite() {
        return f64::INFINITY;
    }
    a + frac * (b - a)
}

/// qnt(p) of unsorted values (08 E-8.19).
pub fn quantile(x: &[f64], p: f64) -> f64 {
    quantile_sorted(&sorted(x), p)
}

/// The mean x̄ = (Σ_r x_r)/R, summed in run order (08 E-8.19); NaN for R = 0.
pub fn mean(x: &[f64]) -> f64 {
    if x.is_empty() {
        return f64::NAN;
    }
    x.iter().sum::<f64>() / x.len() as f64
}

/// The sample sd `sqrt(Σ_r (x_r − x̄)²/(R − 1))` (08 E-8.19); `None` for R < 2 ("s undefined, reported as none").
pub fn sd(x: &[f64]) -> Option<f64> {
    if x.len() < 2 {
        return None;
    }
    let m = mean(x);
    let ss: f64 = x.iter().map(|v| (v - m) * (v - m)).sum();
    Some((ss / (x.len() - 1) as f64).sqrt())
}

/// SE = s/√R (08 E-8.19); `None` for R < 2.
pub fn se(x: &[f64]) -> Option<f64> {
    sd(x).map(|s| s / (x.len() as f64).sqrt())
}

/// The 1-based ranks (l, u) of the distribution-free median CI99 (08 E-8.19): `l = floor(R/2 − 1.28791465·√R)`,
/// `u = ceil(1 + R/2 + 1.28791465·√R)`, clipped to [1, R]. (0, 0) for R = 0.
pub fn median_ci99_ranks(r: usize) -> (usize, usize) {
    if r == 0 {
        return (0, 0);
    }
    let rf = r as f64;
    let half = rf * 0.5;
    let k = MC_MEDIAN_CI99_K * rf.sqrt();
    let l = (half - k).floor();
    let u = (1.0 + half + k).ceil();
    let clip = |x: f64| -> usize { x.clamp(1.0, rf) as usize };
    (clip(l), clip(u))
}

/// The median CI99 interval [x_(l), x_(u)] of sorted values (08 E-8.19, ranks 1-based).
pub fn median_ci99_sorted(s: &[f64]) -> [f64; 2] {
    let (l, u) = median_ci99_ranks(s.len());
    if l == 0 {
        return [f64::NAN, f64::NAN];
    }
    [s[l - 1], s[u - 1]]
}

/// 08 E-8.19 over per-run values (R = 1: sd and CIs `None`, every quantile the value, EC-08-52). The mean and the
/// CIs include every run (a run of +∞ makes them +∞; TTK uses [`kill_stats`] for the killed runs).
pub fn summary(x: &[f64]) -> Summary {
    let s = sorted(x);
    let m = mean(x);
    let se = se(x);
    let ci = |z: f64| se.map(|e| [m - z * e, m + z * e]);
    Summary {
        mean: m,
        sd: sd(x),
        ci95: ci(MC_CI95_Z),
        ci99: ci(MC_CI99_Z),
        median: quantile_sorted(&s, 0.5),
        p5: quantile_sorted(&s, MC_Q05),
        p25: quantile_sorted(&s, MC_Q25),
        p75: quantile_sorted(&s, MC_Q75),
        p95: quantile_sorted(&s, MC_Q95),
        min: s.first().copied().unwrap_or(f64::NAN),
        max: s.last().copied().unwrap_or(f64::NAN),
    }
}

/// The kill statistics of TTK runs (08 E-8.20): `P_kill = #{finite}/R` and the mean over the killed runs (`None`
/// when no run killed).
pub fn kill_stats(ttk: &[f64]) -> (f64, Option<f64>) {
    if ttk.is_empty() {
        return (0.0, None);
    }
    let killed: Vec<f64> = ttk.iter().copied().filter(|t| t.is_finite()).collect();
    let p = killed.len() as f64 / ttk.len() as f64;
    let m = (!killed.is_empty()).then(|| mean(&killed));
    (p, m)
}

/// The OC2 comparison of two samples (08 E-8.25): medians with distribution-free CI99 intervals, each widened by
/// max(0.01·m, q).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OracleVerdict {
    /// The widened intervals intersect.
    pub pass: bool,
    /// Median of the oracle sample X.
    pub x_median: f64,
    /// Median of our sample Y.
    pub y_median: f64,
    /// Widened CI99 of X.
    pub x_interval: [f64; 2],
    /// Widened CI99 of Y.
    pub y_interval: [f64; 2],
}

/// 08 E-8.25 OC2 for the DPS and per-bullet quantities: [`oracle_compare_q`] with the display quantum q = 1
/// ([`crate::spec_constants::OC2_QUANTUM_DPS`]).
pub fn oracle_compare(x: &[f64], y: &[f64]) -> OracleVerdict {
    oracle_compare_q(x, y, OC2_QUANTUM_DPS)
}

/// The widened median CI99 of one sample (08 E-8.25): `[X_(l) − w, X_(u) + w]`, `w = max(0.01·m, q)` with the
/// finite median m (an infinite median widens by q); an end at +∞ stays +∞.
fn widened(s: &[f64], q: f64) -> (f64, [f64; 2]) {
    let m = quantile_sorted(s, 0.5);
    let [lo, hi] = median_ci99_sorted(s);
    let w = if m.is_finite() {
        (OC2_WIDEN * m.abs()).max(q)
    } else {
        q
    };
    (m, [lo - w, hi + w])
}

/// 08 E-8.25 OC2: X = the inspiration's per-run values, Y = ours (each already truncated or rounded as the page
/// displays it), display quantum `q` (1 for the DPS and per-bullet values, 0.001 s for the TTK median:
/// [`crate::spec_constants::OC2_QUANTUM_TTK`]). Medians with distribution-free CI99 intervals (E-8.19), each widened
/// by max(0.01·m, q); pass iff the widened intervals intersect. Values +∞ (TTK runs that did not kill): both medians
/// +∞ pass, exactly one +∞ fails, otherwise the rule above with an interval end at +∞ kept at +∞ (the widening uses
/// the finite median). An empty sample fails. Addition to work-breakdown.md T02a (CONTRACTS.md T02a). T16.
pub fn oracle_compare_q(x: &[f64], y: &[f64], q: f64) -> OracleVerdict {
    let sx = sorted(x);
    let sy = sorted(y);
    let (mx, ix) = widened(&sx, q);
    let (my, iy) = widened(&sy, q);
    let pass = if sx.is_empty() || sy.is_empty() {
        false
    } else {
        match (mx.is_infinite(), my.is_infinite()) {
            (true, true) => true,
            (true, false) | (false, true) => false,
            (false, false) => ix[0] <= iy[1] && iy[0] <= ix[1],
        }
    };
    OracleVerdict {
        pass,
        x_median: mx,
        y_median: my,
        x_interval: ix,
        y_interval: iy,
    }
}

/// The stage `mc_stats` (08 E-8.19 quantities outside `Summary`; T09's twins, TV-08-15, R-T09-5): `{ x, p }` →
/// `{ se, qnt }`, `{ x }` → `{ p_kill, mean_killed }` (with `se`), `{ r }` → `{ median_ci99_rank }`. Values +∞ are
/// written `"inf"` (the harness's form). Registered in `stage_registry.rs` (CONTRACTS.md T16).
pub fn stage_mc_stats(v: &serde_json::Value) -> Result<serde_json::Value, crate::StageError> {
    use serde_json::{Value, json};
    let bad = |m: &str| crate::StageError::BadInput(m.into());
    let obj = v
        .as_object()
        .ok_or_else(|| bad("mc_stats: expected an object"))?;
    for k in obj.keys() {
        if !matches!(k.as_str(), "x" | "p" | "r" | "$ctx") {
            return Err(bad(&format!("mc_stats: unknown field {k:?}")));
        }
    }
    let num = |x: &Value| -> Option<f64> {
        match x {
            Value::Number(n) => n.as_f64(),
            Value::String(s) if s == "inf" => Some(f64::INFINITY),
            _ => None,
        }
    };
    let out_num = |x: f64| -> Value {
        if x.is_finite() {
            json!(x)
        } else if x > 0.0 {
            json!("inf")
        } else {
            json!("nan")
        }
    };
    let mut out = serde_json::Map::new();
    if let Some(r) = obj.get("r") {
        let r = r
            .as_u64()
            .ok_or_else(|| bad("mc_stats: r must be a count"))?;
        let (l, u) = median_ci99_ranks(usize::try_from(r).map_err(|_| bad("r: out of range"))?);
        out.insert("median_ci99_rank".into(), json!([l, u]));
    }
    if let Some(x) = obj.get("x") {
        let x: Vec<f64> = x
            .as_array()
            .ok_or_else(|| bad("mc_stats: x must be a list"))?
            .iter()
            .map(|e| num(e).ok_or_else(|| bad("mc_stats: x holds a non-number")))
            .collect::<Result<_, _>>()?;
        if let Some(e) = se(&x) {
            out.insert("se".into(), out_num(e));
        }
        let (p_kill, mean_killed) = kill_stats(&x);
        out.insert("p_kill".into(), json!(p_kill));
        if let Some(m) = mean_killed {
            out.insert("mean_killed".into(), out_num(m));
        }
        if let Some(p) = obj.get("p") {
            let s = sorted(&x);
            let q: Vec<Value> = p
                .as_array()
                .ok_or_else(|| bad("mc_stats: p must be a list"))?
                .iter()
                .map(|e| {
                    num(e)
                        .map(|p| out_num(quantile_sorted(&s, p)))
                        .ok_or_else(|| bad("mc_stats: p holds a non-number"))
                })
                .collect::<Result<_, _>>()?;
            out.insert("qnt".into(), Value::Array(q));
        }
    } else if obj.get("p").is_some() {
        return Err(bad("mc_stats: p needs x"));
    }
    if out.is_empty() {
        return Err(bad("mc_stats: expected x or r"));
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // order statistics are copied values
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn tv_08_15_statistics_of_ten_runs() {
        let x = [
            100.0, 120.0, 90.0, 300.0, 110.0, 105.0, 95.0, 130.0, 0.0, 115.0,
        ];
        let s = summary(&x);
        assert_eq!(s.mean, 116.5);
        assert!(close(s.sd.unwrap(), 73.825_996_626, 5e-9));
        assert!(close(se(&x).unwrap(), 23.345_829_987, 5e-9));
        let ci95 = s.ci95.unwrap();
        assert!(close(ci95[0], 70.743_014_036, 5e-9) && close(ci95[1], 162.256_985_964, 5e-9));
        let ci99 = s.ci99.unwrap();
        assert!(close(ci99[0], 56.365_127_004, 5e-9) && close(ci99[1], 176.634_872_996, 5e-9));
        assert!(close(s.p5, 40.5, 1e-12));
        assert!(close(quantile(&x, 0.10), 81.0, 1e-12));
        assert!(close(s.p25, 96.25, 1e-12));
        assert!(close(s.median, 107.5, 1e-12));
        assert!(close(s.p75, 118.75, 1e-12));
        assert!(close(quantile(&x, 0.90), 147.0, 1e-12));
        assert!(close(s.p95, 223.5, 1e-12));
        assert_eq!((s.min, s.max), (0.0, 300.0));
    }

    #[test]
    fn tv_08_15_ttk_runs_with_infinity() {
        let inf = f64::INFINITY;
        let x = [2.0, 2.5, inf, 3.0, 2.25, inf, 2.75, 4.0];
        let (p, m) = kill_stats(&x);
        assert_eq!(p, 0.75);
        assert_eq!(m, Some(2.75));
        assert!(close(quantile(&x, 0.5), 2.875, 1e-12));
        assert!(close(quantile(&x, 0.05), 2.0875, 1e-12));
        assert_eq!(quantile(&x, 0.95), inf);
        // Four of eight not killed: g = 3.5 interpolates between 4.0 and ∞.
        let y = [2.0, inf, inf, 3.0, 2.25, inf, inf, 4.0];
        assert_eq!(quantile(&y, 0.5), inf);
        assert_eq!(kill_stats(&[inf, inf]), (0.0, None));
    }

    #[test]
    fn tv_08_15_one_run_and_ranks() {
        let s = summary(&[42.0]);
        assert_eq!((s.mean, s.median, s.p5, s.p95), (42.0, 42.0, 42.0, 42.0));
        assert!(s.sd.is_none() && s.ci95.is_none() && s.ci99.is_none());
        assert_eq!(median_ci99_ranks(200), (81, 120));
        assert_eq!(median_ci99_ranks(1000), (459, 542));
        assert_eq!(median_ci99_ranks(1), (1, 1));
        assert_eq!(median_ci99_ranks(0), (0, 0));
    }

    /// A sample of R values whose order statistics at ranks (l, mid, mid + 1, u) are (lo, m, m, hi), linear in
    /// between (TV-08-16's note).
    fn sample(r: usize, lo: f64, m: f64, hi: f64) -> Vec<f64> {
        let (l, u) = median_ci99_ranks(r);
        let mid = r / 2;
        (1..=r)
            .map(|k| {
                if k <= l {
                    lo - (l - k) as f64
                } else if k <= mid {
                    lo + (m - lo) * (k - l) as f64 / (mid - l) as f64
                } else if k == mid + 1 {
                    m
                } else if k <= u {
                    m + (hi - m) * (k - mid - 1) as f64 / (u - mid - 1) as f64
                } else {
                    hi + (k - u) as f64
                }
            })
            .collect()
    }

    #[test]
    fn tv_08_16_oracle_comparison() {
        // TV-08-16 (E-8.25): identical samples always pass.
        let x: Vec<f64> = (0..200).map(|k| 18_000.0 + f64::from(k) * 5.0).collect();
        let v = oracle_compare(&x, &x);
        assert!(v.pass);
        assert!((v.x_median - v.y_median).abs() < 1e-9);
        // The three cases of the vector.
        let x = sample(200, 18_350.0, 18_492.0, 18_620.0);
        let y = sample(1000, 18_700.0, 18_745.0, 18_790.0);
        let v = oracle_compare(&x, &y);
        assert!(v.pass);
        assert!(close(v.x_median, 18_492.0, 1e-9) && close(v.y_median, 18_745.0, 1e-9));
        assert!(close(v.x_interval[0], 18_165.08, 1e-9) && close(v.x_interval[1], 18_804.92, 1e-9));
        assert!(close(v.y_interval[0], 18_512.55, 1e-9) && close(v.y_interval[1], 18_977.45, 1e-9));
        let y = sample(1000, 18_900.0, 18_945.0, 18_990.0);
        let v = oracle_compare(&x, &y);
        assert!(v.pass && close(v.y_interval[0], 18_710.55, 1e-9));
        let y = sample(1000, 19_000.0, 19_050.0, 19_100.0);
        let v = oracle_compare(&x, &y);
        assert!(!v.pass);
        assert!(close(v.y_interval[0], 18_809.5, 1e-9) && close(v.y_interval[1], 19_290.5, 1e-9));
    }

    #[test]
    fn ttk_quantum_and_infinite_medians() {
        // E-8.25: q = 0.001 s for TTK; both medians +∞ pass, exactly one +∞ fails.
        let inf = vec![f64::INFINITY; 11];
        let fin: Vec<f64> = (0..11).map(|k| 4.0 + f64::from(k) * 0.001).collect();
        let q = crate::spec_constants::OC2_QUANTUM_TTK;
        assert!(oracle_compare_q(&inf, &inf, q).pass);
        assert!(!oracle_compare_q(&inf, &fin, q).pass);
        // Medians 4.005 and 5.0: widened by max(0.01·m, 0.001), the intervals do not meet; with q = 1 they would.
        let far: Vec<f64> = fin.iter().map(|t| t + 0.995).collect();
        assert!(!oracle_compare_q(&fin, &far, q).pass);
        assert!(oracle_compare_q(&fin, &far, 1.0).pass);
        assert!(!oracle_compare_q(&[], &fin, q).pass);
    }

    #[test]
    fn mc_stats_stage_of_tv_08_15() {
        use serde_json::json;
        let out = stage_mc_stats(
            &json!({ "x": [100, 120, 90, 300, 110, 105, 95, 130, 0, 115],
            "p": [0.10, 0.90] }),
        )
        .unwrap();
        assert!(close(out["se"].as_f64().unwrap(), 23.345_829_987, 5e-9));
        let q = out["qnt"].as_array().unwrap();
        assert!(
            close(q[0].as_f64().unwrap(), 81.0, 1e-9) && close(q[1].as_f64().unwrap(), 147.0, 1e-9)
        );
        let out = stage_mc_stats(&json!({ "x": [2.0, 2.5, "inf", 3.0, 2.25, "inf", 2.75, 4.0] }))
            .unwrap();
        assert_eq!(out["p_kill"], json!(0.75));
        assert_eq!(out["mean_killed"], json!(2.75));
        assert_eq!(
            stage_mc_stats(&json!({ "r": 200 })).unwrap()["median_ci99_rank"],
            json!([81, 120])
        );
        assert!(stage_mc_stats(&json!({ "y": 1 })).is_err());
        assert!(stage_mc_stats(&json!({})).is_err());
    }
}
