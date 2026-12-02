//! Melee data of a weapon (07 §4.3; pipeline.md §5.3 "Combo table links", "Heavy attacks", "Melee triggers and
//! specials"): the class, base attack speed (E-7.1), the combo-table links of E-7.0b, the fixed stance of exalted melee
//! (09 `stance_fixed`), the synthesized heavy attack (E-7.40, E-7.41), the 9-C rows of the weapon and its combo
//! specials; and the E-7.41 κ check of table 9-B.

use super::heavy::heavy_def;
use crate::{JoinedWeapon, Report};
use std::collections::BTreeMap;
use wfd_model::message::DataKey;
use wfd_model::{
    Attack, AttackIdx, AttackKey, AttackRoles, ComboSource, ComboSpecials, ComboTable,
    ComboTableId, HEAVY_WAVES, LIGHT_WAVES, MeleeClass, MeleeData, MeleeRules, NameKey, ShotType,
    StanceId, Synthesized, Weapon,
};

/// 07 E-7.1: FR_w, the base attack speed snapped to k/60 when within the tolerance. The Public Export value is
/// rounded to 6 significant digits on import (pipeline.md §4.2), so its tolerance is 1e-5 (Decision; the spec's 1e-6
/// is for the unrounded f32 value); the wiki value's is 0.005.
pub fn fr_base(jw: &JoinedWeapon, normal_rate: f64) -> f64 {
    let zaw = jw
        .wiki
        .class
        .as_deref()
        .is_some_and(|c| c.starts_with("Zaw "));
    // A zaw's FR_src is assembled from its parts at evaluation (E-7.1, E-7.42); the record keeps its strike's data
    // rate (the PE value of a zaw tip is the strike's speed offset).
    let pe_rate = if zaw {
        None
    } else {
        jw.pe.as_ref().and_then(|p| p.fire_rate)
    };
    let (src, tol) = match pe_rate {
        Some(r) => (r, 1e-5),
        None => (normal_rate, 0.005),
    };
    let k = (60.0 * src).round();
    if (src - k / 60.0).abs() <= tol {
        k / 60.0
    } else {
        src
    }
}

/// The melee class of a weapon: its wiki `Class`; a zaw's the one-handed class of its strike's `Class` pair.
pub fn melee_class(jw: &JoinedWeapon) -> Option<MeleeClass> {
    let c = jw.wiki.class.as_deref()?;
    if let Some(z) = c.strip_prefix("Zaw ") {
        return MeleeClass::from_wiki(z.split('/').next()?.trim());
    }
    if jw.wiki.slot.as_deref() == Some("Archmelee") && c != "Exalted Weapon" {
        return Some(MeleeClass::ArchMelee);
    }
    MeleeClass::from_wiki(c)
}

/// The inputs melee derivation reads besides the weapon.
pub struct MeleeCtx<'a> {
    pub tables: &'a [ComboTable],
    pub rules: &'a MeleeRules,
    /// Stance id → the `Type` of its stance mod (09 `stance_fixed`: the stance whose `Type` equals the weapon's
    /// Family).
    pub stance_types: &'a BTreeMap<StanceId, Box<str>>,
    /// Stance id → its combo table.
    pub stance_tables: &'a BTreeMap<StanceId, ComboTableId>,
}

/// Adds the melee data and the synthesized heavy attack to a melee weapon `w` (07 §4.3, §9.1).
pub fn add_melee(
    cx: &MeleeCtx<'_>,
    jw: &JoinedWeapon,
    w: &mut Weapon,
    names: &mut Vec<(NameKey, Box<str>)>,
    report: &mut Report,
) {
    let Some(class) = melee_class(jw) else {
        report.warning(DataKey::CheckRuleInvariants.message().arg(
            "what",
            format!(
                "{}: melee weapon without a known class `{:?}`",
                w.unique_name, jw.wiki.class
            ),
        ));
        return;
    };
    let exalted = class == MeleeClass::ExaltedWeapon;
    let family = jw
        .wiki
        .family
        .clone()
        .or_else(|| Some(jw.wiki.name.clone()));
    // 09 stance_fixed: the stance mod whose Type equals the weapon's Family (07 E-7.0b).
    let fixed_stance = if exalted {
        family.as_deref().and_then(|f| {
            cx.stance_types
                .iter()
                .find(|(_, t)| ***t == *f)
                .map(|(id, _)| *id)
        })
    } else {
        None
    };
    let stanceless = cx
        .tables
        .iter()
        .find(|t| t.source == ComboSource::Stanceless(class))
        .map(|t| t.id)
        .or_else(|| fixed_stance.and_then(|s| cx.stance_tables.get(&s).copied()));
    let Some(stanceless) = stanceless else {
        if class != MeleeClass::ArchMelee {
            report.warning(DataKey::CheckRuleInvariants.message().arg(
                "what",
                format!(
                    "{}: no combo table for class {} (07 E-7.0b; no Neutral table)",
                    w.unique_name,
                    class.wiki_name()
                ),
            ));
        }
        return;
    };
    let names_of = [Some(&*jw.wiki.name), jw.wiki.family.as_deref()];
    let unique = names_of.iter().flatten().find_map(|n| {
        cx.tables
            .iter()
            .find(|t| matches!(&t.source, ComboSource::Unique { name } if &**name == *n))
    });
    // The tables heavy_def may draw from: the unique table, the fixed stance's table, the class's stanceless table.
    let mut cands: Vec<ComboTable> = Vec::new();
    if let Some(u) = unique {
        cands.push(u.clone());
    }
    if let Some(t) = fixed_stance.and_then(|s| cx.stance_tables.get(&s)) {
        cands.push(cx.tables[t.0 as usize].clone());
    }
    if let Some(t) = cx
        .tables
        .iter()
        .find(|t| t.source == ComboSource::Stanceless(class))
    {
        cands.push(t.clone());
    }
    let mut heavy = heavy_def(jw, &cands, cx.rules, report);
    let normal_idx = w
        .attacks
        .iter()
        .position(|a| a.roles.contains(AttackRoles::NORMAL))
        .unwrap_or(0);
    let normal_rate = w.attacks.get(normal_idx).map_or(1.0, |a| a.fire.rate);
    if let Some(h) = &heavy
        && h.attack.0 as usize != w.attacks.len()
    {
        // `HeavyDef.attack` and the spawn indices count the wiki attacks; the bundle weapon must hold exactly those.
        report.error(DataKey::CheckRuleInvariants.message().arg(
            "what",
            format!(
                "{}: HeavyDef.attack {} but {} data attacks (07 §9.1)",
                w.unique_name,
                h.attack.0,
                w.attacks.len()
            ),
        ));
        heavy = None;
    }
    if heavy.is_some()
        && let Some(n) = w.attacks.get(normal_idx).cloned()
    {
        let name = NameKey::new(format!("{}#heavy_attack", w.unique_name));
        names.push((name.clone(), "Heavy Attack".into()));
        w.attacks.push(Attack {
            key: AttackKey {
                slug: "heavy_attack".into(),
                idx: w.attacks.len() as u8,
            },
            name,
            roles: AttackRoles::HEAVY,
            shot: ShotType::Melee,
            parent: None,
            falloff: None,
            radius: None,
            forced: Default::default(),
            forced_cond: Vec::new(),
            synthesized: Some(Synthesized::HeavyFrom {
                normal: AttackIdx(normal_idx as u8),
            }),
            passives: Vec::new(),
            ..n
        });
    }
    // Exalted waves (07 E-7.43): the attacks the 9-C rows of this weapon name `Light Waves` / `Heavy Waves`.
    for (wave, slug) in [(LIGHT_WAVES, "light_waves"), (HEAVY_WAVES, "heavy_waves")] {
        let wanted = cx
            .rules
            .attack_triggers
            .iter()
            .any(|r| &*r.attack == wave && r.weapons.contains(&w.unique_name));
        if !wanted {
            continue;
        }
        let synthesized = if wave == HEAVY_WAVES {
            let Some(h) = heavy.as_ref().map(|h| h.attack) else {
                continue;
            };
            Synthesized::HeavyWavesFrom { heavy: h }
        } else {
            Synthesized::LightWavesFrom {
                normal: AttackIdx(normal_idx as u8),
            }
        };
        if let Some(n) = w.attacks.get(normal_idx).cloned() {
            let name = NameKey::new(format!("{}#{slug}", w.unique_name));
            names.push((name.clone(), wave.into()));
            w.attacks.push(Attack {
                key: AttackKey {
                    slug: slug.into(),
                    idx: w.attacks.len() as u8,
                },
                name,
                roles: AttackRoles::MELEE_PROJECTILE,
                shot: ShotType::Projectile,
                parent: None,
                falloff: None,
                radius: None,
                forced: Default::default(),
                forced_cond: Vec::new(),
                synthesized: Some(synthesized),
                passives: Vec::new(),
                ..n
            });
        }
    }
    let triggers: Vec<wfd_model::MeleeTriggerRow> = cx
        .rules
        .attack_triggers
        .iter()
        .filter(|r| r.weapons.contains(&w.unique_name))
        .map(|r| {
            let mut row = r.clone();
            row.weapons = Vec::new();
            row.attack_idx = w
                .attacks
                .iter()
                .position(|a| names.iter().any(|(k, v)| *k == a.name && **v == *r.attack))
                .map(|p| AttackIdx(p as u8));
            if row.attack_idx.is_none() {
                report.error(
                    DataKey::CheckReferences
                        .message()
                        .arg("file", "rules/melee/attack_triggers.toml")
                        .arg("id", format!("{} {}", w.unique_name, r.attack)),
                );
            }
            row
        })
        .collect();
    // Every heavy strike that spawns an attack names one of the weapon's resolved heavy rows (07 E-7.40 rule 1).
    if let Some(h) = &heavy {
        for (hi, list) in h.hits.iter().enumerate() {
            for a in list.iter().filter_map(|s| s.spawns) {
                let ok = triggers.iter().any(|r: &wfd_model::MeleeTriggerRow| {
                    r.attack_idx == Some(a)
                        && matches!(r.trigger, wfd_model::MeleeTriggerSource::Heavy { h: hh }
                            if hh.is_none_or(|x| usize::from(x) == hi + 1))
                });
                if !ok {
                    report.error(DataKey::CheckRuleInvariants.message().arg(
                        "what",
                        format!(
                            "{}: heavy {} spawns attack {} without a matching 9-C row (07 E-7.40)",
                            w.unique_name,
                            hi + 1,
                            a.0
                        ),
                    ));
                }
            }
        }
    }
    let specials = cx
        .rules
        .combo_specials
        .iter()
        .find(|(u, _)| *u == w.unique_name)
        .map(|(_, s)| s.clone())
        .unwrap_or_else(ComboSpecials::default);
    let wind_up = jw.wiki.wind_up.unwrap_or_else(|| {
        cx.rules
            .heavy_class
            .iter()
            .find(|r| r.class == class)
            .and_then(|r| r.wind_up)
            .unwrap_or(0.0)
    });
    w.melee = Some(MeleeData {
        class,
        family,
        fr_base: fr_base(jw, normal_rate),
        wind_up,
        // Zaws: D0_cb = 5 (07 E-7.42; the zaw data has no ComboDur).
        combo_dur: jw.wiki.combo_dur.or_else(|| {
            jw.wiki
                .class
                .as_deref()
                .is_some_and(|c| c.starts_with("Zaw "))
                .then_some(5.0)
        }),
        heavy_swing: None,
        follow_through: jw.wiki.follow_through.unwrap_or(0.0),
        range: jw.wiki.melee_range.unwrap_or(0.0),
        stanceless,
        unique: unique.map(|t| t.id),
        fixed_stance,
        heavy,
        triggers: triggers.into(),
        specials,
        // 07 E-7.44 (D-701): Landslide, Shattered Lash, Whipclaw and their Primes, the exalted weapons whose data
        // carry `NO_ATTACK_SPEED` (09 §3.2; Blade Storm has no weapon record). Decision: the tag identifies them.
        ability_combo: jw
            .wiki
            .compatibility_tags
            .iter()
            .any(|t| &**t == "NO_ATTACK_SPEED"),
    });
}

/// 07 E-7.41: computes κ_w for every weapon of `weapons` that uses its class heavy table and has no heavy row in
/// table 9-C, and reports where the computation and table 9-B (`rules.heavy_kappa`) disagree.
pub fn check_kappa(weapons: &[(&JoinedWeapon, &Weapon)], rules: &MeleeRules, report: &mut Report) {
    let mut by_class: BTreeMap<MeleeClass, Vec<(&JoinedWeapon, f64)>> = BTreeMap::new();
    for (jw, w) in weapons {
        let Some(md) = &w.melee else { continue };
        let Some(h) = &md.heavy else { continue };
        if !matches!(
            h.source,
            wfd_model::HeavySource::ClassTable { .. } | wfd_model::HeavySource::Breakdown9A
        ) {
            continue;
        }
        if md
            .triggers
            .iter()
            .any(|t| matches!(t.trigger, wfd_model::MeleeTriggerSource::Heavy { .. }))
        {
            continue;
        }
        let Some(pe) = &jw.pe else { continue };
        let (Some(heavy), Some(total)) = (pe.heavy_attack_damage, pe.total_damage) else {
            continue;
        };
        if total <= 0.0 {
            continue;
        }
        let r = heavy / total;
        // The wiki HeavyAttack / Normal total must agree within 0.5 %.
        let normal: f64 = w.attacks.first().map_or(0.0, |a| a.base.iter().sum());
        if let Some(wh) = jw.wiki.heavy_attack
            && normal > 0.0
            && ((wh / normal) - r).abs() > 0.005 * r
        {
            continue;
        }
        by_class.entry(md.class).or_default().push((jw, r));
    }
    for (class, list) in by_class {
        let mut freq: BTreeMap<i64, usize> = BTreeMap::new();
        for (_, r) in &list {
            *freq.entry((r * 1000.0).round() as i64).or_default() += 1;
        }
        let Some((mode, _)) = freq.iter().max_by_key(|(k, n)| (**n, -**k)) else {
            continue;
        };
        let r_mode = *mode as f64 / 1000.0;
        for (jw, r) in list {
            let computed = if (r - r_mode).abs() > 0.005 * r_mode {
                r / r_mode
            } else {
                1.0
            };
            let listed = rules
                .heavy_kappa
                .iter()
                .find(|(u, _)| *u == jw.unique_name)
                .map_or(1.0, |(_, k)| *k);
            if (computed - listed).abs() > 1e-3 {
                report.warning(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!(
                        "{} ({}): E-7.41 gives κ_w = {computed:.6}, table 9-B {listed:.6}",
                        jw.unique_name,
                        class.wiki_name()
                    ),
                ));
            }
        }
    }
}
