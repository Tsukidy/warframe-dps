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
