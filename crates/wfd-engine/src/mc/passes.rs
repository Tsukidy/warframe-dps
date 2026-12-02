//! The passes of 08 §6.4 (V views, L layered, L0 layered with armor ignored for parity) and their parallel run loop:
//! chunks of runs on the rayon pool with feature `parallel`, results written per run and reduced in run order (I-5),
//! cancellation checked between runs. Owner: T16.
//!
//! Every run evaluates, with the same keyed draws (08 E-8.16: the keys do not depend on the pass or the timeline):
//!
//! - pass V on the timeline of the `health`, `armor` and `shield` views (`og_present` false), and on an enemy with
//!   overguard a second timeline for the `overguard` view (`og_present` true, 08 §4.5);
//! - pass L always (engine.md §8.3: TTK, shots and ammo to kill; the Armor row's parity TTK, D-802), reported as the
//!   layered view with its TTK distribution;
//! - pass L0 when the parity rows are requested and the enemy has armor (A0 > 0; the Health, Shield and Overguard
//!   rows' TTK).
//!
//! A unit with T-22 off and several members (08 E-8.23) sums its members' per-run damage on every view, the layered
//! one included; it has no group TTK and no parity rows ([`Plan::group_sum`]).
//!
//! Per-run results are stored by run index and reduced in run order, so `McOut` is bit-identical for any thread
//! count (overview 4.3, 08 §6.5).

use smallvec::SmallVec;
use wfd_model::api::{BinSummary, SourceDps, StatusSeries, ViewMc};
use wfd_model::{AttackIdx, Layer, N_ST, StatusType, View};

use crate::CancelToken;
use crate::error::EngineError;
use crate::mc::live::LiveCache;
use crate::mc::parity::{ParityRun, parity_out, parity_run};
use crate::mc::rng::OrdinalTable;
use crate::mc::sim::{Pass, PassKind, PassOut, Prepared, TtkPass, ViewRun};
use crate::mc::summary::{quantile_sorted, sorted, summary};
use crate::mc::ttk::{TtkRun, ttk_dist};
use crate::outputs::SourceKind;
use crate::spec_constants::{MC_Q10, MC_Q90};
use wfd_model::api::McOut;

/// Which passes one run evaluates (module doc).
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// The views of pass V's main timeline (`og_present` false).
    pub main: SmallVec<[View; 3]>,
    /// The `overguard` view's own timeline.
    pub og: bool,
    /// Pass L.
    pub layered: bool,
    /// Pass L0.
    pub l0: bool,
    /// The layered view is reported.
    pub layered_view: bool,
    /// Parity rows (requested and t_win an integer, 08 §8.8).
    pub parity: bool,
    /// The runs are per-run sums of separately evaluated members (T-22 off, 08 E-8.23): no TTK and no parity rows are
    /// reported.
    pub group_sum: bool,
}

impl Plan {
    /// The plan for the requested `views` on the prepared unit: only views the enemy has (08 E-8.1b: overguard iff
    /// OG_max > 0, shield iff SH_max > 0, armor iff A0 > 0, health always).
    pub fn new(p: &Prepared, views: &[View], parity: bool) -> Plan {
        let en = &p.cs.enemy;
        let has = |v: View| match v {
            View::Overguard => en.pools[Layer::OG.index()] > 0.0,
            View::Shield => en.pools[Layer::SH.index()] > 0.0,
            View::Armor => en.armor0 > 0.0,
            View::Health | View::Layered => true,
        };
        let mut main = SmallVec::new();
        for v in [View::Health, View::Armor, View::Shield] {
            if views.contains(&v) && has(v) {
                main.push(v);
            }
        }
        // 08 §8.8: parity rows for integer t_win only (`Prepared::parity` holds the test).
        let parity = parity && p.parity;
        Plan {
            main,
            og: views.contains(&View::Overguard) && has(View::Overguard),
            layered: true,
            l0: parity && en.armor0 > 0.0,
            layered_view: true,
            parity,
            group_sum: false,
        }
    }
}

/// Everything one run produced (08 E-8.18 for each pass).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunOut {
    /// Pass V, main timeline.
    pub main: Option<PassOut>,
    /// Pass V, the overguard timeline.
    pub og: Option<PassOut>,
    /// Pass L.
    pub l: Option<PassOut>,
    /// Pass L0.
    pub l0: Option<PassOut>,
}

/// A worker's reusable scratch: the ordinal table of E-8.16 and the live-resolution cache.
#[derive(Debug, Default)]
pub struct Scratch {
    ordinals: OrdinalTable,
    cache: LiveCache,
}

impl Scratch {
    /// Empty scratch.
    pub fn new() -> Self {
        Scratch::default()
    }
}

/// Runs every pass of `plan` for run `run` under `seed`.
pub fn run_one(
    p: &Prepared,
    plan: &Plan,
    seed: u64,
    run: u32,
    scratch: &mut Scratch,
) -> Result<RunOut, EngineError> {
    let mut out = RunOut::default();
    let mut pass = |kind: PassKind, views: &[View]| -> Result<PassOut, EngineError> {
        Pass::new(
            p,
            kind,
            views,
            seed,
            run,
            &mut scratch.ordinals,
            &mut scratch.cache,
        )
        .run()
    };
    if !plan.main.is_empty() {
        out.main = Some(pass(PassKind::View { og: false }, &plan.main)?);
    }
    if plan.og {
        out.og = Some(pass(PassKind::View { og: true }, &[View::Overguard])?);
    }
    if plan.layered {
        out.l = Some(pass(
            PassKind::Layered {
                armor_ignored: false,
            },
            &[View::Layered],
        )?);
    }
    if plan.l0 {
        out.l0 = Some(pass(
            PassKind::Layered {
                armor_ignored: true,
            },
            &[View::Layered],
        )?);
    }
    Ok(out)
}

/// Runs `runs` runs (in parallel chunks with feature `parallel`), checking `cancel` between runs, and returns the
/// per-run results in run order.
pub fn run_all(
    p: &Prepared,
    plan: &Plan,
    seed: u64,
    runs: u32,
    cancel: &CancelToken,
) -> Result<Vec<RunOut>, EngineError> {
    let one = |r: u32, scratch: &mut Scratch| -> Result<RunOut, EngineError> {
        cancel.check().map_err(|_| EngineError::Cancelled)?;
        run_one(p, plan, seed, r, scratch)
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        let threads = rayon::current_num_threads().max(1) as u32;
        let chunk = runs.div_ceil(threads * 4).max(1);
        let chunks: Vec<(u32, u32)> = (0..runs)
            .step_by(chunk as usize)
            .map(|a| (a, (a + chunk).min(runs)))
            .collect();
        let parts: Vec<Result<Vec<RunOut>, EngineError>> = chunks
            .par_iter()
            .map(|(a, b)| {
                let mut scratch = Scratch::new();
                (*a..*b).map(|r| one(r, &mut scratch)).collect()
            })
            .collect();
        let mut out = Vec::with_capacity(runs as usize);
        for part in parts {
            out.extend(part?);
        }
        Ok(out)
    }
    #[cfg(not(feature = "parallel"))]
    {
        let mut scratch = Scratch::new();
        (0..runs).map(|r| one(r, &mut scratch)).collect()
    }
}

/// The source id of a breakdown entry (08 §8.2; `wfd_model::api::SourceDps`): `direct.<type>`, `dot.<status>`,
/// `heat`, `blast`, `xh.<effect key>` (extra hits and flat damage on proc of the attack's mechanic), `duplicate`,
/// `child.<attack slug>`, `magnetic_break`.
pub fn source_id(p: &Prepared, attack: AttackIdx, s: SourceKind) -> Box<str> {
    match s {
        SourceKind::Direct(t) => format!("direct.{t}").into(),
        SourceKind::Dot(st) => format!("dot.{st}").into(),
        SourceKind::Heat => "heat".into(),
        SourceKind::Blast => "blast".into(),
        SourceKind::Duplicate => "duplicate".into(),
        SourceKind::MagneticBreak => "magnetic_break".into(),
        SourceKind::Child(a) => {
            let slug =
                p.cs.weapon
                    .weapon
                    .attacks
                    .get(a.idx())
                    .map_or_else(|| a.0.to_string(), |x| x.key.slug.to_string());
            format!("child.{slug}").into()
        }
        SourceKind::ExtraHit(i) | SourceKind::FlatOnProc(i) => {
            let key = p
                .pos(attack)
                .and_then(|k| p.attacks[k].live.mech().insts.get(usize::from(i)))
                .map(|m| crate::mechanics::effect_key(p.b, p.cs, m.source));
            match key {
                Some(k) => format!("xh.{}", k.as_str()).into(),
                None => format!("xh.{i}").into(),
            }
        }
    }
}

/// The reported `ViewMc` of one view from the runs' `ViewRun`s and timeline outputs (08 §6.5, §8.1-§8.4, §8.7).
#[allow(clippy::too_many_arguments)]
fn view_mc(
    p: &Prepared,
    runs_n: u32,
    seed: u64,
    view: View,
    per_run: &[(&ViewRun, &PassOut)],
    parity_on: bool,
    parity_ttk: Option<&[f64]>,
) -> ViewMc {
    let t_win = p.t_win;
    let r = per_run.len().max(1) as f64;
    let dps: Vec<f64> = per_run.iter().map(|(v, _)| v.landed / t_win).collect();
    // Series bins: damage in bin k over its length within [0, t_win] (the last bin's length is t_win − (K − 1)·b).
    let bin = p.bin_us as f64 / crate::spec_constants::TIME_GRID_PER_S;
    let len_k = |k: usize| -> f64 {
        if k + 1 == p.n_bins {
            (t_win - (p.n_bins - 1) as f64 * bin).max(f64::MIN_POSITIVE)
        } else {
            bin
        }
    };
    let series = (0..p.n_bins)
        .map(|k| {
            let x: Vec<f64> = per_run
                .iter()
                .map(|(v, _)| v.bins.get(k).copied().unwrap_or(0.0) / len_k(k))
                .collect();
            let s = sorted(&x);
            BinSummary {
                mean: x.iter().sum::<f64>() / r,
                p10: quantile_sorted(&s, MC_Q10),
                p90: quantile_sorted(&s, MC_Q90),
            }
        })
        .collect();
    let mut uptime = Vec::new();
    for s in StatusType::ALL {
        let i = s.index();
        let any = per_run
            .iter()
            .any(|(_, o)| o.uptime.iter().any(|b| b[i] > 0.0));
        if !any {
            continue;
        }
        let up = (0..p.n_bins)
            .map(|k| {
                per_run
                    .iter()
                    .map(|(_, o)| o.uptime.get(k).map_or(0.0, |b| b[i]))
                    .sum::<f64>()
                    / r
                    / len_k(k)
            })
            .collect();
        let st = (0..p.n_bins)
            .map(|k| {
                per_run
                    .iter()
                    .map(|(_, o)| o.stacks.get(k).map_or(0.0, |b| b[i]))
                    .sum::<f64>()
                    / r
                    / len_k(k)
            })
            .collect();
        uptime.push(StatusSeries {
            status: *s,
            uptime: up,
            mean_stacks: st,
        });
    }
    let mut hist = [0u64; wfd_model::N_TIER_BINS];
    for (_, o) in per_run {
        for (h, x) in hist.iter_mut().zip(o.crit_hist) {
            *h += x;
        }
    }
    let total: u64 = hist.iter().sum();
    let crit_hist = hist.map(|x| {
        if total > 0 {
            x as f64 / total as f64
        } else {
            0.0
        }
    });
    let mut names: Vec<(AttackIdx, SourceKind)> = Vec::new();
    for (v, _) in per_run {
        for (k, _) in &v.breakdown {
            if !names.contains(k) {
                names.push(*k);
            }
        }
    }
    let mut breakdown: Vec<SourceDps> = Vec::new();
    for k in names {
        let sum: f64 = per_run
            .iter()
            .flat_map(|(v, _)| v.breakdown.iter().filter(|(x, _)| *x == k).map(|(_, y)| *y))
            .sum();
        let id = source_id(p, k.0, k.1);
        let dps = sum / r / t_win;
        match breakdown.iter_mut().find(|s| s.source == id) {
            Some(s) => s.dps += dps,
            None => breakdown.push(SourceDps { source: id, dps }),
        }
    }
    let pending = per_run.iter().map(|(v, _)| v.pending).sum::<f64>() / r;
    let parity = (parity_on && view != View::Layered).then(|| {
        let t_int = (p.t_win_us / crate::spec_constants::TIME_GRID_PER_S as i64).max(0) as u32;
        let runs: Vec<ParityRun> = per_run
            .iter()
            .map(|(v, _)| parity_run(t_int, &v.parity))
            .collect();
        parity_out(&runs, parity_ttk)
    });
    ViewMc {
        runs: runs_n,
        seed,
        dps_window: summary(&dps),
        series,
        uptime,
        crit_hist,
        breakdown,
        pending_dot: pending,
        ttk: None,
        parity,
    }
}

/// The TTK records of a layered pass over runs (08 E-8.20).
fn ttk_runs(p: &Prepared, outs: &[&TtkPass]) -> Vec<TtkRun> {
    outs.iter()
        .map(|t| TtkRun {
            ttk: t.ttk,
            shots: t.shots,
            ammo: t.ammo,
            breakdown: t
                .breakdown
                .iter()
                .map(|((a, s), v)| (source_id(p, *a, *s), *v))
                .collect(),
        })
        .collect()
}

/// 08 §6.5 and §8: the reported `McOut` from the per-run results in run order.
pub fn reduce(p: &Prepared, plan: &Plan, seed: u64, runs: &[RunOut]) -> McOut {
    let n = u32::try_from(runs.len()).unwrap_or(u32::MAX);
    let l_ttk: Vec<f64> = runs
        .iter()
        .filter_map(|r| r.l.as_ref()?.ttk.as_ref().map(|t| t.ttk))
        .collect();
    let l0_ttk: Vec<f64> = runs
        .iter()
        .filter_map(|r| r.l0.as_ref()?.ttk.as_ref().map(|t| t.ttk))
        .collect();
    // D-802: Health, Shield and Overguard rows read pass L0 (armor ignored; pass L when the enemy has no armor),
    // the Armor row pass L.
    let health_rows: Option<&[f64]> = if plan.l0 {
        Some(&l0_ttk)
    } else if plan.layered {
        Some(&l_ttk)
    } else {
        None
    };
    let mut views: SmallVec<[(View, ViewMc); 5]> = SmallVec::new();
    for (vi, v) in plan.main.iter().enumerate() {
        let per: Vec<(&ViewRun, &PassOut)> = runs
            .iter()
            .filter_map(|r| {
                let o = r.main.as_ref()?;
                Some((o.views.get(vi)?, o))
            })
            .collect();
        let ttk = if *v == View::Armor {
            plan.layered.then_some(&l_ttk[..])
        } else {
            health_rows
        };
        views.push((*v, view_mc(p, n, seed, *v, &per, plan.parity, ttk)));
    }
    if plan.og {
        let per: Vec<(&ViewRun, &PassOut)> = runs
            .iter()
            .filter_map(|r| {
                let o = r.og.as_ref()?;
                Some((o.views.first()?, o))
            })
            .collect();
        views.push((
            View::Overguard,
            view_mc(p, n, seed, View::Overguard, &per, plan.parity, health_rows),
        ));
    }
    if plan.layered_view {
        let per: Vec<(&ViewRun, &PassOut)> = runs
            .iter()
            .filter_map(|r| {
                let o = r.l.as_ref()?;
                Some((o.views.first()?, o))
            })
            .collect();
        let mut vm = view_mc(p, n, seed, View::Layered, &per, false, None);
        if !plan.group_sum {
            let ts: Vec<&TtkPass> = runs
                .iter()
                .filter_map(|r| r.l.as_ref()?.ttk.as_ref())
                .collect();
            let regen = p.cs.enemy.shield_regen_possible && ts.iter().any(|t| t.shield_regen);
            vm.ttk = Some(ttk_dist(&ttk_runs(p, &ts), regen));
        }
        views.push((View::Layered, vm));
    }
    McOut {
        views,
        runs: n,
        seed,
    }
}

/// The procs per status the member instances of the main timeline rolled in the window, summed over runs (with the
/// mechanics' added procs): a diagnostic used by the tests of 08 TV-08-23.
pub fn proc_counts(runs: &[RunOut]) -> ([u64; N_ST], [u64; N_ST]) {
    let mut own = [0u64; N_ST];
    let mut added = [0u64; N_ST];
    for r in runs {
        if let Some(o) = &r.main {
            for i in 0..N_ST {
                own[i] += o.procs[i];
                added[i] += o.mech_procs[i];
            }
        }
    }
    (own, added)
}

/// Adds the per-run damage of a separately evaluated member to a group's run (08 E-8.23, T-22 off): window, pending,
/// bins, breakdown and crit counts of every timeline's views, the layered view included (the members report the same
/// views); no TTK or parity record is summed.
pub fn add_runs(x: &mut RunOut, y: &RunOut) {
    fn add(a: &mut Option<PassOut>, b: &Option<PassOut>) {
        let (Some(a), Some(b)) = (a.as_mut(), b.as_ref()) else {
            return;
        };
        for (va, vb) in a.views.iter_mut().zip(&b.views) {
            va.landed += vb.landed;
            va.pending += vb.pending;
            for (p, q) in va.bins.iter_mut().zip(&vb.bins) {
                *p += q;
            }
            for (k, v) in &vb.breakdown {
                match va.breakdown.iter_mut().find(|(j, _)| j == k) {
                    Some((_, w)) => *w += v,
                    None => va.breakdown.push((*k, *v)),
                }
            }
        }
        for (p, q) in a.crit_hist.iter_mut().zip(b.crit_hist) {
            *p += q;
        }
    }
    add(&mut x.main, &y.main);
    add(&mut x.og, &y.og);
    add(&mut x.l, &y.l);
}
