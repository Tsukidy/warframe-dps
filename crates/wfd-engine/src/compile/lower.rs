//! Lowering of one effect source (an item pick, a riven, a buff, a custom stat, a passive, a set bonus) into
//! per-attack contributions (domain-model.md §18, §12.2; engine.md §3). The three levels share it: L0 lowers the
//! scenario's fixed sources into `CompiledScenario.fixed`, L1 lowers one pick ([`crate::Engine::compile_pick`]), L2
//! lowers every pick of a build with the build's static context (set pieces, shard counts, Strength) and finalizes the
//! rest. Owner: T06.
//!
//! The output is a [`Raw`] contribution whose mechanic slots and dynamic conditions are still named by value
//! ([`MechSignature`], [`CompiledCondition`]): L0 allocates them (the allocation rule of `compile::conditions`), L1 and
//! L2 look them up in the compiled scenario ([`finish`]), so a pick's ids are the scenario's and never new.
//!
//! What is lowered, per build attack (scope resolved statically by `compile::scope`):
//!
//! | Target | Contribution |
//! |---|---|
//! | `stat = k` | constant entry (`max` rows: `max_entries`), dynamic [`Coeff`], or [`StaticTerm`] (L2 finalizer) |
//! | `stat = "elem_nc.<t>"`, `element = …` | an [`ElemEntry`] (constant); a dynamic non-combining term is a `Coeff` on `elem_nc.<t>` |
//! | `stat = "vuln_add"` | one entry per (layer, type) of the `vuln` mask (05 E-5.19) |
//! | `faction = …` | the `faction` slot when the target's faction takes the bane (01 §4.15, D-008) |
//! | `mult = "<group>"` | the group's `mult.<n>` slot (domain-model.md §14) |
//! | `mechanic = …` | a [`MechanicInst`] on its `xh.<k>` / `mech.<n>` slot plus the magnitude |
//!
//! Constructs without a carrier in the frozen contributions are reported as unsupported (`Raw::unsupported`): L2
//! rejects the build with `EngineError::UnsupportedMechanic`, L1 drops the term and marks the item `has_unknown`. They
//! are the per-instance hit filters (`scope.hit.outcome`, `flags`, `pellet = extra_only`, kinds limited to DoT ticks or
//! extra hits), a layer-limited scope on a non-vulnerability target, `Cond::Any`, `combo(n)`, `Cond::Attack` on a
//! resolved stat, and a combining element whose condition stays dynamic (01 E-1.14 needs per-state element outcomes,
//! which `ElemOutcome` cannot hold; requested in CONTRACTS.md T06).

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, AttackRoles, Bundle, Cond, ConditionMode, DamageType, EffectDef, EffectKey,
    ElemOrder, ElemSel, FactionSel, Item, ItemId, ItemKind, LayerType, Mechanic, MechanicKind,
    MultStage, NcElem, ParamKey, ParamValue, Per, ShardColor, StatKey, Target, TypeSel, UniqueName,
    ValueExpr, Weapon,
};

use crate::compile::CompiledOverrides;
use crate::compile::conditions::{self, CompiledCondition, Factor, FactorTerm};
use crate::compile::monotone::Reader;
use crate::compile::scenario::{MechSignature, MechSlotTable, MultSlotTable};
use crate::compile::scope::{self, ScopeRes};
use crate::enemy::ScaledEnemy;
use crate::state::StateVar;
use crate::stats::{
    Coeff, EffectRef, ElemEntry, MechanicInst, SparseContrib, StaticTerm, to_fixed,
};

/// First pseudo item id: sources that are not bundle items (weapon and attack passives, zoom levels, frame passives,
/// set bonuses, riven traits) get an [`EffectRef`] with an item id at or above it, never a bundle index.
pub const PSEUDO_ITEM_BASE: u32 = 0xFF00_0000;
/// Pseudo item id of the weapon's passives (`Weapon.passives`).
pub const SRC_WEAPON_PASSIVE: u32 = PSEUDO_ITEM_BASE;
/// Pseudo item id base of attack passives (`+ AttackIdx`).
pub const SRC_ATTACK_PASSIVE: u32 = PSEUDO_ITEM_BASE + 0x0001_0000;
/// Pseudo item id base of zoom-level effects (`+ level`).
pub const SRC_ZOOM: u32 = PSEUDO_ITEM_BASE + 0x0002_0000;
/// Pseudo item id base of frame passives (`+ FrameId`).
pub const SRC_FRAME_PASSIVE: u32 = PSEUDO_ITEM_BASE + 0x0003_0000;
/// Pseudo item id base of set bonuses (`+ SetId`).
pub const SRC_SET_BONUS: u32 = PSEUDO_ITEM_BASE + 0x0004_0000;
/// Pseudo item id of a riven (its traits are the effects, in display order).
pub const SRC_RIVEN: u32 = PSEUDO_ITEM_BASE + 0x0005_0000;

/// What a source is: decides the default element order (domain-model.md §13), class (u) (04 §4.1) and the
/// 05 §13.1 ability gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SrcKind {
    /// A weapon mod, stance or aura in its slot.
    Mod,
    /// A riven (traits).
    Riven,
    /// A weapon arcane.
    WeaponArcane,
    /// An Incarnon perk.
    Perk,
    /// A warframe mod (frame positions).
    FrameMod,
    /// A warframe arcane.
    FrameArcane,
    /// An Archon shard; `Some(factor)` when Tauforged (09 §9, `ItemKind::Shard.tauforged_factor`).
    Shard(Option<f64>),
    /// A buff of the scenario (class (u)).
    Buff,
    /// A custom stat of the scenario (class (u), T-26).
    Custom,
    /// A weapon, attack, zoom or frame passive.
    Passive,
    /// A set bonus (L2).
    SetBonus,
}

impl SrcKind {
    /// Class (u): the user put the source in the scenario (04 §4.1).
    pub fn is_user(self) -> bool {
        matches!(self, SrcKind::Buff | SrcKind::Custom)
    }
}

/// The Strength and Duration of a source's caster (04 E-4.10, T-33).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Strength {
    /// A known value (T-20 under `manual`, an ally's Strength).
    Known(f64),
    /// The build's own Strength under T-33 `derive`: 1 + the build's `strength` sources, known at L2.
    Build,
}

/// The scenario-wide inputs of a lowering (a view of the compiled scenario, also during L0).
#[derive(Clone, Copy)]
pub struct Env<'a> {
    /// The bundle.
    pub b: &'a Bundle,
    /// The assembled weapon record.
    pub weapon: &'a Weapon,
    /// The build attacks, in `CompiledBuild.attacks` order.
    pub attacks: &'a [AttackIdx],
    /// The toggles.
    pub toggles: &'a wfd_model::Toggles,
    /// T-02.
    pub mode: ConditionMode,
    /// Per-effect overrides.
    pub overrides: &'a CompiledOverrides,
    /// The scaled enemy (faction, flags, parts).
    pub enemy: &'a ScaledEnemy,
    /// The scenario's Eximus switch (05 §7).
    pub eximus: bool,
    /// The `mult.<n>` allocation.
    pub mult_slots: &'a MultSlotTable,
    /// The self-cast Strength of the build (T-20 under T-33 `manual`, [`Strength::Build`] under `derive`).
    pub self_strength: Strength,
}

/// The static context of L2 (finalizers): known set-piece and shard counts and the build's Strength.
#[derive(Debug, Clone, Default)]
pub struct StaticCtx {
    /// N_S per set (09 E-9.40).
    pub sets: SmallVec<[(wfd_model::SetId, u8); 4]>,
    /// Equipped shards per colour (normal and Tauforged alike, 09 §9).
    pub shards: [u8; 6],
    /// The build's own Strength (T-33 `derive`); `None` when not known yet.
    pub strength: Option<f64>,
}

impl StaticCtx {
    /// The count of a set.
    pub fn set_count(&self, set: wfd_model::SetId) -> u8 {
        self.sets
            .iter()
            .find(|(s, _)| *s == set)
            .map(|(_, n)| *n)
            .unwrap_or(0)
    }
}

/// Index of a shard colour in [`StaticCtx::shards`].
pub fn shard_index(c: ShardColor) -> usize {
    match c {
        ShardColor::Crimson => 0,
        ShardColor::Azure => 1,
        ShardColor::Amber => 2,
        ShardColor::Violet => 3,
        ShardColor::Topaz => 4,
        ShardColor::Emerald => 5,
    }
}

/// One source to lower.
#[derive(Clone)]
pub struct Source<'a> {
    /// What it is.
    pub kind: SrcKind,
    /// Item id (bundle or pseudo) of its [`EffectRef`]s.
    pub item: ItemId,
    /// The uniqueName its [`EffectKey`]s use (`<unique name>#<effect id>`).
    pub unique: UniqueName,
    /// Its effects.
    pub effects: &'a [EffectDef],
    /// The bundle item, when there is one (params, set, kind fields).
    pub record: Option<&'a Item>,
    /// Rank r and maximum rank R (09 E-9.13).
    pub rank: u8,
    /// R.
    pub max_rank: u8,
    /// Parameter values (pick, buff, custom stat, riven trait value); missing keys take the item's defaults.
    pub params: SmallVec<[(ParamKey, ParamValue); 2]>,
    /// The caster's Strength (04 E-4.10).
    pub strength: Strength,
    /// The caster's Ability Duration Dur_e (04 E-4.10, T-33).
    pub duration: f64,
    /// The set count of the set bonus being lowered (set bonuses only).
    pub set_count: Option<u8>,
    /// Sacrificial-type member scale of the item's set at the build's count (L2; 1 otherwise).
    pub member_scale: f64,
    /// Restrict to one effect index; `None` = every effect.
    pub only: Option<usize>,
    /// The source applies only to this attack (attack passives); `None` = every build attack in scope.
    pub attack_only: Option<AttackIdx>,
    /// Added to the effect index of every [`EffectRef`] and to every element `line` (a riven trait lowered on its
    /// own keeps its display index).
    pub offset: u16,
}

impl<'a> Source<'a> {
    /// A source with the defaults of an unranked, unscaled, unrestricted item.
    pub fn new(kind: SrcKind, item: ItemId, unique: UniqueName, effects: &'a [EffectDef]) -> Self {
        Source {
            kind,
            item,
            unique,
            effects,
            record: None,
            rank: 0,
            max_rank: 0,
            params: SmallVec::new(),
            strength: Strength::Known(1.0),
            duration: 1.0,
            set_count: None,
            member_scale: 1.0,
            only: None,
            attack_only: None,
            offset: 0,
        }
    }
}

/// A slot named before allocation.
#[derive(Debug, Clone, PartialEq)]
pub enum SlotRef {
    /// A registry slot.
    Fixed(u16),
    /// A `mech.<n>` slot by signature.
    Mech(MechSignature),
    /// An `xh.<k>` slot by signature.
    Xh(MechSignature),
}

/// A state variable named before allocation.
#[derive(Debug, Clone, PartialEq)]
pub enum RawVar {
    /// A plain state variable.
    Plain(StateVar),
    /// `CondStacks(id)` of a condition.
    Stacks(Box<CompiledCondition>),
    /// `Switch(id)` of a condition.
    Switch(Box<CompiledCondition>),
    /// `Target` condition: the plain variable it reads plus its table entry (gates, nonlinear uses).
    Target(StateVar, Box<CompiledCondition>),
    /// `Counter(mech)` of a counter mechanic.
    Counter(MechSignature),
}

/// A dynamic term before allocation.
#[derive(Debug, Clone, PartialEq)]
pub struct RawCoeff {
    /// The slot.
    pub slot: SlotRef,
    /// Coefficient (model units).
    pub coef: f64,
    /// Variables.
    pub vars: SmallVec<[RawVar; 2]>,
}

/// A static term before allocation (its vars may name conditions).
#[derive(Debug, Clone, PartialEq)]
pub struct RawStatic {
    /// The slot.
    pub slot: SlotRef,
    /// The first static scalar.
    pub per: Per,
    /// More static scalars.
    pub more: SmallVec<[Per; 1]>,
    /// Value per unit.
    pub value: f64,
    /// Dynamic variables.
    pub vars: SmallVec<[RawVar; 2]>,
    /// The effect.
    pub source: EffectRef,
}

/// A mechanic before allocation.
#[derive(Debug, Clone, PartialEq)]
pub struct RawMech {
    /// The mechanic with its parameters resolved.
    pub mechanic: Mechanic,
    /// Its magnitude slot.
    pub slot: Option<SlotRef>,
    /// The effect.
    pub source: EffectRef,
}

/// The lowered contribution of one source to one attack, before allocation.
#[derive(Debug, Clone, Default)]
pub struct Raw {
    /// Constants on summed rows (model units).
    pub entries: Vec<(SlotRef, f64)>,
    /// Constants on `max` rows (model units).
    pub max_entries: Vec<(u16, f64)>,
    /// Dynamic terms.
    pub coeffs: Vec<RawCoeff>,
    /// Element entries (positions at L2).
    pub elements: Vec<ElemEntry>,
    /// Mechanics.
    pub mechanics: Vec<RawMech>,
    /// Static terms (L2 finalizers).
    pub statics: Vec<RawStatic>,
    /// Readers (domain-model.md §10).
    pub readers: SmallVec<[Reader; 1]>,
    /// Effects that produced the contribution.
    pub sources: SmallVec<[EffectRef; 4]>,
    /// The keys of `sources`, same order (error messages).
    pub keys: SmallVec<[EffectKey; 2]>,
    /// Constructs without a carrier: (effect, reason).
    pub unsupported: Vec<(EffectKey, &'static str)>,
}

impl Raw {
    /// Every condition and mechanic signature this contribution names (for the L0 allocation).
    pub fn requests(
        &self,
    ) -> (
        Vec<CompiledCondition>,
        Vec<MechSignature>,
        Vec<MechSignature>,
    ) {
        let mut conds = Vec::new();
        let mut mech = Vec::new();
        let mut xh = Vec::new();
        let mut slot = |s: &SlotRef| match s {
            SlotRef::Mech(m) => mech.push(m.clone()),
            SlotRef::Xh(m) => xh.push(m.clone()),
            SlotRef::Fixed(_) => {}
        };
        for (s, _) in &self.entries {
            slot(s);
        }
        for c in &self.coeffs {
            slot(&c.slot);
        }
        for s in &self.statics {
            slot(&s.slot);
        }
        for m in &self.mechanics {
            if let Some(s) = &m.slot {
                slot(s);
            }
        }
        let var = |v: &RawVar,
                   conds: &mut Vec<CompiledCondition>,
                   mech: &mut Vec<MechSignature>| match v {
            RawVar::Stacks(c) | RawVar::Switch(c) | RawVar::Target(_, c) => {
                conds.push((**c).clone())
            }
            RawVar::Counter(m) => mech.push(m.clone()),
            RawVar::Plain(_) => {}
        };
        for c in &self.coeffs {
            for v in &c.vars {
                var(v, &mut conds, &mut mech);
            }
        }
        for s in &self.statics {
            for v in &s.vars {
                var(v, &mut conds, &mut mech);
            }
        }
        (conds, mech, xh)
    }
}

/// The scenario tables [`finish`] resolves names against.
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    /// The condition table.
    pub conditions: &'a [CompiledCondition],
    /// The mechanic slots.
    pub mech: &'a MechSlotTable,
}

impl Tables<'_> {
    fn cond_id(&self, c: &CompiledCondition) -> Option<u16> {
        self.conditions
            .iter()
            .position(|x| x == c)
            .and_then(|i| u16::try_from(i).ok())
    }

    fn slot(&self, s: &SlotRef) -> Option<u16> {
        match s {
            SlotRef::Fixed(i) => Some(*i),
            SlotRef::Mech(m) => {
                let n = self.mech.signatures.iter().position(|x| x == m)?;
                let k = StatKey::Mech(wfd_model::MechSlot::new(u8::try_from(n).ok()?)?);
                u16::try_from(k.index()).ok()
            }
            SlotRef::Xh(m) => {
                let n = self.mech.xh.iter().position(|x| x == m)?;
                let k = StatKey::Xh(wfd_model::XhSlot::new(u8::try_from(n).ok()?)?);
                u16::try_from(k.index()).ok()
            }
        }
    }

    fn var(&self, v: &RawVar, conds: &mut SmallVec<[u16; 1]>) -> Option<StateVar> {
        Some(match v {
            RawVar::Plain(s) => *s,
            RawVar::Stacks(c) => {
                let id = self.cond_id(c)?;
                push_sorted(conds, id);
                StateVar::CondStacks(id)
            }
            RawVar::Switch(c) => {
                let id = self.cond_id(c)?;
                push_sorted(conds, id);
                StateVar::Switch(id)
            }
            RawVar::Target(s, c) => {
                let id = self.cond_id(c)?;
                push_sorted(conds, id);
                *s
            }
            RawVar::Counter(m) => StateVar::Counter(self.slot(&SlotRef::Mech(m.clone()))?),
        })
    }
}

fn push_sorted(v: &mut SmallVec<[u16; 1]>, id: u16) {
    if let Err(i) = v.binary_search(&id) {
        v.insert(i, id);
    }
}

/// Resolves a raw contribution against the scenario's tables. A name the tables do not hold (a condition or mechanic
/// outside the L0 allocation) drops its term and is reported in the returned list.
pub fn finish(raw: &Raw, t: Tables<'_>) -> (SparseContrib, Vec<(EffectKey, &'static str)>) {
    let mut out = SparseContrib::default();
    let mut missing: Vec<(EffectKey, &'static str)> = raw.unsupported.clone();
    let lost = raw
        .keys
        .first()
        .cloned()
        .unwrap_or_else(|| EffectKey("(allocation)".into()));
    for (s, v) in &raw.entries {
        match t.slot(s) {
            Some(i) => add_entry(&mut out.entries, i, to_fixed(*v)),
            None => missing.push((lost.clone(), "mechanic slot outside the L0 allocation")),
        }
    }
    for &(i, v) in &raw.max_entries {
        let x = to_fixed(v);
        match out.max_entries.iter_mut().find(|(s, _)| *s == i) {
            Some(e) => e.1 = e.1.max(x),
            None => out.max_entries.push((i, x)),
        }
    }
    out.max_entries.sort_by_key(|e| e.0);
    'coeffs: for c in &raw.coeffs {
        let Some(slot) = t.slot(&c.slot) else {
            missing.push((lost.clone(), "mechanic slot outside the L0 allocation"));
            continue;
        };
        let mut vars: SmallVec<[StateVar; 2]> = SmallVec::new();
        for v in &c.vars {
            match t.var(v, &mut out.conditions) {
                Some(s) => vars.push(s),
                None => {
                    missing.push((lost.clone(), "condition outside the L0 allocation"));
                    continue 'coeffs;
                }
            }
        }
        out.coeffs.push(Coeff {
            slot,
            coef: c.coef,
            vars,
        });
    }
    out.elements.extend(raw.elements.iter().copied());
    for m in &raw.mechanics {
        let slot = match &m.slot {
            None => None,
            Some(s) => match t.slot(s) {
                Some(i) => Some(i),
                None => {
                    missing.push((lost.clone(), "mechanic slot outside the L0 allocation"));
                    continue;
                }
            },
        };
        out.mechanics.push(MechanicInst {
            mechanic: m.mechanic.clone(),
            slot,
            source: m.source,
        });
    }
    'statics: for s in &raw.statics {
        let Some(slot) = t.slot(&s.slot) else {
            missing.push((lost.clone(), "mechanic slot outside the L0 allocation"));
            continue;
        };
        let mut vars: SmallVec<[StateVar; 2]> = SmallVec::new();
        for v in &s.vars {
            match t.var(v, &mut out.conditions) {
                Some(x) => vars.push(x),
                None => {
                    missing.push((lost.clone(), "condition outside the L0 allocation"));
                    continue 'statics;
                }
            }
        }
        out.statics.push(StaticTerm {
            slot,
            per: s.per.clone(),
            value: s.value,
            source: s.source,
            more: s.more.clone(),
            vars,
        });
    }
    out.sources = raw.sources.clone();
    (out, missing)
}

/// Adds a fixed-point constant to a slot's entry (one entry per slot, ascending), so equal sums compare equal.
pub fn add_entry(entries: &mut SmallVec<[(u16, i64); 6]>, slot: u16, v: i64) {
    match entries.binary_search_by_key(&slot, |e| e.0) {
        Ok(i) => entries[i].1 += v,
        Err(i) => entries.insert(i, (slot, v)),
    }
}

/// The effect id of effect `i` (`EffectDef.id`, else `e<i>`, domain-model.md §11.1).
pub fn effect_id(e: &EffectDef, i: usize) -> Box<str> {
    if e.id.is_empty() {
        format!("e{i}").into()
    } else {
        e.id.clone()
    }
}

/// One monomial of an effect value: `coef · Π statics · Π vars`, `stack` = it carries the stack count.
#[derive(Debug, Clone, PartialEq)]
struct Mono {
    coef: f64,
    statics: SmallVec<[Per; 1]>,
    vars: SmallVec<[RawVar; 2]>,
    stack: bool,
}

type Poly = SmallVec<[Mono; 2]>;

fn mono(coef: f64) -> Mono {
    Mono {
        coef,
        statics: SmallVec::new(),
        vars: SmallVec::new(),
        stack: false,
    }
}

/// The per-attack context of one effect's lowering.
struct EffCx<'a, 'e> {
    env: &'a Env<'e>,
    src: &'a Source<'e>,
    ctx: Option<&'a StaticCtx>,
    attack: &'e wfd_model::Attack,
    a: AttackIdx,
    key: EffectKey,
}

/// Lowers a source for every build attack (`env.attacks` order).
pub fn lower_source(
    env: &Env<'_>,
    src: &Source<'_>,
    ctx: Option<&StaticCtx>,
) -> SmallVec<[Raw; 2]> {
    let mut out: SmallVec<[Raw; 2]> = SmallVec::new();
    for &a in env.attacks {
        let mut raw = Raw::default();
        let wanted = src.attack_only.is_none_or(|x| x == a);
        if let (true, Some(attack)) = (wanted, env.weapon.attacks.get(a.idx())) {
            let mut elem_line = u8::try_from(src.offset).unwrap_or(u8::MAX);
            for (i, eff) in src.effects.iter().enumerate() {
                if src.only.is_some_and(|o| o != i) {
                    continue;
                }
                let key = EffectKey::of(&src.unique, &effect_id(eff, i));
                let cx = EffCx {
                    env,
                    src,
                    ctx,
                    attack,
                    a,
                    key,
                };
                let line = elem_line;
                if is_element_target(&eff.target) {
                    elem_line = elem_line.saturating_add(1);
                }
                lower_effect(&cx, eff, i, a, line, &mut raw);
            }
        }
        out.push(raw);
    }
    out
}

fn is_element_target(t: &Target) -> bool {
    matches!(t, Target::Element(_) | Target::Stat(StatKey::ElemNc(_)))
}

fn lower_effect(
    cx: &EffCx<'_, '_>,
    eff: &EffectDef,
    i: usize,
    a: AttackIdx,
    line: u8,
    raw: &mut Raw,
) {
    let src = cx.src;
    let env = cx.env;
    let eref = EffectRef {
        item: src.item,
        effect: u16::try_from(i)
            .unwrap_or(u16::MAX)
            .saturating_add(src.offset),
    };
    // Static scope per attack (domain-model.md §11.1 `Scope`, 04 §4.3: gates are never assumed).
    let mut factor = 1.0;
    let vuln_target = matches!(
        eff.target,
        Target::VulnAdd | Target::Stat(StatKey::VulnAdd(_))
    );
    match scope::applies_with(env, &eff.scope, cx.attack, a, vuln_target) {
        ScopeRes::Yes => {}
        ScopeRes::No => return,
        ScopeRes::Unsupported(why) => {
            raw.unsupported.push((cx.key.clone(), why));
            return;
        }
    }
    for sf in &eff.scope_factor {
        if let ScopeRes::Yes = scope::applies(env, &sf.when, cx.attack, a) {
            factor *= sf.factor;
        }
    }
    // 05 §13.1: an ability source's target-side debuffs do nothing against an ability-debuff-immune enemy.
    if ability_gated(env, src, &eff.target) {
        return;
    }
    // Value polynomial (09 E-9.13 per-rank value, parameters, Linear terms), then the effect's `per` scalars.
    let mut poly = match value_poly(cx, &eff.value) {
        Ok(p) => p,
        Err(why) => {
            raw.unsupported.push((cx.key.clone(), why));
            return;
        }
    };
    if let SrcKind::Shard(Some(tf)) = src.kind {
        // 09 §9: Tauforged ×factor, or the explicit Tauforged values (integer stats).
        if let Some(v) = eff.tauforged_values.first() {
            poly = SmallVec::from_elem(mono(*v), 1);
        } else {
            for m in &mut poly {
                m.coef *= tf;
            }
        }
    }
    for m in &mut poly {
        m.coef *= factor * src.member_scale;
    }
    for p in &eff.per {
        match apply_per(cx, poly, p) {
            Ok(q) => poly = q,
            Err(why) => {
                raw.unsupported.push((cx.key.clone(), why));
                return;
            }
        }
    }
    if poly.is_empty() {
        return;
    }
    // The condition (domain-model.md §12.2 T-02 table; 04 §4.3).
    let uptime = uptime_of(cx, eff);
    let fin = conditions::decide(&conditions::DecideIn {
        eff,
        key: &cx.key,
        source: eref,
        rank: src.rank,
        max_rank: src.max_rank,
        user: src.kind.is_user(),
        duration_scale: buff_duration_scale(src),
        mode: env.mode,
        overrides: env.overrides,
        toggles: env.toggles,
        eximus: env.eximus,
        attack: cx.attack,
        weapon: env.weapon,
        nonlinear: nonlinear_target(env, &eff.target),
        timing: timing_target(&eff.target),
        target_count: matches!(&eff.target, Target::Stat(k) if k.is_target_state_count()),
        uptime,
    });
    let fac = match fin {
        Factor::Off => return,
        Factor::Unsupported(why) => {
            raw.unsupported.push((cx.key.clone(), why));
            return;
        }
        Factor::On { count, presence } => (count, presence),
    };
    let (count, presence) = fac;
    let mut terms: Poly = SmallVec::new();
    for m in poly {
        let f: &FactorTerm = if m.stack { &count } else { &presence };
        if f.coef == 0.0 {
            continue;
        }
        let mut t = m.clone();
        t.coef *= f.coef;
        t.vars.extend(f.vars.iter().cloned());
        terms.push(t);
    }
    if terms.is_empty() {
        return;
    }
    // Readers (domain-model.md §10) of the effect as compiled: only a dynamic use reads an outcome.
    let dynamic = terms.iter().any(|t| !t.vars.is_empty());
    let nonneg = terms.iter().all(|t| t.coef >= 0.0);
    crate::compile::monotone::effect_readers(eff, eref, dynamic, nonneg, &mut raw.readers);
    raw.sources.push(eref);
    raw.keys.push(cx.key.clone());
    emit(cx, eff, eref, line, terms, raw);
}

/// 05 §13.1, domain-model.md §12.2: the target-side debuffs of an `ability_source` buff against an
/// `ABILITY_DEBUFF_IMMUNE` enemy.
fn ability_gated(env: &Env<'_>, src: &Source<'_>, t: &Target) -> bool {
    let ability = matches!(
        src.record.map(|r| &r.kind),
        Some(ItemKind::Buff {
            ability_source: true,
            ..
        })
    );
    if !ability
        || !env
            .enemy
            .flags
            .contains(wfd_model::EnemyFlags::ABILITY_DEBUFF_IMMUNE)
    {
        return false;
    }
    match t {
        Target::VulnAdd => true,
        Target::Stat(StatKey::VulnAdd(_) | StatKey::StripAbility | StatKey::StripPoints) => true,
        Target::Mult(g) => {
            mult_group(env, g).is_some_and(|(_, d)| d.stage == MultStage::TargetVuln)
        }
        _ => false,
    }
}

/// The Dur_e factor of a `duration_scaled` buff (04 E-4.10), else 1.
fn buff_duration_scale(src: &Source<'_>) -> f64 {
    match src.record.map(|r| &r.kind) {
        Some(ItemKind::Buff {
            duration_scaled: true,
            ..
        }) => src.duration,
        _ => 1.0,
    }
}

/// A use the EV evaluator must mix rather than linearize (04 §4.3 "Nonlinear use of a partial uptime", CD-13): a
/// multiplier group with `dot = "twice"` (seed and tick: Mecha Empowered, Vauban passive, TV-04-41).
fn nonlinear_target(env: &Env<'_>, t: &Target) -> bool {
    match t {
        Target::Mult(g) => {
            mult_group(env, g).is_some_and(|(_, d)| d.dot == wfd_model::DotInheritance::Twice)
        }
        _ => false,
    }
}

/// Timing stats of 04 §4.3 (aligned with 06 §5.9): they change the schedule, so random triggers never drive them.
fn timing_target(t: &Target) -> bool {
    matches!(
        t,
        Target::Stat(
            StatKey::FireRate
                | StatKey::AttackSpeed
                | StatKey::ReloadSpeed
                | StatKey::ChargeRate
                | StatKey::Magazine
                | StatKey::MagazineFlat
                | StatKey::AmmoEff
                | StatKey::InfiniteAmmo
                | StatKey::WindUp
        )
    )
}

fn mult_group<'a>(env: &Env<'a>, id: &str) -> Option<(usize, &'a wfd_model::MultGroupDef)> {
    env.b
        .rules
        .mult_groups
        .iter()
        .enumerate()
        .find(|(_, g)| &*g.id == id)
}

/// The default uptime u_e = on/period of an effect (`EffectDef.uptime`, 04 §4.3) with its on-time and period.
fn uptime_of(cx: &EffCx<'_, '_>, eff: &EffectDef) -> Option<(f64, f64)> {
    let u = eff.uptime.as_ref()?;
    let on = scalar_value(cx, &u.on)?;
    let period = scalar_value(cx, &u.period)?;
    Some((on, period))
}

/// A value expression that must be a plain number now (uptimes).
fn scalar_value(cx: &EffCx<'_, '_>, v: &ValueExpr) -> Option<f64> {
    let p = value_poly(cx, v).ok()?;
    let mut s = 0.0;
    for m in p {
        if !m.statics.is_empty() || !m.vars.is_empty() || m.stack {
            return None;
        }
        s += m.coef;
    }
    Some(s)
}

/// A parameter of the source (the pick's value, else the item's default).
fn param<'a>(src: &'a Source<'_>, key: &ParamKey) -> Option<&'a ParamValue> {
    src.params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .or_else(|| {
            src.record
                .and_then(|r| r.params.iter().find(|p| &p.key == key))
                .map(|p| &p.default)
        })
}

/// The element a choice parameter names (Chromatic Blade, Theorem Contagion).
fn param_type(src: &Source<'_>, key: &ParamKey) -> Option<DamageType> {
    match param(src, key)? {
        ParamValue::Choice(c) => c.parse().ok(),
        _ => None,
    }
}

fn value_poly(cx: &EffCx<'_, '_>, v: &ValueExpr) -> Result<Poly, &'static str> {
    let src = cx.src;
    Ok(match v {
        ValueExpr::Const(x) => SmallVec::from_elem(mono(*x), 1),
        // 09 E-9.13 through the one evaluator (contract review API-16).
        ValueExpr::Ranked { max, rank, .. } => {
            SmallVec::from_elem(mono(rank.value(*max, src.rank, src.max_rank)), 1)
        }
        ValueExpr::Variants { by } => {
            let variant = cx.env.weapon.incarnon.as_ref().map(|i| &i.variant);
            match variant.and_then(|v| by.get(v)) {
                Some(x) => SmallVec::from_elem(mono(*x), 1),
                None => return Err("per-variant value without this weapon's variant"),
            }
        }
        ValueExpr::Param(k) => match param(src, k) {
            Some(ParamValue::Num(x)) => SmallVec::from_elem(mono(*x), 1),
            Some(ParamValue::Bool(b)) => SmallVec::from_elem(mono(if *b { 1.0 } else { 0.0 }), 1),
            _ => return Err("numeric parameter missing"),
        },
        ValueExpr::Linear { base, add } => {
            let mut p = value_poly(cx, base)?;
            for t in add {
                let mut q: Poly = SmallVec::from_elem(mono(t.coeff), 1);
                for per in &t.per {
                    q = apply_per(cx, q, per)?;
                }
                p.extend(q);
            }
            p
        }
        ValueExpr::TableBy { scalar, values } => {
            let n = static_count(cx, scalar).ok_or("table indexed by an unknown scalar")?;
            // Index = count − 1 (09 E-9.40 counts; the Sacrificial `member_scale` convention); 0 pieces = nothing.
            if n < 1.0 {
                SmallVec::new()
            } else {
                let i = (n as usize)
                    .saturating_sub(1)
                    .min(values.len().saturating_sub(1));
                match values.get(i) {
                    Some(x) => SmallVec::from_elem(mono(*x), 1),
                    None => SmallVec::new(),
                }
            }
        }
    })
}

/// The value of a static scalar when it is known now (`None` = an L2 finalizer resolves it).
fn static_now(cx: &EffCx<'_, '_>, p: &Per) -> Option<f64> {
    let src = cx.src;
    match p {
        Per::AbilityDuration => Some(src.duration),
        // 04 §3.1: eff_a when the attack's mode matches, else 0 ("Doesn't Work" without data).
        Per::CompressionEff(mode) => Some(match cx.attack.compression_eff {
            Some(e) if cx.attack.compression_mode == *mode => e,
            _ => 0.0,
        }),
        Per::Strength => match src.strength {
            Strength::Known(s) => Some(s),
            Strength::Build => cx.ctx.and_then(|c| c.strength),
        },
        Per::SetPiece | Per::ShardCount(_) => {
            if let (Some(n), Per::SetPiece) = (src.set_count, p) {
                return Some(f64::from(n));
            }
            let ctx = cx.ctx?;
            static_count_ctx(src, ctx, p)
        }
        _ => None,
    }
}

fn static_count_ctx(src: &Source<'_>, ctx: &StaticCtx, p: &Per) -> Option<f64> {
    match p {
        Per::SetPiece => {
            let set = src.set_count.map(f64::from);
            set.or_else(|| {
                src.record
                    .and_then(|r| r.set)
                    .map(|s| f64::from(ctx.set_count(s)))
            })
        }
        Per::ShardCount(colors) => Some(
            colors
                .iter()
                .map(|c| f64::from(ctx.shards[shard_index(*c)]))
                .sum(),
        ),
        _ => None,
    }
}

/// A static count for a `TableBy` value: known now, else the count this source alone gives (L1 without context: one
/// set piece, one shard of its own colour).
fn static_count(cx: &EffCx<'_, '_>, p: &Per) -> Option<f64> {
    static_now(cx, p).or(match p {
        Per::SetPiece => Some(1.0),
        Per::ShardCount(colors) => Some(match cx.src.record.map(|r| &r.kind) {
            Some(ItemKind::Shard { color, .. }) if colors.contains(color) => 1.0,
            _ => 0.0,
        }),
        Per::Strength => Some(1.0),
        _ => None,
    })
}

fn apply_per(cx: &EffCx<'_, '_>, poly: Poly, p: &Per) -> Result<Poly, &'static str> {
    let mode = cx.env.mode;
    let mut out: Poly = SmallVec::new();
    let var = |poly: Poly, v: StateVar| -> Poly {
        poly.into_iter()
            .map(|mut m| {
                m.vars.push(RawVar::Plain(v));
                m
            })
            .collect()
    };
    match p {
        // Own stack counter: the condition supplies the count (domain-model.md §12.1 "class of its trigger").
        Per::Stack => {
            for mut m in poly {
                m.stack = true;
                out.push(m);
            }
        }
        // Class (a) counts (T-05): a coefficient on the state variable, off under `none` (04 §4.3).
        Per::DistinctStatus | Per::StatusStacks(_) | Per::StatusPresent(_) => {
            if mode == ConditionMode::None {
                return Ok(SmallVec::new());
            }
            let v = match p {
                Per::DistinctStatus => StateVar::Distinct,
                Per::StatusStacks(s) => StateVar::Stacks(*s),
                Per::StatusPresent(s) => StateVar::Present(*s),
                _ => StateVar::Distinct,
            };
            out = var(poly, v);
        }
        // Combo model in every mode (T-10 / T-12 fix the variable; domain-model.md §12.1).
        Per::ComboTier => out = var(poly, StateVar::ComboTier),
        Per::SniperCombo => out = var(poly, StateVar::SniperCombo),
        Per::ComboTierAboveOne => {
            // M − 1 = M·1 − 1.
            for m in poly {
                let mut a = m.clone();
                a.vars.push(RawVar::Plain(StateVar::ComboTier));
                out.push(a);
                let mut b = m;
                b.coef = -b.coef;
                out.push(b);
            }
        }
        // Schedule-driven (06 ReloadRec): 1 under `all_max` (full reloads, EC-06-50), 0 under `none`.
        Per::ReloadedFraction => match mode {
            ConditionMode::AllMax => out = poly,
            ConditionMode::None => {}
            ConditionMode::Simulated => out = var(poly, StateVar::ReloadedFraction),
        },
        Per::SetPiece
        | Per::ShardCount(_)
        | Per::Strength
        | Per::Resolved { .. }
        | Per::AbilityDuration
        | Per::CompressionEff(_) => match static_now(cx, p) {
            Some(x) => {
                for mut m in poly {
                    m.coef *= x;
                    out.push(m);
                }
            }
            None => {
                for mut m in poly {
                    m.statics.push(p.clone());
                    out.push(m);
                }
            }
        },
    }
    Ok(out)
}

/// The default element order of an entry without `order` (domain-model.md §13 table).
fn default_order(kind: SrcKind, t: DamageType) -> ElemOrder {
    if crate::elements::hcet_index(t).is_none() {
        return ElemOrder::NonCombining;
    }
    match kind {
        SrcKind::Mod | SrcKind::WeaponArcane | SrcKind::Perk => ElemOrder::Slot,
        SrcKind::Riven => ElemOrder::Riven,
        SrcKind::FrameArcane => ElemOrder::WarframeArcane,
        SrcKind::Shard(_) => ElemOrder::Innate,
        _ => ElemOrder::NonCombining,
    }
}

fn emit(
    cx: &EffCx<'_, '_>,
    eff: &EffectDef,
    eref: EffectRef,
    line: u8,
    terms: Poly,
    raw: &mut Raw,
) {
    let env = cx.env;
    let unsupported =
        |raw: &mut Raw, why: &'static str| raw.unsupported.push((cx.key.clone(), why));
    match &eff.target {
        Target::Stat(StatKey::ElemNc(e)) => {
            element(cx, eff, eref, line, e.damage_type(), false, terms, raw);
        }
        Target::Stat(k) => {
            let slot = SlotRef::Fixed(k.index() as u16);
            match k.meta().aggregate {
                wfd_model::Aggregate::Max => {
                    for t in terms {
                        if !t.vars.is_empty() || !t.statics.is_empty() {
                            unsupported(raw, "dynamic or static term on a max row");
                        } else {
                            raw.max_entries.push((k.index() as u16, t.coef));
                        }
                    }
                }
                _ => push_terms(slot, eref, terms, raw),
            }
        }
        Target::VulnAdd => {
            let Some(mask) = &eff.vuln else {
                unsupported(raw, "vuln_add without a mask");
                return;
            };
            let types: Vec<DamageType> = match &mask.types {
                TypeSel::Set(s) => s.iter_types().collect(),
                TypeSel::Param(k) => match param_type(cx.src, k) {
                    Some(t) => vec![t],
                    None => {
                        unsupported(raw, "vulnerability type parameter missing");
                        return;
                    }
                },
            };
            let layers = mask.layers & eff.scope.layers;
            for l in wfd_model::Layer::ALL {
                if !layers.has(*l) {
                    continue;
                }
                for t in &types {
                    let k = StatKey::VulnAdd(LayerType { layer: *l, ty: *t });
                    push_terms(SlotRef::Fixed(k.index() as u16), eref, terms.clone(), raw);
                }
            }
        }
        Target::Element(sel) => {
            let (ty, weakness) = match sel {
                ElemSel::Type(t) => (*t, false),
                ElemSel::TargetWeakness => (DamageType::TRU, true),
                ElemSel::Param(k) => match param_type(cx.src, k) {
                    Some(t) => (t, false),
                    None => {
                        unsupported(raw, "element parameter missing");
                        return;
                    }
                },
            };
            element(cx, eff, eref, line, ty, weakness, terms, raw);
        }
        Target::Faction(sel) => {
            // 01 §4.15, D-008: a bane applies when the target's faction takes that faction's bonuses.
            let target = env.b.rules.factions.get(env.enemy.faction.idx());
            let applies = match sel {
                FactionSel::Any => true,
                FactionSel::Of(slugs) => target.is_some_and(|f| {
                    slugs.iter().any(|s| {
                        env.b
                            .rules
                            .factions
                            .iter()
                            .find(|x| &x.slug == s)
                            .is_some_and(|x| f.bane_of.contains(&x.id))
                    })
                }),
            };
            if applies {
                push_terms(
                    SlotRef::Fixed(StatKey::Faction.index() as u16),
                    eref,
                    terms,
                    raw,
                );
            }
        }
        Target::Mult(g) => {
            let Some((gi, _)) = mult_group(env, g) else {
                unsupported(raw, "unknown multiplier group");
                return;
            };
            let Some(n) = env
                .mult_slots
                .groups
                .iter()
                .position(|x| x.idx() == gi)
                .and_then(|n| u8::try_from(n).ok())
                .and_then(wfd_model::MultSlot::new)
            else {
                unsupported(raw, "multiplier group without a mult slot");
                return;
            };
            push_terms(
                SlotRef::Fixed(StatKey::Mult(n).index() as u16),
                eref,
                terms,
                raw,
            );
        }
        Target::Mechanic(m) => mechanic(cx, m, eref, terms, raw),
    }
}

fn push_terms(slot: SlotRef, eref: EffectRef, terms: Poly, raw: &mut Raw) {
    for t in terms {
        if !t.statics.is_empty() {
            let mut statics = t.statics.into_iter();
            let per = statics.next().unwrap_or(Per::Strength);
            raw.statics.push(RawStatic {
                slot: slot.clone(),
                per,
                more: statics.collect(),
                value: t.coef,
                vars: t.vars,
                source: eref,
            });
        } else if t.vars.is_empty() {
            raw.entries.push((slot.clone(), t.coef));
        } else {
            raw.coeffs.push(RawCoeff {
                slot: slot.clone(),
                coef: t.coef,
                vars: t.vars,
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn element(
    cx: &EffCx<'_, '_>,
    eff: &EffectDef,
    eref: EffectRef,
    line: u8,
    ty: DamageType,
    weakness: bool,
    terms: Poly,
    raw: &mut Raw,
) {
    let order = if weakness || matches!(eff.target, Target::Stat(_)) {
        ElemOrder::NonCombining
    } else {
        eff.order.unwrap_or_else(|| default_order(cx.src.kind, ty))
    };
    // 04 §4.2 `dot_scaling`, 03 §9.3 default: true, false for `target_weakness` (DC-11).
    let dot_scaling = eff.dot_scaling.unwrap_or(!weakness);
    let mut value = 0.0;
    for mut t in terms {
        // An element value cannot wait for a finalizer (an `ElemEntry` holds a number): its static scalars take the
        // count known now, else this source's own (a shard counts itself, 01 §4.10.2).
        if !t.statics.is_empty() && t.statics.iter().all(|p| !matches!(p, Per::Resolved { .. })) {
            let mut f = 1.0;
            for p in &t.statics {
                f *= static_count(cx, p).unwrap_or(0.0);
            }
            t.coef *= f;
            t.statics.clear();
        }
        if !t.vars.is_empty() || !t.statics.is_empty() {
            let combining = !weakness
                && crate::elements::hcet_index(ty).is_some()
                && !matches!(order, ElemOrder::NonCombining);
            match NcElem::from_damage_type(ty) {
                Some(nc) if !combining && !weakness && t.statics.is_empty() => {
                    raw.coeffs.push(RawCoeff {
                        slot: SlotRef::Fixed(StatKey::ElemNc(nc).index() as u16),
                        coef: t.coef,
                        vars: t.vars,
                    });
                }
                _ => raw.unsupported.push((
                    cx.key.clone(),
                    "element contribution with a dynamic or unresolved static value (01 E-1.14)",
                )),
            }
        } else {
            value += t.coef;
        }
    }
    if value != 0.0 {
        raw.elements.push(ElemEntry {
            order,
            line,
            ty,
            weakness,
            dot_scaling,
            value: to_fixed(value),
        });
    }
    let _ = eref;
}

/// The canonical text of a mechanic's signature (domain-model.md §10: one `mech.<n>` slot per distinct (kind, event,
/// status, exclusive group)): the compact JSON of its parameters, which name exactly those fields and the rest of the
/// kind's behaviour, so two effects share a slot only when their mechanics are identical.
pub fn signature(m: &Mechanic) -> MechSignature {
    MechSignature {
        kind: m.kind(),
        key: serde_json::to_string(m)
            .unwrap_or_default()
            .into_boxed_str(),
    }
}

fn mechanic(cx: &EffCx<'_, '_>, m: &Mechanic, eref: EffectRef, terms: Poly, raw: &mut Raw) {
    let env = cx.env;
    let mut m = m.clone();
    // Item parameters resolved at L1 (convert_damage `to = { param }`, Chromatic Blade).
    if let Mechanic::ConvertDamage(p) = &mut m
        && let ElemSel::Param(k) = &p.to
    {
        match param_type(cx.src, k) {
            Some(t) => p.to = ElemSel::Type(t),
            None => {
                raw.unsupported
                    .push((cx.key.clone(), "conversion parameter missing"));
                return;
            }
        }
    }
    let sig = signature(&m);
    let slot = match m.kind() {
        MechanicKind::ConvertDamage => None,
        MechanicKind::ExtraHit => Some(SlotRef::Xh(sig.clone())),
        _ => Some(SlotRef::Mech(sig.clone())),
    };
    if let Mechanic::CounterBonus(p) = &m {
        // 04 §5.4, §5.12; domain-model.md §12.2: `counter_bonus` is class (b) by its event: the counter at `max`
        // under `all_max` (a constant), 0 under `none`, a coefficient on `Counter(mech)` under `simulated` and for
        // counters without a maximum (04 §4.3 "Effects without a maximum").
        let applies = p
            .applies_to
            .as_deref()
            .map(|s| matches!(scope::applies(env, s, cx.attack, cx.a), ScopeRes::Yes))
            .unwrap_or(true);
        let stat = SlotRef::Fixed(p.stat.index() as u16);
        let max = p
            .max_rank
            .as_ref()
            .map(|c| {
                c.value(f64::from(p.max), cx.src.rank, cx.src.max_rank)
                    .round()
            })
            .unwrap_or(f64::from(p.max));
        match env.mode {
            ConditionMode::None => return,
            ConditionMode::AllMax if !p.unbounded => {
                if applies {
                    let scaled: Poly = terms
                        .into_iter()
                        .map(|mut t| {
                            t.coef *= max;
                            t
                        })
                        .collect();
                    push_terms(stat, eref, scaled, raw);
                }
                return;
            }
            _ => {
                if applies {
                    let counted: Poly = terms
                        .iter()
                        .cloned()
                        .map(|mut t| {
                            t.vars.push(RawVar::Counter(sig.clone()));
                            t
                        })
                        .collect();
                    push_terms(stat, eref, counted, raw);
                }
            }
        }
    }
    if let Some(s) = &slot {
        push_terms(s.clone(), eref, terms, raw);
    }
    raw.mechanics.push(RawMech {
        mechanic: m,
        slot,
        source: eref,
    });
}

/// Every source of the roles filter: whether an attack has a role of `roles` (empty = any).
pub fn has_any_role(attack: &wfd_model::Attack, roles: AttackRoles) -> bool {
    roles.is_empty() || attack.roles.intersects(roles)
}

/// The effects of a condition that compile to state (for tests and traces): the `Cond` conjunct list.
pub fn conjuncts(c: &Cond) -> SmallVec<[&Cond; 2]> {
    let mut out: SmallVec<[&Cond; 2]> = SmallVec::new();
    fn walk<'a>(c: &'a Cond, out: &mut SmallVec<[&'a Cond; 2]>) {
        match c {
            Cond::Always => {}
            Cond::All(v) => v.iter().for_each(|x| walk(x, out)),
            other => out.push(other),
        }
    }
    walk(c, &mut out);
    out
}
