//! The checks of pipeline.md §7 that read derived records: applicability (the item's compatibility slot), rule
//! invariants, spec anchors (00 §3.8), and the exalted and zoom gates (contract review N-1, P3-2).

use super::ValidationConfig;
use crate::Report;
use crate::render::max_value;
use wfd_model::message::DataKey;
use wfd_model::{
    AttackRoles, Bundle, ComboType, DamageType, EffectDef, ExaltedScaling, FactionSel, ItemKind,
    ModSlotType, StatKey, Target, WeaponSlot, WeaponTraits,
};

/// The inputs of spec 00 §3.8 (the worked example): the mods at maximum rank with exactly these effect values.
pub const SPEC_ANCHORS: [(&str, &str, f64); 8] = [
    ("Serration", "base_dmg", 1.65),
    ("Split Chamber", "multishot", 0.90),
    ("Point Strike", "cc_rel", 1.50),
    ("Vital Sense", "cd_rel", 1.20),
    ("Infected Clip", "TOX", 0.90),
    ("Stormbringer", "ELE", 0.90),
    ("Primed Bane of Grineer", "grineer", 0.55),
    ("Speed Trigger", "fire_rate", 0.60),
];

fn target_key(e: &EffectDef) -> String {
    match &e.target {
        Target::Stat(k) => k.name(),
        Target::Element(wfd_model::ElemSel::Type(t)) => t.name().to_owned(),
        Target::Faction(FactionSel::Of(v)) => v
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(","),
        Target::Faction(FactionSel::Any) => "any".into(),
        Target::Mult(g) => format!("mult:{g}"),
        _ => String::new(),
    }
}

/// Stats only melee attacks have (07): combo, attack speed, heavy attacks, Tennokai, glaive explosions.
pub fn melee_only(k: StatKey) -> bool {
    matches!(
        k,
        StatKey::AttackSpeed
            | StatKey::InitialCombo
            | StatKey::ComboDur
            | StatKey::ComboDurFlat
            | StatKey::HeavyEff
            | StatKey::WindUp
            | StatKey::ComboAcc
            | StatKey::ComboRc
            | StatKey::ComboCurse
            | StatKey::ComboGainExt
            | StatKey::ComboDecay
            | StatKey::TennokaiChance
            | StatKey::TennokaiWindow
            | StatKey::TennokaiEvery
            | StatKey::GlaiveVolatileChance
    )
}

/// Stats only ranged attacks have (06): multishot (02 E-10: melee has none), magazine, reload, ammo, charge, fire rate
/// (the melee model reads attack speed only, 07 §5.2).
pub fn ranged_only(k: StatKey) -> bool {
    matches!(
        k,
        StatKey::FireRate
            | StatKey::FireMult
            | StatKey::LockFireRate
            | StatKey::Multishot
            | StatKey::MultishotBaseAdd
            | StatKey::Magazine
            | StatKey::MagazineFlat
            | StatKey::ReloadSpeed
            | StatKey::AmmoEff
            | StatKey::ChargeRate
            | StatKey::MultishotAmmo
    )
}

/// The attack roles only melee weapons have.
pub const MELEE_ROLES: AttackRoles = AttackRoles::HEAVY
    .union(AttackRoles::SLAM)
    .union(AttackRoles::HEAVY_SLAM)
    .union(AttackRoles::SLIDE);

/// Applicability (pipeline.md §7): a stat that exists only for some weapon classes, or a scope role no compatible
/// weapon has, on a weapon mod whose slot cannot hold such a weapon. An effect whose own scope names other slots (a
/// melee mod's secondary-weapon line) is checked against those slots.
pub fn check_applicability(b: &Bundle, report: &mut Report) {
    for it in &b.items {
        let ItemKind::WeaponMod { .. } = it.kind else {
            continue;
        };
        let Some(slot) = it.compat.slot_type else {
            continue;
        };
        for e in &it.effects {
            let slots: Vec<WeaponSlot> = if e.scope.weapon.slots.is_empty() {
                match slot {
                    ModSlotType::Primary => vec![WeaponSlot::Primary],
                    ModSlotType::Secondary => vec![WeaponSlot::Secondary],
                    ModSlotType::Melee => vec![WeaponSlot::Melee],
                    ModSlotType::ArchGun => vec![WeaponSlot::ArchGun],
                    _ => continue,
                }
            } else {
                e.scope.weapon.slots.to_vec()
            };
            let melee = slots.iter().all(|s| *s == WeaponSlot::Melee);
            let ranged = slots.iter().all(|s| {
                matches!(
                    s,
                    WeaponSlot::Primary | WeaponSlot::Secondary | WeaponSlot::ArchGun
                )
            });
            let bad = match &e.target {
                Target::Stat(k) => (ranged && melee_only(*k)) || (melee && ranged_only(*k)),
                _ => false,
            } || (ranged
                && (e.scope.attacks.any_of.intersects(MELEE_ROLES)
                    || e.scope_factor
                        .iter()
                        .any(|f| f.when.attacks.any_of.intersects(MELEE_ROLES))));
            if bad {
                report.error(
                    DataKey::CheckApplicability
                        .message()
                        .arg("effect", format!("{}#{}", it.unique_name, e.id))
                        .arg("stat", target_key(e)),
                );
            }
        }
    }
}

/// Whether melee weapon `w` resolves a combo table for Neutral by 07 E-7.0b without a player-chosen stance: the
/// weapon-unique table U (without `FromWeapon`), the fixed stance of exalted melee (`FromWeapon` accepted), else the
/// stanceless table of its class. `None` for a weapon without melee data.
pub fn resolves_neutral(b: &Bundle, w: &wfd_model::Weapon) -> Option<bool> {
    let m = w.melee.as_ref()?;
    let table = |id: wfd_model::ComboTableId, from_weapon_ok: bool| {
        b.combo_tables.iter().find(|t| t.id == id).is_some_and(|t| {
            t.combos
                .iter()
                .any(|c| c.kind == ComboType::Neutral && (from_weapon_ok || !c.from_weapon))
        })
    };
    let exalted = w.traits.contains(WeaponTraits::EXALTED);
    let stance = m
        .fixed_stance
        .and_then(|s| b.stances.iter().find(|x| x.id == s))
        .map(|s| s.table);
    Some(
        m.unique.is_some_and(|u| table(u, false))
            || stance.is_some_and(|t| table(t, exalted))
            || table(m.stanceless, false),
    )
}

/// Rule invariants: status caps > 0, every weapon has an attack, every attack a damage type (a warning, T19-R7) and a
/// fire model, every melee weapon resolves a combo table for Neutral (07 E-7.0b), every faction 18 modifiers (05 §5.1;
/// `DamageVec` holds every type, so the count is structural).
///
/// Fire model: a listed rate (> 0, `Infinity` for Lanka) or a charge time; a child attack fires with its parent
/// (06 E-6.23) and a modular part takes its rate from the assembled weapon (06 §11), so those may list 0; a NaN rate
/// is always an error. Neutral: 07 E-7.0b names the weapons for which "combo K does not exist" (Bayonet Neutral,
/// every combo of Diwata and of the pseudo-exalted weapons); those are exempt, every other melee weapon is an error.
pub fn check_rule_invariants(b: &Bundle, report: &mut Report) {
    let msg = |w: String| DataKey::CheckRuleInvariants.message().arg("what", w);
    for s in &b.rules.status {
        if s.cap == Some(0) {
            report.error(msg(format!("status cap of {:?} is 0", s.status)));
        }
    }
    for w in &b.weapons {
        if w.attacks.is_empty() {
            report.error(msg(format!("{} has no attack", w.unique_name)));
        }
        for a in &w.attacks {
            let sum: f64 = a.base.iter().sum();
            if (sum.is_nan() || sum <= 0.0) && a.forced.is_empty() {
                report.warning(msg(format!(
                    "{}/{} has no damage type",
                    w.unique_name, a.key.slug
                )));
            }
            let f = &a.fire;
            let listed = f.rate > 0.0 || f.charge_time.is_some_and(|c| c > 0.0);
            let inherited = a.parent.is_some() || w.modular.is_some();
            if f.rate.is_nan() || !(listed || inherited) {
                report.error(msg(format!(
                    "{}/{} has no fire model (rate {})",
                    w.unique_name, a.key.slug, f.rate
                )));
            }
        }
        if resolves_neutral(b, w) == Some(false) {
            let m = w.melee.as_ref().map(|m| m.class);
            let exempt = m == Some(wfd_model::MeleeClass::Bayonet)
                || w.traits.contains(WeaponTraits::PSEUDO_EXALTED)
                || (w.traits.contains(WeaponTraits::EXALTED)
                    && w.melee.as_ref().is_some_and(|m| {
                        // "Diwata's Razorwing … [has] no D:Stances table": no stance, or a table without combos.
                        m.fixed_stance
                            .and_then(|s| b.stances.iter().find(|x| x.id == s))
                            .and_then(|s| b.combo_tables.iter().find(|t| t.id == s.table))
                            .is_none_or(|t| t.combos.is_empty())
                    }));
            if !exempt {
                report.error(msg(format!(
                    "{} resolves no combo table for Neutral (07 E-7.0b)",
                    w.unique_name
                )));
            }
        }
    }
    for f in &b.rules.factions {
        if f.type_mods.len() != DamageType::N {
            report.error(msg(format!(
                "faction {} has {} modifiers",
                f.slug,
                f.type_mods.len()
            )));
        }
    }
}

/// Spec anchors (00 §3.8): the mods of the worked example exist with exactly the listed values at maximum rank, and
/// Braton Prime's normal attack and the Lancer are in the bundle.
pub fn check_spec_anchors(b: &Bundle, report: &mut Report) {
    let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
    for (name, target, v) in SPEC_ANCHORS {
        let ok = b.items.iter().any(|i| {
            en(&i.name) == name
                && matches!(i.kind, ItemKind::WeaponMod { .. })
                && i.effects.iter().any(|e| {
                    target_key(e) == target
                        && max_value(&e.value).is_some_and(|x| (x - v).abs() < 1e-12)
                })
        });
        if !ok {
            report.error(
                DataKey::CheckSpecAnchors
                    .message()
                    .arg("item", format!("{name} {target} {v}")),
            );
        }
    }
    let braton = b
        .weapons
        .iter()
        .find(|w| w.unique_name.as_str() == "/Lotus/Weapons/Tenno/Rifle/BratonPrime");
    let ok = braton.and_then(|w| w.attacks.first()).is_some_and(|a| {
        (
            a.base[DamageType::IMP.index()],
            a.base[DamageType::PUN.index()],
            a.base[DamageType::SLA.index()],
        ) == (1.75, 12.25, 21.0)
            && (a.cc, a.cd, a.sc, a.fire.rate) == (0.12, 2.0, 0.26, 9.58)
    });
    if !ok {
        report.error(
            DataKey::CheckSpecAnchors
                .message()
                .arg("item", "Braton Prime normal attack"),
        );
    }
    let lancer = b
        .enemies
        .iter()
        .find(|e| e.unique_name.as_str() == "wfd:enemy/grineer/lancer");
    if !lancer.is_some_and(|e| (e.health, e.armor, e.base_level) == (100.0, 100.0, 1)) {
        report.error(DataKey::CheckSpecAnchors.message().arg("item", "Lancer"));
    }
}

/// The exalted weapons of a bundle (pseudo-exalted ones excluded) with an `exalted` entry, and all of them: the count
/// of T29's `min_modelled.exalted` (pipeline.md §7, P3-2).
pub fn exalted_counts(b: &Bundle) -> (u32, u32) {
    let exalted: Vec<&wfd_model::Weapon> = b
        .weapons
        .iter()
        .filter(|w| {
            w.traits.contains(WeaponTraits::EXALTED)
                && !w.traits.contains(WeaponTraits::PSEUDO_EXALTED)
        })
        .collect();
    let present = exalted.iter().filter(|w| w.exalted.is_some()).count() as u32;
    (present, exalted.len() as u32)
}

/// Exalted and zoom gates (pipeline.md §7, contract review N-1, P3-2): each `exalted` override that cites 01 Table
/// 4.3-A equals the row naming the weapon (model and per-rank values), and each `[[attack]]` `exalted_s` of such a
/// file equals one series of that row (the weapon's own, or an attack's: Noctua's active attack) on a model-1 row;
/// every exalted weapon without an `exalted` entry is counted against T29's `min_modelled.exalted` (a warning, an
/// error only below that minimum); a zoom-level attack names a level the weapon has.
pub fn check_exalted_and_zoom(b: &Bundle, v: &ValidationConfig, report: &mut Report) {
    let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
    let close = |a: &[f64], b: &[f64]| {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
    };
    for (path, o) in &v.weapon_overrides {
        let cites = o.sources.iter().any(|s| s.contains("4.3-A"));
        let Some(w) = b.weapons.iter().find(|w| w.unique_name == o.id) else {
            continue;
        };
        let name = en(&w.name);
        let Some(row) = v.exalted_rows.iter().find(|r| r.weapons.contains(&name)) else {
            continue;
        };
        if !cites {
            continue;
        }
        for a in &o.attacks {
            let Some(s) = &a.exalted_s else { continue };
            let ok = row.model == 1
                && std::iter::once(&row.values)
                    .chain(&row.attack_values)
                    .any(|r| close(s, r));
            if !ok {
                report.error(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!(
                        "{}: `exalted_s` of {name} \"{}\" disagrees with 01 Table 4.3-A",
                        path.display(),
                        a.name
                    ),
                ));
            }
        }
        let Some(ex) = &o.exalted else { continue };
        let (model, vals): (u8, Vec<f64>) = match ex {
            ExaltedScaling::BaseXStr { s } => (1, s.to_vec()),
            ExaltedScaling::MultInA { m } => (2, m.to_vec()),
            ExaltedScaling::Peacemaker { p } => (3, p.to_vec()),
            ExaltedScaling::None | ExaltedScaling::OutOfScope => (0, Vec::new()),
        };
        let same = model == row.model && (row.values.is_empty() || close(&vals, &row.values));
        if !same {
            report.error(DataKey::CheckRuleInvariants.message().arg(
                "what",
                format!(
                    "{}: `exalted` of {name} disagrees with 01 Table 4.3-A",
                    path.display()
                ),
            ));
        }
    }
    let (present, total) = exalted_counts(b);
    let missing = total - present;
    let min = v
        .coverage
        .iter()
        .filter(|(_, f)| &*f.task == "T29")
        .filter_map(|(_, f)| f.min_modelled.get("exalted").copied())
        .max()
        .unwrap_or(0);
    let m = DataKey::CheckCoverage
        .message()
        .arg("kind", "exalted (weapons with an `exalted` entry, T29)")
        .arg("count", present)
        .arg("minimum", min);
    if present < min {
        report.error(m);
    } else if missing > 0 {
        report.warning(m);
    }
    for (path, o) in &v.attack_overrides {
        let Some(w) = b.weapons.iter().find(|w| w.unique_name == o.weapon) else {
            continue;
        };
        for a in &o.attacks {
            if let Some(z) = a.zoom_level
                && usize::from(z) >= w.zoom.len()
            {
                report.error(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!("{}: {} zoom level {z} (06 §9.1)", path.display(), a.name),
                ));
            }
        }
    }
}

/// The checks of pipeline.md §7 that need the derived bundle (run after derive by `emit::run_build`).
pub fn validate_bundle(b: &Bundle, v: &ValidationConfig, report: &mut Report) {
    check_applicability(b, report);
    check_rule_invariants(b, report);
    check_spec_anchors(b, report);
    check_exalted_and_zoom(b, v, report);
}
