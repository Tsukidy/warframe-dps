//! Effects (pipeline.md §6.2): tier 1 stat-line import, tier 2 spec-table data, tier 3 curated TOML → `EffectDef`
//! lists on the joined catalogue, overrides merged. Owner: T19.
//!
//! - Tier 1 ([`stat_lines`]): `data/curated/rules/stat_lines.toml`, the 04 §5.1 table as anchored patterns over the
//!   upstream lines, applied to weapon mods (frame mods, auras, arcanes and stances are curated: their lines name
//!   abilities, squad effects and conditions the table does not cover). The rank texts come from WFCD `levelStats`,
//!   else the Public Export `levelStats`, else the wiki `Description` at the maximum rank (pipeline.md §5.1:
//!   descriptions WFCD first, wiki fallback).
//! - Tier 2: the CO data on attacks and `Rules` from the spec tables, written by derive (T18).
//! - Tier 3 ([`crate::curated::merge`]): a curated item file replaces the automatic effects of its item entirely; its
//!   fingerprint is compared with the current upstream text (stale detection, number-only auto-patching, pipeline.md
//!   §7) and constructs without a spec vector cap it at `draft` (overview R-2).

pub mod stat_lines;
pub mod text;

use crate::join::{JoinedItem, JoinedItemSource};
use crate::{DatagenError, Joined, Report};
use stat_lines::{NotImported, StatLines};
use wfd_model::EffectTier;
use wfd_model::curated::{CuratedTree, StatLinesFile};

/// The inputs of the three tiers: the stat-line rules (tier 1) and the loaded curated tree (tier 3). Tier 2 needs no
/// input here: derive (T18) writes the spec-table data.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectInputs {
    /// `rules/stat_lines.toml`; `None` = no tier 1.
    pub stat_lines: Option<StatLinesFile>,
    /// The curated item and Incarnon family files (`rules` is not read here).
    pub curated: CuratedTree,
}

impl EffectInputs {
    /// The inputs of a loaded curated tree.
    pub fn from_curated(t: &CuratedTree) -> EffectInputs {
        EffectInputs {
            stat_lines: t.rules.stat_lines.clone(),
            curated: CuratedTree {
                items: t.items.clone(),
                incarnon: t.incarnon.clone(),
                rules: Default::default(),
            },
        }
    }
}

/// The upstream field names a curated `upstream.field` and the tier-1 importer use.
pub mod field {
    /// The wiki `Module:Mods/data` or `Module:Arcane/data` `Description` (maximum rank).
    pub const WIKI_DESCRIPTION: &str = "wiki.Description";
    /// The WFCD `levelStats` text at the maximum rank (lines joined by `\n`).
    pub const WFCD_LEVEL_STATS: &str = "wfcd.levelStats";
    /// The Public Export `levelStats` text at the maximum rank.
    pub const PE_LEVEL_STATS: &str = "pe.levelStats";
    /// The WFCD `description`.
    pub const WFCD_DESCRIPTION: &str = "wfcd.description";
    /// Every field, in the order the importer tries them.
    pub const ALL: [&str; 4] = [
        WFCD_LEVEL_STATS,
        PE_LEVEL_STATS,
        WIKI_DESCRIPTION,
        WFCD_DESCRIPTION,
    ];
}

/// The rank texts of `field` (index = rank; one entry = the maximum rank only); `None` when the item lacks it.
pub fn rank_texts(it: &JoinedItem, f: &str) -> Option<Vec<String>> {
    let join = |v: &[Box<str>]| v.iter().map(|s| &**s).collect::<Vec<_>>().join("\n");
    let v: Vec<String> = match f {
        field::WFCD_LEVEL_STATS => it
            .wfcd
            .as_ref()?
            .level_stats
            .iter()
            .map(|l| join(&l.stats))
            .collect(),
        field::PE_LEVEL_STATS => it
            .pe_upgrade
            .as_ref()?
            .level_stats
            .iter()
            .map(|l| join(&l.stats))
            .collect(),
        field::WIKI_DESCRIPTION => vec![
            it.wiki_mod
                .as_ref()
                .and_then(|m| m.description.clone())
                .or_else(|| it.wiki_arcane.as_ref().and_then(|a| a.description.clone()))?
                .to_string(),
        ],
        field::WFCD_DESCRIPTION => vec![it.wfcd.as_ref()?.description.as_deref()?.to_owned()],
        _ => return None,
    };
    (!v.is_empty() && v.last().is_some_and(|t| !t.trim().is_empty())).then_some(v)
}

/// The current maximum-rank text of `field` (the text a curated `upstream` stores).
pub fn current_text(it: &JoinedItem, f: &str) -> Option<String> {
    rank_texts(it, f).and_then(|mut v| v.pop())
}

/// The first upstream field the item has, in [`field::ALL`] order, with its rank texts.
pub fn best_texts(it: &JoinedItem) -> Option<(&'static str, Vec<String>)> {
    field::ALL
        .iter()
        .find_map(|f| rank_texts(it, f).map(|v| (*f, v)))
}

/// The item's maximum rank (PE `fusionLimit`, else wiki `MaxRank`, else the level-stat count − 1).
pub fn max_rank(it: &JoinedItem) -> u8 {
    it.pe_upgrade
        .as_ref()
        .and_then(|p| p.fusion_limit)
        .or_else(|| it.wiki_mod.as_ref().and_then(|m| m.max_rank))
        .or_else(|| it.wiki_arcane.as_ref().and_then(|a| a.max_rank))
        .or_else(|| {
            it.wfcd
                .as_ref()
                .map(|w| w.level_stats.len().saturating_sub(1) as u32)
        })
        .unwrap_or(0)
        .min(255) as u8
}

/// Tier 1 applies to weapon mods: mod records that are not stances (melee trees), auras or warframe mods.
pub fn tier1_eligible(it: &JoinedItem) -> bool {
    if it.source != JoinedItemSource::Mod {
        return false;
    }
    let u = it.unique_name.as_str();
    if u.ends_with("MeleeTree") || u.contains("/MeleeTrees/") {
        return false;
    }
    let wiki = it.wiki_mod.as_ref().and_then(|m| m.kind.as_deref());
    let pe = it.pe_upgrade.as_ref().and_then(|p| p.kind.as_deref());
    !matches!(wiki, Some("Warframe" | "Aura" | "Stance"))
        && !matches!(pe, Some("WARFRAME" | "AURA" | "STANCE"))
}

/// Whether the item's mod slot holds melee weapons (`Some(true)`), ranged weapons (`Some(false)`) or neither: the
/// Public Export `type`, else the wiki `Type`.
pub fn melee_slot(it: &JoinedItem) -> Option<bool> {
    match it.pe_upgrade.as_ref().and_then(|p| p.kind.as_deref()) {
        Some("MELEE" | "ARCH-MELEE") => return Some(true),
        Some("PRIMARY" | "SECONDARY" | "ARCH-GUN") => return Some(false),
        _ => {}
    }
    match it.wiki_mod.as_ref().and_then(|m| m.kind.as_deref()) {
        Some("Melee" | "Archmelee" | "Glaive" | "Heavy Blade" | "Sword" | "Polearm") => Some(true),
        Some(
            "Primary" | "Rifle" | "Shotgun" | "Sniper" | "Bow" | "Secondary" | "Pistol" | "Archgun",
        ) => Some(false),
        _ => None,
    }
}

/// The rule ids of imported effects a weapon of the item's slot cannot use (the Applicability check of pipeline.md
/// §7 at import time): "+12s Combo Duration" on a sniper mod is the sniper combo (Harkonar Scope, 06 E-6.16), not the
/// melee combo duration the line table maps, so the item stays for curation.
pub fn inapplicable(it: &JoinedItem, effects: &[wfd_model::EffectDef]) -> Vec<String> {
    use crate::validate::{MELEE_ROLES, melee_only, ranged_only};
    let Some(melee) = melee_slot(it) else {
        return Vec::new();
    };
    effects
        .iter()
        .filter(|e| match &e.target {
            wfd_model::Target::Stat(k) => {
                (melee && ranged_only(*k))
                    || (!melee
                        && (melee_only(*k) || e.scope.attacks.any_of.intersects(MELEE_ROLES)))
            }
            _ => !melee && e.scope.attacks.any_of.intersects(MELEE_ROLES),
        })
        .map(|e| {
            format!(
                "{} (not for this slot)",
                crate::render::render_line(e, crate::render::max_value(&e.value).unwrap_or(0.0))
            )
        })
        .collect()
}

/// The tier-1 outcome of one item (for the report and `curate todo`).
#[derive(Debug, Clone, PartialEq)]
pub enum Tier1Outcome {
    /// Imported (`auto` or `no_damage_effect`).
    Imported,
    /// Not imported: the field tried and why.
    NotImported(&'static str, NotImported),
    /// Not eligible or no text.
    Skipped,
}

/// Tier 1 on one item: sets its effects, status, tier and upstream text when every line maps.
pub fn import_tier1(it: &mut JoinedItem, sl: &StatLines) -> Tier1Outcome {
    if !tier1_eligible(it) {
        return Tier1Outcome::Skipped;
    }
    let Some((f, texts)) = best_texts(it) else {
        return Tier1Outcome::Skipped;
    };
    // A set member's damage effect may be its set bonus, so a text without own damage effects stays `unmodelled`.
    // The syndicate augments' "+1 'Truth'" … "+1 'Entropy'" line counts the same way: its meaning is unsourced
    // (UNVERIFIED; the wiki gives these mods no `set`), so an item whose other lines have no damage effect (Winds of
    // Purity) is not marked `no_damage_effect` on its strength (rules/stat_lines.toml `syndicate_piece`).
    let syndicate_piece = texts.last().is_some_and(|t| {
        text::normalise_lines(t)
            .iter()
            .any(|l| sl.rule_of(l).is_some_and(|r| &*r.id == "syndicate_piece"))
    });
    let set_member = it.wiki_mod.as_ref().is_some_and(|m| m.set.is_some()) || syndicate_piece;
    // A level-stat list of another length than the ranks is read at its maximum rank only.
    let r = max_rank(it);
    let texts = if texts.len() == usize::from(r) + 1 {
        texts
    } else {
        texts.last().cloned().into_iter().collect()
    };
    match sl.import(&texts, r, set_member) {
        Ok(imp) if !inapplicable(it, &imp.effects).is_empty() => {
            let bad = inapplicable(it, &imp.effects);
            Tier1Outcome::NotImported(
                f,
                NotImported {
                    unmapped: bad,
                    conditional: Vec::new(),
                },
            )
        }
        Ok(imp) => {
            it.effects = imp.effects;
            it.status = imp.status;
            it.effect_tier = Some(EffectTier::StatLine);
            it.upstream_text = texts.last().map(|t| t.as_str().into());
            it.sources = vec!["04 §5.1".into(), "rules/stat_lines.toml".into(), f.into()];
            Tier1Outcome::Imported
        }
        Err(e) => Tier1Outcome::NotImported(f, e),
    }
}

/// Attaches effects to every item of `j`: curated > tier 2 > tier 1, a curated entry replacing the automatic effects
/// of its item entirely; records which tier produced each item's effects and its `EffectStatus`.
pub fn attach_effects(
    j: &mut Joined,
    tiers: &EffectInputs,
    report: &mut Report,
) -> Result<(), DatagenError> {
    if let Some(f) = &tiers.stat_lines {
        let sl = StatLines::compile(f)?;
        for it in &mut j.items {
            import_tier1(it, &sl);
        }
    }
    crate::curated::merge::merge_curated(j, &tiers.curated, report);
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::wfcd::{WfcdItem, WfcdLevelStats};
    use wfd_model::{EffectStatus, UniqueName};

    /// A joined weapon mod with a wiki description and WFCD rank texts.
    pub(crate) fn item(name: &str, wiki_desc: &str, ranks: &[&str]) -> JoinedItem {
        let mut it: JoinedItem = crate::curated::merge::bare_item(name);
        let m: crate::wiki::WikiMod = serde_json::from_value(serde_json::json!({
            "Name": name, "Type": "Rifle", "Description": wiki_desc,
            "MaxRank": ranks.len().saturating_sub(1)
        }))
        .unwrap();
        it.wiki_mod = Some(m);
        if !ranks.is_empty() {
            let mut w: WfcdItem = serde_json::from_value(serde_json::json!({
                "uniqueName": it.unique_name.as_str(), "name": name
            }))
            .unwrap();
            w.level_stats = ranks
                .iter()
                .map(|s| WfcdLevelStats {
                    stats: vec![(*s).into()],
                    rest: Default::default(),
                })
                .collect();
            it.wfcd = Some(w);
        }
        it
    }

    /// Tier 1 prefers the WFCD rank texts (pipeline.md §5.1 "descriptions: WFCD first") and stores the maximum-rank
    /// text the bindings index.
    #[test]
    fn effects_tier1_on_a_joined_item() {
        let sl = stat_lines::tests::committed();
        let ranks: Vec<String> = (1..=6).map(|r| format!("+{}% Multishot", 15 * r)).collect();
        let ranks: Vec<&str> = ranks.iter().map(|s| s.as_str()).collect();
        let mut it = item("Split Chamber", "+90% Multishot", &ranks);
        assert_eq!(import_tier1(&mut it, &sl), Tier1Outcome::Imported);
        assert_eq!(it.status, EffectStatus::Auto);
        assert_eq!(it.effect_tier, Some(EffectTier::StatLine));
        assert_eq!(it.upstream_text.as_deref(), Some("+90% Multishot"));
        let mut w = item("Odd", "On Kill:\r\n+30% Multishot for 20s", &[]);
        assert!(matches!(
            import_tier1(&mut w, &sl),
            Tier1Outcome::NotImported("wiki.Description", _)
        ));
        assert_eq!(w.status, EffectStatus::Unmodelled);
        let mut stance = item("Crimson Dervish", "", &[]);
        stance.unique_name =
            UniqueName::new("/Lotus/Weapons/Tenno/Melee/MeleeTrees/X/DervishMeleeTree");
        assert_eq!(import_tier1(&mut stance, &sl), Tier1Outcome::Skipped);
    }

    /// "+Nm Beam Range" changes damage at distance (04 §5.1 beam length, 06 §8.4) and has no registry row: the item
    /// stays `unmodelled`, never `no_damage_effect`. The syndicate "+1 'X'" line (UNVERIFIED) keeps an item whose other
    /// lines lack a damage effect `unmodelled` (Winds of Purity); with a damage line it is imported (Gilded Truth).
    #[test]
    fn effects_beam_range_and_syndicate_line_stay_unmodelled() {
        let sl = stat_lines::tests::committed();
        for (name, text) in [
            ("Sinister Reach", "+12m Beam Range"),
            ("Winds of Purity", "+20% Life Steal\n+1 'Purity'"),
            ("Sequence Burn", "+20m Beam Range\n+1 'Sequence'"),
        ] {
            let mut it = item(name, text, &[]);
            assert!(
                matches!(import_tier1(&mut it, &sl), Tier1Outcome::NotImported(..)),
                "{name}"
            );
            assert_eq!(it.status, EffectStatus::Unmodelled, "{name}");
        }
        let mut it = item("Gilded Truth", "+80% Fire Rate\n+1 'Truth'", &[]);
        assert_eq!(import_tier1(&mut it, &sl), Tier1Outcome::Imported);
        assert_eq!(it.status, EffectStatus::Auto);
    }
}
