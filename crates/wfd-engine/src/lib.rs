//! `wfd-engine`: the damage engine of warframe-dps (docs/architecture/engine.md; spec docs/mechanics/00-09).
//!
//! The engine resolves a build into per-attack stats (ST-1..ST-7, [`resolve`]), generates the deterministic shot and
//! hit schedule (06, 07; [`schedule`]), applies the enemy side (ST-8, ST-9; [`enemy`]) and status effects (ST-10;
//! [`status`], [`mechanics`]), and evaluates with the two evaluators of spec 00 §4: expected values ([`ev`]) and the
//! event-driven Monte Carlo simulator ([`mc`]). It does no I/O, holds no global state and depends only on `wfd-model`;
//! the optimizer uses the lower-level [`Kernel`] API (engine.md §7.9, optimizer.md).
//!
//! **Skeleton (T02a).** This crate was created by T02a with the frozen public signatures of work-breakdown.md T02a and
//! the internal types of engine.md §2.1-§8. Every body that implements a spec rule is `todo!("Txx")`, naming the task
//! that implements it (work-breakdown.md §8 assigns each file); tests that need such a body are
//! `#[ignore = "Txx"]`. An implementing task may add private items; a change to a public signature is a
//! `CONTRACTS.md` entry (work-breakdown.md §2.1). Structural helpers with no spec content (constructors, accessors,
//! the [`Score`] order, [`CancelToken`], error messages, the mechanic dispatch) are implemented here.
//!
//! Module owners (work-breakdown.md §8): `compile/` (except `melee.rs`), `stats`, `state`, `elements` T06; `enemy/`
//! T07; `schedule/{mod,ranged,segment}`, `resolve/firing` T08a; `compile/melee`, `resolve/melee`, `schedule/melee`
//! T08b; `stage_registry` T09; `resolve/` (rest), `assemble`, `spec_constants` T13; `status/`, `mechanics/`,
//! `instance` T14; `ev/` T15a-T15c; `mc/` T16; `lib`, `outputs`, `compat`, `trace`, `probe` T17. `error`, `cancel`
//! and `Cargo.toml` are T17's (manager ruling C-31): their content is complete, and any engine task adds its
//! `EngineError` variants, dev-dependencies and `[[bench]]` entries through a CONTRACTS.md entry (the C-21 rule).
//!
//! The contract review of 2026-11-27 (CONTRACTS.md "Contract review fixes (engine)") added the evaluation context
//! [`EvalCtx`] and the instance types of [`instance`] that the kernel, the mechanics and the simulator share, the
//! condition table ([`compile::conditions`]), per-attack build parts, the gate-resolved L3 entry
//! [`Engine::resolve_point`], [`Engine::units`], the seeded [`Engine::timeline`] and the fallible
//! [`Engine::try_schedule`].
//!
//! Features: `parallel` (default) runs MC runs on the rayon pool; results do not depend on the thread count (I-5,
//! engine.md §8.3). The crate builds without default features (no rayon), so a WebAssembly build stays possible
//! (overview.md §3.1).

#![warn(missing_docs)]

pub mod assemble;
pub mod cancel;
pub mod compat;
pub mod compile;
pub mod elements;
pub mod enemy;
pub mod error;
pub mod ev;
pub mod instance;
pub mod mc;
pub mod mechanics;
pub mod outputs;
pub mod probe;
pub mod resolve;
pub mod schedule;
pub mod spec_constants;
pub mod stage_registry;
pub mod state;
pub mod stats;
pub mod status;
pub mod trace;

use smallvec::SmallVec;
use wfd_model::{AttackIdx, Build, Bundle, CompatFlags, Rules, Scenario, View};

pub use assemble::AssembledWeapon;
pub use cancel::CancelToken;
pub use compile::{
    CompiledBuild, CompiledCondition, CompiledItem, CompiledMelee, CompiledScenario, CondKind,
    MeleePlan, MeleeTablesOwned, PlanKind, Reader, melee_plan, monotone_classes, plan_selection,
    resolve_combo_refs, resolve_combo_tables,
};
pub use elements::{ElemOutcome, ElementSolver, OrderKey, OrderedElem, SlotAssignment};
pub use enemy::{
    ArmorStrips, InstanceClass, LayeredHit, Pools, RouteOut, ScaledEnemy, TargetStateView,
    armor_dr, effective_armor, instance_on_layer, instance_on_layer_types, np2_blend,
    route_layered, scale_enemy,
};
pub use error::{Cancelled, EngineError};
pub use ev::{
    BuildPoint, EvAcc, EvRequest, Fidelity, Kernel, Metric, ObjectiveSpec, PointState, ProcMass,
    Score, Workspace, capped_poisson_mean,
};
pub use instance::{
    DerivedHit, Instance, InstanceKind, InstanceOutcome, ProcApply, ProcOutcome, TierOutcome,
};
pub use mc::{
    Anchor, McEvent, McEventKind, McRequest, McRng, McSink, McState, MechanicId, OracleVerdict,
    Phase, SubKey, TimelineReq, oracle_compare, oracle_compare_q, philox4x32_10, rng_mech,
};
pub use mechanics::{MechInst, MechanicEv, MechanicImpl, MechanicMc, mechanic_impl};
pub use probe::{ProbeError, ProbePath};
pub use resolve::{
    ABuckets, BaseVector, ChildLink, ComposeInputs, Composition, CritMult, FiringResolved,
    GateAssign, MeleeResolved, ResolvedAttack, ScalarY, ScheduleInputs, TargetWeakness, TierDist,
    base_scalar, base_vector, combine_elements, compose, crit_chance, crit_multiplier,
    crit_multiplier_terms, crit_tiers, doughty, firing_stats, melee_resolved, multishot,
    part_factor, proc_weights, quantize, ratios, status_chance,
};
pub use schedule::{
    CycleStats, MAX_SCHEDULE_EVENTS, MeleeHit, MeleeTrack, ReloadRec, Schedule, Segment, ShotRec,
    event_bound, melee_schedule, ranged_schedule,
};
pub use stage_registry::{StageError, stage_registry};
pub use state::StateVar;
pub use stats::{Coeff, MechSet, SparseContrib, StatMask, StatVec, StatVecF};
pub use status::{ExtraHitOut, HitWeaponSide, ProcSnapshot, dot_tick, extra_hit};
pub use trace::{NoTrace, TraceSink};

/// The report types are API DTOs of `wfd-model::api::calc`, so the frontend's types come from one crate
/// (engine.md §1, server-api.md §5; CONTRACTS.md T01b).
pub use wfd_model::api::{
    CalcReport, EvOut, Explanation, McOut, ParityOut, ProbeValue, Summary, Timeline, TtkDist,
    TtkEv, ViewEv, ViewMc,
};

/// The engine over one bundle: cheap to create, `Sync`, no state of its own (engine.md §1).
#[derive(Debug, Clone, Copy)]
pub struct Engine<'b> {
    bundle: &'b Bundle,
}

impl<'b> Engine<'b> {
    /// An engine over `bundle`.
    pub fn new(bundle: &'b Bundle) -> Self {
        Engine { bundle }
    }

    /// The bundle the engine reads.
    pub fn bundle(&self) -> &'b Bundle {
        self.bundle
    }

    /// The server's and the CLI's entry point: everything for the calculator page (engine.md §1, §9; spec 00 §4.5).
    /// T17.
    pub fn calculate(
        &self,
        build: &Build,
        scenario: &Scenario,
        want: &Want,
        cancel: &CancelToken,
    ) -> Result<CalcReport, EngineError> {
        let _ = (build, scenario, want, cancel);
        todo!("T17")
    }

    // ---- levels (engine.md §3); the optimizer and the tests use them directly ----

    /// L0: per scenario (enemy scaling, faction relations, caps, T-02 mode, slot allocation, buffs, custom stats,
    /// the T-41 hit fractions and T-43 external statuses, melee tables and plans; engine.md §3, §5). T06 (melee part
    /// T08b).
    pub fn compile_scenario(
        &self,
        build: &Build,
        scenario: &Scenario,
        objective: Option<&ObjectiveSpec>,
    ) -> Result<CompiledScenario, EngineError> {
        let b = self.bundle;
        let e =
            b.enemies
                .get(scenario.enemy.enemy.idx())
                .ok_or_else(|| EngineError::MissingData {
                    what: "enemy".into(),
                })?;
        let ctx = StageCtx::new(&b.rules, scenario.profile.flags());
        // The checked entry point (T07-R5, CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"): an invalid enemy
        // setup (05 §6.5 level range, E-5.4 squad size, §4.1 and §7.3 Eximus, E-5.27) is `InvalidBuild` and a bundle
        // gap `MissingData`, not the panic of `scale_enemy`. The enemy is scaled before the weapon is assembled: the two
        // are independent, and this order reports an invalid enemy setup without T13's `assemble`.
        let enemy = enemy::try_scale_enemy(&ctx, e, &scenario.enemy, &scenario.toggles)?;
        let weapon = assemble::assemble(b, build, &scenario.toggles)?;
        let mut cs = compile::scenario::compile_with(b, build, scenario, objective, weapon, enemy)?;
        compile::scenario::compile_melee(b, &mut cs, build);
        Ok(cs)
    }

    /// L1: one candidate (mod, arcane, riven, perk, shard, stance, set bonus) in a scenario (domain-model.md §18).
    /// T06.
    pub fn compile_pick(&self, cs: &CompiledScenario, pick: &Pick) -> CompiledItem {
        compile::pick::compile_pick(self.bundle, cs, pick)
    }

    /// L2: a whole build: Σ contributions + finalizers (sets, shards, resolved scalars, element order). T06.
    pub fn compile_build(
        &self,
        cs: &CompiledScenario,
        build: &Build,
    ) -> Result<CompiledBuild, EngineError> {
        compile::build::compile_build(self.bundle, cs, build)
    }

    /// L3: one attack (ST-1..ST-7) plus firing stats (engine.md §4), with every dynamic gate at its mean
    /// ([`GateAssign::Mean`]): exactly `resolve_point(cs, &cb.point(), attack, GateAssign::Mean)`. T13.
    pub fn resolve(
        &self,
        cs: &CompiledScenario,
        cb: &CompiledBuild,
        attack: AttackIdx,
    ) -> ResolvedAttack {
        self.resolve_point(cs, &cb.point(), attack, GateAssign::Mean)
    }

    /// L3 on a borrowed build point (the optimizer's form, engine.md §7.9) for one resolution of the attack's dynamic
    /// gates (engine.md §7.4: composition, quantization, proc weights and the CC threshold re-resolved per gate
    /// state, 01 §4.16 E-1.14). `attack` must be one of `x.attacks`. No heap allocation (engine.md §13). Addition,
    /// contract review ENG-8. T13.
    pub fn resolve_point(
        &self,
        cs: &CompiledScenario,
        x: &BuildPoint,
        attack: AttackIdx,
        gates: GateAssign,
    ) -> ResolvedAttack {
        resolve::point::resolve_point(self.bundle, cs, x, attack, gates)
    }

    /// Deterministic shot/hit schedule (06 E-6.11; melee 07 E-7.30 with the scenario's [`MeleePlan`]), identical for
    /// EV and MC (engine.md §5). Dispatches to [`ranged_schedule`] (T08a) or [`melee_schedule`] (T08b). The caller
    /// has checked the event bound ([`event_bound`]; [`Engine::try_schedule`] does both): a schedule is never
    /// truncated and never panics on an infinite rate.
    pub fn schedule(&self, cs: &CompiledScenario, ra: &ResolvedAttack, horizon: f64) -> Schedule {
        let ctx = StageCtx::new(&self.bundle.rules, cs.profile);
        if ra.melee.is_some() {
            // Melee part (T08b, CONTRACTS.md T08b): the plan of `cs.melee.plans` and the tables of `cs.melee.tables`
            // over the assembled weapon. The caller checked the bound, which fails exactly where this does, so the
            // empty melee schedule below is never reached by a checked call.
            return schedule::melee::melee_schedule_for(self.bundle, &ctx, cs, ra, horizon)
                .unwrap_or_else(|_| Schedule {
                    melee: Some(schedule::MeleeTrack::default()),
                    ..Schedule::default()
                });
        }
        // Ranged part (T08a).
        ranged_schedule(&ctx, ra, horizon)
    }

    /// [`event_bound`] then [`Engine::schedule`]: `EngineError::ScheduleTooLong` when horizon × rate exceeds
    /// [`MAX_SCHEDULE_EVENTS`] (engine.md §15), an infinite rate (06 E-6.11, `FR0 = ∞` with no charge or burst
    /// delay) included. For a melee attack it passes the plan of `cs.melee.plans` and the tables of
    /// `cs.melee.tables` over the bundle (`MeleeTablesOwned::tables`) to `event_bound`. Addition, contract review
    /// ENG-16. T08a, T08b.
    pub fn try_schedule(
        &self,
        cs: &CompiledScenario,
        ra: &ResolvedAttack,
        horizon: f64,
    ) -> Result<Schedule, EngineError> {
        if ra.melee.is_some() {
            // Melee part (T08b, CONTRACTS.md T08b): `event_bound`'s melee part with the attack's plan and tables,
            // then the melee schedule.
            let ctx = StageCtx::new(&self.bundle.rules, cs.profile);
            return schedule::melee::melee_schedule_for(self.bundle, &ctx, cs, ra, horizon);
        }
        // Ranged part (T08a).
        event_bound(ra, None, None, horizon)?;
        Ok(self.schedule(cs, ra, horizon))
    }

    /// The evaluation units of `CalcReport.groups`, in that order (08 §9, E-8.23: T-22 combined families and
    /// parent-and-child sums of the weapon and of the build's spawned attacks); a single attack is never listed (it
    /// is the unit `EvalUnit { attacks: [a], combined: false }`). `TimelineRequest` `{ group: n }` names the n-th
    /// (server-api.md §6.2). Addition, contract review API-1. T17.
    pub fn units(&self, cs: &CompiledScenario, cb: &CompiledBuild) -> Vec<EvalUnit> {
        let _ = (cs, cb);
        todo!("T17")
    }

    /// L4: expected values of one evaluation unit (engine.md §7). `req.build` is the compiled build; the evaluator
    /// resolves and schedules the unit's attacks itself. Warnings (`ev.steady.no_convergence`,
    /// `ev.approx.gate_split_limit`, `ttk.extrapolated`) go to [`Workspace::warn`]; an error (a schedule over the
    /// event bound, engine.md §15) is recorded with [`Workspace::fail`], the returned value is then meaningless, and
    /// the caller reads it with [`Workspace::check`] after the call (contract review ENG-16). T15b (`ev::group::evaluate`,
    /// on T15a's kernel and steady metrics).
    pub fn ev(
        &self,
        cs: &CompiledScenario,
        unit: &EvalUnit,
        req: &EvRequest,
        ws: &mut Workspace,
    ) -> EvOut {
        // The window walk, steady and hit metrics of the unit (T15b; R-T15a-5, CONTRACTS.md "T15b").
        crate::ev::group::evaluate(self, cs, unit, req, ws)
    }

    /// L4: Monte Carlo (engine.md §8). Runs in parallel with feature `parallel`; results independent of the thread
    /// count. A cancelled run set is [`EngineError::Cancelled`]; an RNG index outside the ranges of 08 E-8.16
    /// (reported by [`McRng::check`]) is [`EngineError::RngIndexRange`] (CONTRACTS.md T02a, C-35; `Cancelled` alone
    /// could not carry it); a schedule over the event bound is `EngineError::ScheduleTooLong`. A caller that ranks
    /// finalists keeps its EV ranking when this returns `Cancelled` (optimizer.md §9). T16.
    pub fn mc(
        &self,
        cs: &CompiledScenario,
        unit: &EvalUnit,
        req: &McRequest,
        cancel: &CancelToken,
    ) -> Result<McOut, EngineError> {
        mc::evaluate(self, cs, unit, req, cancel)
    }

    /// Per-hit event log of one MC run (pass V; the inspiration's "More details", 08 §8.9). The compiled build `cb`
    /// is an addition to engine.md §1 (CONTRACTS.md T02a, C-32): a run needs the build's resolved attacks. `req`
    /// carries the seed, the run index and the hit limit: the seed is the 08 E-8.16 key of every draw, so run
    /// `req.run` under `req.seed` replays the run the MC request with that seed produced (contract review API-1,
    /// C-32; the server resolves `TimelineRequest.seed` or the scenario's `eval.seed`). The run can fail as
    /// [`Engine::mc`] does ([`EngineError::RngIndexRange`]; CONTRACTS.md T02a, C-35). T16.
    pub fn timeline(
        &self,
        cs: &CompiledScenario,
        cb: &CompiledBuild,
        unit: &EvalUnit,
        view: View,
        req: &TimelineReq,
    ) -> Result<Timeline, EngineError> {
        mc::timeline_of(self, cs, cb, unit, view, req)
    }

    /// Read one spec symbol (engine.md §11.2); used by spec vectors and the Explain drawer. T17.
    pub fn probe(
        &self,
        build: &Build,
        scenario: &Scenario,
        path: &ProbePath,
    ) -> Result<ProbeValue, ProbeError> {
        let _ = (build, scenario, path);
        todo!("T17")
    }

    /// The Explain drawer's view of one probe (engine.md §11.3). T17.
    pub fn explain(
        &self,
        build: &Build,
        scenario: &Scenario,
        path: &ProbePath,
    ) -> Result<Explanation, ProbeError> {
        let _ = (build, scenario, path);
        todo!("T17")
    }

    /// Optimizer-facing scoring kernel (engine.md §7.9); scores are ordered keys ([`Score`]), not plain f64. The
    /// kernel holds a copy of this engine ([`Kernel::new`], contract review ENG-R2). T15c.
    pub fn kernel<'a>(
        &'a self,
        cs: &'a CompiledScenario,
        objective: &'a ObjectiveSpec,
    ) -> Kernel<'a> {
        let statics = ev::opt_kernel::AttackStatics::of(self, cs, objective);
        Kernel::new(*self, cs, objective, statics)
    }
}

/// Context of every pure stage function of `resolve/`, `enemy/`, `status/` and `schedule/` (work-breakdown.md
/// T02a): the bundle's rules, the active compatibility flags (empty in the game profile, engine.md §10) and the trace
/// sink (a no-op unless `Want.trace`, engine.md §11.1).
#[derive(Clone, Copy)]
pub struct StageCtx<'a> {
    /// `Bundle.rules`.
    pub rules: &'a Rules,
    /// The compatibility flags of `Profile::Compat`, empty in the game profile.
    pub compat: CompatFlags,
    /// Where stages write their trace entries.
    pub trace: &'a dyn TraceSink,
}

impl<'a> StageCtx<'a> {
    /// A context without tracing.
    pub fn new(rules: &'a Rules, compat: CompatFlags) -> Self {
        StageCtx {
            rules,
            compat,
            trace: &trace::NO_TRACE,
        }
    }

    /// A context that writes to `trace`.
    pub fn traced(rules: &'a Rules, compat: CompatFlags, trace: &'a dyn TraceSink) -> Self {
        StageCtx {
            rules,
            compat,
            trace,
        }
    }
}

/// The context of the EV kernel, the mechanic traits and the MC simulator (contract review ENG-1 (a)): the stage
/// context (rules K_s, compatibility flags such as D-014 and D-056, the trace sink) and the compiled scenario (the
/// scaled enemy `cs.enemy` for `instance_on_layer`, the toggles `cs.toggles` the evaluators read: T-05 count mode,
/// T-07, T-08, T-11, T-34; the condition table `cs.conditions`), plus the dynamic terms and the active conditions of
/// the build attack being evaluated (contract review ENG-2: the kernel reads `Coeff` terms on `CondStacks`,
/// `Switch`, `FirstShot`, `ReloadedFraction` …, which no resolved field carries).
#[derive(Clone, Copy)]
pub struct EvalCtx<'a> {
    /// Rules, compatibility flags and trace sink.
    pub stage: StageCtx<'a>,
    /// The compiled scenario.
    pub cs: &'a CompiledScenario,
    /// The dynamic terms of the attack being evaluated (`CompiledBuild.coeffs[k]` of its build attack k).
    pub coeffs: &'a [stats::Coeff],
    /// The build's active conditions (`CompiledBuild.conditions`): position p is the index of `PointState`'s
    /// per-condition arrays, the value is the condition id (`cs.conditions`).
    pub conditions: &'a [u16],
}

impl std::fmt::Debug for EvalCtx<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EvalCtx")
            .field("stage", &self.stage)
            .field("coeffs", &self.coeffs.len())
            .field("conditions", &self.conditions)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for StageCtx<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StageCtx")
            .field("compat", &self.compat)
            .field("trace_enabled", &self.trace.enabled())
            .finish_non_exhaustive()
    }
}

/// What a calculation should produce; the server maps `CalcRequest.want` onto it (engine.md §1).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Want {
    /// Expected values (always true in practice).
    pub ev: bool,
    /// Monte Carlo with its resolved parameters; `None` = EV only.
    pub mc: Option<McWant>,
    /// Parity outputs of 08 §8.8 (pass L0 when the enemy has armor, 08 §6.4).
    pub parity: bool,
    /// Per-source breakdowns (08 §8.2).
    pub breakdown: bool,
    /// Stage traces (engine.md §11.1).
    pub trace: bool,
    /// Views to evaluate; `None` = every view the enemy has.
    pub views: Option<SmallVec<[View; 5]>>,
}

/// Resolved MC parameters of a calculation (T-29; `CalcRequest.want.mc` with the scenario's `eval` defaults applied
/// by the server).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct McWant {
    /// Number of runs, 1-100,000 (T-29).
    pub runs: u32,
    /// Seed 0 ..= 2^53 − 1 (T-29; `"auto"` is drawn by the frontend).
    pub seed: u64,
    /// Width of the series bins (s; 08 §8.1 `out_bin`).
    pub series_bin_s: f64,
}

/// An attack or an attack group evaluated together: a T-22 combined family, or a parent and its children summed
/// (08 §9, E-8.23; engine.md §1).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EvalUnit {
    /// The member attacks; the first is the unit's firing attack.
    pub attacks: SmallVec<[AttackIdx; 3]>,
    /// `true`: one shared target timeline (T-22 on, CD-12); `false`: members evaluated on their own and summed.
    pub combined: bool,
}

/// One candidate of the optimizer or one installed piece of a build, compiled at L1 by [`Engine::compile_pick`]
/// (engine.md §1, §3; domain-model.md §18). The type is `wfd_model::Pick`, re-exported here (manager ruling T02b-2:
/// `wfd-data::legality::check_slot` names the same type, and `wfd-data` does not depend on the engine).
pub use wfd_model::Pick;

#[cfg(test)]
pub(crate) mod test_support {
    //! Fixture access for unit tests (the mini bundle of T03, read through serde as overview.md §3.1 says).

    /// The rules table of the mini fixture (`data/fixtures/mini/rules.json`).
    pub fn mini_rules() -> wfd_model::Rules {
        serde_json::from_str(include_str!("../../../data/fixtures/mini/rules.json"))
            .expect("mini fixture rules.json deserializes into Rules")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_is_sync_send_copy() {
        fn assert_traits<T: Sync + Send + Copy>() {}
        assert_traits::<Engine<'static>>();
        assert_traits::<StageCtx<'static>>();
        assert_traits::<EvalCtx<'static>>();
    }

    /// T07-R5: `compile_scenario` validates the enemy setup through `try_scale_enemy`, so a level above 9999 (05 §6.5)
    /// or a squad of 5 without Icebind (05 E-5.4) is `InvalidBuild`, not a panic.
    #[test]
    fn compile_scenario_rejects_an_invalid_enemy_setup() {
        use crate::compile::testkit::{build, mini, scenario, weapon};
        let b = mini();
        let e = Engine::new(&b);
        let bd = build(weapon(&b, "Rifle/BratonPrime"));
        let lancer = |f: fn(&mut Scenario)| {
            let mut s = scenario(&b, "grineer/lancer", wfd_model::ConditionMode::AllMax);
            f(&mut s);
            s
        };
        for s in [
            lancer(|s| s.enemy.level = 10_000),
            lancer(|s| s.enemy.party = 5),
        ] {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                e.compile_scenario(&bd, &s, None).err()
            }));
            assert!(
                matches!(got, Ok(Some(EngineError::InvalidBuild(_)))),
                "{:?}",
                got.map(|r| r.map(|e| e.message()))
            );
        }
    }

    #[test]
    fn stage_ctx_defaults_to_no_trace() {
        let rules = test_support::mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        assert!(!ctx.trace.enabled());
        assert!(format!("{ctx:?}").contains("StageCtx"));
    }
}
