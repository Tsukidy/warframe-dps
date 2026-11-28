//! Search (pipeline.md §8.3) and the candidates of `/api/candidates` (server-api.md §5.7).

use crate::catalog::item_stats;
use crate::legality;
use crate::{EntityKind, GameData, SearchHit, SearchQuery};
use wfd_model::api::{Candidate, ItemKindName};
use wfd_model::message::Message;
use wfd_model::{
    Build, CalcInput, Item, ItemKind, NameKey, Pick, Scenario, SlotId, StableKey, StatKey, Subsumed,
};

/// Relevance of `name` for the lowercased query `q`: exact 1000, prefix 800, word start 600, substring 500, fuzzy
/// (the query's characters in order) 100 plus closeness; `None` = no match. An empty query matches with 0.
pub(crate) fn score(name: &str, q: &str) -> Option<u32> {
    if q.is_empty() {
        return Some(0);
    }
    let n = name.to_lowercase();
    if n == q {
        return Some(1000);
    }
    if n.starts_with(q) {
        return Some(800);
    }
    if let Some(pos) = n.find(q) {
        let word_start = n[..pos].ends_with([' ', '-', '\'', '(']);
        return Some(if word_start { 600 } else { 500 });
    }
    // Fuzzy: every query character in order; fewer gaps score higher.
    let mut chars = n.chars();
    let mut gaps = 0u32;
    for qc in q.chars() {
        if qc == ' ' {
            continue;
        }
        let mut found = false;
        for c in chars.by_ref() {
            if c == qc {
                found = true;
                break;
            }
            gaps += 1;
        }
        if !found {
            return None;
        }
    }
    Some(100 + 99u32.saturating_sub(gaps.min(99)))
}

fn entity_kind_ok(q: &SearchQuery, k: EntityKind) -> bool {
    q.kinds.is_empty() || q.kinds.contains(&k)
}

/// See [`GameData::search`].
pub(crate) fn search(gd: &GameData, q: &SearchQuery) -> Vec<SearchHit> {
    let b = gd.bundle();
    let text = q.text.trim().to_lowercase();
    let locale: &str = if q.locale.is_empty() { "en" } else { &q.locale };
    let stat = q.stat.as_deref().map(StatKey::parse);
    let mut hits: Vec<SearchHit> = Vec::new();
    let mut consider = |key: StableKey, kind: EntityKind, name: &NameKey| {
        if let Some(score) = score(&gd.name_in(locale, name), &text) {
            hits.push(SearchHit { key, kind, score });
        }
    };
    let only_items = !q.item_kinds.is_empty() || q.stat.is_some();
    let only_enemies = q.faction.is_some();
    if entity_kind_ok(q, EntityKind::Weapon) && !only_items && !only_enemies {
        for w in &b.weapons {
            consider(w.key, EntityKind::Weapon, &w.name);
        }
    }
    if entity_kind_ok(q, EntityKind::Item) && !only_enemies {
        for it in &b.items {
            if !q.item_kinds.is_empty() && !q.item_kinds.contains(&ItemKindName::of(&it.kind)) {
                continue;
            }
            if let Some(st) = stat {
                match st {
                    Some(st) if item_stats(it).contains(&st) => {}
                    _ => continue,
                }
            }
            consider(it.key, EntityKind::Item, &it.name);
        }
    }
    if entity_kind_ok(q, EntityKind::Enemy) && !only_items {
        for e in &b.enemies {
            if let Some(f) = &q.faction {
                let slug = b.rules.factions.get(e.faction.idx()).map(|x| &x.slug);
                if slug != Some(f) {
                    continue;
                }
            }
            consider(e.key, EntityKind::Enemy, &e.name);
        }
    }
    if entity_kind_ok(q, EntityKind::Frame) && !only_items && !only_enemies {
        for f in &b.frames {
            consider(f.key, EntityKind::Frame, &f.name);
        }
    }
    if entity_kind_ok(q, EntityKind::Part) && !only_items && !only_enemies {
        let m = &b.modular;
        for p in m.grips.iter().chain(&m.loaders).chain(&m.links) {
            consider(p.key, EntityKind::Part, &p.name);
        }
    }
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.key.cmp(&b.key)));
    hits.dedup_by_key(|h| h.key);
    if let Some(n) = q.limit {
        hits.truncate(n);
    }
    hits
}

/// The pick an item makes in a slot (the table of `legality::check_slot`), at its maximum rank.
fn pick_of(it: &Item, slot: SlotId) -> Option<Pick> {
    let rank = it.max_rank;
    Some(match (slot, &it.kind) {
        (SlotId::Gen(_) | SlotId::Exilus, ItemKind::WeaponMod { .. }) => Pick::Mod {
            item: it.id,
            rank,
            params: Default::default(),
        },
        (SlotId::Stance, ItemKind::Stance { .. }) => Pick::Stance {
            item: it.id,
            combo: wfd_model::ComboKey::new("neutral"),
        },
        (SlotId::Arcane(_), ItemKind::WeaponArcane { .. })
        | (SlotId::FArcane(_), ItemKind::FrameArcane) => Pick::Arcane { item: it.id, rank },
        (SlotId::FGen(_) | SlotId::FExilus, ItemKind::FrameMod { .. }) => {
            Pick::FrameMod { item: it.id, rank }
        }
        (SlotId::Aura(_), ItemKind::Aura) => Pick::Aura { item: it.id, rank },
        (SlotId::Shard(_), ItemKind::Shard { .. }) => Pick::Shard {
            item: it.id,
            tauforged: false,
        },
        (SlotId::Inc(t), ItemKind::IncarnonPerk { tier, index, .. }) if t == *tier => Pick::Perk {
            tier: *tier,
            index: *index,
        },
        _ => return None,
    })
}

/// Whether an item belongs to the candidates of a slot of this build (the slot's kind, and for weapon mods the
/// weapon's mod slot types, 09 E-9.4; for perks the weapon's own Incarnon line).
fn offered(gd: &GameData, b: &Build, it: &Item, slot: SlotId) -> bool {
    match (slot, &it.kind) {
        (SlotId::Gen(_), ItemKind::WeaponMod { .. }) => it
            .compat
            .slot_type
            .is_some_and(|t| legality::weapon_mod_types(gd, b).contains(&t)),
        (SlotId::Exilus, ItemKind::WeaponMod { exilus, .. }) => {
            *exilus
                && it
                    .compat
                    .slot_type
                    .is_some_and(|t| legality::weapon_mod_types(gd, b).contains(&t))
        }
        (SlotId::FExilus, ItemKind::FrameMod { exilus }) => *exilus,
        (SlotId::Inc(t), ItemKind::IncarnonPerk { tier, .. }) => {
            *tier == t
                && gd
                    .bundle()
                    .weapons
                    .get(b.weapon.idx())
                    .and_then(|w| w.incarnon.as_ref())
                    .is_some_and(|inc| inc.tiers.iter().flatten().any(|p| *p == it.id))
        }
        (SlotId::Subsumed, ItemKind::Buff { subsumable, .. }) => *subsumable,
        _ => pick_of(it, slot).is_some(),
    }
}

fn reason(v: &wfd_model::Violation) -> Message {
    Message {
        key: v.key.clone(),
        args: v.args.clone(),
        severity: None,
    }
}

/// The violations of putting the subsumed ability `it` into the build (09 E-9.32; needs the scenario's buffs).
fn subsumed_violations(
    gd: &GameData,
    b: &Build,
    s: &Scenario,
    it: &Item,
) -> Vec<wfd_model::Violation> {
    let mut nb = b.clone();
    nb.frame.subsumed = Some(Subsumed {
        ability: it.id,
        replaced: None,
    });
    legality::check(gd, &nb, s)
        .into_iter()
        .filter(|v| v.slots.contains(&SlotId::Subsumed))
        .collect()
}

/// See [`GameData::candidates`].
pub(crate) fn candidates(
    gd: &GameData,
    input: &CalcInput,
    slot: SlotId,
    query: Option<&str>,
    stat: Option<&str>,
) -> Vec<Candidate> {
    let Ok((r, _)) = gd.resolve(input) else {
        return Vec::new();
    };
    let b = &r.build;
    let q = query.unwrap_or("").trim().to_lowercase();
    let stat = stat.map(StatKey::parse);
    let mut out: Vec<(u32, bool, Box<str>, Candidate)> = Vec::new();
    for it in &gd.bundle().items {
        if !offered(gd, b, it, slot) {
            continue;
        }
        if let Some(st) = &stat {
            match st {
                Some(st) if item_stats(it).contains(st) => {}
                _ => continue,
            }
        }
        let name = gd.name(&it.name);
        let Some(score) = score(&name, &q) else {
            continue;
        };
        let violations = match pick_of(it, slot) {
            Some(pick) => legality::check_slot(gd, b, slot, &pick),
            None if slot == SlotId::Subsumed => subsumed_violations(gd, b, &r.scenario, it),
            None => continue,
        };
        let blocking = violations
            .iter()
            .find(|v| v.severity != wfd_model::RuleSeverity::Warning);
        let c = match blocking {
            None => Candidate::legal(it.key),
            Some(v) => Candidate::blocked(it.key, reason(v)),
        };
        out.push((score, c.is_legal(), name, c));
    }
    out.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.cmp(&a.1))
            .then(a.2.cmp(&b.2))
            .then(a.3.key().cmp(&b.3.key()))
    });
    out.into_iter().map(|(_, _, _, c)| c).collect()
}
