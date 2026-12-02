//! L1: one candidate pick compiled in a scenario (engine.md §3; domain-model.md §18, §12.2 T-02 table). Built by
//! `Engine::compile_pick`. Per-rank values of effect values, stack caps, durations and chances are 09 E-9.13 through
//! `wfd_model::RankCurve::value` (the one evaluator, also used by `wfd-data` for TV-09-06; contract review API-16).
//! A conditional effect that stays dynamic contributes the id of its `CompiledCondition` (`compile::conditions`) to
//! `SparseContrib.conditions` and its coefficients on `StateVar::CondStacks(id)` / `StateVar::Switch(id)` (contract
//! review ENG-2). Owner: T06.

use smallvec::SmallVec;
use wfd_model::{EffectKey, SetId};

use crate::compile::monotone::Reader;
use crate::stats::{SparseContrib, StatMask};

/// One item (or pick) compiled for the objective attacks of a scenario (domain-model.md §18).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompiledItem {
    /// One contribution per build attack (scope resolved per attack, `CompiledBuild.attacks` order). For a set member
    /// with `by_set_count` variants this is the contribution at N_S = 1 (the member alone).
    pub per_attack: SmallVec<[SparseContrib; 2]>,
    /// Mod drain at the picked rank (09 §5).
    pub drain: i8,
    /// Incompatibility bits within the candidate pool (09 §4, D-093).
    pub incompat_mask: u64,
    /// Set membership (09 E-9.40).
    pub set: Option<SetId>,
    /// Slots this item can change (dominance, relevance), over `per_attack` and every `by_set_count` variant.
    pub touched: StatMask,
    /// Touches an `Unknown` slot: a composition candidate (optimizer.md §3). Also set for an item with element
    /// contributions, with `by_set_count` variants, or with an unsupported construct.
    pub has_unknown: bool,
    /// Readers the item holds (crit-tier, proc, schedule-mark or resolved-stat readers, domain-model.md §10), which
    /// `monotone_classes` turns into slot downgrades. Addition to domain-model.md §18 (CONTRACTS.md T02a).
    pub readers: SmallVec<[Reader; 1]>,
    /// The contributions of a set member at N_S = 2 ..= |members| (index n − 2) when they depend on the set count
    /// beyond `Per::SetPiece` terms (which stay `StaticTerm`s): the set's `member_scale` (Sacrificial, 04 §9) or a
    /// value or uptime indexed by `set_piece` (Mecha Empowered's mark uptime, domain-model.md §16.13). Empty for every
    /// other item. L2 takes the variant of the build's count (`compile::build::BuildSum::add`). Addition (CONTRACTS.md
    /// T06, review fixes).
    pub by_set_count: Vec<SetVariant>,
    /// The first effect of `per_attack` that the contributions cannot carry (`EngineError::UnsupportedMechanic` at
    /// L2); the term is dropped here and `has_unknown` is set. Addition (CONTRACTS.md T06, review fixes).
    pub unsupported: Option<EffectKey>,
}

/// The contribution of a set member at one set count (`CompiledItem::by_set_count`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SetVariant {
    /// One contribution per build attack.
    pub per_attack: SmallVec<[SparseContrib; 2]>,
    /// The first effect without a carrier at this count.
    pub unsupported: Option<EffectKey>,
}

impl CompiledItem {
    /// The contribution at set count `n` (the variant of `n` when the item has one, else `per_attack`) and its first
    /// unsupported effect.
    pub fn at_set_count(&self, n: u8) -> (&[SparseContrib], Option<&EffectKey>) {
        match usize::from(n)
            .checked_sub(2)
            .and_then(|i| self.by_set_count.get(i))
        {
            Some(v) => (&v.per_attack, v.unsupported.as_ref()),
            None => (&self.per_attack, self.unsupported.as_ref()),
        }
    }
}

use wfd_model::{Bundle, Item, ItemKind, Monotone, Pick, StatKey, Toggles, Weapon};

use crate::compile::lower::{self, Source, SrcKind, StaticCtx};
use crate::compile::scenario::CompiledScenario;

/// The sources of one pick (an item at its rank with its parameters, a riven's traits, an Incarnon perk of the
/// weapon's line); modular parts and the progenitor element have none (they are assembled at L0, T13). A stance is
/// lowered at its maximum rank (`Pick::Stance` carries no rank; L2 passes `Build.stance_rank`, [`pick_sources_ranked`]).
pub fn pick_sources<'b>(
    b: &'b Bundle,
    w: &'b Weapon,
    pick: &Pick,
    toggles: &Toggles,
) -> Vec<Source<'b>> {
    pick_sources_ranked(b, w, pick, toggles, None)
}

/// [`pick_sources`] with the rank of a stance (`Build.stance_rank`; `None` = maximum, 09 E-9.11).
pub fn pick_sources_ranked<'b>(
    b: &'b Bundle,
    w: &'b Weapon,
    pick: &Pick,
    toggles: &Toggles,
    stance_rank: Option<u8>,
) -> Vec<Source<'b>> {
    let strength = crate::compile::scenario::self_strength(toggles);
    let item_src =
        |id: wfd_model::ItemId, rank: Option<u8>, kind: Option<SrcKind>| -> Option<Source<'b>> {
            let item = b.items.get(id.idx())?;
            let kind = kind.unwrap_or(match item.kind {
                ItemKind::WeaponArcane { .. } => SrcKind::WeaponArcane,
                ItemKind::FrameArcane => SrcKind::FrameArcane,
                ItemKind::IncarnonPerk { .. } => SrcKind::Perk,
                ItemKind::FrameMod { .. } | ItemKind::Aura => SrcKind::FrameMod,
                ItemKind::Shard { .. } => SrcKind::Shard(None),
                ItemKind::Buff { .. } => SrcKind::Buff,
                ItemKind::CustomStat { .. } => SrcKind::Custom,
                ItemKind::WeaponMod { .. } | ItemKind::Stance { .. } => SrcKind::Mod,
            });
            let mut s = Source::new(kind, item.id, item.unique_name.clone(), &item.effects);
            s.record = Some(item);
            s.rank = rank.unwrap_or(item.max_rank).min(item.max_rank);
            s.max_rank = item.max_rank;
            s.strength = strength;
            s.duration = toggles.ability_duration;
            Some(s)
        };
    match pick {
        Pick::Mod { item, rank, params } => {
            let mut v: Vec<Source<'b>> = item_src(*item, Some(*rank), None).into_iter().collect();
            for s in &mut v {
                s.params = params.iter().cloned().collect();
            }
            v
        }
        Pick::Riven(r) => {
            let mut v = crate::compile::riven::riven_sources(b, r);
            for s in &mut v {
                s.strength = strength;
                s.duration = toggles.ability_duration;
            }
            v
        }
        Pick::Arcane { item, rank } | Pick::FrameMod { item, rank } | Pick::Aura { item, rank } => {
            item_src(*item, Some(*rank), None).into_iter().collect()
        }
        Pick::Perk { tier, index } => w
            .incarnon
            .as_ref()
            .and_then(|inc| {
                inc.tiers
                    .get(usize::from(*tier).checked_sub(1)?)?
                    .get(usize::from(*index))
                    .copied()
            })
            .and_then(|id| item_src(id, None, Some(SrcKind::Perk)))
            .into_iter()
            .collect(),
        Pick::Shard { item, tauforged } => {
            let factor = match b.items.get(item.idx()).map(|i| &i.kind) {
                Some(ItemKind::Shard {
                    tauforged_factor, ..
                }) if *tauforged => Some(*tauforged_factor),
                _ => None,
            };
            item_src(*item, None, Some(SrcKind::Shard(factor)))
                .into_iter()
                .collect()
        }
        Pick::Stance { item, .. } => item_src(*item, stance_rank, Some(SrcKind::Mod))
            .into_iter()
            .collect(),
        Pick::KitgunParts { .. } | Pick::ZawParts { .. } | Pick::Progenitor { .. } => Vec::new(),
    }
}

/// 09 E-9.12: drain at rank r (`baseDrain + r`, or `baseDrain − r` for negative drains: auras and stances).
pub fn drain_at(base: i8, rank: u8) -> i8 {
    let r = i8::try_from(rank).unwrap_or(i8::MAX);
    if base >= 0 {
        base.saturating_add(r)
    } else {
        base.saturating_sub(r)
    }
}

/// 09 E-9.59: a riven's drain at its rank: the card's d_u when given (it is ξ(r_u) at the riven's own rank r_u),
/// else ξ0 + r with ξ0 = ξ(R) − R from the default ξ(8) = 18 (`RivenFormula.default_drain_at_max`), r the riven's
/// rank (default R).
pub fn riven_drain(b: &Bundle, r: &wfd_model::Riven) -> i8 {
    if let Some(d) = r.drain {
        return d;
    }
    let f = &b.rules.riven_formula;
    let max = i8::try_from(f.max_rank).unwrap_or(i8::MAX);
    let rank = i8::try_from(r.rank.unwrap_or(f.max_rank)).unwrap_or(max);
    f.default_drain_at_max
        .saturating_sub(max)
        .saturating_add(rank)
}

/// L1 (domain-model.md §18): one pick lowered for every build attack of the scenario, its ids resolved against the
/// scenario's condition table and mechanic slots. Static scalars that need the build (set pieces, shard counts, the
/// build's Strength under T-33 `derive`, resolved stats) stay [`crate::stats::StaticTerm`]s, and element values that
/// need one stay [`crate::stats::ElemStatic`]s; nothing takes a default count. A set member whose contribution
/// depends on its set's count beyond those terms is lowered once per count ([`CompiledItem::by_set_count`]).
/// `incompat_mask` is 0 here: the bits are positions in the optimizer's pool, which builds them (T32). `has_unknown`
/// is set when the item touches an `Unknown` slot of the scenario, adds element contributions (the composition), has
/// set-count variants, or holds a construct the contributions cannot carry (`unsupported`).
pub fn compile_pick(b: &Bundle, cs: &CompiledScenario, pick: &Pick) -> CompiledItem {
    compile_pick_ranked(b, cs, pick, None)
}

/// [`compile_pick`] with the stance rank of the build (`Build.stance_rank`, 09 E-9.11, E-9.12; `None` = maximum).
pub fn compile_pick_ranked(
    b: &Bundle,
    cs: &CompiledScenario,
    pick: &Pick,
    stance_rank: Option<u8>,
) -> CompiledItem {
    let record = pick_record(b, pick);
    let dependent = record.and_then(|r| r.set.filter(|_| set_dependent(b, r)));
    let base = match dependent {
        None => lower_pick(b, cs, pick, None, 1.0, stance_rank),
        Some(set) => lower_pick(
            b,
            cs,
            pick,
            Some(&StaticCtx::set_only(set, 1)),
            crate::compile::sets::member_scale_at(b, set, 1),
            stance_rank,
        ),
    };
    let mut item = CompiledItem {
        per_attack: base.per_attack,
        readers: base.readers,
        unsupported: base.missing.into_iter().next().map(|m| m.0),
        ..CompiledItem::default()
    };
    if let Some(set) = dependent {
        let n = b.sets.get(set.idx()).map(|d| d.members.len()).unwrap_or(0);
        for count in 2..=n {
            let count = u8::try_from(count).unwrap_or(u8::MAX);
            let v = lower_pick(
                b,
                cs,
                pick,
                Some(&StaticCtx::set_only(set, count)),
                crate::compile::sets::member_scale_at(b, set, count),
                stance_rank,
            );
            for r in v.readers {
                if !item.readers.contains(&r) {
                    item.readers.push(r);
                }
            }
            item.by_set_count.push(SetVariant {
                per_attack: v.per_attack,
                unsupported: v.missing.into_iter().next().map(|m| m.0),
            });
        }
    }
    if let Some(r) = record {
        item.set = r.set;
        item.drain = match r.kind {
            ItemKind::WeaponMod { .. } | ItemKind::FrameMod { .. } | ItemKind::Aura => {
                drain_at(r.base_drain, pick_rank(pick).unwrap_or(r.max_rank))
            }
            ItemKind::Stance { .. } => drain_at(
                r.base_drain,
                stance_rank.unwrap_or(r.max_rank).min(r.max_rank),
            ),
            _ => 0,
        };
    } else if let Pick::Riven(rv) = pick {
        item.drain = riven_drain(b, rv);
    }
    let mut touched = StatMask::EMPTY;
    let mut elements = false;
    let all = item
        .per_attack
        .iter()
        .chain(item.by_set_count.iter().flat_map(|v| v.per_attack.iter()));
    for c in all {
        for &(s, _) in c.entries.iter().chain(c.max_entries.iter()) {
            mark(&mut touched, s);
        }
        for x in &c.coeffs {
            mark(&mut touched, x.slot);
        }
        for x in &c.statics {
            mark(&mut touched, x.slot);
        }
        for x in &c.vuln_folds {
            mark(&mut touched, x.slot);
        }
        for m in &c.mechanics {
            if let Some(s) = m.slot {
                mark(&mut touched, s);
            }
        }
        elements |=
            !c.elements.is_empty() || !c.elem_statics.is_empty() || !c.gated_elements.is_empty();
    }
    let unknown = (0..wfd_model::N_STATS).any(|i| {
        StatKey::from_index(i).is_some_and(|k| touched.contains(k))
            && cs.slot_class[i] == Monotone::Unknown
    });
    let variant_unsupported = item.by_set_count.iter().any(|v| v.unsupported.is_some());
    item.touched = touched;
    item.has_unknown = unknown
        || elements
        || item.unsupported.is_some()
        || variant_unsupported
        || !item.by_set_count.is_empty();
    item
}

/// One lowering of a pick: per build attack, the readers and the constructs that could not be lowered.
pub(crate) struct Lowered {
    pub per_attack: SmallVec<[SparseContrib; 2]>,
    pub readers: SmallVec<[Reader; 1]>,
    pub missing: Vec<(EffectKey, &'static str)>,
}

/// Lowers a pick with an optional static context (a set member at one count) and member scale.
pub(crate) fn lower_pick(
    b: &Bundle,
    cs: &CompiledScenario,
    pick: &Pick,
    ctx: Option<&StaticCtx>,
    member_scale: f64,
    stance_rank: Option<u8>,
) -> Lowered {
    let attacks = cs.build_attacks();
    let env = cs.env(b, &attacks);
    let mut out = Lowered {
        per_attack: attacks.iter().map(|_| SparseContrib::default()).collect(),
        readers: SmallVec::new(),
        missing: Vec::new(),
    };
    for mut src in pick_sources_ranked(b, &cs.weapon.weapon, pick, &cs.toggles, stance_rank) {
        src.member_scale = member_scale;
        let raws = lower::lower_source(&env, &src, ctx);
        for (k, raw) in raws.iter().enumerate() {
            for r in &raw.readers {
                if !out.readers.contains(r) {
                    out.readers.push(*r);
                }
            }
            let (c, m) = lower::finish(raw, cs.tables());
            out.missing.extend(m);
            if let Some(dst) = out.per_attack.get_mut(k) {
                merge(dst, &c);
            }
        }
    }
    out
}

/// The bundle item of a pick (none for rivens and modular parts; the perk record for a perk).
pub(crate) fn pick_record<'b>(b: &'b Bundle, pick: &Pick) -> Option<&'b Item> {
    let id = match pick {
        Pick::Mod { item, .. }
        | Pick::Arcane { item, .. }
        | Pick::FrameMod { item, .. }
        | Pick::Aura { item, .. }
        | Pick::Shard { item, .. }
        | Pick::Stance { item, .. } => *item,
        _ => return None,
    };
    b.items.get(id.idx())
}

/// Whether a set member's contribution depends on its set's count beyond `Per::SetPiece` terms: the set has a
/// `member_scale`, or a value or uptime of the item is indexed by `set_piece` (a `TableBy`, which needs a number).
pub fn set_dependent(b: &Bundle, item: &Item) -> bool {
    let Some(set) = item.set else { return false };
    if b.sets
        .get(set.idx())
        .is_some_and(|d| d.member_scale.is_some())
    {
        return true;
    }
    item.effects.iter().any(|e| {
        reads_set_table(&e.value)
            || e.uptime
                .as_ref()
                .is_some_and(|u| reads_set_table(&u.on) || reads_set_table(&u.period))
    })
}

fn reads_set_table(v: &wfd_model::ValueExpr) -> bool {
    use wfd_model::ValueExpr;
    match v {
        ValueExpr::TableBy { scalar, .. } => matches!(scalar, wfd_model::Per::SetPiece),
        ValueExpr::Linear { base, .. } => reads_set_table(base),
        _ => false,
    }
}

fn pick_rank(p: &Pick) -> Option<u8> {
    match p {
        Pick::Mod { rank, .. }
        | Pick::Arcane { rank, .. }
        | Pick::FrameMod { rank, .. }
        | Pick::Aura { rank, .. } => Some(*rank),
        _ => None,
    }
}

fn mark(m: &mut StatMask, slot: u16) {
    if let Some(k) = StatKey::from_index(usize::from(slot)) {
        m.insert(k);
    }
}

/// Adds contribution `c` into `dst` (constants summed per slot, `max` rows by maximum, everything else appended;
/// condition ids kept ascending and distinct).
pub fn merge(dst: &mut SparseContrib, c: &SparseContrib) {
    for &(s, v) in &c.entries {
        lower::add_entry(&mut dst.entries, s, v);
    }
    for &(s, v) in &c.max_entries {
        match dst.max_entries.iter_mut().find(|e| e.0 == s) {
            Some(e) => e.1 = e.1.max(v),
            None => dst.max_entries.push((s, v)),
        }
    }
    dst.max_entries.sort_by_key(|e| e.0);
    dst.coeffs.extend(c.coeffs.iter().cloned());
    dst.elements.extend(c.elements.iter().copied());
    dst.elem_statics.extend(c.elem_statics.iter().cloned());
    dst.gated_elements.extend(c.gated_elements.iter().cloned());
    dst.mechanics.extend(c.mechanics.iter().cloned());
    dst.statics.extend(c.statics.iter().cloned());
    dst.vuln_folds.extend(c.vuln_folds.iter().cloned());
    for &id in &c.conditions {
        if let Err(i) = dst.conditions.binary_search(&id) {
            dst.conditions.insert(i, id);
        }
    }
    for &(s, e, v) in &c.provenance {
        lower::add_provenance(&mut dst.provenance, s, e, v);
    }
    dst.sources.extend(c.sources.iter().copied());
}
