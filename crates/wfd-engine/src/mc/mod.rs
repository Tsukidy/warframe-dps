//! The Monte Carlo simulator (engine.md §8; spec 08 §6, E-8.16-E-8.20, E-8.22, E-8.25): counter-based random numbers
//! keyed by (run, anchor, mechanic, ordinal), the event loop of E-8.18 with the phases of 03 §7.1, the passes V, L
//! and L0, statistics over runs, the timeline of one run and the parity rows. With feature `parallel` runs are
//! chunked on the rayon pool and reduced in run order (I-5). Owner: T16.

pub mod draw;
pub mod events;
pub mod keys;
pub mod live;
pub mod parity;
pub mod passes;
pub mod rng;
pub mod sim;
pub mod state;
pub mod summary;
pub mod timeline;
pub mod ttk;

pub use events::{Anchor, McEvent, McEventKind, McSink, Phase, SubKey};
pub use keys::{FIXED_MECHANIC_IDS, MechIdTable, MechanicId, rng_mech};
pub use rng::{McRng, OrdinalTable, philox4x32_10};
pub use state::McState;
pub use summary::{OracleVerdict, oracle_compare, oracle_compare_q, summary};

use wfd_model::View;
use wfd_model::api::{McOut, Timeline};

use crate::compile::{CompiledBuild, CompiledScenario};
use crate::error::EngineError;
use crate::{CancelToken, Engine, EvalUnit};

/// What one MC evaluation of a unit computes (`Engine::mc`, engine.md §1, §8). The compiled build is part of the
/// request (an addition to engine.md §1, CONTRACTS.md T02a).
#[derive(Debug, Clone, Copy)]
pub struct McRequest<'r> {
    /// The compiled build (L2).
    pub build: &'r CompiledBuild,
    /// Number of runs (T-29).
    pub runs: u32,
    /// Seed (T-29).
    pub seed: u64,
    /// Views of pass V (the present non-layered views). Pass L always runs (engine.md §8.3) and is always reported
    /// as the layered view with its TTK distribution.
    pub views: &'r [View],
    /// Width of the series bins (s).
    pub series_bin_s: f64,
    /// Parity rows of 08 §8.8 (pass L0 when A0 > 0), for integer t_win only and per attack: the rows of the unit's
    /// first attack.
    pub parity: bool,
    /// Per-source breakdowns (08 §8.2: `ViewMc.breakdown`, `TtkDist.breakdown`); empty when false.
    pub breakdown: bool,
}

/// Which run `Engine::timeline` replays (08 §8.9; contract review API-1, C-32): the seed, the run index and the hit
/// limit of `TimelineRequest` after the server's defaults (seed: the request's, else the scenario's `eval.seed`, which
/// must not be `"auto"`; run 0; limit 2000).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimelineReq {
    /// The 08 E-8.16 key: the seed of the MC request whose run is replayed (T-29).
    pub seed: u64,
    /// Run index r (counter word c0).
    pub run: u32,
    /// Maximum number of parent hits recorded.
    pub limit: u32,
}

/// `Engine::mc` (engine.md §1, §8): prepares the unit (live resolutions, schedules, child links), runs the passes of
/// 08 §6.4 for every run (in parallel with feature `parallel`, reduced in run order) and reports `McOut`. A unit with
/// `combined` false and several members (T-22 off, 08 §9) evaluates each member on its own timeline and sums the
/// per-run damage on every view, the layered one included (E-8.23: "per-run MC sums"); it reports no TTK (the
/// layered view's `ttk` is absent: "no group TTK") and no parity rows (`parity` absent: the rows are per attack,
/// 08 §8.8, and each member's come from its own unit). `runs` = 0 is `EngineError::MissingData` (T-29 needs at least
/// one run).
pub fn evaluate(
    engine: &Engine,
    cs: &CompiledScenario,
    unit: &EvalUnit,
    req: &McRequest,
    cancel: &CancelToken,
) -> Result<McOut, EngineError> {
    let b = engine.bundle();
    if req.runs == 0 {
        return Err(EngineError::MissingData {
            what: "Monte Carlo runs (T-29: n_runs ≥ 1)".into(),
        });
    }
    if unit.combined || unit.attacks.len() <= 1 {
        let mut prep = sim::Prepared::new(
            b,
            cs,
            req.build,
            &unit.attacks,
            req.series_bin_s,
            req.parity,
        )?;
        prep.breakdown = req.breakdown;
        let plan = passes::Plan::new(&prep, req.views, req.parity);
        let runs = passes::run_all(&prep, &plan, req.seed, req.runs, cancel)?;
        return Ok(passes::reduce(&prep, &plan, req.seed, &runs));
    }
    // T-22 off: one unit per member, the per-run damage summed (E-8.23).
    let mut acc: Option<(sim::Prepared, passes::Plan, Vec<passes::RunOut>)> = None;
    for a in &unit.attacks {
        let mut prep = sim::Prepared::new(b, cs, req.build, &[*a], req.series_bin_s, false)?;
        prep.breakdown = req.breakdown;
        let mut plan = passes::Plan::new(&prep, req.views, false);
        plan.group_sum = true;
        let runs = passes::run_all(&prep, &plan, req.seed, req.runs, cancel)?;
        match acc.as_mut() {
            None => acc = Some((prep, plan, runs)),
            Some((_, _, sum)) => {
                for (x, y) in sum.iter_mut().zip(runs) {
                    passes::add_runs(x, &y);
                }
            }
        }
    }
    match acc {
        Some((prep, plan, runs)) => Ok(passes::reduce(&prep, &plan, req.seed, &runs)),
        None => Err(EngineError::MissingData {
            what: "an evaluation unit without attacks".into(),
        }),
    }
}

/// `Engine::timeline` (08 §8.9): run `req.run` of `req.seed` replayed on `view` (pass V; the layered view replays
/// pass L), its parent hits up to `req.limit`, the reloads and the Heat episodes. It replays exactly what
/// [`evaluate`] ran for that seed and unit: a combined unit (or a single attack) on one timeline; a unit with
/// `combined` false and several members (T-22 off, 08 E-8.23) member by member, each on its own status timeline as
/// [`evaluate`] sums them, with the hit logs merged by time (ties in member order) and each member's Heat episodes.
/// Such a unit has no group TTK (E-8.23), so its layered view is `EngineError::MissingData`.
pub fn timeline_of(
    engine: &Engine,
    cs: &CompiledScenario,
    cb: &CompiledBuild,
    unit: &EvalUnit,
    view: View,
    req: &TimelineReq,
) -> Result<Timeline, EngineError> {
    let b = engine.bundle();
    let separate = !unit.combined && unit.attacks.len() > 1;
    if separate && view == View::Layered {
        return Err(EngineError::MissingData {
            what: "the layered timeline of a unit with T-22 off (08 E-8.23: no group TTK)".into(),
        });
    }
    let groups: Vec<&[wfd_model::AttackIdx]> = if separate {
        unit.attacks.iter().map(std::slice::from_ref).collect()
    } else {
        vec![&unit.attacks[..]]
    };
    let (kind, views): (sim::PassKind, &[View]) = match view {
        View::Layered => (
            sim::PassKind::Layered {
                armor_ignored: false,
            },
            &[View::Layered],
        ),
        View::Overguard => (sim::PassKind::View { og: true }, &[View::Overguard]),
        View::Health => (sim::PassKind::View { og: false }, &[View::Health]),
        View::Armor => (sim::PassKind::View { og: false }, &[View::Armor]),
        View::Shield => (sim::PassKind::View { og: false }, &[View::Shield]),
    };
    let mut preps = Vec::with_capacity(groups.len());
    let mut log = timeline::TimelineLog::default();
    let mut duration: f64 = 0.0;
    let mut reloads: Vec<crate::schedule::ReloadRec> = Vec::new();
    for members in groups {
        let prep = sim::Prepared::new(b, cs, cb, members, 0.0, false)?;
        let mut ord = rng::OrdinalTable::new();
        let mut cache = live::LiveCache::new();
        let mut pass = sim::Pass::new(&prep, kind, views, req.seed, req.run, &mut ord, &mut cache);
        pass.record_timeline(view, req.limit);
        let out = pass.run()?;
        duration = duration.max(match (&out.ttk, view) {
            (Some(t), View::Layered) if t.ttk.is_finite() => t.ttk,
            (_, View::Layered) => prep.ttk_max,
            _ => prep.t_win,
        });
        for r in prep.firing.iter().flat_map(|f| f.sched.reloads.iter()) {
            if !reloads
                .iter()
                .any(|x| x.attack == r.attack && x.index == r.index)
            {
                reloads.push(*r);
            }
        }
        let one = out.timeline.unwrap_or_default();
        log.hits.extend(one.hits);
        log.heat.extend(one.heat);
        log.truncated |= one.truncated;
        preps.push(prep);
    }
    if separate {
        // Merged by time; the sort is stable, so equal times keep the member order.
        log.hits.sort_by(|x, y| x.t.total_cmp(&y.t));
        log.heat.sort_by(|x, y| x.0.total_cmp(&y.0));
        reloads.sort_by(|x, y| x.start.total_cmp(&y.start));
        let limit = req.limit as usize;
        if log.hits.len() > limit {
            log.hits.truncate(limit);
            log.truncated = true;
        }
    }
    let keys = |attack: wfd_model::AttackIdx, s: crate::outputs::SourceKind| -> Option<Box<str>> {
        match s {
            crate::outputs::SourceKind::ExtraHit(_) | crate::outputs::SourceKind::FlatOnProc(_) => {
                let prep = preps.iter().find(|p| p.pos(attack).is_some())?;
                let id = passes::source_id(prep, attack, s);
                id.strip_prefix("xh.").map(Into::into)
            }
            _ => None,
        }
    };
    let ctx = crate::StageCtx::new(&b.rules, cs.profile);
    Ok(timeline::build(&ctx, &log, &reloads, duration, &keys))
}

#[cfg(test)]
mod tests;
