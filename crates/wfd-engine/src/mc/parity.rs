//! Parity rows (08 E-8.22, §8.8): the inspiration's random-queue DPS and per-bullet averages and medians over runs, and
//! the parity TTK (passes L0 and L, D-802). A parity hit is one direct instance of the attack (pellet, merged beam
//! tick, melee hit; a Melee Duplicate is its own hit) processed by the view pass (hit time ≤ t_win, E-8.1a), in
//! schedule order; its total is its direct damage, the direct damage of its extra hits and flat-per-status hits, and
//! the credited DoT of the procs it applied (08 §4.6). Owner: T16.

use wfd_model::api::ParityOut;

use crate::mc::summary::{mean, quantile, quantile_sorted, sorted};

/// The per-hit values of one parity hit h on one view (08 E-8.22).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ParityHit {
    /// direct_h: direct damage of h, plus its extra hits and flat-per-status hits.
    pub direct: f64,
    /// status_h: the credited DoT of the procs h applied (extra-hit DoT included, 08 §4.6).
    pub status: f64,
}

impl ParityHit {
    /// total_h = direct_h + status_h.
    pub fn total(&self) -> f64 {
        self.direct + self.status
    }
}

/// E-8.22 buckets (`JS L12787-12801`; `min.pretty.js@7bb6 L12800-12814`, `getDmgPerSecond`): N hits laid end to end
/// by index over [0, t_win), slot = t_win/N; bucket s is `Σ_p total_p·|[p·slot, (p+1)·slot) ∩ [s, s+1)|/slot`,
/// s = 0 … t_win − 1 (by hit index, not time; N = 0: every bucket 0). `t_win` is the integer window (08 §8.8: parity
/// only for integer t_win). The overlaps are taken in units of 1/N, where every bound is an integer (hit p spans
/// [p·t_win, (p+1)·t_win), bucket s spans [s·N, (s+1)·N), slot = t_win): `total_p·overlap/t_win` is the E-8.22 value
/// without the rounding of the inspiration's float bounds (its [300, 0, 600] bucket 3 is 239.99999999999994; TV-08-14
/// gives 240).
pub fn parity_buckets(t_win: u32, totals: &[f64]) -> Vec<f64> {
    let nb = t_win as usize;
    let mut out = vec![0.0; nb];
    let n = totals.len() as u64;
    if n == 0 || nb == 0 {
        return out;
    }
    let tw = u64::from(t_win);
    for (p, total) in totals.iter().enumerate() {
        let a = p as u64 * tw;
        let b = a + tw;
        let first = (a / n) as usize;
        let last = (b.div_ceil(n) as usize).min(nb);
        for (s, o) in out.iter_mut().enumerate().take(last).skip(first) {
            let lo = a.max(s as u64 * n);
            let hi = b.min((s as u64 + 1) * n);
            if hi > lo {
                *o += total * (hi - lo) as f64 / tw as f64;
            }
        }
    }
    out
}

/// `queue_dps_parity_r = median(bucket)` (E-8.22, `JS L12802-12805`; the median of E-8.19, which equals the
/// inspiration's mean of the two middle values).
pub fn queue_dps(t_win: u32, totals: &[f64]) -> f64 {
    let b = parity_buckets(t_win, totals);
    if b.is_empty() {
        return 0.0;
    }
    quantile(&b, 0.5)
}

/// The E-8.22 quantities of one run on one view.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ParityRun {
    /// queue_dps_parity_r.
    pub queue_dps: f64,
    /// avg_direct_r = mean_h direct_h.
    pub avg_direct: f64,
    /// avg_status_r = mean_h status_h.
    pub avg_status: f64,
    /// median_total_r = median_h total_h.
    pub median_total: f64,
}

/// E-8.22 per run from the parity hits in schedule order (no hit: every quantity 0).
pub fn parity_run(t_win: u32, hits: &[ParityHit]) -> ParityRun {
    if hits.is_empty() {
        return ParityRun::default();
    }
    let totals: Vec<f64> = hits.iter().map(ParityHit::total).collect();
    let direct: Vec<f64> = hits.iter().map(|h| h.direct).collect();
    let status: Vec<f64> = hits.iter().map(|h| h.status).collect();
    ParityRun {
        queue_dps: queue_dps(t_win, &totals),
        avg_direct: mean(&direct),
        avg_status: mean(&status),
        median_total: quantile(&totals, 0.5),
    }
}

/// The reported rows (E-8.22, "average over cycles" replacement D-088): the median over runs of each quantity, the
/// min and max of `queue_dps_parity_r`, `avg_total` = the median of `avg_direct_r + avg_status_r`, and the parity TTK
/// (`ttk`: the per-run TTKs of pass L0 for the Health, Shield and Overguard rows and of pass L for the Armor row,
/// D-802; `None` = not computed) as the median with +∞ = "not killed" (`Some(None)`).
pub fn parity_out(runs: &[ParityRun], ttk: Option<&[f64]>) -> ParityOut {
    let col = |f: fn(&ParityRun) -> f64| -> Vec<f64> { runs.iter().map(f).collect() };
    let q = sorted(&col(|r| r.queue_dps));
    let med = |v: Vec<f64>| -> f64 { if v.is_empty() { 0.0 } else { quantile(&v, 0.5) } };
    ParityOut {
        queue_dps: if q.is_empty() {
            0.0
        } else {
            quantile_sorted(&q, 0.5)
        },
        queue_dps_min: q.first().copied().unwrap_or(0.0),
        queue_dps_max: q.last().copied().unwrap_or(0.0),
        avg_direct: med(col(|r| r.avg_direct)),
        avg_status: med(col(|r| r.avg_status)),
        avg_total: med(col(|r| r.avg_direct + r.avg_status)),
        median_total: med(col(|r| r.median_total)),
        ttk: ttk.map(|t| {
            let m = if t.is_empty() {
                f64::INFINITY
            } else {
                quantile(t, 0.5)
            };
            m.is_finite().then_some(m)
        }),
    }
}

/// Stage adapter `parity_buckets` (engine.md §14; 08 E-8.22, TV-08-14): `{ t_win, hits: [total_h …] }` →
/// `{ buckets: [..], median }`. Registered in `stage_registry.rs` (CONTRACTS.md T16).
pub fn stage_parity_buckets(v: &serde_json::Value) -> Result<serde_json::Value, crate::StageError> {
    use serde_json::json;
    let bad = |m: &str| crate::StageError::BadInput(m.into());
    let obj = v
        .as_object()
        .ok_or_else(|| bad("parity_buckets: expected an object"))?;
    for k in obj.keys() {
        if !matches!(k.as_str(), "t_win" | "hits" | "$ctx") {
            return Err(bad(&format!("parity_buckets: unknown field {k:?}")));
        }
    }
    let t_win = obj
        .get("t_win")
        .and_then(serde_json::Value::as_u64)
        .and_then(|x| u32::try_from(x).ok())
        .ok_or_else(|| bad("parity_buckets: t_win must be an integer number of seconds"))?;
    let hits: Vec<f64> = obj
        .get("hits")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| bad("parity_buckets: hits must be a list"))?
        .iter()
        .map(|x| {
            x.as_f64()
                .ok_or_else(|| bad("parity_buckets: hits holds a non-number"))
        })
        .collect::<Result<_, _>>()?;
    let b = parity_buckets(t_win, &hits);
    let median = if b.is_empty() { 0.0 } else { quantile(&b, 0.5) };
    Ok(json!({ "buckets": b, "median": median }))
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // bucket sums of exact binary fractions
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1.0)
    }

    #[test]
    fn tv_08_14_parity_buckets_and_median() {
        // The twin compares the buckets exactly.
        let b = parity_buckets(5, &[10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0]);
        assert_eq!(b, vec![18.0, 36.0, 56.0, 76.0, 94.0]);
        assert!(close(
            queue_dps(5, &[10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0]),
            56.0
        ));
        let b = parity_buckets(5, &[300.0, 0.0, 600.0]);
        assert_eq!(b, vec![180.0, 120.0, 0.0, 240.0, 360.0]);
        assert!(close(queue_dps(5, &[300.0, 0.0, 600.0]), 180.0));
        let hits = [5.0; 45];
        let b = parity_buckets(20, &hits);
        assert!(b.iter().all(|x| close(*x, 11.25)));
        assert!(close(queue_dps(20, &hits), 11.25));
        assert_eq!(parity_buckets(5, &[]), vec![0.0; 5]);
    }

    #[test]
    fn parity_rows_are_medians_over_runs() {
        let runs = [
            parity_run(
                2,
                &[
                    ParityHit {
                        direct: 10.0,
                        status: 2.0,
                    },
                    ParityHit {
                        direct: 20.0,
                        status: 0.0,
                    },
                ],
            ),
            parity_run(
                2,
                &[ParityHit {
                    direct: 30.0,
                    status: 6.0,
                }],
            ),
            parity_run(2, &[]),
        ];
        assert_eq!(runs[0].avg_direct, 15.0);
        assert_eq!(runs[0].avg_status, 1.0);
        assert_eq!(runs[0].median_total, 16.0);
        assert_eq!(runs[1].queue_dps, 18.0);
        let out = parity_out(&runs, Some(&[1.0, f64::INFINITY, 2.0]));
        assert_eq!(out.queue_dps_min, 0.0);
        assert_eq!(out.queue_dps_max, 18.0);
        assert_eq!(out.avg_direct, 15.0);
        assert_eq!(out.ttk, Some(Some(2.0)));
        let out = parity_out(&runs, Some(&[f64::INFINITY, f64::INFINITY, 2.0]));
        assert_eq!(out.ttk, Some(None));
        assert_eq!(parity_out(&runs, None).ttk, None);
    }

    #[test]
    fn stage_adapter_reads_the_vector_form() {
        use serde_json::json;
        let out = stage_parity_buckets(&json!({ "t_win": 5, "hits": [300, 0, 600] })).unwrap();
        assert_eq!(out["median"], json!(180.0));
        assert!(stage_parity_buckets(&json!({ "t_win": 5.5, "hits": [] })).is_err());
        assert!(stage_parity_buckets(&json!({ "t_win": 5, "hit": [] })).is_err());
    }
}
