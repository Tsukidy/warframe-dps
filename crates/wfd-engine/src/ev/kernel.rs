//! The EV kernel (08 E-8.9; engine.md §7.1): one target-state point for one instance and one view. Given the expected
//! state at time τ (Poisson means μ_s(τ) for every status in `ra.mask`, combo, condition-stack expectations, shot marks)
//! it returns the expected direct damage per pellet, the expected DoT damage per proc of each DoT status landing at τ,
//! the expected extra-hit damage and the expected procs per pellet. Only statuses in `ra.mask` are visited and
//! `e^{−μ}` is cached per status per point. The state types here are the ones the mechanic traits read
//! (`mechanics`, engine.md §2.1); they are fixed size. The kernel gets the evaluation context ([`EvalCtx`]: rules,
//! compat flags, trace, the compiled scenario with the scaled enemy and toggles, the attack's dynamic terms) and the
//! instance it evaluates (contract review ENG-1). Owner: T15a.

use smallvec::SmallVec;
use wfd_model::{
    CoCountMode, CoFlags, DamageType, DamageVec, Layer, N_ST, StatKey, StatusType, View,
};

use crate::enemy::{
    HitTerms, InstanceClass, ScaledEnemy, TargetStateView, debuff_mult,
    instance_on_layer_types_with,
};
use crate::ev::distinct::{
    SiblingPass, Siblings, distinct_law, expected_n, group_of, group_presence, indicator, own_procs,
};
use crate::ev::dot::{DotTerm, ProcCount};
use crate::ev::joint::{ArmModel, CritDeltas, CritModel, HeatDist, TierMarginal, arm_expect};
use crate::ev::poisson::LiveCount;
use crate::instance::{
    DerivedHit, Instance, InstanceKind, InstanceOutcome, ProcOutcome, TierOutcome,
};
use crate::mc::events::Anchor;
use crate::mechanics::{MechInst, mechanic_impl};
use crate::outputs::SourceKind;
use crate::resolve::base::BaseVector;
use crate::resolve::point::a_buckets;
use crate::resolve::scalar::base_scalar_resolved;
use crate::resolve::{N_MECH, ResolvedAttack};
use crate::schedule::{ShotFlags, ShotRec};
use crate::state::{StateVar, hit_kind_bit};
use crate::status::ProcSnapshot;
use crate::status::blast::stack_value;
use crate::status::dot::{InducingHit, dot_acc, dot_tick, snapshot, tick_mult};
use crate::status::extra_hit::HitWeaponSide;
use crate::status::rules::{duration, first_tick, k_dot, nullified, sd_eff};
use crate::{EvalCtx, StageCtx};

/// Largest number of dynamic conditions one build holds in EV (`CompiledBuild.conditions`: class (b) stacks,
/// class (c)/(u) on/off switches, dynamic target predicates; `StateVar::CondStacks`, `StateVar::Switch`). A build
/// with more is rejected at L2 (`EngineError::UnsupportedMechanic` naming the first effect beyond the limit).
pub const MAX_COND_VARS: usize = 16;

/// The expected target and attacker state at one point τ (08 E-8.3, E-8.4; engine.md §2.1). Fixed size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointState {
    /// Time τ (s).
    pub t: f64,
    /// μ_s(τ): expected random own procs of s alive at τ (E-8.4).
    pub mu: [f64; N_ST],
    /// N_c,s(τ): certain own procs alive (forced procs, overview 4.2).
    pub certain: [u8; N_ST],
    /// Z_s(τ): probability that no random own proc of s is alive (used when N_c,s = 0).
    pub z: [f64; N_ST],
    /// N_ext,s (T-43 / T-06; 03 §6.3).
    pub n_ext: [u8; N_ST],
    /// P_H, the probability that a Heat episode is live (08 §5.4).
    pub heat_present: f64,
    /// P(k_h = 0 … 4), the Heat strip-counter distribution (E-8.6, E-8.7).
    pub heat_strip: [f64; 5],
    /// c̄, the expected-path melee combo count (07 §6.9); 0 for ranged attacks.
    pub combo: f64,
    /// Sniper combo multiplier at τ (06 §7.2).
    pub sniper_combo: f64,
    /// Expected stacks of each class (b) condition of the build (04 E-4.9, 08 E-8.15), indexed by position in
    /// `CompiledBuild.conditions` ([`EvalCtx::conditions`]); 0 for conditions of another kind.
    pub cond_stacks: [f64; MAX_COND_VARS],
    /// On/off groups of 08 E-8.9 step 4c (A-12): per condition of the build (same index as `cond_stacks`), the
    /// probability that its class (c)/(u) switch is on at this point: u_e for a free switch, 1 or 0 when the walk
    /// evaluates one branch of the mixture (`E = u_e·E[term | on] + (1 − u_e)·E[term | off]`, the same branch for the
    /// instance and every tick of the DoT it seeds). Addition, contract review ENG-11.
    pub switch_on: [f64; MAX_COND_VARS],
    /// ρ_RAG,e, the probability that the target is ragdolled before the shot of the instance's event (08 E-8.27,
    /// A-13, 02 E-2.13a); the kernel evaluates the event in the branches RAG = 0 and RAG = 1 and mixes them (E-8.2,
    /// TV-08-30). 0 in the `overguard` view and on `cc_immune` targets (08 §4.5). Addition, contract review ENG-11.
    pub rag: f64,
    /// s_flat(τ): expected count-weighted flat armor-strip points of the earlier qualifying hits (05 E-5.11, §19;
    /// 08 E-8.9 step 5; gap G-16), from which the kernel forms f_flat. Addition, contract review ENG-11.
    pub s_flat: f64,
    /// `og_present` of the point (03 E-3.2, 08 §4.5): true in the `overguard` view; on the layered EV path (E-8.21)
    /// the expected OG pool > 0. Addition, contract review ENG-11.
    pub og_present: bool,
    /// The expected HP fraction HP/HP_max before the instance on the layered EV path (E-8.21), for health-threshold
    /// predicates under T-02 `simulated` (08 §4.5); 1 in the non-depleting views. Addition, contract review ENG-11.
    pub hp_frac: f64,
    /// Expected counters of `counter_bonus` mechanics, per `mech.<n>` slot.
    pub counters: [f64; N_MECH],
    /// The instance's schedule marks: first and last shot of a magazine, reloaded fraction (06 E-6.13).
    pub marks: ShotMarks,
    /// Index j of the instance within its shot (sequential-pellet correction of 00 §4.2).
    pub pellet: u32,
}

/// Schedule marks of one instance (06 E-6.13, `Cond::Shot`, `Per::ReloadedFraction`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShotMarks {
    /// First shot of its magazine.
    pub first: bool,
    /// Last shot of its magazine.
    pub last: bool,
    /// Reloaded fraction of the latest reload while it lasts (0 before the first reload).
    pub reloaded_fraction: f64,
}

/// Expected outputs of one point (engine.md §7.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointOut {
    /// Expected direct damage per pellet on the view.
    pub direct: f64,
    /// Expected direct damage per pellet by final type.
    pub per_type: DamageVec,
    /// Expected DoT damage per proc of each DoT status landing at τ.
    pub dot_per_proc: [f64; N_ST],
    /// Expected extra-hit damage per pellet.
    pub extra: f64,
    /// Expected procs per pellet by status.
    pub procs: [f64; N_ST],
}

/// Accumulator of one instance's expected contributions on one view (engine.md §2.1): direct damage per type and per
/// source, DoT registrations, extra hits, proc masses.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EvAcc {
    /// The view being evaluated.
    pub view: Option<View>,
    /// Expected direct damage.
    pub direct: f64,
    /// Expected direct damage by final type.
    pub per_type: DamageVec,
    /// Expected damage by source (08 §8.2).
    pub per_source: SmallVec<[(SourceKind, f64); 8]>,
    /// DoT procs registered by the instance (their ticks are evaluated at their landing times, CD-05).
    pub dots: SmallVec<[DotReg; 4]>,
    /// Instances derived from this one by its mechanics (extra hits, Melee Duplicate copy, flat damage on proc), on
    /// the weapon side: the kernel applies the enemy side of the view jointly with the parent's state (08 E-8.9 step
    /// 1). Addition, contract review ENG-1 (typed extra hits).
    pub hits: SmallVec<[DerivedHit; 2]>,
    /// Expected damage on the view of the derived instances in `hits` (filled by the kernel).
    pub extra: f64,
    /// Expected procs by status.
    pub procs: [f64; N_ST],
}

/// An expected DoT proc registered at an instance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DotReg {
    /// The status.
    pub status: StatusType,
    /// Expected number of procs (weight).
    pub weight: f64,
    /// Snapshotted weapon-side terms (the inducing hit's expected crit, OQ-017 decision).
    pub snap: ProcSnapshot,
}

/// Expected proc events a mechanic adds for one proc event e (08 E-8.2: h_{s,e} presence, m_{s,e} mass).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ProcMass {
    /// m_{s,e}: expected procs of s.
    pub mass: [f64; N_ST],
    /// h_{s,e}: probability of at least one proc of s.
    pub presence: [f64; N_ST],
    /// Certain procs of s (presence 1, overview 4.2).
    pub certain: [u8; N_ST],
}

/// E-8.9: the kernel at one point for the instance `inst` of attack `ra` on `view`, in the context `cx` (the enemy
/// side of E-12 / 05 E-5.24 through `cx.cs.enemy`, the toggles of `cx.cs`, the attack's dynamic terms
/// `cx.coeffs`). The mechanics of the attack are called with the instance's expected outcome. T15a.
///
/// The point form of the frozen contract: the instance is pellet `st.pellet` of its shot, and the earlier pellets of
/// the shot are instances of the same attack at the same state (the sequential-pellet correction of 00 §4.2, 08
/// E-8.10); the Heat state is the marginal of `PointState` ([`HeatDist::from_marginals`]); the attack's mechanics are
/// read from the bundle's effect keys of `cx.cs` only through the evaluator-facing [`instance`], which takes them. This
/// form calls no mechanic (it has no `MechSet`); [`event`] is the full form the evaluators use.
pub fn point(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    inst: &Instance,
    st: &PointState,
    view: View,
) -> PointOut {
    let es = EvState::of(st, ra, view);
    let spec = InstanceSpec {
        kind: inst.kind,
        w: 1.0,
        pellet: st.pellet,
        radial: inst.kind == InstanceKind::Radial || inst.shot.flags.contains(ShotFlags::RADIAL),
    };
    // The earlier pellets of the shot: instances of the same attack at the same state.
    let first = instance(
        cx,
        &[],
        ra,
        inst.shot,
        &spec,
        &es,
        &Siblings::default(),
        view,
        es.point.rag,
    );
    let mut pass = SiblingPass::default();
    for _ in 0..st.pellet {
        pass.add(1.0, &first.presence, &first.eta, &first.certain);
    }
    let out = if st.pellet == 0 {
        first
    } else {
        instance(
            cx,
            &[],
            ra,
            inst.shot,
            &spec,
            &es,
            &pass.siblings(),
            view,
            es.point.rag,
        )
    };
    let mut dot_per_proc = [0.0; N_ST];
    for d in &out.dots {
        let i = d.status.index();
        if out.eta[i] > 0.0 {
            dot_per_proc[i] += d.tick(out.tick_factor[i], &|_| out.tick_factor[i]) / out.eta[i];
        }
    }
    PointOut {
        direct: out.direct,
        per_type: out.per_type,
        dot_per_proc,
        extra: out.extra,
        procs: out.eta,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The evaluator-facing kernel: one instance, one proc event

/// The expected target state one consumer sees (08 E-8.3, E-8.4, E-8.6): the frozen [`PointState`] with the live
/// counts of every status in the E-8.3 form under the caps of the view (03 E-3.2, 08 §4.5) and the Heat strip law
/// split into its live and dead parts. Addition of T15a.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvState {
    /// The point state (schedule marks, combo, conditions, ρ_RAG, s_flat, og_present …).
    pub point: PointState,
    /// The live count of each status (`LiveCount::cap` per the view).
    pub live: [LiveCount; N_ST],
    /// The Heat state.
    pub heat: HeatDist,
}

impl EvState {
    /// The state of `st` for an instance of `ra` on `view`: the counts of `st.mu`, `st.certain`, `st.z`, `st.n_ext`
    /// with `ra.status.caps` (`caps_og` when `og_present` or on the overguard view), the Heat state from the
    /// marginals.
    pub fn of(st: &PointState, ra: &ResolvedAttack, view: View) -> EvState {
        let og = st.og_present || view == View::Overguard;
        let caps = if og {
            &ra.status.caps_og
        } else {
            &ra.status.caps
        };
        let mut live = [LiveCount::default(); N_ST];
        for s in 0..N_ST {
            live[s] = LiveCount {
                certain: u32::from(st.certain[s]),
                mu: st.mu[s],
                z: st.z[s],
                n_ext: st.n_ext[s],
                cap: caps[s],
            };
        }
        EvState {
            point: *st,
            live,
            heat: HeatDist::from_marginals(st.heat_present, &st.heat_strip),
        }
    }

    /// A fresh target (00 §4.1, 08 §4.4): no statuses but the external stacks of `ra` (T-43, T-06), the caps of the
    /// view.
    pub fn fresh(ra: &ResolvedAttack, view: View) -> EvState {
        let mut p = fresh_point();
        p.n_ext = ra.status.n_ext;
        p.og_present = view == View::Overguard;
        EvState::of(&p, ra, view)
    }

    /// [`EvState::fresh`] with every class (c)/(u) switch of the build at its uptime u_e = on/period (the free switch
    /// of `PointState::switch_on`; 08 E-8.9 step 4c mixes its branches where a nonlinear use needs them).
    pub fn fresh_in(cx: &EvalCtx, ra: &ResolvedAttack, view: View) -> EvState {
        let mut st = EvState::fresh(ra, view);
        st.point.switch_on = switch_uptimes(cx);
        st
    }

    /// P(present_s) before the instance (03 E-3.12): the live count, the Heat episode for HEA.
    pub fn presence(&self, s: StatusType) -> f64 {
        if s == StatusType::HEA {
            let ext = self.live[s.index()].n_ext >= 1;
            return if ext { 1.0 } else { self.heat.presence() };
        }
        self.live[s.index()].presence()
    }
}

/// u_e = on/period of each switch condition of the build, by position in `cx.conditions` (04 §4.3).
pub fn switch_uptimes(cx: &EvalCtx) -> [f64; MAX_COND_VARS] {
    let mut out = [0.0; MAX_COND_VARS];
    for (p, id) in cx.conditions.iter().enumerate().take(MAX_COND_VARS) {
        if let Some(crate::compile::CompiledCondition {
            kind: crate::compile::CondKind::Switch { on, period },
            ..
        }) = cx.cs.conditions.get(usize::from(*id))
            && *period > 0.0
        {
            out[p] = (on / period).clamp(0.0, 1.0);
        }
    }
    out
}

/// The fresh [`PointState`] (08 §4.4): no stacks, Heat dead at k_h = 0, no ragdoll, full health, combo 0, sniper
/// combo multiplier 1.
pub fn fresh_point() -> PointState {
    PointState {
        t: 0.0,
        mu: [0.0; N_ST],
        certain: [0; N_ST],
        z: [1.0; N_ST],
        n_ext: [0; N_ST],
        heat_present: 0.0,
        heat_strip: [1.0, 0.0, 0.0, 0.0, 0.0],
        combo: 0.0,
        sniper_combo: 1.0,
        cond_stacks: [0.0; MAX_COND_VARS],
        switch_on: [0.0; MAX_COND_VARS],
        rag: 0.0,
        s_flat: 0.0,
        og_present: false,
        hp_frac: 1.0,
        counters: [0.0; N_MECH],
        marks: ShotMarks::default(),
        pellet: 0,
    }
}

/// What instance of a shot the kernel evaluates (08 §4.2, E-8.0, E-8.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InstanceSpec {
    /// The kind.
    pub kind: InstanceKind,
    /// The existence weight w_ι (08 E-8.2: frac(MS) for the last pellet, p_dup·P(k = 1) for a Melee Duplicate copy;
    /// the T-41 fraction is applied by [`event`]).
    pub w: f64,
    /// j within the shot (κ_ms and the `ExtraPellet` G members on j ≥ 1, 00 E-11, 01 §4.8).
    pub pellet: u32,
    /// A radial instance (rad' = 0, the radial part, 02 E-2.10).
    pub radial: bool,
}

/// The expected outcome of one instance on one view in one RAG branch (08 E-8.9, E-8.2, E-8.11). Addition of T15a.
#[derive(Debug, Clone, PartialEq)]
pub struct InstanceEv {
    /// Expected direct damage (given that the instance exists).
    pub direct: f64,
    /// Expected direct damage by final type.
    pub per_type: DamageVec,
    /// Expected damage of the derived instances (extra hits, flat damage on proc), with their weights.
    pub extra: f64,
    /// Expected damage by source (08 §8.2).
    pub per_source: SmallVec<[(SourceKind, f64); 8]>,
    /// E[c] of the instance (08 E-8.9 step 3).
    pub e_c: f64,
    /// E[n_j], the CO count of the instance (08 E-8.10).
    pub e_n: f64,
    /// E[n_COL,j] (08 E-8.10).
    pub e_n_col: f64,
    /// E[Y] of the instance (the CO term at its expectation).
    pub e_y: f64,
    /// The tier law marginal over PUN (02 E-2.9).
    pub tiers: TierMarginal,
    /// P(k ≥ 1) (02 E-2.7, E-2.9; `on_crit` triggers, 04 E-4.9).
    pub p_crit: f64,
    /// P(k ≥ 2) (`on_big_crit`, 04 E-4.21).
    pub p_big: f64,
    /// E[N_s] of the instance's procs (its own and its mechanics'; 08 E-8.2 η per instance).
    pub eta: [f64; N_ST],
    /// A_s: P(≥ 1 delivered proc of s).
    pub presence: [f64; N_ST],
    /// Certain procs of s (forced, delivered in this branch).
    pub certain: [f64; N_ST],
    /// m_s: the crit-weighted proc mass.
    pub mass: [f64; N_ST],
    /// DoT registrations (own procs and the mechanics').
    pub dots: SmallVec<[DotTerm; 4]>,
    /// v of 08 E-8.2: the expected weapon-side Heat pool value the instance adds (S·X·m of its Heat procs).
    pub heat_v: f64,
    /// The expected enemy factor of a tick of each DoT status at this state (E[F_s(τ)], view of the instance), for
    /// the point form.
    pub tick_factor: [f64; N_ST],
    /// Melee Duplicate copies the mechanics emitted (08 §4.2): evaluated by [`event`] as later instances of the shot.
    pub copies: SmallVec<[DerivedHit; 1]>,
}

/// The layer a view evaluates and whether its armor applies (05 §18, 08 E-8.1b): `armor` and `health` read HP
/// (health with arm = 1), `shield` SH, `overguard` OG; the layered view's non-depleting stand-in is the armor view.
pub fn view_layer(view: View) -> (Layer, bool) {
    match view {
        View::Health => (Layer::HP, false),
        View::Armor | View::Layered => (Layer::HP, true),
        View::Shield => (Layer::SH, false),
        View::Overguard => (Layer::OG, false),
    }
}

/// The debuff group a layer reads (03 E-3.3, 05 E-12): Viral on health, Magnetic on shield and overguard.
fn debuff_status(layer: Layer) -> StatusType {
    match layer {
        Layer::HP => StatusType::VIR,
        _ => StatusType::MAG,
    }
}

/// The dynamic terms of one instance on the rows the kernel applies linearly (08 §5.10: class (b) stacks and class
/// (c)/(u) uptimes in linear uses keep `u_e·v·m_e`; A-6), each the expectation of `coef·Π vars` at the point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct DynTerms {
    a: f64,
    faction: f64,
    co_flat: f64,
    co_status: f64,
    co_cold: f64,
    crit: CritDeltas,
}

/// E[var] at the point for the dynamic terms (08 §5.10; status-group variables at their marginal expectations: the
/// joint expansions of E-8.9 step 4 are the CO count's and the crit factor's, done by the kernel itself).
#[allow(clippy::too_many_arguments)]
fn var_mean(
    cx: &EvalCtx,
    v: &StateVar,
    es: &EvState,
    shot: &ShotRec,
    spec: &InstanceSpec,
    layer: Layer,
    sib: &Siblings,
) -> f64 {
    let pos = |id: u16| cx.conditions.iter().position(|c| *c == id);
    let st = &es.point;
    let combo_m = shot.melee.map_or(1.0, |m| m.m);
    match v {
        StateVar::CondStacks(id) => {
            pos(*id).map_or(0.0, |p| st.cond_stacks.get(p).copied().unwrap_or(0.0))
        }
        StateVar::Switch(id) => {
            pos(*id).map_or(0.0, |p| st.switch_on.get(p).copied().unwrap_or(0.0))
        }
        StateVar::Stacks(s) => es.live[s.index()].mean(),
        StateVar::Present(s) => es.presence(*s),
        StateVar::Frozen => {
            let col = &es.live[StatusType::COL.index()];
            if col.cap >= crate::spec_constants::COLD_FREEZE_STACKS && !st.og_present {
                col.pmf(u32::from(crate::spec_constants::COLD_FREEZE_STACKS))
            } else {
                0.0
            }
        }
        StateVar::Distinct => {
            let (present, ext) = presences(es);
            expected_n(&present, sib, &ext)
        }
        StateVar::DistinctBelow(k) | StateVar::DistinctAtLeast(k) => {
            let (present, ext) = presences(es);
            let law = distinct_law(&present, sib, &ext);
            let below: f64 = law.iter().take(usize::from(*k)).sum();
            if matches!(v, StateVar::DistinctBelow(_)) {
                below
            } else {
                1.0 - below
            }
        }
        StateVar::HealthBelow(x) => f64::from(u8::from(st.hp_frac < *x)),
        StateVar::ComboTier => combo_m,
        StateVar::SniperCombo => st.sniper_combo,
        StateVar::Counter(slot) => {
            let mech0 = StatKey::Mech(wfd_model::MechSlot::new(0).expect("mech slot 0")).index();
            usize::from(*slot)
                .checked_sub(mech0)
                .and_then(|n| st.counters.get(n))
                .copied()
                .unwrap_or(0.0)
        }
        StateVar::ReloadedFraction => st.marks.reloaded_fraction,
        StateVar::FirstShot => f64::from(u8::from(
            st.marks.first || shot.flags.contains(ShotFlags::FIRST),
        )),
        StateVar::LastShot => f64::from(u8::from(
            st.marks.last || shot.flags.contains(ShotFlags::LAST),
        )),
        // A hit-outcome gate weighs the term by its branch probability (domain-model.md §11.1); the kernel applies the
        // dynamic terms before the instance's tiers are known, so the gate enters through `outcome_weight` below.
        StateVar::Outcome { .. } => 1.0,
        StateVar::InstanceFlag(f) => {
            let tk = f.contains(wfd_model::InstanceFlags::TENNOKAI);
            f64::from(u8::from(!tk || shot.flags.contains(ShotFlags::TENNOKAI)))
        }
        StateVar::ExtraPellet => f64::from(u8::from(spec.pellet >= 1)),
        StateVar::HitKinds(mask) => {
            let bit = match spec.kind {
                InstanceKind::Radial => hit_kind_bit(wfd_model::HitKind::Radial),
                InstanceKind::ExtraHit => hit_kind_bit(wfd_model::HitKind::ExtraHit),
                _ => {
                    if spec.radial {
                        hit_kind_bit(wfd_model::HitKind::Radial)
                    } else {
                        hit_kind_bit(wfd_model::HitKind::Direct)
                    }
                }
            };
            f64::from(u8::from(mask & bit != 0))
        }
        StateVar::Layers(set) => f64::from(u8::from(set.has(layer))),
        StateVar::ComboAtLeast(n) => f64::from(u8::from(combo_m >= f64::from(*n))),
    }
}

/// The group presences before the shot and the external flags (03 E-3.12, 08 E-8.10).
fn presences(es: &EvState) -> ([f64; N_ST], [bool; N_ST]) {
    let mut p = [0.0; N_ST];
    let mut ext = [false; N_ST];
    for s in StatusType::ALL {
        let i = s.index();
        p[i] = es.presence(*s);
        ext[i] = es.live[i].n_ext >= 1;
    }
    (group_presence(&p), ext)
}

fn dyn_terms(
    cx: &EvalCtx,
    es: &EvState,
    shot: &ShotRec,
    spec: &InstanceSpec,
    layer: Layer,
    sib: &Siblings,
) -> DynTerms {
    let mut d = DynTerms::default();
    if cx.coeffs.is_empty() {
        return d;
    }
    let idx = |k: StatKey| k.index() as u16;
    for c in cx.coeffs {
        let mut v = c.coef;
        for var in &c.vars {
            v *= var_mean(cx, var, es, shot, spec, layer, sib);
        }
        match c.slot {
            s if s == idx(StatKey::BaseDmg) => d.a += v,
            s if s == idx(StatKey::Faction) => d.faction += v,
            s if s == idx(StatKey::CoFlat) => d.co_flat += v,
            s if s == idx(StatKey::CoPerStatus) => d.co_status += v,
            s if s == idx(StatKey::CoPerColdStack) => d.co_cold += v,
            s if s == idx(StatKey::CcRel) => d.crit.cc_rel += v,
            s if s == idx(StatKey::CcAbs) => d.crit.cc_abs += v,
            s if s == idx(StatKey::CdRel) => d.crit.cd_rel += v,
            s if s == idx(StatKey::CdAbs) => d.crit.cd_abs += v,
            _ => {}
        }
    }
    d
}

/// The CO terms of one instance: `Y = y_c + β·C` with `C = Σ_g b·I_g + c_cold·n_COL,j` over the counted groups (08
/// E-8.9 step 2; the flat part, the external types and a deterministic T-05 count are in `y_c`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoTerm {
    /// `y_const + y_per_cx·C_x + β·C_c`.
    pub y_c: f64,
    /// β (0 for the behaviour `none`).
    pub beta: f64,
    /// b per counted group (c_status; 0 with a deterministic T-05 count).
    pub b: f64,
    /// c_cold (Secondary Shiver per n_COL,j).
    pub c_cold: f64,
}

/// The factors of one instance's expectation that read status groups (08 E-8.9 steps 1-5): the crit factor (PUN,
/// COL), the debuff factor of the layer (VIR or MAG), the armor factor (COR and Heat), the CO count with its sibling
/// part; [`GroupModel::expect`] forms `E[Y·c·Deb·Arm]` as a sum of products over groups (step 4), never
/// `E[C]·E[rest]`.
struct GroupModel<'a> {
    co: CoTerm,
    cm: &'a CritModel,
    pun: &'a LiveCount,
    col: &'a LiveCount,
    deb: &'a LiveCount,
    deb_s: StatusType,
    deb_on: bool,
    cor: &'a LiveCount,
    heat: &'a HeatDist,
    arm: &'a ArmModel,
    present: [f64; N_ST],
    ext: [bool; N_ST],
    sib: &'a Siblings,
    g: &'a dyn Fn(u32) -> f64,
    /// Caches of E[c], E[Deb], E[A] (they do not depend on the CO term).
    cache: [std::cell::Cell<Option<f64>>; 3],
}

impl GroupModel<'_> {
    fn counted(&self, g: usize) -> bool {
        self.co.b != 0.0 && !self.ext[g] && g != StatusType::LIF.index()
    }

    /// The sibling-extended indicator of group g at its own count n (08 E-8.10).
    fn ind_at(&self, g: usize, n: u32) -> f64 {
        if n >= 1 { 1.0 } else { self.sib.a[g] }
    }

    fn cached(&self, i: usize, f: impl FnOnce() -> f64) -> f64 {
        if let Some(v) = self.cache[i].get() {
            return v;
        }
        let v = f();
        self.cache[i].set(Some(v));
        v
    }

    fn e_c(&self) -> f64 {
        self.cached(0, || {
            let one = |_: u32| 1.0;
            self.cm.expect(self.pun, self.col, self.g, &one, &one)
        })
    }

    fn e_deb(&self) -> f64 {
        self.cached(1, || {
            if self.deb_on {
                self.deb.expect(|n| debuff_mult(n8(n)))
            } else {
                1.0
            }
        })
    }

    fn e_arm(&self) -> f64 {
        self.cached(2, || {
            arm_expect(self.cor, self.heat, |n, x, _| self.arm.factor(n, x))
        })
    }

    /// `E[Y·c^[use_c]·Deb^[use_deb]·Arm]` with `Arm = w_a·A + w_u` (`arm` = `Some((w_a, w_u))`, else 1); the groups of
    /// `full` take their indicator at 1 (the two-time groups of a DoT seed, whose correlation with the tick the caller
    /// forms, [`DotTerm`]).
    fn expect(
        &self,
        use_c: bool,
        use_deb: bool,
        arm: Option<(f64, f64)>,
        full: &[StatusType],
    ) -> f64 {
        let one = |_: u32| 1.0;
        let e_c = if use_c { self.e_c() } else { 1.0 };
        let use_deb = use_deb && self.deb_on;
        let e_deb = if use_deb { self.e_deb() } else { 1.0 };
        let (w_a, w_u) = arm.unwrap_or((0.0, 1.0));
        let e_a = if w_a != 0.0 { self.e_arm() } else { 1.0 };
        let arm_mean = w_a * e_a + w_u;
        let mut v = self.co.y_c * e_c * e_deb * arm_mean;
        if self.co.beta == 0.0 {
            return v;
        }
        let mut c_sum = 0.0;
        for s in StatusType::ALL {
            let g = s.index();
            if group_of(*s) != g || !self.counted(g) {
                continue;
            }
            let b = self.co.b;
            if full.contains(s) {
                c_sum += b * e_c * e_deb * arm_mean;
            } else if *s == StatusType::PUN && use_c {
                let e = self
                    .cm
                    .expect(self.pun, self.col, self.g, &|n| self.ind_at(g, n), &one);
                c_sum += b * e * e_deb * arm_mean;
            } else if *s == StatusType::COL && use_c {
                let e = self
                    .cm
                    .expect(self.pun, self.col, self.g, &one, &|n| self.ind_at(g, n));
                c_sum += b * e * e_deb * arm_mean;
            } else if *s == self.deb_s && use_deb {
                let e = self.deb.expect(|n| self.ind_at(g, n) * debuff_mult(n8(n)));
                c_sum += b * e_c * e * arm_mean;
            } else if w_a != 0.0 && (*s == StatusType::COR || *s == StatusType::HEA) {
                let ea = arm_expect(self.cor, self.heat, |n, x, live| {
                    let i = if *s == StatusType::COR {
                        self.ind_at(g, n)
                    } else if live {
                        1.0
                    } else {
                        self.sib.a[g]
                    };
                    i * self.arm.factor(n, x)
                });
                let ei = indicator(self.present[g], self.sib, g);
                c_sum += b * e_c * e_deb * (w_a * ea + w_u * ei);
            } else {
                c_sum += b * indicator(self.present[g], self.sib, g) * e_c * e_deb * arm_mean;
            }
        }
        if self.co.c_cold != 0.0 {
            let k = self.sib.k_col.live();
            let cap = self.col.cap;
            let e = if use_c {
                self.cm
                    .expect(self.pun, self.col, self.g, &one, &|a| col_j(a, &k, cap))
            } else {
                self.col.expect(|a| col_j(a, &k, cap))
            };
            c_sum += self.co.c_cold * e * e_deb * arm_mean;
        }
        v += self.co.beta * c_sum;
        v
    }
}

/// `E_K[min(cap, a + K)]` (08 E-8.10: n_COL,j = min(cap_COL, N_pre + K_j) at N_pre = a).
fn col_j(a: u32, k: &LiveCount, cap: u8) -> f64 {
    let cap = if cap == crate::status::CAP_UNBOUNDED {
        u32::MAX
    } else {
        u32::from(cap)
    };
    if k.mu <= 0.0 && k.certain == 0 {
        return f64::from(a.min(cap));
    }
    k.expect(|b| f64::from(a.saturating_add(b).min(cap)))
}

fn n8(n: u32) -> u8 {
    u8::try_from(n).unwrap_or(u8::MAX)
}

/// The damage type a tick of `s` lands as (05 E-5.24: Slash ticks arrive as Cinematic; the others as their own type).
pub fn tick_type(s: StatusType) -> DamageType {
    match s {
        StatusType::SLA => DamageType::CIN,
        _ => s.damage_type().unwrap_or(DamageType::TRU),
    }
}

/// The enemy side terms of one tick type on one view (05 E-5.24 for a status instance of the inducing instance's
/// class, at zero stacks and no armor): its per-unit factor and whether armor reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TickSide {
    /// The factor of one unit of weapon-side tick at zero stacks and no armor (φ', V, R, M_OG on overguard).
    pub unit: f64,
    /// Armor reduces it on this view.
    pub armored: bool,
    /// The debuff status the layer reads (VIR on health, MAG on shield and overguard), `None` on an object.
    pub deb: Option<StatusType>,
}

/// The [`TickSide`] of a tick of `s` from an instance of class `class` of `ra` on `view` (05 E-5.24).
pub fn tick_side(
    ctx: &StageCtx,
    en: &ScaledEnemy,
    ra: &ResolvedAttack,
    s: StatusType,
    class: InstanceClass,
    view: View,
) -> TickSide {
    let (layer, armor_view) = view_layer(view);
    let t = tick_type(s);
    let mut w = [0.0; wfd_model::N_DT];
    w[t.index()] = 1.0;
    let tsv = TargetStateView {
        vuln: ra.target.vuln,
        class: InstanceClass {
            tick: true,
            ms_att: 1.0,
            ..class
        },
        status_instance: true,
        ..TargetStateView::default()
    };
    let mut ht = HitTerms::default();
    if !armor_view {
        ht = ht.health_view();
    }
    let mut unit = instance_on_layer_types_with(ctx, &w, layer, &tsv, &ht, en)[t.index()];
    if layer == Layer::OG {
        unit *= ra.m_og;
    }
    let armored = layer == Layer::HP
        && armor_view
        && en.armor0 > 0.0
        && !en.is_object
        && !matches!(t, DamageType::TRU | DamageType::FIN | DamageType::CIN);
    let deb = if layer == Layer::HP && en.is_object {
        None
    } else {
        Some(debuff_status(layer))
    };
    TickSide { unit, armored, deb }
}

impl TickSide {
    /// E[F_s(τ)] at a state: `unit·E[Deb]·E[A]` (independent groups, A-2).
    pub fn factor(
        &self,
        ctx: &StageCtx,
        ra: &ResolvedAttack,
        en: &ScaledEnemy,
        es: &EvState,
    ) -> f64 {
        if !self.armored {
            return self.factor_with(None, es);
        }
        let arm = ArmModel::of(ctx, ra, en, es.point.s_flat);
        self.factor_with(Some(&arm), es)
    }

    /// [`TickSide::factor`] with the armor model of the state given (`None` reads no armor).
    pub fn factor_with(&self, arm: Option<&ArmModel>, es: &EvState) -> f64 {
        if self.unit == 0.0 {
            return 0.0;
        }
        let e_deb = self
            .deb
            .map_or(1.0, |d| es.live[d.index()].expect(|n| debuff_mult(n8(n))));
        let e_a = match (self.armored, arm) {
            (true, Some(arm)) => {
                arm_expect(&es.live[StatusType::COR.index()], &es.heat, |n, x, _| {
                    arm.factor(n, x)
                })
            }
            _ => 1.0,
        };
        self.unit * e_deb * e_a
    }

    /// The two-time groups a tick of this side reads (08 E-8.9 step 4b): the debuff status, and COR and HEA when
    /// armored.
    pub fn groups(&self) -> SmallVec<[StatusType; 3]> {
        let mut v: SmallVec<[StatusType; 3]> = SmallVec::new();
        if let Some(d) = self.deb {
            v.push(d);
        }
        if self.armored {
            v.push(StatusType::COR);
            v.push(StatusType::HEA);
        }
        v
    }
}

/// One instance at one state on one view in one RAG branch (`rag` = 1: RAG = 1, 02 E-2.13a) with the sibling part
/// `sib` (08 E-8.9, E-8.10, E-8.2, E-8.11). `mechs` are the attack's mechanics (`mechanics::instances`, in call order).
#[allow(clippy::too_many_arguments)]
pub fn instance(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    spec: &InstanceSpec,
    es: &EvState,
    sib: &Siblings,
    view: View,
    rag: f64,
) -> InstanceEv {
    let ctx = &cx.stage;
    let en = &cx.cs.enemy;
    let (layer, armor_view) = view_layer(view);
    let og = layer == Layer::OG || es.point.og_present;
    let part = if spec.radial {
        ra.part.radial
    } else {
        ra.part.direct
    };
    let part_idx = usize::from(spec.radial);
    let pflags = en.ext.part_flags.get(part_idx).copied().unwrap_or_default();
    let dyn_t = dyn_terms(cx, es, shot, spec, layer, sib);
    let melee = shot.melee;
    let is_melee = melee.is_some() || ra.melee.is_some();
    let ms = ra.ms.max(0.0);
    let beam = ra.firing.trigger == wfd_model::Trigger::Held && melee.is_none();

    // ---- ST-1 / ST-4 per instance: the strike's base (07 E-7.20, E-7.20b) and the base scalar (00 E-11) ----
    let x_flat = (ra.base_total - ra.base_ref).max(0.0);
    let (b_tot, b_ref) = match melee {
        Some(m) if m.heavy > 0 => (
            shot.strike_mult * (ra.base_total - x_flat) + x_flat,
            shot.strike_mult * ra.base_ref,
        ),
        Some(_) => (
            shot.strike_mult * ra.base_total,
            shot.strike_mult * ra.base_ref,
        ),
        None => (ra.base_total, ra.base_ref),
    };
    let scale = if ra.base_total > 0.0 {
        b_tot / ra.base_total
    } else {
        1.0
    };
    let base = BaseVector {
        b: ra.base.map(|x| x * scale),
        total: b_tot,
        b_ref,
        x: [0.0; wfd_model::N_DT],
    };
    let mut co = ra.co;
    // B_co,j = ρ_co·B_ref,j on reference rows (fixed rows keep B_co^abs; 04 E-4.6).
    if ra.base_ref > 0.0
        && (co.b_co - co.rho * ra.base_ref).abs() <= f64::EPSILON * co.b_co.abs().max(1.0)
    {
        co.b_co = co.rho * b_ref;
    }
    let mut buckets = a_buckets(ra);
    buckets.a += dyn_t.a;
    let sy = base_scalar_resolved(ctx, &base, buckets, ra.g_f, &co);
    let mut beta = sy.y_per_c;
    if co.behaviour == wfd_model::CoBehaviour::Adding {
        if spec.pellet >= 1 {
            beta *= co.kappa; // κ_ms on pellets j ≥ 1 (00 E-11)
        }
        if let Some(m) = melee {
            beta *= m.r_in; // r_in of 07 E-7.21, 04 E-4.6
        }
    }
    let (present, ext) = presences(es);
    let n_ext = ext.iter().filter(|e| **e).count() as f64;
    // T-05: a deterministic count replaces the expectation (08 E-8.10, overview T-05).
    let det_n = match co.count {
        CoCountMode::Expected => None,
        mode => {
            let types = crate::status::distinct::weapon_types(ra, ext[StatusType::VIR.index()]);
            Some(f64::from(crate::status::distinct::co_count(
                mode,
                co.count_manual,
                types,
                0,
            )))
        }
    };
    let c_status = co.c_status + dyn_t.co_status;
    let co_term = CoTerm {
        y_c: sy.y_const
            + sy.y_per_cx * co.c_x
            + beta * (co.c_flat + dyn_t.co_flat + c_status * det_n.unwrap_or(n_ext)),
        beta,
        b: if det_n.is_some() { 0.0 } else { c_status },
        c_cold: co.c_cold + dyn_t.co_cold,
    };
    let co_dot = if co.flags.contains(CoFlags::NO_DOT_CO) {
        CoTerm {
            y_c: sy.at(0.0),
            beta: 0.0,
            b: 0.0,
            c_cold: 0.0,
        }
    } else {
        co_term
    };

    // ---- weapon side per type at Y = 1, c = 1 (00 E-12: q_t·(1 + F)·G·Part; schedule factors) ----
    let q = if layer == Layer::OG {
        ra.ratio_q_og.unwrap_or(ra.ratio_q)
    } else {
        ra.ratio_q
    };
    let faction = ra.faction + dyn_t.faction;
    let mut g = ra.g;
    if spec.pellet >= 1 {
        g *= ra.g_extra_pellets;
    }
    if let Some(m) = melee {
        g *= m.m_dmg;
    }
    g *= shot.ramp * es.point.sniper_combo;
    let b_mean = if beam { ms } else { 1.0 };
    let unit_scale = (1.0 + faction) * g * part.factor * b_mean;
    let unit: DamageVec = q.map(|x| x * unit_scale);
    let m_og = if layer == Layer::OG { ra.m_og } else { 1.0 };

    // ---- enemy side per type at zero stacks, no armor (05 E-5.24) ----
    let class = InstanceClass {
        radial: spec.radial,
        melee: Some(is_melee),
        tick: false,
        ms_att: if beam || spec.kind == InstanceKind::ExtraHit {
            1.0
        } else {
            ms.max(1.0)
        },
    };
    let mut hit_terms = HitTerms::part(en, part_idx, 1.0);
    if !armor_view {
        hit_terms = hit_terms.health_view();
    }
    let tsv = TargetStateView {
        vuln: ra.target.vuln,
        part_dr: en.parts.get(part_idx).map_or(0.0, |p| p.part_dr),
        class,
        ..TargetStateView::default()
    };
    let ones = [1.0; wfd_model::N_DT];
    let u = instance_on_layer_types_with(ctx, &ones, layer, &tsv, &hit_terms, en);
    let armored_layer =
        layer == Layer::HP && armor_view && en.armor0 > 0.0 && !hit_terms.no_armor && !en.is_object;
    let armored = |t: DamageType| {
        armored_layer && !matches!(t, DamageType::TRU | DamageType::FIN | DamageType::CIN)
    };
    let mut w_a = 0.0;
    for t in DamageType::ALL {
        if armored(*t) {
            w_a += unit[t.index()] * u[t.index()] * m_og;
        }
    }

    // ---- groups and the expectations of E-8.9 ----
    let live = &es.live;
    let col = live[StatusType::COL.index()];
    let deb_s = debuff_status(layer);
    let deb_on = !(layer == Layer::HP && en.is_object);
    let arm = ArmModel::of(ctx, ra, en, es.point.s_flat);
    let freezable = !og
        && !en.flags.contains(wfd_model::EnemyFlags::NO_FREEZE)
        && col.cap != crate::status::CAP_UNBOUNDED
        && col.cap >= crate::spec_constants::COLD_FREEZE_STACKS;
    let cm = CritModel::of(ctx, ra, &part, spec.radial, freezable, dyn_t.crit);
    let tier_g = |k: u32| -> f64 {
        mechs
            .iter()
            .map(|m| mechanic_impl(&m.mechanic).ev_tier_factor(cx, m, ra, k))
            .product()
    };
    let gm = GroupModel {
        co: co_term,
        cm: &cm,
        pun: &live[StatusType::PUN.index()],
        col: &col,
        deb: &live[deb_s.index()],
        deb_s,
        deb_on,
        cor: &live[StatusType::COR.index()],
        heat: &es.heat,
        arm: &arm,
        present,
        ext,
        sib,
        g: &tier_g,
        cache: Default::default(),
    };
    let e_c = gm.e_c();
    let e_deb = gm.e_deb();
    let e_a = if armored_layer { gm.e_arm() } else { 1.0 };
    let e_y = gm.expect(false, false, None, &[]);
    let tiers = cm.marginal(gm.pun, &col);
    let mut per_type = [0.0; wfd_model::N_DT];
    let slow = en.attenuation.is_some()
        || (armored_layer
            && min1_can_bind(
                &unit,
                &u,
                &arm,
                gm.cor,
                &es.heat,
                co_term.y_c,
                &tiers,
                armored,
            ));
    let direct = if slow {
        slow_direct(
            ctx,
            en,
            layer,
            &tsv,
            &hit_terms,
            &unit,
            m_og,
            e_y,
            &tiers,
            gm.deb,
            deb_s,
            deb_on,
            &arm,
            gm.cor,
            &es.heat,
            armored_layer,
            &mut per_type,
        )
    } else {
        let s_a = if w_a != 0.0 {
            gm.expect(true, true, Some((1.0, 0.0)), &[])
        } else {
            0.0
        };
        let s_u = gm.expect(true, true, None, &[]);
        let mut d = 0.0;
        for t in DamageType::ALL {
            let i = t.index();
            let v = unit[i] * u[i] * m_og;
            if v != 0.0 {
                per_type[i] = v * if armored(*t) { s_a } else { s_u };
                d += per_type[i];
            }
        }
        d
    };

    // ---- the instance's own procs (02 E-2.11-E-2.14; 08 E-8.2) ----
    let w_s = if layer == Layer::OG {
        ra.status.w_og.unwrap_or(ra.status.w)
    } else {
        ra.status.w
    };
    let mut forced = ra.status.forced;
    if let Some(m) = melee {
        for (f, x) in forced.iter_mut().zip(m.forced) {
            *f += x;
        }
    }
    let status_ok = pflags.status_ok && !en.is_object;
    let tau = live[StatusType::TAU.index()];
    let rag_branch = rag >= 0.5;
    let mut eta = [0.0; N_ST];
    let mut presence = [0.0; N_ST];
    let mut e_sc = 0.0;
    {
        let mut add = |sc: f64, p: f64| {
            let (a, e) = procs_of(
                sc, ms, beam, &w_s, &forced, en.immune, rag_branch, status_ok,
            );
            for s in 0..N_ST {
                presence[s] += p * a[s];
                eta[s] += p * e[s];
            }
            e_sc += p * sc * b_mean;
        };
        let sc_of = |n_t: u32| crate::status::rules::live_sc(ctx, ra, n8(n_t), None);
        if tau.mu > 0.0 || tau.certain > 0 || tau.n_ext > 0 {
            tau.for_each(|n, p| add(sc_of(n), p));
        } else {
            add(sc_of(0), 1.0);
        }
    }
    for s in StatusType::ALL {
        let i = s.index();
        let sd_p = sd_eff(ra.status.sd, ra.status.sd_type[i]);
        if *s != StatusType::BLA && nullified(ctx, *s, sd_p) {
            eta[i] = 0.0;
            presence[i] = 0.0; // 03 §5.1: nullified procs are not delivered
        }
    }
    let own_eta = eta;
    let mut certain = [0.0; N_ST];
    for s in 0..N_ST {
        if presence[s] >= 1.0 && forced[s] >= 1.0 && spec.w >= 1.0 {
            certain[s] = forced[s].floor();
        }
    }

    // ---- the mechanics (engine.md §2.1): outcome, derived hits, their procs ----
    let (dist, cvals) = tiers.three();
    let e_y_dot = gm_with(&gm, co_dot).expect(false, false, None, &[]);
    let anchor = Anchor {
        a: u16::from(shot.attack.0),
        i: shot.index,
        j: u16::try_from(spec.pellet).unwrap_or(u16::MAX),
    };
    let inst = Instance {
        kind: spec.kind,
        anchor,
        attack: shot.attack,
        shot,
    };
    let w_hit = unit.map(|x| x * e_y);
    let out = InstanceOutcome {
        inst,
        part,
        w: HitWeaponSide {
            w: w_hit,
            total: w_hit.iter().sum(),
            faction,
            part: part.factor,
        },
        tier: TierOutcome::Expected { dist, c: cvals },
        procs: ProcOutcome::Expected(ProcMass {
            mass: own_eta,
            presence,
            certain: certain.map(|c| c.min(f64::from(u8::MAX)) as u8),
        }),
        seed: e_y_dot * (1.0 + faction) * g * b_mean * part.factor,
        sc: e_sc,
        class,
        v_sd: ra.status.dot_vuln,
    };
    let mut pt = es.point;
    pt.rag = rag;
    pt.pellet = spec.pellet;
    let mut acc = EvAcc {
        view: Some(view),
        ..EvAcc::default()
    };
    let mut pm = ProcMass::default();
    for m in mechs {
        let imp = mechanic_impl(&m.mechanic);
        imp.ev_instance(cx, m, ra, &pt, &out, view, &mut acc);
        imp.ev_procs(cx, m, ra, &pt, &out, &mut pm);
    }
    for s in 0..N_ST {
        if pm.mass[s] > 0.0 || pm.presence[s] > 0.0 {
            eta[s] += pm.mass[s];
            presence[s] = 1.0 - (1.0 - presence[s]) * (1.0 - pm.presence[s].clamp(0.0, 1.0));
            if pm.certain[s] > 0 && spec.w >= 1.0 {
                certain[s] += f64::from(pm.certain[s]);
            }
        }
    }
    let mut mass = [0.0; N_ST];
    for s in 0..N_ST {
        mass[s] = e_c * eta[s];
    }
    let mut extra = 0.0;
    let mut per_source: SmallVec<[(SourceKind, f64); 8]> = SmallVec::new();
    let mut copies: SmallVec<[DerivedHit; 1]> = SmallVec::new();
    for h in &acc.hits {
        if h.kind == InstanceKind::Duplicate {
            // 04 E-4.15: a copy triggers no Melee Duplicate (OQ-419).
            if spec.kind != InstanceKind::Duplicate {
                copies.push(*h);
            }
            continue;
        }
        let v = derived_damage(
            ctx,
            en,
            layer,
            armor_view,
            ra,
            h,
            e_c,
            e_deb,
            e_a,
            armored_layer,
        );
        extra += v;
        add_source(&mut per_source, h.source, v);
    }
    for t in DamageType::ALL {
        let x = per_type[t.index()];
        if x != 0.0 {
            add_source(&mut per_source, SourceKind::Direct(*t), x);
        }
    }

    // ---- DoT registrations (08 E-8.11; 03 E-3.4; A-9 Blast; E-8.2 v for Heat) ----
    let mut tick_factor = [0.0; N_ST];
    let mut dots: SmallVec<[DotTerm; 4]> = SmallVec::new();
    let mut heat_v = 0.0;
    let gm_dot = gm_with(&gm, co_dot);
    for s in [
        StatusType::SLA,
        StatusType::TOX,
        StatusType::ELE,
        StatusType::GAS,
        StatusType::HEA,
        StatusType::BLA,
    ] {
        let i = s.index();
        let n_s = own_eta[i];
        if n_s <= 0.0 {
            continue;
        }
        let side = tick_side(ctx, en, ra, s, class, view);
        tick_factor[i] = side.factor_with(Some(&arm), es);
        let hit = InducingHit {
            y: 1.0,
            g,
            b: b_mean,
            c: 1.0,
            part: part.factor,
            v_sd_live: 0.0,
            t: es.point.t,
        };
        let snap = snapshot(ctx, ra, s, &hit, 0.0);
        let x = tick_mult(ctx, &snap, s);
        let seed_unit = snap.seed; // (1 + F)·G·b·Part
        let groups = side.groups();
        // E[Y·c] of the seed with the two-time groups' indicators at 1 (`DotTerm::tt` subtracts their absence).
        let y_c = gm_dot.expect(true, false, None, &groups);
        if s == StatusType::HEA {
            heat_v += seed_unit * x * gm_dot.expect(true, false, None, &[]) * n_s;
            continue;
        }
        let a = dot_acc(ctx);
        let mut tt: SmallVec<[(StatusType, f64, f64); 4]> = SmallVec::new();
        if co_dot.beta != 0.0 && co_dot.b != 0.0 {
            for gst in &groups {
                let gi = gst.index();
                if !gm.counted(gi) {
                    continue;
                }
                let p0 = (1.0 - es.presence(*gst)) * (1.0 - sib.a[gi]);
                let coef = x * seed_unit * co_dot.beta * co_dot.b * e_c * n_s;
                tt.push((*gst, coef, p0));
            }
        }
        let sd_p = sd_eff(ra.status.sd, ra.status.sd_type[i]);
        let (delta, ticks, base_v, group_plus_one) = match s {
            StatusType::BLA => {
                // A-9: one host hit 0.3·H per stack at fuse expiry (03 E-3.9; H with c inside, no "+1").
                let h = stack_value(&ProcSnapshot {
                    seed: seed_unit,
                    ..snap
                });
                (
                    duration(ctx, s, sd_p),
                    1,
                    k_dot(ctx, s) * h * y_c * n_s,
                    0.0,
                )
            }
            StatusType::ELE | StatusType::GAS => (
                first_tick(ctx, s),
                snap.ticks,
                x * seed_unit * y_c * n_s,
                a * x,
            ),
            _ => (
                first_tick(ctx, s),
                snap.ticks,
                x * seed_unit * y_c * n_s + a * x * n_s,
                0.0,
            ),
        };
        dots.push(DotTerm {
            status: s,
            t: es.point.t,
            ticks,
            delta,
            own: ProcCount {
                certain: certain[i].min(n_s),
                eta: n_s,
                z: 1.0 - presence[i],
            },
            base: base_v,
            tt,
            group_plus_one,
            later: ProcCount::ZERO,
            weight: 1.0,
        });
    }
    for d in &acc.dots {
        // The mechanics' procs (an extra hit's forced proc, `proc_on_event` …): their snapshot is final.
        if d.status == StatusType::HEA {
            heat_v += d.weight * d.snap.seed * tick_mult(ctx, &d.snap, d.status);
            continue;
        }
        let per = if matches!(d.status, StatusType::ELE | StatusType::GAS) {
            d.snap.seed * tick_mult(ctx, &d.snap, d.status)
        } else {
            dot_tick(ctx, &d.snap, d.status)
        };
        dots.push(DotTerm {
            status: d.status,
            t: es.point.t,
            ticks: d.snap.ticks,
            delta: first_tick(ctx, d.status),
            own: ProcCount {
                certain: 0.0,
                eta: d.weight,
                z: (1.0 - d.weight).clamp(0.0, 1.0),
            },
            base: d.weight * per,
            tt: SmallVec::new(),
            group_plus_one: 0.0,
            later: ProcCount::ZERO,
            weight: 1.0,
        });
    }

    let e_n = det_n.unwrap_or_else(|| expected_n(&present, sib, &ext));
    let p_at_least = |k: u32| -> f64 {
        (0..crate::ev::joint::MAX_TIERS)
            .filter(|i| tiers.base + *i as u32 >= k)
            .map(|i| tiers.p[i])
            .sum()
    };
    let (p_crit, p_big) = (p_at_least(1), p_at_least(2));
    let e_n_col = {
        let k = sib.k_col.live();
        col.expect(|a| col_j(a, &k, col.cap))
    };
    InstanceEv {
        direct,
        per_type,
        extra,
        per_source,
        e_c,
        e_n,
        e_n_col,
        e_y,
        tiers,
        p_crit,
        p_big,
        eta,
        presence,
        certain,
        mass,
        dots,
        heat_v,
        tick_factor,
        copies,
    }
}

/// The group model with another CO term (the DoT seed's `co_dot_mode`, 04 E-4.7).
fn gm_with<'a>(gm: &GroupModel<'a>, co: CoTerm) -> GroupModel<'a> {
    GroupModel {
        co,
        cm: gm.cm,
        pun: gm.pun,
        col: gm.col,
        deb: gm.deb,
        deb_s: gm.deb_s,
        deb_on: gm.deb_on,
        cor: gm.cor,
        heat: gm.heat,
        arm: gm.arm,
        present: gm.present,
        ext: gm.ext,
        sib: gm.sib,
        g: gm.g,
        cache: gm.cache.clone(),
    }
}

/// `A_s` and `E[N_s]` of an instance's own procs (02 E-2.12-E-2.14; beams E-2.3: `SC_tick = b·SC_r` with b =
/// floor(MS) + Bernoulli(frac(MS)), forced procs once per tick).
#[allow(clippy::too_many_arguments)]
fn procs_of(
    sc: f64,
    ms: f64,
    beam: bool,
    w: &[f64; N_ST],
    forced: &[f64; N_ST],
    immune: wfd_model::StatusSet,
    rag: bool,
    status_ok: bool,
) -> ([f64; N_ST], [f64; N_ST]) {
    if !beam {
        return own_procs(sc, w, forced, immune, rag, status_ok);
    }
    let n = ms.floor();
    let f = ms - n;
    let mut a = [0.0; N_ST];
    let mut e = [0.0; N_ST];
    for (b, p) in [(n, 1.0 - f), (n + 1.0, f)] {
        if p <= 0.0 {
            continue;
        }
        let (ab, eb) = own_procs(b * sc, w, forced, immune, rag, status_ok);
        for s in 0..N_ST {
            a[s] += p * ab[s];
            e[s] += p * eb[s];
        }
    }
    (a, e)
}

fn add_source(v: &mut SmallVec<[(SourceKind, f64); 8]>, k: SourceKind, x: f64) {
    if let Some(e) = v.iter_mut().find(|(s, _)| *s == k) {
        e.1 += x;
    } else {
        v.push((k, x));
    }
}

/// The expected damage on the view of a derived instance (08 E-8.9 step 1: its enemy side with the parent's state):
/// `weight·E[c]^[crit_scaled]·Σ_t w_t·u_t·E[Deb]·E[A]^[armored t]` (the groups of the parent's crit factor and of the
/// debuff and armor factors are independent, A-2).
#[allow(clippy::too_many_arguments)]
fn derived_damage(
    ctx: &StageCtx,
    en: &ScaledEnemy,
    layer: Layer,
    armor_view: bool,
    ra: &ResolvedAttack,
    h: &DerivedHit,
    e_c: f64,
    e_deb: f64,
    e_a: f64,
    armored_layer: bool,
) -> f64 {
    let tsv = TargetStateView {
        vuln: ra.target.vuln,
        class: InstanceClass {
            ms_att: 1.0,
            ..h.class
        },
        ..TargetStateView::default()
    };
    let mut ht = HitTerms::default();
    if !armor_view {
        ht = ht.health_view();
    }
    let ones = [1.0; wfd_model::N_DT];
    let u = instance_on_layer_types_with(ctx, &ones, layer, &tsv, &ht, en);
    let m_og = if layer == Layer::OG { ra.m_og } else { 1.0 };
    let c = if h.crit_scaled { e_c } else { 1.0 };
    let mut v = 0.0;
    for t in DamageType::ALL {
        let i = t.index();
        if h.w[i] == 0.0 {
            continue;
        }
        let arm =
            if armored_layer && !matches!(t, DamageType::TRU | DamageType::FIN | DamageType::CIN) {
                e_a
            } else {
                1.0
            };
        v += h.w[i] * u[i] * e_deb * arm;
    }
    h.weight * c * v * m_og * h.gate_factor
}

/// Whether the minimum of 1 (05 E-5.13) can bind for some enumerated state (08 E-8.9 step 6): the smallest armored
/// per-type value at the lowest Y, the lowest tier factor, no debuff and the strongest armor is below 1.
#[allow(clippy::too_many_arguments)]
fn min1_can_bind(
    unit: &DamageVec,
    u: &DamageVec,
    arm: &ArmModel,
    cor: &LiveCount,
    heat: &HeatDist,
    y_min: f64,
    tiers: &TierMarginal,
    armored: impl Fn(DamageType) -> bool,
) -> bool {
    let mut c_min = f64::INFINITY;
    for i in 0..crate::ev::joint::MAX_TIERS {
        if tiers.p[i] > 0.0 {
            c_min = c_min.min(tiers.c_mass[i] / tiers.p[i]);
        }
    }
    if !c_min.is_finite() {
        return false;
    }
    let mut a_min = f64::INFINITY;
    cor.for_each(|n, _| {
        for x in 0..5 {
            if heat.live[x] + heat.dead[x] > 0.0 {
                a_min = a_min.min(arm.factor(n, x));
            }
        }
    });
    for t in DamageType::ALL {
        let i = t.index();
        if armored(*t) && unit[i] > 0.0 && u[i] > 0.0 {
            let x = unit[i] * u[i] * y_min.max(0.0) * c_min * a_min;
            if x < 1.0 {
                return true;
            }
        }
    }
    false
}

/// 08 E-8.9 step 6 (A-7): the direct damage by enumerating the crit tier (marginal over PUN, with its conditional
/// crit factor), the ARM states and the debuff count, with Y at its expectation, through the full enemy side of 05
/// E-5.24 (minimum of 1 per type, attenuation on the layer sum).
#[allow(clippy::too_many_arguments)]
fn slow_direct(
    ctx: &StageCtx,
    en: &ScaledEnemy,
    layer: Layer,
    tsv: &TargetStateView,
    ht: &HitTerms,
    unit: &DamageVec,
    m_og: f64,
    e_y: f64,
    tiers: &TierMarginal,
    deb: &LiveCount,
    deb_s: StatusType,
    deb_on: bool,
    arm: &ArmModel,
    cor: &LiveCount,
    heat: &HeatDist,
    armored_layer: bool,
    per_type: &mut DamageVec,
) -> f64 {
    let mut total = 0.0;
    let deb_states: SmallVec<[(u32, f64); 12]> = {
        let mut v = SmallVec::new();
        if deb_on {
            deb.for_each(|n, p| v.push((n, p)));
        } else {
            v.push((0, 1.0));
        }
        v
    };
    let mut arm_states: SmallVec<[(u32, usize, f64); 32]> = SmallVec::new();
    if armored_layer {
        cor.for_each(|n, p| {
            for x in 0..5 {
                let q = heat.live[x] + heat.dead[x];
                if q > 0.0 {
                    arm_states.push((n, x, p * q));
                }
            }
        });
    } else {
        arm_states.push((0, 0, 1.0));
    }
    for i in 0..crate::ev::joint::MAX_TIERS {
        let pk = tiers.p[i];
        if pk <= 0.0 {
            continue;
        }
        let ck = tiers.c_mass[i] / pk;
        let w = unit.map(|x| x * e_y * ck * m_og);
        for (n_d, p_d) in &deb_states {
            for (n_c, x, p_a) in &arm_states {
                let mut st = *tsv;
                st.stacks[deb_s.index()] = n8(*n_d);
                st.armor_eff = if armored_layer {
                    arm.armor(*n_c, *x)
                } else {
                    0.0
                };
                let d = instance_on_layer_types_with(ctx, &w, layer, &st, ht, en);
                let p = pk * p_d * p_a;
                for (o, v) in per_type.iter_mut().zip(d) {
                    *o += p * v;
                    total += p * v;
                }
            }
        }
    }
    total
}

/// 08 E-8.27: ρ_RAG,e of an event at `t` from the ragdoll entries `(t_f, r_f)` of the earlier events (`1 − Π (1 − r_f)`
/// over the entries with `t − t_f < D_RAG` on the grid; RAG entered in P4b of f ends in P1 at t_f + D_RAG; "before" as
/// in E-8.4: entries at `t` itself are the caller's to omit).
pub fn ragdoll_rho(entries: &[(f64, f64)], t: f64) -> f64 {
    let d = crate::schedule::grid(crate::spec_constants::RAGDOLL_DURATION);
    let g = crate::schedule::grid(t);
    let mut z = 1.0;
    for (tf, r) in entries {
        let gf = crate::schedule::grid(*tf);
        if gf < g && g - gf < d {
            z *= 1.0 - r.clamp(0.0, 1.0);
        }
    }
    1.0 - z
}

/// 06 E-6.24 in the evaluators (T08a-R5): the expected instances per shot of child link `k` of `links` (the firing
/// attack's `ScheduleInputs::children`): `n_inst(parent)·f(a)` with n_inst of the firing attack `pellets` (E[p] = MS for
/// a projectile parent) or 1 (hitscan, HELD), a grandchild hanging off every instance of its parent link; 0 when the
/// link needs a headshot part and the root instance's part has none (`head` false); the stun gate (05 `cc_immune` false
/// and `og_present` false) removes the descendants of the stun-gated attack, not the attack itself: TV-06-27 gives 1
/// Zymos explosion and 0 spores on an overguarded target (06 E-6.24's wording puts the gate on the explosion; the
/// vector is followed, request in CONTRACTS.md "T15a"). The T-41 fraction is the caller's.
pub fn child_instances(
    links: &[crate::resolve::ChildLink],
    k: usize,
    pellets: f64,
    head: bool,
    stunnable: bool,
) -> f64 {
    let Some(l) = links.get(k) else {
        return 0.0;
    };
    if l.needs_head && !head {
        return 0.0;
    }
    let (parent_n, parent_stun) = match l.parent {
        None => (if l.per_projectile { pellets } else { 1.0 }, false),
        Some(p) => (
            child_instances(links, usize::from(p), pellets, head, stunnable),
            links.get(usize::from(p)).is_some_and(|q| q.needs_stun),
        ),
    };
    if l.needs_stun && parent_stun && !stunnable {
        return 0.0;
    }
    parent_n * l.split
}

// ---------------------------------------------------------------------------------------------------------------
// One proc event (08 E-8.2): the instances of one shot in the order of 08 §4.2, mixed over the RAG branches

/// One instance of an [`EventEv`] (for the vectors and the Explain drawer).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InstanceSummary {
    /// The kind.
    pub kind: InstanceKind,
    /// Its existence weight w_ι (T-41 and the shot weight included).
    pub w: f64,
    /// Expected direct damage given that it exists (extra hits not included).
    pub direct: f64,
    /// Expected damage of its derived hits given that it exists.
    pub extra: f64,
    /// E[n_j] (08 E-8.10).
    pub e_n: f64,
    /// E[n_COL,j].
    pub e_n_col: f64,
    /// E[c].
    pub e_c: f64,
    /// E[Y].
    pub e_y: f64,
    /// P(k ≥ 1).
    pub p_crit: f64,
    /// P(k ≥ 2).
    pub p_big: f64,
}

/// The expected outcome of one proc event on one view (08 E-8.2, E-8.9, E-8.10, E-8.27): every quantity weighted by
/// the instances' existence and mixed over the RAG branches. Addition of T15a.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EventEv {
    /// Expected direct damage of the event's instances (Melee Duplicate copies in `duplicate`).
    pub direct: f64,
    /// By final type.
    pub per_type: DamageVec,
    /// Expected damage of the derived hits (extra hits, flat damage on proc; a copy's included).
    pub extra: f64,
    /// Expected direct damage of the Melee Duplicate copies (04 E-4.15).
    pub duplicate: f64,
    /// By source (08 §8.2).
    pub per_source: SmallVec<[(SourceKind, f64); 8]>,
    /// η_{s,e}.
    pub eta: [f64; N_ST],
    /// π_{s,e} (exact presence, the forward pass of E-8.2).
    pub pi: [f64; N_ST],
    /// c_{s,e}, the certain procs.
    pub certain: [f64; N_ST],
    /// m_{s,e}.
    pub mass: [f64; N_ST],
    /// v_e (E-8.2).
    pub heat_v: f64,
    /// The DoT registrations of every instance, weights applied, with the later procs of the event filled in
    /// (`DotTerm::later`).
    pub dots: SmallVec<[DotTerm; 8]>,
    /// The instances in order (RAG-mixed).
    pub instances: SmallVec<[InstanceSummary; 4]>,
}

impl EventEv {
    /// Expected damage of the event's instances: direct + derived hits + copies.
    pub fn damage(&self) -> f64 {
        self.direct + self.extra + self.duplicate
    }

    fn scale_add(&mut self, o: &EventEv, k: f64) {
        self.direct += k * o.direct;
        for (a, b) in self.per_type.iter_mut().zip(o.per_type) {
            *a += k * b;
        }
        self.extra += k * o.extra;
        self.duplicate += k * o.duplicate;
        for (s, v) in &o.per_source {
            add_source(&mut self.per_source, *s, k * v);
        }
        for s in 0..N_ST {
            self.eta[s] += k * o.eta[s];
            self.pi[s] += k * o.pi[s];
            self.mass[s] += k * o.mass[s];
        }
        self.heat_v += k * o.heat_v;
        for d in &o.dots {
            self.dots.push(d.scaled(k));
        }
    }
}

/// The instances of one shot record (08 E-8.0): `(kind, w_j, radial)` per pellet of a non-beam ranged shot (`MS·n_k`
/// pellets, the last with weight frac), one merged instance per beam tick, one per melee hit (gunblade shots: their
/// pellets, 07 E-7.45).
pub fn shot_instances(
    ra: &ResolvedAttack,
    shot: &ShotRec,
) -> SmallVec<[(InstanceKind, f64, bool); 4]> {
    let radial =
        ra.roles.contains(wfd_model::AttackRoles::RADIAL) || shot.flags.contains(ShotFlags::RADIAL);
    let kind = if radial {
        InstanceKind::Radial
    } else {
        InstanceKind::Direct
    };
    let mut out: SmallVec<[(InstanceKind, f64, bool); 4]> = SmallVec::new();
    let beam = ra.firing.trigger == wfd_model::Trigger::Held && shot.melee.is_none();
    let child = ra.roles.contains(wfd_model::AttackRoles::CHILD);
    let gunblade = shot.melee.is_some_and(|m| m.gunblade_pellets);
    let pellets = if beam || child || (shot.melee.is_some() && !gunblade) {
        1.0
    } else {
        ra.ms.max(0.0) * shot.pellets.max(0.0)
    };
    let n = pellets.floor();
    let f = pellets - n;
    for _ in 0..(n as u32) {
        out.push((kind, 1.0, radial));
    }
    if f > 0.0 {
        out.push((kind, f, radial));
    }
    out
}

/// 08 E-8.2 for one shot record of `ra` at the state `es` on `view`: the instances of [`shot_instances`] in order,
/// each with the sibling part of the earlier ones (E-8.10), its extra hits and its Melee Duplicate copy right after it
/// (08 §4.2); the T-41 fraction `ra.hit_fraction` and the shot weight in every w_ι; the branches RAG = 0 and 1 mixed
/// with ρ = `es.point.rag` (E-8.27, TV-08-30), every product formed inside a branch.
pub fn event(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
) -> EventEv {
    let rho = es.point.rag.clamp(0.0, 1.0);
    if rho <= 0.0 {
        return event_branch(cx, mechs, ra, shot, es, view, 0.0);
    }
    if rho >= 1.0 {
        return event_branch(cx, mechs, ra, shot, es, view, 1.0);
    }
    let b0 = event_branch(cx, mechs, ra, shot, es, view, 0.0);
    let b1 = event_branch(cx, mechs, ra, shot, es, view, 1.0);
    let mut out = EventEv::default();
    out.scale_add(&b0, 1.0 - rho);
    out.scale_add(&b1, rho);
    for s in 0..N_ST {
        // Certain only when certain in every branch of positive weight (08 E-8.2).
        out.certain[s] = b0.certain[s].min(b1.certain[s]);
    }
    for (i0, i1) in b0.instances.iter().zip(&b1.instances) {
        let mix = |a: f64, b: f64| (1.0 - rho) * a + rho * b;
        out.instances.push(InstanceSummary {
            kind: i0.kind,
            w: i0.w,
            direct: mix(i0.direct, i1.direct),
            extra: mix(i0.extra, i1.extra),
            e_n: mix(i0.e_n, i1.e_n),
            e_n_col: mix(i0.e_n_col, i1.e_n_col),
            e_c: mix(i0.e_c, i1.e_c),
            e_y: mix(i0.e_y, i1.e_y),
            p_crit: mix(i0.p_crit, i1.p_crit),
            p_big: mix(i0.p_big, i1.p_big),
        });
    }
    out
}

/// One RAG branch of [`event`].
fn event_branch(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
    rag: f64,
) -> EventEv {
    let mut out = EventEv::default();
    let mut pass = SiblingPass::default();
    // The per-instance proc counts, for the within-event survival of E-8.11.
    let mut counts: SmallVec<[[ProcCount; N_ST]; 4]> = SmallVec::new();
    let mut dot_owner: SmallVec<[usize; 8]> = SmallVec::new();
    let f_a = ra.hit_fraction.clamp(0.0, 1.0) * shot.weight.max(0.0);
    for (j, (kind, w_j, radial)) in (0u32..).zip(shot_instances(ra, shot)) {
        let w = w_j * f_a;
        let spec = InstanceSpec {
            kind,
            w,
            pellet: j,
            radial,
        };
        let ie = instance(cx, mechs, ra, shot, &spec, es, &pass.siblings(), view, rag);
        absorb(
            &mut out,
            &ie,
            &spec,
            &mut pass,
            &mut counts,
            &mut dot_owner,
            false,
        );
        for h in &ie.copies {
            // 08 §4.2, 04 E-4.15: the copy is the next instance of the shot, with its own crit and CO count.
            let cspec = InstanceSpec {
                kind: InstanceKind::Duplicate,
                w: w * h.weight,
                pellet: j,
                radial,
            };
            let ce = instance(cx, mechs, ra, shot, &cspec, es, &pass.siblings(), view, rag);
            absorb(
                &mut out,
                &ce,
                &cspec,
                &mut pass,
                &mut counts,
                &mut dot_owner,
                true,
            );
        }
    }
    out.pi = pass.pi();
    out.eta = pass.eta;
    out.certain = pass.certain;
    // E-8.11: the later procs of each registration's event (the instances after its own).
    for (d, owner) in out.dots.iter_mut().zip(&dot_owner) {
        let s = d.status.index();
        let mut later = ProcCount::ZERO;
        for c in counts.iter().skip(owner + 1) {
            later = later.plus(c[s]);
        }
        d.later = later;
    }
    out
}

/// Adds one instance of weight `spec.w` to the event and the forward pass.
#[allow(clippy::needless_range_loop)]
fn absorb(
    out: &mut EventEv,
    ie: &InstanceEv,
    spec: &InstanceSpec,
    pass: &mut SiblingPass,
    counts: &mut SmallVec<[[ProcCount; N_ST]; 4]>,
    dot_owner: &mut SmallVec<[usize; 8]>,
    copy: bool,
) {
    let w = spec.w;
    if copy {
        out.duplicate += w * ie.direct;
        add_source(&mut out.per_source, SourceKind::Duplicate, w * ie.direct);
    } else {
        out.direct += w * ie.direct;
        for (a, b) in out.per_type.iter_mut().zip(ie.per_type) {
            *a += w * b;
        }
        for (s, v) in &ie.per_source {
            if matches!(s, SourceKind::Direct(_)) {
                add_source(&mut out.per_source, *s, w * v);
            }
        }
    }
    out.extra += w * ie.extra;
    for (s, v) in &ie.per_source {
        if !matches!(s, SourceKind::Direct(_)) {
            add_source(&mut out.per_source, *s, w * v);
        }
    }
    for s in 0..N_ST {
        out.mass[s] += w * ie.mass[s];
    }
    out.heat_v += w * ie.heat_v;
    let idx = counts.len();
    let mut c = [ProcCount::ZERO; N_ST];
    for s in 0..N_ST {
        c[s] = ProcCount {
            certain: if w >= 1.0 { ie.certain[s] } else { 0.0 },
            eta: w * ie.eta[s],
            z: 1.0 - w * ie.presence[s],
        };
    }
    counts.push(c);
    for d in &ie.dots {
        out.dots.push(d.scaled(w));
        dot_owner.push(idx);
    }
    pass.add(w, &ie.presence, &ie.eta, &ie.certain);
    out.instances.push(InstanceSummary {
        kind: spec.kind,
        w,
        direct: ie.direct,
        extra: ie.extra,
        e_n: ie.e_n,
        e_n_col: ie.e_n_col,
        e_c: ie.e_c,
        e_y: ie.e_y,
        p_crit: ie.p_crit,
        p_big: ie.p_big,
    });
}

#[cfg(test)]
#[path = "kernel_tests.rs"]
pub(crate) mod tests;
