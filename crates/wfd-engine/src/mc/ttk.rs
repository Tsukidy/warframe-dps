//! MC TTK (08 E-8.20): kill probability, median and quantiles with +∞ for runs not killed, shots and ammo to kill over
//! killed runs, the TTK breakdown with the Magnetic break. Owner: T16.

use wfd_model::api::{SourceDamage, TtkDist};

use crate::mc::summary::{kill_stats, quantile, quantile_sorted, sorted};
use crate::spec_constants::{MC_Q05, MC_Q95};

/// What pass L (or L0) of one run reports (08 E-8.20).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtkRun {
    /// τ of the damage instance after whose routing HP ≤ 0; +∞ when the run did not kill by t_ttk_max.
    pub ttk: f64,
    /// Shots whose P4 ran up to and including the kill (the killing shot included); meaningful when killed.
    pub shots: u32,
    /// Σ of their ammo costs c_i (06 6.1).
    pub ammo: f64,
    /// Damage routed to the target up to the kill or t_ttk_max, by source id (08 §8.2, `magnetic_break` included).
    pub breakdown: Vec<(Box<str>, f64)>,
}

impl TtkRun {
    /// The run killed.
    pub fn killed(&self) -> bool {
        self.ttk.is_finite()
    }
}

/// E-8.20 over runs (in run order): P_kill, median and qnt(0.05), qnt(0.95) with +∞ ("not killed", `None`), the mean
/// of the killed runs, the medians of shots and ammo to kill over the killed runs (`None` when none killed), the
/// `shield_regen_possible` flag of 05 §10.5 (the caller's) and the mean TTK breakdown over runs, sources in order of
/// first appearance.
pub fn ttk_dist(runs: &[TtkRun], shield_regen_possible: bool) -> TtkDist {
    let t: Vec<f64> = runs.iter().map(|r| r.ttk).collect();
    let s = sorted(&t);
    let fin = |x: f64| x.is_finite().then_some(x);
    let (p_kill, mean_killed) = kill_stats(&t);
    let killed: Vec<&TtkRun> = runs.iter().filter(|r| r.killed()).collect();
    let med = |v: Vec<f64>| (!v.is_empty()).then(|| quantile(&v, 0.5));
    let shots = med(killed.iter().map(|r| f64::from(r.shots)).collect());
    let ammo = med(killed.iter().map(|r| r.ammo).collect());
    let mut names: Vec<Box<str>> = Vec::new();
    for r in runs {
        for (n, _) in &r.breakdown {
            if !names.contains(n) {
                names.push(n.clone());
            }
        }
    }
    let n_runs = runs.len().max(1) as f64;
    let breakdown = names
        .into_iter()
        .map(|n| {
            let sum: f64 = runs
                .iter()
                .map(|r| {
                    r.breakdown
                        .iter()
                        .filter(|(m, _)| *m == n)
                        .map(|(_, v)| *v)
                        .sum::<f64>()
                })
                .sum();
            SourceDamage {
                source: n,
                damage: sum / n_runs,
            }
        })
        .collect();
    let q = |p: f64| {
        if s.is_empty() {
            None
        } else {
            fin(quantile_sorted(&s, p))
        }
    };
    TtkDist {
        kill_probability: p_kill,
        median: q(0.5),
        mean_killed,
        p5: q(MC_Q05),
        p95: q(MC_Q95),
        shots_to_kill: shots,
        ammo_to_kill: ammo,
        shield_regen_possible,
        breakdown,
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // order statistics of exact values
mod tests {
    use super::*;

    fn run(t: f64, shots: u32) -> TtkRun {
        TtkRun {
            ttk: t,
            shots,
            ammo: f64::from(shots),
            breakdown: vec![("direct.IMP".into(), 100.0)],
        }
    }

    #[test]
    fn tv_08_15_ttk_distribution() {
        let inf = f64::INFINITY;
        let runs: Vec<TtkRun> = [2.0, 2.5, inf, 3.0, 2.25, inf, 2.75, 4.0]
            .iter()
            .map(|t| run(*t, 3))
            .collect();
        let d = ttk_dist(&runs, false);
        assert_eq!(d.kill_probability, 0.75);
        assert_eq!(d.median, Some(2.875));
        assert_eq!(d.mean_killed, Some(2.75));
        assert!((d.p5.unwrap() - 2.0875).abs() < 1e-12);
        assert_eq!(d.p95, None, "qnt(0.95) involves +∞: not killed");
        assert_eq!(d.shots_to_kill, Some(3.0));
        assert_eq!(d.breakdown.len(), 1);
        assert_eq!(d.breakdown[0].damage, 100.0);
        let none = ttk_dist(&[run(inf, 0), run(inf, 0)], true);
        assert_eq!(none.kill_probability, 0.0);
        assert_eq!(none.median, None);
        assert_eq!(none.shots_to_kill, None);
        assert!(none.shield_regen_possible);
    }
}
