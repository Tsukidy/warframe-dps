//! Enemies (05 §4.1-4.5; pipeline.md §5.3 "Enemy body parts", "Enemy special DR"): the record of 05 §4.1 from the wiki
//! module, faction normalisation (§4.2), body parts from `Multis` and the faction defaults (§4.3 rules M and F; the
//! `W:Enemy_Body_Parts` table, rule T, is not a pipeline source, pipeline.md §11), the hand rows of
//! `rules/special_dr.toml` and `overrides/enemies/`, the renames of `aliases/enemies.toml`.

use crate::Report;
use crate::join::JoinedEnemy;
use std::collections::BTreeMap;
use wfd_model::curated::{EnemyOverrideFile, EnemyRuleRow, FactionsFile};
use wfd_model::message::DataKey;
use wfd_model::{
    BodyPart, BodyPartRules, DrClass, Enemy, EnemyDefaults, EnemyFlags, EnemyId, EximusData,
    FactionId, Layer, MissionModifier, N_ST, NameKey, PartColumn, StableKey, UniqueName,
};

/// The inputs of enemy derivation.
pub struct EnemyCtx<'a> {
    pub factions: &'a FactionsFile,
    pub body: &'a BodyPartRules,
    /// Scaling-class name → index of `Rules.scaling`.
    pub scaling: &'a BTreeMap<String, u16>,
    /// `rules/special_dr.toml` `[[enemy]]` rows.
    pub rows: &'a [EnemyRuleRow],
    /// `[[dr]]` id → index of `Rules.special_dr`.
    pub dr_index: &'a BTreeMap<String, u16>,
    pub overrides: &'a [(std::path::PathBuf, EnemyOverrideFile)],
}

const BOSS_TYPES: [&str; 4] = ["Boss", "Field Boss", "Grand Boss", "Secret Boss"];

impl EnemyCtx<'_> {
    /// 05 §4.2: the faction id of a data string (`rules/factions.toml` `wiki_names`, else Neutral).
    fn faction(&self, s: &str) -> Option<FactionId> {
        self.factions
            .faction
            .iter()
            .position(|f| f.wiki_names.iter().any(|w| &**w == s) || &*f.name == s)
            .map(|i| FactionId(i as u8))
    }

    fn neutral(&self) -> FactionId {
        self.faction("Neutral").unwrap_or(FactionId(0))
    }

    fn slug(&self, f: FactionId) -> &str {
        self.factions
            .faction
            .get(f.0 as usize)
            .map(|r| &*r.slug)
            .unwrap_or("")
    }
}

/// 05 §4.3 rule M: one `Multis` string → (name, P, tier_add, h override); `None` = no part data.
fn parse_multi(s: &str) -> Option<(String, f64, u8, Option<f64>)> {
    let s = s.trim();
    match s {
        "Head: +1 Crit Tier, 1.5x Critical Damage" => {
            return Some(("Head".into(), 1.0, 1, Some(1.5)));
        }
        "Energy Emissions (elbows): 1.5x, +1 Crit Tier" => {
            return Some(("Energy Emissions (elbows)".into(), 1.5, 1, None));
        }
        _ => {}
    }
    let (name, rest) = s.split_once(':')?;
    let name = name.trim();
    if name.is_empty() || name.starts_with("Stealth") || name == "All" {
        return None;
    }
    let num: String = rest
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let p: f64 = num.parse().ok()?;
    let after = rest.trim()[num.len()..].trim_start();
    if !(after.is_empty() || after.starts_with(['x', 'X']) || after.starts_with('(')) {
        return None;
    }
    Some((name.to_owned(), p, 0, None))
}

fn part(name: &str, column: PartColumn, p: f64, wp: bool, head: bool, h: f64) -> BodyPart {
    BodyPart {
        name: NameKey::new(name),
        column,
        part_mult: p,
        is_weak_point: wp,
        is_head: head,
        headcrit: h,
        tier_add: 0,
        crit_disabled: false,
        wp_bonus_ok: true,
        part_dr: 0.0,
        status_ok: true,
        non_body: false,
        no_armor: false,
        no_faction_mod: false,
        is_default: false,
    }
}

/// 05 §4.3: the part list of an enemy (rules M and F) with the hand rows of `overrides/enemies/` applied, and the
/// default part chosen.
fn parts(
    e: &JoinedEnemy,
    faction_slug: &str,
    cx: &EnemyCtx<'_>,
    report: &mut Report,
) -> Vec<BodyPart> {
    let head_rule = cx
        .body
        .faction_heads
        .iter()
        .find(|r| r.factions.iter().any(|f| &**f == faction_slug))
        .or_else(|| cx.body.faction_heads.iter().find(|r| r.factions.is_empty()));
    let (head_p, head_h) = head_rule.map_or((3.0, 1.0), |r| (r.head_mult, r.headcrit));
    let mut out: Vec<BodyPart> = Vec::new();
    let mut bad = false;
    for m in &e.wiki.stats.multis {
        match parse_multi(m) {
            Some((name, p, tier, h)) => {
                let mut bp = if name == "Head" {
                    part(
                        &name,
                        PartColumn::WeakPoint,
                        p,
                        true,
                        true,
                        h.unwrap_or(head_h),
                    )
                } else if p > 1.0 {
                    part(&name, PartColumn::WeakPoint, p, true, false, 1.0)
                } else {
                    part(&name, PartColumn::General, p, false, false, 1.0)
                };
                bp.tier_add = tier;
                out.push(bp);
            }
            None if m.trim().is_empty() || m.starts_with("Stealth") => {}
            None => bad = true,
        }
    }
    if bad || out.is_empty() {
        if bad {
            report.warnings.push(
                DataKey::Correction
                    .message()
                    .arg("what", format!("enemy {}", e.id))
                    .arg(
                        "detail",
                        format!(
                            "unparsable Multis {:?}: faction default parts (05 §4.3 rule M)",
                            e.wiki.stats.multis
                        ),
                    ),
            );
        }
        out.clear();
        out.push(part(
            "Head",
            PartColumn::WeakPoint,
            head_p,
            true,
            true,
            head_h,
        ));
    }
    if !out.iter().any(|p| p.column == PartColumn::General) {
        out.push(part("Body", PartColumn::General, 1.0, false, false, 1.0));
    }
    let mut default_part: Option<String> = None;
    for (_, f) in cx.overrides {
        if !f.enemies.iter().any(|x| **x == *e.id) {
            continue;
        }
        if f.replace_parts {
            out.clear();
        }
        for po in &f.parts {
            let idx = out.iter().position(|p| p.name.as_str() == &*po.name);
            let bp = match idx {
                Some(i) => &mut out[i],
                None => {
                    out.push(part(&po.name, PartColumn::General, 1.0, false, false, 1.0));
                    out.last_mut().expect("just pushed")
                }
            };
            if let Some(c) = po.column {
                bp.column = c;
            }
            if let Some(x) = po.part_mult {
                bp.part_mult = x;
            }
            if let Some(x) = po.is_weak_point {
                bp.is_weak_point = x;
            }
            if let Some(x) = po.is_head {
                bp.is_head = x;
            }
            if let Some(x) = po.headcrit {
                bp.headcrit = x;
            }
            if let Some(x) = po.tier_add {
                bp.tier_add = x;
            }
            if let Some(x) = po.crit_disabled {
                bp.crit_disabled = x;
            }
            if let Some(x) = po.wp_bonus_ok {
                bp.wp_bonus_ok = x;
            }
            if let Some(x) = po.part_dr {
                bp.part_dr = x;
            }
            if let Some(x) = po.status_ok {
                bp.status_ok = x;
            }
            if let Some(x) = po.non_body {
                bp.non_body = x;
                if x {
                    bp.is_head = false;
                    bp.status_ok = false;
                    bp.no_armor = true;
                    bp.no_faction_mod = true;
                }
            }
            if let Some(x) = po.no_armor {
                bp.no_armor = x;
            }
            if let Some(x) = po.no_faction_mod {
                bp.no_faction_mod = x;
            }
        }
        if let Some(d) = &f.default_part {
            default_part = Some(d.to_string());
        }
    }
    // The `body` part (05 §4.3 "Part selection").
    let pick = default_part
        .as_deref()
        .and_then(|d| out.iter().position(|p| p.name.as_str() == d))
        .or_else(|| {
            out.iter().position(|p| {
                p.column == PartColumn::General && p.name.as_str() == "Body" && !p.non_body
            })
        })
        .or_else(|| {
            out.iter().position(|p| {
                p.column == PartColumn::General && (p.part_mult - 1.0).abs() < 1e-12 && !p.non_body
            })
        })
        .or_else(|| out.iter().position(|p| !p.non_body))
        .unwrap_or(0);
    if let Some(p) = out.get_mut(pick) {
        p.is_default = true;
    }
    out
}

/// Applies one `rules/special_dr.toml` row (05 §4.4-4.5).
fn apply_row(
    e: &mut Enemy,
    r: &EnemyRuleRow,
    dr_index: &BTreeMap<String, u16>,
    report: &mut Report,
) {
    if let Some(i) = r.immune {
        e.immune |= i;
    }
    for (s, c) in &r.caps {
        e.caps[s.index()] = Some(*c);
    }
    if let Some(all) = r.cap_all {
        for c in e.caps.iter_mut() {
            if c.is_none() {
                *c = Some(all);
            }
        }
    }
    for (l, v) in &r.innate_dr {
        let i = match l {
            Layer::OG => 0,
            Layer::SH => 1,
            Layer::HP => 2,
        };
        e.innate_dr[i] = *v;
    }
    if let Some(v) = r.status_dr {
        e.status_dr = v;
    }
    if !r.type_res.is_empty() {
        let mut res = e.resist.unwrap_or([0.0; wfd_model::N_DT]);
        for (t, v) in &r.type_res {
            res[t.index()] = *v;
        }
        e.resist = Some(res);
    }
    if let Some(d) = &r.dr_class {
        e.dr_class = d.clone();
    }
    if let Some(d) = &r.dr_class_og {
        e.dr_class_og = d.clone();
    }
    e.flags |= r.flags;
    if let Some(id) = &r.special_dr {
        match dr_index.get(&**id) {
            Some(i) => e.special_dr = Some(*i),
            None => report.error(
                DataKey::CheckReferences
                    .message()
                    .arg("file", "rules/special_dr.toml")
                    .arg("id", id.to_string()),
            ),
        }
    }
    if let Some(p) = &r.party_scaling {
        e.party_scaling = Some(p.clone());
    }
    if let Some(c) = &r.overguard_context {
        e.overguard_context = Some(c.clone());
    }
    if let Some(f) = r.bolstered_og_factor {
        e.bolstered_og_factor = Some(f);
    }
    if let Some(c) = r.eximus_capable {
        e.eximus.off = !c;
    }
    if let Some(o) = r.eximus_og {
        e.eximus.og = o;
    }
}

/// The record of one enemy (id and key set by the caller).
pub fn derive_enemy(e: &JoinedEnemy, cx: &EnemyCtx<'_>, report: &mut Report) -> Enemy {
    let g = &e.wiki.general;
    let s = &e.wiki.stats;
    let fstr = g.faction.as_deref().unwrap_or("Neutral");
    let faction = cx.faction(fstr).unwrap_or_else(|| {
        report.warnings.push(
            DataKey::Correction
                .message()
                .arg("what", format!("enemy {}", e.id))
                .arg(
                    "detail",
                    format!("faction `{fstr}` is not in rules/factions.toml: Neutral (05 §4.2)"),
                ),
        );
        cx.neutral()
    });
    let damage_faction = g.faction_damage_override.as_deref().map(|d| {
        if d.is_empty() {
            cx.neutral()
        } else if let Some(f) = cx.faction(d) {
            f
        } else {
            report.warnings.push(
                DataKey::Correction
                    .message()
                    .arg("what", format!("enemy {}", e.id))
                    .arg(
                        "detail",
                        format!("FactionDamageOverride `{d}`: Neutral (05 §4.2, EC-05-07)"),
                    ),
            );
            cx.neutral()
        }
    });
    let fslug = cx.slug(faction).to_owned();
    let scaling_name = s
        .faction_scaling
        .as_deref()
        .map(str::to_ascii_lowercase)
        .or_else(|| {
            cx.factions
                .faction
                .get(faction.0 as usize)
                .map(|f| f.scaling.to_string())
        })
        .unwrap_or_else(|| "default".into());
    let scaling = cx
        .scaling
        .get(&scaling_name)
        .or_else(|| cx.scaling.get("default"))
        .copied()
        .unwrap_or(0);
    let etype = g.kind.as_deref().unwrap_or("");
    let boss = BOSS_TYPES.contains(&etype);
    let mut flags = EnemyFlags::empty();
    if boss {
        flags |= EnemyFlags::BOSS | EnemyFlags::CC_IMMUNE;
    }
    if fstr == "Objects" {
        flags |= EnemyFlags::IS_OBJECT;
    }
    let base_level = s.base_level.map_or(1, |l| l.max(1.0) as u16);
    let spawn_level = s
        .spawn_level
        .as_ref()
        .and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|t| t.parse().ok()))
        })
        .map(|l| l as u16);
    let nz = |v: Option<f64>| v.filter(|x| *x != 0.0);
    let eximus_capable = !(boss || matches!(fslug.as_str(), "sentient" | "stalker"));
    let mission = (g.empowered_default == Some(true)).then_some(MissionModifier::Empowered);
    let mut out = Enemy {
        id: EnemyId(0),
        key: StableKey(0),
        unique_name: e.unique_name.clone(),
        name: NameKey::new(e.unique_name.as_str()),
        faction,
        damage_faction,
        base_level: if s.base_level.is_some() {
            base_level
        } else {
            spawn_level.unwrap_or(1).max(1)
        },
        spawn_level,
        health: s.health.unwrap_or(0.0),
        shield: s.shield.unwrap_or(0.0),
        armor: s.armor.unwrap_or(0.0),
        overguard: s.overguard.unwrap_or(0.0),
        eximus: EximusData {
            health: nz(s.eximus_health),
            shield: nz(s.eximus_shield),
            armor: nz(s.eximus_armor),
            overguard: nz(s.eximus_overguard),
            off: !eximus_capable,
            og: true,
            kinds: Vec::new(),
        },
        sp_health_bonus: s.steel_path_health_bonus.unwrap_or(0.0),
        sp_shield_bonus: s.steel_path_shield_bonus.unwrap_or(0.0),
        archimedea_health_bonus: s.archimedea_health_bonus.unwrap_or(0.0),
        parts: parts(e, &fslug, cx, report).into_iter().collect(),
        immune: Default::default(),
        caps: [None; N_ST],
        type_mod_override: None,
        resist: None,
        innate_dr: [0.0; 3],
        status_dr: 0.0,
        dr_class: DrClass::default(),
        dr_class_og: DrClass::default(),
        special_dr: None,
        party_scaling: None,
        defaults: EnemyDefaults {
            steel_path: g.steel_path_default == Some(true),
            eximus: g.eximus_default == Some(true),
            mission,
        },
        overguard_context: None,
        bolstered_og_factor: None,
        flags,
        scaling,
        // The wiki image name (enemies have no DE export; a display fallback like WFCD `imageName`).
        image: g.image.clone(),
    };
    for r in cx
        .rows
        .iter()
        .filter(|r| r.enemies.iter().any(|x| **x == *e.id))
    {
        apply_row(&mut out, r, cx.dr_index, report);
    }
    if out.caps.iter().any(Option::is_some) {
        out.flags |= EnemyFlags::STATUS_CAPPED;
    }
    out
}

/// The 05 §4.1 ids of `rules/special_dr.toml` rows that name no module record (data gaps, reported, not errors;
/// request T03b-R3).
pub fn unmatched_rows(
    rows: &[EnemyRuleRow],
    ids: &BTreeMap<Box<str>, UniqueName>,
) -> Vec<Box<str>> {
    rows.iter()
        .flat_map(|r| r.enemies.iter())
        .filter(|id| !ids.contains_key(*id))
        .cloned()
        .collect()
}
