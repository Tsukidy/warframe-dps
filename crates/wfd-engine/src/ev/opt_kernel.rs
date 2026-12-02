//! The optimizer-facing kernel (engine.md §7.9; optimizer.md §4-§7): scores of build points at a fidelity, and upper
//! bounds of every completion of a partial build. Owner: T15c.
//!
//! **Agreement with `Engine::ev`.** [`Kernel::score`] evaluates each objective unit with the functions `Engine::ev`
//! uses (`ev::group::UnitPrep`, `window_exact` / `window_fast`, `ev::group::steady_metrics` on
//! `ev::steady::steady_build_unit` with the delayed children of R-T15a-12 (b), `ev::group::hit_fresh_unit`,
//! `ev::ttk::ev_ttk`): the unit of a build point is prepared exactly as `UnitPrep::new` prepares it from the compiled
//! build the point borrows, so a score equals the `ViewEv` value of the same build bit for bit (tested).
//!
//! **Per-scenario tables** (ruling 1 on T15a and T16; engine.md §7.9, §13). [`AttackStatics`] holds what does not
//! depend on the build point: per objective unit and timeline, the attacks it evaluates or fires and its firing roots
//! (06 E-6.23; child links are scenario data). The [`Workspace`] of each thread keeps the schedules of the firing roots
//! keyed by every input of the schedule generator (06 E-6.11: the attack, its firing stats, roles, T-41 fraction; for a
//! melee attack its melee stats and the static Slash terms SC·w_SLA + φ_SLA and SD + SD_SLA that 07 E-7.13b's
//! Relentless Combination events read), so builds that differ only in damage stats share one schedule and its steady
//! cycle, and a score never depends on what the thread's workspace evaluated before (AD-19).
//!
//! **Fidelities by metric.** `dps_window` walks at `WindowExact` or `WindowFast` (`Steady` reads as `WindowFast`, the
//! window metric having no steady form); `dps_burst`, `dps_sustained` and `hit_infight` are the steady metrics at
//! every fidelity (a gauge-gated attack has none, 08 E-8.14: its window DPS and its `hit_fresh` stand in); `hit_fresh`
//! is one kernel event; `ttk` and `ttk_noarmor` are E-8.21 with walks at `WindowFast` or `WindowExact` (`Steady`
//! reads as `WindowExact`). Errors (a schedule over the event bound) go to [`Workspace::fail`] and the score is
//! [`Score::WORST`].

use smallvec::SmallVec;
use wfd_model::message::Message;
use wfd_model::{Attack, AttackIdx, View};

use crate::compile::CompiledScenario;
use crate::elements::ElemOutcome;
use crate::error::EngineError;
use crate::ev::group::{UnitAttack, UnitPrep};
use crate::ev::score::Score;
use crate::resolve::{GateAssign, ResolvedAttack};
use crate::schedule::Schedule;
use crate::stats::{Coeff, MechSet, StatVec};
use crate::{Engine, EvalUnit};
use std::sync::Arc;

/// The optimizer metric (08 §10). The model's DTO enum, re-exported: it includes `TtkNoarmor` (ruling C-28) and
/// spells the in-fight hit metric `HitInfight` (engine.md §7.9 wrote `HitInFight`).
pub use wfd_model::api::Metric;

/// What the optimizer maximizes (engine.md §7.9; 08 §10).
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectiveSpec {
    /// The metric.
    pub metric: Metric,
    /// The view (`Layered` for the TTK metrics).
    pub view: View,
    /// The weighted objective `Σ_u w_u·M_u` over evaluation units u with weights w_u ≥ 0 (08 §10): single attacks
    /// (`combined = false`, one member), T-22 combined units (`combined = true`) or the members of a family. The TTK
    /// metrics (`ttk`, `ttk_noarmor`, `ammo_to_kill`) take exactly one unit, a single attack or a combined unit (08
    /// §10: no group TTK exists for a T-22-off sum). Replaces `attacks: [(AttackIdx, f64)]`, which could not tell a
    /// combined group from a weighted sum (contract review ENG-24).
    pub units: SmallVec<[(EvalUnit, f64); 2]>,
    /// Search and ranking window (s; default T-01).
    pub window: f64,
}

impl ObjectiveSpec {
    /// Every attack of the objective's units, in unit order, without repeats: the objective attacks whose stat
    /// vectors `CompiledBuild.sv` holds (engine.md §3).
    pub fn attacks(&self) -> SmallVec<[AttackIdx; 4]> {
        let mut out: SmallVec<[AttackIdx; 4]> = SmallVec::new();
        for (u, _) in &self.units {
            for a in &u.attacks {
                if !out.contains(a) {
                    out.push(*a);
                }
            }
        }
        out
    }
}

/// EV fidelities (engine.md §7.2). `Bound` is [`Kernel::bound`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fidelity {
    /// One point at the steady state (+ the Heat window mean).
    Steady,
    /// The window walk with the kernel evaluated only at nodes where the state moved by more than a tolerance, linear
    /// interpolation between them (`ev::window_fast`; engine.md §7.2 names Gauss-Legendre, request R-T15c-3). Units it
    /// does not cover (several roots, delayed children, melee, gauge-gated, sniper combo, counters, ≤ 64 shots) walk
    /// at `WindowExact`. Tested ≤ ε = 0.5 % from `WindowExact` (`tests/properties.rs` `fast_error`).
    WindowFast,
    /// Every shot and every DoT tick in [0, t_win]: the definition of `dps_window`.
    WindowExact,
}

/// A build as the optimizer holds it: borrowed compiled parts (engine.md §7.9), per build attack k as in
/// `CompiledBuild` (`attacks[k]` is the attack of `sv[k]`, `elements[k]`, `coeffs[k]`, `mech[k]`; contract review
/// ENG-7). `CompiledBuild::point` borrows one from a compiled build.
#[derive(Debug, Clone, Copy)]
pub struct BuildPoint<'p> {
    /// The build attacks.
    pub attacks: &'p [AttackIdx],
    /// One stat vector per build attack.
    pub sv: &'p [StatVec],
    /// The element outcome per build attack (01 §4.11; scope per attack, 01 Table 4.10-B, E-1.13).
    pub elements: &'p [ElemOutcome],
    /// Dynamic terms per build attack.
    pub coeffs: &'p [SmallVec<[Coeff; 4]>],
    /// Mechanics per build attack.
    pub mech: &'p [MechSet],
    /// Active condition ids of the build (`CompiledBuild.conditions`, contract review ENG-2).
    pub conditions: &'p [u16],
}

/// Static per-attack data the kernel reuses across build points (attack records, the units' timelines). T15c.
#[derive(Debug, Clone, Default)]
pub struct AttackStatics<'a> {
    /// The objective attacks and their records.
    pub attacks: SmallVec<[(AttackIdx, &'a Attack); 2]>,
    /// Per objective unit (in `ObjectiveSpec::units` order): its timelines (one for a single attack or a T-22 combined
    /// unit, one per member for T-22 off, 08 E-8.23; `ev::group::timelines`). Addition of T15c.
    pub units: SmallVec<[SmallVec<[Timeline; 1]>; 2]>,
}

/// One status timeline of an objective unit (08 §9): the attacks it evaluates or fires in the order
/// `ev::group::UnitPrep::new` lists them, each with its member flag, and the positions of its firing roots.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Timeline {
    /// `(attack, member)`: the members, then the roots and child attacks the members need (06 E-6.23).
    pub attacks: SmallVec<[(AttackIdx, bool); 4]>,
    /// Positions in [`Timeline::attacks`] of the firing roots, in order.
    pub roots: SmallVec<[usize; 2]>,
}

impl<'a> AttackStatics<'a> {
    /// The statics of `objective` on `cs`: the objective attacks' records and every unit's timelines with their roots
    /// (the attack whose child links name a member, as `UnitPrep::new` finds it; links from the bare resolution, which
    /// carries the scenario's link set, T-38 zoom included).
    pub fn of(engine: &Engine<'a>, cs: &'a CompiledScenario, objective: &ObjectiveSpec) -> Self {
        let weapon = &cs.weapon.weapon;
        let mut attacks: SmallVec<[(AttackIdx, &'a Attack); 2]> = SmallVec::new();
        for a in objective.attacks() {
            if let Some(rec) = weapon.attacks.get(a.idx()) {
                attacks.push((a, rec));
            }
        }
        let n = weapon.attacks.len().min(usize::from(u8::MAX));
        let all: SmallVec<[AttackIdx; 8]> = (0..n).map(|i| AttackIdx(i as u8)).collect();
        let bare = |a: AttackIdx| -> ResolvedAttack {
            let sv = StatVec::ZERO;
            let el = ElemOutcome::default();
            let coeffs: SmallVec<[Coeff; 4]> = SmallVec::new();
            let mech = MechSet::default();
            let one = [a];
            let x = BuildPoint {
                attacks: &one,
                sv: std::slice::from_ref(&sv),
                elements: std::slice::from_ref(&el),
                coeffs: std::slice::from_ref(&coeffs),
                mech: std::slice::from_ref(&mech),
                conditions: &[],
            };
            engine.resolve_point(cs, &x, a, GateAssign::Mean)
        };
        let resolved: SmallVec<[ResolvedAttack; 8]> = all.iter().map(|a| bare(*a)).collect();
        let links_of = |r: &ResolvedAttack| -> SmallVec<[AttackIdx; 4]> {
            let si = &r.firing.sched;
            si.children
                .iter()
                .take(usize::from(si.n_children))
                .map(|l| l.attack)
                .collect()
        };
        let units = objective
            .units
            .iter()
            .map(|(u, _)| {
                crate::ev::group::timelines(u)
                    .iter()
                    .map(|members| {
                        let mut t = Timeline::default();
                        let pos_of = |t: &mut Timeline, a: AttackIdx| -> usize {
                            if let Some(p) = t.attacks.iter().position(|(x, _)| *x == a) {
                                return p;
                            }
                            t.attacks.push((a, false));
                            t.attacks.len() - 1
                        };
                        for a in members {
                            let p = pos_of(&mut t, *a);
                            t.attacks[p].1 = true;
                        }
                        let mut roots: SmallVec<[AttackIdx; 2]> = SmallVec::new();
                        for a in members {
                            let r = all
                                .iter()
                                .zip(&resolved)
                                .find(|(x, r)| **x != *a && links_of(r).contains(a))
                                .map_or(*a, |(x, _)| *x);
                            if !roots.contains(&r) {
                                roots.push(r);
                            }
                        }
                        for r in roots {
                            let p = pos_of(&mut t, r);
                            let links = resolved.get(r.idx()).map(&links_of).unwrap_or_default();
                            for l in links {
                                pos_of(&mut t, l);
                            }
                            t.roots.push(p);
                        }
                        t
                    })
                    .collect()
            })
            .collect();
        AttackStatics { attacks, units }
    }
}

/// The scoring kernel of one compiled scenario and objective (engine.md §7.9). It holds the engine it was made by:
/// scoring calls L3 ([`Engine::resolve_point`]) and builds the [`crate::EvalCtx`] of the kernel point, whose
/// [`crate::StageCtx`] needs the bundle's rules (`engine.bundle().rules`), which the compiled scenario does not carry
/// (contract review ENG-R2, pass 3).
#[derive(Debug, Clone)]
pub struct Kernel<'a> {
    engine: Engine<'a>,
    cs: &'a CompiledScenario,
    objective: &'a ObjectiveSpec,
    statics: AttackStatics<'a>,
    /// A process-unique id: the workspace's cached schedules are this kernel's only (a workspace may serve several
    /// kernels and scenarios).
    id: u64,
}

/// The ids of [`Kernel`] (one per `Kernel::new`).
static KERNEL_IDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl<'a> Kernel<'a> {
    /// A kernel over prepared statics (`Engine::kernel` builds them). `engine` must be the engine whose bundle `cs`
    /// was compiled from. Takes the engine since contract review ENG-R2 (pass 3; nothing called it before).
    ///
    /// # Panics
    ///
    /// When `objective.window` is not the compiled scenario's window `cs.window` (T-01): the schedules and walks are
    /// those of the scenario (its horizon covers `cs.window`), and `Engine::ev` reads `cs.window`, so the kernel scores
    /// on it; an objective with another window is a caller error, not a silent change of metric.
    pub fn new(
        engine: Engine<'a>,
        cs: &'a CompiledScenario,
        objective: &'a ObjectiveSpec,
        statics: AttackStatics<'a>,
    ) -> Self {
        assert!(
            (objective.window - cs.window).abs() <= 1e-9 * cs.window.abs().max(1.0),
            "ObjectiveSpec.window {} differs from the compiled scenario's window {} (T-01)",
            objective.window,
            cs.window
        );
        // Statics built without their timelines (`AttackStatics::default()` or the attack records only) are completed
        // here, so every kernel evaluates its units the way `Engine::kernel`'s does.
        let statics = if statics.units.len() == objective.units.len() {
            statics
        } else {
            AttackStatics {
                attacks: statics.attacks,
                units: AttackStatics::of(&engine, cs, objective).units,
            }
        };
        Kernel {
            engine,
            cs,
            objective,
            statics,
            id: KERNEL_IDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }

    /// The engine (its bundle's rules and L3).
    pub fn engine(&self) -> Engine<'a> {
        self.engine
    }

    /// The compiled scenario.
    pub fn scenario(&self) -> &'a CompiledScenario {
        self.cs
    }

    /// The objective.
    pub fn objective(&self) -> &'a ObjectiveSpec {
        self.objective
    }

    /// The per-attack statics.
    pub fn statics(&self) -> &AttackStatics<'a> {
        &self.statics
    }

    /// The score of `x` at fidelity `fid` (08 §10, E-8.26 ordering; module doc for the fidelity of each metric); an
    /// error (engine.md §15) is recorded in `ws` ([`Workspace::fail`]) and the score is then [`Score::WORST`]. T15c.
    pub fn score(&self, x: &BuildPoint, fid: Fidelity, ws: &mut Workspace) -> Score {
        match self.try_score(x, fid, ws) {
            Ok(s) => s,
            Err(e) => {
                ws.fail(e);
                Score::WORST
            }
        }
    }

    /// [`Kernel::score`] with the error returned.
    pub(crate) fn try_score(
        &self,
        x: &BuildPoint,
        fid: Fidelity,
        ws: &mut Workspace,
    ) -> Result<Score, EngineError> {
        let o = self.objective;
        let view = o.view;
        if matches!(o.metric, Metric::Ttk | Metric::TtkNoarmor) {
            // 08 §10: exactly one unit, a single attack or a T-22 combined unit, so one timeline; a weighted sum or a
            // T-22-off group has no TTK (the optimizer refuses it with `opt.failed.ttk_group_sum`; `Engine::ev` omits
            // the TTK of such a unit).
            let tl = match self.statics.units.as_slice() {
                [tls] if tls.len() == 1 => &tls[0],
                _ => {
                    return Err(EngineError::InvalidBuild(vec![
                        wfd_model::message::OptKey::FailedTtkGroupSum.message(),
                    ]));
                }
            };
            let p = self.prepare(x, tl, ws)?;
            let walk = if fid == Fidelity::WindowFast {
                Fidelity::WindowFast
            } else {
                Fidelity::WindowExact
            };
            let t = crate::ev::ttk::ev_ttk(&p, o.metric == Metric::TtkNoarmor, walk, ws);
            return Ok(t.score());
        }
        let mut value = 0.0;
        let mut ammo = 0.0;
        for ((_, w), tls) in o.units.iter().zip(&self.statics.units) {
            let mut m_u = 0.0;
            for tl in tls {
                let p = self.prepare(x, tl, ws)?;
                m_u += self.metric(&p, fid, view, ws);
                ammo += w * ammo_of(&p, self.cs.window);
            }
            value += w * m_u;
        }
        Ok(Score::of_value(value, ammo))
    }

    /// The objective's metric of one prepared timeline (module doc).
    fn metric(&self, p: &UnitPrep, fid: Fidelity, view: View, ws: &mut Workspace) -> f64 {
        use crate::ev::group::{hit_fresh_unit, steady_metrics};
        let window = |ws: &mut Workspace| -> f64 { window_dps(p, view, fid, ws) };
        match self.objective.metric {
            Metric::DpsWindow => window(ws),
            Metric::DpsBurst => steady_metrics(p, view, ws).map_or_else(|| window(ws), |s| s.burst),
            Metric::DpsSustained => {
                steady_metrics(p, view, ws).map_or_else(|| window(ws), |s| s.sustained)
            }
            Metric::HitInfight => steady_metrics(p, view, ws)
                .and_then(|s| s.hit_infight)
                .unwrap_or_else(|| hit_fresh_unit(p, view)),
            Metric::HitFresh => hit_fresh_unit(p, view),
            Metric::Ttk | Metric::TtkNoarmor => 0.0,
        }
    }

    /// The unit of one timeline for the build point `x`: each attack resolved at its mean with its own build-point
    /// entries (bare when `x` does not hold it) and its mechanics, the firing roots' schedules from the workspace's
    /// cache (`ScheduleTooLong` beyond the event bound): `UnitPrep::new` on the compiled build `x` borrows.
    pub fn prepare(
        &self,
        x: &BuildPoint,
        tl: &Timeline,
        ws: &mut Workspace,
    ) -> Result<UnitPrep<'a>, EngineError> {
        let engine = self.engine;
        let cs = self.cs;
        let mut attacks: Vec<UnitAttack> = Vec::with_capacity(tl.attacks.len());
        for (a, member) in &tl.attacks {
            let k = x.attacks.iter().position(|y| y == a);
            let sv = k
                .and_then(|k| x.sv.get(k))
                .copied()
                .unwrap_or(StatVec::ZERO);
            let el: ElemOutcome = k
                .and_then(|k| x.elements.get(k))
                .cloned()
                .unwrap_or_default();
            let coeffs: SmallVec<[Coeff; 4]> =
                k.and_then(|k| x.coeffs.get(k)).cloned().unwrap_or_default();
            let mech: MechSet = k.and_then(|k| x.mech.get(k)).cloned().unwrap_or_default();
            let one = [*a];
            let point = BuildPoint {
                attacks: &one,
                sv: std::slice::from_ref(&sv),
                elements: std::slice::from_ref(&el),
                coeffs: std::slice::from_ref(&coeffs),
                mech: std::slice::from_ref(&mech),
                conditions: x.conditions,
            };
            let ra = engine.resolve_point(cs, &point, *a, GateAssign::Mean);
            let mechs = crate::mechanics::instances(engine.bundle(), cs, &mech, &ra);
            attacks.push(UnitAttack {
                attack: *a,
                sv,
                el,
                coeffs,
                mech,
                ra,
                mechs,
                member: *member,
            });
        }
        let mut firing: Vec<(usize, Arc<Schedule>)> = Vec::with_capacity(tl.roots.len());
        for pos in &tl.roots {
            let ra = &attacks[*pos].ra;
            firing.push((*pos, ws.schedule(self.id, &engine, cs, ra)?));
        }
        Ok(UnitPrep::assemble_shared(
            engine,
            cs,
            x.conditions,
            attacks,
            firing,
        ))
    }

    /// Upper bound, in the order of [`Score`], of `score(y, WindowExact)` for every y whose Inc slots are ≤ `upper`'s
    /// and whose Unknown slots, elements and mechanics equal `upper`'s (optimizer.md §4; engine.md §7.9 gives the
    /// argument for TTK). An error is recorded in `ws` as for [`Kernel::score`]. T15c (`ev::bound`).
    pub fn bound(&self, upper: &BuildPoint, ws: &mut Workspace) -> Score {
        match crate::ev::bound::bound(self, upper, ws) {
            Ok(s) => s,
            Err(e) => {
                ws.fail(e);
                Score::WORST
            }
        }
    }
}

/// `dps_window` of one prepared timeline at a window fidelity (`Steady` reads as `WindowFast`).
pub(crate) fn window_dps(p: &UnitPrep, view: View, fid: Fidelity, ws: &mut Workspace) -> f64 {
    use crate::ev::window_exact::WindowReq;
    let req = WindowReq {
        view,
        t_win: p.cs.window,
        bin_s: p.cs.window.max(1.0),
        keep: false,
    };
    let opts = crate::ev::window_exact::WalkOpts {
        sums_only: true,
        ..Default::default()
    };
    match fid {
        Fidelity::WindowExact => {
            crate::ev::window_exact::window_walk(p, &req, &opts, ws).dps_window
        }
        Fidelity::WindowFast | Fidelity::Steady => {
            crate::ev::window_fast::window_fast_with(p, &req, &opts, ws).dps_window
        }
    }
}

/// `ammo_window` (08 §10 tie-break) of a timeline: the shots of its first member's firing root within t_win.
pub(crate) fn ammo_of(p: &UnitPrep, t_win: f64) -> f64 {
    let Some(pos) = p.attacks.iter().position(|a| a.member) else {
        return 0.0;
    };
    p.firing.iter().find(|f| f.pos == pos).map_or(0.0, |f| {
        crate::ev::hit::ammo_window(&f.sched, p.attacks[pos].attack, t_win)
    })
}

/// The inputs a schedule reads (06 E-6.11; `schedule::ranged_schedule` and the melee schedule of 07 E-7.30): the
/// attack, its firing stats, roles, T-41 fraction and, for a melee attack, every input of the melee generator
/// (`schedule::melee::MeleeInputs`: the melee stats and the static Slash terms SC·w_SLA + φ_SLA and SD + SD_SLA that
/// the Relentless Combination events of 07 E-7.13b read).
#[derive(Debug, Clone, Copy, PartialEq)]
struct SchedKey {
    kernel: u64,
    attack: AttackIdx,
    firing: crate::resolve::FiringResolved,
    roles: wfd_model::AttackRoles,
    hit_fraction: f64,
    melee: Option<crate::schedule::melee::MeleeInputs>,
}

impl SchedKey {
    fn of(kernel: u64, ra: &ResolvedAttack) -> SchedKey {
        SchedKey {
            kernel,
            attack: ra.attack,
            firing: ra.firing,
            roles: ra.roles,
            hit_fraction: ra.hit_fraction,
            melee: crate::schedule::melee::MeleeInputs::of(ra),
        }
    }
}

/// The number of schedules a workspace keeps (most recently used first).
const SCHED_CACHE: usize = 8;

/// Per-thread scratch arrays of the kernel; no heap allocation in `score` and `bound` after warm-up (engine.md §13).
///
/// It is also the warning and error channel of the EV evaluations (contract review ENG-16): `Engine::ev`,
/// [`Kernel::score`] and [`Kernel::bound`] return plain values, so they report warnings (`ev.steady.no_convergence`,
/// `ev.approx.gate_split_limit`, `ttk.extrapolated`; engine.md §15) with [`Workspace::warn`] and an error (a schedule
/// over the event bound, `EngineError::ScheduleTooLong`) with [`Workspace::fail`], keeping the first error as
/// `McRng` does. A failed evaluation's value is meaningless (a score is [`Score::WORST`]); the caller drains the
/// channel with [`Workspace::check`] and [`Workspace::take_warnings`] (T17 puts the warnings into
/// `CalcReport.warnings`).
#[derive(Debug, Clone, Default)]
pub struct Workspace {
    scratch: Vec<f64>,
    warnings: Vec<Message>,
    error: Option<EngineError>,
    /// The kernel's cached schedules (T15c), most recently used first.
    schedules: Vec<(SchedKey, Arc<Schedule>)>,
    /// Cached steady cycles of 06 §10 (`schedule::ranged::steady_cycle`) by their inputs (T15c), most recently used
    /// first.
    cycles: Vec<(CycleKey, crate::schedule::ranged::SteadyCycle)>,
}

/// The inputs of `schedule::ranged::steady_cycle`: the compatibility flags of the stage context (the only part of the
/// context the 06 §10 walk reads: `schedule::ranged` reads no rules table), the attack, its roles and its firing
/// stats. The key holds values only (no address), so a workspace that outlives a bundle (a data reload in the server)
/// cannot return another bundle's cycle.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CycleKey {
    compat: wfd_model::CompatFlags,
    attack: AttackIdx,
    roles: wfd_model::AttackRoles,
    firing: crate::resolve::FiringResolved,
}

impl Workspace {
    /// An empty workspace (grows on first use).
    pub fn new() -> Self {
        Workspace::default()
    }

    /// The schedule of `ra` up to the horizon (`Engine::try_schedule`), from the cache of kernel `kernel` when its
    /// inputs were scheduled before.
    fn schedule(
        &mut self,
        kernel: u64,
        engine: &Engine,
        cs: &CompiledScenario,
        ra: &ResolvedAttack,
    ) -> Result<Arc<Schedule>, EngineError> {
        let key = SchedKey::of(kernel, ra);
        if let Some(i) = self.schedules.iter().position(|(k, _)| *k == key) {
            if i > 0 {
                let e = self.schedules.remove(i);
                self.schedules.insert(0, e);
            }
            return Ok(Arc::clone(&self.schedules[0].1));
        }
        let s = Arc::new(engine.try_schedule(cs, ra, cs.horizon)?);
        if self.schedules.len() >= SCHED_CACHE {
            self.schedules.pop();
        }
        self.schedules.insert(0, (key, Arc::clone(&s)));
        Ok(s)
    }

    /// `schedule::ranged::steady_cycle` (06 §10) of the attack, from the cache when its inputs were walked before
    /// (ruling 1 on T15a and T16: the period of the steady evaluation per scenario, not per call). T15c.
    pub fn steady_cycle(
        &mut self,
        ctx: &crate::StageCtx,
        attack: AttackIdx,
        roles: wfd_model::AttackRoles,
        f: &crate::resolve::FiringResolved,
    ) -> crate::schedule::ranged::SteadyCycle {
        let key = CycleKey {
            compat: ctx.compat,
            attack,
            roles,
            firing: *f,
        };
        if let Some(i) = self.cycles.iter().position(|(k, _)| *k == key) {
            if i > 0 {
                let e = self.cycles.remove(i);
                self.cycles.insert(0, e);
            }
            return self.cycles[0].1;
        }
        let c = crate::schedule::ranged::steady_cycle(ctx, attack, roles, f);
        if self.cycles.len() >= SCHED_CACHE {
            self.cycles.pop();
        }
        self.cycles.insert(0, (key, c));
        c
    }

    /// Scratch space of at least `n` values (for the owning task's walks).
    pub fn scratch(&mut self, n: usize) -> &mut [f64] {
        if self.scratch.len() < n {
            self.scratch.resize(n, 0.0);
        }
        &mut self.scratch[..n]
    }

    /// Records a warning of the current evaluation; an equal message already recorded is not repeated.
    pub fn warn(&mut self, m: Message) {
        if !self.warnings.contains(&m) {
            self.warnings.push(m);
        }
    }

    /// The warnings recorded since the last [`Workspace::take_warnings`].
    pub fn warnings(&self) -> &[Message] {
        &self.warnings
    }

    /// Takes the recorded warnings, in recording order.
    pub fn take_warnings(&mut self) -> Vec<Message> {
        std::mem::take(&mut self.warnings)
    }

    /// Records an error of the current evaluation; the first error is kept.
    pub fn fail(&mut self, e: EngineError) {
        if self.error.is_none() {
            self.error = Some(e);
        }
    }

    /// The recorded error, if any.
    pub fn error(&self) -> Option<&EngineError> {
        self.error.as_ref()
    }

    /// `Err` with the recorded error, which is cleared; `Ok` when none was recorded.
    pub fn check(&mut self) -> Result<(), EngineError> {
        match self.error.take() {
            None => Ok(()),
            Some(e) => Err(e),
        }
    }
}

// Exact comparisons are intended: the vectors' values are exact in binary and the kernel must agree with
// `Engine::ev` bit for bit.
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn workspace_grows_and_reuses() {
        let mut ws = Workspace::new();
        assert_eq!(ws.scratch(4).len(), 4);
        ws.scratch(4)[0] = 1.5;
        assert_eq!(ws.scratch(2).len(), 2);
        assert!((ws.scratch(2)[0] - 1.5).abs() < f64::EPSILON);
    }

    #[test]
    fn workspace_carries_warnings_and_the_first_error() {
        use wfd_model::message::EngineKey;
        let mut ws = Workspace::new();
        assert!(ws.check().is_ok());
        ws.warn(EngineKey::TtkExtrapolated.message());
        ws.warn(EngineKey::TtkExtrapolated.message());
        ws.warn(EngineKey::GateSplitLimit.message());
        assert_eq!(ws.warnings().len(), 2, "an equal warning is recorded once");
        ws.fail(EngineError::ScheduleTooLong { shots: 20_000_000 });
        ws.fail(EngineError::Cancelled);
        assert!(matches!(
            ws.error(),
            Some(EngineError::ScheduleTooLong { .. })
        ));
        assert!(matches!(
            ws.check(),
            Err(EngineError::ScheduleTooLong { .. })
        ));
        assert!(ws.check().is_ok(), "check clears the error");
        assert_eq!(ws.take_warnings().len(), 2);
        assert!(ws.warnings().is_empty());
    }

    /// The 00 §3.8 scenario (Braton Prime vs level-100 Steel Path Lancer) compiled to L2.
    fn braton() -> crate::ev::kernel::tests::Fixture {
        crate::ev::kernel::tests::Fixture::braton()
    }

    fn objective(metric: Metric, view: View, a: AttackIdx) -> ObjectiveSpec {
        ObjectiveSpec {
            metric,
            view,
            units: smallvec::smallvec![(
                EvalUnit {
                    attacks: smallvec::smallvec![a],
                    combined: false,
                },
                1.0
            )],
            window: 20.0,
        }
    }

    #[test]
    fn kernel_scores_agree_with_engine_ev() {
        // Kernel::score reads the functions Engine::ev reads on the unit UnitPrep::new prepares from the same compiled
        // build: equal values bit for bit, per metric (08 §10) and view.
        let f = braton();
        let e = Engine::new(f.gd.bundle());
        let a = f.cb.attacks[0];
        let views = [View::Armor, View::Health, View::Layered];
        let req = crate::ev::EvRequest {
            build: &f.cb,
            fidelity: Fidelity::WindowExact,
            views: &views,
            series_bin_s: 1.0,
            breakdown: false,
        };
        let unit = EvalUnit {
            attacks: smallvec::smallvec![a],
            combined: false,
        };
        let mut ws = Workspace::new();
        let ev = e.ev(&f.cs, &unit, &req, &mut ws);
        let x = f.cb.point();
        for (view, ve) in ev.views.iter().take(2) {
            let check = |m: Metric, want: f64| {
                let o = objective(m, *view, a);
                let k = e.kernel(&f.cs, &o);
                let mut ws = Workspace::new();
                for fid in [Fidelity::WindowExact, Fidelity::Steady] {
                    let s = k.score(&x, fid, &mut ws);
                    if m == Metric::DpsWindow && fid == Fidelity::Steady {
                        continue;
                    }
                    assert_eq!(s.band, 0);
                    assert_eq!(
                        s.primary.to_bits(),
                        want.to_bits(),
                        "{m:?} {view:?} {fid:?}"
                    );
                    assert!(s.tie < 0.0, "tie = −ammo_window");
                }
                assert!(ws.check().is_ok());
            };
            check(Metric::DpsWindow, ve.dps_window);
            check(Metric::DpsBurst, ve.dps_burst.unwrap());
            check(Metric::DpsSustained, ve.dps_sustained.unwrap());
            check(Metric::HitFresh, ve.hit_fresh);
            check(Metric::HitInfight, ve.hit_infight.unwrap());
        }
        // TTK on the layered view: E-8.26 band 0 with −T_EV, κ and −ammo_to_kill.
        let ttk = ev.views[2].1.ttk.as_ref().unwrap();
        let o = objective(Metric::Ttk, View::Layered, a);
        let k = e.kernel(&f.cs, &o);
        let s = k.score(&x, Fidelity::WindowExact, &mut ws);
        assert_eq!(s.band, 0);
        assert_eq!(s.primary, -ttk.seconds.unwrap());
        assert_eq!(s.tie, ttk.kappa.unwrap());
        assert_eq!(s.tie2, -ttk.ammo_to_kill.unwrap());
        // The weighted objective Σ w_u·M_u (08 §10).
        let mut o = objective(Metric::DpsWindow, View::Armor, a);
        o.units[0].1 = 0.5;
        o.units.push((unit.clone(), 2.0));
        let k = e.kernel(&f.cs, &o);
        let s = k.score(&x, Fidelity::WindowExact, &mut ws);
        assert!((s.primary - 2.5 * ev.views[0].1.dps_window).abs() <= 1e-9 * s.primary);
    }

    #[test]
    fn kernel_window_fast_is_within_the_budget() {
        // engine.md §7.2: WindowFast within ε = 0.5 % of WindowExact (225 shots: the node plan runs).
        let f = braton();
        let e = Engine::new(f.gd.bundle());
        let a = f.cb.attacks[0];
        let x = f.cb.point();
        let mut ws = Workspace::new();
        for view in [View::Armor, View::Health] {
            let o = objective(Metric::DpsWindow, view, a);
            let k = e.kernel(&f.cs, &o);
            let ex = k.score(&x, Fidelity::WindowExact, &mut ws).primary;
            let fa = k.score(&x, Fidelity::WindowFast, &mut ws).primary;
            let err = (fa - ex).abs() / ex;
            assert!(
                err <= crate::spec_constants::FAST_ERROR_EPS,
                "{view:?}: {fa} vs {ex} ({err})"
            );
        }
    }

    #[test]
    fn ttk_of_a_group_sum_is_an_error() {
        // 08 §10: the TTK metrics take exactly one unit with one timeline; a weighted sum (two units) or a T-22-off
        // group (one timeline per member) has no TTK: an error through the workspace (the optimizer's
        // `opt.failed.ttk_group_sum`), the score WORST, the bound too.
        let f = braton();
        let e = Engine::new(f.gd.bundle());
        let a = f.cb.attacks[0];
        let x = f.cb.point();
        let mut two_units = objective(Metric::Ttk, View::Layered, a);
        two_units.units.push(two_units.units[0].clone());
        let mut t22_off = objective(Metric::TtkNoarmor, View::Layered, a);
        t22_off.units[0].0.attacks.push(AttackIdx(1));
        for o in [&two_units, &t22_off] {
            let k = e.kernel(&f.cs, o);
            let n_tl: usize = k.statics().units.iter().map(|t| t.len()).sum();
            assert!(n_tl >= 2, "{o:?}");
            let mut ws = Workspace::new();
            assert_eq!(k.score(&x, Fidelity::WindowExact, &mut ws), Score::WORST);
            assert!(matches!(ws.check(), Err(EngineError::InvalidBuild(m)) if m.len() == 1));
            assert_eq!(k.bound(&x, &mut ws), Score::WORST);
            assert!(ws.check().is_err());
        }
    }

    #[test]
    #[should_panic(expected = "differs from the compiled scenario's window")]
    fn kernel_refuses_an_objective_window_other_than_the_scenarios() {
        let f = braton();
        let e = Engine::new(f.gd.bundle());
        let mut o = objective(Metric::DpsWindow, View::Armor, f.cb.attacks[0]);
        o.window = f.cs.window + 5.0;
        let _ = e.kernel(&f.cs, &o);
    }

    #[test]
    fn kernel_reports_a_schedule_over_the_bound() {
        // engine.md §15: a schedule over the event bound is an error through the workspace; the score is WORST.
        let f = braton();
        let e = Engine::new(f.gd.bundle());
        let mut cs = f.cs.clone();
        cs.horizon = 1e9;
        let o = objective(Metric::DpsWindow, View::Armor, f.cb.attacks[0]);
        let k = e.kernel(&cs, &o);
        let mut ws = Workspace::new();
        let s = k.score(&f.cb.point(), Fidelity::WindowExact, &mut ws);
        assert_eq!(s, Score::WORST);
        assert!(matches!(
            ws.check(),
            Err(EngineError::ScheduleTooLong { .. })
        ));
    }

    #[test]
    fn kernel_units_with_delayed_children_agree_with_engine_ev() {
        // R-T15a-12 (b), R-T15b-2: the kernel's units read `steady_build_unit` with the delayed children as Engine::ev
        // does: the Acceltra's rocket impact and its delayed explosion (06 E-6.24) alone, child-only (T-22 off, on the
        // root's schedule), combined (T-22) and summed (T-22 off), per metric, bit for bit.
        let gd = crate::resolve::tests::game_data();
        let mut inp = crate::resolve::tests::input(
            "data/fixtures/scenarios/braton_prime_lancer_l100_sp.json",
        );
        inp.build.weapon = wfd_model::StableKey(1207);
        inp.build.slots.clear();
        let (r, _) = gd.resolve(&inp).expect("the Acceltra resolves");
        let e = Engine::new(gd.bundle());
        let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
        let cb = e.compile_build(&cs, &r.build).expect("L2");
        assert!(cb.attacks.len() >= 2, "rocket impact and explosion");
        let (a0, a1) = (cb.attacks[0], cb.attacks[1]);
        let x = cb.point();
        let views = [View::Armor];
        let req = crate::ev::EvRequest {
            build: &cb,
            fidelity: Fidelity::WindowExact,
            views: &views,
            series_bin_s: 1.0,
            breakdown: false,
        };
        let mut ws = Workspace::new();
        for (attacks, combined) in [
            (vec![a0], false),
            (vec![a1], false),
            (vec![a0, a1], true),
            (vec![a0, a1], false),
        ] {
            let unit = EvalUnit {
                attacks: attacks.iter().copied().collect(),
                combined,
            };
            let ev = e.ev(&cs, &unit, &req, &mut ws);
            assert!(ws.check().is_ok());
            let ve = &ev.views[0].1;
            for (m, want) in [
                (Metric::DpsWindow, Some(ve.dps_window)),
                (Metric::DpsBurst, ve.dps_burst),
                (Metric::DpsSustained, ve.dps_sustained),
                (Metric::HitFresh, Some(ve.hit_fresh)),
            ] {
                let Some(want) = want else { continue };
                let o = ObjectiveSpec {
                    metric: m,
                    view: View::Armor,
                    units: smallvec::smallvec![(unit.clone(), 1.0)],
                    window: cs.window,
                };
                let k = e.kernel(&cs, &o);
                let s = k.score(&x, Fidelity::WindowExact, &mut ws);
                assert!(ws.check().is_ok());
                assert_eq!(
                    s.primary.to_bits(),
                    want.to_bits(),
                    "{m:?} {attacks:?} combined {combined}: {} vs {want}",
                    s.primary
                );
            }
        }
    }

    #[test]
    fn kohm_per_magazine_takes_the_pellet_mean() {
        // 08 §8.5, 06 E-6.18, §10.4 (the item T15b had no fixture for; CONTRACTS.md "Rulings on T15b" 6): the Kohm's
        // `dmg_per_mag` is N_mag·dmg_per_shot_η, the per-shot damage with the pellet mean η_pel·P_max of the steady
        // walked magazine (the pellet count spools from 0.1998·12 over 5 shots), not N_mag·dmg_per_shot at P_max.
        let f = crate::ev::kernel::tests::Fixture::load(
            "data/fixtures/scenarios/kohm_lancer_l100_sp.json",
        );
        assert_eq!(
            f.ra.firing.sched.kohm_max_pellets, 12,
            "the Kohm family's spooling attack"
        );
        let e = Engine::new(f.gd.bundle());
        let a = f.cb.attacks[0];
        let views = [View::Armor];
        let req = crate::ev::EvRequest {
            build: &f.cb,
            fidelity: Fidelity::WindowExact,
            views: &views,
            series_bin_s: 1.0,
            breakdown: false,
        };
        let unit = EvalUnit {
            attacks: smallvec::smallvec![a],
            combined: false,
        };
        let mut ws = Workspace::new();
        let ev = e.ev(&f.cs, &unit, &req, &mut ws);
        let ve = &ev.views[0].1;
        let per_shot = ve.per_shot.unwrap();
        let per_mag = ve.per_magazine.unwrap();
        // The same steady evaluation by hand: the burst view at P_max and the Kohm view at η_pel·P_max.
        let x = f.cb.point();
        let src = crate::ev::steady::AttackSource {
            engine: &e,
            cs: &f.cs,
            x: &x,
            attack: a,
        };
        let st = crate::ev::steady::steady_build_unit(
            &f.cx(),
            src,
            View::Armor,
            crate::ev::steady::UnitKids::NONE,
            &mut ws,
        )
        .unwrap();
        let eta_view = st.kohm_eta.as_ref().expect("the Kohm view");
        assert!(!eta_view.heat_pending && !st.burst.heat_pending);
        let n_mag = st.cycle.shots_per_mag;
        assert!(n_mag.is_finite() && n_mag > 1.0);
        let per_shot_eta = eta_view.dps / st.cycle.efr;
        assert!((per_shot - st.burst.dps / st.cycle.efr).abs() <= 1e-9 * per_shot);
        assert!(
            (per_mag - n_mag * per_shot_eta).abs() <= 1e-9 * per_mag,
            "{per_mag} vs {n_mag} × {per_shot_eta}"
        );
        // The pellet mean is below P_max and above the spool start: the magazine is worth less than N_mag full shots.
        let ratio = per_shot_eta / per_shot;
        assert!(
            ratio > 0.1998 && ratio < 1.0,
            "η-weighted per-shot ratio {ratio}"
        );
        assert!(per_mag < n_mag * per_shot);
    }

    #[test]
    fn melee_schedules_are_keyed_on_every_generator_input() {
        // 07 E-7.13b: with Relentless Combination the melee schedule's Slash events read SC·w_SLA + φ_SLA and
        // SD + SD_SLA of the attack (`schedule::melee::MeleeInputs`), so two points that differ only in SC and SD
        // must not share a cached schedule: the second point's score is the same on a warm workspace, on a fresh one
        // and through Engine::ev, bit for bit (AD-19: no dependence on what the thread evaluated before).
        use wfd_model::StatKey;
        let gd = crate::resolve::tests::game_data();
        let inp = crate::resolve::tests::input(
            "data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json",
        );
        let (mut r, _) = gd.resolve(&inp).expect("the Nikana resolves");
        r.scenario.eval.window_s = 10.0;
        r.scenario.eval.ttk_horizon_s = 10.0;
        let e = Engine::new(gd.bundle());
        let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
        let mut cb_a = e.compile_build(&cs, &r.build).expect("L2");
        let fixed = crate::stats::to_fixed;
        cb_a.sv[0].0[StatKey::ComboRc.index()] += fixed(1.0);
        let mut cb_b = cb_a.clone();
        cb_b.sv[0].0[StatKey::ScRel.index()] += fixed(3.0);
        cb_b.sv[0].0[StatKey::StatusDur.index()] += fixed(2.0);
        let a = cb_a.attacks[0];
        let o = ObjectiveSpec {
            metric: Metric::DpsWindow,
            view: View::Armor,
            units: smallvec::smallvec![(
                EvalUnit {
                    attacks: smallvec::smallvec![a],
                    combined: false,
                },
                1.0
            )],
            window: cs.window,
        };
        let k = e.kernel(&cs, &o);
        let mut warm = Workspace::new();
        let s_a = k.score(&cb_a.point(), Fidelity::WindowExact, &mut warm);
        let s_b = k.score(&cb_b.point(), Fidelity::WindowExact, &mut warm);
        let s_b_fresh = k.score(&cb_b.point(), Fidelity::WindowExact, &mut Workspace::new());
        assert!(warm.check().is_ok());
        assert_eq!(s_b.primary.to_bits(), s_b_fresh.primary.to_bits());
        let views = [View::Armor];
        let req = crate::ev::EvRequest {
            build: &cb_b,
            fidelity: Fidelity::WindowExact,
            views: &views,
            series_bin_s: 1.0,
            breakdown: false,
        };
        let mut ws = Workspace::new();
        let ev = e.ev(&cs, &o.units[0].0, &req, &mut ws);
        assert!(ws.check().is_ok());
        assert_eq!(s_b.primary.to_bits(), ev.views[0].1.dps_window.to_bits());
        // The inputs differ in the generator's Slash terms, so the two points hold two schedules.
        let ra = |cb: &crate::compile::CompiledBuild| e.resolve(&cs, cb, a);
        assert_ne!(
            SchedKey::of(k.id, &ra(&cb_a)),
            SchedKey::of(k.id, &ra(&cb_b))
        );
        assert!(s_a.primary > 0.0);
    }

    #[test]
    fn objective_attacks_are_the_units_members_once() {
        let unit = |a: &[u8], combined| EvalUnit {
            attacks: a.iter().map(|i| AttackIdx(*i)).collect(),
            combined,
        };
        let o = ObjectiveSpec {
            metric: Metric::DpsWindow,
            view: View::Armor,
            units: smallvec::smallvec![(unit(&[0, 2], true), 1.0), (unit(&[2], false), 0.5)],
            window: 20.0,
        };
        assert_eq!(o.attacks().as_slice(), &[AttackIdx(0), AttackIdx(2)]);
    }
}
