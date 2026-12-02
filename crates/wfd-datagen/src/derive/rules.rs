//! `Rules` (domain-model.md §7): the curated rule tables of `data/curated/rules/` and the tier-2 spec tables
//! (pipeline.md §5.2): status rules (03 §4.1), factions with the modifiers of 05 §5.1 and the exceptions of
//! `rules/factions.toml`, scaling classes (05 §6.1, §6.2), the CO defaults (04 §2.5), the melee hand tables (07 §4.4)
//! with the 9-D rows' stance ids (T08b-13), tags, categories and game constants (DC-19).

use crate::spec_tables::{ScalingTables, SpecTables};
use crate::{DatagenError, Report};
use std::collections::BTreeMap;
use wfd_model::curated::{CuratedRules, FactionsFile};
use wfd_model::message::DataKey;
use wfd_model::{
    BodyPartRules, Faction, FactionId, MeleeRules, NameKey, Rules, ScalingClass, ScalingCurve,
    StanceId, StatusRule, TagDef, TagId,
};

fn missing(what: &str) -> DatagenError {
    DatagenError::Config {
        detail: format!("data/curated/rules/{what} is missing (T03b/T03c own it)"),
    }
}

/// The scaling classes of 05 §6.1-6.2 in the order of first use in `rules/factions.toml`; returns them with the
/// name → index map.
pub fn scaling_classes(
    factions: &FactionsFile,
    t: &ScalingTables,
    report: &mut Report,
) -> (Vec<ScalingClass>, BTreeMap<String, u16>) {
    let mut names: Vec<String> = Vec::new();
    for f in &factions.faction {
        if !names.contains(&f.scaling.to_string()) {
            names.push(f.scaling.to_string());
        }
    }
    let curve = |c: &crate::spec_tables::Curve, b: [f64; 2], q1: bool| ScalingCurve {
        c1: c.c1,
        e1: c.e1,
        c2: c.c2,
        e2: c.e2,
        lo: b[0],
        hi: b[1],
        q_from_level_one: q1,
    };
    let mut out = Vec::new();
    let mut index = BTreeMap::new();
    for n in names {
        let health = t
            .health
            .iter()
            .find(|r| r.class.eq_ignore_ascii_case(&n))
            .or_else(|| t.health.iter().find(|r| &*r.class == "Default"));
        // The shield row whose Factions cell names a faction of this class, else Default (05 §6.1).
        let members: Vec<&str> = factions
            .faction
            .iter()
            .filter(|f| *f.scaling == *n)
            .map(|f| &*f.name)
            .collect();
        let shield = t
            .shield
            .iter()
            .filter(|r| &*r.class != "Default")
            .find(|r| {
                r.factions
                    .split(',')
                    .map(str::trim)
                    .any(|x| members.contains(&x))
            })
            .or_else(|| t.shield.iter().find(|r| &*r.class == "Default"));
        let (Some(h), Some(s)) = (health, shield) else {
            report.error(
                DataKey::CheckRuleInvariants
                    .message()
                    .arg("what", format!("scaling class {n}: no 05 §6.1 row")),
            );
            continue;
        };
        index.insert(n.clone(), out.len() as u16);
        out.push(ScalingClass {
            name: n.into(),
            health: curve(&h.curve, t.bounds, false),
            shield: curve(&s.curve, t.bounds, false),
            armor: curve(&t.armor, t.bounds, false),
            overguard: curve(&t.overguard, t.overguard_bounds, true),
        });
    }
    (out, index)
}

/// `Rules.factions`: `rules/factions.toml` in file order with the 05 §5.1 modifiers (a faction without a row has every
/// modifier 1) and its documented exceptions.
pub fn factions(
    f: &FactionsFile,
    spec: &SpecTables,
    scaling: &BTreeMap<String, u16>,
    report: &mut Report,
) -> Vec<Faction> {
    let id_of: BTreeMap<&str, FactionId> = f
        .faction
        .iter()
        .enumerate()
        .map(|(i, r)| (&*r.slug, FactionId(i as u8)))
        .collect();
    f.faction
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let row = spec.faction_modifiers.iter().find(|m| {
                m.factions.iter().any(|x| {
                    **x == *r.name
                        || r.wiki_names.iter().any(|w| **w == **x)
                        || x.eq_ignore_ascii_case(&r.slug)
                        || (r.slug.as_ref() == "murmur" && &**x == "Murmur")
                })
            });
            let mut mods = [1.0; wfd_model::N_DT];
            if let Some(row) = row {
                for (t, v) in &row.mods {
                    mods[t.index()] = *v;
                }
            } else {
                report.warning(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!("faction {}: no 05 §5.1 row (modifiers 1.0)", r.slug),
                ));
            }
            for (t, v) in &r.exceptions {
                mods[t.index()] = *v;
            }
            Faction {
                id: FactionId(i as u8),
                slug: r.slug.clone(),
                name: NameKey::new(format!("faction.{}", r.slug)),
                type_mods: mods,
                bane_of: r
                    .bane_of
                    .iter()
                    .filter_map(|b| id_of.get(&**b).copied())
                    .collect(),
                weakness: r.weakness,
                scaling_family: scaling.get(&*r.scaling).copied().unwrap_or(0),
            }
        })
        .collect()
}

/// Assembles `Rules`.
#[allow(clippy::too_many_arguments)]
pub fn rules(
    c: &CuratedRules,
    spec: &SpecTables,
    tags: &BTreeMap<String, TagId>,
    stance_by_name: &BTreeMap<String, StanceId>,
    scaling: Vec<ScalingClass>,
    scaling_index: &BTreeMap<String, u16>,
    report: &mut Report,
) -> Result<Rules, DatagenError> {
    let status: [StatusRule; wfd_model::N_ST] = spec
        .status_summary
        .clone()
        .try_into()
        .map_err(|_| missing("../../docs/mechanics/03 §4.1 (status_summary)"))?;
    let factions_file = c
        .factions
        .as_ref()
        .ok_or_else(|| missing("factions.toml"))?;
    let m = &c.melee;
    let mut stance_co = m
        .stance_co
        .as_ref()
        .map(|f| f.row.clone())
        .unwrap_or_default();
    for row in &mut stance_co {
        row.stance_id = stance_by_name
            .get(&row.stance.trim().to_ascii_lowercase())
            .copied();
        if row.stance_id.is_none() {
            report.warning(
                DataKey::CheckReferences
                    .message()
                    .arg("file", "rules/melee/stance_co.toml")
                    .arg(
                        "id",
                        format!(
                            "{} (no stance item of that name; the engine falls back to the name)",
                            row.stance
                        ),
                    ),
            );
        }
    }
    let melee = MeleeRules {
        heavy_class: m
            .heavy_class
            .as_ref()
            .map(|f| f.row.clone())
            .unwrap_or_default(),
        heavy_kappa: m
            .heavy_kappa
            .as_ref()
            .map(|f| f.row.iter().map(|r| (r.weapon.clone(), r.kappa)).collect())
            .unwrap_or_default(),
        attack_triggers: m
            .attack_triggers
            .as_ref()
            .map(|f| f.row.clone())
            .unwrap_or_default(),
        stance_co,
        finishers: m
            .finishers
            .as_ref()
            .map(|f| f.row.clone())
            .unwrap_or_default(),
        combo_specials: m
            .combo_specials
            .as_ref()
            .map(|f| {
                f.row
                    .iter()
                    .map(|r| (r.weapon.clone(), r.specials()))
                    .collect()
            })
            .unwrap_or_default(),
    };
    let mut tag_defs: Vec<TagDef> = tags
        .iter()
        .map(|(n, id)| TagDef {
            id: *id,
            name: n.as_str().into(),
        })
        .collect();
    tag_defs.sort_by_key(|t| t.id.0);
    let mut game_constants = BTreeMap::new();
    for r in c
        .game_constants
        .as_ref()
        .map(|f| f.constant.as_slice())
        .unwrap_or_default()
    {
        game_constants.insert(r.key.clone(), r.value);
    }
    Ok(Rules {
        status,
        factions: factions(factions_file, spec, scaling_index, report),
        scaling,
        mult_groups: c
            .mult_groups
            .as_ref()
            .map(|f| f.group.clone())
            .unwrap_or_default(),
        slot_layouts: c
            .slot_layout
            .as_ref()
            .map(|f| f.layout.clone())
            .unwrap_or_default(),
        co_default: crate::spec_tables::co::co_defaults(&spec.co_defaults),
        body_parts: c
            .body_parts
            .as_ref()
            .map(|f| f.rules.clone())
            .unwrap_or(BodyPartRules {
                faction_heads: Vec::new(),
                head_wp_factor: 1.5,
                sources: Vec::new(),
            }),
        special_dr: c
            .special_dr
            .as_ref()
            .map(|f| f.dr.clone())
            .unwrap_or_default(),
        riven_traits: c
            .riven_traits
            .as_ref()
            .map(|f| f.traits.clone())
            .unwrap_or_default(),
        riven_formula: c
            .riven_formula
            .as_ref()
            .map(|f| f.formula.clone())
            .ok_or_else(|| missing("riven_formula.toml"))?,
        toggles: c
            .toggles
            .as_ref()
            .map(|f| f.toggle.clone())
            .unwrap_or_default(),
        melee,
        helminth: c
            .helminth
            .as_ref()
            .map(|f| f.rules.clone())
            .unwrap_or_default(),
        categories: c
            .categories
            .as_ref()
            .map(|f| f.category.clone())
            .unwrap_or_default(),
        tags: tag_defs,
        game_constants,
    })
}

/// pipeline.md §5.1 precedence row "faction damage-type table" (spec 05 §5.1 first, wiki `DamageTypes/data` the
/// fallback, "a difference is an error unless listed in rules/factions.toml with a citation"): compares the wiki
/// `Health` entries with `Introduced` ≥ 31.5 (05 §5.1: "equals `M:dt` `Health` entries with `Introduced` ≥ 31.5 cell by
/// cell") with the ingested table, cell by cell. A wiki percent p is the factor 1 + p/100 (`Positives`) or 1 − p/100
/// (`Negatives`), an empty cell 1. A differing cell is an error unless the faction's row of `rules/factions.toml`
/// lists the 05 value under `exceptions`; a wiki entry without a 05 row, or a 05 row without a wiki entry, is a
/// warning. The wiki entry `Overguard` is the overguard-layer row; `The Murmur` is the row `Murmur`.
pub fn check_faction_table(
    wiki: &crate::wiki::WikiDamageTypes,
    spec: &[crate::spec_tables::FactionModifierRow],
    factions: &[wfd_model::curated::FactionRow],
    report: &mut Report,
) {
    let what = |s: String| DataKey::CheckRuleInvariants.message().arg("what", s);
    let mut matched = vec![false; spec.len()];
    for (key, h) in &wiki.health {
        let introduced = h
            .introduced
            .as_deref()
            .and_then(|v| v.trim().parse::<f64>().ok());
        if !introduced.is_some_and(|v| v >= 31.5) || h.kind.as_deref() != Some("Health") {
            continue;
        }
        let name = h.name.as_deref().unwrap_or(key);
        let short = name.strip_prefix("The ").unwrap_or(name);
        let row = spec.iter().position(|r| {
            if name == "Overguard" {
                r.overguard_layer
            } else {
                r.factions.iter().any(|f| &**f == name || &**f == short)
            }
        });
        let Some(ri) = row else {
            report.warning(what(format!(
                "wiki DamageTypes Health `{name}` (Introduced {}) has no 05 §5.1 row: not compared",
                h.introduced.as_deref().unwrap_or("")
            )));
            continue;
        };
        matched[ri] = true;
        let r = &spec[ri];
        let mut wiki_mods: BTreeMap<wfd_model::DamageType, f64> = BTreeMap::new();
        for (list, sign) in [(&h.positives, 1.0), (&h.negatives, -1.0)] {
            for tp in list {
                match super::names::damage_type(&tp.0) {
                    Some(t) => *wiki_mods.entry(t).or_insert(1.0) += sign * tp.1 / 100.0,
                    None => report.warning(what(format!(
                        "wiki DamageTypes Health `{name}`: unknown damage type `{}`",
                        tp.0
                    ))),
                }
            }
        }
        let exceptions = factions
            .iter()
            .filter(|f| {
                &*f.name == name || &*f.name == short || f.wiki_names.iter().any(|w| &**w == name)
            })
            .flat_map(|f| f.exceptions.iter())
            .map(|(t, v)| (*t, *v))
            .collect::<BTreeMap<_, _>>();
        let types: std::collections::BTreeSet<wfd_model::DamageType> =
            wiki_mods.keys().chain(r.mods.keys()).copied().collect();
        for t in types {
            let ours = r.mods.get(&t).copied().unwrap_or(1.0);
            let theirs = wiki_mods.get(&t).copied().unwrap_or(1.0);
            if (ours - theirs).abs() <= 1e-9 {
                continue;
            }
            if exceptions.get(&t).is_some_and(|v| (v - ours).abs() <= 1e-9) {
                continue;
            }
            report.error(what(format!(
                "faction table {} {}: 05 §5.1 {ours}, wiki DamageTypes/data `{name}` {theirs} (pipeline.md §5.1: list an \
                 intended difference under `exceptions` in rules/factions.toml with a citation)",
                r.label,
                t.name()
            )));
        }
    }
    for (r, m) in spec.iter().zip(&matched) {
        if !m {
            report.warning(what(format!(
                "05 §5.1 row `{}` has no wiki DamageTypes Health entry with Introduced ≥ 31.5: not compared",
                r.label
            )));
        }
    }
}

#[cfg(test)]
mod faction_table_tests {
    use super::*;
    use crate::spec_tables::FactionModifierRow;
    use crate::wiki::WikiDamageTypes;
    use wfd_model::DamageType as D;

    fn wiki() -> WikiDamageTypes {
        serde_json::from_value(serde_json::json!({
            "Health": {
                "Grineer": {"Name": "Grineer", "Type": "Health", "Introduced": "36", "Faction": ["Grineer"],
                    "Positives": [["Impact", 50], ["Corrosive", 50]]},
                "The Murmur": {"Name": "The Murmur", "Type": "Health", "Introduced": "35.5",
                    "Faction": ["The Murmur"], "Positives": [["Electricity", 50]], "Negatives": [["Viral", 50]]},
                "Overguard": {"Name": "Overguard", "Type": "Health", "Introduced": "31.5", "Positives": [["Void", 50]]},
                "Flesh": {"Name": "Flesh", "Type": "Health", "Introduced": "11", "Positives": [["Slash", 25]]}
            }
        }))
        .unwrap()
    }

    fn row(label: &str, factions: &[&str], og: bool, mods: &[(D, f64)]) -> FactionModifierRow {
        FactionModifierRow {
            label: label.into(),
            factions: factions.iter().map(|f| (*f).into()).collect(),
            overguard_layer: og,
            mods: mods.iter().copied().collect(),
            update: "U36".into(),
        }
    }

    fn spec(murmur_ele: f64) -> Vec<FactionModifierRow> {
        vec![
            row(
                "Grineer",
                &["Grineer"],
                false,
                &[(D::IMP, 1.5), (D::COR, 1.5)],
            ),
            row(
                "Murmur",
                &["Murmur"],
                false,
                &[(D::ELE, murmur_ele), (D::VIR, 0.5)],
            ),
            row("Overguard layer (any faction)", &[], true, &[(D::VOI, 1.5)]),
        ]
    }

    /// 05 §5.1 equals the wiki cell by cell: no line; a drift is an error naming the cell; an `exceptions` entry with
    /// the 05 value allows it; pre-31.5 entries (Flesh) are not compared.
    #[test]
    fn faction_table_matches_the_wiki_or_is_an_error() {
        let mut r = Report::default();
        check_faction_table(&wiki(), &spec(1.5), &[], &mut r);
        assert!(r.errors.is_empty() && r.warnings.is_empty(), "{r:?}");

        let mut r = Report::default();
        check_faction_table(&wiki(), &spec(1.25), &[], &mut r);
        assert_eq!(r.errors.len(), 1, "{:?}", r.errors);
        assert!(format!("{:?}", r.errors[0]).contains("Murmur ELE"));

        let murmur: wfd_model::curated::FactionRow = serde_json::from_value(serde_json::json!({
            "slug": "murmur", "name": "Murmur", "wiki_names": ["The Murmur"], "scaling": "default",
            "exceptions": {"ELE": 1.25}
        }))
        .unwrap();
        let mut r = Report::default();
        check_faction_table(&wiki(), &spec(1.25), &[murmur], &mut r);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
    }
}
