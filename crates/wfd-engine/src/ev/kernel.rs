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
    SiblingPass, Siblings, distinct_law, expected_n, group_of, group_presence, indicator,
    own_no_proc, own_procs,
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
use crate::spec_constants::BLAST_HIT_MIN;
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
/// `cx.coeffs`). T15a.
///
/// The frozen signature carries no mechanics (`EvalCtx` holds the attack's dynamic terms, not its `MechSet`): this form
/// is [`point_with`] with none. A caller with the attack's mechanics (`mechanics::instances` of its `MechSet`) calls
/// [`point_with`], which calls them with the instance's expected outcome and applies the enemy side to their derived
/// instances (engine.md §7.1); the evaluators use [`event`] (CONTRACTS.md T15a, R-T15a-4).
pub fn point(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    inst: &Instance,
    st: &PointState,
    view: View,
) -> PointOut {
    point_with(cx, &[], ra, inst, st, view)
}

/// [`point`] with the attack's mechanics `mechs` (engine.md §7.1: "it calls the attack's mechanics with the instance's
/// expected `InstanceOutcome` and applies the enemy side to their derived instances (`EvAcc.hits`) jointly with the
/// parent's state", E-8.9 step 1): `PointOut.extra` holds the derived hits, `procs` the mechanics' procs too. The
/// instance is pellet `st.pellet` of its shot, and the earlier pellets of the shot are instances of the same attack
/// at the same state (the sequential-pellet correction of 00 §4.2, 08 E-8.10); the Heat state is the marginal of
/// `PointState` ([`HeatDist::from_marginals`]). Addition of T15a (the smallest backward-compatible change for the
/// mechanics, CONTRACTS.md T15a).
pub fn point_with(
    cx: &EvalCtx,
    mechs: &[MechInst],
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
        mechs,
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
            mechs,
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

/// One extra hit of an instance as a trigger unit of its own (04 §4.1: "each as one more unit of its effect's
/// `hit_unit`" under `pellet`, `shot` and `instance`; E-4.9, 08 E-8.15). Addition of T15b.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct XhUnit {
    /// It has its parent's crit tier for `on_crit` and `on_tier1_crit` (every extra hit but Xata's Whisper's, which
    /// has k = 0: `W:Extra_Hit` L159; 04 §4.1); never for `on_big_crit`.
    pub crit: bool,
    /// The status of its proc: the forced one (Toxic Lash TOX), VOI for Xata's Whisper's roll; `None` without one.
    pub status: Option<StatusType>,
    /// P(its proc is delivered) (02 E-2.17 π_any of an extra hit: 1 for a delivered forced proc, Xata's Whisper P(its
    /// Void proc is delivered)).
    pub p_proc: f64,
}

/// The most extra-hit units one instance carries in [`UnitTrig`].
pub const MAX_XH_UNITS: usize = 2;

/// The trigger-unit quantities of one instance (04 §4.1, E-4.9; 08 E-8.15), every probability given that it exists:
/// its own unit without the procs of its extra hits, and the extra hits as units of their own. Addition of T15b.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitTrig {
    /// A_s of its own procs and the mechanics' other than its extra hits' (02 E-2.18, all sources).
    pub a: [f64; N_ST],
    /// P(no delivered proc of any source) without its extra hits' procs (`on_status(any)`: d = 1 − this).
    pub none: f64,
    /// P(k = 0)·P(no delivered proc | k = 0) without its extra hits' procs (`on_plain_hit`).
    pub plain: f64,
    /// Its extra hits.
    pub xh: [XhUnit; MAX_XH_UNITS],
    /// Their number.
    pub xh_n: u8,
    /// A direct instance on a headshot part (`on_headshot`; radial instances never, 04 E-4.9).
    pub head: bool,
    /// A direct instance on a weak point (`on_weak_point_hit`).
    pub weak_point: bool,
}

impl Default for UnitTrig {
    fn default() -> Self {
        UnitTrig {
            a: [0.0; N_ST],
            none: 1.0,
            plain: 1.0,
            xh: [XhUnit::default(); MAX_XH_UNITS],
            xh_n: 0,
            head: false,
            weak_point: false,
        }
    }
}

impl UnitTrig {
    /// The mixture `(1 − r)·a + r·b` of two RAG branches (the extra hits are those of `a`).
    fn mix(a: &UnitTrig, b: &UnitTrig, r: f64) -> UnitTrig {
        let m = |x: f64, y: f64| (1.0 - r) * x + r * y;
        let mut o = *a;
        for s in 0..N_ST {
            o.a[s] = m(a.a[s], b.a[s]);
        }
        o.none = m(a.none, b.none);
        o.plain = m(a.plain, b.plain);
        for (x, y) in o.xh.iter_mut().zip(b.xh) {
            x.p_proc = m(x.p_proc, y.p_proc);
        }
        o
    }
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
    /// P(k = 1) (`on_tier1_crit`, 08 E-8.15).
    pub p_tier1: f64,
    /// P(k = 0)·P(no delivered proc | k = 0) (`on_plain_hit`, 04 §4.1, 08 E-8.15; the mechanics' procs at tier 0).
    pub p_plain: f64,
    /// P(the instance delivers no proc of any source) (02 E-2.17; hit-outcome gates).
    pub p_none: f64,
    /// The trigger-unit view of the instance (04 §4.1, E-4.9; 08 E-8.15): its own unit without the procs of its extra
    /// hits, which are units of their own. Addition of T15b.
    pub unit: UnitTrig,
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
    /// `Σ η_HEA·X_base,HEA` of its Heat procs (own and the mechanics'): the "+1" weight of 08 E-8.8 (`a·X̄`, X̄ of the
    /// igniting procs without the crit factor, 03 E-3.4, E-3.5). Addition of T15b.
    pub heat_xeta: f64,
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

/// The dynamic terms of one instance on the rows the kernel applies itself (08 §5.10: class (b) stacks and class
/// (c)/(u) uptimes in linear uses keep `u_e·v·m_e`; A-6), each the expectation of `coef·Π vars` at the point. The other
/// rows' terms are L3's (composition and set-override rows per gate resolution, the `ExtraPellet` G members, the
/// 06 §5.9 timing buffs) or the evaluator's, which re-resolves the attack with their expectations
/// ([`crate::ev::steady::AttackSource`]; [`kernel_row`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct DynTerms {
    a: f64,
    faction: f64,
    co_flat: f64,
    co_status: f64,
    co_cold: f64,
    crit: CritDeltas,
}

impl DynTerms {
    fn add(&mut self, slot: u16, v: f64) {
        let idx = |k: StatKey| k.index() as u16;
        match slot {
            s if s == idx(StatKey::BaseDmg) => self.a += v,
            s if s == idx(StatKey::Faction) => self.faction += v,
            s if s == idx(StatKey::CoFlat) => self.co_flat += v,
            s if s == idx(StatKey::CoPerStatus) => self.co_status += v,
            s if s == idx(StatKey::CoPerColdStack) => self.co_cold += v,
            s if s == idx(StatKey::CcRel) => self.crit.cc_rel += v,
            s if s == idx(StatKey::CcAbs) => self.crit.cc_abs += v,
            s if s == idx(StatKey::CdRel) => self.crit.cd_rel += v,
            s if s == idx(StatKey::CdAbs) => self.crit.cd_abs += v,
            _ => {}
        }
    }

    fn plus(&self, o: &DynTerms, k: f64) -> DynTerms {
        DynTerms {
            a: self.a + k * o.a,
            faction: self.faction + k * o.faction,
            co_flat: self.co_flat + k * o.co_flat,
            co_status: self.co_status + k * o.co_status,
            co_cold: self.co_cold + k * o.co_cold,
            crit: CritDeltas {
                cc_rel: self.crit.cc_rel + k * o.crit.cc_rel,
                cc_abs: self.crit.cc_abs + k * o.crit.cc_abs,
                cd_rel: self.crit.cd_rel + k * o.crit.cd_rel,
                cd_abs: self.crit.cd_abs + k * o.crit.cd_abs,
            },
        }
    }
}

/// Whether the kernel applies the dynamic terms of `slot` itself, per instance: A, F, the CO rows and the crit rows
/// (08 E-8.9 steps 2-4; ENG-2). Every other row is L3's or the evaluator's (see [`DynTerms`]).
pub fn kernel_row(slot: u16) -> bool {
    matches!(
        StatKey::from_index(usize::from(slot)),
        Some(
            StatKey::BaseDmg
                | StatKey::Faction
                | StatKey::CoFlat
                | StatKey::CoPerStatus
                | StatKey::CoPerColdStack
                | StatKey::CcRel
                | StatKey::CcAbs
                | StatKey::CdRel
                | StatKey::CdAbs
        )
    )
}

/// A kernel-row term gated by the instance's own hit outcome (domain-model.md §11.1 `OutcomeFilter`; engine.md §7.1
/// "the gated term only on the k = 0 branch with weight P(k = 0)·P(no proc of the instance)"): the delta with its other
/// variables at their expectation.
#[derive(Debug, Clone, Copy, PartialEq)]
struct GatedTerm {
    crit: wfd_model::CritOutcome,
    status: wfd_model::ProcOutcome,
    d: DynTerms,
}

/// A kernel-row term with a predicate on the distinct count n itself (08 E-8.9 step 4a; Spiteful Defilement): on while
/// `n < k` (`below`) or `n ≥ k`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PredTerm {
    k: u8,
    below: bool,
    d: DynTerms,
}

impl PredTerm {
    fn holds(&self, n: u32) -> bool {
        (n < u32::from(self.k)) == self.below
    }
}

/// The kernel-row dynamic terms of one instance split by how E-8.9 forms their expectation.
#[derive(Debug, Clone, PartialEq, Default)]
struct DynSplit {
    /// Terms whose variables are all taken at their expectation (linear uses).
    plain: DynTerms,
    /// Hit-outcome gated terms.
    gated: SmallVec<[GatedTerm; 2]>,
    /// Distinct-count predicate terms.
    pred: SmallVec<[PredTerm; 2]>,
}

/// P(k ∈ filter) of a tier law (02 E-2.7; domain-model.md §11.1).
fn tier_in(c: wfd_model::CritOutcome, k: u32) -> bool {
    use wfd_model::CritOutcome as C;
    match c {
        C::Any => true,
        C::None => k == 0,
        C::Exactly(n) => k == u32::from(n),
        C::AtLeast(n) => k >= u32::from(n),
    }
}

/// P(proc outcome) from the probability `p_none` that the instance delivers no proc (02 E-2.17).
fn proc_in(s: wfd_model::ProcOutcome, p_none: f64) -> f64 {
    use wfd_model::ProcOutcome as P;
    match s {
        P::Any => 1.0,
        P::None => p_none,
        P::Some => 1.0 - p_none,
    }
}

/// E[var] at the point for the dynamic terms (08 §5.10; status-group variables at their marginal expectations: the
/// joint expansions of E-8.9 step 4 are the CO count's and the crit factor's, done by the kernel itself).
#[allow(clippy::too_many_arguments)]
pub(crate) fn var_mean(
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
        // A hit-outcome gate (domain-model.md §11.1): the kernel's own rows weigh it inside the crit sum ([`dyn_terms`],
        // [`instance`]); a caller that needs the mean of another row's term weighs it itself (`ev::steady`).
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
) -> DynSplit {
    let mut d = DynSplit::default();
    for c in cx.coeffs {
        if !kernel_row(c.slot) {
            continue;
        }
        let mut v = c.coef;
        let mut outcome = None;
        let mut pred = None;
        for var in &c.vars {
            match var {
                StateVar::Outcome { crit, status } => outcome = Some((*crit, *status)),
                StateVar::DistinctBelow(k) if pred.is_none() && outcome.is_none() => {
                    pred = Some((*k, true));
                }
                StateVar::DistinctAtLeast(k) if pred.is_none() && outcome.is_none() => {
                    pred = Some((*k, false));
                }
                _ => v *= var_mean(cx, var, es, shot, spec, layer, sib),
            }
        }
        let mut t = DynTerms::default();
        t.add(c.slot, v);
        match (outcome, pred) {
            (Some((crit, status)), p) => {
                // A predicate beside an outcome gate is taken at its probability.
                if let Some((k, below)) = p {
                    let var = if below {
                        StateVar::DistinctBelow(k)
                    } else {
                        StateVar::DistinctAtLeast(k)
                    };
                    let w = var_mean(cx, &var, es, shot, spec, layer, sib);
                    t = DynTerms::default().plus(&t, w);
                }
                d.gated.push(GatedTerm { crit, status, d: t });
            }
            (None, Some((k, below))) => d.pred.push(PredTerm { k, below, d: t }),
            (None, None) => d.plain = d.plain.plus(&t, 1.0),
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

impl GroupModel<'_> {
    /// 08 E-8.9 step 4a: `E[Y·c^[use_c]·Deb^[use_deb]·Arm·1{mask(n_j)}]` for a predicate `mask` on the distinct count
    /// n_j of the instance (E-8.10: n_ext + the sibling-extended presence indicators). Each term of the CO sum reads
    /// the groups R of its other factors (PUN and COL through the crit factor, the layer's debuff group, COR and Heat
    /// through ARM) and its own counted group: the presence cases of the countable groups of R are enumerated (each
    /// group's law restricted to its case: present when n_g ≥ 1 or a sibling delivered g, absent otherwise; the sibling
    /// part pairs with f_g(0), CD-04) and the other countable groups enter through the Poisson-binomial law of their
    /// indicators. Exact under A-2 (TV-08-25(b)).
    fn expect_masked(
        &self,
        use_c: bool,
        use_deb: bool,
        arm: Option<(f64, f64)>,
        mask: &dyn Fn(u32) -> bool,
    ) -> f64 {
        let use_deb = use_deb && self.deb_on;
        let (w_a, w_u) = arm.unwrap_or((0.0, 1.0));
        let armed = w_a != 0.0;
        let lif = StatusType::LIF.index();
        let knd = StatusType::KND.index();
        let is_ext = |g: usize| self.ext[g] || (g == knd && self.ext[lif]);
        // The countable groups (E-8.10; KND and LIF one group, at KND's index).
        let countable = |g: usize| g != lif && !is_ext(g);
        let n_ext = (0..N_ST).filter(|g| *g != lif && is_ext(*g)).count() as u32;
        let pun = StatusType::PUN.index();
        let col = StatusType::COL.index();
        let deb = self.deb_s.index();
        let cor = StatusType::COR.index();
        let hea = StatusType::HEA.index();
        // The restriction of group g's law to its presence case.
        let in_case = |g: usize, on: bool, n: u32| -> f64 {
            let a = self.sib.a[g];
            match (on, n >= 1) {
                (true, true) => 1.0,
                (true, false) => a,
                (false, true) => 0.0,
                (false, false) => 1.0 - a,
            }
        };
        let mut total = 0.0;
        // One CO term: `coef` × its own group's indicator (`own`), the Cold part `cold` (c_cold·n_COL,j) or neither.
        let mut term = |coef: f64, own: Option<usize>, cold: bool| {
            if coef == 0.0 {
                return;
            }
            let mut reads: SmallVec<[usize; 6]> = SmallVec::new();
            if use_c || cold {
                reads.push(pun);
                reads.push(col);
            }
            if use_deb && !reads.contains(&deb) {
                reads.push(deb);
            }
            if armed {
                for g in [cor, hea] {
                    if !reads.contains(&g) {
                        reads.push(g);
                    }
                }
            }
            if let Some(g) = own
                && !reads.contains(&g)
            {
                reads.push(g);
            }
            let r: SmallVec<[usize; 6]> = reads.iter().copied().filter(|g| countable(*g)).collect();
            let rest: SmallVec<[f64; 18]> = StatusType::ALL
                .iter()
                .map(|s| s.index())
                .filter(|g| countable(*g) && !r.contains(g))
                .map(|g| indicator(self.present[g], self.sib, g))
                .collect();
            let law = crate::ev::poisson::poisson_binomial(&rest);
            for bits in 0u32..(1u32 << r.len()) {
                let case = |g: usize| -> Option<bool> {
                    r.iter().position(|x| *x == g).map(|i| bits & (1 << i) != 0)
                };
                if let Some(g) = own
                    && case(g) == Some(false)
                {
                    continue; // the term's indicator is 0
                }
                let on = bits.count_ones() + n_ext;
                let pn: f64 = law
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| mask(on + *k as u32))
                    .map(|(_, p)| *p)
                    .sum();
                if pn == 0.0 {
                    continue;
                }
                let f_of = |g: usize| move |n: u32| case(g).map_or(1.0, |c| in_case(g, c, n));
                // The own group outside R0 (its factor is its indicator: the "on" case of its law).
                let own_f = match own {
                    Some(g) if !(use_c || cold) || (g != pun && g != col) => {
                        let read = (use_deb && g == deb) || (armed && (g == cor || g == hea));
                        if read || !countable(g) {
                            1.0
                        } else {
                            indicator(self.present[g], self.sib, g)
                        }
                    }
                    _ => 1.0,
                };
                let fp = f_of(pun);
                let fc = f_of(col);
                let k = self.sib.k_col.live();
                let cap = self.col.cap;
                let crit = if use_c {
                    if cold {
                        self.cm.expect(self.pun, self.col, self.g, &fp, &|a| {
                            fc(a) * col_j(a, &k, cap)
                        })
                    } else {
                        self.cm.expect(self.pun, self.col, self.g, &fp, &fc)
                    }
                } else if cold {
                    self.pun.expect(&fp) * self.col.expect(|a| fc(a) * col_j(a, &k, cap))
                } else {
                    1.0
                };
                if crit == 0.0 {
                    continue;
                }
                let e_deb = if use_deb {
                    let fd = f_of(deb);
                    self.deb.expect(|n| fd(n) * debuff_mult(n8(n)))
                } else {
                    1.0
                };
                let e_arm = if armed {
                    let fr = f_of(cor);
                    let h_case = case(hea);
                    let a_h = self.sib.a[hea];
                    let fh = |live: bool| match h_case {
                        None => 1.0,
                        Some(true) => {
                            if live {
                                1.0
                            } else {
                                a_h
                            }
                        }
                        Some(false) => {
                            if live {
                                0.0
                            } else {
                                1.0 - a_h
                            }
                        }
                    };
                    let ea = arm_expect(self.cor, self.heat, |n, x, live| {
                        fr(n) * fh(live) * self.arm.factor(n, x)
                    });
                    let eu = arm_expect(self.cor, self.heat, |n, _, live| fr(n) * fh(live));
                    w_a * ea + w_u * eu
                } else {
                    w_u
                };
                total += coef * own_f * crit * e_deb * e_arm * pn;
            }
        };
        term(self.co.y_c, None, false);
        if self.co.beta != 0.0 {
            for s in StatusType::ALL {
                let g = s.index();
                if group_of(*s) != g || !self.counted(g) {
                    continue;
                }
                term(self.co.beta * self.co.b, Some(g), false);
            }
            if self.co.c_cold != 0.0 {
                term(self.co.beta * self.co.c_cold, None, true);
            }
        }
        total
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
    let dyn_s = dyn_terms(cx, es, shot, spec, layer, sib);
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

    // ---- ENG-4 (engine.md §4): a stance strike whose physical multipliers S^phys_j differ from the attack's (L3
    // composes with none, `resolve::point`) is recomposed (01 E-1.9, E-1.10; 07 §7.2, EC-01-34). A resolution that
    // mixes element switch states (`GateSet.elem_mixed`) cannot be recomposed as one state (R-T13b-2): the evaluators
    // split those states (`ev::gates`, `ev::steady::AttackSource`), and an unsplit one keeps the attack's composition.
    let recomposed = match melee {
        Some(m) if m.s_phys.iter().any(|x| *x != 0.0) && !ra.gates.elem_mixed => {
            Some(crate::resolve::composition::compose(
                ctx,
                &ra.compose,
                m.s_phys,
                layer == Layer::OG,
                en.immune,
            ))
        }
        _ => None,
    };

    // ---- weapon side per type at Y = 1, c = 1 (00 E-12: q_t·(1 + F)·G·Part; schedule factors) ----
    let q = match &recomposed {
        Some(c) => c.ratio_q,
        None if layer == Layer::OG => ra.ratio_q_og.unwrap_or(ra.ratio_q),
        None => ra.ratio_q,
    };
    let mut g = ra.g;
    if spec.pellet >= 1 {
        g *= ra.g_extra_pellets;
    }
    if let Some(m) = melee {
        g *= m.m_dmg;
    }
    // Schedule-driven members of G (06 §7): the beam ramp L_i, the sniper combo M_snp, Peacemaker M_pm(b_pm) (E-6.19).
    g *= shot.ramp * es.point.sniper_combo;
    if let Some(pm) = ra.firing.sched.peacemaker
        && melee.is_none()
    {
        g *= crate::schedule::peacemaker_mult(shot.peacemaker_burst, &pm);
    }
    let b_mean = if beam { ms } else { 1.0 };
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

    // ---- groups of E-8.9 ----
    let live = &es.live;
    let col = live[StatusType::COL.index()];
    let deb_s = debuff_status(layer);
    let deb_on = !(layer == Layer::HP && en.is_object);
    let arm = ArmModel::of(ctx, ra, en, es.point.s_flat);
    let freezable = !og
        && !en.flags.contains(wfd_model::EnemyFlags::NO_FREEZE)
        && col.cap != crate::status::CAP_UNBOUNDED
        && col.cap >= crate::spec_constants::COLD_FREEZE_STACKS;
    let tier_g = |k: u32| -> f64 {
        mechs
            .iter()
            .map(|m| mechanic_impl(&m.mechanic).ev_tier_factor(cx, m, ra, k))
            .product()
    };

    // ---- the instance's own procs (02 E-2.11-E-2.14; 08 E-8.2): independent of the kernel-row terms ----
    let w_s = match &recomposed {
        Some(c) => c.w,
        None if layer == Layer::OG => ra.status.w_og.unwrap_or(ra.status.w),
        None => ra.status.w,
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
    // Kohm family (06 E-6.18, 02 §4.8 EC-02-08): the listed per-pellet SC of a shot of n_k pellets is the data's
    // fully-spooled value × P_max/n_k (the data already divides by P_max), so the listed procs per shot do not depend
    // on the spool step. Only the listed SC0's share of SC is divided (`StatusResolved.sc_listed`, ruling 3 (g) on
    // R-T15a-12; flat SC additions are not; T15b).
    let p_max = f64::from(ra.firing.sched.kohm_max_pellets);
    let kohm_extra = if p_max > 0.0 && melee.is_none() && shot.pellets > 0.0 {
        ra.status.sc_listed * (p_max / shot.pellets - 1.0)
    } else {
        0.0
    };
    // 03 §5.1: nullified procs are not delivered, like those of an immune type (a forced one no longer makes the
    // instance proc).
    let mut undelivered = en.immune;
    for s in StatusType::ALL {
        let sd_p = sd_eff(ra.status.sd, ra.status.sd_type[s.index()]);
        if *s != StatusType::BLA && nullified(ctx, *s, sd_p) {
            undelivered |= wfd_model::StatusSet::of(*s);
        }
    }
    let mut eta = [0.0; N_ST];
    let mut presence = [0.0; N_ST];
    let mut e_sc = 0.0;
    let mut p_none_own = 0.0;
    {
        let mut add = |sc: f64, p: f64| {
            let (a, e, z0) = procs_of(
                sc,
                ms,
                beam,
                &w_s,
                &forced,
                undelivered,
                rag_branch,
                status_ok,
            );
            for s in 0..N_ST {
                presence[s] += p * a[s];
                eta[s] += p * e[s];
            }
            e_sc += p * sc * b_mean;
            p_none_own += p * z0;
        };
        let sc_of = |n_t: u32| {
            let base = crate::status::rules::live_sc(ctx, ra, n8(n_t), None);
            if kohm_extra == 0.0 || ra.status.sc <= 0.0 {
                base
            } else {
                base * (ra.status.sc + kohm_extra) / ra.status.sc
            }
        };
        if tau.mu > 0.0 || tau.certain > 0 || tau.n_ext > 0 {
            tau.for_each(|n, p| add(sc_of(n), p));
        } else {
            add(sc_of(0), 1.0);
        }
    }
    let own_eta = eta;
    let mut certain = [0.0; N_ST];
    for s in 0..N_ST {
        if presence[s] >= 1.0 && forced[s] >= 1.0 && spec.w >= 1.0 {
            certain[s] = forced[s].floor();
        }
    }

    // ---- the expectation models of E-8.9 steps 2-6 for one set of kernel-row terms ----
    let model = |d: &DynTerms| -> DmgModel {
        let mut buckets = a_buckets(ra);
        buckets.a += d.a;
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
        let c_status = co.c_status + d.co_status;
        let co_term = CoTerm {
            y_c: sy.y_const
                + sy.y_per_cx * co.c_x
                + beta * (co.c_flat + d.co_flat + c_status * det_n.unwrap_or(n_ext)),
            beta,
            b: if det_n.is_some() { 0.0 } else { c_status },
            c_cold: co.c_cold + d.co_cold,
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
        let faction = ra.faction + d.faction;
        let unit_scale = (1.0 + faction) * g * part.factor * b_mean;
        DmgModel {
            co_term,
            co_dot,
            faction,
            unit: q.map(|x| x * unit_scale),
            cm: CritModel::of(ctx, ra, &part, spec.radial, freezable, d.crit),
        }
    };
    // The distinct-count law of the instance (E-8.10 with the siblings; step 4a predicates).
    let p_pred = |t: &PredTerm| -> f64 {
        distinct_law(&present, sib, &ext)
            .iter()
            .enumerate()
            .filter(|(n, _)| t.holds(*n as u32))
            .map(|(_, p)| *p)
            .sum()
    };
    let m0 = model(&dyn_s.plain);
    let exact_terms = !(dyn_s.pred.is_empty() && dyn_s.gated.is_empty());
    let tiers0 = if dyn_s.gated.is_empty() {
        TierMarginal::default()
    } else {
        m0.cm.marginal(&live[StatusType::PUN.index()], &col)
    };
    let p_tiers = |t: &TierMarginal, c: wfd_model::CritOutcome| -> f64 {
        (0..crate::ev::joint::MAX_TIERS)
            .filter(|i| tier_in(c, t.base + *i as u32))
            .map(|i| t.p[i])
            .sum()
    };
    // Every other quantity of the instance (E[c], the tier law the mechanics read, the DoT seeds, the derived hits)
    // takes the predicate and outcome-gated terms at their probability (linear uses, 08 §5.10); only the direct damage
    // forms their exact expectations (step 4a, engine.md §7.1 outcome gates).
    let mut rest_d = dyn_s.plain;
    for t in &dyn_s.pred {
        rest_d = rest_d.plus(&t.d, p_pred(t));
    }
    for t in &dyn_s.gated {
        rest_d = rest_d.plus(
            &t.d,
            p_tiers(&tiers0, t.crit) * proc_in(t.status, p_none_own),
        );
    }
    let m_rest = if exact_terms { model(&rest_d) } else { m0 };
    let co_term = m_rest.co_term;
    let co_dot = m_rest.co_dot;
    let faction = m_rest.faction;
    let unit = m_rest.unit;
    let mut w_a = 0.0;
    for t in DamageType::ALL {
        if armored(*t) {
            w_a += unit[t.index()] * u[t.index()] * m_og;
        }
    }
    let gm = GroupModel {
        co: co_term,
        cm: &m_rest.cm,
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
    let tiers = m_rest.cm.marginal(gm.pun, &col);

    // ---- the direct damage (E-8.9 steps 4-6) of one model, optionally restricted to the distinct counts of `mask`
    // (step 4a) and with a tier factor `tf` (the mechanics' g(k), a hit-outcome restriction) ----
    let direct_of = |m: &DmgModel,
                     mask: Option<&dyn Fn(u32) -> bool>,
                     tf: &dyn Fn(u32) -> f64,
                     per_type: &mut DamageVec|
     -> f64 {
        let gm = GroupModel {
            co: m.co_term,
            cm: &m.cm,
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
            g: tf,
            cache: Default::default(),
        };
        let tiers = weighted_tiers(&m.cm.marginal(gm.pun, &col), tf);
        let slow = en.attenuation.is_some()
            || (armored_layer
                && min1_can_bind(
                    &m.unit,
                    &u,
                    &arm,
                    gm.cor,
                    &es.heat,
                    m.co_term.y_c,
                    &tiers,
                    armored,
                ));
        if slow {
            // Step 6 enumerates the tiers, ARM and debuff states with Y at its expectation; a step-4a predicate is
            // taken at its probability there (approximation, R-T15a-12(e)).
            let e_y = gm.expect(false, false, None, &[]);
            let p_mask = mask.map_or(1.0, |f| {
                distinct_law(&present, sib, &ext)
                    .iter()
                    .enumerate()
                    .filter(|(n, _)| f(*n as u32))
                    .map(|(_, p)| *p)
                    .sum()
            });
            let mut pt = [0.0; wfd_model::N_DT];
            let d = slow_direct(
                ctx,
                en,
                layer,
                &tsv,
                &hit_terms,
                &m.unit,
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
                &mut pt,
            );
            for (o, v) in per_type.iter_mut().zip(pt) {
                *o += p_mask * v;
            }
            return p_mask * d;
        }
        let w_a: f64 = DamageType::ALL
            .iter()
            .filter(|t| armored(**t))
            .map(|t| m.unit[t.index()] * u[t.index()] * m_og)
            .sum();
        let (s_a, s_u) = match mask {
            Some(f) => (
                if w_a != 0.0 {
                    gm.expect_masked(true, true, Some((1.0, 0.0)), f)
                } else {
                    0.0
                },
                gm.expect_masked(true, true, None, f),
            ),
            None => (
                if w_a != 0.0 {
                    gm.expect(true, true, Some((1.0, 0.0)), &[])
                } else {
                    0.0
                },
                gm.expect(true, true, None, &[]),
            ),
        };
        let mut d = 0.0;
        for t in DamageType::ALL {
            let i = t.index();
            let v = m.unit[i] * u[i] * m_og;
            if v != 0.0 {
                let x = v * if armored(*t) { s_a } else { s_u };
                per_type[i] += x;
                d += x;
            }
        }
        d
    };
    let mut per_type = [0.0; wfd_model::N_DT];
    let mut direct = if !exact_terms {
        // The plain model is the instance's own: the group model above (its caches) and its tier law serve.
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
        if slow {
            slow_direct(
                ctx,
                en,
                layer,
                &tsv,
                &hit_terms,
                &unit,
                m_og,
                e_y,
                &weighted_tiers(&tiers, &tier_g),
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
        }
    } else if dyn_s.pred.is_empty() {
        direct_of(&m0, None, &tier_g, &mut per_type)
    } else {
        // Step 4a: the counts n split into intervals on which the same predicate terms hold; each interval's model is
        // the plain terms plus those.
        let mut d = 0.0;
        let n_max = N_ST as u32 + 1;
        let cfg = |n: u32| -> u32 {
            dyn_s
                .pred
                .iter()
                .enumerate()
                .filter(|(_, t)| t.holds(n))
                .fold(0u32, |acc, (i, _)| acc | (1 << i))
        };
        let mut lo = 0u32;
        while lo <= n_max {
            let c = cfg(lo);
            let mut hi = lo;
            while hi < n_max && cfg(hi + 1) == c {
                hi += 1;
            }
            let mut dd = dyn_s.plain;
            for (i, t) in dyn_s.pred.iter().enumerate() {
                if c & (1 << i) != 0 {
                    dd = dd.plus(&t.d, 1.0);
                }
            }
            let top = hi == n_max;
            let mask = move |n: u32| n >= lo && (top || n <= hi);
            d += direct_of(&model(&dd), Some(&mask), &tier_g, &mut per_type);
            lo = hi + 1;
        }
        d
    };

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
    // The procs of the mechanics other than extra hits (the instance's own trigger unit, 04 §4.1; T15b).
    let mut pm_unit = ProcMass::default();
    let is_xh = |m: &MechInst| matches!(m.mechanic, wfd_model::Mechanic::ExtraHit(_));
    for m in mechs {
        let imp = mechanic_impl(&m.mechanic);
        imp.ev_instance(cx, m, ra, &pt, &out, view, &mut acc);
        imp.ev_procs(cx, m, ra, &pt, &out, &mut pm);
        if !is_xh(m) {
            imp.ev_procs(cx, m, ra, &pt, &out, &mut pm_unit);
        }
    }
    let mut a_unit = presence;
    for ((a, p), c) in a_unit.iter_mut().zip(pm_unit.presence).zip(pm_unit.certain) {
        if p > 0.0 {
            *a = 1.0 - (1.0 - *a) * (1.0 - p.clamp(0.0, 1.0));
        }
        if c > 0 {
            *a = 1.0;
        }
    }
    // The instance's own procs before the mechanics' join them (the E-8.3 form of a DoT registration's own count).
    let own_presence = presence;
    let own_certain = certain;
    // m_{s,e} (E-8.2): the own procs are independent of the crit roll (CD-03, A-2), E[c·N] = E[c]·E[N]; a mechanic's
    // procs may depend on the tier (crit-only procs such as Hunter Munitions: C1 = E[c·1{k ≥ 1}]), so their mass is
    // Σ_k P(k)·c_k·E[N_mech | k], from one call per tier with the tier law degenerate at k. The same calls give
    // P(no mechanic proc | k), which `on_plain_hit` (08 E-8.15: P(k = 0)·P(no delivered proc | k = 0)) and the
    // hit-outcome gates read.
    let mut mass = [0.0; N_ST];
    for s in 0..N_ST {
        mass[s] = e_c * own_eta[s];
    }
    let mech_none = |pmk: &ProcMass| -> f64 {
        pmk.presence
            .iter()
            .zip(pmk.certain)
            .map(|(p, c)| if c > 0 { 0.0 } else { 1.0 - p.clamp(0.0, 1.0) })
            .product()
    };
    // P(k = base + j) and P(no proc | k) per tier of the three-tier form.
    let mut none_k = [p_none_own; 3];
    let mut none_k_unit = [p_none_own; 3];
    let mech_procs = pm.mass.iter().any(|x| *x > 0.0) || pm.presence.iter().any(|x| *x > 0.0);
    if mech_procs {
        for (j, (pk, ck)) in dist.p.iter().zip(cvals).enumerate() {
            if *pk <= 0.0 {
                continue;
            }
            let mut d1 = dist;
            d1.p = [0.0; 3];
            d1.p[j] = 1.0;
            d1.mean = f64::from(dist.base + j as u32);
            let mut c1 = [0.0; 3];
            c1[j] = ck;
            let o1 = InstanceOutcome {
                tier: TierOutcome::Expected { dist: d1, c: c1 },
                ..out
            };
            let mut pk_mass = ProcMass::default();
            let mut pk_unit = ProcMass::default();
            for m in mechs {
                mechanic_impl(&m.mechanic).ev_procs(cx, m, ra, &pt, &o1, &mut pk_mass);
                if !is_xh(m) {
                    mechanic_impl(&m.mechanic).ev_procs(cx, m, ra, &pt, &o1, &mut pk_unit);
                }
            }
            for (m, x) in mass.iter_mut().zip(pk_mass.mass) {
                *m += pk * ck * x;
            }
            none_k[j] = p_none_own * mech_none(&pk_mass);
            none_k_unit[j] = p_none_own * mech_none(&pk_unit);
        }
    }
    let p_none: f64 = dist.p.iter().zip(none_k).map(|(p, z)| p * z).sum();
    let p_plain = if dist.base == 0 {
        dist.p[0] * none_k[0]
    } else {
        0.0
    };
    let mut unit = UnitTrig {
        a: a_unit,
        none: dist.p.iter().zip(none_k_unit).map(|(p, z)| p * z).sum(),
        plain: if dist.base == 0 {
            dist.p[0] * none_k_unit[0]
        } else {
            0.0
        },
        head: !spec.radial && part.headshot,
        weak_point: !spec.radial && part.weak_point,
        ..UnitTrig::default()
    };
    let p_tier1 = tiers.p_tier(1);
    // Hit-outcome gates (engine.md §7.1, domain-model.md §11.1): the gated term changes the direct damage only on the
    // tiers of its crit filter, weighted by the probability of its proc filter (the proc outcome taken as independent
    // of the tier within the filter, A-1): `D += P_S·(D_on|F − D_base|F)`, the restriction inside the crit sum.
    for t in &dyn_s.gated {
        let p_s = proc_in(t.status, p_none);
        if p_s == 0.0 {
            continue;
        }
        let crit = t.crit;
        let tf = |k: u32| if tier_in(crit, k) { tier_g(k) } else { 0.0 };
        let mut on_t = [0.0; wfd_model::N_DT];
        let mut off_t = [0.0; wfd_model::N_DT];
        let on = direct_of(&model(&dyn_s.plain.plus(&t.d, 1.0)), None, &tf, &mut on_t);
        let off = direct_of(&m0, None, &tf, &mut off_t);
        direct += p_s * (on - off);
        for i in 0..wfd_model::N_DT {
            per_type[i] += p_s * (on_t[i] - off_t[i]);
        }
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
    let mut extra = 0.0;
    let mut per_source: SmallVec<[(SourceKind, f64); 8]> = SmallVec::new();
    let mut copies: SmallVec<[DerivedHit; 1]> = SmallVec::new();
    for h in &acc.hits {
        if h.kind == InstanceKind::ExtraHit
            && matches!(h.source, SourceKind::ExtraHit(_))
            && usize::from(unit.xh_n) < MAX_XH_UNITS
        {
            // 04 §4.1: an extra hit is a trigger unit of its own (T15b): Xata's Whisper (a Void roll) has k = 0; a
            // forced proc is delivered unless its type is immune or nullified.
            let (crit, status, p_proc) = match h.status {
                crate::resolve::XhProc::Roll => {
                    let ok = status_ok && !undelivered.has(StatusType::VOI);
                    (
                        false,
                        Some(StatusType::VOI),
                        if ok {
                            (e_sc / b_mean.max(f64::MIN_POSITIVE)).clamp(0.0, 1.0)
                        } else {
                            0.0
                        },
                    )
                }
                crate::resolve::XhProc::Forced(s) => (
                    true,
                    Some(s),
                    f64::from(u8::from(status_ok && !undelivered.has(s))),
                ),
                crate::resolve::XhProc::None => (true, None, 0.0),
            };
            unit.xh[usize::from(unit.xh_n)] = XhUnit {
                crit,
                status,
                p_proc,
            };
            unit.xh_n += 1;
        }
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
    let mut heat_xeta = 0.0;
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
        let mut snap = snapshot(ctx, ra, s, &hit, 0.0);
        if s == StatusType::HEA {
            heat_inherit_own(ctx, ra, &mut snap);
        }
        let x = tick_mult(ctx, &snap, s);
        let seed_unit = snap.seed; // (1 + F)·G·b·Part
        let groups = side.groups();
        // E[Y·c] of the seed with the two-time groups' indicators at 1 (`DotTerm::tt` subtracts their absence); the
        // seed's E[Y·c·N] is taken as E[Y·c]·E[N] (the Tau group of N not expanded jointly, R-T15a-7).
        let y_c = gm_dot.expect(true, false, None, &groups);
        if s == StatusType::HEA {
            heat_v += seed_unit * x * gm_dot.expect(true, false, None, &[]) * n_s;
            heat_xeta += x * n_s;
            continue;
        }
        let a = dot_acc(ctx);
        let mut tt: SmallVec<[(StatusType, f64, f64); 4]> = SmallVec::new();
        let mut tt_sib: SmallVec<[(StatusType, ProcCount); 3]> = SmallVec::new();
        if co_dot.beta != 0.0 && co_dot.b != 0.0 {
            for gst in &groups {
                let gi = gst.index();
                if !gm.counted(gi) {
                    continue;
                }
                let p0 = (1.0 - es.presence(*gst)) * (1.0 - sib.a[gi]);
                let coef = x * seed_unit * co_dot.beta * co_dot.b * e_c * n_s;
                tt.push((*gst, coef, p0));
                tt_sib.push((*gst, sib.count(*gst)));
            }
        }
        let sd_p = sd_eff(ra.status.sd, ra.status.sd_type[i]);
        let (delta, ticks, base_v, group_plus_one) = match s {
            StatusType::BLA => {
                // A-9: one host hit max(1, 0.3·H) per stack at fuse expiry (03 E-3.9; H with c inside, no "+1"). The
                // floor applies per crit tier (08 E-8.11 BLA row, E-8.9 step 6): when it can bind, the tiers of the
                // marginal over PUN are enumerated with Y at its expectation (the two-time CO terms then vanish).
                let h = stack_value(&ProcSnapshot {
                    seed: seed_unit,
                    ..snap
                });
                let kd = k_dot(ctx, s);
                let e_y_seed = gm_dot.expect(false, false, None, &[]);
                let mut c_min = f64::INFINITY;
                for (p, cm_i) in tiers.p.iter().zip(tiers.c_mass) {
                    if *p > 0.0 {
                        c_min = c_min.min(cm_i / p);
                    }
                }
                let host = if c_min.is_finite() && kd * h * e_y_seed * c_min < BLAST_HIT_MIN {
                    tt.clear();
                    tt_sib.clear();
                    tiers
                        .p
                        .iter()
                        .zip(tiers.c_mass)
                        .filter(|(p, _)| **p > 0.0)
                        .map(|(p, cm_i)| p * (kd * h * e_y_seed * cm_i / p).max(BLAST_HIT_MIN))
                        .sum::<f64>()
                } else {
                    kd * h * y_c
                };
                (duration(ctx, s, sd_p), 1, host * n_s, 0.0)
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
                certain: own_certain[i].min(n_s),
                eta: n_s,
                z: 1.0 - own_presence[i],
            },
            base: base_v,
            tt,
            group_plus_one,
            later: ProcCount::ZERO,
            weight: 1.0,
            sib: tt_sib,
            owner: 0,
        });
    }
    for d in &acc.dots {
        // The mechanics' procs (an extra hit's forced proc, `proc_on_event` …): their snapshot is final.
        if d.status == StatusType::HEA {
            let mut snap = d.snap;
            heat_inherit_own(ctx, ra, &mut snap);
            let x = tick_mult(ctx, &snap, d.status);
            heat_v += d.weight * d.snap.seed * x;
            heat_xeta += d.weight * x;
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
            sib: SmallVec::new(),
            owner: 0,
        });
    }

    // 03 §9.4: the second dip M_tick of the `dot = "twice"` groups on every tick, Heat pulse and Blast host hit of the
    // instance's procs, in the same state as the seed's first dip (the resolution's branch; 08 E-8.9 step 4c, A-12;
    // ruling 2 on T15a and T16, T15b).
    let m_tick = ra.twice.m_tick();
    if (m_tick - 1.0).abs() > 0.0 {
        for d in &mut dots {
            d.base *= m_tick;
            for t in &mut d.tt {
                t.1 *= m_tick;
            }
            d.group_plus_one *= m_tick;
        }
        heat_v *= m_tick;
        heat_xeta *= m_tick;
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
        p_tier1,
        p_plain,
        p_none,
        unit,
        eta,
        presence,
        certain,
        mass,
        dots,
        heat_v,
        heat_xeta,
        tick_factor,
        copies,
    }
}

/// The kernel-row quantities of one set of dynamic terms (08 E-8.9 steps 2-3): the CO term of the instance and of its
/// DoT seeds, the faction bucket, the weapon side per type at Y = 1, c = 1, and the crit model.
#[derive(Debug, Clone, Copy, PartialEq)]
struct DmgModel {
    co_term: CoTerm,
    co_dot: CoTerm,
    faction: f64,
    unit: DamageVec,
    cm: CritModel,
}

/// The tier marginal with a tier factor `tf` folded into its crit mass (the mechanics' g(k) of 02 E-2.19 for step 6's
/// enumeration); a tier with `tf(k) = 0` (a hit-outcome restriction) is removed.
fn weighted_tiers(t: &TierMarginal, tf: &dyn Fn(u32) -> f64) -> TierMarginal {
    let mut o = *t;
    for i in 0..crate::ev::joint::MAX_TIERS {
        let f = tf(t.base + i as u32);
        if f == 0.0 {
            o.p[i] = 0.0;
            o.c_mass[i] = 0.0;
        } else {
            o.c_mass[i] *= f;
        }
    }
    o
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

/// `A_s`, `E[N_s]` and P(no delivered proc) of an instance's own procs (02 E-2.12-E-2.14, E-2.17; beams E-2.3:
/// `SC_tick = b·SC_r` with b = floor(MS) + Bernoulli(frac(MS)), forced procs once per tick).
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
) -> ([f64; N_ST], [f64; N_ST], f64) {
    if !beam {
        let (a, e) = own_procs(sc, w, forced, immune, rag, status_ok);
        return (a, e, own_no_proc(sc, w, forced, immune, rag, status_ok));
    }
    let n = ms.floor();
    let f = ms - n;
    let mut a = [0.0; N_ST];
    let mut e = [0.0; N_ST];
    let mut z = 0.0;
    for (b, p) in [(n, 1.0 - f), (n + 1.0, f)] {
        if p <= 0.0 {
            continue;
        }
        let (ab, eb) = own_procs(b * sc, w, forced, immune, rag, status_ok);
        for s in 0..N_ST {
            a[s] += p * ab[s];
            e[s] += p * eb[s];
        }
        z += p * own_no_proc(b * sc, w, forced, immune, rag, status_ok);
    }
    (a, e, z)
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
/// and `og_present` false) is on the children of the stun-gated attack, never on that attack itself (06 E-6.24 as
/// revised on 2026-12-02 after R-T15a-1, TV-06-27: 1 Zymos explosion and 0 spores on an overguarded target). The T-41
/// fraction is the caller's.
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
    /// P(k = 1).
    pub p_tier1: f64,
    /// P(k = 0)·P(no delivered proc | k = 0) (`on_plain_hit`).
    pub p_plain: f64,
    /// P(no delivered proc of any source).
    pub p_none: f64,
    /// Its trigger units (04 §4.1, E-4.9; 08 E-8.15). Addition of T15b.
    pub unit: UnitTrig,
}

/// Per-shot trigger probabilities of one event (08 E-8.15, a shot as the hit unit), each formed inside a RAG branch
/// over the instances of the shot (existence weights w: an instance that does not exist neither crits nor procs) and
/// mixed over the branches.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShotTriggers {
    /// P(some instance has k ≥ 1).
    pub crit: f64,
    /// P(some instance has k ≥ 2) (`on_big_crit`).
    pub big: f64,
    /// P(some instance has k = 1).
    pub tier1: f64,
    /// Π over the instances of P(k = 0)·P(no delivered proc) (`on_plain_hit`, 04 §4.1).
    pub plain: f64,
}

/// The no-success products of one multi-instance trigger unit (04 §4.1, E-4.9; 08 E-8.15), formed inside one RAG branch
/// over the unit's instances in one proc event (existence weights w: an instance that does not exist neither crits
/// nor procs) and mixed over the RAG branches (and the evaluator's gate branches, `mix_events`) after the product:
/// "the product over the instances of one event is formed inside each RAG branch (E-8.2)" (08 E-8.15; EC-08-61). The
/// success probability of the unit for a trigger is [`UnitZ::success`]; an input spread over several proc events
/// multiplies their factors ([`UnitZ::times`]). Addition of T15b.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitZ {
    /// `Π (1 − w)`: no instance of the unit exists.
    pub none: f64,
    /// `Π (1 − w·P(k ≥ 1))`.
    pub crit: f64,
    /// `Π (1 − w·P(k = 1))`.
    pub tier1: f64,
    /// `Π (1 − w·P(k ≥ 2))`.
    pub big: f64,
    /// Per status s: P(no instance of the unit delivers s), the π' pass of 08 E-8.15 over the kernel's E-8.2 pass
    /// (the instances outside the unit neutral; for an input unit every instance of the event is in it, so this is
    /// `1 − π_{s,e}`).
    pub status: [f64; N_ST],
    /// `Π (1 − w·d)`: no instance delivers a proc of any source (`on_status(any)`).
    pub any: f64,
    /// `Π (1 − w·(1 − P(plain)))`: every existing instance is plain (`on_plain_hit` is this minus [`UnitZ::none`]).
    pub plain: f64,
    /// `Π (1 − w·[headshot])` over the direct instances.
    pub head: f64,
    /// `Π (1 − w·[weak point])` over the direct instances.
    pub weak: f64,
}

impl Default for UnitZ {
    /// The empty unit: every product 1.
    fn default() -> Self {
        UnitZ {
            none: 1.0,
            crit: 1.0,
            tier1: 1.0,
            big: 1.0,
            status: [1.0; N_ST],
            any: 1.0,
            plain: 1.0,
            head: 1.0,
            weak: 1.0,
        }
    }
}

impl UnitZ {
    /// The empty mixture (every product 0), the start of [`UnitZ::add_scaled`].
    const ZERO: UnitZ = UnitZ {
        none: 0.0,
        crit: 0.0,
        tier1: 0.0,
        big: 0.0,
        status: [0.0; N_ST],
        any: 0.0,
        plain: 0.0,
        head: 0.0,
        weak: 0.0,
    };

    /// `self += k·o` (the mixture over branches of positive weight k).
    fn add_scaled(&mut self, o: &UnitZ, k: f64) {
        self.none += k * o.none;
        self.crit += k * o.crit;
        self.tier1 += k * o.tier1;
        self.big += k * o.big;
        for (a, b) in self.status.iter_mut().zip(o.status) {
            *a += k * b;
        }
        self.any += k * o.any;
        self.plain += k * o.plain;
        self.head += k * o.head;
        self.weak += k * o.weak;
    }

    /// The unit over two proc events (an input whose strikes lie in several events, 08 E-8.15): the products
    /// multiply (the events' RAG states independent, A-13).
    pub fn times(&self, o: &UnitZ) -> UnitZ {
        let mut out = *self;
        out.none *= o.none;
        out.crit *= o.crit;
        out.tier1 *= o.tier1;
        out.big *= o.big;
        for (a, b) in out.status.iter_mut().zip(o.status) {
            *a *= b;
        }
        out.any *= o.any;
        out.plain *= o.plain;
        out.head *= o.head;
        out.weak *= o.weak;
        out
    }

    /// Adds one instance of existence `w` with the success probabilities `p` of its own unit (04 §4.1).
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        w: f64,
        crit: f64,
        tier1: f64,
        big: f64,
        a: &[f64; N_ST],
        any: f64,
        plain: f64,
        head: bool,
        weak: bool,
    ) {
        let w = w.clamp(0.0, 1.0);
        self.none *= 1.0 - w;
        self.crit *= 1.0 - w * crit;
        self.tier1 *= 1.0 - w * tier1;
        self.big *= 1.0 - w * big;
        for (z, x) in self.status.iter_mut().zip(a) {
            *z *= 1.0 - w * x;
        }
        self.any *= 1.0 - w * any;
        self.plain *= 1.0 - w * (1.0 - plain);
        if head {
            self.head *= 1.0 - w;
        }
        if weak {
            self.weak *= 1.0 - w;
        }
    }

    /// P(trigger condition at the unit) for `trig` (04 E-4.9, 08 E-8.15), without the effect's chance; 0 for a trigger
    /// that is not a hit-unit trigger.
    pub fn success(&self, trig: &wfd_model::TriggerId) -> f64 {
        use wfd_model::TriggerId as T;
        let p = match trig {
            T::OnHit => 1.0 - self.none,
            T::OnCrit => 1.0 - self.crit,
            T::OnTier1Crit => 1.0 - self.tier1,
            T::OnBigCrit => 1.0 - self.big,
            T::OnStatus(s) => 1.0 - self.status[s.index()],
            T::OnAnyStatus => 1.0 - self.any,
            T::OnHeadshot => 1.0 - self.head,
            T::OnWeakPointHit => 1.0 - self.weak,
            T::OnPlainHit => self.plain - self.none,
            T::OnMeleeHitCount(n) => (1.0 - self.none) / f64::from((*n).max(1)),
            _ => 0.0,
        };
        p.clamp(0.0, 1.0)
    }
}

/// The trigger-unit factors of one proc event (08 E-8.15): the shot unit (its pellets, merged tick or melee hit; Melee
/// Duplicate copies, extra hits and zero-delay children are units of their own) and the event's part of an input unit
/// (every instance, extra hits and children included; on_status(s) from the event's π_{s,e}). Addition of T15b.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EventUnits {
    /// The shot unit.
    pub shot: UnitZ,
    /// The event's part of its input's unit.
    pub input: UnitZ,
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
    /// `Σ w·η_HEA·X_base,HEA` over the event's instances (zero-delay children included): `heat_xeta/η_HEA` is the X̄
    /// of the "+1" of 08 E-8.8. Addition of T15b.
    pub heat_xeta: f64,
    /// `Σ w·P(k = x)` over the event's crit-rolling instances (pellets, merged ticks, melee hits, Melee Duplicate
    /// copies, zero-delay child instances; not extra hits), x = 0 … 6 and 7 = "7 or more": the window crit-tier
    /// distribution of 08 §8.4 sums these over the window and divides by the summed weights ([`EventEv::tier_w`]).
    /// Addition of T15b.
    pub tiers: [f64; wfd_model::N_TIER_BINS],
    /// `Σ w` of the instances of [`EventEv::tiers`]. Addition of T15b.
    pub tier_w: f64,
    /// The DoT registrations of every instance, weights applied, with the later procs of the event filled in
    /// (`DotTerm::later`).
    pub dots: SmallVec<[DotTerm; 8]>,
    /// The instances in order (RAG-mixed).
    pub instances: SmallVec<[InstanceSummary; 4]>,
    /// The instances of the zero-delay children ([`event_unit`]) in order (RAG-mixed): trigger units of their own
    /// under `hit_unit` = pellet, shot or instance (04 §4.1, 08 E-8.15), never part of the shot unit. Addition of
    /// T15b.
    pub child_units: SmallVec<[InstanceSummary; 2]>,
    /// The shot-level trigger probabilities (RAG-mixed).
    pub shot: ShotTriggers,
    /// The no-success products of the event's shot unit and input unit, each formed inside a RAG branch and mixed
    /// after (08 E-8.15; `ev::window_exact::event_units`). Addition of T15b.
    pub units: EventUnits,
    /// The expected direct damage of the zero-delay children's instances by final type (with [`EventEv::child`]: the
    /// children's part of a unit's per-type breakdown, 08 §8.2). Addition of T15b.
    pub child_per_type: DamageVec,
    /// The expected damage (direct and derived hits) of each zero-delay child's instances ([`event_unit`]), not in
    /// `direct`/`extra`.
    pub child: SmallVec<[f64; 2]>,
    /// r_e of 08 E-8.27 before the RAG thinning: P(the event delivers a Lifted proc) (π_LIF); the caller multiplies by
    /// P_LIF at the event (the target Lifted) and the forced ragdoll terms.
    pub lif: f64,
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
        self.heat_xeta += k * o.heat_xeta;
        for (a, b) in self.tiers.iter_mut().zip(o.tiers) {
            *a += k * b;
        }
        self.tier_w += k * o.tier_w;
        for d in &o.dots {
            self.dots.push(d.scaled(k));
        }
        self.shot.crit += k * o.shot.crit;
        self.shot.big += k * o.shot.big;
        self.shot.tier1 += k * o.shot.tier1;
        self.shot.plain += k * o.shot.plain;
        for (a, b) in self.child_per_type.iter_mut().zip(o.child_per_type) {
            *a += k * b;
        }
        self.lif += k * o.lif;
        if self.child.len() < o.child.len() {
            self.child.resize(o.child.len(), 0.0);
        }
        for (a, b) in self.child.iter_mut().zip(&o.child) {
            *a += k * b;
        }
    }
}

/// 03 §10.3 with T-26 `heatInherit` set and no T-43 external Heat: every own Heat proc's tick multiplier takes
/// E^dot_HEA = v and F_tick = F_inh (`status::heat::inherit` of a proc whose episode's first source is the external one;
/// compat D-028: E^dot = v, F its own), so the Heat value v_e of E-8.2 and its X̄ do (the simulator applies the same
/// rule at each join, `mc::sim`). Under T-43 the walks apply it through `ev::window_exact::external_heat_x`; unset (v =
/// 0) a proc keeps its own values (one weapon: p₁'s are its own). T15c (the item T15b found missing, CONTRACTS.md
/// "Rulings on T15b" 6).
fn heat_inherit_own(
    ctx: &StageCtx,
    ra: &ResolvedAttack,
    snap: &mut crate::status::dot::ProcSnapshot,
) {
    let h = StatusType::HEA.index();
    if ra.status.n_ext[h] == 0 && ra.status.heat_inherit != 0.0 {
        crate::status::heat::inherit(
            ctx,
            snap,
            None,
            crate::status::heat::InheritInputs {
                v: ra.status.heat_inherit,
                f_inh: ra.status.heat_inherit_faction,
            },
        );
    }
}

/// The mixture `Σ w_k·U_k` of the trigger-unit factors of weighted parts (their products formed inside each part).
fn mix_units<'e>(parts: impl Iterator<Item = (f64, &'e EventEv)>) -> EventUnits {
    let mut out = EventUnits {
        shot: UnitZ::ZERO,
        input: UnitZ::ZERO,
    };
    let mut total = 0.0;
    for (w, e) in parts {
        out.shot.add_scaled(&e.units.shot, w);
        out.input.add_scaled(&e.units.input, w);
        total += w;
    }
    if total <= 0.0 {
        return EventUnits::default();
    }
    if (total - 1.0).abs() > 1e-12 {
        let mut n = EventUnits {
            shot: UnitZ::ZERO,
            input: UnitZ::ZERO,
        };
        n.shot.add_scaled(&out.shot, 1.0 / total);
        n.input.add_scaled(&out.input, 1.0 / total);
        return n;
    }
    out
}

/// The mixture `Σ w_k·E_k` of the events of one slot over states the caller enumerates (gate resolutions of engine.md
/// §7.4, the on/off branches of 08 E-8.9 step 4c, the first/last-shot marks of 06 §10.4), each formed with its own
/// state: means, presences π (a mixture of the branch presences), masses and DoT registrations add with the weights;
/// a proc is certain only when it is certain in every part of positive weight (E-8.2); the instance summaries mix
/// position by position when every part has the same instances, else they are listed with their weights in `w`.
pub fn mix_events(mut parts: SmallVec<[(f64, EventEv); 4]>) -> EventEv {
    parts.retain(|(w, _)| *w > 0.0);
    if parts.len() == 1 && (parts[0].0 - 1.0).abs() <= f64::EPSILON {
        return parts.pop().map(|(_, e)| e).unwrap_or_default();
    }
    let mut out = EventEv::default();
    if parts.is_empty() {
        return out;
    }
    for (w, e) in &parts {
        out.scale_add(e, *w);
    }
    for s in 0..N_ST {
        out.certain[s] = parts
            .iter()
            .map(|(_, e)| e.certain[s])
            .fold(f64::INFINITY, f64::min);
    }
    out.instances = mix_list(&parts, |e| &e.instances);
    out.child_units = mix_list(&parts, |e| &e.child_units);
    out.units = mix_units(parts.iter().map(|(w, e)| (*w, e)));
    out
}

/// The instance summaries of the parts of [`mix_events`] mixed position by position when every part has the same
/// instances, else listed with their weights in `w`.
fn mix_list<const N: usize>(
    parts: &[(f64, EventEv)],
    list: impl Fn(&EventEv) -> &SmallVec<[InstanceSummary; N]>,
) -> SmallVec<[InstanceSummary; N]>
where
    [InstanceSummary; N]: smallvec::Array<Item = InstanceSummary>,
{
    let mut out: SmallVec<[InstanceSummary; N]> = SmallVec::new();
    let n = list(&parts[0].1).len();
    if parts.iter().all(|(_, e)| list(e).len() == n) {
        let total: f64 = parts.iter().map(|(w, _)| *w).sum();
        for k in 0..n {
            let mut m = list(&parts[0].1)[k];
            let mix = |f: &dyn Fn(&InstanceSummary) -> f64| -> f64 {
                parts.iter().map(|(w, e)| w * f(&list(e)[k])).sum::<f64>() / total
            };
            m.direct = mix(&|i| i.direct);
            m.extra = mix(&|i| i.extra);
            m.e_n = mix(&|i| i.e_n);
            m.e_n_col = mix(&|i| i.e_n_col);
            m.e_c = mix(&|i| i.e_c);
            m.e_y = mix(&|i| i.e_y);
            m.p_crit = mix(&|i| i.p_crit);
            m.p_big = mix(&|i| i.p_big);
            m.p_tier1 = mix(&|i| i.p_tier1);
            m.p_plain = mix(&|i| i.p_plain);
            m.p_none = mix(&|i| i.p_none);
            for st in 0..N_ST {
                m.unit.a[st] = mix(&|i| i.unit.a[st]);
            }
            m.unit.none = mix(&|i| i.unit.none);
            m.unit.plain = mix(&|i| i.unit.plain);
            for x in 0..MAX_XH_UNITS {
                m.unit.xh[x].p_proc = mix(&|i| i.unit.xh[x].p_proc);
            }
            m.w = mix(&|i| i.w);
            out.push(m);
        }
    } else {
        for (w, e) in parts {
            for i in list(e) {
                let mut m = *i;
                m.w *= w;
                out.push(m);
            }
        }
    }
    out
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
    event_unit(cx, mechs, ra, shot, es, view, &[])
}

/// A zero-delay child of a shot (06 E-6.23-E-6.25 with `delay` = 0; 08 §4.2): its attack's evaluation context (its
/// own dynamic terms), resolution and mechanics, and its expected instances per parent shot (06 E-6.24 in the
/// evaluators: [`child_instances`] with the T-41 fraction applied by the caller). Addition of T15a.
#[derive(Clone, Copy)]
pub struct ChildUnit<'a> {
    /// The child attack's context.
    pub cx: EvalCtx<'a>,
    /// Its resolution.
    pub ra: &'a ResolvedAttack,
    /// Its mechanics.
    pub mechs: &'a [MechInst],
    /// Expected instances per parent shot.
    pub n: f64,
}

/// [`event`] with the shot's zero-delay children: "a child instance at the same time as its parent's pellets belongs
/// to the parent's shot and is processed after all pellets" (08 §4.2), so the children's instances follow the
/// pellets and copies in the forward pass (E-8.2, E-8.10: they count among the instances j′ < j of every later one,
/// and see every pellet's procs as siblings): n per shot as floor(n) instances of weight 1 and one of weight frac(n)
/// (× the shot weight). Their damage is reported per child in [`EventEv::child`], their DoT registrations carry
/// `DotTerm::owner` = k + 1; the event's procs (η, π, c, m, v) include them (one status timeline, 08 §4.5). Delayed
/// children are their own events (T15b's group walk; R-T15a-12(b)).
#[allow(clippy::too_many_arguments)]
pub fn event_unit(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
    children: &[ChildUnit],
) -> EventEv {
    event_mixed(cx, mechs, ra, shot, es, view, children, None)
}

/// The proc event of a delayed child (06 E-6.24, §9.3; 08 §4.2: "a child instance at a later time forms its own
/// event"): `n` expected instances of the child attack `ra` (the [`child_instances`] count of the parent shot with
/// the T-41 fraction and the parent shot's weight applied by the caller) at the shot record `shot` (the parent's,
/// with `attack` and `hit` of the child), as floor(n) instances of weight 1 and one of weight frac(n), in (p, q)
/// order; their damage is the event's own (`direct`, `extra`). Lingering ticks (06 E-6.25) are such events, one per
/// tick time. Addition of T15b (R-T15a-12 (b): delayed children in the evaluators).
pub fn child_event(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
    n: f64,
) -> EventEv {
    event_mixed(cx, mechs, ra, shot, es, view, &[], Some(n))
}

/// [`event_unit`] (`own_n` = `None`) or [`child_event`] (`Some(n)`): the RAG branches mixed with ρ.
#[allow(clippy::too_many_arguments)]
fn event_mixed(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
    children: &[ChildUnit],
    own_n: Option<f64>,
) -> EventEv {
    let rho = es.point.rag.clamp(0.0, 1.0);
    if rho <= 0.0 {
        return event_branch(cx, mechs, ra, shot, es, view, 0.0, children, own_n);
    }
    if rho >= 1.0 {
        return event_branch(cx, mechs, ra, shot, es, view, 1.0, children, own_n);
    }
    let b0 = event_branch(cx, mechs, ra, shot, es, view, 0.0, children, own_n);
    let b1 = event_branch(cx, mechs, ra, shot, es, view, 1.0, children, own_n);
    let mut out = EventEv::default();
    out.scale_add(&b0, 1.0 - rho);
    out.scale_add(&b1, rho);
    for s in 0..N_ST {
        // Certain only when certain in every branch of positive weight (08 E-8.2).
        out.certain[s] = b0.certain[s].min(b1.certain[s]);
    }
    for (i0, i1) in b0.instances.iter().zip(&b1.instances) {
        out.instances.push(mix_summary(i0, i1, rho));
    }
    for (i0, i1) in b0.child_units.iter().zip(&b1.child_units) {
        out.child_units.push(mix_summary(i0, i1, rho));
    }
    // 08 E-8.15: the unit products formed inside each branch, then mixed (EC-08-61).
    out.units = mix_units([(1.0 - rho, &b0), (rho, &b1)].into_iter());
    out
}

/// One RAG branch of [`event_unit`].
#[allow(clippy::too_many_arguments)]
fn event_branch(
    cx: &EvalCtx,
    mechs: &[MechInst],
    ra: &ResolvedAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
    rag: f64,
    children: &[ChildUnit],
    own_n: Option<f64>,
) -> EventEv {
    let mut out = EventEv::default();
    let mut pass = SiblingPass::default();
    // The per-instance proc counts, for the within-event survival of E-8.11.
    let mut counts: SmallVec<[[ProcCount; N_ST]; 4]> = SmallVec::new();
    let mut dot_owner: SmallVec<[usize; 8]> = SmallVec::new();
    let f_a = ra.hit_fraction.clamp(0.0, 1.0) * shot.weight.max(0.0);
    // A delayed child's own event (`child_event`): n instances of weight 1 and frac(n), the T-41 fraction and the
    // parent's weight already in n.
    let own: SmallVec<[(InstanceKind, f64, bool); 4]> = match own_n {
        None => shot_instances(ra, shot)
            .into_iter()
            .map(|(k, w, r)| (k, w * f_a, r))
            .collect(),
        Some(n) => {
            let n = n.max(0.0);
            let radial = ra.roles.contains(wfd_model::AttackRoles::RADIAL);
            let kind = if radial {
                InstanceKind::Radial
            } else {
                InstanceKind::Direct
            };
            let whole = n.floor();
            (0..whole as u32)
                .map(|_| (kind, 1.0, radial))
                .chain((n - whole > 0.0).then_some((kind, n - whole, radial)))
                .collect()
        }
    };
    for (j, (kind, w, radial)) in (0u32..).zip(own) {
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
            None,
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
                None,
            );
        }
    }
    // 08 §4.2: the zero-delay children after every pellet of the shot.
    out.child = smallvec::smallvec![0.0; children.len()];
    for (k, ch) in children.iter().enumerate() {
        let n = ch.n.max(0.0) * shot.weight.max(0.0);
        let whole = n.floor();
        let frac = n - whole;
        let radial = ch.ra.roles.contains(wfd_model::AttackRoles::RADIAL);
        let kind = if radial {
            InstanceKind::Radial
        } else {
            InstanceKind::Direct
        };
        let cshot = ShotRec {
            attack: ch.ra.attack,
            pellets: 1.0,
            ..*shot
        };
        let ws_iter = (0..whole as u32)
            .map(|_| 1.0)
            .chain((frac > 0.0).then_some(frac));
        for (j, w) in (0u32..).zip(ws_iter) {
            let spec = InstanceSpec {
                kind,
                w,
                pellet: j,
                radial,
            };
            let ie = instance(
                &ch.cx,
                ch.mechs,
                ch.ra,
                &cshot,
                &spec,
                es,
                &pass.siblings(),
                view,
                rag,
            );
            absorb(
                &mut out,
                &ie,
                &spec,
                &mut pass,
                &mut counts,
                &mut dot_owner,
                false,
                Some(k),
            );
        }
    }
    out.pi = pass.pi();
    out.eta = pass.eta;
    out.certain = pass.certain;
    out.lif = out.pi[StatusType::LIF.index()];
    let (mut z_crit, mut z_big, mut z_t1, mut plain) = (1.0, 1.0, 1.0, 1.0);
    for i in &out.instances {
        z_crit *= 1.0 - i.w.min(1.0) * i.p_crit;
        z_big *= 1.0 - i.w.min(1.0) * i.p_big;
        z_t1 *= 1.0 - i.w.min(1.0) * i.p_tier1;
        plain *= 1.0 - i.w.min(1.0) * (1.0 - i.p_plain);
    }
    out.shot = ShotTriggers {
        crit: 1.0 - z_crit,
        big: 1.0 - z_big,
        tier1: 1.0 - z_t1,
        plain,
    };
    out.units = branch_units(&out);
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

/// The trigger-unit products of one RAG branch of an event (08 E-8.15; 04 §4.1, E-4.9): the shot unit over the
/// event's own instances other than Melee Duplicate copies (its pellets, merged tick or melee hit), each with its own
/// unit (the procs of its extra hits, units of their own, left out: `UnitTrig`); the input unit over every instance
/// (copies and zero-delay children included), an extra hit adding its proc (on_status(any)) and its plain factor
/// (on_plain_hit) but nothing to the crit-type products (its k is its parent's), and on_status(s) the event's π_{s,e}
/// (every instance of the event is in the input's unit). Headshot and weak-point hits count on direct instances only.
/// The kernel calls it inside each RAG branch; a caller that builds an [`EventEv`] by hand (tests) calls it too.
pub fn branch_units(ev: &EventEv) -> EventUnits {
    let mut shot = UnitZ::default();
    let mut input = UnitZ::default();
    let direct = |i: &InstanceSummary| i.kind != InstanceKind::Radial;
    for i in ev.instances.iter() {
        let u = &i.unit;
        let any = 1.0 - u.none;
        let (head, weak) = (u.head && direct(i), u.weak_point && direct(i));
        if i.kind != InstanceKind::Duplicate {
            shot.add(
                i.w, i.p_crit, i.p_tier1, i.p_big, &u.a, any, u.plain, head, weak,
            );
        }
        let xh = &u.xh[..usize::from(u.xh_n)];
        let xh_none: f64 = xh.iter().map(|x| 1.0 - x.p_proc).product();
        let xh_plain: f64 = xh.iter().map(|x| xh_plain_factor(i, x)).product();
        input.add(
            i.w,
            i.p_crit,
            i.p_tier1,
            i.p_big,
            &[0.0; N_ST],
            1.0 - u.none * xh_none,
            u.plain * xh_plain,
            head,
            weak,
        );
    }
    for i in ev.child_units.iter() {
        let u = &i.unit;
        let xh = &u.xh[..usize::from(u.xh_n)];
        let xh_none: f64 = xh.iter().map(|x| 1.0 - x.p_proc).product();
        let xh_plain: f64 = xh.iter().map(|x| xh_plain_factor(i, x)).product();
        input.add(
            i.w,
            i.p_crit,
            i.p_tier1,
            i.p_big,
            &[0.0; N_ST],
            1.0 - u.none * xh_none,
            u.plain * xh_plain,
            u.head && direct(i),
            u.weak_point && direct(i),
        );
    }
    for (z, p) in input.status.iter_mut().zip(ev.pi) {
        *z = (1.0 - p).clamp(0.0, 1.0);
    }
    EventUnits { shot, input }
}

/// The plain factor of an extra hit inside its parent's input unit (04 §4.1, E-4.9; 08 E-8.15 on_plain_hit): 1 for a
/// Xata's Whisper extra hit (no crit of its own, its Void proc does not count, 04 §5.12; open item 04 E-4.9 under
/// Secondary Encumber, docs/project/open-items.md §17), else P(no delivered proc) (its crit is its parent's, already
/// in the parent's factor).
fn xh_plain_factor(_i: &InstanceSummary, x: &XhUnit) -> f64 {
    if x.crit { 1.0 - x.p_proc } else { 1.0 }
}

/// `out[x] += w·P(k = x)` for x = 0 … 6 and `out[7] += w·P(k ≥ 7)` (08 §8.4 bins).
fn add_tiers(out: &mut [f64; wfd_model::N_TIER_BINS], t: &TierMarginal, w: f64) {
    let last = wfd_model::N_TIER_BINS - 1;
    for (i, p) in t.p.iter().enumerate() {
        if *p == 0.0 {
            continue;
        }
        let k = (t.base as usize + i).min(last);
        out[k] += w * p;
    }
}

/// Adds one instance of weight `spec.w` to the event and the forward pass.
#[allow(clippy::needless_range_loop)]
#[allow(clippy::too_many_arguments)]
fn absorb(
    out: &mut EventEv,
    ie: &InstanceEv,
    spec: &InstanceSpec,
    pass: &mut SiblingPass,
    counts: &mut SmallVec<[[ProcCount; N_ST]; 4]>,
    dot_owner: &mut SmallVec<[usize; 8]>,
    copy: bool,
    child: Option<usize>,
) {
    let w = spec.w;
    // 08 §8.4: the window crit-tier distribution over the crit-rolling instances (every instance the kernel rolls;
    // extra hits are derived hits inside `ie.extra`, never instances here).
    add_tiers(&mut out.tiers, &ie.tiers, w);
    out.tier_w += w;
    out.heat_xeta += w * ie.heat_xeta;
    if let Some(k) = child {
        // A zero-delay child's damage is its own unit's (08 E-8.14: D_per holds only a unit's own instances).
        if let Some(c) = out.child.get_mut(k) {
            *c += w * (ie.direct + ie.extra);
        }
        for (a, b) in out.child_per_type.iter_mut().zip(ie.per_type) {
            *a += w * b;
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
            let mut d = d.scaled(w);
            d.owner = u8::try_from(k + 1).unwrap_or(u8::MAX);
            out.dots.push(d);
            dot_owner.push(idx);
        }
        pass.add(w, &ie.presence, &ie.eta, &ie.certain);
        out.child_units.push(summary(spec, w, ie));
        return;
    }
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
    out.instances.push(summary(spec, w, ie));
}

/// The summary of one instance of weight `w`.
fn summary(spec: &InstanceSpec, w: f64, ie: &InstanceEv) -> InstanceSummary {
    InstanceSummary {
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
        p_tier1: ie.p_tier1,
        p_plain: ie.p_plain,
        p_none: ie.p_none,
        unit: ie.unit,
    }
}

/// The RAG mixture of two branches' summaries of one instance.
fn mix_summary(i0: &InstanceSummary, i1: &InstanceSummary, rho: f64) -> InstanceSummary {
    let mix = |a: f64, b: f64| (1.0 - rho) * a + rho * b;
    InstanceSummary {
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
        p_tier1: mix(i0.p_tier1, i1.p_tier1),
        p_plain: mix(i0.p_plain, i1.p_plain),
        p_none: mix(i0.p_none, i1.p_none),
        unit: UnitTrig::mix(&i0.unit, &i1.unit, rho),
    }
}

#[cfg(test)]
#[path = "kernel_tests.rs"]
pub(crate) mod tests;
