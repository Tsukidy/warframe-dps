//! L1: one candidate pick compiled in a scenario (engine.md §3; domain-model.md §18, §12.2 T-02 table). Built by
//! `Engine::compile_pick`. Per-rank values of effect values, stack caps, durations and chances are 09 E-9.13 through
//! `wfd_model::RankCurve::value` (the one evaluator, also used by `wfd-data` for TV-09-06; contract review API-16).
//! A conditional effect that stays dynamic contributes the id of its `CompiledCondition` (`compile::conditions`) to
//! `SparseContrib.conditions` and its coefficients on `StateVar::CondStacks(id)` / `StateVar::Switch(id)` (contract
//! review ENG-2). Owner: T06.

use smallvec::SmallVec;
use wfd_model::SetId;

use crate::compile::monotone::Reader;
use crate::stats::{SparseContrib, StatMask};

/// One item (or pick) compiled for the objective attacks of a scenario (domain-model.md §18).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompiledItem {
    /// One contribution per build attack (scope resolved per attack, `CompiledBuild.attacks` order).
    pub per_attack: SmallVec<[SparseContrib; 2]>,
    /// Mod drain at the picked rank (09 §5).
    pub drain: i8,
    /// Incompatibility bits within the candidate pool (09 §4, D-093).
    pub incompat_mask: u64,
    /// Set membership (09 E-9.40).
    pub set: Option<SetId>,
    /// Slots this item can change (dominance, relevance).
    pub touched: StatMask,
    /// Touches an `Unknown` slot: a composition candidate (optimizer.md §3).
    pub has_unknown: bool,
    /// Readers the item holds (crit-tier, proc, schedule-mark or resolved-stat readers, domain-model.md §10), which
    /// `monotone_classes` turns into slot downgrades. Addition to domain-model.md §18 (CONTRACTS.md T02a).
    pub readers: SmallVec<[Reader; 1]>,
}

use wfd_model::{Bundle, ItemKind, Monotone, Pick, StatKey, Toggles, Weapon};

use crate::compile::lower::{self, Source, SrcKind, StaticCtx};
use crate::compile::scenario::CompiledScenario;

/// The sources of one pick (an item at its rank with its parameters, a riven's traits, an Incarnon perk of the
/// weapon's line); modular parts and the progenitor element have none (they are assembled at L0, T13).
pub fn pick_sources<'b>(
    b: &'b Bundle,
    w: &'b Weapon,
    pick: &Pick,
    toggles: &Toggles,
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
        Pick::Riven(r) => crate::compile::riven::riven_sources(b, r),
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
        Pick::Stance { item, .. } => item_src(*item, None, Some(SrcKind::Mod))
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

/// L1 (domain-model.md §18): one pick lowered for every build attack of the scenario, its ids resolved against the
/// scenario's condition table and mechanic slots. Static scalars that need the build (set pieces, shard counts, the
/// build's Strength under T-33 `derive`, resolved stats) stay [`crate::stats::StaticTerm`]s; a value that must be a
/// number now (an uptime or a table indexed by a static scalar, a shard's own element) takes the count of this pick
/// alone. `incompat_mask` is 0 here: the bits are positions in the optimizer's pool, which builds them (T32).
/// `has_unknown` is set when the item touches an `Unknown` slot of the scenario, adds element contributions (the
/// composition), or holds a construct the contributions cannot carry.
pub fn compile_pick(b: &Bundle, cs: &CompiledScenario, pick: &Pick) -> CompiledItem {
    compile_pick_ctx(b, cs, pick, None, 1.0).0
}

/// [`compile_pick`] with a static context (L2) and a set member scale; also returns the constructs that could not be
/// lowered (effect, reason).
pub fn compile_pick_ctx(
    b: &Bundle,
    cs: &CompiledScenario,
    pick: &Pick,
    ctx: Option<&StaticCtx>,
    member_scale: f64,
) -> (CompiledItem, Vec<(wfd_model::EffectKey, &'static str)>) {
    let attacks = cs.build_attacks();
    let env = cs.env(b, &attacks);
    let mut item = CompiledItem {
        per_attack: attacks.iter().map(|_| SparseContrib::default()).collect(),
        ..CompiledItem::default()
    };
    let mut missing = Vec::new();
    let mut record = None;
    for mut src in pick_sources(b, &cs.weapon.weapon, pick, &cs.toggles) {
        src.member_scale = member_scale;
        record = record.or(src.record);
        let raws = lower::lower_source(&env, &src, ctx);
        for (k, raw) in raws.iter().enumerate() {
            for r in &raw.readers {
                if !item.readers.contains(r) {
                    item.readers.push(*r);
                }
            }
            let (c, m) = lower::finish(raw, cs.tables());
            missing.extend(m);
            if let Some(dst) = item.per_attack.get_mut(k) {
                merge(dst, &c);
            }
        }
    }
    if let Some(r) = record {
        item.set = r.set;
        item.drain = match r.kind {
            ItemKind::WeaponMod { .. }
            | ItemKind::FrameMod { .. }
            | ItemKind::Aura
            | ItemKind::Stance { .. } => {
                drain_at(r.base_drain, pick_rank(pick).unwrap_or(r.max_rank))
            }
            _ => 0,
        };
    } else if let Pick::Riven(rv) = pick {
        item.drain = rv
            .drain
            .unwrap_or(b.rules.riven_formula.default_drain_at_max);
    }
    let mut touched = StatMask::EMPTY;
    let mut elements = false;
    for c in &item.per_attack {
        for &(s, _) in c.entries.iter().chain(c.max_entries.iter()) {
            mark(&mut touched, s);
        }
        for x in &c.coeffs {
            mark(&mut touched, x.slot);
        }
        for x in &c.statics {
            mark(&mut touched, x.slot);
        }
        for m in &c.mechanics {
            if let Some(s) = m.slot {
                mark(&mut touched, s);
            }
        }
        elements |= !c.elements.is_empty();
    }
    let unknown = (0..wfd_model::N_STATS).any(|i| {
        StatKey::from_index(i).is_some_and(|k| touched.contains(k))
            && cs.slot_class[i] == Monotone::Unknown
    });
    item.touched = touched;
    item.has_unknown = unknown || elements || !missing.is_empty();
    (item, missing)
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
    dst.mechanics.extend(c.mechanics.iter().cloned());
    dst.statics.extend(c.statics.iter().cloned());
    for &id in &c.conditions {
        if let Err(i) = dst.conditions.binary_search(&id) {
            dst.conditions.insert(i, id);
        }
    }
    dst.sources.extend(c.sources.iter().copied());
}
