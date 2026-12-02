//! Mechanic kinds (domain-model.md §11.2; engine.md §2.1, frozen by T02a). Every kind implements the EV trait
//! [`MechanicEv`] and the MC trait [`MechanicMc`]; this module (T14) writes the implementations and the evaluators
//! (T15a-T15c, T16) only call them, through [`mechanic_impl`]. The state types the traits name belong to the
//! evaluators and are re-exported here: [`PointState`], [`EvAcc`], [`ProcMass`] (`ev`, T15a) and [`McState`],
//! [`McEvent`], [`McRng`], [`McSink`], [`MechanicId`] (`mc`, T16); the instance types ([`InstanceOutcome`],
//! [`DerivedHit`], [`ProcApply`]) are [`crate::instance`]'s. Every method gets the evaluation context
//! [`crate::EvalCtx`] (stage context, compiled scenario with the scaled enemy and the toggles, the attack's dynamic
//! terms) and the outcome of the instance it reacts to (contract review ENG-1). Owner: T14.
//!
//! # How the evaluators use a mechanic (the contract of T14, CONTRACTS.md "T14")
//!
//! 1. Build the attack's instances once per resolved attack with [`instances`] (magnitudes from the resolved attack,
//!    the effect key, the hashed ids of [`MechanicMc::mechanic_ids`], the position in the attack's `MechSet`, the
//!    `mech.<n>` slot, the earlier members of an exclusive group), in [`call_order`].
//! 2. MC, per instance (P4a): call [`MechanicMc::mc_before`] of every mechanic before the instance's damage (state the
//!    instance reads, e.g. a `counter_bonus` counter reset by a reload), then evaluate the instance's own rolls and
//!    damage, then call [`MechanicMc::mc_instance`] of every mechanic in order with the same [`McSink`]: the extra
//!    hits come out in `sink.hits` after their parent, the Melee Duplicate copy after them, the procs in `sink.procs`
//!    in emission order (applied in P4b after the instance's own). `sink.g_mult` (set by `random_multiplier`, which
//!    runs first) is applied by the mechanics themselves to what they derive from the instance's H_w or seed (extra
//!    hits, their procs, `proc_on_event` and `proc_after_ticks` procs): `sink.hits` and `sink.procs` are final, and the
//!    simulator multiplies `g_mult` into the instance's own weapon side and its own procs' seeds only. On a Melee
//!    Duplicate copy every kind draws with the `"dup/"` form of its ids ([`draw_id`]; 08 E-8.17), which
//!    [`MechanicMc::mechanic_ids`] lists after the plain ones for L0 to register.
//! 3. EV, per instance and branch: [`MechanicEv::ev_tier_factor`] gives the tier-dependent G factor g(k) of 02 E-2.19
//!    (Devouring Attrition), which the kernel folds into E[c·g(k)] for the direct damage, the DoT seeds and the
//!    crit-scaled derived hits; [`MechanicEv::ev_instance`] adds derived hits (`acc.hits`) and DoT registrations of the
//!    mechanic's procs (`acc.dots`); [`MechanicEv::ev_procs`] adds the mechanic's expected procs to the event's
//!    [`ProcMass`]. The kernel calls `ev_procs` once per RAG branch with `PointState.rag` set to that branch (0 or 1,
//!    02 E-2.13a) and with `InstanceOutcome.procs` of the same branch.

pub mod conditions;
pub mod convert_damage;
pub mod counter_bonus;
pub mod extra_hit;
pub mod flat_damage_on_proc;
pub mod gates;
pub mod proc_after_ticks;
pub mod proc_on_event;
pub mod random_multiplier;
pub mod repeat_hit;
pub mod spawn_attack;
pub mod stack_present_statuses;

#[cfg(test)]
mod vector_tests;

use smallvec::SmallVec;
use wfd_model::{
    Bundle, EffectKey, Mechanic, MechanicKind, N_ST, ProcOnEventParams, StatKey, StatusType, View,
};

pub use crate::ev::kernel::{EvAcc, PointState, ProcMass};
pub use crate::instance::{DerivedHit, InstanceOutcome, ProcApply};
pub use crate::mc::events::{Anchor, McEvent, McEventKind, McSink, Phase, SubKey};
pub use crate::mc::keys::MechanicId;
pub use crate::mc::rng::McRng;
pub use crate::mc::state::McState;

use crate::EvalCtx;
use crate::compile::CompiledScenario;
use crate::mc::keys::rng_mech;
use crate::resolve::{N_MECH, N_XH, ResolvedAttack};
use crate::stats::{EffectRef, MechSet, MechanicInst};
use crate::status::dot::{ProcSnapshot, is_damaging, mbd_base};
use crate::status::rules::{duration, k_dot, sd_eff, tick_count};

/// One mechanic of a build resolved for one attack: the kind with its typed parameters and its magnitude (the
/// aggregated `xh.<k>` or `mech.<n>` slot, or the effect value for kinds without a slot).
#[derive(Debug, Clone, PartialEq)]
pub struct MechInst {
    /// The mechanic and its parameters.
    pub mechanic: Mechanic,
    /// The magnitude (chance, p_xh, bonus per count …; domain-model.md §11.2). For `extra_hit` it is p_xh of the
    /// resolved attack (`ResolvedAttack.xh[k].p`, the melee factor applied); for `convert_damage` the fraction.
    pub magnitude: f64,
    /// The effect it came from.
    pub source: EffectRef,
    /// The effect's key (derived MC ids `"eff/<effect key>"`, 08 E-8.16).
    pub key: EffectKey,
    /// The hashed MC ids of [`MechanicMc::mechanic_ids`] for this instance, in the same order (FNV-1a of each
    /// string, 08 E-8.16), so `mc_instance` draws without hashing. Filled where the instance is built, from the
    /// strings L0 registered in `CompiledScenario.mech_ids`. Addition to engine.md §2.1 (CONTRACTS.md T02a).
    pub ids: SmallVec<[MechanicId; 2]>,
    /// Its position in the attack's `MechSet` (`SourceKind::ExtraHit(index)`, `SourceKind::FlatOnProc(index)`).
    /// Addition of T14.
    pub index: u16,
    /// n of its `mech.<n>` magnitude slot (`McState.counters[n]`, `PointState.counters[n]`, `McState.mech[n]`,
    /// `StateVar::Counter`); `None` for `extra_hit` (an `xh.<k>` slot) and `convert_damage`. Addition of T14.
    pub mech_slot: Option<u8>,
    /// For `extra_hit`: k of its `xh.<k>` slot. Addition of T14.
    pub xh_slot: Option<u8>,
    /// For a `proc_on_event` member of an exclusive group (F:addmul §8, 02 E-2.16: at most one proc per instance among
    /// the members, `P = 1 − Π(1 − p_i)`): the members before it in [`call_order`], with their magnitudes. Addition of
    /// T14.
    pub group: SmallVec<[GroupMember; 1]>,
    /// The pick's rank r and the item's maximum rank R (`MechanicInst.rank`, filled at L1): `counter_bonus` reads
    /// `max_rank` and `reset_after_rank` at it (09 E-9.13, X-RANK). `None` = the maximum rank. Addition of T16
    /// (request R-T14-2, CONTRACTS.md "Rulings on T14 and T13b").
    pub rank: Option<(u8, u8)>,
}

/// An earlier member of an exclusive group ([`MechInst::group`]).
#[derive(Debug, Clone, PartialEq)]
pub struct GroupMember {
    /// Its parameters.
    pub params: ProcOnEventParams,
    /// Its chance.
    pub magnitude: f64,
}

/// Per-`mech.<n>` scratch state of a mechanic in one MC run (`McState.mech`): the reset-event count of
/// `counter_bonus` (Secondary Enervate's b of 04 E-4.21), the hit unit counted last and whether it saw a big crit,
/// and the proc event in which a `limit = per_event` mechanic last succeeded (02 E-2.17). Addition of T14.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MechScratch {
    /// Reset events since the last reset (04 E-4.21 b).
    pub resets: u32,
    /// The hit unit counted last: (attack, shot index, unit discriminator).
    pub unit: Option<(u16, u32, u16)>,
    /// The unit `unit` already counted a reset event (big crits within one unit count once, 04 E-4.21).
    pub unit_reset: bool,
    /// The `seq` of the proc event in which a `per_event` mechanic succeeded.
    pub event: Option<u64>,
    /// Hit units counted but not yet committed to the counter (04 E-4.21: h changes after its unit).
    pub pending: u32,
    /// The melee instance kind of the last melee record a hit counter saw (`reset_on = heavy | other_input` of a hit
    /// counter, `counter_bonus::input_reset`).
    pub last_kind: Option<crate::schedule::MeleeKind>,
}

/// The EV side of a mechanic kind (engine.md §2.1).
pub trait MechanicEv {
    /// Expected contribution of the mechanic to one instance at one state on `view` (E-8.9 terms, proc masses,
    /// extra damage): `out` is the instance's expected outcome (tier distribution with the conditional crit factors,
    /// expected procs, weapon side at crit factor 1). Derived instances go to `acc.hits` on the weapon side (the
    /// kernel applies the enemy side jointly with the parent's state, 08 E-8.9 step 1); DoT procs to `acc.dots`.
    #[allow(clippy::too_many_arguments)]
    fn ev_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        view: View,
        acc: &mut EvAcc,
    );
    /// Expected proc events the mechanic adds for the instance `out` of one proc event e (feeds h_{s,e}, m_{s,e};
    /// 08 E-8.2), added into `procs`.
    fn ev_procs(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    );
    /// The expected G factor g(k) the mechanic applies to an instance of tier `k` (02 E-2.19: Devouring Attrition's
    /// `1 + p·(factor − 1)` on its tiers); the kernel forms `E[c·g(k)] = Σ_k P(k)·c_k·Π g(k)` for the instance's
    /// direct damage, its DoT seeds and its crit-scaled derived hits, never `E[c]·E[g]` (TV-02-19). 1 for every kind
    /// without one. Addition of T14 (a provided method: nothing that implements the trait changes).
    fn ev_tier_factor(&self, cx: &EvalCtx, inst: &MechInst, ra: &ResolvedAttack, k: u32) -> f64 {
        let _ = (cx, inst, ra, k);
        1.0
    }
}

/// The MC side of a mechanic kind (engine.md §2.1).
pub trait MechanicMc {
    /// Live effect on one instance (P4a of its shot, 03 §7.1; 08 E-8.18): draws through `rng` with the mechanic's
    /// ids at the instance's anchor and may push derived events, derived instances (`sink.hits`), procs for P4b
    /// (`sink.procs`) and a factor on the instance's G (`sink.g_mult`). `out` is the instance's outcome after its own
    /// draws of 02 4.8 (rolled tier and c_k, delivered procs, weapon side at crit factor 1).
    ///
    /// The simulator calls every mechanic of the instance once per instance, never once per view (08 E-8.18: "every
    /// damage instance is evaluated once per view of the pass" applies to the derived hits, which the simulator
    /// evaluates per view), so the per-(anchor, mechanic) ordinals of E-8.16 advance once; on an enemy with
    /// overguard each of the two view timelines of pass V (08 §4.5) calls it with its own [`McState`] and draw
    /// source, which see the same keyed draws.
    #[allow(clippy::too_many_arguments)]
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &mut McState,
        ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    );
    /// The MC mechanic id **strings** the instance draws with (08 E-8.16: fixed ids, or derived ids such as
    /// `"eff/<effect key>"`, `"xh/<source>/<name>"`). L0 registers each in `CompiledScenario.mech_ids`
    /// ([`crate::mc::MechIdTable::insert`]), which hashes it and fails with `EngineError::MechanicIdCollision` when
    /// two distinct strings share a hash (engine.md §8.2, E-8.17): the check needs the strings, not the hashes.
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]>;
    /// State the instance itself reads, updated before its damage (P4a, before the instance's own rolls): a
    /// `counter_bonus` counter reset by a reload or set from the schedule record (Melee Animosity's n_anim, Power
    /// Throw's n_thr). No-op for every other kind. Addition of T14 (a provided method).
    fn mc_before(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &mut McState,
        shot: &crate::schedule::ShotRec,
    ) {
        let _ = (cx, inst, ra, st, shot);
    }
}

/// A mechanic kind: both evaluator sides, shareable across MC threads.
pub trait MechanicImpl: MechanicEv + MechanicMc + Sync {}

/// The implementation of a mechanic's kind (one static unit value per kind of domain-model.md §11.2).
pub fn mechanic_impl(kind: &Mechanic) -> &'static dyn MechanicImpl {
    match kind.kind() {
        MechanicKind::ExtraHit => &extra_hit::ExtraHit,
        MechanicKind::ProcOnEvent => &proc_on_event::ProcOnEvent,
        MechanicKind::ConvertDamage => &convert_damage::ConvertDamage,
        MechanicKind::RepeatHit => &repeat_hit::RepeatHit,
        MechanicKind::FlatDamageOnProc => &flat_damage_on_proc::FlatDamageOnProc,
        MechanicKind::ProcAfterTicks => &proc_after_ticks::ProcAfterTicks,
        MechanicKind::CounterBonus => &counter_bonus::CounterBonus,
        MechanicKind::RandomMultiplier => &random_multiplier::RandomMultiplier,
        MechanicKind::SpawnAttack => &spawn_attack::SpawnAttack,
        MechanicKind::StackPresentStatuses => &stack_present_statuses::StackPresentStatuses,
    }
}

/// The order in which the evaluators call the mechanics of one instance (02 4.8 and 03 §7.1): the G factor first
/// (order-free), the extra hits, the Melee Duplicate copy right after them (04 E-4.15), the proc triggers in the
/// order of 02 4.8 (Impact-triggered E-2.15, crit-triggered E-2.16, Encumber E-2.17, the other on-proc triggers
/// E-2.17a, Primary Debilitate E-2.17b), then the mechanics that read the delivered procs (flat damage on proc,
/// Melee Afflictions), the counters and the spawned attacks. Stable within one value.
pub fn call_order(m: &Mechanic) -> u8 {
    match m {
        Mechanic::RandomMultiplier(_) => 0,
        Mechanic::ConvertDamage(_) => 1,
        Mechanic::ExtraHit(_) => 2,
        Mechanic::RepeatHit(_) => 3,
        // 02 §4.8 steps 8-9 and 4 (R-T16-2, T15b): a hit's forced, random-type and chance procs (E-2.20) before the
        // Impact-triggered procs (E-2.15), then Hunter Munitions (E-2.16), then Encumber (E-2.17), then the
        // proc-triggered additions (E-2.17a, E-2.17b).
        Mechanic::ProcOnEvent(p) => match (p.on, p.on_status) {
            (wfd_model::ProcEvent::Hit, _) => 4,
            (wfd_model::ProcEvent::Proc, Some(StatusType::IMP)) => 5,
            (wfd_model::ProcEvent::CritInstance | wfd_model::ProcEvent::Tier1Crit, _) => 6,
            (wfd_model::ProcEvent::Proc, None) => 7,
            _ => 8,
        },
        Mechanic::ProcAfterTicks(_) => 9,
        Mechanic::FlatDamageOnProc(_) => 10,
        Mechanic::StackPresentStatuses(_) => 11,
        Mechanic::CounterBonus(_) => 12,
        Mechanic::SpawnAttack(_) => 13,
    }
}

/// The key of the effect `e` (`<unique name>#<effect id>`; a pseudo source without an item, such as a weapon passive,
/// by the weapon's unique name), the `<source>` of the derived MC ids (08 E-8.16). L0 (`compile/sources.rs` step 6)
/// and [`instances`] use this one function, so the strings they hash agree.
pub fn effect_key(b: &Bundle, cs: &CompiledScenario, e: EffectRef) -> EffectKey {
    if let Some(item) = b.items.get(e.item.idx())
        && let Some(eff) = item.effects.get(usize::from(e.effect))
    {
        return EffectKey::of(
            &item.unique_name,
            &crate::compile::lower::effect_id(eff, usize::from(e.effect)),
        );
    }
    EffectKey::of(
        &cs.weapon.weapon.unique_name,
        &format!("source{}#e{}", e.item.0, e.effect),
    )
}

/// A [`MechInst`] with the given mechanic, magnitude and key and no slot, group or ids: the form L0 asks for the id
/// strings ([`MechanicMc::mechanic_ids`] reads the mechanic and the key only) and the tests build instances from.
pub fn bare_inst(
    mechanic: Mechanic,
    magnitude: f64,
    source: EffectRef,
    key: EffectKey,
) -> MechInst {
    MechInst {
        mechanic,
        magnitude,
        source,
        key,
        ids: SmallVec::new(),
        index: 0,
        mech_slot: None,
        xh_slot: None,
        group: SmallVec::new(),
        rank: None,
    }
}

/// Fills `inst.ids` from its id strings: the hash L0 registered in `cs.mech_ids`, else the FNV-1a of the string (the
/// same value; L0 registration only adds the collision check).
pub fn fill_ids(cs: &CompiledScenario, inst: &mut MechInst) {
    let names = mechanic_impl(&inst.mechanic).mechanic_ids(inst);
    inst.ids = names
        .iter()
        .map(|s| cs.mech_ids.get(s).unwrap_or(MechanicId(rng_mech(s))))
        .collect();
}

/// The mechanics of one resolved attack as the evaluators call them (engine.md §2.1; T14): one [`MechInst`] per
/// `MechanicInst` of the attack's `MechSet` with its magnitude (`xh.<k>` → `ra.xh[k].p`, `mech.<n>` →
/// `ra.mech.mag[n]`, `convert_damage` → its fraction), effect key, ids, `MechSet` position, slot and exclusive-group
/// predecessors, sorted by [`call_order`] (stable).
pub fn instances(
    b: &Bundle,
    cs: &CompiledScenario,
    set: &MechSet,
    ra: &ResolvedAttack,
) -> SmallVec<[MechInst; 4]> {
    let xh0 = StatKey::Xh(wfd_model::XhSlot::new(0).expect("xh slot 0")).index();
    let mech0 = StatKey::Mech(wfd_model::MechSlot::new(0).expect("mech slot 0")).index();
    let mut out: SmallVec<[MechInst; 4]> = SmallVec::new();
    for (index, m) in set.insts.iter().enumerate() {
        out.push(from_compiled(b, cs, m, ra, index, xh0, mech0));
    }
    out.sort_by_key(|i| call_order(&i.mechanic));
    // Exclusive groups: the members before each one, in call order.
    for i in 0..out.len() {
        let Mechanic::ProcOnEvent(p) = &out[i].mechanic else {
            continue;
        };
        let Some(g) = p.exclusive_group.clone() else {
            continue;
        };
        let before: SmallVec<[GroupMember; 1]> = out[..i]
            .iter()
            .filter_map(|o| match &o.mechanic {
                Mechanic::ProcOnEvent(q) if q.exclusive_group.as_deref() == Some(&*g) => {
                    Some(GroupMember {
                        params: q.clone(),
                        magnitude: o.magnitude,
                    })
                }
                _ => None,
            })
            .collect();
        out[i].group = before;
    }
    out
}

fn from_compiled(
    b: &Bundle,
    cs: &CompiledScenario,
    m: &MechanicInst,
    ra: &ResolvedAttack,
    index: usize,
    xh0: usize,
    mech0: usize,
) -> MechInst {
    let slot = m.slot.map(usize::from);
    let xh_slot = slot
        .and_then(|s| s.checked_sub(xh0))
        .filter(|k| *k < N_XH && matches!(m.mechanic, Mechanic::ExtraHit(_)));
    let mech_slot = slot
        .and_then(|s| s.checked_sub(mech0))
        .filter(|n| *n < N_MECH && !matches!(m.mechanic, Mechanic::ExtraHit(_)));
    let magnitude = match (&m.mechanic, xh_slot, mech_slot) {
        (Mechanic::ConvertDamage(c), _, _) => c.fraction,
        (_, Some(k), _) => ra.xh[k].p,
        (_, _, Some(n)) => ra.mech.mag[n],
        _ => 0.0,
    };
    let mut inst = MechInst {
        mechanic: m.mechanic.clone(),
        magnitude,
        source: m.source,
        key: effect_key(b, cs, m.source),
        ids: SmallVec::new(),
        index: u16::try_from(index).unwrap_or(u16::MAX),
        mech_slot: mech_slot.and_then(|n| u8::try_from(n).ok()),
        xh_slot: xh_slot.and_then(|k| u8::try_from(k).ok()),
        group: SmallVec::new(),
        rank: m.rank,
    };
    fill_ids(cs, &mut inst);
    inst
}

// ---------------------------------------------------------------------------------------------------------------
// Shared helpers of the kinds

/// The draw of a Bernoulli(p) of 08 E-8.17 (success iff u < p). No draw is made when p ≤ 0 (never) or p ≥ 1 (always):
/// a certain outcome needs no random number (02 E-2.17a "no random draw").
pub(crate) fn bernoulli(rng: &mut McRng, id: MechanicId, p: f64) -> bool {
    if p <= 0.0 {
        return false;
    }
    if p >= 1.0 {
        return true;
    }
    rng.next_u(id) < p
}

/// floor + Bernoulli(frac) of 08 E-8.17 (proc counts, 02 E-2.12): n + [u < f]; no draw when f = 0.
pub(crate) fn floor_bernoulli(rng: &mut McRng, id: MechanicId, x: f64) -> u32 {
    if x <= 0.0 || !x.is_finite() {
        return 0;
    }
    let n = x.floor();
    let f = x - n;
    let extra = f > 0.0 && rng.next_u(id) < f;
    n as u32 + u32::from(extra)
}

/// The uniform choice over a list of `len` entries of 08 E-8.17: index floor(u·L).
pub(crate) fn uniform_index(rng: &mut McRng, id: MechanicId, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let u = rng.next_u(id);
    ((u * len as f64).floor() as usize).min(len - 1)
}

/// The id `inst.ids[i]`, or the hash of `name` when the instance was built without ids.
pub(crate) fn id_at(inst: &MechInst, i: usize, name: &str) -> MechanicId {
    inst.ids
        .get(i)
        .copied()
        .unwrap_or_else(|| MechanicId(rng_mech(name)))
}

/// The `"dup/"` form of a draw id (08 E-8.17: "the derived prefixes \"xh/\", \"dup/\", \"xd/\" repeat the ids of their
/// instance"; E-8.16 "Melee Duplicate: \"dup/<name>\"").
pub(crate) fn dup_name(name: &str) -> String {
    format!("dup/{name}")
}

/// The id strings of a kind that draws per instance ([`MechanicMc::mechanic_ids`]): its plain ids, then their
/// `"dup/"` forms in the same order, which it draws with on a Melee Duplicate copy ([`draw_id`]). L0 registers both
/// halves (the collision check of 08 E-8.17 covers the copy's ids).
pub(crate) fn with_dup(plain: SmallVec<[Box<str>; 2]>) -> SmallVec<[Box<str>; 2]> {
    let dup: SmallVec<[Box<str>; 2]> = plain.iter().map(|n| dup_name(n).into()).collect();
    let mut v = plain;
    v.extend(dup);
    v
}

/// The id of draw `i` (plain name `name`) of a kind whose ids come from [`with_dup`], on the instance `out`: the plain
/// id `inst.ids[i]`, or on a Melee Duplicate copy (`InstanceKind::Duplicate`, processed as the next instance of its
/// shot at the parent's anchor, 08 E-8.18) the `"dup/"` form `inst.ids[n + i]` of the second half, so the copy's draws
/// never share ordinals with its parent's (08 E-8.16, E-8.17). Without ids (a bare instance) the hash of the name.
pub(crate) fn draw_id(inst: &MechInst, out: &InstanceOutcome, i: usize, name: &str) -> MechanicId {
    if out.inst.kind != crate::instance::InstanceKind::Duplicate {
        return id_at(inst, i, name);
    }
    let n = inst.ids.len() / 2;
    if inst.ids.len().is_multiple_of(2) && i < n {
        inst.ids[n + i]
    } else {
        MechanicId(rng_mech(&dup_name(name)))
    }
}

/// The instance kinds whose hits trigger extra hits, Melee Duplicate and the hit counters: direct and radial
/// instances, lingering child ticks (the hits of proc-made attacks, 04 §6.2) and Melee Duplicate copies; never extra
/// hits or DoT ticks (00 E-14).
pub(crate) fn is_weapon_hit(kind: crate::instance::InstanceKind) -> bool {
    use crate::instance::InstanceKind as K;
    matches!(
        kind,
        K::Direct | K::Radial | K::LingeringTick | K::Duplicate
    )
}

/// MC: the procs of `s` the instance carries (`ProcOutcome::Rolled`), plus the procs the earlier mechanics of the
/// instance emitted at its anchor (02 E-2.17a: "any source of E-2.12 to E-2.17").
pub(crate) fn carried(out: &InstanceOutcome, sink: &McSink, s: StatusType) -> u32 {
    let own = match out.procs {
        crate::instance::ProcOutcome::Rolled(p) => u32::from(p[s.index()]),
        crate::instance::ProcOutcome::Expected(_) => 0,
    };
    let more: u32 = sink
        .procs
        .iter()
        .filter(|p| p.status == s && p.anchor == out.inst.anchor)
        .map(|p| u32::from(p.stacks))
        .sum();
    own + more
}

/// MC: whether a proc of `s` the instance carries is delivered against σ_S (immune types are already dropped; an IMP
/// on a ragdolled target is not delivered, 02 E-2.13).
pub(crate) fn deliverable(cx: &EvalCtx, st: &McState, s: StatusType) -> bool {
    !cx.cs.enemy.immune.has(s) && !(s == StatusType::IMP && st.ragdoll_until.is_some())
}

/// The proc-level terms of a proc a mechanic creates ([`snapshot_for`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NewProc {
    /// The seed S_p: `out.seed·c` for an ordinary proc of the instance (× `McSink.g_mult` in MC, the instance's G);
    /// an extra hit's XH (00 E-14); a template's damage per hit.
    pub seed: f64,
    /// The crit factor the proc carries (c_k in MC, the conditional E[c] in EV), for MBD_p of 04 E-4.20.
    pub c: f64,
    /// The proc takes the "+1" (03 E-3.5): false for an extra hit's forced proc (00 E-14).
    pub plus_one: bool,
    /// An extra hit's `status_duration_add` (added to SD_p).
    pub dur_add: f64,
    /// The proc time t_p (s): the time of the instance (MC `McEvent.t`, EV `PointState.t`; 08 §4.1 Instance time τ),
    /// not its shot's hit time (a delayed child instance lands later).
    pub t: f64,
    /// N_s from the proc's own duration (a spawned template's `proc_duration`, the D0 override of EC-03-55); `None`:
    /// from SD_p (CD-06).
    pub ticks: Option<u32>,
    /// MBD_p when the instance's weapon terms do not give it (a spawned template's proc: its damage per hit); `None`:
    /// `mbd_base(ra)·c·Part` (04 E-4.20).
    pub mbd: Option<f64>,
}

impl NewProc {
    /// An ordinary proc of the instance with seed `seed` and crit factor `c` at time `t` (the "+1" taken).
    pub(crate) fn ordinary(seed: f64, c: f64, t: f64) -> Self {
        NewProc {
            seed,
            c,
            plus_one: true,
            dur_add: 0.0,
            t,
            ticks: None,
            mbd: None,
        }
    }

    /// The forced proc of an extra hit (seed XH, no "+1", 00 E-14; 03 §9.8) of a parent with crit factor `c`.
    pub(crate) fn extra_hit(seed: f64, c: f64, dur_add: f64, t: f64) -> Self {
        NewProc {
            seed,
            c,
            plus_one: false,
            dur_add,
            t,
            ticks: None,
            mbd: None,
        }
    }
}

/// E-13's snapshot of a proc of `s` that a mechanic creates from the instance `out` of `ra` (`p`: seed, crit factor,
/// "+1", time): E^dot_s of the attack, F_tick = F, A_sd, A_sd,s, V_sd of the instance, M_OG of the attack, N_s from
/// SD_p (+ `dur_add`) or `p.ticks`, MBD_p = `mbd_base(ra)·c·Part` (04 E-4.20) or `p.mbd`.
pub(crate) fn snapshot_for(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    s: StatusType,
    p: NewProc,
) -> ProcSnapshot {
    let i = s.index();
    let k = k_dot(&cx.stage, s);
    let elem_dot = match s {
        StatusType::HEA | StatusType::ELE | StatusType::TOX | StatusType::GAS if k > 0.0 => {
            ra.status.dot_k[i] / k - 1.0
        }
        _ => 0.0,
    };
    ProcSnapshot {
        seed: p.seed,
        elem_dot,
        f_tick: ra.faction,
        a_sd: ra.status.a_sd,
        a_sd_type: ra.status.a_sd_type[i],
        v_sd: out.v_sd,
        m_og: ra.m_og,
        t_proc: p.t,
        ticks: p
            .ticks
            .unwrap_or_else(|| tick_count(sd_eff(ra.status.sd, ra.status.sd_type[i]) + p.dur_add)),
        mbd: p
            .mbd
            .unwrap_or_else(|| mbd_base(ra) * p.c * out.part.factor),
        plus_one: p.plus_one,
    }
}

/// A [`ProcApply`] of `stacks` stacks of `s` from the instance `out` with the snapshot `snap` (damaging statuses
/// only), its duration D_s of 03 E-3.1 from the attack's SD and SD_s (+ `dur_add`; LIF and KND their own).
pub(crate) fn proc_apply(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    s: StatusType,
    stacks: u8,
    snap: Option<ProcSnapshot>,
    dur_add: f64,
) -> ProcApply {
    let i = s.index();
    let d = match s {
        StatusType::LIF => crate::status::rules::lifted_duration(out.inst.shot.melee.map(|m| m.m)),
        _ => duration(
            &cx.stage,
            s,
            sd_eff(ra.status.sd, ra.status.sd_type[i]) + dur_add,
        ),
    };
    ProcApply {
        status: s,
        anchor: out.inst.anchor,
        source: out.inst.attack,
        stacks,
        duration: d,
        snap: if is_damaging(s) { snap } else { None },
    }
}

/// Adds `x` expected procs of `s` with the presence `h` (P(≥ 1)) to the proc mass: m_s += x, h_s ← 1 − (1 − h_s)(1 − h)
/// (independent of the procs already counted).
pub(crate) fn add_mass(procs: &mut ProcMass, s: StatusType, x: f64, h: f64) {
    let i = s.index();
    procs.mass[i] += x;
    procs.presence[i] = 1.0 - (1.0 - procs.presence[i]) * (1.0 - h.clamp(0.0, 1.0));
}

/// The expected procs of the instance (`ProcOutcome::Expected` mass), or the rolled counts in MC.
pub(crate) fn expected_procs(out: &InstanceOutcome) -> ([f64; N_ST], [f64; N_ST]) {
    match out.procs {
        crate::instance::ProcOutcome::Expected(m) => (m.mass, m.presence),
        crate::instance::ProcOutcome::Rolled(p) => {
            let mut mass = [0.0; N_ST];
            let mut pres = [0.0; N_ST];
            for i in 0..N_ST {
                mass[i] = f64::from(p[i]);
                pres[i] = f64::from(u8::from(p[i] > 0));
            }
            (mass, pres)
        }
    }
}

/// Γ(z) = E[z^N] of the rolled proc count N = n + Bernoulli(f), n = floor(SC_r), f = frac(SC_r) (02 E-2.12).
pub(crate) fn gamma(sc: f64, z: f64) -> f64 {
    let sc = sc.max(0.0);
    let n = sc.floor();
    let f = sc - n;
    let zn = z.max(0.0).powi(n as i32);
    (1.0 - f) * zn + f * zn * z.max(0.0)
}

/// EV: P(n_s ≥ k) at the point, from the certain and external stacks and the Poisson law of the random own procs
/// alive (`PointState.mu`; 08 E-8.3's exact shape is the kernel's: the mechanics use the Poisson tail of μ_s).
pub(crate) fn p_at_least(st: &PointState, s: StatusType, k: u8) -> f64 {
    let i = s.index();
    let c0 = u32::from(st.certain[i]) + u32::from(st.n_ext[i]);
    let k = u32::from(k);
    if c0 >= k {
        return 1.0;
    }
    let need = k - c0;
    let mu = st.mu[i].max(0.0);
    let mut term = (-mu).exp();
    let mut below = 0.0;
    for n in 0..need {
        below += term;
        term *= mu / f64::from(n + 1);
    }
    (1.0 - below).clamp(0.0, 1.0)
}

/// EV: P(s present) at the point (03 E-3.12): 1 with certain or external stacks, else `1 − Z_s`.
pub(crate) fn p_present(st: &PointState, s: StatusType) -> f64 {
    let i = s.index();
    if st.certain[i] > 0 || st.n_ext[i] > 0 {
        1.0
    } else {
        (1.0 - st.z[i]).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_model::{ProcAfterTicksParams, StatusSet, TickAdds};

    #[test]
    fn dispatch_covers_a_kind_without_panicking() {
        // `mechanic_impl` is an exhaustive match over `MechanicKind`; a new kind fails to compile here first.
        let m = Mechanic::ProcAfterTicks(ProcAfterTicksParams {
            combined: StatusSet::GAS,
            stacks_at_least: 10,
            adds: TickAdds::default(),
        });
        let _implementation: &'static dyn MechanicImpl = mechanic_impl(&m);
    }

    #[test]
    fn gamma_is_the_generating_function_of_e_2_12() {
        // Γ(z) = (1 − f)·z^n + f·z^(n+1); Γ(1) = 1, Γ(0) = P(N = 0).
        assert!((gamma(0.26, 1.0) - 1.0).abs() < 1e-15);
        assert!((gamma(0.26, 0.0) - 0.74).abs() < 1e-15);
        assert!((gamma(1.5, 0.5) - (0.5 * 0.5 + 0.5 * 0.25)).abs() < 1e-15);
    }
}
