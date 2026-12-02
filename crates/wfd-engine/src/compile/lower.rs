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
//! | `stat = k` | constant entry, dynamic [`Coeff`], or [`StaticTerm`] (L2 finalizer); on a `max` row one constant (`max_entries`) or one gated value (a gated-override `Coeff`) |
//! | `stat = "elem_nc.<t>"`, `element = …` | an [`ElemEntry`] (constant) or an `ElemStatic` (L2 finalizer); a dynamic non-combining term is a `Coeff` on `elem_nc.<t>`, a dynamic combining term a gated entry (`SparseContrib::gated_elements`, 01 E-1.14; T13b) |
//! | `stat = "vuln_add"` | one entry per (layer, type) of the `vuln` mask (05 E-5.19) |
//! | `faction = …` | the `faction` slot when the target's faction takes the bane (01 §4.15, D-008) |
//! | `mult = "<group>"` | the group's `mult.<n>` slot (domain-model.md §14) |
//! | `mechanic = …` | a [`MechanicInst`] on its `xh.<k>` / `mech.<n>` slot plus the magnitude |
//!
//! Per-instance scope parts (hit-outcome gates, instance flags, `pellet = extra_only`, kinds limited to DoT ticks or
//! extra hits, layer-limited scopes) are 0/1 state variables multiplied into every term (`compile::scope`). Static
//! scalars the lowering cannot know yet stay pending: [`StaticTerm`]s for stat terms and
//! [`crate::stats::ElemStatic`]s for element values, finalized at L2; a value that must be a number now (a `TableBy`
//! value or an uptime) never takes a default: indexed by the set count it is lowered per count (set members,
//! `CompiledItem.by_set_count`), indexed by the shard count or the build's Strength it is unsupported.
//!
//! Constructs without a carrier in the contributions are reported as unsupported (`Raw::unsupported`): L2 rejects the
//! build with `EngineError::UnsupportedMechanic`, L1 drops the term and marks the item `has_unknown`. They are
//! `Cond::Any`, `Cond::Attack` on a resolved stat, a combining element gated by a variable that is not a condition of
//! the table (a shot mark, a per-instance scope gate, `combo(n)`) or whose gated value also needs a static scalar (01
//! E-1.14: a combining element gated by conditions is a `gated_elements` entry, T13b), a dynamic `target_weakness`
//! value, a `max`-row term that is not one gated value, a constant part of a multi-stack class (b) value under `simulated`
//! (`compile::conditions`), a `TableBy` value or uptime indexed by an unknown shard count or Strength, and a `slide`
//! instance-flag gate until the evaluators read it ([`unread_gate`], R-T13d-1).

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

/// The static context of a build (L2 finalizers; L1 per set count): the set-piece counts, the shard counts and the
/// build's Strength, each `None` while unknown (L1 without a build).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StaticCtx {
    /// N_S per set (09 E-9.40); a set not listed has N_S = 0. `None` = unknown.
    pub sets: Option<SmallVec<[(wfd_model::SetId, u8); 4]>>,
    /// Equipped shards per colour ([`shard_index`] order; normal and Tauforged alike, 09 §9). `None` = unknown.
    pub shards: Option<[u8; 6]>,
    /// The build's own Strength under T-33 `derive` (1 + the build's `strength` sources, 04 E-4.10). Always `None`
    /// while lowering: L2's finalizers compute it after the `strength` slot is final.
    pub strength: Option<f64>,
}

impl StaticCtx {
    /// The static context of a build (L2): its set counts (`wfd_model::sets::set_counts`, 09 E-9.40) and shard
    /// counts; Strength is left to the finalizers.
    pub fn of(b: &Bundle, build: &wfd_model::Build) -> Self {
        StaticCtx {
            sets: Some(crate::compile::sets::counts(b, build)),
            shards: Some(crate::compile::shards::shard_counts(b, build)),
            strength: None,
        }
    }

    /// The context of one set at one count (L1 lowering of a set member per count).
    pub fn set_only(set: wfd_model::SetId, n: u8) -> Self {
        StaticCtx {
            sets: Some(SmallVec::from_elem((set, n), 1)),
            shards: None,
            strength: None,
        }
    }

    /// The count of a set (`None` while unknown).
    pub fn set_count(&self, set: wfd_model::SetId) -> Option<u8> {
        let sets = self.sets.as_ref()?;
        Some(
            sets.iter()
                .find(|(s, _)| *s == set)
                .map(|(_, n)| *n)
                .unwrap_or(0),
        )
    }

    /// The shard count of a colour list (`None` while unknown).
    pub fn shard_count(&self, colors: &[ShardColor]) -> Option<f64> {
        let shards = self.shards.as_ref()?;
        Some(
            colors
                .iter()
                .map(|c| f64::from(shards[shard_index(*c)]))
                .sum(),
        )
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

/// A gated combining element contribution before allocation (01 E-1.14; `stats::ElemGated` after [`finish`]). T13b.
#[derive(Debug, Clone, PartialEq)]
pub struct RawGatedElem {
    /// The entry with its value per unit of the gate.
    pub entry: ElemEntry,
    /// The gate variables; each must name a condition of the table (`Stacks`, `Switch`, `Target`).
    pub vars: SmallVec<[RawVar; 2]>,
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
    /// The pick's rank and the item's maximum rank (09 E-9.13; `MechanicInst.rank`). Addition of T16 (R-T14-2).
    pub rank: Option<(u8, u8)>,
}

/// The lowered contribution of one source to one attack, before allocation.
#[derive(Debug, Clone, Default)]
pub struct Raw {
    /// Constants on summed rows (model units) with the effect that produced each.
    pub entries: Vec<(SlotRef, f64, EffectRef)>,
    /// Constants on `max` rows (model units) with the effect that produced each.
    pub max_entries: Vec<(u16, f64, EffectRef)>,
    /// Dynamic terms.
    pub coeffs: Vec<RawCoeff>,
    /// Element entries (positions at L2).
    pub elements: Vec<ElemEntry>,
    /// Mechanics.
    pub mechanics: Vec<RawMech>,
    /// Static terms (L2 finalizers).
    pub statics: Vec<RawStatic>,
    /// Element values pending a static scalar (L2 finalizers).
    pub elem_statics: Vec<crate::stats::ElemStatic>,
    /// Combining element values gated by dynamic conditions (01 E-1.14; positions at L2). T13b.
    pub gated_elements: Vec<RawGatedElem>,
    /// Readers (domain-model.md §10).
    pub readers: SmallVec<[Reader; 1]>,
    /// Effects that produced the contribution.
    pub sources: SmallVec<[EffectRef; 4]>,
    /// The keys of `sources`, same order (error messages).
    pub keys: SmallVec<[EffectKey; 2]>,
    /// Constructs without a carrier: (effect, reason).
    pub unsupported: Vec<(EffectKey, &'static str)>,
    /// Members of `target_vuln` groups typed by a parameter, folded at L2 (R-T13-6; T13d).
    pub vuln_folds: Vec<RawVulnFold>,
}

/// A member of a `target_vuln` group whose type is an item parameter (R-T13-6; T13d, T23-R10), before allocation:
/// the term `coef · Π vars` of the group's factor on one additive slot `vuln_add.<ℓ>.<t>` of the chosen type, which
/// L2 multiplies by `1 + Σadd` of that slot ([`crate::stats::VulnFold`]).
#[derive(Debug, Clone, PartialEq)]
pub struct RawVulnFold {
    /// The multiplier group (`Rules.mult_groups` index).
    pub group: u16,
    /// `StatKey` index of the `vuln_add.<ℓ>.<t>` slot.
    pub slot: u16,
    /// The member's value (model units).
    pub coef: f64,
    /// Dynamic variables.
    pub vars: SmallVec<[RawVar; 2]>,
    /// The effect.
    pub source: EffectRef,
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
        for (s, _, _) in &self.entries {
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
        for g in &self.gated_elements {
            for v in &g.vars {
                var(v, &mut conds, &mut mech);
            }
        }
        for f in &self.vuln_folds {
            for v in &f.vars {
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
    for (s, v, e) in &raw.entries {
        match t.slot(s) {
            Some(i) => {
                let x = to_fixed(*v);
                add_entry(&mut out.entries, i, x);
                add_provenance(&mut out.provenance, i, *e, x);
            }
            None => missing.push((lost.clone(), "mechanic slot outside the L0 allocation")),
        }
    }
    for &(i, v, e) in &raw.max_entries {
        let x = to_fixed(v);
        match out.max_entries.iter_mut().find(|(s, _)| *s == i) {
            Some(m) => m.1 = m.1.max(x),
            None => out.max_entries.push((i, x)),
        }
        add_provenance(&mut out.provenance, i, e, x);
    }
    out.max_entries.sort_by_key(|e| e.0);
    'coeffs: for c in &raw.coeffs {
        let Some(slot) = t.slot(&c.slot) else {
            missing.push((lost.clone(), "mechanic slot outside the L0 allocation"));
            continue;
        };
        // The term's condition ids join the contribution only once every variable resolved: a dropped term leaves
        // no orphan condition (the pattern of the gated elements below; T13b's note, T13c).
        let mut vars: SmallVec<[StateVar; 2]> = SmallVec::new();
        let mut conds: SmallVec<[u16; 1]> = SmallVec::new();
        for v in &c.vars {
            match t.var(v, &mut conds) {
                Some(s) => vars.push(s),
                None => {
                    missing.push((lost.clone(), "condition outside the L0 allocation"));
                    continue 'coeffs;
                }
            }
        }
        for id in conds {
            push_sorted(&mut out.conditions, id);
        }
        out.coeffs.push(Coeff {
            slot,
            coef: c.coef,
            vars,
        });
    }
    out.elements.extend(raw.elements.iter().copied());
    out.elem_statics.extend(raw.elem_statics.iter().cloned());
    // 01 E-1.14: a gated combining element names the conditions of its gate; L3 recombines per gate state. A gate
    // variable that is not a condition of the table (a shot mark, a per-instance scope gate, a combo predicate) has
    // no gate id the evaluators could split: no carrier (T13b).
    'gated: for g in &raw.gated_elements {
        let mut conds: SmallVec<[u16; 2]> = SmallVec::new();
        for v in &g.vars {
            let c = match v {
                RawVar::Stacks(c) | RawVar::Switch(c) | RawVar::Target(_, c) => c,
                RawVar::Plain(_) | RawVar::Counter(_) => {
                    missing.push((
                        lost.clone(),
                        "element value gated by a variable that is not a condition (01 E-1.14)",
                    ));
                    continue 'gated;
                }
            };
            match t.cond_id(c) {
                Some(id) => {
                    if let Err(i) = conds.binary_search(&id) {
                        conds.insert(i, id);
                    }
                }
                None => {
                    missing.push((lost.clone(), "condition outside the L0 allocation"));
                    continue 'gated;
                }
            }
        }
        // The entry's condition ids join the contribution only once every gate variable resolved: a dropped entry
        // leaves no orphan condition (MAX_COND_VARS, the build's condition list).
        for &id in &conds {
            push_sorted(&mut out.conditions, id);
        }
        out.gated_elements.push(crate::stats::ElemGated {
            entry: g.entry,
            conds,
        });
    }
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
            rank: m.rank,
        });
    }
    'statics: for s in &raw.statics {
        let Some(slot) = t.slot(&s.slot) else {
            missing.push((lost.clone(), "mechanic slot outside the L0 allocation"));
            continue;
        };
        // As for the coefficients: no orphan condition from a dropped static term (T13c).
        let mut vars: SmallVec<[StateVar; 2]> = SmallVec::new();
        let mut conds: SmallVec<[u16; 1]> = SmallVec::new();
        for v in &s.vars {
            match t.var(v, &mut conds) {
                Some(x) => vars.push(x),
                None => {
                    missing.push((lost.clone(), "condition outside the L0 allocation"));
                    continue 'statics;
                }
            }
        }
        for id in conds {
            push_sorted(&mut out.conditions, id);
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
    'folds: for f in &raw.vuln_folds {
        let mut vars: SmallVec<[StateVar; 2]> = SmallVec::new();
        let mut conds: SmallVec<[u16; 1]> = SmallVec::new();
        for v in &f.vars {
            match t.var(v, &mut conds) {
                Some(x) => vars.push(x),
                None => {
                    missing.push((lost.clone(), "condition outside the L0 allocation"));
                    continue 'folds;
                }
            }
        }
        for id in conds {
            push_sorted(&mut out.conditions, id);
        }
        out.vuln_folds.push(crate::stats::VulnFold {
            group: f.group,
            slot: f.slot,
            coef: f.coef,
            vars,
            source: f.source,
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

/// Adds a per-effect row to `SparseContrib::provenance` (one row per (slot, effect), ascending): sums on summed rows,
/// the maximum on `max` rows.
pub fn add_provenance(
    rows: &mut SmallVec<[(u16, EffectRef, i64); 2]>,
    slot: u16,
    e: EffectRef,
    v: i64,
) {
    match rows.binary_search_by_key(&(slot, e), |r| (r.0, r.1)) {
        Ok(i) => {
            if crate::stats::slot_aggregate(usize::from(slot)) == wfd_model::Aggregate::Max {
                rows[i].2 = rows[i].2.max(v);
            } else {
                rows[i].2 += v;
            }
        }
        Err(i) => rows.insert(i, (slot, e, v)),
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
    // Static scope per attack (domain-model.md §11.1 `Scope`, 04 §4.3: gates are never assumed); the per-instance
    // parts are 0/1 gate variables multiplied into every term (domain-model.md §12.2 "gated per instance").
    let mut factor = 1.0;
    let vuln_target = matches!(
        eff.target,
        Target::VulnAdd | Target::Stat(StatKey::VulnAdd(_))
    );
    // The pick's rank evaluates the scope's rank rules (`hit.min_distance_rank`, 09 E-9.13; T13d, T29-R7).
    let at_rank = scope::at_rank(&eff.scope, src.rank, src.max_rank);
    let scope_vars: SmallVec<[StateVar; 2]> =
        match scope::applies_with(env, &at_rank, cx.attack, a, vuln_target) {
            ScopeRes::No => return,
            r => r.vars().map(SmallVec::from_slice).unwrap_or_default(),
        };
    let mut gated_factors: SmallVec<[(f64, SmallVec<[StateVar; 2]>); 1]> = SmallVec::new();
    for sf in &eff.scope_factor {
        let when = scope::at_rank(&sf.when, src.rank, src.max_rank);
        match scope::applies(env, &when, cx.attack, a) {
            ScopeRes::Yes => factor *= sf.factor,
            ScopeRes::Gated(v) => gated_factors.push((sf.factor, v)),
            ScopeRes::No => {}
        }
    }
    // R-T13d-1: a gate the evaluators cannot read yet fails the build rather than giving EV and MC different values.
    if unread_gate(&scope_vars) || gated_factors.iter().any(|(_, v)| unread_gate(v)) {
        raw.unsupported.push((cx.key.clone(), SLIDE_GATE_UNREAD));
        return;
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
    // A scope factor on a per-instance sub-scope: v·(1 + (f − 1)·gate).
    for (f, v) in &gated_factors {
        if (*f - 1.0).abs() > 0.0 {
            let extra: Poly = poly
                .iter()
                .cloned()
                .map(|mut m| {
                    m.coef *= f - 1.0;
                    m.vars.extend(v.iter().map(|x| RawVar::Plain(*x)));
                    m
                })
                .collect();
            poly.extend(extra);
        }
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
    let uptime = match uptime_of(cx, eff) {
        Ok(u) => u,
        Err(why) => {
            raw.unsupported.push((cx.key.clone(), why));
            return;
        }
    };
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
        nonlinear: nonlinear_target(env, &eff.target) || combining_element_target(cx, eff),
        composition: composition_target(&eff.target),
        timing: timing_target(&eff.target),
        target_count: matches!(&eff.target, Target::Stat(k) if k.is_target_state_count()),
        uptime,
    });
    let (count, presence, presence_unsupported) = match fin {
        Factor::Off => return,
        Factor::Unsupported(why) => {
            raw.unsupported.push((cx.key.clone(), why));
            return;
        }
        Factor::On {
            count,
            presence,
            presence_unsupported,
        } => (count, presence, presence_unsupported),
    };
    let mut terms: Poly = SmallVec::new();
    for m in poly {
        let f: &FactorTerm = if m.stack {
            &count
        } else {
            if let Some(why) = presence_unsupported {
                raw.unsupported.push((cx.key.clone(), why));
                return;
            }
            &presence
        };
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
    // Readers (domain-model.md §10) of the effect as compiled: only a dynamic use reads an outcome (the per-instance
    // scope gates read theirs in every mode, `effect_readers`).
    let dynamic = terms.iter().any(|t| !t.vars.is_empty());
    let nonneg = terms.iter().all(|t| t.coef >= 0.0);
    crate::compile::monotone::effect_readers(eff, eref, dynamic, nonneg, &mut raw.readers);
    if !scope_vars.is_empty() {
        for t in &mut terms {
            t.vars.extend(scope_vars.iter().map(|v| RawVar::Plain(*v)));
        }
    }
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
        Target::Stat(
            StatKey::VulnAdd(_)
            | StatKey::StripAbility
            | StatKey::StripAbilitySf
            | StatKey::StripPoints,
        ) => true,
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

/// A combining element target (01 §4.10.1: a primary element at a combine position): its presence decides the pairing
/// (E-1.8), so a partial uptime or a threshold predicate is a gate of the composition (01 E-1.14: never the point value
/// `u_e·v·m_e`; 08 §5.10), as for the nonlinear uses of [`nonlinear_target`]. T13b.
fn combining_element_target(cx: &EffCx<'_, '_>, eff: &EffectDef) -> bool {
    let Target::Element(sel) = &eff.target else {
        return false;
    };
    let ty = match sel {
        ElemSel::Type(t) => *t,
        ElemSel::TargetWeakness => return false,
        ElemSel::Param(k) => match param_type(cx.src, k) {
            Some(t) => t,
            None => return false,
        },
    };
    crate::elements::hcet_index(ty).is_some()
        && !matches!(
            eff.order.unwrap_or_else(|| default_order(cx.src.kind, ty)),
            ElemOrder::NonCombining
        )
}

/// A contribution to the composition ST-2/ST-3 (01 E-1.14 `S`: element contributions of 01 §4.10, combining or not,
/// P_t entries `phys.*`, Phoenix Talons; the rows `resolve::point` folds per gate): a partial uptime there is a
/// nonlinear use (04 §4.3 second item, 08 §5.10). T13c.
fn composition_target(t: &Target) -> bool {
    is_element_target(t) || matches!(t, Target::Stat(StatKey::Phys(_) | StatKey::PhoenixTalons))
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

/// The default uptime u_e = on/period of an effect (`EffectDef.uptime`, 04 §4.3) with its on-time and period
/// (`Ok(None)` without one). Both must be numbers now: a value indexed by the set count is lowered per count (set
/// members, `CompiledItem.by_set_count`); one that needs an unknown static scalar is an error, never a default.
fn uptime_of(cx: &EffCx<'_, '_>, eff: &EffectDef) -> Result<Option<(f64, f64)>, &'static str> {
    let Some(u) = eff.uptime.as_ref() else {
        return Ok(None);
    };
    let on = scalar_value(cx, &u.on)?;
    let period = scalar_value(cx, &u.period)?;
    Ok(Some((on, period)))
}

/// A value expression that must be a plain number now (uptimes).
fn scalar_value(cx: &EffCx<'_, '_>, v: &ValueExpr) -> Result<f64, &'static str> {
    let p = value_poly(cx, v)?;
    let mut s = 0.0;
    for m in p {
        if !m.statics.is_empty() || !m.vars.is_empty() || m.stack {
            return Err("an uptime that is not a number before L2 (a static or dynamic scalar)");
        }
        s += m.coef;
    }
    Ok(s)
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
            let n = static_count(cx, scalar)?;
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
        // The count of a set bonus being lowered; a source outside every set has no pieces (09 E-9.40); a member
        // takes its set's count from the context.
        Per::SetPiece => match (src.set_count, src.record.and_then(|r| r.set)) {
            (Some(n), _) => Some(f64::from(n)),
            (None, None) => Some(0.0),
            (None, Some(set)) => cx.ctx?.set_count(set).map(f64::from),
        },
        Per::ShardCount(colors) => cx.ctx?.shard_count(colors),
        _ => None,
    }
}

/// A static count that must be a number now (a `TableBy` index). Never a default (contract review of T06): a set
/// member is lowered once per set count (`CompiledItem.by_set_count`), so its count is known; the shard count and the
/// build's Strength under T-33 `derive` are known only at L2, where no table can be re-evaluated.
fn static_count(cx: &EffCx<'_, '_>, p: &Per) -> Result<f64, &'static str> {
    if let Some(x) = static_now(cx, p) {
        return Ok(x);
    }
    Err(match p {
        Per::SetPiece => "a table or uptime indexed by the set count without the count",
        Per::ShardCount(_) => "a table or uptime indexed by the shard count (known only at L2)",
        Per::Strength => {
            "a table or uptime indexed by the build's Strength under T-33 derive (known only at L2)"
        }
        _ => "a table or uptime indexed by a scalar that is not a static count",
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
            // 04 §3.1: an attack of another compression mode, or one marked "Doesn't Work", takes nothing from this
            // term (eff_a = 0): the monomial is dropped, so it names no condition and no L2 static (T13d, T23-R6).
            Some(x) if x == 0.0 && matches!(p, Per::CompressionEff(_)) => {}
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
                wfd_model::Aggregate::Max => max_row(cx, k.index() as u16, eref, terms, raw),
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
            let Some((gi, def)) = mult_group(env, g) else {
                unsupported(raw, "unknown multiplier group");
                return;
            };
            // A `target_vuln` group whose type is the source's parameter (R-T13-6; T13d, T23-R10): the `mult.<n>`
            // slot holds one factor per group and L3 one type set per group (`MultGroupDef.vuln`), so the member is
            // carried as a fold of the factor into the additive slots `vuln_add.<ℓ>.<t>` of the chosen type t,
            // `(1 + Σadd)·x`, which L2 completes once Σadd is final (05 E-5.19: V = (1 + Σadd)·Π(1 + x_g), so
            // `1 + Σadd + (1 + Σadd)·x` times the other groups is the same product; `compile::build::finalize`).
            if let Some(mask) = &def.vuln
                && let TypeSel::Param(k) = &mask.types
            {
                let Some(t) = param_type(cx.src, k) else {
                    unsupported(raw, "target_vuln parameter missing");
                    return;
                };
                for l in wfd_model::Layer::ALL {
                    if !mask.layers.has(*l) {
                        continue;
                    }
                    let slot = StatKey::VulnAdd(LayerType { layer: *l, ty: t }).index() as u16;
                    for m in terms.iter() {
                        if !m.statics.is_empty() {
                            unsupported(raw, "target_vuln parameter member with a static scalar");
                            return;
                        }
                    }
                    for m in terms.iter() {
                        raw.vuln_folds.push(RawVulnFold {
                            group: u16::try_from(gi).unwrap_or(u16::MAX),
                            slot,
                            coef: m.coef,
                            vars: m.vars.clone(),
                            source: eref,
                        });
                    }
                }
                return;
            }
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

/// The terms of one effect on a `max` row (domain-model.md §10 aggregate `max`): the effect's value is one number, so
/// its constant monomials are summed into one `max_entries` value; a gated value (Gotva Prime's `cc_set` 3.0 while its
/// `on_any_status` stack is up, §16.13) is one monomial whose variables are all 0/1 indicators, kept as a coefficient
/// or a static term on the row (a gated override, `stats::Coeff`). Anything else (a constant part plus a gated part, a
/// count variable) has no `max` semantics and is unsupported.
fn max_row(cx: &EffCx<'_, '_>, slot: u16, eref: EffectRef, terms: Poly, raw: &mut Raw) {
    let (consts, gated): (Poly, Poly) = terms
        .into_iter()
        .partition(|t| t.vars.is_empty() && t.statics.is_empty());
    if gated.is_empty() {
        let v: f64 = consts.iter().map(|t| t.coef).sum();
        raw.max_entries.push((slot, v, eref));
        return;
    }
    let one_gate = consts.is_empty()
        && gated.len() == 1
        && gated[0].coef >= 0.0
        && gated[0].vars.iter().all(indicator);
    if !one_gate {
        raw.unsupported.push((
            cx.key.clone(),
            "a max-row value that is not one constant or one gated value",
        ));
        return;
    }
    push_terms(SlotRef::Fixed(slot), eref, gated, raw);
}

/// Whether a raw variable is a 0/1 indicator (a single-stack condition, a switch, a threshold predicate, a shot mark
/// or a per-instance gate).
fn indicator(v: &RawVar) -> bool {
    match v {
        RawVar::Plain(s) | RawVar::Target(s, _) => s.is_indicator(),
        RawVar::Switch(_) => true,
        RawVar::Stacks(c) => match &c.kind {
            conditions::CondKind::Stacks(sc) => sc.stacks.as_ref().is_none_or(|m| m.max <= 1),
            _ => false,
        },
        RawVar::Counter(_) => false,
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
            raw.entries.push((slot.clone(), t.coef, eref));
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
    let combining = !weakness
        && crate::elements::hcet_index(ty).is_some()
        && !matches!(order, ElemOrder::NonCombining);
    let template = ElemEntry {
        order,
        line,
        ty,
        weakness,
        dot_scaling,
        value: 0,
    };
    let mut value = 0.0;
    for t in terms {
        if !t.vars.is_empty() {
            // A dynamic non-combining value is a coefficient on `elem_nc.<t>` (statics finalized into one at L2); a
            // dynamic combining value is a gated entry whose positions L2 fixes and L3 recombines per gate state (01
            // E-1.14, T13b). A dynamic `target_weakness` value has no carrier (its type is chosen per layer).
            match NcElem::from_damage_type(ty) {
                Some(nc) if !combining && !weakness => {
                    let slot = SlotRef::Fixed(StatKey::ElemNc(nc).index() as u16);
                    push_terms(slot, eref, SmallVec::from_elem(t, 1), raw);
                }
                _ if combining && t.statics.is_empty() => {
                    raw.gated_elements.push(RawGatedElem {
                        entry: ElemEntry {
                            value: to_fixed(t.coef),
                            ..template
                        },
                        vars: t.vars,
                    });
                }
                _ if combining => raw.unsupported.push((
                    cx.key.clone(),
                    "gated element value that also needs a static scalar (01 E-1.14)",
                )),
                _ => raw.unsupported.push((
                    cx.key.clone(),
                    "element contribution with a dynamic value (01 E-1.14)",
                )),
            }
        } else if !t.statics.is_empty() {
            // A value that needs a static scalar of the build (shard count, set count, the build's Strength under
            // T-33 `derive`): an `ElemEntry` holds a number, so it waits for L2's finalizers (never a default).
            raw.elem_statics.push(crate::stats::ElemStatic {
                entry: template,
                value: t.coef,
                per: t.statics.iter().cloned().collect(),
                source: eref,
            });
        } else {
            value += t.coef;
        }
    }
    if value != 0.0 {
        raw.elements.push(ElemEntry {
            value: to_fixed(value),
            ..template
        });
    }
}

/// The signature of a mechanic's `mech.<n>` / `xh.<k>` slot: the kind and the compact JSON of all its parameters, so
/// two effects share a slot only when their mechanics are identical. domain-model.md §10 words the slot as one per
/// distinct (kind, event, status, exclusive group); the parameters include those fields and the rest of the kind's
/// behaviour (chance rules, limits), which a shared magnitude slot must not mix (deviation recorded for T41,
/// CONTRACTS.md T06; `MechSignature`).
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
    // Item parameters resolved at L1 (`extra_hit` `element = { param }`, Resupply: 04 §6.1; T13d, T25-R4), before
    // the signature, so two choices never share a slot.
    if let Mechanic::ExtraHit(p) = &mut m
        && let Some(k) = p.element_param.take()
    {
        match param_type(cx.src, &k) {
            Some(t) => p.element = t,
            None => {
                raw.unsupported
                    .push((cx.key.clone(), "extra-hit element parameter missing"));
                return;
            }
        }
    }
    // The slot's signature is taken with the per-rank rules as authored, so every rank of one item shares one
    // `mech.<n>` slot in the L0 allocation (N_MECH, T23-R2); the instance carries the value at the pick's rank (09
    // E-9.13: Secondary Cryogenic's `count` 1 / 1 / 2 / 2 / 3 / 3; T13d, T23-R7).
    let sig = signature(&m);
    if let Mechanic::ProcOnEvent(p) = &mut m
        && let Some(c) = p.count_rank.take()
    {
        let n = c
            .value(f64::from(p.count), cx.src.rank, cx.src.max_rank)
            .round();
        p.count = if n >= f64::from(u8::MAX) {
            u8::MAX
        } else {
            n.max(1.0) as u8
        };
    }
    let slot = match m.kind() {
        MechanicKind::ConvertDamage => None,
        MechanicKind::ExtraHit => Some(SlotRef::Xh(sig.clone())),
        _ => Some(SlotRef::Mech(sig.clone())),
    };
    if let Mechanic::CounterBonus(p) = &m {
        // 04 §5.4, §5.12; domain-model.md §12.2: `counter_bonus` is class (b) by its event: the counter at `max`
        // under `all_max` (a constant), 0 under `none`, a coefficient on `Counter(mech)` under `simulated` and for
        // counters without a maximum (04 §4.3 "Effects without a maximum").
        // `applies_to` is a scope: static per attack, per-instance parts as gate variables; its rank rules at the
        // pick's rank like an effect scope (`hit.min_distance_rank`, 09 E-9.13; T13d review).
        let gate: Option<SmallVec<[StateVar; 2]>> = match p.applies_to.as_deref() {
            None => Some(SmallVec::new()),
            Some(sc) => {
                let sc = scope::at_rank(sc, cx.src.rank, cx.src.max_rank);
                scope::applies(env, &sc, cx.attack, cx.a)
                    .vars()
                    .map(SmallVec::from_slice)
            }
        };
        if gate.as_deref().is_some_and(unread_gate) {
            // R-T13d-1 (see [`unread_gate`]).
            raw.unsupported.push((cx.key.clone(), SLIDE_GATE_UNREAD));
            return;
        }
        let applies = gate.is_some();
        let gate_vars = || {
            gate.iter()
                .flatten()
                .map(|v| RawVar::Plain(*v))
                .collect::<SmallVec<[RawVar; 2]>>()
        };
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
                            t.vars.extend(gate_vars());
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
                            t.vars.extend(gate_vars());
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
        rank: Some((cx.src.rank, cx.src.max_rank)),
    });
}

/// The reason of [`unread_gate`] (`Raw::unsupported`).
pub const SLIDE_GATE_UNREAD: &str =
    "a `slide` instance-flag gate: the EV and MC evaluators do not read it yet (R-T13d-1)";

/// Whether per-instance gate variables hold one that the evaluators cannot read yet: the `slide` instance flag (07
/// §7.5, T22-R6). The scope lowers it to `StateVar::InstanceFlag(SLIDE)` and the melee schedule marks slide strikes
/// (`schedule::melee::instance_flags`), but the EV kernel (`ev/kernel.rs`) and MC (`mc/live.rs`) map only `tennokai`
/// from the record flags: EV would read 1 and MC 0 on every instance. Until both read
/// `schedule::melee::instance_flags`, such an effect is unsupported (L2 fails the build, L1 marks the pick
/// `has_unknown`); R-T13d-1 removes this guard with the evaluator change. Addition, CONTRACTS.md T13d (review fixes).
pub fn unread_gate(vars: &[StateVar]) -> bool {
    vars.iter().any(
        |v| matches!(v, StateVar::InstanceFlag(f) if f.contains(wfd_model::InstanceFlags::SLIDE)),
    )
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
