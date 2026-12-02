//! The reference validator of pipeline.md §8.2 (stable keys unique, ids dense, references and effect targets exist),
//! run on every bundle before it is indexed: by `build.rs` on the embedded bundle (a broken data file fails the build,
//! not the user) and by [`crate::GameData`]'s constructors on JSON directories and user bundles. Shared with `build.rs`
//! (included with `#[path]`).

use crate::error::DataError;
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::{
    BuffInstance, Bundle, Caster, EffectDef, FrameLoadout, ItemId, ItemKind, ShardColor, Slot,
    StableKey, Target, UniqueName,
};

/// Checks `b`; every problem is one entry of [`DataError::Invalid`].
pub fn validate(b: &Bundle) -> Result<(), DataError> {
    let mut p: Vec<Box<str>> = Vec::new();
    let mut err = |s: String| p.push(s.into());

    // Stable keys: unique by key and by uniqueName; retired keys disjoint from live ones.
    let mut by_key: BTreeMap<StableKey, &UniqueName> = BTreeMap::new();
    let mut names: BTreeSet<&UniqueName> = BTreeSet::new();
    for (k, u) in &b.stable_keys {
        if by_key.insert(*k, u).is_some() {
            err(format!("stable key {k} appears twice"));
        }
        if !names.insert(u) {
            err(format!("uniqueName {u} has two stable keys"));
        }
    }
    for (k, u) in &b.retired_keys {
        if by_key.contains_key(k) {
            err(format!("retired key {k} ({u}) is also a live key"));
        }
    }

    // Records carry their key; a record's key names it in `stable_keys`.
    let mut record = |what: &str, k: StableKey, u: &UniqueName| match by_key.get(&k) {
        Some(un) if *un == u => {}
        Some(un) => err(format!("{what} {u}: key {k} names {un} in stable_keys")),
        None => err(format!("{what} {u}: key {k} missing from stable_keys")),
    };
    for w in &b.weapons {
        record("weapon", w.key, &w.unique_name);
    }
    for i in &b.items {
        record("item", i.key, &i.unique_name);
    }
    for e in &b.enemies {
        record("enemy", e.key, &e.unique_name);
    }
    for f in &b.frames {
        record("frame", f.key, &f.unique_name);
    }
    let m = &b.modular;
    for part in m.grips.iter().chain(&m.loaders).chain(&m.links) {
        record("modular part", part.key, &part.unique_name);
    }
    for c in &m.chambers {
        record("kitgun chamber", c.key, &c.unique_name);
    }
    for s in &m.strikes {
        record("zaw strike", s.key, &s.unique_name);
    }

    // Dense ids.
    macro_rules! dense {
        ($list:expr, $what:literal) => {
            for (i, r) in $list.iter().enumerate() {
                if r.id.idx() != i {
                    err(format!("{} at position {i} has id {}", $what, r.id.idx()));
                }
            }
        };
    }
    dense!(b.weapons, "weapon");
    dense!(b.items, "item");
    dense!(b.sets, "set");
    dense!(b.stances, "stance");
    dense!(b.combo_tables, "combo table");
    dense!(b.frames, "frame");
    dense!(b.enemies, "enemy");

    // References in range.
    let (nw, ni, ns, nst, nct, nf) = (
        b.weapons.len(),
        b.items.len(),
        b.sets.len(),
        b.stances.len(),
        b.combo_tables.len(),
        b.frames.len(),
    );
    let ntags = b.rules.tags.len();
    let groups: BTreeSet<&str> = b.rules.mult_groups.iter().map(|g| &*g.id).collect();
    let effects = |owner: &str, list: &[EffectDef], err: &mut dyn FnMut(String)| {
        for e in list {
            if let Target::Mult(g) = &e.target
                && !groups.contains(&**g)
            {
                err(format!(
                    "{owner}: effect {} targets unknown multiplier group {g}",
                    e.id
                ));
            }
        }
    };
    let mut err2 = |s: String| err(s);
    for i in &b.items {
        let owner = format!("item {}", i.unique_name);
        if i.set.is_some_and(|s| s.idx() >= ns) {
            err2(format!("{owner}: set out of range"));
        }
        if i.incompat.iter().any(|x| x.idx() >= ni) {
            err2(format!("{owner}: incompatible item out of range"));
        }
        if i.compat
            .weapons
            .iter()
            .chain(&i.compat.magazine_exempt)
            .any(|w| w.idx() >= nw)
        {
            err2(format!("{owner}: compat weapon out of range"));
        }
        if i.compat
            .tags
            .iter()
            .chain(&i.compat.forbid_tags)
            .chain(&i.compat.exalt_req)
            .any(|t| t.0 as usize >= ntags)
        {
            err2(format!("{owner}: compat tag out of range"));
        }
        if let ItemKind::Stance { stance } = i.kind
            && stance.idx() >= nst
        {
            err2(format!("{owner}: stance out of range"));
        }
        // A shard item is one colour and one bonus; the model has no bonus field, so the uniqueName
        // `wfd:shard/<colour>/<bonus>` (domain-model.md §2) is what ties the bonus to a colour (09 E-9.31, the
        // `shard.bonus` rule; CONTRACTS.md T04-5). A shard named otherwise could never be checked.
        if let ItemKind::Shard { .. } = i.kind
            && shard_name_color(&i.unique_name).is_none()
        {
            err2(format!(
                "{owner}: a shard's uniqueName must be wfd:shard/<colour>/<bonus>"
            ));
        }
        effects(&owner, &i.effects, &mut err2);
    }
    for s in &b.sets {
        if s.members
            .iter()
            .chain(&s.noncounting)
            .any(|x| x.idx() >= ni)
        {
            err2(format!("set {}: member out of range", s.unique_name));
        }
        effects(&format!("set {}", s.unique_name), &s.bonus, &mut err2);
    }
    for s in &b.stances {
        if s.item.idx() >= ni || s.table.idx() >= nct {
            err2(format!("stance {}: item or table out of range", s.id.idx()));
        }
    }
    for w in &b.weapons {
        let owner = format!("weapon {}", w.unique_name);
        if w.compat_tags.iter().any(|t| t.0 as usize >= ntags) {
            err2(format!("{owner}: tag out of range"));
        }
        if let Some(inc) = &w.incarnon
            && inc.tiers.iter().flatten().any(|x| x.idx() >= ni)
        {
            err2(format!("{owner}: Incarnon perk out of range"));
        }
        if let Some(md) = &w.melee {
            if md.stanceless.idx() >= nct || md.unique.is_some_and(|t| t.idx() >= nct) {
                err2(format!("{owner}: combo table out of range"));
            }
            if md.fixed_stance.is_some_and(|s| s.idx() >= nst) {
                err2(format!("{owner}: fixed stance out of range"));
            }
        }
        if let Some(mr) = &w.modular {
            let n = match mr.kind {
                wfd_model::ModularKind::Kitgun => m.chambers.len(),
                wfd_model::ModularKind::Zaw => m.strikes.len(),
            };
            if mr.base as usize >= n {
                err2(format!("{owner}: modular base out of range"));
            }
        }
        effects(&owner, &w.passives, &mut err2);
    }
    for c in &m.chambers {
        if c.weapon.idx() >= nw {
            err2(format!(
                "kitgun chamber {}: weapon out of range",
                c.unique_name
            ));
        }
    }
    for f in &b.frames {
        let owner = format!("frame {}", f.unique_name);
        if f.variant_of.is_some_and(|v| v.idx() >= nf) {
            err2(format!("{owner}: variant_of out of range"));
        }
        if f.helminth_host.is_some_and(|x| x.idx() >= ni)
            || f.abilities
                .iter()
                .any(|a| a.self_buff.is_some_and(|x| x.idx() >= ni))
        {
            err2(format!("{owner}: buff out of range"));
        }
        effects(&owner, &f.passives, &mut err2);
    }
    for t in &b.rules.riven_traits {
        if let Some(e) = &t.template {
            effects(
                &format!("riven trait {}", t.id),
                std::slice::from_ref(e),
                &mut err2,
            );
        }
    }

    if p.is_empty() {
        Ok(())
    } else {
        Err(DataError::Invalid(p))
    }
}

/// The colour named by a shard's uniqueName `wfd:shard/<colour>/<bonus>` (domain-model.md §2), `None` when the name
/// has another form or an unknown colour slug.
pub(crate) fn shard_name_color(u: &UniqueName) -> Option<ShardColor> {
    let rest = u.as_str().strip_prefix("wfd:shard/")?;
    let (slug, bonus) = rest.split_once('/')?;
    if bonus.is_empty() {
        return None;
    }
    Some(match slug {
        "crimson" => ShardColor::Crimson,
        "azure" => ShardColor::Azure,
        "amber" => ShardColor::Amber,
        "violet" => ShardColor::Violet,
        "emerald" => ShardColor::Emerald,
        "topaz" => ShardColor::Topaz,
        _ => return None,
    })
}

/// The suffix of a squadmate's buff named after a Warframe augment (T25's `buff/ability/*`, "Fireball Frenzy
/// (squadmate)").
const SQUADMATE_SUFFIX: &str = " (squadmate)";

/// The scenario check of T24-R10 (CONTRACTS.md "2026-12-02 · Manager · Rulings on the curation batches T20-T25 and
/// T29", ruling 4; "2026-12-02 · T18c · Derive and import follow-up"): an augment buff "<augment> (squadmate)" is a
/// squadmate's cast (T25, default caster `ally`); the build's own augment is the warframe mod of that name in its frame
/// (T24, class (c) `on_ability_cast` with the build's Strength; 04 §5.6). A pick of the buff with `caster = self` next
/// to that mod in `frame.gen` or `frame.exilus` counts the build's cast twice. Returns (buff, frame mod) per such pick,
/// in buff order. Auras are not augments: a squadmate's aura stacks with the build's own ("Rifle Amp (squadmate)" next
/// to Rifle Amp is two auras), so only `ItemKind::FrameMod` items match. Names are compared in English (`Bundle.names`,
/// the curated `name` of both files).
pub(crate) fn squadmate_augment_double_counts(
    b: &Bundle,
    frame: &FrameLoadout,
    buffs: &[BuffInstance],
) -> Vec<(ItemId, ItemId)> {
    let name = |id: ItemId| {
        b.items
            .get(id.idx())
            .and_then(|it| b.names.get("en", &it.name))
    };
    let mods: Vec<ItemId> = frame
        .r#gen
        .iter()
        .chain(std::iter::once(&frame.exilus))
        .filter_map(|s| match s {
            Slot::Mod { item, .. } => Some(*item),
            _ => None,
        })
        .filter(|id| {
            b.items
                .get(id.idx())
                .is_some_and(|it| matches!(it.kind, ItemKind::FrameMod { .. }))
        })
        .collect();
    let mut out = Vec::new();
    for bi in buffs {
        if bi.caster != Caster::SelfCast {
            continue;
        }
        let Some(augment) = name(bi.item).and_then(|n| n.strip_suffix(SQUADMATE_SUFFIX)) else {
            continue;
        };
        if let Some(m) = mods.iter().find(|m| name(**m) == Some(augment)) {
            out.push((bi.item, *m));
        }
    }
    out
}
