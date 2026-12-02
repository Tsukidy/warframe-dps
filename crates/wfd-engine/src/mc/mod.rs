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
    /// Views of pass V (the present non-layered views; `Layered` adds pass L).
    pub views: &'r [View],
    /// Width of the series bins (s).
    pub series_bin_s: f64,
    /// Parity rows of 08 §8.8 (pass L0 when A0 > 0).
    pub parity: bool,
    /// Per-source breakdowns.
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
/// per-run damage (E-8.23: "per-run MC sums"; no group TTK, no group parity rows).
pub fn evaluate(
    engine: &Engine,
    cs: &CompiledScenario,
    unit: &EvalUnit,
    req: &McRequest,
    cancel: &CancelToken,
) -> Result<McOut, EngineError> {
    let b = engine.bundle();
    if unit.combined || unit.attacks.len() <= 1 {
        let prep = sim::Prepared::new(
            b,
            cs,
            req.build,
            &unit.attacks,
            req.series_bin_s,
            req.parity,
        )?;
        let plan = passes::Plan::new(&prep, req.views, req.parity);
        let runs = passes::run_all(&prep, &plan, req.seed, req.runs, cancel)?;
        return Ok(passes::reduce(&prep, &plan, req.seed, &runs));
    }
    // T-22 off: one unit per member, the per-run damage summed (E-8.23).
    let mut acc: Option<(sim::Prepared, passes::Plan, Vec<passes::RunOut>)> = None;
    for a in &unit.attacks {
        let prep = sim::Prepared::new(b, cs, req.build, &[*a], req.series_bin_s, false)?;
        let mut plan = passes::Plan::new(&prep, req.views, false);
        plan.layered = false;
        plan.layered_view = false;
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
/// pass L), its parent hits up to `req.limit`, the reloads and the Heat episodes.
pub fn timeline_of(
    engine: &Engine,
    cs: &CompiledScenario,
    cb: &CompiledBuild,
    unit: &EvalUnit,
    view: View,
    req: &TimelineReq,
) -> Result<Timeline, EngineError> {
    let b = engine.bundle();
    let prep = sim::Prepared::new(b, cs, cb, &unit.attacks, 0.0, false)?;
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
    let mut ord = rng::OrdinalTable::new();
    let mut cache = live::LiveCache::new();
    let mut pass = sim::Pass::new(&prep, kind, views, req.seed, req.run, &mut ord, &mut cache);
    pass.record_timeline(view, req.limit);
    let out = pass.run()?;
    let duration = match (&out.ttk, view) {
        (Some(t), View::Layered) if t.ttk.is_finite() => t.ttk,
        (_, View::Layered) => prep.ttk_max,
        _ => prep.t_win,
    };
    let reloads: Vec<crate::schedule::ReloadRec> = prep
        .firing
        .iter()
        .flat_map(|f| f.sched.reloads.iter().copied())
        .collect();
    let log = out.timeline.unwrap_or_default();
    let keys = |s: crate::outputs::SourceKind| -> Option<Box<str>> {
        match s {
            crate::outputs::SourceKind::ExtraHit(_) | crate::outputs::SourceKind::FlatOnProc(_) => {
                let id = passes::source_id(&prep, unit.attacks.first().copied()?, s);
                id.strip_prefix("xh.").map(Into::into)
            }
            _ => None,
        }
    };
    Ok(timeline::build(&prep.ctx, &log, &reloads, duration, &keys))
}

#[cfg(test)]
mod tests;
