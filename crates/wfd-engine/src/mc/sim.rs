//! One pass of one run (08 E-8.18): the event loop over the schedule with the phases of 03 §7.1, draws per E-8.16 and
//! E-8.17, the T-41 hit draw first, damage per view (pass V) or routed (passes L, L0). Owner: T16.
//!
//! # Structure
//!
//! [`Prepared`] holds what every run of one evaluation shares (engine.md §8.1): the unit's attacks with their live
//! resolutions ([`crate::mc::live`]), the firing schedules (06 E-6.11, 07 E-7.30; the schedule never depends on a
//! draw), the child links, the hashed fixed mechanic ids of E-8.16 and their `"dup/"` forms. [`Pass`] runs one pass of
//! one run on its own [`McState`] and [`McRng`] (08 §6.4: every pass and both view timelines of pass V use the same
//! keys, so the same anchors see the same draws):
//!
//! - the event heap is keyed `(τ̂, phase, sub_key, seq)` (08 §4.3): shots are inserted lazily from each schedule in
//!   hit-time order; delayed children and lingering ticks of a shot (06 §9.3, E-6.25) are their own `Child` events;
//!   P1 holds the stack, single-status and condition expiries, the thaw, the ragdoll end, the Heat strip steps, the
//!   on/off switches and the reload starts (class (b) gains "on reload", `reset_on` counters; 06 §5.9); P2 the DoT tick groups (ELE/GAS grouped at processing time, 03 E-3.5), Heat pulses and Blast
//!   fuses ordered by their oldest proc's creation number; P3 the Heat episode end; P4 a shot with its steps a-d
//!   (03 §7.1);
//! - P4a evaluates each instance of the shot against σ_S (CD-04): the shot's `ms_pellets` (× the Kohm base pellets
//!   n_k) and the T-41 `hit_frac` draws of its projectiles, the sniper counter of the shot (06 E-6.16: every instance
//!   of the shot, its children included, uses M_snp after the shot), then per instance the live resolution (a melee
//!   strike recomposed with its stance physical bonus, 07 §7.2), the rolls of 02 4.8 (`crit_roll`, `crit_vig`,
//!   `sc_count`, `sc_type`), the weapon side of 00 E-12 with the CO count of σ_S^{<j} (04 E-4.1), the mechanics
//!   (`mc_before`, `mc_instance`, the instance contract of `crate::instance`), the enemy side once per view (pass V)
//!   or the routing (passes L, L0; a layer-scoped term resolved per layer), and the derived hits after their parent
//!   (a Melee Duplicate copy evaluated as the next instance with the `"dup/"` ids); then the children of the shot
//!   (06 E-6.24: counts not thinned by T-41 except for headshot-only children). A Slam-typed stance entry does
//!   nothing; a Volatile explosion exists with its `glaive_volatile` draw (07 §7.1, E-7.36);
//! - P4b applies the shot's procs in instance order (`status::apply`), each Magnetic break proc of a layer broken in
//!   P4a right after the procs of the instance that broke it, then the condition gains; P4c lands the zero-delay ELE,
//!   GAS and break ticks; P4d detonates DoTs after a `dot_detonate` instance (03 E-3.14). Every Blast host hit is
//!   followed by Xata's Whisper's detonation extra hit (04 E-4.13a); a Slash proc of a melee instance and each of its
//!   ticks roll Relentless Combination (07 E-7.13b).
//!
//! Melee combo and sniper combo are attacker state read only by instances, so they advance lazily to each hit's time
//! (07 E-7.14 expiry, E-7.15 regeneration, E-7.16 heavy spend at the heavy's execution time; 06 E-6.16 decays), which
//! is exact for every read.
//!
//! What the simulator does not model yet is listed in CONTRACTS.md "T16" (known gaps).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, AttackRoles, Bundle, CoBehaviour, CoFlags, CrowdControl, DamageType, EnemyFlags,
    Layer, N_DT, N_ST, StatusType, TriggerId, View,
};

use crate::compile::conditions::{CondKind, StackCond};
use crate::compile::{CompiledBuild, CompiledScenario};
use crate::enemy::{
    HitTerms, InstanceClass, LayeredHit, TargetStateView, adapt_res, adaptation_of,
    instance_on_layer_types_with, route_layered,
};
use crate::error::EngineError;
use crate::instance::{
    DerivedHit, Instance, InstanceKind, InstanceOutcome, ProcApply, ProcOutcome, TierOutcome,
};
use crate::mc::events::{Anchor, McEvent, McEventKind, McSink, Phase, SubKey};
use crate::mc::keys::{MechanicId, rng_mech};
use crate::mc::live::{LiveAttack, LiveCache, Res, VarCtx, cond_value};
use crate::mc::parity::ParityHit;
use crate::mc::rng::McRng;
use crate::mc::state::{CondState, McState, SwitchState};
use crate::mechanics;
use crate::outputs::SourceKind;
use crate::resolve::crit::{crit_chance, crit_factor};
use crate::resolve::{ChildLink, HitPart, ResolvedAttack};
use crate::schedule::{MeleeKind, Schedule, ShotFlags, ShotRec, grid};
use crate::spec_constants::{MC_SHIELD_GATE_FACTOR, MC_SHIELD_REGEN_GAP_S, TIME_GRID_PER_S};
use crate::status::apply::{self, Applied, ApplyCtx};
use crate::status::distinct::{self, SeqCount};
use crate::status::dot::{self, InducingHit, ProcSnapshot, is_damaging, tick_mult};
use crate::status::heat::{self, InheritInputs};
use crate::status::magnetic_break::BreakSource;
use crate::status::rules::{cap_for, cold_cd, live_sc, punc_cc};
use crate::status::{HitWeaponSide, blast};
use crate::{EvalCtx, StageCtx};

// ---------------------------------------------------------------------------------------------------------------
// Prepared data shared by every run

/// The hashed fixed mechanic ids of 08 E-8.16/E-8.17 the simulator itself draws with (the mechanics draw their own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdSet {
    /// `"hit_frac"` (T-41).
    pub hit_frac: MechanicId,
    /// `"ms_pellets"` (02 E-2.2, E-2.3; shot level).
    pub ms_pellets: MechanicId,
    /// `"crit_roll"` (02 E-2.6).
    pub crit_roll: MechanicId,
    /// `"crit_vig"` (02 E-2.6, Vigilante).
    pub crit_vig: MechanicId,
    /// `"sc_count"` (02 E-2.12).
    pub sc_count: MechanicId,
    /// `"sc_type"` (02 E-2.12, E-2.13).
    pub sc_type: MechanicId,
    /// `"combo_acc"` (07 E-7.13).
    pub combo_acc: MechanicId,
    /// `"combo_curse"` (07 E-7.13).
    pub combo_curse: MechanicId,
    /// `"combo_rc"` (07 E-7.13b, Relentless Combination).
    pub combo_rc: MechanicId,
    /// `"glaive_volatile"` (07 E-7.36: a Volatile explosion exists with Bernoulli(p_vol)).
    pub glaive_volatile: MechanicId,
}

impl IdSet {
    /// The ids of the names with `prefix` (`""` or `"dup/"`, 08 E-8.16).
    pub fn with_prefix(prefix: &str) -> IdSet {
        let id = |n: &str| MechanicId(rng_mech(&format!("{prefix}{n}")));
        IdSet {
            hit_frac: id("hit_frac"),
            ms_pellets: id("ms_pellets"),
            crit_roll: id("crit_roll"),
            crit_vig: id("crit_vig"),
            sc_count: id("sc_count"),
            sc_type: id("sc_type"),
            combo_acc: id("combo_acc"),
            combo_curse: id("combo_curse"),
            combo_rc: id("combo_rc"),
            glaive_volatile: id("glaive_volatile"),
        }
    }
}

/// One attack of the unit (its own instances, or a parent whose shots carry the unit's children).
#[derive(Debug, Clone)]
pub struct AttackPrep {
    /// The live resolution of the attack.
    pub live: LiveAttack,
    /// The attack's instances belong to the unit (08 §4.1: per-unit quantities range over its own attacks only).
    pub member: bool,
    /// The weapon class of 05 E-5.20 (`InstanceClass.melee`): an attack of a melee weapon.
    pub melee: bool,
    /// The attack's own instances are radial (role RADIAL; 02 E-2.10 radial branch).
    pub radial: bool,
    /// A HELD attack: one merged instance per beam tick (CD-10, 02 E-2.3).
    pub beam: bool,
    /// The attack detonates DoTs (role DOT_DETONATE, 03 E-3.14).
    pub dot_detonate: bool,
    /// The Evensong trait (03 E-3.2).
    pub evensong: bool,
    /// T-41 pellet hit fraction f_a.
    pub hit_fraction: f64,
    /// M_dps of 05 E-5.22 for the attack.
    pub m_dps: f64,
    /// The weapon's forced crowd control on the attack (R-T14-4; none in the bundle yet).
    pub forced_cc: SmallVec<[CrowdControl; 1]>,
}

/// One child link of a firing schedule (06 E-6.23-E-6.25).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkPrep {
    /// The link.
    pub link: ChildLink,
    /// Position of the child attack in [`Prepared::attacks`].
    pub pos: usize,
}

/// One firing schedule of the unit with the indexes the run loop needs.
#[derive(Debug, Clone)]
pub struct FiringPrep {
    /// Position of the firing attack in [`Prepared::attacks`].
    pub pos: usize,
    /// The schedule (06 E-6.11, 07 E-7.30), identical for EV and MC.
    pub sched: Schedule,
    /// Shot indices in (hit time on the grid, index) order: the lazy insertion order.
    pub order: Vec<u32>,
    /// Per shot index: its `Schedule.children` entries.
    pub children: Vec<SmallVec<[u32; 2]>>,
    /// The child links of the firing attack, in link order (each after its parent link).
    pub links: SmallVec<[LinkPrep; 4]>,
    /// Per `Schedule.children` entry: its link index.
    pub link_of: Vec<Option<u8>>,
}

/// What every run of one MC evaluation shares (engine.md §8.1).
#[derive(Debug)]
pub struct Prepared<'a> {
    /// The bundle.
    pub b: &'a Bundle,
    /// The compiled scenario.
    pub cs: &'a CompiledScenario,
    /// Rules and compat flags.
    pub ctx: StageCtx<'a>,
    /// The attacks the unit evaluates or fires.
    pub attacks: Vec<AttackPrep>,
    /// The firing schedules.
    pub firing: Vec<FiringPrep>,
    /// t_win and its grid value.
    pub t_win: f64,
    /// t̂_win (µs).
    pub t_win_us: i64,
    /// t_ttk_max (s).
    pub ttk_max: f64,
    /// t̂_ttk_max (µs).
    pub ttk_us: i64,
    /// Series bin width b̂ (µs) and count K (08 §8.1).
    pub bin_us: i64,
    /// K = ceil(t_win/b).
    pub n_bins: usize,
    /// The plain and `"dup/"` fixed ids.
    pub ids: [IdSet; 2],
    /// The health-threshold fractions of `StateVar::HealthBelow`, in table order (05 E-5.25).
    pub thresholds: SmallVec<[f64; 4]>,
    /// The view value of a health-threshold predicate (08 §4.5: 1 under `all_max`, 0 otherwise).
    pub health_view_value: f64,
    /// Record parity hits (08 §8.8): requested and t_win an integer ("for integer t_win only").
    pub parity: bool,
    /// The attack whose parity rows the unit reports (08 §8.8 "computed per attack"): the unit's first member, the
    /// firing attack of a combined family; the rows of another member come from its own unit.
    pub parity_attack: Option<AttackIdx>,
    /// Accumulate the per-source breakdowns (08 §8.2; `McRequest.breakdown`).
    pub breakdown: bool,
}

impl<'a> Prepared<'a> {
    /// Prepares the unit `attacks` (the first fires, engine.md §1 `EvalUnit`) of the compiled build `cb`: live
    /// resolutions, the schedules of the firing attacks up to the horizon, the child links. A member attack that is a
    /// child is scheduled through its root (06 E-6.23; 08 §9: a child is never evaluated without its parent's
    /// schedule). `EngineError::ScheduleTooLong` beyond the event bound.
    pub fn new(
        b: &'a Bundle,
        cs: &'a CompiledScenario,
        cb: &CompiledBuild,
        members: &[AttackIdx],
        series_bin_s: f64,
        parity: bool,
    ) -> Result<Prepared<'a>, EngineError> {
        let ctx = StageCtx::new(&b.rules, cs.profile);
        let engine = crate::Engine::new(b);
        let mut attacks: Vec<AttackPrep> = Vec::new();
        let pos_of = |attacks: &mut Vec<AttackPrep>, a: AttackIdx| -> usize {
            if let Some(p) = attacks.iter().position(|x| x.live.attack == a) {
                return p;
            }
            let live = LiveAttack::of_build(b, cs, &ctx, cb, a);
            attacks.push(attack_prep(b, cs, &ctx, live, false));
            attacks.len() - 1
        };
        for a in members {
            let p = pos_of(&mut attacks, *a);
            attacks[p].member = true;
        }
        // Firing attacks: the members that are no child of another member's link; a child-only member brings its
        // root.
        let mut roots: SmallVec<[AttackIdx; 2]> = SmallVec::new();
        for a in members {
            let root = root_of(cs, cb, &engine, *a);
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        let mut firing = Vec::new();
        for root in roots {
            let pos = pos_of(&mut attacks, root);
            let ra = attacks[pos].live.base.ra;
            let sched = engine.try_schedule(cs, &ra, cs.horizon)?;
            let mut order: Vec<u32> = (0..sched.shots.len() as u32).collect();
            order.sort_by_key(|i| (grid(sched.shots[*i as usize].hit), *i));
            let mut children = vec![SmallVec::new(); sched.shots.len()];
            for (e, c) in sched.children.iter().enumerate() {
                if let Some(v) = children.get_mut(c.parent as usize) {
                    v.push(e as u32);
                }
            }
            let si = &ra.firing.sched;
            let mut links: SmallVec<[LinkPrep; 4]> = SmallVec::new();
            for l in si.children.iter().take(usize::from(si.n_children)) {
                let p = pos_of(&mut attacks, l.attack);
                links.push(LinkPrep { link: *l, pos: p });
            }
            let link_of = sched
                .children
                .iter()
                .map(|c| {
                    let root_attack = sched
                        .shots
                        .get(c.parent as usize)
                        .map_or(root, |s| s.attack);
                    links
                        .iter()
                        .position(|l| l.link.attack == c.attack && l.link.root == root_attack)
                        .or_else(|| links.iter().position(|l| l.link.attack == c.attack))
                        .and_then(|i| u8::try_from(i).ok())
                })
                .collect();
            firing.push(FiringPrep {
                pos,
                sched,
                order,
                children,
                links,
                link_of,
            });
        }
        Ok(Prepared::assemble(
            b,
            cs,
            ctx,
            attacks,
            firing,
            series_bin_s,
            parity,
        ))
    }

    /// The prepared data from attacks and schedules built by the caller (unit tests: hand-made resolved attacks and
    /// schedules; every attack with `member` set is evaluated).
    pub fn assemble(
        b: &'a Bundle,
        cs: &'a CompiledScenario,
        ctx: StageCtx<'a>,
        attacks: Vec<AttackPrep>,
        firing: Vec<FiringPrep>,
        series_bin_s: f64,
        parity: bool,
    ) -> Prepared<'a> {
        let t_win = cs.window;
        let bin = if series_bin_s > 0.0 {
            series_bin_s
        } else {
            t_win.max(1.0)
        };
        let bin_us = grid(bin).max(1);
        let t_win_us = grid(t_win);
        let n_bins = (((t_win_us + bin_us - 1) / bin_us).max(1)) as usize;
        let parity_attack = attacks.iter().find(|a| a.member).map(|a| a.live.attack);
        let thresholds = cs
            .state_vars
            .vars
            .iter()
            .filter_map(|v| match v {
                crate::state::StateVar::HealthBelow(x) => Some(*x),
                _ => None,
            })
            .collect();
        Prepared {
            b,
            cs,
            ctx,
            attacks,
            firing,
            t_win,
            t_win_us,
            ttk_max: cs.ttk_max,
            ttk_us: grid(cs.ttk_max),
            bin_us,
            n_bins,
            ids: [IdSet::with_prefix(""), IdSet::with_prefix("dup/")],
            thresholds,
            health_view_value: if cs.mode == wfd_model::ConditionMode::AllMax {
                1.0
            } else {
                0.0
            },
            parity: parity && t_win_us % (TIME_GRID_PER_S as i64) == 0,
            parity_attack,
            breakdown: true,
        }
    }

    /// The position of an attack in [`Prepared::attacks`].
    pub fn pos(&self, a: AttackIdx) -> Option<usize> {
        self.attacks.iter().position(|x| x.live.attack == a)
    }
}

/// The per-attack facts of [`AttackPrep`] from its static resolution.
pub fn attack_prep(
    b: &Bundle,
    cs: &CompiledScenario,
    ctx: &StageCtx,
    live: LiveAttack,
    member: bool,
) -> AttackPrep {
    let ra = &live.base.ra;
    let atk = cs.weapon.weapon.attacks.get(ra.attack.idx());
    let evensong = atk.is_some_and(crate::status::rules::is_evensong);
    let roles = ra.roles;
    let rate = if ra.firing.fire_rate.is_finite() {
        ra.firing.fire_rate
    } else {
        0.0
    };
    let phi = &cs.enemy.phi[Layer::HP.index()];
    let w0: wfd_model::DamageVec = std::array::from_fn(|t| {
        ra.ratio_q[t] * ra.base_total * (1.0 + ra.a) * (1.0 + ra.faction) * ra.g
    });
    let m_dps = crate::enemy::dps_multiplier(
        &b.rules,
        &cs.enemy,
        crate::enemy::dps_input(&w0, phi, 1.0, rate, ra.ms.max(1.0)),
    );
    let _ = ctx;
    AttackPrep {
        member,
        melee: ra.melee.is_some(),
        radial: roles.contains(AttackRoles::RADIAL),
        beam: ra.firing.trigger == wfd_model::Trigger::Held,
        dot_detonate: roles.contains(AttackRoles::DOT_DETONATE),
        evensong,
        hit_fraction: cs
            .hit_fraction
            .get(ra.attack.idx())
            .copied()
            .unwrap_or(ra.hit_fraction),
        m_dps,
        forced_cc: SmallVec::new(),
        live,
    }
}

/// The firing attack whose schedule holds the instances of `a` (06 E-6.23: the root of its child chain, or `a`).
fn root_of(
    cs: &CompiledScenario,
    cb: &CompiledBuild,
    engine: &crate::Engine,
    a: AttackIdx,
) -> AttackIdx {
    for x in &cb.attacks {
        if *x == a {
            continue;
        }
        let ra = engine.resolve(cs, cb, *x);
        let si = &ra.firing.sched;
        if si
            .children
            .iter()
            .take(usize::from(si.n_children))
            .any(|l| l.attack == a)
        {
            return *x;
        }
    }
    a
}

// ---------------------------------------------------------------------------------------------------------------
// Pass kinds and outputs

/// Which pass of 08 §6.4 runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassKind {
    /// Pass V: the non-depleting views of one status timeline (`og_present` true for the `overguard` view's, 08 §4.5).
    View {
        /// `og_present` of the timeline.
        og: bool,
    },
    /// Pass L (layered, `armor_ignored` false) or L0 (armor ignored, the parity TTK of D-802).
    Layered {
        /// arm_t = 1 (pass L0).
        armor_ignored: bool,
    },
}

/// The landed damage of one view of one run (08 §8.1-§8.3, §8.7).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewRun {
    /// The view.
    pub view: Option<View>,
    /// Damage landed at τ ≤ t_win.
    pub landed: f64,
    /// Damage landed after t_win by procs applied at or before t_win (08 §4.6).
    pub pending: f64,
    /// Landed damage per series bin.
    pub bins: Vec<f64>,
    /// Landed damage per breakdown source (attack, source), in order of first appearance; the direct damage per type
    /// is in `direct` until [`ViewRun::flush`] moves it here.
    pub breakdown: Vec<((AttackIdx, SourceKind), f64)>,
    /// Direct damage per attack and final type (08 §8.2), accumulated densely.
    pub direct: SmallVec<[(AttackIdx, [f64; N_DT]); 2]>,
    /// Parity hits (08 §8.8), when requested.
    pub parity: Vec<ParityHit>,
}

impl ViewRun {
    /// Moves the dense direct sums into `breakdown` (end of the pass).
    pub fn flush(&mut self) {
        for (a, v) in std::mem::take(&mut self.direct) {
            for (i, x) in v.iter().enumerate() {
                if *x != 0.0 {
                    self.add_source((a, SourceKind::Direct(DamageType::ALL[i])), *x);
                }
            }
        }
    }

    fn add_direct(&mut self, a: AttackIdx, types: &wfd_model::DamageVec) {
        let row = match self.direct.iter().position(|(x, _)| *x == a) {
            Some(i) => &mut self.direct[i].1,
            None => {
                self.direct.push((a, [0.0; N_DT]));
                let n = self.direct.len() - 1;
                &mut self.direct[n].1
            }
        };
        for (r, x) in row.iter_mut().zip(types) {
            *r += x;
        }
    }

    fn add_source(&mut self, key: (AttackIdx, SourceKind), x: f64) {
        match self.breakdown.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => *v += x,
            None => self.breakdown.push((key, x)),
        }
    }
}

/// The TTK record of a layered pass (08 E-8.20).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtkPass {
    /// Kill time, +∞ when no kill by t_ttk_max.
    pub ttk: f64,
    /// Shots whose P4 ran up to and including the kill.
    pub shots: u32,
    /// Σ of their costs.
    pub ammo: f64,
    /// Damage dealt by source up to the kill.
    pub breakdown: Vec<((AttackIdx, SourceKind), f64)>,
    /// 05 §10.5: the shield-regeneration gap condition was met.
    pub shield_regen: bool,
}

/// What one pass of one run produced.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PassOut {
    /// Pass V: one entry per view of the timeline.
    pub views: Vec<ViewRun>,
    /// Crit-tier counts of the direct instances in the window (index min(k, 7); 08 §8.4).
    pub crit_hist: [u64; wfd_model::N_TIER_BINS],
    /// Per bin and status: ∫ 1{n_s ≥ 1} dt (s).
    pub uptime: Vec<[f64; N_ST]>,
    /// Per bin and status: ∫ n_s dt (s).
    pub stacks: Vec<[f64; N_ST]>,
    /// Layered passes.
    pub ttk: Option<TtkPass>,
    /// Rolled procs per status of the member instances in the window, and the procs the mechanics added (TV-08-23
    /// counts; 08 §8.3 support).
    pub procs: [u64; N_ST],
    /// Procs added by the mechanics (Encumber, Internal Bleeding …) per status.
    pub mech_procs: [u64; N_ST],
    /// The timeline records, when requested (08 §8.9).
    pub timeline: Option<crate::mc::timeline::TimelineLog>,
    /// Per-instance proc statistics, when requested ([`Pass::diagnose`]).
    pub diag: Option<Diag>,
    /// Events processed (heap pops; the throughput measure of `benches/mc.rs`).
    pub events: u64,
}

/// Per-instance proc statistics of a pass (the Monte Carlo cross-checks of 02 §9, TV-02-22, TV-02-25, TV-02-26):
/// over the member instances (not extra hits) and their shots.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diag {
    /// Instances.
    pub n: u64,
    /// Shots (proc events).
    pub shots: u64,
    /// Instances that carry at least one delivered proc of s (own and the mechanics' at the instance's anchor).
    pub any: [u64; N_ST],
    /// Shots with at least one delivered own (rolled or forced) proc of s.
    pub shot_own: [u64; N_ST],
    /// Shots with at least one delivered proc of s.
    pub shot_any: [u64; N_ST],
    /// Delivered procs of s (all sources).
    pub procs: [u64; N_ST],
    /// Per mechanic (`MechInst::index`): procs per status, their Σ c_k and Σ b·c_k.
    pub mech: Vec<(u16, [u64; N_ST], f64, f64)>,
    /// Per mechanic: shots in which it added at least one proc.
    pub mech_shots: Vec<(u16, u64)>,
}

// ---------------------------------------------------------------------------------------------------------------
// The heap

/// A heap entry: the event, ordered by its key (smallest first through `Reverse`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct HeapEv(McEvent);

impl Eq for HeapEv {}

impl PartialOrd for HeapEv {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapEv {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp_key(&other.0)
    }
}

/// What a damaging proc carries besides its snapshot: the class of its inducing instance (05 E-5.20 inheritance),
/// its source, the parity hit it credits (08 §4.6), the anchor of its inducing instance (the `"xd/"` draws of a
/// Xata's Whisper detonation extra hit, 08 E-8.16; Relentless Combination, 07 E-7.13b), the grid time it was applied
/// (pending damage: procs applied at or before t_win, 08 §4.6) and the SC of its inducing instance (04 E-4.13a: the
/// detonation extra hit's Void roll).
#[derive(Debug, Clone, Copy, PartialEq)]
struct ProcMeta {
    class: InstanceClass,
    source: AttackIdx,
    owner: Option<u32>,
    anchor: Anchor,
    t_us: i64,
    sc: f64,
}

impl ProcMeta {
    /// The metadata of a proc whose inducing instance is unknown (a defensive default: no owner, applied at 0).
    fn unknown(source: AttackIdx, anchor: Anchor) -> ProcMeta {
        ProcMeta {
            class: InstanceClass {
                radial: false,
                melee: None,
                tick: true,
                ms_att: 1.0,
            },
            source,
            owner: None,
            anchor,
            t_us: 0,
            sc: 0.0,
        }
    }
}

/// One proc waiting for P4b of the current shot.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pending {
    p: ProcApply,
    meta: ProcMeta,
}

/// A damage instance ready for the enemy side: its weapon side per type (crit and G applied), its class and terms.
#[derive(Debug, Clone, Copy)]
struct Dmg<'v> {
    /// The weapon side on the health layer (health, armor and layered-health damage).
    w: wfd_model::DamageVec,
    /// The weapon side on the shield layer (`w` unless a layer-scoped term differs there).
    w_sh: wfd_model::DamageVec,
    /// The same weapon side on the overguard layer (its own composition q^OG, × M_OG).
    w_og: wfd_model::DamageVec,
    class: InstanceClass,
    part_index: usize,
    part_dr: f64,
    gate: f64,
    status_instance: bool,
    attack: AttackIdx,
    source: SourceKind,
    m_dps: f64,
    vuln: &'v [wfd_model::DamageVec; Layer::N],
    strips: crate::enemy::ArmorStrips,
    /// The share of the damage that is pending when it lands after t_win (08 §4.6: damage of procs applied at or
    /// before t_win): 0 for a direct instance or an extra hit of one, the share of such procs for status damage.
    pending_frac: f64,
}

/// V = 1 on every layer and type (a source without a resolved attack).
static NEUTRAL_VULN: [wfd_model::DamageVec; Layer::N] = [[1.0; N_DT]; Layer::N];

/// The view damage of one instance: per view, the total and the per-type values (direct breakdown).
type ViewDamage = SmallVec<[f64; 4]>;

// ---------------------------------------------------------------------------------------------------------------
// The pass

/// One pass of one run (08 E-8.18).
pub struct Pass<'p, 'r> {
    p: &'p Prepared<'p>,
    kind: PassKind,
    /// The views evaluated by this timeline (pass V).
    views: SmallVec<[View; 4]>,
    st: McState,
    rng: McRng<'r>,
    cache: &'r mut LiveCache,
    heap: BinaryHeap<Reverse<HeapEv>>,
    seq: u64,
    app_seq: u64,
    /// Per firing schedule: the next position in its `order`.
    cursor: Vec<usize>,
    /// DoT slab metadata (index of `McState.dots`).
    dot_meta: Vec<Option<ProcMeta>>,
    /// Heat pool and Blast fuse metadata by application number.
    proc_meta: HashMap<u64, ProcMeta>,
    /// The attack whose proc froze the target (03 E-3.11 thaw source).
    frozen_source: AttackIdx,
    /// Pending event times already pushed (dedupe): Heat pulse, Heat end, strip step.
    heat_pulse_at: Option<i64>,
    heat_end_at: Option<i64>,
    strip_at: Option<i64>,
    /// Delayed children of a shot: (firing, entry) → the instance indices that exist (06 E-6.24 with the gates).
    child_insts: HashMap<(u8, u32), DelayedChildren>,
    /// Live melee combo (07 §6): next heavy record to execute, the M_h of the current heavy, the regeneration start.
    heavy_next: usize,
    heavy_m: f64,
    regen: Option<(i64, f64)>,
    /// Sniper combo: grid time of the previous counted shot (06 E-6.16).
    sniper_prev: Option<i64>,
    sniper_m: f64,
    /// Last time the uptime integral reached.
    t_int: i64,
    /// Layered pass: alive, kill time, shot and ammo counts, last instance time (05 §10.5).
    killed: Option<i64>,
    shots_done: u32,
    ammo_done: f64,
    last_hit_us: Option<i64>,
    out: PassOut,
    /// Parity hit index of the instance being processed (its procs credit it).
    cur_owner: Option<u32>,
    /// Timeline recording (08 §8.9): the view and the hit limit.
    tl: Option<(View, u32)>,
    /// The caps of 03 E-3.2 per attack position, without and with `og_present` (computed once per pass).
    caps_cache: [Vec<Option<[u8; N_ST]>>; 2],
    /// The step of 03 §7.1 being processed: where a layer break's Magnetic break proc goes and when its m = 0 tick
    /// lands.
    step: Step,
    /// Layer breaks of the current instance in P4a (03 §7.1 P4b: their break procs come after the procs of the
    /// instance that broke the layer; [`Pass::flush_breaks`] moves them to the shot's context).
    pending_breaks: SmallVec<[Layer; 2]>,
    /// σ of the current event before its first state change: the stack counts, and the effective armor for the last
    /// strips and layered flag asked. Valid until the event changes the state: reset at each event and when P4b
    /// starts (P4a never changes the stacks or the armor, 03 §7.1), so every instance of a shot reads σ_S from here.
    sigma: Option<[u8; N_ST]>,
    sigma_armor: Option<(crate::enemy::ArmorStrips, bool, f64)>,
    /// The parents of pending `Spawned` events (R-T14-1): event seq → (attack position, the parent's outcome, the
    /// `McSink.g_mult` the spawning mechanic saw when it emitted tick 0).
    spawned: HashMap<u64, (usize, InstanceOutcome<'p>, f64)>,
    /// Statuses delivered by the current shot (diagnostic) and the mechanics that added procs in it.
    diag_shot: ([bool; N_ST], SmallVec<[u16; 4]>, [bool; N_ST]),
}

/// The delayed child instances of one schedule-children record: their indices p·K_c + q and the M_snp of their shot
/// (06 E-6.16).
type DelayedChildren = (SmallVec<[u32; 8]>, f64);

/// The rolled facts of an instance that its per-layer weapon sides reuse ([`Pass::layer_side`]).
struct LayerRoll<'a> {
    rec: &'a ShotRec,
    pellet: u32,
    b: f64,
    kind: InstanceKind,
    k: u32,
    any: bool,
    part: HitPart,
    g_mult: f64,
}

/// The step of 03 §7.1 a pass is in (only P4a, P4b and P4c change what a layer break does).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// P1-P3 (a break proc is created and its m = 0 tick lands at once, 03 §7.1 P2).
    Other,
    /// P4a: the instances of a shot (a break proc waits for the procs of the instance that broke the layer).
    P4a,
    /// P4b: the procs of a shot (a break proc is created at once; its m = 0 tick lands in step c).
    P4b,
    /// P4c: the zero-delay ticks (a break proc is created at once and its m = 0 tick lands next, still in c).
    P4c,
}

/// The result of one instance's rolls and weapon side (P4a).
#[derive(Debug, Clone, Copy)]
struct Rolled {
    k: u32,
    c: f64,
    procs: [u8; N_ST],
    any_delivered: bool,
    w1: HitWeaponSide,
    seed1: f64,
    seed_g: f64,
    sc: f64,
    part: HitPart,
}

impl<'p, 'r> Pass<'p, 'r> {
    /// A pass of run `run` under `seed` (08 E-8.16 key), reusing the worker's ordinal table and cache.
    pub fn new(
        p: &'p Prepared<'p>,
        kind: PassKind,
        views: &[View],
        seed: u64,
        run: u32,
        ordinals: &'r mut crate::mc::rng::OrdinalTable,
        cache: &'r mut LiveCache,
    ) -> Self {
        let cs = p.cs;
        let mut st = McState {
            conditions: vec![CondState::default(); cs.conditions.len()],
            switches: vec![SwitchState::default(); cs.conditions.len()],
            og_view: matches!(kind, PassKind::View { og: true }),
            ..McState::default()
        };
        let t_end = match kind {
            PassKind::View { .. } => p.t_win_us,
            PassKind::Layered { .. } => p.ttk_us,
        };
        apply::init_external(&mut st, &cs.external, cs.enemy.immune, t_end);
        if let PassKind::Layered { .. } = kind {
            st.pools = cs.enemy.layered_pools(0.0, 0.0);
        }
        st.cursor = SmallVec::from_elem(0, p.firing.len());
        // 07 E-7.15: a fresh run starts at Initial Combo (08 §4.4).
        if let Some(m) = p.attacks.iter().find_map(|a| a.live.base.ra.melee) {
            st.combo.count = m.initial_combo.floor();
        }
        let tl_view = None;
        let mut pass = Pass {
            p,
            kind,
            views: views.iter().copied().collect(),
            st,
            rng: McRng::new(seed, run, ordinals),
            cache,
            heap: BinaryHeap::new(),
            seq: 0,
            app_seq: 0,
            cursor: vec![0; p.firing.len()],
            dot_meta: Vec::new(),
            proc_meta: HashMap::new(),
            frozen_source: AttackIdx(0),
            heat_pulse_at: None,
            heat_end_at: None,
            strip_at: None,
            child_insts: HashMap::new(),
            heavy_next: 0,
            heavy_m: 1.0,
            regen: None,
            sniper_prev: None,
            sniper_m: 1.0,
            t_int: 0,
            killed: None,
            shots_done: 0,
            ammo_done: 0.0,
            last_hit_us: None,
            out: PassOut {
                views: views
                    .iter()
                    .map(|v| ViewRun {
                        view: Some(*v),
                        bins: vec![0.0; p.n_bins],
                        ..ViewRun::default()
                    })
                    .collect(),
                uptime: vec![[0.0; N_ST]; p.n_bins],
                stacks: vec![[0.0; N_ST]; p.n_bins],
                ..PassOut::default()
            },
            cur_owner: None,
            tl: tl_view,
            diag_shot: ([false; N_ST], SmallVec::new(), [false; N_ST]),
            spawned: HashMap::new(),
            caps_cache: [vec![None; p.attacks.len()], vec![None; p.attacks.len()]],
            step: Step::Other,
            pending_breaks: SmallVec::new(),
            sigma: None,
            sigma_armor: None,
        };
        if matches!(kind, PassKind::Layered { .. }) {
            pass.out.ttk = Some(TtkPass {
                ttk: f64::INFINITY,
                ..TtkPass::default()
            });
        }
        if pass.heat_live_external() {
            pass.push_heat_events();
        }
        pass
    }

    /// Records the per-instance proc statistics ([`Diag`]).
    pub fn diagnose(&mut self) {
        self.out.diag = Some(Diag::default());
    }

    /// Changes the run state before the pass starts (tests: a target ragdolled for the whole pass, 02 E-2.13a).
    pub fn with_state(mut self, f: impl FnOnce(&mut McState)) -> Self {
        f(&mut self.st);
        self
    }

    /// Records the timeline of view `view` (08 §8.9) up to `limit` parent hits.
    pub fn record_timeline(&mut self, view: View, limit: u32) {
        self.tl = Some((view, limit));
        self.out.timeline = Some(crate::mc::timeline::TimelineLog::default());
    }

    fn heat_live_external(&self) -> bool {
        self.st.heat.live
    }

    fn horizon_us(&self) -> i64 {
        match self.kind {
            PassKind::View { .. } => self.p.t_win_us,
            PassKind::Layered { .. } => self.p.ttk_us,
        }
    }

    fn layered(&self) -> bool {
        matches!(self.kind, PassKind::Layered { .. })
    }

    fn og_present(&self) -> bool {
        match self.kind {
            PassKind::View { og } => og,
            PassKind::Layered { .. } => self.st.pools.og > 0.0,
        }
    }

    // ---- events ----

    fn push(
        &mut self,
        t_us: i64,
        phase: Phase,
        sub_key: SubKey,
        kind: McEventKind,
        anchor: Anchor,
    ) {
        self.seq += 1;
        self.heap.push(Reverse(HeapEv(McEvent {
            t: t_us as f64 / TIME_GRID_PER_S,
            t_us,
            phase,
            sub_key,
            seq: self.seq,
            kind,
            anchor,
        })));
    }

    fn push_next_shot(&mut self, f: usize) {
        let fp = &self.p.firing[f];
        let Some(&i) = fp.order.get(self.cursor[f]) else {
            return;
        };
        self.cursor[f] += 1;
        let rec = &fp.sched.shots[i as usize];
        let t = grid(rec.hit);
        // 08 E-8.1a: a shot belongs to the view pass iff its instances land by t_win; the layered passes run to
        // t_ttk_max.
        if t > self.horizon_us() {
            return;
        }
        let a = rec.attack;
        self.push(
            t,
            Phase::Shot,
            SubKey::shot(a, rec.index, None),
            McEventKind::Shot {
                attack: AttackIdx(u8::try_from(f).unwrap_or(u8::MAX)),
                shot: i,
            },
            Anchor {
                a: u16::from(a.0),
                i: rec.index,
                j: 0,
            },
        );
    }

    /// Runs the pass (08 E-8.18): the per-run phase draws of the switches, then the event loop to the stop rule of
    /// the pass. Fails with the first RNG range error (E-8.16).
    pub fn run(mut self) -> Result<PassOut, EngineError> {
        self.start()?;
        while self.step()? {}
        self.finish()
    }

    /// 08 E-8.18 start: the per-run switch phases, the first shot of each schedule, the reload events.
    fn start(&mut self) -> Result<(), EngineError> {
        self.start_switches()?;
        for f in 0..self.p.firing.len() {
            self.push_next_shot(f);
        }
        self.push_reloads();
        Ok(())
    }

    /// Processes the next event; `false` when the pass's stop rule holds.
    fn step(&mut self) -> Result<bool, EngineError> {
        let Some(Reverse(HeapEv(ev))) = self.heap.pop() else {
            return Ok(false);
        };
        {
            if self.layered() && (ev.t_us > self.p.ttk_us || self.killed.is_some()) {
                return Ok(false);
            }
            self.out.events += 1;
            self.sigma = None;
            self.sigma_armor = None;
            self.integrate(ev.t_us);
            self.st.t_us = ev.t_us;
            match ev.kind {
                McEventKind::Shot { attack, shot } => {
                    let f = usize::from(attack.0);
                    self.push_next_shot(f);
                    self.shot(f, shot, &ev)?;
                }
                McEventKind::Child {
                    attack,
                    entry,
                    tick,
                } => {
                    self.child_event(usize::from(attack.0), entry, tick, &ev)?;
                }
                McEventKind::Expiry { status, id } => self.expiry(status, id, ev.t_us),
                McEventKind::FrozenEnd => self.frozen_end(ev.t_us),
                McEventKind::RagdollEnd => {
                    if self.st.ragdoll_until == Some(ev.t_us) {
                        self.st.ragdoll_until = None;
                    }
                }
                McEventKind::HeatStrip => {
                    if self.strip_at == Some(ev.t_us) {
                        self.strip_at = None;
                        heat::step_strip(&mut self.st.heat, ev.t_us);
                        self.push_heat_events();
                    }
                }
                McEventKind::ConditionExpiry { cond } => self.cond_expiry(cond, ev.t_us),
                McEventKind::Switch { cond } => self.switch(cond, ev.t_us),
                McEventKind::DotTick { id } => self.dot_tick(id, ev.sub_key.0, ev.t_us)?,
                McEventKind::HeatPulse => self.heat_pulse(ev.t_us)?,
                McEventKind::HeatEnd => {
                    if self.heat_end_at == Some(ev.t_us) {
                        self.heat_end_at = None;
                        if self.st.heat.live && self.st.heat.t_exp == ev.t_us {
                            heat::end(&mut self.st.heat, ev.t_us);
                            if let Some(log) = self.out.timeline.as_mut() {
                                log.heat_end(ev.t);
                            }
                            self.push_heat_events();
                        }
                    }
                }
                McEventKind::BlastFuse { id } => self.blast_fuse(u64::from(id), ev.t_us)?,
                McEventKind::MagneticBreakTick { id } => {
                    self.dot_tick(id, ev.sub_key.0, ev.t_us)?;
                }
                McEventKind::ComboExpiry | McEventKind::SniperDecay => {}
                McEventKind::Spawned { mech, .. } => self.spawned_tick(mech, &ev)?,
                McEventKind::Reload { firing, reload } => {
                    self.reload(usize::from(firing), reload, &ev)?;
                }
            }
            self.rng.check()?;
        }
        Ok(true)
    }

    /// 08 E-8.18 stop: the uptime integrals to the end, the pending sums, the TTK record.
    fn finish(mut self) -> Result<PassOut, EngineError> {
        let end = match self.kind {
            PassKind::View { .. } => self.p.t_win_us,
            PassKind::Layered { .. } => self.killed.unwrap_or(self.p.ttk_us),
        };
        self.integrate(end);
        for v in &mut self.out.views {
            v.flush();
        }
        if let Some(t) = self.out.ttk.as_mut() {
            t.shots = self.shots_done;
            t.ammo = self.ammo_done;
            if let Some(k) = self.killed {
                t.ttk = k as f64 / TIME_GRID_PER_S;
            }
        }
        Ok(self.out)
    }

    /// The uptime integrals of 08 §8.3 from the last event time to `t` (view pass, inside [0, t_win]).
    fn integrate(&mut self, t: i64) {
        if self.layered() {
            return;
        }
        let end = t.min(self.p.t_win_us);
        if end <= self.t_int {
            self.t_int = self.t_int.max(t.min(self.p.t_win_us));
            return;
        }
        // The state at the event's start: a shot's σ_S, which its instances read in P4a (`Pass::sigma`).
        let counts = distinct::stack_counts(&self.st);
        self.sigma = Some(counts);
        // A status with live stacks is present (03 E-3.12); the presence rule decides the others (Heat's episode,
        // Frozen).
        let mut any = false;
        let present: [bool; N_ST] = std::array::from_fn(|i| {
            let s = StatusType::ALL[i];
            let x = (counts[i] > 0 && s != StatusType::HEA) || distinct::present(&self.st, s);
            any |= x || counts[i] > 0;
            x
        });
        if !any {
            self.t_int = end;
            return;
        }
        let mut a = self.t_int;
        while a < end {
            let k = ((a / self.p.bin_us) as usize).min(self.p.n_bins - 1);
            let bin_end = if k + 1 == self.p.n_bins {
                end
            } else {
                ((k as i64 + 1) * self.p.bin_us).min(end)
            };
            let dt = (bin_end - a) as f64 / TIME_GRID_PER_S;
            for i in 0..N_ST {
                if present[i] {
                    self.out.uptime[k][i] += dt;
                }
                self.out.stacks[k][i] += f64::from(counts[i]) * dt;
            }
            a = bin_end;
        }
        self.t_int = end;
    }

    // ---- switches and conditions (04 E-4.8, 08 E-8.18 start) ----

    /// The reload starts of every firing schedule up to the pass horizon (`McEventKind::Reload`), when a class (b)
    /// condition exists to read them.
    fn push_reloads(&mut self) {
        let p = self.p;
        if !p
            .cs
            .conditions
            .iter()
            .any(|c| matches!(c.kind, CondKind::Stacks(_)))
        {
            return;
        }
        let horizon = self.horizon_us();
        for (f, fp) in p.firing.iter().enumerate() {
            for (r, rec) in fp.sched.reloads.iter().enumerate() {
                let t = grid(rec.start);
                if t > horizon {
                    continue;
                }
                self.push(
                    t,
                    Phase::Transitions,
                    SubKey::NONE,
                    McEventKind::Reload {
                        firing: u8::try_from(f).unwrap_or(u8::MAX),
                        reload: u32::try_from(r).unwrap_or(u32::MAX),
                    },
                    Anchor {
                        a: u16::from(rec.attack.0),
                        i: rec.index,
                        j: Anchor::RELOAD_J,
                    },
                );
            }
        }
    }

    /// A reload starts (06 §5.9; 04 E-4.8): the class (b) conditions whose gain trigger is `on_reload` (or
    /// `on_reload_from_empty` when the HUD counter is 0) gain at the reload anchor with their chance draw, after their
    /// event filters hold on the reloading schedule's last shot before the reload; `reset_on` counters of a reload
    /// event count it first (Hata-Satya, Strun Incarnon Blazing Barrel, 04 §5).
    fn reload(&mut self, f: usize, r: u32, ev: &McEvent) -> Result<(), EngineError> {
        let p = self.p;
        let Some(fp) = p.firing.get(f) else {
            return Ok(());
        };
        let Some(rl) = fp.sched.reloads.get(r as usize) else {
            return Ok(());
        };
        let fires = |t: &TriggerId| match t {
            TriggerId::OnReload => true,
            TriggerId::OnReloadFromEmpty => rl.from_empty,
            _ => false,
        };
        let last = fp
            .sched
            .shots
            .partition_point(|s| grid(s.fire) <= ev.t_us)
            .checked_sub(1)
            .map(|k| &fp.sched.shots[k]);
        for (id, c) in p.cs.conditions.iter().enumerate() {
            let CondKind::Stacks(sc) = &c.kind else {
                continue;
            };
            if let Some(m) = &sc.stacks
                && let Some(rs) = &m.reset_on
                && fires(&rs.on)
            {
                mechanics::conditions::reset_event(&mut self.st.conditions[id], m);
            }
            if !gain_trigger(&sc.gain).is_some_and(|t| fires(&t)) {
                continue;
            }
            let holds = last.is_none_or(|rec| {
                let vx = make_vx(
                    p,
                    &self.st,
                    self.layered(),
                    self.sniper_m,
                    rec,
                    ev.t_us,
                    0,
                    InstanceKind::Direct,
                    None,
                );
                filter_holds(&sc.gain, &vx, p.cs)
            });
            if holds {
                self.cond_gain(u16::try_from(id).unwrap_or(u16::MAX), ev.anchor, ev.t_us)?;
            }
        }
        Ok(())
    }

    /// 08 E-8.18 start: the random phase φ ~ U[0, T) of every class (c)/(u) on/off process, drawn at the per-run anchor
    /// with `"eff/<key>/phase"`; the switch is on during [φ + kT, φ + kT + on). The on-time and period are those of
    /// the compiled condition (`CondKind::Switch`): a user uptime's period follows the provisional rule of T13b
    /// (`compile/conditions.rs`, R-T13b-1), the one place the spec round's outcome will change.
    fn start_switches(&mut self) -> Result<(), EngineError> {
        self.rng.set_anchor(Anchor {
            a: 0,
            i: Anchor::RUN_I,
            j: Anchor::RUN_J,
        })?;
        for (id, c) in self.p.cs.conditions.iter().enumerate() {
            let CondKind::Switch { on, period } = c.kind else {
                continue;
            };
            let (on_us, period_us) = switch_cycle(on, period);
            if period_us <= 0 {
                continue;
            }
            let u = self.rng.next_u(MechanicId(rng_mech(&format!(
                "eff/{}/phase",
                c.key.as_str()
            ))));
            let phase = ((u * period_us as f64).floor() as i64).min(period_us - 1);
            let s = &mut self.st.switches[id];
            s.phase_us = phase;
            s.period_us = period_us;
            s.on_us = on_us;
            s.on = switch_on_at(s, 0);
            let next = next_switch(s, 0);
            if let Some(t) = next {
                self.push_switch(id, t);
            }
        }
        Ok(())
    }

    fn push_switch(&mut self, id: usize, t: i64) {
        if t > self.horizon_us() {
            return;
        }
        self.push(
            t,
            Phase::Transitions,
            SubKey::NONE,
            McEventKind::Switch {
                cond: u16::try_from(id).unwrap_or(u16::MAX),
            },
            Anchor::default(),
        );
    }

    fn switch(&mut self, cond: u16, t: i64) {
        let id = usize::from(cond);
        let Some(s) = self.st.switches.get_mut(id) else {
            return;
        };
        s.on = switch_on_at(s, t);
        let next = next_switch(s, t);
        if let Some(n) = next {
            self.push_switch(id, n);
        }
    }

    fn cond_expiry(&mut self, cond: u16, t: i64) {
        let id = usize::from(cond);
        let Some(CondKind::Stacks(sc)) = self.p.cs.conditions.get(id).map(|c| &c.kind) else {
            return;
        };
        let Some(m) = &sc.stacks else { return };
        let st = &mut self.st.conditions[id];
        if mechanics::conditions::next_expiry(st) != Some(t) {
            return;
        }
        mechanics::conditions::expire(st, m, t);
        if let Some(n) = mechanics::conditions::next_expiry(st) {
            self.push_cond_expiry(cond, n);
        }
    }

    fn push_cond_expiry(&mut self, cond: u16, t: i64) {
        if t > self.horizon_us() {
            return;
        }
        self.push(
            t,
            Phase::Transitions,
            SubKey::NONE,
            McEventKind::ConditionExpiry { cond },
            Anchor::default(),
        );
    }

    // ---- P1 expiries ----

    fn expiry(&mut self, s: StatusType, id: u32, t: i64) {
        if let Some(slot) = distinct::single_slot(s) {
            let k = slot as usize;
            if self.st.single[k].is_some_and(|x| x.until_us == t && x.seq as u32 == id) {
                self.st.single[k] = None;
            }
            return;
        }
        let seq = u64::from(id);
        if self.st.stacks[s.index()]
            .iter()
            .any(|e| e.seq == seq && e.t_expire_us == t)
        {
            apply::expire(&mut self.st, s, seq);
        }
    }

    fn frozen_end(&mut self, t: i64) {
        if self.st.frozen_until != Some(t) {
            return;
        }
        let cx = self.apply_ctx(self.frozen_source, false);
        let new = apply::thaw(&cx, &mut self.st, t, &mut self.app_seq, self.frozen_source);
        for e in new {
            self.push_expiry(StatusType::COL, e.seq, e.t_expire_us);
        }
    }

    fn push_expiry(&mut self, s: StatusType, seq: u64, t: i64) {
        if t == i64::MAX {
            return;
        }
        self.push(
            t,
            Phase::Transitions,
            SubKey::NONE,
            McEventKind::Expiry {
                status: s,
                id: seq as u32,
            },
            Anchor::default(),
        );
    }

    // ---- application context ----

    /// The caps of 03 E-3.2 for procs of attack `a` in this view or pass (`cap_for` with the Evensong rule), computed
    /// once per pass and `og_present` state.
    fn caps(&mut self, a: AttackIdx) -> [u8; N_ST] {
        let og = self.og_present();
        match self.p.pos(a) {
            Some(i) => {
                if let Some(c) = self.caps_cache[usize::from(og)][i] {
                    return c;
                }
                let ap = &self.p.attacks[i];
                let ra = &ap.live.base.ra;
                let c: [u8; N_ST] = std::array::from_fn(|k| {
                    cap_for(
                        &self.p.ctx,
                        ra,
                        &self.p.cs.enemy,
                        StatusType::ALL[k],
                        og,
                        ap.evensong,
                    )
                });
                self.caps_cache[usize::from(og)][i] = Some(c);
                c
            }
            None => {
                if og {
                    self.p.cs.enemy.caps_og
                } else {
                    self.p.cs.enemy.caps
                }
            }
        }
    }

    fn apply_ctx(&mut self, a: AttackIdx, rag_before: bool) -> ApplyCtx<'p> {
        let en = &self.p.cs.enemy;
        let inherit = self
            .p
            .pos(a)
            .map(|i| {
                let ra = &self.p.attacks[i].live.base.ra;
                InheritInputs {
                    v: ra.status.heat_inherit,
                    f_inh: ra.status.heat_inherit_faction,
                }
            })
            .unwrap_or_default();
        let caps = self.caps(a);
        ApplyCtx {
            stage: self.p.ctx,
            caps,
            immune: en.immune,
            no_freeze: en.flags.contains(EnemyFlags::NO_FREEZE),
            ragdoll_immune: apply::ragdoll_immune(
                en.flags.contains(EnemyFlags::CC_IMMUNE),
                self.og_present(),
            ),
            rag_before,
            heat_inherit: inherit,
        }
    }

    // ---- P4: shots ----

    /// Advances the live melee combo to `t` (07 E-7.14 expiry, E-7.15 regeneration, E-7.16 heavy executions). The
    /// heavy executions at `t` itself are P4 events: `heavies_at_t` false leaves them for the shot (a P2 event at `t`,
    /// 03 §7.1).
    fn combo_to(&mut self, f: usize, t: i64, heavies_at_t: bool) {
        let Some(m) = self.p.attacks[self.p.firing[f].pos].live.base.ra.melee else {
            return;
        };
        let ic = m.initial_combo.floor();
        let heavies = self.p.firing[f]
            .sched
            .melee
            .as_ref()
            .map_or(&[][..], |tr| &tr.heavies[..]);
        loop {
            let exec = heavies
                .get(self.heavy_next)
                .map(|h| (grid(h.exec), h.tennokai))
                .filter(|(e, _)| *e < t || (heavies_at_t && *e == t));
            let exp = self.st.combo.expires_us.filter(|e| *e <= t);
            match (exec, exp) {
                (Some((e, tk)), x) if x.is_none_or(|x| e <= x) => {
                    self.regen_to(e, ic, m.ic_regen);
                    let c = self.st.combo.count;
                    self.heavy_m = crate::resolve::melee::combo_mult(c, m.k_tier, m.m_cap);
                    if !tk {
                        self.st.combo.count = (m.heavy_eff * c).floor();
                    }
                    self.st.combo.expires_us = combo_timer(e, m.combo_dur);
                    self.regen = (self.st.combo.count < ic).then_some((e, self.st.combo.count));
                    self.heavy_next += 1;
                }
                (_, Some(x)) => {
                    self.regen_to(x, ic, m.ic_regen);
                    if self.st.combo.count > ic {
                        self.st.combo.count = ic;
                    }
                    self.st.combo.expires_us = None;
                }
                _ => break,
            }
        }
        self.regen_to(t, ic, m.ic_regen);
    }

    fn regen_to(&mut self, t: i64, ic: f64, rate: f64) {
        if let Some((t0, c0)) = self.regen {
            let c = (c0 + rate * (t - t0) as f64 / TIME_GRID_PER_S)
                .floor()
                .min(ic);
            if c > self.st.combo.count {
                self.st.combo.count = c;
            }
            if self.st.combo.count >= ic {
                self.regen = None;
            }
        }
    }

    /// 06 E-6.16 decays before a shot at `t` and its M_snp after its `hits` projectiles; T-12 fixes M_snp.
    fn sniper(&mut self, ra: &ResolvedAttack, t: i64, hits: u32) {
        let Some(s) = ra.firing.sched.sniper else {
            self.sniper_m = 1.0;
            return;
        };
        if let Some(x) = s.fixed {
            self.sniper_m = x;
            return;
        }
        if !s.aiming {
            self.sniper_m = 1.0;
            return;
        }
        let d = grid(s.reset).max(1);
        let mut c = u64::from(self.st.sniper_combo);
        if let Some(prev) = self.sniper_prev {
            let n = ((t - prev) / d).max(0) as u64;
            c = c.saturating_sub(n);
        }
        c = if hits == 0 {
            c.saturating_sub(1)
        } else {
            c + u64::from(hits)
        };
        self.st.sniper_combo = u32::try_from(c).unwrap_or(u32::MAX);
        self.sniper_prev = Some(t);
        self.sniper_m = crate::schedule::sniper_combo_mult(c, s.min);
    }

    fn shot(&mut self, f: usize, i: u32, ev: &McEvent) -> Result<(), EngineError> {
        if self.killed.is_some() {
            return Ok(());
        }
        let p = self.p;
        let fp = &p.firing[f];
        let rec = &fp.sched.shots[i as usize];
        let Some(pos) = p.pos(rec.attack) else {
            return Ok(());
        };
        // 07 §7.1, OQ-710: a Slam-typed stance entry (weight 0) keeps its strike slot in the schedule but has no
        // single-target damage, gain or procs: no draw, no instance.
        if rec.melee.is_some_and(|m| m.kind == MeleeKind::SlamPart) || rec.weight <= 0.0 {
            return Ok(());
        }
        let ap = &p.attacks[pos];
        let t = ev.t_us;
        self.combo_to(f, t, true);
        let ra0 = &ap.live.base.ra;
        let a = u16::from(rec.attack.0);
        // 07 E-7.36: a Volatile explosion (expected weight p_vol < 1 in the schedule) exists with Bernoulli(p_vol),
        // drawn with `glaive_volatile` at the anchor of its glaive throw hit (08 E-8.16 melee draws).
        if rec.weight < 1.0 {
            let throw = volatile_throw(&fp.sched.shots, i as usize);
            let anchor = throw.map_or(
                Anchor {
                    a,
                    i: rec.index,
                    j: 0,
                },
                |r| Anchor {
                    a: u16::from(r.attack.0),
                    i: r.index,
                    j: 0,
                },
            );
            self.rng.set_anchor(anchor)?;
            if !draw_bernoulli(&mut self.rng, p.ids[0].glaive_volatile, rec.weight) {
                return Ok(());
            }
        }
        // Shot-level draws (j = 0xFFFF): the pellet count (02 E-2.2, with the Kohm base pellets n_k of 06 E-6.18:
        // MS0_k = n_k, `ShotRec.pellets`) or the merged beam count (E-2.3).
        self.rng.set_anchor(Anchor {
            a,
            i: rec.index,
            j: Anchor::SHOT_LEVEL_J,
        })?;
        let gunblade = rec.melee.is_some_and(|m| m.gunblade_pellets);
        let n = if ra0.melee.is_some() && !gunblade {
            1
        } else {
            let base = if rec.melee.is_none() {
                rec.pellets.max(0.0)
            } else {
                1.0
            };
            draw_floor_bernoulli(&mut self.rng, p.ids[0].ms_pellets, ra0.ms.max(0.0) * base)
        };
        let (n_inst, beams) = if ap.beam { (1, n) } else { (n, 1) };
        let out_of_range = ra0.firing.sched.out_of_range;
        // The T-41 hit draws of every projectile first (keyed by the projectile's anchor, so their place in the
        // processing order changes no draw): the sniper counter of 06 E-6.16 counts the projectiles that hit, and every
        // instance of the shot (pellets, children, DoT seeds) uses M_snp of the count after the shot.
        let mut hit_pellets: SmallVec<[u32; 8]> = SmallVec::new();
        if !out_of_range {
            for j in 0..n_inst {
                let anchor = instance_anchor(a, rec.index, j)?;
                if ap.hit_fraction < 1.0 {
                    self.rng.set_anchor(anchor)?;
                    if !draw_bernoulli(&mut self.rng, p.ids[0].hit_frac, ap.hit_fraction) {
                        continue;
                    }
                }
                hit_pellets.push(j);
            }
        }
        self.sniper(ra0, t, hit_pellets.len() as u32);
        let mut ctx = ShotCtx::new(self, rec, t);
        ctx.parent_shot = true;
        self.step = Step::P4a;
        // Pellets (P4a) in order.
        if ap.member {
            let kind = if ap.radial || rec.flags.contains(ShotFlags::RADIAL) {
                InstanceKind::Radial
            } else {
                InstanceKind::Direct
            };
            for j in hit_pellets.iter().copied() {
                if self.killed.is_some() {
                    break;
                }
                let anchor = instance_anchor(a, rec.index, j)?;
                self.rng.set_anchor(anchor)?;
                self.instance(&mut ctx, pos, rec, anchor, kind, j, f64::from(beams), ev)?;
            }
        }
        // Children of the shot (06 E-6.24): those at the shot's hit time are instances of S after its pellets; the
        // delayed ones are their own events.
        if !out_of_range {
            self.children_of_shot(&mut ctx, f, i, n_inst, &hit_pellets, ev)?;
        }
        if self.layered() {
            self.shots_done += 1;
            self.ammo_done += rec.cost;
        }
        self.finish_shot(ctx, t, ev)
    }

    /// The child instances of shot `i` (06 E-6.23-E-6.25; 08 E-8.0): per link, the parent instances it hangs off
    /// (a first-level link: every projectile of the shot, `n_proj` = p_i, or the shot itself; a grandchild: every
    /// instance of its parent link) and, for each, the copies q < K_c, giving the instance indices p·K_c + q; then the
    /// inline ones (same time) or the delayed events. The gates of E-6.24: a headshot-only link exists only for parent
    /// instances that hit (T-41: the projectiles in `hit`; for a grandchild, the parent child instances whose own
    /// `hit_frac` draw succeeds) and a part with the headshot flag; the stun gate of [`child_gate`]. The counts are not
    /// thinned by the parent's T-41 fraction otherwise (06 E-6.24): each child instance draws its own `hit_frac`.
    #[allow(clippy::too_many_arguments)]
    fn children_of_shot(
        &mut self,
        ctx: &mut ShotCtx,
        f: usize,
        i: u32,
        n_proj: u32,
        hit: &[u32],
        ev: &McEvent,
    ) -> Result<(), EngineError> {
        let p = self.p;
        let fp = &p.firing[f];
        let entries = fp.children.get(i as usize).cloned().unwrap_or_default();
        if entries.is_empty() {
            return Ok(());
        }
        let rec = &fp.sched.shots[i as usize];
        let root_pos = p.pos(rec.attack).unwrap_or(fp.pos);
        let root_part = p.attacks[root_pos].live.base.ra.part.direct;
        let stunnable = !p.cs.enemy.flags.contains(EnemyFlags::CC_IMMUNE) && !self.og_present();
        // Per link: the instance indices p·K_c + q of this shot (a grandchild's p is its parent's instance index).
        let mut link_idx: SmallVec<[SmallVec<[u32; 8]>; 4]> =
            SmallVec::from_elem(SmallVec::new(), fp.links.len());
        let t_shot = grid(rec.hit);
        for e in entries {
            let c = &fp.sched.children[e as usize];
            let Some(li) = fp.link_of.get(e as usize).copied().flatten() else {
                continue;
            };
            let l = fp.links[usize::from(li)];
            let count = c.count.max(0.0).round() as u32;
            let parent_stun = l
                .link
                .parent
                .and_then(|pl| fp.links.get(usize::from(pl)))
                .is_some_and(|q| q.link.needs_stun);
            let gate_ok = child_gate(
                c.headshot_gate,
                c.stun_gate,
                parent_stun,
                root_part.headshot,
                stunnable,
            );
            let parents: SmallVec<[u32; 8]> = if !gate_ok {
                SmallVec::new()
            } else {
                match l.link.parent {
                    None if l.link.per_projectile => {
                        if c.headshot_gate {
                            hit.iter().copied().collect()
                        } else {
                            (0..n_proj).collect()
                        }
                    }
                    None => {
                        // One per shot (hitscan or HELD parent), whatever the T-41 draws; none when the shot fired no
                        // projectile, or for a headshot-only child when none hit.
                        if n_proj == 0 || (c.headshot_gate && hit.is_empty()) {
                            SmallVec::new()
                        } else {
                            smallvec::smallvec![0]
                        }
                    }
                    Some(pl) => {
                        let par = link_idx.get(usize::from(pl)).cloned().unwrap_or_default();
                        let pl_link = fp.links.get(usize::from(pl));
                        match pl_link {
                            Some(q) if c.headshot_gate && q.link.lingering.is_none() => {
                                let pa = &p.attacks[q.pos];
                                let mut kept = SmallVec::new();
                                for jj in par {
                                    if self.child_hits(pa, rec.index, jj)? {
                                        kept.push(jj);
                                    }
                                }
                                kept
                            }
                            _ => par,
                        }
                    }
                }
            };
            let lingering = l.link.lingering.is_some();
            let mut idx: SmallVec<[u32; 8]> = SmallVec::new();
            for pp in parents.iter().copied() {
                for q in 0..count {
                    let jj = pp.saturating_mul(count).saturating_add(q);
                    // 08 E-8.0: j < 0xFF00; a lingering child p·K_c + q < 255 (its ticks put m in the low byte).
                    if jj >= 0xFF00 || (lingering && jj >= 0xFF) {
                        return Err(EngineError::RngIndexRange {
                            what: "child instance index p·K_c + q".into(),
                            value: u64::from(jj),
                        });
                    }
                    idx.push(jj);
                }
            }
            if let Some(x) = link_idx.get_mut(usize::from(li)) {
                *x = idx.clone();
            }
            if idx.is_empty() {
                continue;
            }
            if lingering && c.times.len() > 256 {
                return Err(EngineError::RngIndexRange {
                    what: "lingering tick index m".into(),
                    value: c.times.len() as u64 - 1,
                });
            }
            let mut delayed = false;
            for (m, time) in c.times.iter().enumerate() {
                let tm = grid(*time);
                if tm == t_shot {
                    if p.attacks[l.pos].member {
                        for jj in &idx {
                            self.child_instance(ctx, l.pos, rec, *jj, m as u32, lingering, ev)?;
                        }
                    }
                } else if tm <= self.horizon_us() {
                    delayed = true;
                    self.push(
                        tm,
                        Phase::Shot,
                        SubKey::shot(rec.attack, rec.index, Some(c.attack)),
                        McEventKind::Child {
                            attack: AttackIdx(u8::try_from(f).unwrap_or(u8::MAX)),
                            entry: e,
                            tick: u16::try_from(m).unwrap_or(u16::MAX),
                        },
                        Anchor {
                            a: u16::from(c.attack.0),
                            i: rec.index,
                            j: 0,
                        },
                    );
                }
            }
            if delayed {
                self.child_insts
                    .insert((u8::try_from(f).unwrap_or(u8::MAX), e), (idx, ctx.sniper_m));
            }
        }
        Ok(())
    }

    /// Whether the (non-lingering) child instance `jj` of attack `pa` of shot `i` hits the target: its T-41 `hit_frac`
    /// draw, the first draw of that mechanic at its anchor (08 E-8.17), read without taking it so that the instance
    /// draws the same value when it is processed.
    fn child_hits(&mut self, pa: &AttackPrep, i: u32, jj: u32) -> Result<bool, EngineError> {
        if pa.hit_fraction >= 1.0 {
            return Ok(true);
        }
        if pa.hit_fraction <= 0.0 {
            return Ok(false);
        }
        let anchor = instance_anchor(u16::from(pa.live.attack.0), i, jj)?;
        Ok(self.rng.peek_first(anchor, self.p.ids[0].hit_frac)? < pa.hit_fraction)
    }

    /// One child instance (06 E-6.24, E-6.25; 08 E-8.0 anchors): its own T-41 draw, then the instance.
    #[allow(clippy::too_many_arguments)]
    fn child_instance(
        &mut self,
        ctx: &mut ShotCtx,
        pos: usize,
        rec: &'p ShotRec,
        jj: u32,
        m: u32,
        lingering: bool,
        ev: &McEvent,
    ) -> Result<(), EngineError> {
        if self.killed.is_some() {
            return Ok(());
        }
        let ap = &self.p.attacks[pos];
        if lingering && (m >= 256 || jj >= 0xFF) {
            return Err(EngineError::RngIndexRange {
                what: "lingering tick anchor ((p·K_c + q) << 8) | m".into(),
                value: (u64::from(jj) << 8) | u64::from(m),
            });
        }
        let j = if lingering { (jj << 8) | m } else { jj };
        let anchor = instance_anchor(u16::from(ap.live.attack.0), rec.index, j)?;
        self.rng.set_anchor(anchor)?;
        if ap.hit_fraction < 1.0
            && !draw_bernoulli(&mut self.rng, self.p.ids[0].hit_frac, ap.hit_fraction)
        {
            return Ok(());
        }
        let kind = if lingering {
            InstanceKind::LingeringTick
        } else if ap.radial {
            InstanceKind::Radial
        } else {
            InstanceKind::Direct
        };
        self.instance(ctx, pos, rec, anchor, kind, jj, 1.0, ev)
    }

    fn child_event(
        &mut self,
        f: usize,
        entry: u32,
        tick: u16,
        ev: &McEvent,
    ) -> Result<(), EngineError> {
        if self.killed.is_some() {
            return Ok(());
        }
        let p = self.p;
        let fp = &p.firing[f];
        let Some(c) = fp.sched.children.get(entry as usize) else {
            return Ok(());
        };
        let key = (u8::try_from(f).unwrap_or(u8::MAX), entry);
        let Some((idx, sniper_m)) = self.child_insts.get(&key).cloned() else {
            return Ok(());
        };
        if usize::from(tick) + 1 >= c.times.len() {
            self.child_insts.remove(&key);
        }
        let Some(li) = fp.link_of.get(entry as usize).copied().flatten() else {
            return Ok(());
        };
        let l = fp.links[usize::from(li)];
        if !p.attacks[l.pos].member {
            return Ok(());
        }
        let rec = &fp.sched.shots[c.parent as usize];
        let t = ev.t_us;
        let mut ctx = ShotCtx::new(self, rec, t);
        // 06 E-6.16: a delayed child of shot i uses M_snp of the count after shot i.
        ctx.sniper_m = sniper_m;
        self.step = Step::P4a;
        for jj in idx {
            self.child_instance(
                &mut ctx,
                l.pos,
                rec,
                jj,
                u32::from(tick),
                l.link.lingering.is_some(),
                ev,
            )?;
        }
        self.finish_shot(ctx, t, ev)
    }

    /// P4b-P4d of the shot (03 §7.1): its procs in instance order, the crowd-control entries and Lifted ends, the
    /// condition gains; the zero-delay ticks; the DoT detonation.
    fn finish_shot(&mut self, mut ctx: ShotCtx, t: i64, ev: &McEvent) -> Result<(), EngineError> {
        // Breaks not yet attributed to an instance (none in practice) follow every proc of the shot.
        self.flush_breaks(&mut ctx);
        self.step = Step::P4b;
        self.sigma = None;
        self.sigma_armor = None;
        if let Some(dg) = self.out.diag.as_mut() {
            dg.shots += 1;
            for (i, x) in self.diag_shot.0.iter().enumerate() {
                if *x {
                    dg.shot_any[i] += 1;
                }
                if self.diag_shot.2[i] {
                    dg.shot_own[i] += 1;
                }
            }
            for m in &self.diag_shot.1 {
                match dg.mech_shots.iter_mut().find(|x| x.0 == *m) {
                    Some(x) => x.1 += 1,
                    None => dg.mech_shots.push((*m, 1)),
                }
            }
        }
        self.diag_shot = ([false; N_ST], SmallVec::new(), [false; N_ST]);
        // (b) procs in instance order; the Magnetic break proc of a layer broken in P4a right after the procs of the
        // instance that broke it (03 §7.1 P4b, §13), its m = 0 tick in step c.
        let breaks = std::mem::take(&mut ctx.breaks);
        let mut bi = 0;
        for (i, pend) in ctx.procs.iter().enumerate() {
            while let Some((at, layer)) = breaks.get(bi).copied()
                && at <= i
            {
                bi += 1;
                if self.killed.is_none() {
                    self.magnetic_break(layer, t)?;
                }
            }
            self.apply_proc(pend, t, ctx.rag)?;
        }
        for (_, layer) in breaks.iter().skip(bi).copied() {
            if self.killed.is_none() {
                self.magnetic_break(layer, t)?;
            }
        }
        for (a, cc) in &ctx.cc {
            let cx = self.apply_ctx(*a, ctx.rag);
            if let Some(until) = apply::crowd_control(&cx, &mut self.st, cc, t) {
                self.push(
                    until,
                    Phase::Transitions,
                    SubKey::NONE,
                    McEventKind::RagdollEnd,
                    Anchor::default(),
                );
            }
        }
        for (kind, melee) in &ctx.lifted_ends {
            apply::end_lifted(&mut self.st, *kind, *melee);
        }
        for s in &ctx.flat_strip {
            self.st.armor_strip_flat += s;
        }
        for id in &ctx.resets {
            let id = usize::from(*id);
            if let Some(CondKind::Stacks(sc)) = self.p.cs.conditions.get(id).map(|c| &c.kind)
                && let Some(m) = &sc.stacks
            {
                mechanics::conditions::reset_event(&mut self.st.conditions[id], m);
            }
        }
        if ctx.parent_shot {
            self.consume_conditions(ctx.heavy);
        }
        for (cond, anchor) in &ctx.gains {
            self.cond_gain(*cond, *anchor, t)?;
        }
        // (c) zero-delay ticks (ELE, GAS and Magnetic-break m = 0) against the state after (b).
        self.step = Step::P4c;
        self.land_due_ticks(t, true)?;
        // (d) DoT detonation (03 E-3.14).
        self.step = Step::Other;
        if ctx.detonate {
            for (s, v) in apply::detonate(&self.p.ctx, &mut self.st, t, 1.0) {
                let meta = ProcMeta {
                    class: InstanceClass {
                        radial: false,
                        melee: Some(true),
                        tick: true,
                        ms_att: 1.0,
                    },
                    source: ctx.attack,
                    owner: None,
                    anchor: ev.anchor,
                    t_us: t,
                    sc: 0.0,
                };
                // The detonation is damage of the detonating instance at t, not pending DoT (08 §4.6).
                self.land_status_damage(s, v, v, &meta, t, None, SourceKind::Dot(s), 0.0)?;
            }
            self.push_heat_events();
        }
        Ok(())
    }

    fn cond_gain(&mut self, cond: u16, anchor: Anchor, t: i64) -> Result<(), EngineError> {
        let id = usize::from(cond);
        let Some(c) = self.p.cs.conditions.get(id) else {
            return Ok(());
        };
        let CondKind::Stacks(sc) = &c.kind else {
            return Ok(());
        };
        let chance = trigger_chance(&sc.gain);
        if chance < 1.0 {
            self.rng.set_anchor(anchor)?;
            let u_id = MechanicId(rng_mech(&format!("eff/{}", c.key.as_str())));
            if !draw_bernoulli(&mut self.rng, u_id, chance) {
                return Ok(());
            }
        }
        let st = &mut self.st.conditions[id];
        match &sc.stacks {
            Some(m) => mechanics::conditions::gain(st, m, t),
            None => {
                if st.stacks.is_empty() {
                    st.stacks.push(i64::MAX);
                }
            }
        }
        if let Some(n) = mechanics::conditions::next_expiry(&self.st.conditions[id]) {
            self.push_cond_expiry(cond, n);
        }
        Ok(())
    }

    /// 04 E-4.8 `consume_on` after a parent shot read the conditions (P4b, before the shot's own gains): every live
    /// class (b) condition with a `next_shot` / `next_shots(k)` use counts the shot, even a miss (Secondary Surge);
    /// `next_heavy` counts heavy attacks only.
    fn consume_conditions(&mut self, heavy: bool) {
        for (id, c) in self.p.cs.conditions.iter().enumerate() {
            let CondKind::Stacks(sc) = &c.kind else {
                continue;
            };
            let Some(m) = &sc.stacks else {
                continue;
            };
            let uses = match m.consume_on {
                wfd_model::ConsumeOn::None => false,
                wfd_model::ConsumeOn::NextHeavy => heavy,
                wfd_model::ConsumeOn::NextShot | wfd_model::ConsumeOn::NextShots(_) => true,
            };
            if uses && !self.st.conditions[id].stacks.is_empty() {
                mechanics::conditions::consume(&mut self.st.conditions[id], m);
            }
        }
    }

    /// One instance of the shot (P4a): rolls, weapon side, mechanics, enemy side, derived hits.
    #[allow(clippy::too_many_arguments)]
    fn instance(
        &mut self,
        ctx: &mut ShotCtx,
        pos: usize,
        rec: &'p ShotRec,
        anchor: Anchor,
        kind: InstanceKind,
        pellet: u32,
        b: f64,
        ev: &McEvent,
    ) -> Result<(), EngineError> {
        let p = self.p;
        let ap = &p.attacks[pos];
        let dup = kind == InstanceKind::Duplicate;
        let ids = p.ids[usize::from(dup)];
        let radial = kind == InstanceKind::Radial;
        let t = ev.t_us;
        // Live resolution (pre-roll) and the mechanics' pre-instance state (counters, 04 E-4.21; P4a).
        let layered = self.layered();
        let res = if ap.live.dynamic {
            let vx = make_vx(
                p,
                &self.st,
                layered,
                ctx.sniper_m,
                rec,
                t,
                pellet,
                kind,
                None,
            );
            ap.live.resolve(p.b, p.cs, &p.ctx, &vx, &mut *self.cache)
        } else {
            crate::mc::live::ResRef::Base(&ap.live.base)
        };
        let res = self.strike_res(res, rec);
        let cx = EvalCtx {
            stage: p.ctx,
            cs: p.cs,
            coeffs: ap.live.coeffs(),
            conditions: ap.live.conditions(),
        };
        if !dup {
            for m in &res.mechs {
                mechanics::mechanic_impl(&m.mechanic).mc_before(&cx, m, &res.ra, &mut self.st, rec);
            }
        }
        self.rng.set_anchor(anchor)?;
        let mut rolled = self.roll(&res, ctx, rec, ids, kind, pellet, b)?;
        // Terms on the instance's own outcome (`StateVar::Outcome`): the damage of the rolled instance.
        let res = if ap.live.reads_outcome {
            let vx = make_vx(
                p,
                &self.st,
                layered,
                ctx.sniper_m,
                rec,
                t,
                pellet,
                kind,
                Some((rolled.k, rolled.any_delivered)),
            );
            let r2 = ap.live.resolve(p.b, p.cs, &p.ctx, &vx, &mut *self.cache);
            let r2 = self.strike_res(r2, rec);
            let again = self.weapon_side(&r2, ctx, rec, pellet, b, radial, rolled.part);
            rolled.w1 = again.0;
            rolled.seed1 = again.1;
            rolled.seed_g = again.2;
            r2
        } else {
            res
        };
        let ra = &res.ra;
        let mut out = InstanceOutcome {
            inst: Instance {
                kind,
                anchor,
                attack: ap.live.attack,
                shot: rec,
            },
            part: rolled.part,
            w: rolled.w1,
            tier: TierOutcome::Rolled {
                k: rolled.k,
                c: rolled.c,
            },
            procs: ProcOutcome::Rolled(rolled.procs),
            seed: rolled.seed1,
            sc: rolled.sc,
            class: InstanceClass {
                radial,
                melee: Some(ap.melee),
                tick: false,
                ms_att: if ap.beam || kind == InstanceKind::LingeringTick {
                    1.0
                } else {
                    ra.ms.max(1.0)
                },
            },
            v_sd: ra.status.dot_vuln,
        };
        // Mechanics (P4a, after the instance's own rolls): one call per instance (never per view).
        let mut sink = McSink::new();
        let mut sink_marks: SmallVec<[usize; 4]> = SmallVec::new();
        // Per mechanic call: the `g_mult` it saw (a spawning mechanic's later ticks see the same, R-T14-1).
        let mut g_seen: SmallVec<[(usize, f64); 4]> = SmallVec::new();
        for m in &res.mechs {
            g_seen.push((sink.events.len(), sink.g_mult));
            mechanics::mechanic_impl(&m.mechanic).mc_instance(
                &cx,
                m,
                ra,
                &mut self.st,
                ev,
                &out,
                &mut self.rng,
                &mut sink,
            );
            sink_marks.push(sink.procs.len());
        }
        // Events the mechanics emit: the later ticks of a spawned lingering attack (R-T14-1, `Spawned`), called
        // again with the parent's outcome and the `g_mult` the spawning mechanic saw for tick 0.
        for (k, e) in sink.events.iter().enumerate() {
            if let McEventKind::Spawned { .. } = e.kind
                && e.t_us <= self.horizon_us()
            {
                let g = g_seen
                    .iter()
                    .rev()
                    .find(|(start, _)| *start <= k)
                    .map_or(1.0, |x| x.1);
                self.push(e.t_us, Phase::Shot, e.sub_key, e.kind, e.anchor);
                self.spawned.insert(self.seq, (pos, out, g));
            }
        }
        let g_mult = sink.g_mult;
        out.w = out.w.scaled(g_mult);
        // The instance's own damage (crit factor and the mechanics' G factor) on every view, or routed.
        let w = scale(&out.w.w, rolled.c);
        let q_og = ra.ratio_q_og;
        let w_og = match q_og {
            Some(q) => {
                let ratio = |t: usize| {
                    if ra.ratio_q[t] != 0.0 {
                        q[t] / ra.ratio_q[t]
                    } else {
                        0.0
                    }
                };
                std::array::from_fn(|t| w[t] * ratio(t))
            }
            None => w,
        };
        // Layer-scoped terms (`Scope.layers`, `StateVar::Layers`): the shield and overguard damage from the
        // resolution of their own layer, with the instance's rolls (its tier and procs, drawn once on the health
        // resolution).
        let (w_sh, w_og) = if ap.live.reads_layers {
            let lr = LayerRoll {
                rec,
                pellet,
                b,
                kind,
                k: rolled.k,
                any: rolled.any_delivered,
                part: rolled.part,
                g_mult,
            };
            (
                self.layer_side(ap, ctx, &lr, Layer::SH),
                self.layer_side(ap, ctx, &lr, Layer::OG),
            )
        } else {
            (w, scale(&w_og, ra.m_og))
        };
        let parity_owner = self.parity_hit(ap, kind);
        self.cur_owner = parity_owner;
        let sdmg = Dmg {
            w,
            w_sh,
            w_og,
            class: out.class,
            part_index: usize::from(radial),
            part_dr: part_dr(p, radial),
            gate: gate_factor(rolled.part, radial, rec),
            status_instance: false,
            attack: ap.live.attack,
            source: SourceKind::Direct(DamageType::IMP),
            m_dps: ap.m_dps,
            vuln: &ra.target.vuln,
            strips: ra.target.strips,
            pending_frac: 0.0,
        };
        let killed_before = self.killed.is_some();
        let direct = self.land_now(&sdmg, t, true)?;
        if let Some(h) = parity_owner {
            self.credit_direct(h, &direct);
        }
        if !self.layered() && kind != InstanceKind::ExtraHit && t <= p.t_win_us {
            let k = (rolled.k as usize).min(wfd_model::N_TIER_BINS - 1);
            self.out.crit_hist[k] += 1;
        }
        // Procs of the instance (P4b): its own rolled and forced procs in 02 order, seeds × c_k × g_mult.
        let meta = ProcMeta {
            class: InstanceClass {
                tick: true,
                ms_att: 1.0,
                ..out.class
            },
            source: ap.live.attack,
            owner: parity_owner,
            anchor,
            t_us: t,
            sc: rolled.sc,
        };
        let hit = InducingHit {
            y: 0.0,
            g: 0.0,
            b,
            c: rolled.c,
            part: rolled.part.factor,
            v_sd_live: 0.0,
            t: ev.t,
        };
        let mut tick_values: SmallVec<[(StatusType, f64); 4]> = SmallVec::new();
        let own_start = ctx.procs.len();
        for s in StatusType::ALL {
            let n = rolled.procs[s.index()];
            for _ in 0..n {
                let snap = is_damaging(*s).then(|| {
                    let mut x = dot::snapshot(&p.ctx, ra, *s, &hit, 0.0);
                    x.seed = rolled.seed_g * rolled.c * g_mult;
                    x
                });
                let pa = mechanics_proc(&p.ctx, ra, &out, *s, snap);
                ctx.procs.push(Pending { p: pa, meta });
                if t <= p.t_win_us || self.layered() {
                    self.out.procs[s.index()] += 1;
                }
            }
        }
        if self.tl.is_some() {
            // 08 §8.9: the one-tick weapon-side value of each DoT proc applied, from the procs' own snapshots.
            for pend in &ctx.procs[own_start..] {
                timeline_tick(&p.ctx, &pend.p, &mut tick_values);
            }
            for pa in &sink.procs {
                timeline_tick(&p.ctx, pa, &mut tick_values);
            }
        }
        // The mechanics' procs, after the instance's own (P4b).
        for pa in &sink.procs {
            ctx.procs.push(Pending { p: *pa, meta });
            self.out.mech_procs[pa.status.index()] += 1;
            ctx.seq_add(pa.status, pa.stacks);
        }
        for s in StatusType::ALL {
            let n = rolled.procs[s.index()];
            if n > 0 {
                ctx.seq_add(*s, n);
            }
        }
        // A layer this instance broke: its break proc after the instance's procs (03 §7.1 P4b).
        self.flush_breaks(ctx);
        // Lifted ends (03 §8.9), flat armor strip per qualifying hit (05 E-5.11), DoT detonation (03 E-3.14).
        ctx.lifted_ends.push((kind, ap.melee));
        if !radial && ra.target.flat_per_hit > 0.0 {
            ctx.flat_strip.push(ra.target.flat_per_hit);
        }
        if ap.dot_detonate && !dup {
            ctx.detonate = true;
        }
        // Crowd control of the hit (03 E-3.13; R-T14-4): the strike's and heavy's CC on the melee record, the
        // weapon's forced CC on the attack.
        let melee_cc = rec.melee.map_or(crate::schedule::CcMask::NONE, |m| m.cc);
        if !dup && (!ap.forced_cc.is_empty() || melee_cc != crate::schedule::CcMask::NONE) {
            let mut cc: SmallVec<[CrowdControl; 1]> = ap.forced_cc.clone();
            cc.extend(melee_cc.to_list());
            ctx.cc.push((ap.live.attack, cc));
        }
        // Condition gains of the instance (04 E-4.8; applied in P4b after the procs).
        self.instance_triggers(ctx, ap, rec, &rolled, kind, anchor);
        // Melee combo gain (07 E-7.13, after the instance; extra hits, copies and DoT ticks gain nothing).
        if !dup && kind != InstanceKind::ExtraHit {
            self.combo_gain(rec, anchor, t)?;
        }
        // Timeline record (08 §8.9).
        let stacks_before = if self.tl.is_some() {
            distinct::stack_counts(&self.st)
        } else {
            [0; N_ST]
        };
        if let Some((view, limit)) = self.tl
            && !dup
            && kind != InstanceKind::ExtraHit
        {
            let damage = self.view_total(view, &direct);
            let armor_eff = self.armor_eff(&self.st, &ra.target.strips, false);
            if let Some(log) = self.out.timeline.as_mut()
                && (log.hits.len() as u32) < limit
            {
                log.push_hit(crate::mc::timeline::HitLog {
                    t: ev.t,
                    damage,
                    k: rolled.k,
                    c: rolled.c,
                    armor_eff,
                    strike_mult: rec.melee.map(|_| rec.strike_mult),
                    heavy_m: rec.melee.filter(|m| m.heavy > 0).map(|_| self.heavy_m),
                    procs: rolled.procs,
                    added: sink.procs.iter().map(|x| x.status).collect(),
                    stacks: stacks_before,
                    flags: rec.flags,
                    tick_values,
                    attack: ap.live.attack,
                    extra: Vec::new(),
                });
            } else if let Some(log) = self.out.timeline.as_mut() {
                log.truncated = true;
            }
        }
        // Derived hits after their parent (03 §7.1 P4a; 08 §4.2): extra hits on the weapon side, a Melee Duplicate
        // copy as the next instance. Pass L creates no extra hit for a parent that killed (04 §6.2).
        if let Some(dg) = self.out.diag.as_mut()
            && kind != InstanceKind::ExtraHit
        {
            dg.n += 1;
            let mut all = [0u64; N_ST];
            for s in StatusType::ALL {
                let i = s.index();
                let own = u64::from(rolled.procs[i]);
                let own = if ctx.rag && *s == StatusType::IMP {
                    0
                } else {
                    own
                };
                all[i] += own;
                if own > 0 {
                    self.diag_shot.2[i] = true;
                }
            }
            for pa in &sink.procs {
                if pa.anchor != anchor || p.cs.enemy.immune.has(pa.status) {
                    continue;
                }
                if ctx.rag && pa.status == StatusType::IMP {
                    continue;
                }
                all[pa.status.index()] += u64::from(pa.stacks.max(1));
            }
            for (i, n) in all.iter().enumerate() {
                dg.procs[i] += n;
                if *n > 0 {
                    dg.any[i] += 1;
                    self.diag_shot.0[i] = true;
                }
            }
            // Attribute the mechanics' procs to their mechanic: the procs each one pushed, in call order.
            let mut start = 0;
            for (m, n_after) in res.mechs.iter().zip(sink_marks.iter()) {
                let end = *n_after;
                let mut counts = [0u64; N_ST];
                for pa in &sink.procs[start..end] {
                    counts[pa.status.index()] += u64::from(pa.stacks.max(1));
                }
                let total: u64 = counts.iter().sum();
                if total > 0 {
                    let cw = rolled.c * total as f64;
                    match dg.mech.iter_mut().find(|x| x.0 == m.index) {
                        Some(x) => {
                            for (a, b) in x.1.iter_mut().zip(counts) {
                                *a += b;
                            }
                            x.2 += cw;
                            x.3 += cw * b;
                        }
                        None => dg.mech.push((m.index, counts, cw, cw * b)),
                    }
                    if !self.diag_shot.1.contains(&m.index) {
                        self.diag_shot.1.push(m.index);
                    }
                }
                start = end;
            }
        }
        let parent_killed = !killed_before && self.killed.is_some();
        for h in &sink.hits {
            if parent_killed {
                break;
            }
            match h.kind {
                InstanceKind::Duplicate => {
                    if !dup {
                        self.instance(
                            ctx,
                            pos,
                            rec,
                            anchor,
                            InstanceKind::Duplicate,
                            pellet,
                            b,
                            ev,
                        )?;
                    }
                }
                _ => {
                    self.derived(Some(&mut *ctx), ap, h, ra, t, parity_owner, 0.0)?;
                    self.flush_breaks(ctx);
                }
            }
        }
        self.cur_owner = None;
        Ok(())
    }

    /// The weapon side of an instance on `layer` (OG or SH) for an attack with layer-scoped terms: the attack
    /// resolved with `VarCtx.layer = layer` and the instance's outcome, the CDM and weapon side of that resolution at
    /// the rolled tier, × the mechanics' `g_mult`; on overguard the overguard composition and M_OG of that resolution
    /// (00 E-12). The tier and the procs are the instance's (one draw each, on the health resolution: a
    /// layer-scoped crit or status chance term does not change them, CONTRACTS.md "T16").
    fn layer_side(
        &mut self,
        ap: &AttackPrep,
        ctx: &ShotCtx,
        lr: &LayerRoll,
        layer: Layer,
    ) -> wfd_model::DamageVec {
        let p = self.p;
        let mut vx = make_vx(
            p,
            &self.st,
            self.layered(),
            ctx.sniper_m,
            lr.rec,
            self.st.t_us,
            lr.pellet,
            lr.kind,
            Some((lr.k, lr.any)),
        );
        vx.layer = layer;
        let rl = ap.live.resolve(p.b, p.cs, &p.ctx, &vx, &mut *self.cache);
        let rl = self.strike_res(rl, lr.rec);
        let radial = lr.kind == InstanceKind::Radial;
        let cc = self.crit_chance_of(&rl, radial);
        let c = self.crit_factor_of(&rl, lr.rec, lr.k, lr.part, radial, cc);
        let side = self
            .weapon_side(&rl, ctx, lr.rec, lr.pellet, lr.b, radial, lr.part)
            .0;
        let w = scale(&side.w, c * lr.g_mult);
        if layer != Layer::OG {
            return w;
        }
        let ra = &rl.ra;
        match ra.ratio_q_og {
            Some(q) => std::array::from_fn(|t| {
                let r = if ra.ratio_q[t] != 0.0 {
                    q[t] / ra.ratio_q[t]
                } else {
                    0.0
                };
                w[t] * r * ra.m_og
            }),
            None => scale(&w, ra.m_og),
        }
    }

    /// 07 §7.2, 01 E-1.9 (EC-01-34): a melee strike whose stance physical multipliers S^phys_{j,t} (`MeleeHit.s_phys`)
    /// differ from the attack's own (the resolution composes with none) takes its own composition, quantization and
    /// proc weights (`resolve::composition::compose`, on the overguard layer too when the attack has an overguard
    /// row); every other term of the resolution is the attack's.
    fn strike_res<'x>(
        &self,
        res: crate::mc::live::ResRef<'x>,
        rec: &ShotRec,
    ) -> crate::mc::live::ResRef<'x> {
        let Some(m) = rec.melee else {
            return res;
        };
        if m.s_phys.iter().all(|x| *x == 0.0) {
            return res;
        }
        let ctx = &self.p.ctx;
        let immune = self.p.cs.enemy.immune;
        let mut ra = res.ra;
        let main = crate::resolve::composition::compose(ctx, &ra.compose, m.s_phys, false, immune);
        ra.ratio = main.ratio;
        ra.ratio_q = main.ratio_q;
        ra.status.w = main.w;
        if ra.ratio_q_og.is_some() || ra.status.w_og.is_some() {
            let og = crate::resolve::composition::compose(ctx, &ra.compose, m.s_phys, true, immune);
            ra.ratio_q_og = Some(og.ratio_q);
            ra.status.w_og = Some(og.w);
        }
        crate::mc::live::ResRef::Live(std::rc::Rc::new(Res {
            ra,
            y: res.y,
            mechs: res.mechs.clone(),
            cc_set: res.cc_set,
            sc_set: res.sc_set,
        }))
    }

    /// A derived hit (extra hit, flat damage on proc, spawned tick) on every view or routed; its procs are the
    /// emitting mechanic's (`sink.procs`), never rolled here (contract review ENG-R4).
    #[allow(clippy::too_many_arguments)]
    fn derived(
        &mut self,
        ctx: Option<&mut ShotCtx>,
        ap: &AttackPrep,
        h: &DerivedHit,
        ra: &ResolvedAttack,
        t: i64,
        owner: Option<u32>,
        pending_frac: f64,
    ) -> Result<(), EngineError> {
        let d = Dmg {
            w: h.w,
            w_sh: h.w,
            w_og: scale(&h.w, ra.m_og),
            class: h.class,
            part_index: 0,
            part_dr: 0.0,
            gate: 1.0,
            status_instance: false,
            attack: ap.live.attack,
            source: h.source,
            m_dps: ap.m_dps,
            vuln: &ra.target.vuln,
            strips: ra.target.strips,
            pending_frac,
        };
        let vd = self.land_now(&d, t, false)?;
        if let Some(o) = owner {
            self.credit_direct(o, &vd);
        }
        if let Some((view, _)) = self.tl {
            let dmg = self.view_total(view, &vd);
            if let Some(log) = self.out.timeline.as_mut() {
                log.push_extra(h.source, dmg);
            }
        }
        if h.kind == InstanceKind::ExtraHit {
            // 03 §8.9: an extra hit ends Lifted in P4b of its shot, or at once outside a shot's P4 (a Blast host
            // hit's extra hit in P2 or inside step b).
            match ctx {
                Some(c) => c.lifted_ends.push((InstanceKind::ExtraHit, ap.melee)),
                None => {
                    apply::end_lifted(&mut self.st, InstanceKind::ExtraHit, ap.melee);
                }
            }
        }
        Ok(())
    }

    /// A later tick of a lingering attack a mechanic spawned (06 E-6.25; R-T14-1): the spawning mechanic emits the
    /// tick's hit and procs with the parent's outcome; the hit lands at the tick's time against the current state,
    /// its procs in P4b of the tick.
    fn spawned_tick(&mut self, mech: u16, ev: &McEvent) -> Result<(), EngineError> {
        let Some((pos, out, g_seen)) = self.spawned.remove(&ev.seq) else {
            return Ok(());
        };
        if self.killed.is_some() {
            return Ok(());
        }
        let p = self.p;
        let ap = &p.attacks[pos];
        let res = &ap.live.base;
        let Some(m) = res.mechs.iter().find(|m| m.index == mech) else {
            return Ok(());
        };
        let cx = EvalCtx {
            stage: p.ctx,
            cs: p.cs,
            coeffs: ap.live.coeffs(),
            conditions: ap.live.conditions(),
        };
        let t = ev.t_us;
        let mut ctx = ShotCtx::new(self, out.inst.shot, t);
        self.step = Step::P4a;
        self.rng.set_anchor(out.inst.anchor)?;
        let mut sink = McSink::new();
        // The same inputs as the call that emitted tick 0: the parent's outcome and the `g_mult` it saw.
        sink.g_mult = g_seen;
        mechanics::mechanic_impl(&m.mechanic).mc_instance(
            &cx,
            m,
            &res.ra,
            &mut self.st,
            ev,
            &out,
            &mut self.rng,
            &mut sink,
        );
        let meta = ProcMeta {
            class: InstanceClass {
                tick: true,
                ms_att: 1.0,
                ..out.class
            },
            source: ap.live.attack,
            owner: None,
            anchor: out.inst.anchor,
            t_us: t,
            sc: out.sc,
        };
        for pa in &sink.procs {
            ctx.procs.push(Pending { p: *pa, meta });
            ctx.seq_add(pa.status, pa.stacks);
        }
        for h in &sink.hits {
            self.derived(Some(&mut ctx), ap, h, &res.ra, t, None, 0.0)?;
        }
        self.flush_breaks(&mut ctx);
        self.finish_shot(ctx, t, ev)
    }

    /// The parity hit index of a member instance (08 §8.8: direct instances, Melee Duplicate copies and the
    /// instances of child attacks are hits; extra hits are not), when parity is recorded.
    fn parity_hit(&mut self, ap: &AttackPrep, kind: InstanceKind) -> Option<u32> {
        if !self.p.parity
            || self.layered()
            || !ap.member
            || kind == InstanceKind::ExtraHit
            || self.p.parity_attack != Some(ap.live.attack)
        {
            return None;
        }
        if self.st.t_us > self.p.t_win_us {
            return None;
        }
        let n = self.out.views.first().map_or(0, |v| v.parity.len());
        for v in &mut self.out.views {
            v.parity.push(ParityHit::default());
        }
        Some(n as u32)
    }

    fn credit_direct(&mut self, h: u32, vd: &ViewDamage) {
        for (v, total) in self.out.views.iter_mut().zip(vd) {
            if let Some(x) = v.parity.get_mut(h as usize) {
                x.direct += total;
            }
        }
    }

    fn view_total(&self, view: View, vd: &ViewDamage) -> f64 {
        self.views
            .iter()
            .position(|v| *v == view)
            .and_then(|i| vd.get(i))
            .copied()
            .unwrap_or(0.0)
    }

    /// 02 4.8 steps 2.1-2.8 for one instance: CC, CDM, tier, part, SC, rolled and forced procs; the weapon side at c = 1.
    #[allow(clippy::too_many_arguments)]
    fn roll(
        &mut self,
        res: &Res,
        ctx: &ShotCtx,
        rec: &ShotRec,
        ids: IdSet,
        kind: InstanceKind,
        pellet: u32,
        b: f64,
    ) -> Result<Rolled, EngineError> {
        let p = self.p;
        let ra = &res.ra;
        let radial = kind == InstanceKind::Radial;
        let part = if radial {
            ra.part.radial
        } else {
            ra.part.direct
        };
        let cr = &ra.crit;
        // 02 E-2.4: CC with the Puncture stacks of σ_S.
        let cc = self.crit_chance_of(res, radial);
        // 02 E-2.6: tier (crit_roll, crit_vig, promotion); none on a crit-disabled part or an object.
        let k = if part.crit_disabled || p.cs.enemy.is_object {
            0
        } else {
            let mut k0 = draw_floor_bernoulli(&mut self.rng, ids.crit_roll, cc.max(0.0));
            if k0 >= 1 && cr.p_vig > 0.0 {
                k0 += u32::from(draw_bernoulli(&mut self.rng, ids.crit_vig, cr.p_vig));
            }
            k0 + u32::from(part.tier_add)
        };
        let c = self.crit_factor_of(res, rec, k, part, radial, cc);
        // 02 E-2.11-E-2.13: SC with the Tau stacks of σ_S; N = floor + Bernoulli; types by the weights.
        let status_ok = !p.cs.enemy.is_object;
        let n_tau = distinct::stacks(&self.st, StatusType::TAU);
        let sc = live_sc(&p.ctx, ra, n_tau, res.sc_set) * b;
        let mut procs = [0u8; N_ST];
        let immune = p.cs.enemy.immune;
        if status_ok {
            let n = draw_floor_bernoulli(&mut self.rng, ids.sc_count, sc);
            let w = if self.og_present() {
                ra.status.w_og.unwrap_or(ra.status.w)
            } else {
                ra.status.w
            };
            let any_w = w.iter().any(|x| *x > 0.0);
            for _ in 0..n {
                if !any_w {
                    break;
                }
                let u = self.rng.next_u(ids.sc_type);
                let s = StatusType::ALL[crate::mc::draw::categorical(u, &w)];
                if !immune.has(s) {
                    procs[s.index()] = procs[s.index()].saturating_add(1);
                }
            }
            // 02 E-2.14: forced procs per instance (per merged tick), immune ones dropped.
            let melee_forced = rec.melee.map(|m| m.forced);
            for s in StatusType::ALL {
                let i = s.index();
                let x = ra.status.forced[i] + melee_forced.map_or(0.0, |f| f[i]);
                if x < 1.0 {
                    continue; // floor(x) = 0
                }
                let n = x.floor() as u8;
                if !immune.has(*s) {
                    procs[i] = procs[i].saturating_add(n);
                }
            }
        }
        let rag = ctx.rag;
        let any_delivered = procs
            .iter()
            .enumerate()
            .any(|(i, n)| *n > 0 && !(rag && StatusType::ALL[i] == StatusType::IMP));
        let (w1, seed1, seed_g) = self.weapon_side(res, ctx, rec, pellet, b, radial, part);
        Ok(Rolled {
            k,
            c,
            procs,
            any_delivered,
            w1,
            seed1,
            seed_g,
            sc,
            part,
        })
    }

    /// 02 E-2.4: CC of an instance of the resolution `res` with the Puncture stacks of σ_S (non-radial); a
    /// set-override replaces every term.
    fn crit_chance_of(&self, res: &Res, radial: bool) -> f64 {
        let cr = &res.ra.crit;
        if res.cc_set {
            return cr.cc;
        }
        let rad1 = if radial { 0.0 } else { 1.0 };
        let n_pun = distinct::stacks(&self.st, StatusType::PUN);
        crit_chance(
            cr.cc0,
            cr.cc_base_add,
            cr.cc_rel,
            cr.cc_abs + rad1 * punc_cc(&self.p.ctx, n_pun),
            cr.cc_floor,
            cr.cc_final_mul,
        )
    }

    /// 02 E-2.5, E-2.7: the crit factor c_k of tier `k` for the resolution `res` (CDM with the Prelude step at CC
    /// `cc`, Cold of σ_S on a non-radial instance, Doughty; the head multiplier of the part; the stealth bonus).
    fn crit_factor_of(
        &self,
        res: &Res,
        rec: &ShotRec,
        k: u32,
        part: HitPart,
        radial: bool,
        cc: f64,
    ) -> f64 {
        let ra = &res.ra;
        let cr = &ra.crit;
        let rad1 = if radial { 0.0 } else { 1.0 };
        let n_col = distinct::stacks(&self.st, StatusType::COL);
        let frozen = self.st.frozen_until.is_some();
        let q = match cr.theta_p {
            Some(th) if cc < th => cr.q_cond.q,
            _ => cr.q.q,
        };
        let cdm = (q * (1.0 + cr.cd_rel) + cr.cd_abs + rad1 * cold_cd(n_col, frozen) + cr.doughty)
            * cr.m_cdf;
        let sdb = match (ra.melee.and_then(|m| m.stealth_sdb), rec.flags) {
            (Some(s), f) if f.contains(ShotFlags::STEALTH_OK) => s,
            _ => 0.0,
        };
        crit_factor(k, cdm, part.h, sdb)
    }

    /// 00 E-12 at c = 1 for the instance: `W_t = q_t·Y·(1 + F)·G·Part·b` with Y from the CO count of σ_S^{<j}
    /// (E-11, 04 E-4.1), the strike multiplier of a melee hit (07 E-7.20, E-7.20b), the live G members (multishot
    /// pellets, beam ramp, Peacemaker, the heavy's combo multiplier); also the DoT seed at c = 1 (03 E-3.4, Y per
    /// `co_dot_mode`) and the seed without the CO term handling (`seed_g`, the one the procs take).
    #[allow(clippy::too_many_arguments)]
    fn weapon_side(
        &self,
        res: &Res,
        ctx: &ShotCtx,
        rec: &ShotRec,
        pellet: u32,
        b: f64,
        radial: bool,
        part: HitPart,
    ) -> (HitWeaponSide, f64, f64) {
        let ra = &res.ra;
        let co = &ra.co;
        let ext_vir = self.p.cs.external[StatusType::VIR.index()] > 0;
        let n = distinct::co_count(
            co.count,
            co.count_manual,
            distinct::weapon_types(ra, ext_vir),
            ctx.seqc.n(),
        );
        let c_co = co.c_flat + co.c_status * f64::from(n) + co.c_cold * f64::from(ctx.seqc.n_col);
        let kappa = if pellet >= 1 { co.kappa } else { 1.0 };
        let r_in = rec.melee.map_or(1.0, |m| m.r_in);
        let melee = rec.melee;
        let s_mult = if melee.is_some() {
            rec.strike_mult
        } else {
            1.0
        };
        let heavy = melee.is_some_and(|m| m.heavy > 0);
        // 07 E-7.20b: heavy B'_j = H·(B' − X) + X with X = B' − B_ref (the Incarnon flat); light S·B'.
        let base_f = if heavy && ra.base_total > 0.0 {
            let x = ra.base_total - ra.base_ref;
            (s_mult * (ra.base_total - x) + x) / ra.base_total
        } else {
            s_mult
        };
        let y_of = |c: f64| -> f64 {
            let y_co = match res.y.behaviour {
                CoBehaviour::Adding => res.y.y_per_c * c * kappa * r_in * s_mult,
                CoBehaviour::Multiplying => res.y.y_per_c * c * base_f,
                CoBehaviour::None => 0.0,
            };
            (res.y.y_const * base_f + y_co + res.y.y_per_cx * co.c_x * base_f).max(0.0)
        };
        let y = y_of(c_co);
        let y_dot = if co.flags.contains(CoFlags::NO_DOT_CO) {
            y_of(0.0)
        } else {
            y
        };
        let mut g = ra.g;
        if pellet >= 1 {
            g *= ra.g_extra_pellets;
        }
        if ra.firing.trigger == wfd_model::Trigger::Held {
            g *= rec.ramp; // 06 E-6.15: a member of G
        }
        if let Some(pm) = ra.firing.sched.peacemaker {
            g *= crate::schedule::peacemaker_mult(rec.peacemaker_burst, &pm);
        }
        // 06 E-6.16: M_snp of the shot, a member of G (overview `mult_other`) for every instance of the shot.
        g *= ctx.sniper_m;
        if let Some(m) = melee {
            if m.heavy > 0 {
                g *= self.heavy_m; // 07 E-7.16: M_h of the live count at the heavy's execution
            } else {
                g *= m.m_dmg;
            }
            if let Some(m_ab) = ra.melee.and_then(|x| x.m_ab) {
                g *= m_ab; // 07 E-7.44
            }
        }
        let _ = radial;
        let f1 = 1.0 + ra.faction;
        let k = y * f1 * g * part.factor * b;
        let w: wfd_model::DamageVec = std::array::from_fn(|t| ra.ratio_q[t] * k);
        let total = w.iter().sum();
        let seed1 = dot::proc_seed(y_dot, ra.faction, g, b, 1.0, part.factor);
        // The stage `dot_only` groups multiply the weapon side of the DoT procs only (engine.md §4 `dot_only`).
        let seed_g = seed1 * ra.dot_only;
        (
            HitWeaponSide {
                w,
                total,
                faction: ra.faction,
                part: part.factor,
            },
            seed1,
            seed_g,
        )
    }

    /// The condition gains an instance triggers (04 E-4.8; 04 §4.1 own events), queued for P4b.
    fn instance_triggers(
        &mut self,
        ctx: &mut ShotCtx,
        ap: &AttackPrep,
        rec: &ShotRec,
        rolled: &Rolled,
        kind: InstanceKind,
        anchor: Anchor,
    ) {
        if self.p.cs.conditions.is_empty() || kind == InstanceKind::ExtraHit {
            return;
        }
        let radial = kind == InstanceKind::Radial;
        let ev = InstEvent {
            k: rolled.k,
            weak_point: rolled.part.weak_point && !radial,
            headshot: rolled.part.headshot && !radial,
            procs: rolled.procs,
            any_delivered: rolled.any_delivered,
            rec_flags: rec.flags,
            melee_kind: rec.melee.map(|m| m.kind),
        };
        let _ = ap;
        for (id, c) in self.p.cs.conditions.iter().enumerate() {
            let CondKind::Stacks(sc) = &c.kind else {
                continue;
            };
            // 04 E-4.8 `reset_on`: an own event of the instance counts toward the reset (Secondary Enervate's
            // `on_big_crit`; a reload reset counts at the reload event, `Pass::reload`).
            if let Some(rs) = sc.stacks.as_ref().and_then(|m| m.reset_on.as_ref())
                && trigger_fires(&rs.on, &ev)
            {
                ctx.resets.push(u16::try_from(id).unwrap_or(u16::MAX));
            }
            let Some(trig) = gain_trigger(&sc.gain) else {
                continue;
            };
            let fires = match &trig {
                TriggerId::CountWithin { of, n, window } => {
                    if trigger_fires(of, &ev) {
                        mechanics::conditions::count_within(
                            &mut self.st.conditions[id],
                            self.st.t_us,
                            *n,
                            *window,
                        )
                    } else {
                        false
                    }
                }
                t => trigger_fires(t, &ev),
            };
            if fires {
                let vx = make_vx(
                    self.p,
                    &self.st,
                    self.layered(),
                    ctx.sniper_m,
                    rec,
                    self.st.t_us,
                    0,
                    kind,
                    None,
                );
                if filter_holds(&sc.gain, &vx, self.p.cs) {
                    ctx.gains
                        .push((u16::try_from(id).unwrap_or(u16::MAX), anchor));
                }
            }
        }
    }

    /// 07 E-7.13 / E-7.14 on the live count after a melee instance with base gain g > 0.
    fn combo_gain(&mut self, rec: &ShotRec, anchor: Anchor, t: i64) -> Result<(), EngineError> {
        let Some(mh) = rec.melee else {
            return Ok(());
        };
        let Some(m) = self.p.attacks.iter().find_map(|a| a.live.base.ra.melee) else {
            return Ok(());
        };
        if mh.gain <= 0.0 || m.combo_dur <= 0.0 {
            return Ok(());
        }
        self.rng.set_anchor(anchor)?;
        let ids = self.p.ids[0];
        let x = draw_floor_bernoulli(&mut self.rng, ids.combo_acc, m.p_acc);
        if m.p_gain < 1.0 && !draw_bernoulli(&mut self.rng, ids.combo_curse, m.p_gain) {
            return Ok(());
        }
        let g = mh.gain.floor() + f64::from(x);
        if g > 0.0 {
            self.st.combo.count += g;
            self.st.combo.expires_us = combo_timer(t, m.combo_dur);
        }
        Ok(())
    }

    /// 07 E-7.13b, one Relentless Combination event at `t` (a Slash proc of a melee instance applied, or one of its
    /// ticks): one point with chance p_RC (`combo_rc`), which rolls x_cb (`combo_acc`) and the riven curse p_gain
    /// (`combo_curse`), at the anchor of the instance that carried the proc (08 E-8.16 melee draws); a point refreshes
    /// the combo timer as a gain (E-7.14). Nothing when D_cb is undefined.
    fn combo_rc(&mut self, anchor: Anchor, t: i64) -> Result<(), EngineError> {
        let p = self.p;
        let Some((f, m)) = p
            .firing
            .iter()
            .enumerate()
            .find_map(|(f, fp)| p.attacks[fp.pos].live.base.ra.melee.map(|m| (f, m)))
        else {
            return Ok(());
        };
        if m.p_rc <= 0.0 || m.combo_dur <= 0.0 {
            return Ok(());
        }
        self.combo_to(f, t, self.step != Step::Other);
        self.rng.set_anchor(anchor)?;
        let ids = p.ids[0];
        if !draw_bernoulli(&mut self.rng, ids.combo_rc, m.p_rc) {
            return Ok(());
        }
        let x = draw_floor_bernoulli(&mut self.rng, ids.combo_acc, m.p_acc);
        if m.p_gain < 1.0 && !draw_bernoulli(&mut self.rng, ids.combo_curse, m.p_gain) {
            return Ok(());
        }
        self.st.combo.count += 1.0 + f64::from(x);
        self.st.combo.expires_us = combo_timer(t, m.combo_dur);
        Ok(())
    }

    // ---- damage ----

    /// Effective armor at σ (05 E-5.10 with the Heat strip of 03 E-3.8, Corrosive, the flat strip s_flat).
    fn armor_eff(&self, sigma: &McState, own: &crate::enemy::ArmorStrips, layered: bool) -> f64 {
        let en = &self.p.cs.enemy;
        if en.armor0 <= 0.0 {
            return 0.0;
        }
        let mut s = en.target_strips(&self.p.ctx, own, 0.0, layered);
        let s_flat =
            sigma.armor_strip_flat + en.ext.flat_strip_rate * sigma.t_us as f64 / TIME_GRID_PER_S;
        s.flat *= en.flat_factor(s_flat);
        en.effective_armor(
            &s,
            heat::strip_value(&self.p.ctx, &sigma.heat),
            distinct::stacks(sigma, StatusType::COR),
        )
    }

    /// The target state an instance sees (05 E-12): the stacks of σ, A_eff, the build's vulnerabilities, the class.
    fn tsv_of(&mut self, d: &Dmg) -> TargetStateView {
        let layered = self.layered();
        let stacks = self.sigma_counts();
        let armor_eff = match self.sigma_armor {
            Some((s, l, a)) if self.step == Step::P4a && s == d.strips && l == layered => a,
            _ => {
                let a = self.armor_eff(&self.st, &d.strips, layered);
                if self.step == Step::P4a {
                    self.sigma_armor = Some((d.strips, layered, a));
                }
                a
            }
        };
        TargetStateView {
            stacks,
            armor_eff,
            vuln: *d.vuln,
            status_instance: d.status_instance,
            part_dr: d.part_dr,
            class: d.class,
            adapt_res: [0.0; N_DT],
            shield_up: false,
        }
    }

    /// The enemy side of one instance on every view of the pass (pass V) or routed (passes L, L0), landed at `t`,
    /// against the current state: σ_S during P4a (the shot's procs wait for P4b), the target at landing
    /// time for status damage (CD-05).
    fn land_now(&mut self, d: &Dmg, t: i64, direct: bool) -> Result<ViewDamage, EngineError> {
        let mut tsv = self.tsv_of(d);
        self.land_tsv(d, &mut tsv, t, direct)
    }

    /// The stack counts of the current state. During P4a, where the state cannot change (03 §7.1: the shot's procs
    /// wait for P4b), they are σ_S, cached in `Pass::sigma` (filled at the event's start by the uptime integral, which
    /// reads the same state); elsewhere they are read afresh.
    fn sigma_counts(&mut self) -> [u8; N_ST] {
        if self.step != Step::P4a {
            return distinct::stack_counts(&self.st);
        }
        match self.sigma {
            Some(c) => c,
            None => {
                let c = distinct::stack_counts(&self.st);
                self.sigma = Some(c);
                c
            }
        }
    }

    fn land_tsv(
        &mut self,
        d: &Dmg,
        tsv: &mut TargetStateView,
        t: i64,
        direct: bool,
    ) -> Result<ViewDamage, EngineError> {
        let p = self.p;
        let en = &p.cs.enemy;
        let terms = HitTerms::part(en, d.part_index, d.m_dps);
        let mut out = ViewDamage::new();
        match self.kind {
            PassKind::View { .. } => {
                for vi in 0..self.views.len() {
                    let view = self.views[vi];
                    let (w, layer, hterms) = match view {
                        View::Overguard => (&d.w_og, Layer::OG, terms),
                        View::Shield => (&d.w_sh, Layer::SH, terms),
                        View::Armor => (&d.w, Layer::HP, terms),
                        _ => (&d.w, Layer::HP, terms.health_view()),
                    };
                    let types = instance_on_layer_types_with(&p.ctx, w, layer, tsv, &hterms, en);
                    let total: f64 = types.iter().sum();
                    self.credit_view(vi, d, t, total, &types, direct);
                    out.push(total);
                }
            }
            PassKind::Layered { armor_ignored } => {
                tsv.shield_up = self.st.pools.sh > 0.0;
                if let Some(ad) = adaptation_of(p.ctx.rules, en) {
                    tsv.adapt_res = adapt_res(ad, &self.st.pools.adaptation);
                }
                let hterms = if armor_ignored {
                    terms.health_view()
                } else {
                    terms
                };
                // ST-9 reads the OG values only while OG > 0 and the SH values only while SH > 0 (05 E-5.25).
                let og = if self.st.pools.og > 0.0 {
                    instance_on_layer_types_with(&p.ctx, &d.w_og, Layer::OG, tsv, &hterms, en)
                } else {
                    [0.0; N_DT]
                };
                let sh = if self.st.pools.sh > 0.0 {
                    instance_on_layer_types_with(&p.ctx, &d.w_sh, Layer::SH, tsv, &hterms, en)
                } else {
                    [0.0; N_DT]
                };
                let hp = instance_on_layer_types_with(&p.ctx, &d.w, Layer::HP, tsv, &hterms, en);
                let lh = LayeredHit::from_types(&og, &sh, &hp, en.shield_bypass, 1.0, d.gate);
                let total = self.route(&lh, t, d.attack, d.source)?;
                // The layered view's window damage: the routed total, split by type in proportion to the health
                // values for a direct instance (08 §8.2).
                if !self.out.views.is_empty() {
                    let hp_sum: f64 = hp.iter().sum();
                    let types: wfd_model::DamageVec = std::array::from_fn(|i| {
                        if hp_sum > 0.0 {
                            total * hp[i] / hp_sum
                        } else {
                            0.0
                        }
                    });
                    self.credit_view(0, d, t, total, &types, direct && hp_sum > 0.0);
                }
                out.push(total);
            }
        }
        Ok(out)
    }

    /// Credits one view's damage of an instance to the window, the pending sum, the bins and the breakdown.
    fn credit_view(
        &mut self,
        vi: usize,
        d: &Dmg,
        t: i64,
        total: f64,
        types: &wfd_model::DamageVec,
        direct: bool,
    ) {
        let p = self.p;
        let v = &mut self.out.views[vi];
        if t <= p.t_win_us {
            v.landed += total;
            let k = ((t / p.bin_us) as usize).min(p.n_bins - 1);
            v.bins[k] += total;
            if p.breakdown {
                if direct {
                    v.add_direct(d.attack, types);
                } else if total != 0.0 {
                    v.add_source((d.attack, d.source), total);
                }
            }
        } else {
            v.pending += total * d.pending_frac;
        }
    }

    /// ST-9 routing in a layered pass (05 E-5.25 with the shield gate): the kill, the TTK breakdown, the 05 §10.5 gap
    /// flag, the Magnetic break proc on a layer break (03 §13).
    fn route(
        &mut self,
        lh: &LayeredHit,
        t: i64,
        attack: AttackIdx,
        source: SourceKind,
    ) -> Result<f64, EngineError> {
        if self.killed.is_some() {
            return Ok(0.0);
        }
        let p = self.p;
        let en = &p.cs.enemy;
        // 05 §10.5: a gap of more than 3 s before an instance that reaches a damaged shield, no live Magnetic stack.
        if en.shield_regen_possible
            && let Some(prev) = self.last_hit_us
            && self.st.pools.sh < en.pools[Layer::SH.index()]
            && distinct::stacks(&self.st, StatusType::MAG) == 0
            && t - prev > grid(MC_SHIELD_REGEN_GAP_S)
            && let Some(x) = self.out.ttk.as_mut()
        {
            x.shield_regen = true;
        }
        self.last_hit_us = Some(t);
        let r = route_layered(
            &p.ctx,
            lh,
            &mut self.st.pools,
            t as f64 / TIME_GRID_PER_S,
            en,
            &p.thresholds,
            true,
        );
        let dealt: f64 = r.dealt.iter().sum();
        if p.breakdown
            && let Some(x) = self.out.ttk.as_mut()
        {
            match x.breakdown.iter_mut().find(|(k, _)| *k == (attack, source)) {
                Some((_, v)) => *v += dealt,
                None => x.breakdown.push(((attack, source), dealt)),
            }
        }
        if r.killed {
            self.killed = Some(t);
        }
        if (r.og_broken || r.sh_broken) && self.killed.is_none() {
            let layer = if r.og_broken { Layer::OG } else { Layer::SH };
            if self.step == Step::P4a {
                // 03 §7.1 P4b: the break proc of an instance of S after the procs of that instance.
                self.pending_breaks.push(layer);
            } else {
                self.magnetic_break(layer, t)?;
            }
        }
        Ok(dealt)
    }

    /// Moves the layer breaks of the instance just processed (P4a) to the shot's context: their break procs go right
    /// after the procs pushed so far, i.e. after the procs of the instance that broke the layer (03 §7.1 P4b).
    fn flush_breaks(&mut self, ctx: &mut ShotCtx) {
        let at = ctx.procs.len();
        for layer in self.pending_breaks.drain(..) {
            ctx.breaks.push((at, layer));
        }
    }

    /// 03 E-3.10, §13: the Magnetic break proc of a layer break (layered passes). Its m = 0 tick lands at once (a
    /// break in P2 or in step c: before the next group), or in step c when the proc is created in step b (03 §7.1).
    fn magnetic_break(&mut self, layer: Layer, t: i64) -> Result<(), EngineError> {
        let n_mag = distinct::stacks(&self.st, StatusType::MAG);
        if n_mag == 0 {
            return Ok(());
        }
        let newest = self.st.stacks[StatusType::MAG.index()]
            .iter()
            .max_by_key(|e| (e.t_apply_us, e.seq))
            .map_or(AttackIdx(0), |e| e.source);
        let Some(pos) = self.p.pos(newest).or(Some(0)) else {
            return Ok(());
        };
        let src = BreakSource::of(&self.p.ctx, &self.p.attacks[pos].live.base.ra);
        let p_max = self.p.cs.enemy.pools[layer.index()];
        let cx = self.apply_ctx(newest, false);
        self.app_seq += 1;
        let seq = self.app_seq;
        if let Some((idx, e, _)) =
            apply::magnetic_break(&cx, &mut self.st, &src, n_mag, p_max, t, seq)
        {
            self.set_dot_meta(
                idx,
                ProcMeta {
                    class: InstanceClass {
                        radial: false,
                        melee: None,
                        tick: true,
                        ms_att: 1.0,
                    },
                    source: newest,
                    owner: None,
                    anchor: Anchor::default(),
                    t_us: t,
                    sc: 0.0,
                },
            );
            self.push_expiry(StatusType::ELE, e.seq, e.t_expire_us);
            if self.step != Step::P4b {
                self.land_one_dot(idx, t)?;
            }
        }
        Ok(())
    }

    // ---- P4b application ----

    fn set_dot_meta(&mut self, idx: u32, m: ProcMeta) {
        let i = idx as usize;
        if self.dot_meta.len() <= i {
            self.dot_meta.resize(i + 1, None);
        }
        self.dot_meta[i] = Some(m);
    }

    fn apply_proc(&mut self, pend: &Pending, t: i64, rag: bool) -> Result<(), EngineError> {
        let cx = self.apply_ctx(pend.p.source, rag);
        let applied = apply::apply(&cx, &mut self.st, &pend.p, t, &mut self.app_seq);
        for a in applied {
            self.after_apply(&pend.p, &pend.meta, &a, t)?;
        }
        Ok(())
    }

    /// Schedules what one application did (03 §7.1 P4b; `status::apply::Applied`).
    fn after_apply(
        &mut self,
        pa: &ProcApply,
        meta: &ProcMeta,
        a: &Applied,
        t: i64,
    ) -> Result<(), EngineError> {
        let s = pa.status;
        if let Some(e) = a.entry {
            self.push_expiry(s, e.seq, e.t_expire_us);
        }
        // 07 E-7.13b: the application of a Slash proc carried by a melee instance is a Relentless Combination event.
        if s == StatusType::SLA
            && meta.class.melee == Some(true)
            && (a.entry.is_some() || a.dot.is_some())
        {
            self.combo_rc(meta.anchor, t)?;
        }
        if let Some(idx) = a.dot {
            self.set_dot_meta(idx, *meta);
            if let Some(d) = self.st.dots[idx as usize] {
                let first = dot::tick_time_us(&self.p.ctx, s, t, 0);
                if first > t {
                    self.push_dot_tick(idx, d.seq, first);
                }
            }
        }
        if let Some(until) = a.frozen_until {
            self.frozen_source = pa.source;
            self.push(
                until,
                Phase::Transitions,
                SubKey::NONE,
                McEventKind::FrozenEnd,
                Anchor::default(),
            );
        }
        if let Some(until) = a.single_until
            && let Some(slot) = distinct::single_slot(s)
            && let Some(x) = self.st.single[slot as usize]
        {
            self.push_expiry(s, x.seq, until);
        }
        if let Some(until) = a.ragdoll_until {
            self.push(
                until,
                Phase::Transitions,
                SubKey::NONE,
                McEventKind::RagdollEnd,
                Anchor::default(),
            );
        }
        if let Some(h) = a.heat {
            if h.ignited
                && let Some(log) = self.out.timeline.as_mut()
            {
                log.heat_ignite(t as f64 / TIME_GRID_PER_S);
            }
            if let Some(q) = self.st.heat.pool.last() {
                self.proc_meta.insert(q.seq, *meta);
            }
            self.push_heat_events();
        }
        if let Some(f) = a.fuse
            && self.st.blast_fuses.iter().any(|x| x.seq == f.seq)
        {
            self.proc_meta.insert(f.seq, *meta);
            self.push(
                f.t_expire_us,
                Phase::Damage,
                SubKey::tick_group(f.seq),
                McEventKind::BlastFuse { id: f.seq as u32 },
                f.anchor,
            );
        }
        if let Some(h) = a.blast_now {
            let v = blast::host_hit(&self.p.ctx, h, 1.0);
            let m_og = pa.snap.map_or(1.0, |x| x.m_og);
            self.blast_host_hit(v, v * m_og, meta, t)?;
        }
        for f in &a.blast.detonated {
            let v = blast::host_hit(&self.p.ctx, blast::stack_value(&f.snap), 1.0);
            let m = self.proc_meta.remove(&f.seq).unwrap_or(*meta);
            self.blast_host_hit(v, v * f.snap.m_og, &m, t)?;
        }
        Ok(())
    }

    /// One Blast host instance H_det (03 E-3.9: natural expiry in P2, a detonation or an SD ≤ −1 proc in P4b) of the
    /// stack described by `meta`, then Xata's Whisper's detonation extra hit right after it (04 E-4.13a; 03 §7.1 P2
    /// and P4b): for each extra-hit kind of the stack's source attack with the `blast_detonation` trigger,
    /// `XH_det = H_det·p_xh·(1 + F)·(1 + E_all)` on the weapon side, its Void roll with `"xd/<effect key>/sc_count"`
    /// at the anchor of the instance whose proc created the stack (08 E-8.16) and that instance's SC; its procs are
    /// applied at once.
    fn blast_host_hit(
        &mut self,
        v: f64,
        v_og: f64,
        meta: &ProcMeta,
        t: i64,
    ) -> Result<(), EngineError> {
        let p = self.p;
        let pending = if meta.t_us <= p.t_win_us { 1.0 } else { 0.0 };
        self.land_status_damage(
            StatusType::BLA,
            v,
            v_og,
            meta,
            t,
            meta.owner,
            SourceKind::Blast,
            pending,
        )?;
        let Some(pos) = p.pos(meta.source) else {
            return Ok(());
        };
        if self.killed.is_some() {
            return Ok(());
        }
        let ap = &p.attacks[pos];
        let res = &ap.live.base;
        if !res.mechs.iter().any(|m| {
            matches!(&m.mechanic, wfd_model::Mechanic::ExtraHit(x)
                if x.triggers.contains(&wfd_model::XhTrigger::BlastDetonation))
        }) {
            return Ok(());
        }
        // The parent outcome the mechanic reads: the stack's inducing instance (anchor, attack, SC, class); the
        // schedule record is only read for a Lifted duration (none here).
        let Some(shot) = p
            .firing
            .iter()
            .flat_map(|f| f.sched.shots.iter())
            .find(|r| r.index == meta.anchor.i && u16::from(r.attack.0) == meta.anchor.a)
            .or_else(|| p.firing.iter().find_map(|f| f.sched.shots.first()))
        else {
            return Ok(());
        };
        let ra = &res.ra;
        let parent = InstanceOutcome {
            inst: Instance {
                kind: InstanceKind::Direct,
                anchor: meta.anchor,
                attack: meta.source,
                shot,
            },
            part: ra.part.direct,
            w: HitWeaponSide {
                w: [0.0; N_DT],
                total: 0.0,
                faction: ra.faction,
                part: ra.part.direct.factor,
            },
            tier: TierOutcome::Rolled { k: 0, c: 1.0 },
            procs: ProcOutcome::Rolled([0; N_ST]),
            seed: 0.0,
            sc: meta.sc,
            class: InstanceClass {
                tick: false,
                ..meta.class
            },
            v_sd: ra.status.dot_vuln,
        };
        let cx = EvalCtx {
            stage: p.ctx,
            cs: p.cs,
            coeffs: ap.live.coeffs(),
            conditions: ap.live.conditions(),
        };
        self.rng.set_anchor(meta.anchor)?;
        let mut sink = McSink::new();
        for m in &res.mechs {
            mechanics::extra_hit::on_blast_hit(
                &cx,
                m,
                ra,
                &parent,
                v,
                t as f64 / TIME_GRID_PER_S,
                meta.anchor,
                &mut self.rng,
                &mut sink,
            );
        }
        for h in &sink.hits {
            self.derived(None, ap, h, ra, t, meta.owner, pending)?;
        }
        let rag = self.st.ragdoll_until.is_some_and(|u| t < u);
        let xmeta = ProcMeta { t_us: t, ..*meta };
        for pa in &sink.procs {
            self.apply_proc(
                &Pending {
                    p: *pa,
                    meta: xmeta,
                },
                t,
                rag,
            )?;
        }
        Ok(())
    }

    fn push_dot_tick(&mut self, idx: u32, seq: u64, t: i64) {
        self.push(
            t,
            Phase::Damage,
            SubKey::tick_group(seq),
            McEventKind::DotTick { id: idx },
            Anchor::default(),
        );
    }

    /// Pushes the pending Heat events (pulse, episode end, strip step) not yet in the heap.
    fn push_heat_events(&mut self) {
        let h = &self.st.heat;
        let pulse = heat::next_pulse_time(h);
        let end = (h.live && h.t_exp != i64::MAX).then_some(h.t_exp);
        let strip = heat::next_strip_step(h);
        let sub = SubKey::tick_group(h.pool.first().map_or(0, |q| q.seq));
        if let Some(t) = pulse
            && self.heat_pulse_at != Some(t)
            && t <= self.horizon_us().max(t)
        {
            self.heat_pulse_at = Some(t);
            self.push(
                t,
                Phase::Damage,
                sub,
                McEventKind::HeatPulse,
                Anchor::default(),
            );
        }
        if let Some(t) = end
            && self.heat_end_at != Some(t)
        {
            self.heat_end_at = Some(t);
            self.push(
                t,
                Phase::HeatEnd,
                SubKey::NONE,
                McEventKind::HeatEnd,
                Anchor::default(),
            );
        }
        if let Some(t) = strip
            && self.strip_at.is_none_or(|x| t < x)
        {
            self.strip_at = Some(t);
            self.push(
                t,
                Phase::Transitions,
                SubKey::NONE,
                McEventKind::HeatStrip,
                Anchor::default(),
            );
        }
    }

    // ---- P2 damage ----

    /// A DoT tick event of the DoT instance with creation number `seq` in slab slot `idx` (the event's sub-key is
    /// that number, so an event of a freed slot that a newer DoT reuses is stale): lands the tick group of the
    /// instance (ELE and GAS grouped with every instance of the status due at this time, 03 E-3.5) unless it already
    /// landed with an older group. A DoT cancelled by a cap replacement (03 §6.2) frees its slot when its pending tick
    /// comes up.
    fn dot_tick(&mut self, idx: u32, seq: u64, t: i64) -> Result<(), EngineError> {
        let Some(Some(d)) = self.st.dots.get(idx as usize).copied() else {
            return Ok(());
        };
        if d.seq != seq {
            return Ok(());
        }
        if d.cancelled {
            self.st.dots[idx as usize] = None;
            return Ok(());
        }
        if d.next_tick >= d.snap.ticks
            || dot::tick_time_us(&self.p.ctx, d.status, grid(d.snap.t_proc), d.next_tick) != t
        {
            return Ok(());
        }
        self.land_group(idx, t)
    }

    /// Lands every zero-delay tick due at `t` (P4c), grouped. A zero-delay DoT cancelled before its m = 0 tick (a cap
    /// replacement in the same step b) has no pending event: its slot is freed here.
    fn land_due_ticks(&mut self, t: i64, zero_only: bool) -> Result<(), EngineError> {
        let ctx = self.p.ctx;
        for d in self.st.dots.iter_mut() {
            if d.is_some_and(|x| {
                x.cancelled
                    && x.next_tick == 0
                    && dot::tick_time_us(&ctx, x.status, grid(x.snap.t_proc), 0) == t
            }) {
                *d = None;
            }
        }
        let mut due: Vec<(u64, u32)> = self
            .st
            .dots
            .iter()
            .enumerate()
            .filter_map(|(k, d)| {
                let d = d.as_ref()?;
                (!d.cancelled
                    && (!zero_only || d.next_tick == 0)
                    && d.next_tick < d.snap.ticks
                    && dot::tick_time_us(&self.p.ctx, d.status, grid(d.snap.t_proc), d.next_tick)
                        == t)
                    .then_some((d.seq, k as u32))
            })
            .collect();
        due.sort_unstable();
        for (_, k) in due {
            let still = self.st.dots[k as usize].is_some_and(|d| {
                !d.cancelled
                    && dot::tick_time_us(&self.p.ctx, d.status, grid(d.snap.t_proc), d.next_tick)
                        == t
            });
            if still {
                self.land_group(k, t)?;
            }
        }
        Ok(())
    }

    fn land_one_dot(&mut self, idx: u32, t: i64) -> Result<(), EngineError> {
        self.land_group(idx, t)
    }

    /// Lands the tick group of `idx` at `t` (03 E-3.5): the instance alone (SLA, TOX, a Magnetic-break instance) or
    /// every live ELE/GAS instance of the status due at `t`, valued `(Σ S_p·X_p + a·X_p₀)`, credited to the procs in
    /// proportion to their terms (08 §4.6).
    fn land_group(&mut self, idx: u32, t: i64) -> Result<(), EngineError> {
        let Some(d0) = self.st.dots[idx as usize] else {
            return Ok(());
        };
        let s = d0.status;
        let mut members: SmallVec<[u32; 4]> = SmallVec::new();
        members.push(idx);
        if matches!(s, StatusType::ELE | StatusType::GAS) && !d0.magnetic_break {
            for (k, d) in self.st.dots.iter().enumerate() {
                let k = k as u32;
                if k == idx {
                    continue;
                }
                if let Some(d) = d
                    && d.status == s
                    && !d.cancelled
                    && !d.magnetic_break
                    && d.next_tick < d.snap.ticks
                    && dot::tick_time_us(&self.p.ctx, s, grid(d.snap.t_proc), d.next_tick) == t
                {
                    members.push(k);
                }
            }
            members.sort_by_key(|k| self.st.dots[*k as usize].map_or(u64::MAX, |d| d.seq));
        }
        let ctx = self.p.ctx;
        let snaps: SmallVec<[(u32, ProcSnapshot); 4]> = members
            .iter()
            .filter_map(|k| self.st.dots[*k as usize].map(|d| (*k, d.snap)))
            .collect();
        let (value, value_og, shares): (f64, f64, SmallVec<[(u32, f64); 4]>) = if d0.magnetic_break
        {
            let v = d0.snap.seed;
            (v, v, smallvec::smallvec![(idx, 1.0)])
        } else {
            let a = if snaps.first().is_some_and(|(_, p)| p.plus_one) {
                dot::dot_acc(&ctx)
            } else {
                0.0
            };
            let mut sum = 0.0;
            let mut sum_og = 0.0;
            let mut parts: SmallVec<[(u32, f64); 4]> = SmallVec::new();
            for (i, (k, sn)) in snaps.iter().enumerate() {
                let x = tick_mult(&ctx, sn, s);
                let mut v = sn.seed * x;
                if i == 0 {
                    v += a * x;
                }
                sum += v;
                sum_og += v * sn.m_og;
                parts.push((*k, v));
            }
            let shares = parts
                .iter()
                .map(|(k, v)| (*k, if sum > 0.0 { v / sum } else { 0.0 }))
                .collect();
            (sum, sum_og, shares)
        };
        for k in &members {
            if let Some(d) = self.st.dots[*k as usize].as_mut() {
                d.next_tick += 1;
                let next = d.next_tick;
                let ticks = d.snap.ticks;
                let seq = d.seq;
                let tp = grid(d.snap.t_proc);
                let status = d.status;
                if next >= ticks {
                    self.st.dots[*k as usize] = None;
                } else {
                    let nt = dot::tick_time_us(&ctx, status, tp, next);
                    self.push_dot_tick(*k, seq, nt);
                }
            }
        }
        let meta = self
            .dot_meta
            .get(idx as usize)
            .copied()
            .flatten()
            .unwrap_or(ProcMeta::unknown(AttackIdx(0), Anchor::default()));
        let source = if d0.magnetic_break {
            SourceKind::MagneticBreak
        } else {
            SourceKind::Dot(s)
        };
        // 07 E-7.13b: each tick of a Slash proc carried by a melee instance is a Relentless Combination event.
        if s == StatusType::SLA && !d0.magnetic_break && meta.class.melee == Some(true) {
            self.combo_rc(meta.anchor, t)?;
        }
        // Pending share (08 §4.6): the members' shares whose proc was applied at or before t_win.
        let t_win = self.p.t_win_us;
        let pending: f64 = shares
            .iter()
            .filter(|(k, _)| {
                self.dot_meta
                    .get(*k as usize)
                    .copied()
                    .flatten()
                    .is_none_or(|m| m.t_us <= t_win)
            })
            .map(|(_, x)| *x)
            .sum();
        let per_view =
            self.land_status_damage(s, value, value_og, &meta, t, None, source, pending)?;
        // Credit (08 §4.6): each proc's share to its parity hit.
        for (k, share) in shares.iter() {
            let owner = self
                .dot_meta
                .get(*k as usize)
                .copied()
                .flatten()
                .and_then(|m| m.owner);
            if let Some(o) = owner {
                for (vi, x) in per_view.iter().enumerate() {
                    if let Some(h) = self
                        .out
                        .views
                        .get_mut(vi)
                        .and_then(|v| v.parity.get_mut(o as usize))
                    {
                        h.status += x * share;
                    }
                }
            }
        }
        Ok(())
    }

    /// One status damage instance (a tick group, a pulse, a Blast hit, a detonation) of weapon-side value `v`
    /// (`v_og` on overguard) on every view or routed; `owner` credits the whole of it to a parity hit.
    #[allow(clippy::too_many_arguments)]
    fn land_status_damage(
        &mut self,
        s: StatusType,
        v: f64,
        v_og: f64,
        meta: &ProcMeta,
        t: i64,
        owner: Option<u32>,
        source: SourceKind,
        pending_frac: f64,
    ) -> Result<SmallVec<[f64; 4]>, EngineError> {
        let ty = s.damage_type().unwrap_or(DamageType::TRU);
        let mut w = [0.0; N_DT];
        w[ty.index()] = v;
        let mut w_og = [0.0; N_DT];
        w_og[ty.index()] = v_og;
        let p = self.p;
        let src_ra = p.pos(meta.source).map(|i| &p.attacks[i].live.base.ra);
        let d = Dmg {
            w,
            w_sh: w,
            w_og,
            class: meta.class,
            part_index: 0,
            part_dr: 0.0,
            gate: 1.0,
            status_instance: true,
            attack: meta.source,
            source,
            m_dps: 1.0,
            vuln: src_ra.map_or(&NEUTRAL_VULN, |r| &r.target.vuln),
            strips: src_ra.map_or_else(crate::enemy::ArmorStrips::default, |r| r.target.strips),
            pending_frac,
        };
        let per = self.land_now(&d, t, false)?;
        if let Some(o) = owner {
            for (vi, x) in per.iter().enumerate() {
                if let Some(h) = self
                    .out
                    .views
                    .get_mut(vi)
                    .and_then(|v| v.parity.get_mut(o as usize))
                {
                    h.status += x;
                }
            }
        }
        Ok(per)
    }

    fn heat_pulse(&mut self, t: i64) -> Result<(), EngineError> {
        if self.heat_pulse_at != Some(t) {
            return Ok(());
        }
        self.heat_pulse_at = None;
        if heat::next_pulse_time(&self.st.heat) != Some(t) {
            self.push_heat_events();
            return Ok(());
        }
        let ctx = self.p.ctx;
        let v = heat::pulse_value(&ctx, &self.st.heat, t, 1.0);
        let v_og = heat::pulse_value_on_overguard(&ctx, &self.st.heat, t, 1.0);
        // Shares of the pool's procs (08 §4.6: S_q·X_q, the "+1" to the oldest).
        let pool: SmallVec<[(u64, f64); 4]> = {
            let mut first = true;
            let a = dot::dot_acc(&ctx);
            self.st
                .heat
                .pool
                .iter()
                .filter(|q| grid(q.snap.t_proc) < t)
                .map(|q| {
                    let x = tick_mult(&ctx, &q.snap, StatusType::HEA);
                    let mut y = q.snap.seed * x;
                    if first && q.snap.plus_one {
                        y += a * x;
                    }
                    first = false;
                    (q.seq, y)
                })
                .collect()
        };
        heat::land_pulse(&ctx, &mut self.st.heat, 1.0);
        let meta = pool
            .first()
            .and_then(|(s, _)| self.proc_meta.get(s).copied())
            .unwrap_or(ProcMeta::unknown(AttackIdx(0), Anchor::default()));
        let total: f64 = pool.iter().map(|(_, y)| y).sum();
        // Pending share (08 §4.6): the pool procs applied at or before t_win.
        let pending = if total > 0.0 {
            pool.iter()
                .filter(|(seq, _)| {
                    self.proc_meta
                        .get(seq)
                        .is_none_or(|m| m.t_us <= self.p.t_win_us)
                })
                .map(|(_, y)| y)
                .sum::<f64>()
                / total
        } else {
            1.0
        };
        let per = if v > 0.0 || v_og > 0.0 {
            self.land_status_damage(
                StatusType::HEA,
                v,
                v_og,
                &meta,
                t,
                None,
                SourceKind::Heat,
                pending,
            )?
        } else {
            SmallVec::new()
        };
        if total > 0.0 {
            for (seq, y) in &pool {
                if let Some(o) = self.proc_meta.get(seq).and_then(|m| m.owner) {
                    for (vi, x) in per.iter().enumerate() {
                        if let Some(h) = self
                            .out
                            .views
                            .get_mut(vi)
                            .and_then(|v| v.parity.get_mut(o as usize))
                        {
                            h.status += x * y / total;
                        }
                    }
                }
            }
        }
        self.push_heat_events();
        Ok(())
    }

    fn blast_fuse(&mut self, seq: u64, t: i64) -> Result<(), EngineError> {
        let Some(f) = blast::expire(&mut self.st.blast_fuses, seq) else {
            return Ok(());
        };
        if f.t_expire_us != t {
            return Ok(());
        }
        let v = blast::host_hit(&self.p.ctx, blast::stack_value(&f.snap), 1.0);
        let meta = self
            .proc_meta
            .remove(&seq)
            .unwrap_or(ProcMeta::unknown(f.source, f.anchor));
        self.blast_host_hit(v, v * f.snap.m_og, &meta, t)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Shot context

/// The state of one shot's P4 step: σ_S, the sequential CO count σ_S^{<j}, RAG of σ_S, and what P4b-P4d apply.
struct ShotCtx {
    seqc: SeqCount,
    rag: bool,
    attack: AttackIdx,
    procs: Vec<Pending>,
    cc: SmallVec<[(AttackIdx, SmallVec<[CrowdControl; 1]>); 1]>,
    lifted_ends: SmallVec<[(InstanceKind, bool); 4]>,
    flat_strip: SmallVec<[f64; 2]>,
    gains: SmallVec<[(u16, Anchor); 2]>,
    /// Magnetic break procs of layers broken in P4a: (index in `procs` before which the break proc goes, layer).
    breaks: SmallVec<[(usize, Layer); 1]>,
    /// Conditions whose `reset_on` event an instance of the shot was (applied in P4b before the gains).
    resets: SmallVec<[u16; 2]>,
    /// The step is a parent shot of the schedule (a delayed child event is not a use of 04 E-4.8 `consume_on`).
    parent_shot: bool,
    /// The parent shot is a heavy attack (`consume_on = next_heavy`).
    heavy: bool,
    detonate: bool,
    /// M_snp of the shot (06 E-6.16: every damage instance of shot i, its children and DoT seeds included, uses
    /// M_snp(c after shot i); a member of G, overview `mult_other`).
    sniper_m: f64,
}

impl ShotCtx {
    fn new(pass: &mut Pass, rec: &ShotRec, t: i64) -> ShotCtx {
        let caps = pass.caps(rec.attack);
        let st = &pass.st;
        let en = &pass.p.cs.enemy;
        let rag = st.ragdoll_until.is_some_and(|u| t < u);
        ShotCtx {
            seqc: SeqCount::of(
                st,
                &caps,
                en.immune,
                en.flags.contains(EnemyFlags::NO_FREEZE),
            ),
            rag,
            attack: rec.attack,
            procs: Vec::new(),
            cc: SmallVec::new(),
            lifted_ends: SmallVec::new(),
            flat_strip: SmallVec::new(),
            gains: SmallVec::new(),
            breaks: SmallVec::new(),
            resets: SmallVec::new(),
            parent_shot: false,
            heavy: rec.melee.is_some_and(|m| m.heavy > 0),
            detonate: false,
            sniper_m: pass.sniper_m,
        }
    }

    /// Adds `n` delivered procs of `s` to the sequential CO count (03 E-3.12; 04 E-4.1).
    fn seq_add(&mut self, s: StatusType, n: u8) {
        self.seqc.add(s, n, false);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Helpers

/// 06 E-6.24's gates of a child link in a run (T08a-R5): a headshot-only link (`needs_head`, inherited through the
/// chain) exists only when the root instance hit a part with the headshot flag; the stun gate (05 `cc_immune` false
/// and `og_present` false) removes the descendants of the stun-gated attack, not the attack itself (`needs_stun` of
/// the link and of its parent link): TV-06-27 gives 1 Zymos "Headshot Explosion" and 0 spores on an overguarded
/// target, where E-6.24's wording puts the gate on the explosion. The vector is followed, as T15a's
/// `ev::kernel::child_instances` does (CONTRACTS.md "T15a", "T16").
pub(crate) fn child_gate(
    needs_head: bool,
    needs_stun: bool,
    parent_stun: bool,
    head: bool,
    stunnable: bool,
) -> bool {
    (!needs_head || head) && !(needs_stun && parent_stun && !stunnable)
}

/// Adds the one-tick weapon-side value of a DoT proc to a timeline record (08 §8.9; 03 E-3.5 with the proc's
/// snapshot), one value per status (the first proc of a status gives it). Blast and the non-damaging statuses have
/// no tick.
fn timeline_tick(ctx: &StageCtx, pa: &ProcApply, out: &mut SmallVec<[(StatusType, f64); 4]>) {
    let s = pa.status;
    if s == StatusType::BLA || out.iter().any(|(x, _)| *x == s) {
        return;
    }
    if let Some(snap) = &pa.snap {
        out.push((s, dot::dot_tick(ctx, snap, s)));
    }
}

/// The anchor (a, i, j) of a damage instance (08 E-8.0): j < 0xFF00 and i < 0xFFFFF, below the sentinel anchors of
/// E-8.16 (`RngIndexRange` otherwise; never saturated or wrapped).
fn instance_anchor(a: u16, i: u32, j: u32) -> Result<Anchor, EngineError> {
    if j >= 0xFF00 {
        return Err(EngineError::RngIndexRange {
            what: "sub-instance index j".into(),
            value: u64::from(j),
        });
    }
    if i >= Anchor::RUN_I {
        return Err(EngineError::RngIndexRange {
            what: "shot index i".into(),
            value: u64::from(i),
        });
    }
    Ok(Anchor { a, i, j: j as u16 })
}

/// The glaive throw hit of a Volatile explosion record (07 E-7.36): the schedule emits the explosion right after its
/// throw, at the throw's hit time.
fn volatile_throw(shots: &[ShotRec], i: usize) -> Option<&ShotRec> {
    let rec = shots.get(i)?;
    let t = grid(rec.hit);
    shots[..i]
        .iter()
        .rev()
        .take_while(|s| grid(s.hit) == t)
        .find(|s| s.melee.is_some_and(|m| m.kind == MeleeKind::Thrown))
}

/// The `VarCtx` of an instance (live variables, `crate::mc::live`): σ_S is the current run state during P4a (the
/// shot's procs are applied in P4b, 03 §7.1).
#[allow(clippy::too_many_arguments)]
fn make_vx<'v>(
    p: &Prepared,
    st: &'v McState,
    layered: bool,
    sniper_m: f64,
    rec: &'v ShotRec,
    t: i64,
    pellet: u32,
    kind: InstanceKind,
    outcome: Option<(u32, bool)>,
) -> VarCtx<'v> {
    let combo_m = p
        .attacks
        .iter()
        .find_map(|a| a.live.base.ra.melee)
        .map_or(1.0, |m| {
            crate::resolve::melee::combo_mult(st.combo.count, m.k_tier, m.m_cap)
        });
    VarCtx {
        st,
        shot: rec,
        t_us: t,
        pellet: u16::try_from(pellet).unwrap_or(u16::MAX),
        kind_bit: match kind {
            InstanceKind::Radial => 1 << 1,
            InstanceKind::ExtraHit => 1 << 3,
            _ => 1,
        },
        hp_frac: layered.then(|| {
            let max = p.cs.enemy.hp_max();
            if max > 0.0 { st.pools.hp / max } else { 1.0 }
        }),
        combo_m,
        sniper_m,
        reloaded_fraction: reloaded_fraction(p, rec),
        health_view_value: p.health_view_value,
        outcome,
        layer: Layer::HP,
    }
}

/// (Mag − left)/Mag of the latest reload of the shot's attack before the shot (06 ReloadRec).
fn reloaded_fraction(p: &Prepared, rec: &ShotRec) -> f64 {
    for f in &p.firing {
        let r = f
            .sched
            .reloads
            .iter()
            .rev()
            .find(|r| r.attack == rec.attack && r.end <= rec.fire);
        if let Some(r) = r {
            return r.reloaded_fraction;
        }
    }
    0.0
}

/// `floor + Bernoulli(frac)` with one draw only when the fractional part is nonzero (08 E-8.17; the mechanics'
/// convention, `crate::mechanics::floor_bernoulli`).
pub(crate) fn draw_floor_bernoulli(rng: &mut McRng, id: MechanicId, x: f64) -> u32 {
    if x <= 0.0 || !x.is_finite() {
        return 0;
    }
    let n = x.floor();
    let f = x - n;
    if f > 0.0 {
        n as u32 + u32::from(rng.next_u(id) < f)
    } else {
        n as u32
    }
}

/// `Bernoulli(p)` with no draw for a certain outcome (08 E-8.17).
pub(crate) fn draw_bernoulli(rng: &mut McRng, id: MechanicId, p: f64) -> bool {
    if p <= 0.0 {
        return false;
    }
    if p >= 1.0 {
        return true;
    }
    rng.next_u(id) < p
}

fn scale(w: &wfd_model::DamageVec, c: f64) -> wfd_model::DamageVec {
    std::array::from_fn(|t| w[t] * c)
}

/// Part DR of the part an instance is evaluated on (05 E-5.20): the T-03 part (index 0) or the body part (1).
fn part_dr(p: &Prepared, radial: bool) -> f64 {
    p.cs.enemy
        .parts
        .get(usize::from(radial))
        .map_or(0.0, |x| x.part_dr)
}

/// g(instance) of 05 E-5.25: 1 for a weak-point hit (a direct instance on a weak point), 0 for a slam radial, 0.05
/// otherwise.
fn gate_factor(part: HitPart, radial: bool, rec: &ShotRec) -> f64 {
    if !radial && part.weak_point {
        1.0
    } else if radial && rec.flags.contains(ShotFlags::SLAM) {
        0.0
    } else {
        MC_SHIELD_GATE_FACTOR
    }
}

/// The ProcApply of one own proc of the instance (`mechanics::proc_apply` with its snapshot).
fn mechanics_proc(
    ctx: &StageCtx,
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    s: StatusType,
    snap: Option<ProcSnapshot>,
) -> ProcApply {
    let i = s.index();
    let d = match s {
        StatusType::LIF => crate::status::rules::lifted_duration(out.inst.shot.melee.map(|m| m.m)),
        _ => crate::status::rules::duration(
            ctx,
            s,
            crate::status::rules::sd_eff(ra.status.sd, ra.status.sd_type[i]),
        ),
    };
    ProcApply {
        status: s,
        anchor: out.inst.anchor,
        source: out.inst.attack,
        stacks: 1,
        duration: d,
        snap: if is_damaging(s) { snap } else { None },
    }
}

/// 07 E-7.14: the timer end of a gain or a heavy at `t` (none when D_cb is undefined or infinite).
fn combo_timer(t: i64, d_cb: f64) -> Option<i64> {
    (d_cb > 0.0 && d_cb.is_finite()).then(|| t + grid(d_cb))
}

/// The on-time and period (µs) of a switch condition (08 E-8.18; the compiled `CondKind::Switch`).
pub fn switch_cycle(on: f64, period: f64) -> (i64, i64) {
    (grid(on.max(0.0)), grid(period.max(0.0)))
}

/// Whether the switch is on at `t`: on during [φ + kT, φ + kT + on).
fn switch_on_at(s: &SwitchState, t: i64) -> bool {
    if s.period_us <= 0 {
        return false;
    }
    let x = (t - s.phase_us).rem_euclid(s.period_us);
    x < s.on_us
}

/// The next boundary after `t` (exclusive) where the switch changes.
fn next_switch(s: &SwitchState, t: i64) -> Option<i64> {
    if s.period_us <= 0 || s.on_us <= 0 || s.on_us >= s.period_us {
        return None;
    }
    let x = (t - s.phase_us).rem_euclid(s.period_us);
    let base = t - x;
    let next = if x < s.on_us {
        base + s.on_us
    } else {
        base + s.period_us
    };
    Some(next)
}

/// The facts of one instance its condition triggers read (04 §4.1).
#[derive(Debug, Clone, Copy)]
struct InstEvent {
    k: u32,
    weak_point: bool,
    headshot: bool,
    procs: [u8; N_ST],
    any_delivered: bool,
    rec_flags: ShotFlags,
    melee_kind: Option<MeleeKind>,
}

/// The trigger of a gain condition (`Cond::Trigger`, or the one trigger inside `All`/`Any`).
fn gain_trigger(c: &wfd_model::Cond) -> Option<TriggerId> {
    match c {
        wfd_model::Cond::Trigger { trigger, .. } => Some(trigger.clone()),
        wfd_model::Cond::All(v) | wfd_model::Cond::Any(v) => v.iter().find_map(gain_trigger),
        _ => None,
    }
}

/// The chance per event of a gain condition's trigger (04 E-4.8; at the picked rank, L1).
fn trigger_chance(c: &wfd_model::Cond) -> f64 {
    match c {
        wfd_model::Cond::Trigger { chance, .. } => *chance,
        wfd_model::Cond::All(v) | wfd_model::Cond::Any(v) => v
            .iter()
            .map(trigger_chance)
            .find(|x| *x < 1.0)
            .unwrap_or(1.0),
        _ => 1.0,
    }
}

/// Whether an own-event trigger (04 §4.1, class (b)) fires on the instance. Triggers of other kinds (reloads, kills,
/// external events) are not instance events.
fn trigger_fires(t: &TriggerId, e: &InstEvent) -> bool {
    match t {
        TriggerId::OnHit => true,
        TriggerId::OnCrit => e.k >= 1,
        TriggerId::OnTier1Crit => e.k == 1,
        TriggerId::OnBigCrit => e.k >= 2,
        TriggerId::OnWeakPointHit => e.weak_point,
        TriggerId::OnHeadshot => e.headshot,
        TriggerId::OnStatus(s) => e.procs[s.index()] > 0,
        TriggerId::OnAnyStatus => e.any_delivered,
        TriggerId::OnPlainHit => e.k == 0 && !e.any_delivered,
        TriggerId::FirstShot => e.rec_flags.contains(ShotFlags::FIRST),
        TriggerId::LastShot => e.rec_flags.contains(ShotFlags::LAST),
        TriggerId::OnMeleeInput(_) => e.rec_flags.contains(ShotFlags::INPUT_START),
        TriggerId::OnThrow => e.melee_kind == Some(MeleeKind::Thrown),
        _ => false,
    }
}

/// Whether the non-trigger conjuncts of a condition hold for the instance (04 E-4.8 filters; 04 §4.2 activity).
pub fn filter_holds(c: &wfd_model::Cond, vx: &VarCtx, cs: &CompiledScenario) -> bool {
    match c {
        wfd_model::Cond::Always | wfd_model::Cond::Trigger { .. } => true,
        wfd_model::Cond::Target(p) => target_pred(p, vx, cs),
        wfd_model::Cond::Shot(s) => match s {
            wfd_model::ShotPos::FirstOfMagazine => vx.shot.flags.contains(ShotFlags::FIRST),
            wfd_model::ShotPos::LastOfMagazine { .. } => vx.shot.flags.contains(ShotFlags::LAST),
            #[allow(unreachable_patterns)]
            _ => true,
        },
        wfd_model::Cond::Attack(_) => true,
        wfd_model::Cond::All(v) => v.iter().all(|x| filter_holds(x, vx, cs)),
        wfd_model::Cond::Any(v) => v.iter().any(|x| filter_holds(x, vx, cs)),
    }
}

/// A class (a) target predicate on σ_S (03 E-3.12; 05 thresholds in the layered pass; 08 §4.5 in the views).
pub fn target_pred(p: &wfd_model::TargetPred, vx: &VarCtx, cs: &CompiledScenario) -> bool {
    use wfd_model::TargetPred as T;
    let st = vx.st;
    match p {
        T::HasStatus(s) => distinct::present(st, *s),
        T::StatusCountAtLeast(k) => distinct::count(st) >= *k,
        T::DistinctBelow(k) => distinct::count(st) < *k,
        T::Frozen => st.frozen_until.is_some(),
        T::HealthBelow(x) => match vx.hp_frac {
            Some(f) => f < *x,
            None => vx.health_view_value > 0.0,
        },
        T::Eximus => cs.eximus,
        // Not simulated (domain-model.md §12.2): true; their uptimes are switches when they gate a nonlinear use.
        T::Marked | T::Incapacitated | T::Debuffed(_) => true,
    }
}

/// The condition value of an id for `StateVar::CondStacks` (re-export for the timeline and tests).
pub fn condition_value(id: u16, vx: &VarCtx, cs: &CompiledScenario) -> f64 {
    cond_value(id, vx, cs)
}

/// The stack condition of a compiled condition, if it is one.
pub fn stack_cond(cs: &CompiledScenario, id: u16) -> Option<&StackCond> {
    match &cs.conditions.get(usize::from(id))?.kind {
        CondKind::Stacks(s) => Some(s),
        _ => None,
    }
}

#[cfg(test)]
mod cond_event_tests {
    use serde_json::json;
    use wfd_model::{ClassSet, Cond, DamageType, EffectKey, ItemId, StackModel, TriggerId, View};

    use super::*;
    use crate::compile::conditions::CompiledCondition;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::tests::{Fx, braton_base, synth};
    use crate::schedule::ReloadRec;
    use crate::stats::EffectRef;

    fn cond(key: &str, trigger: TriggerId, stacks: serde_json::Value) -> CompiledCondition {
        let m: StackModel = serde_json::from_value(stacks).expect("a stack model");
        CompiledCondition {
            source: EffectRef {
                item: ItemId(0),
                effect: 0,
            },
            key: EffectKey::new(key),
            class: ClassSet::B,
            kind: CondKind::Stacks(Box::new(StackCond {
                gain: Cond::Trigger {
                    trigger,
                    chance: 1.0,
                    hit_unit: Default::default(),
                    bind_chance: None,
                    chance_rank: None,
                },
                active: Cond::Always,
                stacks: Some(m),
            })),
        }
    }

    /// Processes every event at or before `t` (s).
    fn run_to(pass: &mut Pass, t: f64) {
        while pass
            .heap
            .peek()
            .is_some_and(|Reverse(HeapEv(e))| e.t_us <= grid(t))
        {
            assert!(pass.step().expect("an event"));
        }
    }

    fn stacks(pass: &Pass, id: usize) -> u16 {
        mechanics::conditions::stacks(&pass.st.conditions[id])
    }

    /// 04 E-4.8 and 06 §5.9 in a run: an "on reload" condition gains at the reload start and expires D later; a
    /// `reset_on = on_reload` counter returns to 0 at the reload; a `consume_on = next_shot` condition is consumed by the
    /// next parent shot (P4b, before that shot's own gain).
    #[test]
    fn reload_gains_resets_and_consumes() {
        let fx = Fx::mini();
        let (base_cs, base_ra) = braton_base(&fx);
        let mut cs = synth::neutral(&base_cs, 10.0, 10.0, 0.0, 1e12);
        cs.conditions = vec![
            cond(
                "t#reload",
                TriggerId::OnReload,
                json!({ "max": 1, "duration": 2.0 }),
            ),
            cond(
                "t#hits",
                TriggerId::OnHit,
                json!({ "max": 5, "reset_on": { "on": "on_reload" } }),
            ),
            cond(
                "t#surge",
                TriggerId::OnHit,
                json!({ "max": 3, "consume_on": "next_shot" }),
            ),
        ];
        let ra = synth::plain(
            &base_ra,
            100.0,
            &[(DamageType::IMP, 1.0)],
            1.0,
            0.0,
            1.0,
            0.0,
            &[],
        );
        let mut sched = synth::shots(&[0.0, 1.0, 3.0, 4.0]);
        sched.reloads.push(ReloadRec {
            attack: sched.shots[0].attack,
            index: 1,
            start: 1.5,
            end: 2.5,
            from_empty: true,
            ammo_before: 0.0,
            reloaded_fraction: 1.0,
        });
        let p = synth::prepared(fx.gd.bundle(), &cs, ra, Default::default(), sched, 1.0);
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let mut pass = Pass::new(
            &p,
            PassKind::View { og: false },
            &[View::Health],
            0,
            0,
            &mut ord,
            &mut cache,
        );
        pass.start().expect("start");
        run_to(&mut pass, 0.0);
        assert_eq!(
            (stacks(&pass, 0), stacks(&pass, 1), stacks(&pass, 2)),
            (0, 1, 1)
        );
        run_to(&mut pass, 1.0);
        // The second shot consumed the first shot's stack, then gained its own.
        assert_eq!(
            (stacks(&pass, 0), stacks(&pass, 1), stacks(&pass, 2)),
            (0, 2, 1)
        );
        run_to(&mut pass, 1.5);
        assert_eq!(
            (stacks(&pass, 0), stacks(&pass, 1)),
            (1, 0),
            "reload gain and reset"
        );
        run_to(&mut pass, 3.0);
        assert_eq!((stacks(&pass, 0), stacks(&pass, 1)), (1, 1));
        run_to(&mut pass, 3.5);
        assert_eq!(stacks(&pass, 0), 0, "expired at 1.5 + 2");
    }
}

#[cfg(test)]
mod review_fix_tests {
    #![allow(clippy::float_cmp)] // integer combo counts and exact zero sums
    use wfd_model::{DamageType, StatusType, View};

    use super::*;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::tests::{Fx, NIKANA, braton_base, synth};
    use crate::schedule::{CcMask, MeleeHit};
    use crate::status::dot::ProcSnapshot;

    fn melee_hit(kind: MeleeKind) -> MeleeHit {
        MeleeHit {
            kind,
            input: 0,
            strike: 0,
            s_phys: [0.0; 3],
            forced: [0.0; N_ST],
            r_in: 1.0,
            heavy: 0,
            m: 1.0,
            m_dmg: 1.0,
            m_b: 1.0,
            gain: 0.0,
            gain_extra: 0.0,
            n_anim: 0,
            n_thr: 0,
            gunblade_pellets: false,
            cc: CcMask::NONE,
        }
    }

    /// Processes every event at or before `t` (s).
    fn run_to(pass: &mut Pass, t: f64) {
        while pass
            .heap
            .peek()
            .is_some_and(|Reverse(HeapEv(e))| e.t_us <= grid(t))
        {
            assert!(pass.step().expect("an event"));
        }
    }

    /// 07 E-7.13b in MC: with p_RC = 1 each Slash proc of a melee instance adds one point when it is applied and one
    /// at each of its ticks (`combo_rc`); with p_RC = 0 none.
    #[test]
    fn relentless_combination_events_follow_the_slash_proc_and_its_ticks() {
        let fx = Fx::mini();
        let (base_cs, base_ra) = braton_base(&fx);
        let (n_cs, n_cb) = fx.compile(NIKANA);
        let nikana = crate::Engine::new(fx.gd.bundle()).resolve(&n_cs, &n_cb, n_cb.attacks[0]);
        let mut m = nikana.melee.expect("a melee attack");
        m.combo_dur = 100.0;
        m.initial_combo = 0.0;
        m.p_acc = 0.0;
        m.p_gain = 1.0;
        let cs = synth::neutral(&base_cs, 10.0, 10.0, 0.0, 1e12);
        for (p_rc, want) in [(1.0, [1.0, 7.0]), (0.0, [0.0, 0.0])] {
            let mut ra = synth::plain(
                &base_ra,
                100.0,
                &[(DamageType::PUN, 1.0)],
                1.0,
                0.0,
                1.0,
                0.0,
                &[],
            );
            ra.melee = Some(crate::resolve::MeleeResolved { p_rc, ..m });
            let mut sched = synth::shots(&[0.0]);
            let mut h = melee_hit(MeleeKind::Light);
            h.forced[StatusType::SLA.index()] = 1.0;
            sched.shots[0].melee = Some(h);
            let p = synth::prepared(fx.gd.bundle(), &cs, ra, Default::default(), sched, 1.0);
            let mut ord = OrdinalTable::new();
            let mut cache = LiveCache::new();
            let mut pass = Pass::new(
                &p,
                PassKind::View { og: false },
                &[View::Health],
                0,
                0,
                &mut ord,
                &mut cache,
            );
            pass.start().expect("start");
            run_to(&mut pass, 0.0);
            assert_eq!(pass.st.combo.count, want[0], "p_RC {p_rc}: after the hit");
            run_to(&mut pass, 6.0);
            assert_eq!(
                pass.st.combo.count, want[1],
                "p_RC {p_rc}: after the six ticks"
            );
        }
    }

    /// A DoT tick event is valid only for the DoT it was pushed for (its creation number is the event's sub-key): a
    /// newer DoT reusing the slot is not landed by the stale event; a cancelled DoT frees its slot at its event.
    #[test]
    fn stale_dot_tick_events_do_not_land() {
        let fx = Fx::mini();
        let (base_cs, base_ra) = braton_base(&fx);
        let cs = synth::neutral(&base_cs, 10.0, 10.0, 0.0, 1e12);
        let ra = synth::plain(
            &base_ra,
            100.0,
            &[(DamageType::PUN, 1.0)],
            1.0,
            0.0,
            1.0,
            0.0,
            &[],
        );
        let p = synth::prepared(
            fx.gd.bundle(),
            &cs,
            ra,
            Default::default(),
            synth::shots(&[]),
            1.0,
        );
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let mut pass = Pass::new(
            &p,
            PassKind::View { og: false },
            &[View::Health],
            0,
            0,
            &mut ord,
            &mut cache,
        );
        let snap = ProcSnapshot {
            seed: 100.0,
            elem_dot: 0.0,
            f_tick: 0.0,
            a_sd: 0.0,
            a_sd_type: 0.0,
            v_sd: 1.0,
            m_og: 1.0,
            t_proc: 0.0,
            ticks: 6,
            mbd: 0.0,
            plus_one: false,
        };
        pass.st.dots.push(Some(crate::mc::state::DotInst {
            status: StatusType::SLA,
            seq: 7,
            snap,
            next_tick: 0,
            cancelled: false,
            magnetic_break: false,
        }));
        let t1 = grid(1.0);
        pass.dot_tick(0, 3, t1).expect("stale event");
        assert_eq!(pass.st.dots[0].map(|d| d.next_tick), Some(0));
        assert_eq!(pass.out.views[0].landed, 0.0);
        pass.dot_tick(0, 7, t1).expect("its event");
        assert_eq!(pass.st.dots[0].map(|d| d.next_tick), Some(1));
        assert!(pass.out.views[0].landed > 0.0);
        if let Some(d) = pass.st.dots[0].as_mut() {
            d.cancelled = true;
        }
        pass.dot_tick(0, 7, grid(2.0)).expect("cancelled");
        assert!(
            pass.st.dots[0].is_none(),
            "the cancelled DoT's slot is freed"
        );
    }

    /// 03 §7.1 P4b: a layer broken in P4a gets its Magnetic break proc right after the procs of the instance that
    /// broke it (before the next instance's procs), and its m = 0 tick lands in step c.
    #[test]
    fn break_procs_follow_the_breaking_instance() {
        let fx = Fx::mini();
        let (base_cs, base_ra) = braton_base(&fx);
        let cs = synth::neutral(&base_cs, 10.0, 10.0, 50.0, 1e12);
        let ra = synth::plain(
            &base_ra,
            100.0,
            &[(DamageType::PUN, 1.0)],
            1.0,
            0.0,
            1.0,
            0.0,
            &[],
        );
        let p = synth::prepared(
            fx.gd.bundle(),
            &cs,
            ra,
            Default::default(),
            synth::shots(&[]),
            1.0,
        );
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let mut pass = Pass::new(
            &p,
            PassKind::Layered {
                armor_ignored: false,
            },
            &[View::Layered],
            0,
            0,
            &mut ord,
            &mut cache,
        );
        let rec = &p.firing[0].sched.shots;
        assert!(rec.is_empty());
        let shot = synth::shots(&[0.0]).shots[0];
        let mut ctx = ShotCtx::new(&mut pass, &shot, 0);
        let pend = |a: u16| Pending {
            p: ProcApply {
                status: StatusType::IMP,
                anchor: Anchor { a, i: 0, j: 0 },
                source: AttackIdx(0),
                stacks: 1,
                duration: 6.0,
                snap: None,
            },
            meta: ProcMeta::unknown(AttackIdx(0), Anchor::default()),
        };
        // Instance 0 pushes two procs and breaks the shield; instance 1 pushes one.
        ctx.procs.push(pend(0));
        ctx.procs.push(pend(0));
        pass.step = Step::P4a;
        pass.pending_breaks.push(Layer::SH);
        pass.flush_breaks(&mut ctx);
        ctx.procs.push(pend(1));
        assert_eq!(ctx.breaks.as_slice(), &[(2, Layer::SH)]);
    }
}
