//! Live resolution of an attack in the Monte Carlo run (engine.md §4: "dynamic terms stay the evaluators'"; 08 E-8.18
//! P4a, 04 E-4.8, 01 E-1.14). L3 resolves an attack's static stat vector; the dynamic terms of the compiled build
//! (`Coeff` on condition stacks, switches, target predicates, the shot marks, the combo and sniper multipliers, the
//! counters …, domain-model.md §12.2) and the combining element entries gated by a condition (`ElemOutcome.gated`,
//! 01 E-1.14) take their **live** values here, instance by instance:
//!
//! - every dynamic term is evaluated at the state the instance sees (CD-04: σ_S before the shot's procs; the shot's
//!   marks; the condition states of 04 E-4.8 and the on/off switches of 08 E-8.18), `coef·Π var`, and added to its
//!   slot's sum before the aggregate (`StatVec::to_f64` doc); a term on a `max` row (`cc_set`, `sc_set`) is a gated
//!   override `max(row, coef)` while every gate is on (`Coeff` doc, `resolve::point::fold_gates`);
//! - the gated combining element entries are recombined from the live condition states with
//!   [`ElemOutcome::recombine`] (an active entry at its stack count or 1), never through `GateAssign::Fixed`, which
//!   expresses only the first four gates (CONTRACTS.md "Rulings on T14 and T13b", ruling 4; E-1.14 "no averaging");
//! - the attack is then resolved by L3 on that build point with no dynamic term left (`Engine::resolve_point` with an
//!   empty `coeffs` list, so no gate is split or folded), and the result is cached by the live deltas, so an attack
//!   whose terms do not change between instances is resolved once per worker.
//!
//! Terms whose variable is the instance's own outcome (`StateVar::Outcome`, a hit-outcome gate of domain-model.md
//! §11.1) are evaluated after the instance's rolls and resolve the instance's damage again ([`LiveAttack::resolve`]
//! with `outcome`). Owner: T16.

use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::rc::Rc;

use smallvec::SmallVec;
use wfd_model::{Aggregate, AttackIdx, Bundle, CritOutcome, ProcOutcome as OutcomeFilter, StatKey};

use crate::StageCtx;
use crate::compile::conditions::CondKind;
use crate::compile::{CompiledBuild, CompiledScenario};
use crate::elements::{ElemOutcome, GatedElem};
use crate::ev::BuildPoint;
use crate::mc::rng::KeyHasher;
use crate::mc::state::McState;
use crate::mechanics::{self, MechInst};
use crate::resolve::scalar::{ScalarY, base_scalar_resolved};
use crate::resolve::{BaseVector, GateAssign, ResolvedAttack, point::a_buckets};
use crate::schedule::{ShotFlags, ShotRec};
use crate::state::StateVar;
use crate::stats::{Coeff, MechSet, StatVec, slot_aggregate, to_fixed};

/// One resolution of an attack with everything the simulator derives from it once (engine.md §8.1).
#[derive(Debug, Clone)]
pub struct Res {
    /// The resolved attack (L3).
    pub ra: ResolvedAttack,
    /// E-11 as an affine function of C (`ScalarY`): the instance's Y from the live CO count.
    pub y: ScalarY,
    /// The attack's mechanics in call order with their magnitudes from this resolution (`mechanics::instances`).
    pub mechs: SmallVec<[MechInst; 4]>,
    /// A crit-chance set-override is active (02 E-2.4: `cc_set` > 0 replaces every term, Puncture included).
    pub cc_set: bool,
    /// The status-chance set-override, when active (02 E-2.11; `status::rules::live_sc`).
    pub sc_set: Option<f64>,
}

impl Res {
    /// The derived parts of a resolution.
    pub fn of(
        b: &Bundle,
        cs: &CompiledScenario,
        ctx: &StageCtx,
        ra: ResolvedAttack,
        mech: &MechSet,
        sv: Option<&StatVec>,
    ) -> Res {
        let base = BaseVector {
            b: ra.base,
            total: ra.base_total,
            b_ref: ra.base_ref,
            x: [0.0; wfd_model::N_DT],
        };
        let y = base_scalar_resolved(ctx, &base, a_buckets(&ra), ra.g_f, &ra.co);
        let raw = |k: StatKey| sv.map_or(0, |v| v.raw(k));
        let sc_set = raw(StatKey::ScSet);
        Res {
            mechs: mechanics::instances(b, cs, mech, &ra),
            y,
            cc_set: raw(StatKey::CcSet) > 0,
            sc_set: (sc_set > 0).then(|| crate::stats::fixed_to_f64(sc_set)),
            ra,
        }
    }
}

/// The values of the state variables one instance sees (domain-model.md §12.2), as the simulator knows them.
#[derive(Debug, Clone, Copy)]
pub struct VarCtx<'a> {
    /// σ_S: the run state before the shot's procs (CD-04).
    pub st: &'a McState,
    /// The instance's schedule record.
    pub shot: &'a ShotRec,
    /// Grid time of the instance.
    pub t_us: i64,
    /// Pellet index j of the instance within its shot (`StateVar::ExtraPellet`: j ≥ 1).
    pub pellet: u16,
    /// Bit of the instance's kind in `StateVar::HitKinds` (direct 1, radial 2, DoT tick 4, extra hit 8).
    pub kind_bit: u8,
    /// HP/HP_max of the layered pass; `None` in the views (health thresholds: 08 §4.5 table).
    pub hp_frac: Option<f64>,
    /// M of the live combo count (07 §6; `StateVar::ComboTier`).
    pub combo_m: f64,
    /// M_snp of the shot (06 E-6.16; `StateVar::SniperCombo`).
    pub sniper_m: f64,
    /// (Mag − left)/Mag of the latest reload of the shot's attack (06 ReloadRec, `Per::ReloadedFraction`).
    pub reloaded_fraction: f64,
    /// The view-pass value of a health-threshold predicate (08 §4.5: `simulated` 0, `all_max` 1).
    pub health_view_value: f64,
    /// The instance's own rolled outcome (tier k, at least one delivered proc), after its rolls; `None` before them.
    pub outcome: Option<(u32, bool)>,
    /// The layer the instance is applied to (`StateVar::Layers`, `Scope.layers`): health for the rolls and the
    /// health, armor and layered-health damage; the simulator resolves an attack with layer-scoped terms again for the
    /// shield and overguard damage (`LiveAttack::reads_layers`).
    pub layer: wfd_model::Layer,
}

/// An attack of the evaluation unit with its static parts and its dynamic terms (shared by every worker).
#[derive(Debug, Clone)]
pub struct LiveAttack {
    /// The attack.
    pub attack: AttackIdx,
    /// The resolution with no dynamic term (every term at 0, every gated element off).
    pub base: Res,
    /// The build attack's static stat vector (`CompiledBuild.sv[k]`).
    sv: StatVec,
    /// The element outcome with its gated entries.
    el: ElemOutcome,
    /// The dynamic terms.
    coeffs: SmallVec<[Coeff; 4]>,
    /// The mechanics of the attack.
    mech: MechSet,
    /// The build's active conditions (`CompiledBuild.conditions`).
    conditions: SmallVec<[u16; 4]>,
    /// Whether any term or gated element can change the resolution.
    pub dynamic: bool,
    /// Whether a term reads the instance's outcome.
    pub reads_outcome: bool,
    /// Whether a term is layer-scoped (`StateVar::Layers`): the damage of the overguard and shield layers is then
    /// resolved with their own layer (the simulator's instance path).
    pub reads_layers: bool,
}

/// The cache key of one live resolution: the attack, the live slot deltas and the active gated elements.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct LiveKey {
    attack: u8,
    deltas: SmallVec<[(u16, i64); 4]>,
    elems: SmallVec<[(u16, i64); 2]>,
}

/// A worker's cache of live resolutions (engine.md §13: an attack whose terms do not change is resolved once).
#[derive(Debug, Default)]
pub struct LiveCache {
    map: HashMap<LiveKey, Rc<Res>, BuildHasherDefault<KeyHasher>>,
}

/// A resolution the simulator holds for one instance: the shared static one or a cached live one.
#[derive(Debug, Clone)]
pub enum ResRef<'p> {
    /// The attack's resolution without dynamic terms.
    Base(&'p Res),
    /// A live resolution from the worker's cache.
    Live(Rc<Res>),
}

impl std::ops::Deref for ResRef<'_> {
    type Target = Res;
    fn deref(&self) -> &Res {
        match self {
            ResRef::Base(r) => r,
            ResRef::Live(r) => r,
        }
    }
}

/// The most entries a worker keeps before it starts over (memory bound; results do not depend on it).
const CACHE_LIMIT: usize = 4096;

impl LiveCache {
    /// An empty cache.
    pub fn new() -> Self {
        LiveCache::default()
    }
}

impl LiveAttack {
    /// The attack `attack` of the compiled build: its static resolution and its dynamic terms. An attack the build
    /// does not hold resolves bare (no terms).
    pub fn of_build(
        b: &Bundle,
        cs: &CompiledScenario,
        ctx: &StageCtx,
        cb: &CompiledBuild,
        attack: AttackIdx,
    ) -> LiveAttack {
        let k = cb.position(attack);
        let sv = k
            .and_then(|k| cb.sv.get(k))
            .copied()
            .unwrap_or(StatVec::ZERO);
        let el = k
            .and_then(|k| cb.elements.get(k))
            .cloned()
            .unwrap_or_default();
        let coeffs: SmallVec<[Coeff; 4]> = k
            .and_then(|k| cb.coeffs.get(k))
            .cloned()
            .unwrap_or_default();
        let mech = k
            .and_then(|k| cb.mechanics.get(k))
            .cloned()
            .unwrap_or_default();
        let conditions = cb.conditions.clone();
        let off = el.recombine(|_| None);
        let base = resolve_on(b, cs, ctx, attack, &sv, off, &mech, &conditions);
        LiveAttack {
            attack,
            base,
            dynamic: !coeffs.is_empty() || !el.gated.is_empty(),
            reads_outcome: coeffs
                .iter()
                .any(|c| c.vars.iter().any(|v| matches!(v, StateVar::Outcome { .. }))),
            reads_layers: coeffs
                .iter()
                .any(|c| c.vars.iter().any(|v| matches!(v, StateVar::Layers(_)))),
            sv,
            el,
            coeffs,
            mech,
            conditions,
        }
    }

    /// An attack resolved by the caller, without dynamic terms (unit tests build these from a hand-made
    /// `ResolvedAttack`; `mech` is the attack's mechanic set).
    pub fn fixed(
        b: &Bundle,
        cs: &CompiledScenario,
        ctx: &StageCtx,
        ra: ResolvedAttack,
        mech: MechSet,
    ) -> LiveAttack {
        LiveAttack {
            attack: ra.attack,
            base: Res::of(b, cs, ctx, ra, &mech, None),
            sv: StatVec::ZERO,
            el: ElemOutcome::default(),
            coeffs: SmallVec::new(),
            mech,
            conditions: SmallVec::new(),
            dynamic: false,
            reads_outcome: false,
            reads_layers: false,
        }
    }

    /// L3 on the build point of this attack with stat vector `sv` and element outcome `el` (no dynamic term).
    fn resolve_with(
        &self,
        b: &Bundle,
        cs: &CompiledScenario,
        ctx: &StageCtx,
        sv: &StatVec,
        el: ElemOutcome,
    ) -> Res {
        resolve_on(
            b,
            cs,
            ctx,
            self.attack,
            sv,
            el,
            &self.mech,
            &self.conditions,
        )
    }

    /// The dynamic terms of the attack (`CompiledBuild.coeffs[k]`), which the mechanics' `EvalCtx` carries.
    pub fn coeffs(&self) -> &[Coeff] {
        &self.coeffs
    }

    /// The attack's mechanic set (`CompiledBuild.mechanics[k]`; `SourceKind::ExtraHit(i)` indexes it).
    pub fn mech(&self) -> &MechSet {
        &self.mech
    }

    /// The build's active conditions (`CompiledBuild.conditions`).
    pub fn conditions(&self) -> &[u16] {
        &self.conditions
    }

    /// The live resolution of the attack for the variables `vx` (module doc): the base resolution when nothing
    /// differs from it, else the cached or freshly resolved live point. `vx.outcome` set: the terms on the instance's
    /// outcome are included; unset: they are left out (the pre-roll resolution).
    pub fn resolve<'p>(
        &'p self,
        b: &Bundle,
        cs: &CompiledScenario,
        ctx: &StageCtx,
        vx: &VarCtx,
        cache: &mut LiveCache,
    ) -> ResRef<'p> {
        if !self.dynamic {
            return ResRef::Base(&self.base);
        }
        let mut deltas: SmallVec<[(u16, i64); 4]> = SmallVec::new();
        for c in &self.coeffs {
            let mut v = c.coef;
            let mut on = true;
            let mut ok = true;
            for var in &c.vars {
                match var_value(var, vx, cs) {
                    Some(x) => {
                        if x == 0.0 {
                            on = false;
                        }
                        v *= x;
                    }
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                continue;
            }
            let slot = usize::from(c.slot);
            let fixed = if slot_aggregate(slot) == Aggregate::Max {
                // A gated override (`Coeff` doc): max(row, coef) while every gate is on.
                if !on || c.vars.is_empty() {
                    continue;
                }
                let x = to_fixed(c.coef);
                if x <= self.sv.0[slot] {
                    continue;
                }
                x - self.sv.0[slot]
            } else {
                to_fixed(v)
            };
            if fixed == 0 {
                continue;
            }
            match deltas.iter_mut().find(|(s, _)| *s == c.slot) {
                Some((_, d)) if slot_aggregate(slot) == Aggregate::Max => *d = (*d).max(fixed),
                Some((_, d)) => *d += fixed,
                None => deltas.push((c.slot, fixed)),
            }
        }
        deltas.sort_unstable();
        let mut elems: SmallVec<[(u16, i64); 2]> = SmallVec::new();
        for (i, g) in self.el.gated.iter().enumerate() {
            if let Some(f) = gated_factor(g, vx, cs) {
                elems.push((u16::try_from(i).unwrap_or(u16::MAX), to_fixed(f)));
            }
        }
        if deltas.is_empty() && elems.is_empty() {
            return ResRef::Base(&self.base);
        }
        let key = LiveKey {
            attack: self.attack.0,
            deltas,
            elems,
        };
        if cache.map.len() >= CACHE_LIMIT && !cache.map.contains_key(&key) {
            cache.map.clear();
        }
        if !cache.map.contains_key(&key) {
            let mut sv = self.sv;
            for (slot, d) in &key.deltas {
                let x = &mut sv.0[usize::from(*slot)];
                *x = x.wrapping_add(*d);
            }
            let el = self.el.recombine(|g| {
                let i = self.el.gated.iter().position(|x| std::ptr::eq(x, g))?;
                key.elems
                    .iter()
                    .find(|(j, _)| usize::from(*j) == i)
                    .map(|(_, f)| crate::stats::fixed_to_f64(*f))
            });
            let res = self.resolve_with(b, cs, ctx, &sv, el);
            cache.map.insert(key.clone(), Rc::new(res));
        }
        match cache.map.get(&key) {
            Some(r) => ResRef::Live(Rc::clone(r)),
            None => ResRef::Base(&self.base),
        }
    }
}

#[cfg(test)]
impl LiveAttack {
    /// Adds a dynamic term (unit tests of the simulator's live paths, e.g. a layer-scoped term).
    pub(crate) fn push_coeff(&mut self, c: Coeff) {
        self.reads_outcome |= c.vars.iter().any(|v| matches!(v, StateVar::Outcome { .. }));
        self.reads_layers |= c.vars.iter().any(|v| matches!(v, StateVar::Layers(_)));
        self.coeffs.push(c);
        self.dynamic = true;
    }
}

/// L3 (`resolve::point::resolve_point`) of `attack` on a one-attack build point with stat vector `sv`, element
/// outcome `el` and no dynamic term, with the derived parts of [`Res`].
#[allow(clippy::too_many_arguments)]
fn resolve_on(
    b: &Bundle,
    cs: &CompiledScenario,
    ctx: &StageCtx,
    attack: AttackIdx,
    sv: &StatVec,
    el: ElemOutcome,
    mech: &MechSet,
    conditions: &[u16],
) -> Res {
    let attacks = [attack];
    let svs = [*sv];
    let els = [el];
    let coeffs = [SmallVec::new()];
    let mechs = [mech.clone()];
    let ra = crate::resolve::point::resolve_point(
        b,
        cs,
        &BuildPoint {
            attacks: &attacks,
            sv: &svs,
            elements: &els,
            coeffs: &coeffs,
            mech: &mechs,
            conditions,
        },
        attack,
        GateAssign::Mean,
    );
    Res::of(b, cs, ctx, ra, mech, Some(sv))
}

/// The factor of an active gated element entry (its conditions' values multiplied: a stack count, 1 for a switch or a
/// predicate), `None` when any of its conditions is off.
fn gated_factor(g: &GatedElem, vx: &VarCtx, cs: &CompiledScenario) -> Option<f64> {
    let mut f = 1.0;
    for id in &g.conds {
        let v = cond_value(*id, vx, cs);
        if v <= 0.0 {
            return None;
        }
        f *= v;
    }
    Some(f)
}

/// The live value of a condition of the table (`StateVar::CondStacks` / `Switch` / a target predicate): the stack
/// count with its decay (04 E-4.8) while the activity condition holds, the switch state (08 E-8.18), or the
/// predicate on σ_S.
pub fn cond_value(id: u16, vx: &VarCtx, cs: &CompiledScenario) -> f64 {
    let Some(c) = cs.conditions.get(usize::from(id)) else {
        return 0.0;
    };
    match &c.kind {
        CondKind::Stacks(s) => {
            let Some(state) = vx.st.conditions.get(usize::from(id)) else {
                return 0.0;
            };
            if !crate::mc::sim::filter_holds(&s.active, vx, cs) {
                return 0.0;
            }
            match &s.stacks {
                Some(m) => mechanics::conditions::value(state, m, vx.t_us),
                None => f64::from(mechanics::conditions::stacks(state).min(1)),
            }
        }
        CondKind::Switch { .. } => vx
            .st
            .switches
            .get(usize::from(id))
            .map_or(0.0, |s| f64::from(u8::from(s.on))),
        CondKind::Target(p) => f64::from(u8::from(crate::mc::sim::target_pred(p, vx, cs))),
    }
}

/// The live value of one state variable (domain-model.md §12.2) for the instance `vx`; `None` for a variable the
/// instance does not know yet (its own outcome before its rolls).
pub fn var_value(v: &StateVar, vx: &VarCtx, cs: &CompiledScenario) -> Option<f64> {
    use crate::status::distinct;
    let st = vx.st;
    let b = |x: bool| f64::from(u8::from(x));
    Some(match v {
        StateVar::Distinct => f64::from(distinct::count(st)),
        StateVar::Stacks(s) => f64::from(distinct::stacks(st, *s)),
        StateVar::Present(s) => b(distinct::present(st, *s)),
        StateVar::Frozen => b(st.frozen_until.is_some()),
        StateVar::HealthBelow(x) => match vx.hp_frac {
            Some(f) => b(f < *x),
            None => vx.health_view_value,
        },
        StateVar::ComboTier => vx.combo_m,
        StateVar::SniperCombo => vx.sniper_m,
        StateVar::CondStacks(id) | StateVar::Switch(id) => cond_value(*id, vx, cs),
        StateVar::DistinctBelow(k) => b(distinct::count(st) < *k),
        StateVar::DistinctAtLeast(k) => b(distinct::count(st) >= *k),
        StateVar::Counter(slot) => {
            let mech0 = StatKey::Mech(wfd_model::MechSlot::new(0).expect("mech slot 0")).index();
            usize::from(*slot)
                .checked_sub(mech0)
                .and_then(|n| st.counters.get(n))
                .copied()
                .unwrap_or(0.0)
        }
        StateVar::ReloadedFraction => vx.reloaded_fraction,
        StateVar::FirstShot => b(vx.shot.flags.contains(ShotFlags::FIRST)),
        StateVar::LastShot => b(vx.shot.flags.contains(ShotFlags::LAST)),
        StateVar::Outcome { crit, status } => {
            let (k, any) = vx.outcome?;
            let c = match crit {
                CritOutcome::Any => true,
                CritOutcome::None => k == 0,
                CritOutcome::Exactly(n) => k == u32::from(*n),
                CritOutcome::AtLeast(n) => k >= u32::from(*n),
            };
            let s = match status {
                OutcomeFilter::Any => true,
                OutcomeFilter::None => !any,
                OutcomeFilter::Some => any,
            };
            b(c && s)
        }
        StateVar::InstanceFlag(f) => {
            let mut have = wfd_model::InstanceFlags::empty();
            if vx.shot.flags.contains(ShotFlags::TENNOKAI) {
                have |= wfd_model::InstanceFlags::TENNOKAI;
            }
            b(have.contains(*f))
        }
        StateVar::ExtraPellet => b(vx.pellet >= 1),
        StateVar::HitKinds(mask) => b(mask & vx.kind_bit != 0),
        // A layer scope (`Scope.layers`; the variable's doc: "1 while the instance is applied to a layer of the
        // set"): the layer the instance is evaluated on (`VarCtx.layer`).
        StateVar::Layers(set) => b(set.contains(wfd_model::LayerSet::of(vx.layer))),
        StateVar::ComboAtLeast(n) => b(vx.combo_m >= f64::from(*n)),
    })
}
