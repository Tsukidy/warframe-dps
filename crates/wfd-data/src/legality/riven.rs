//! Rivens (09 §12): class and binding (E-9.50, E-9.51), the traits a class can roll (E-9.55 T2, T5; §12.3), and the
//! checks of E-9.53a in order: T1/T2, roles and layout (E-9.54), T3-T6, value range (E-9.56, 04 E-4.18 in binary32).

use super::TraitRange;
use super::ctx::category_names;
use super::v;
use crate::GameData;
use wfd_model::api::{TraitRole, ValueRange};
use wfd_model::message::LegalityKey as K;
use wfd_model::{
    DamageType, ElemSel, RivenClass, RivenColumn, RivenFormula, RivenSign, RivenTraitDef,
    RivenUnit, RuleSeverity, SlotId, StatKey, Target, Violation, Weapon, WeaponClass,
};

/// The coefficient column of a riven class on a weapon (09 E-9.50; 04 §8.3): Kitgun → Pistol, Zaw → Melee, Companion →
/// the column of the weapon's class.
pub(crate) fn column(gd: &GameData, class: RivenClass, w: &Weapon) -> RivenColumn {
    match class {
        RivenClass::Rifle => RivenColumn::Rifle,
        RivenClass::Shotgun => RivenColumn::Shotgun,
        RivenClass::Pistol | RivenClass::Kitgun => RivenColumn::Pistol,
        RivenClass::Melee | RivenClass::Zaw => RivenColumn::Melee,
        RivenClass::Archgun => RivenColumn::Archgun,
        RivenClass::Companion => match w.class {
            WeaponClass::Shotgun => RivenColumn::Shotgun,
            WeaponClass::Pistol
            | WeaponClass::DualPistols
            | WeaponClass::ShotgunSidearm
            | WeaponClass::Thrown
            | WeaponClass::DualShotguns
            | WeaponClass::Tome => RivenColumn::Pistol,
            WeaponClass::Melee => RivenColumn::Melee,
            WeaponClass::Rifle
            | WeaponClass::Sniper
            | WeaponClass::Bow
            | WeaponClass::Launcher
            | WeaponClass::Speargun
            | WeaponClass::Crossbow => RivenColumn::Rifle,
            _ => {
                let names = category_names(gd, w.categories);
                if w.melee.is_some() || names.contains(&"Melee") {
                    RivenColumn::Melee
                } else if names.contains(&"Shotgun") {
                    RivenColumn::Shotgun
                } else if names.contains(&"Pistol") {
                    RivenColumn::Pistol
                } else {
                    RivenColumn::Rifle
                }
            }
        },
    }
}

/// The element a trait's template adds (`None` for a non-element trait).
fn element(t: &RivenTraitDef) -> Option<DamageType> {
    match t.template.as_ref().map(|e| &e.target) {
        Some(Target::Element(ElemSel::Type(d))) => Some(*d),
        _ => None,
    }
}

/// The physical type a trait adds (its template targets `sum_phys[t]`, 04 §8.1 "Impact, Puncture, Slash"): the traits
/// E-9.57 checks, read from the data rather than from trait ids.
fn physical(t: &RivenTraitDef) -> Option<DamageType> {
    match t.template.as_ref().map(|e| &e.target) {
        Some(Target::Stat(StatKey::Phys(ips))) => Some(ips.damage_type()),
        _ => None,
    }
}

/// The weapon's default attack for E-9.57: `_TooltipAttackDisplay`, else the first attack. The model has no
/// default-attack marker; the first attack of `Weapon.attacks` is used, which is the tooltip attack only when the
/// pipeline orders it first (CONTRACTS.md T04-R1).
fn default_attack(w: &Weapon) -> Option<&wfd_model::Attack> {
    w.attacks.first()
}

/// T5's availability of a trait for a class: the trait's `classes` (empty = every class with a coefficient).
fn class_allows(t: &RivenTraitDef, class: RivenClass) -> bool {
    t.classes.is_empty() || t.classes.contains(&class)
}

/// See [`super::riven_traits_for`].
pub(crate) fn traits_for<'g>(gd: &'g GameData, w: &Weapon) -> Vec<&'g RivenTraitDef> {
    let Some(class) = w.riven_class else {
        return Vec::new();
    };
    let col = column(gd, class, w);
    gd.bundle()
        .rules
        .riven_traits
        .iter()
        .filter(|t| t.coeff.contains_key(&col) && class_allows(t, class))
        .filter(|t| !(class == RivenClass::Companion && t.vintage_companion))
        .collect()
}

/// 04 E-4.18 in binary32, left to right: v = b × 10 × (r + 1) × D × L × W, W = 0.9f + 0.2f·u.
pub(crate) fn e418(f: &RivenFormula, b: f64, r: u8, l: f64, u: f32) -> f32 {
    let w = f.quality_min as f32 + f.quality_span as f32 * u;
    let mut x = b as f32 * f.scale as f32;
    x *= f32::from(r) + 1.0;
    x *= f.disposition as f32;
    x *= l as f32;
    x * w
}

/// One display unit of a trait (09 E-9.56 tolerance: 0.001 for percentage traits, 0.01 for faction ×, 0.1 for m, s
/// and counts).
fn tolerance(t: &RivenTraitDef) -> f64 {
    match t.input {
        RivenUnit::Percent => 0.001,
        RivenUnit::FactionMultiplier => 0.01,
        RivenUnit::Absolute => 0.1,
    }
}

/// The checks of 09 E-9.53a for a riven on `w` in `slot`: one [`TraitRange`] per trait and the violations
/// (`riven.binding`, `riven.trait`, `riven.layout`, `riven.range`, `riven.physical`, `rank.range`).
pub(crate) fn check_riven(
    gd: &GameData,
    w: &Weapon,
    riven: &wfd_model::Riven,
    slot: Option<SlotId>,
) -> (Vec<TraitRange>, Vec<Violation>) {
    let f = &gd.bundle().rules.riven_formula;
    let slots: Vec<SlotId> = slot.into_iter().collect();
    let mut out = Vec::new();
    // E-9.11: rank 0..=8.
    let rank = riven.rank.unwrap_or(f.max_rank);
    if rank > f.max_rank {
        out.push(
            v(K::RankRange, &slots)
                .arg("item", "riven")
                .arg("rank", f64::from(rank))
                .arg("max", f64::from(f.max_rank))
                .done(),
        );
    }
    // E-9.51: class and family.
    let family_ok = riven.family.as_deref().is_none_or(|fam| {
        w.riven_family
            .as_deref()
            .is_some_and(|wf| wf.trim().eq_ignore_ascii_case(fam.trim()))
    });
    if w.riven_class != Some(riven.class) || !family_ok {
        out.push(
            v(K::RivenBinding, &slots)
                .arg("class", class_name(riven.class))
                .done(),
        );
    }
    let col = column(gd, riven.class, w);
    let defs = &gd.bundle().rules.riven_traits;
    let n = riven.traits.len();
    let mut ranges: Vec<TraitRange> = riven
        .traits
        .iter()
        .map(|t| TraitRange {
            trait_id: t.trait_id.clone(),
            role: None,
            range: None,
        })
        .collect();
    // Step 1: T1 (distinct ids) and T2 (a coefficient for the riven's column).
    let mut def: Vec<Option<(&RivenTraitDef, f64)>> = vec![None; n];
    let trait_v = |id: &str, sev: RuleSeverity| {
        v(K::RivenTrait, &slots)
            .severity(sev)
            .arg("trait_id", id)
            .done()
    };
    for (i, t) in riven.traits.iter().enumerate() {
        let repeated = riven.traits[..i].iter().any(|p| p.trait_id == t.trait_id);
        let d = defs.iter().find(|d| d.id == t.trait_id);
        let b = d
            .and_then(|d| d.coeff.get(&col).copied())
            .filter(|b| *b != 0.0);
        match (repeated, d, b) {
            (false, Some(d), Some(b)) if class_allows(d, riven.class) || d.spliced => {
                def[i] = Some((d, b));
            }
            _ => out.push(trait_v(&t.trait_id, RuleSeverity::Illegal)),
        }
    }
    // Step 2: roles and layout (E-9.54).
    let mut sgn = vec![0i8; n];
    for i in 0..n {
        if let Some((_, b)) = def[i] {
            let q = riven.traits[i].value / b;
            sgn[i] = if q > 0.0 {
                1
            } else if q < 0.0 {
                -1
            } else {
                0
            };
            ranges[i].role = match sgn[i] {
                1 => Some(TraitRole::Positive),
                -1 => Some(TraitRole::Negative),
                _ => None,
            };
        }
    }
    let n_pos = sgn.iter().filter(|s| **s == 1).count() as u8;
    let n_neg = sgn.iter().filter(|s| **s == -1).count() as u8;
    let layout_ok = (2..=3).contains(&n_pos) && n_neg <= 1;
    if !layout_ok {
        out.push(
            v(K::RivenLayout, &slots)
                .arg("positive", f64::from(n_pos))
                .arg("negative", f64::from(n_neg))
                .done(),
        );
    }
    // Step 3: T3-T6.
    let mut passed = vec![false; n];
    let mut spliced_seen = false;
    let mut elements = 0;
    for i in 0..n {
        let Some((d, _)) = def[i] else { continue };
        if sgn[i] == 0 {
            continue;
        }
        let sign_rule = if d.spliced {
            RivenSign::PositiveOnly
        } else {
            d.sign
        };
        let t3 = match sign_rule {
            RivenSign::Any => None,
            RivenSign::PositiveOnly => (sgn[i] != 1).then_some(RuleSeverity::Illegal),
            RivenSign::PositiveOnlyUnverified => {
                (sgn[i] != 1).then_some(RuleSeverity::IllegalUnverified)
            }
            RivenSign::NegativeOnly => (sgn[i] != -1).then_some(RuleSeverity::Illegal),
        };
        // T5: at most one spliced trait, available for the class.
        let t5 = d.spliced && (spliced_seen || !class_allows(d, riven.class));
        spliced_seen |= d.spliced;
        // T6: at most three primary elements.
        let primary =
            !d.spliced && element(d).is_some_and(|e| DamageType::PRIMARY_ELEMENTS.contains(&e));
        if primary {
            elements += 1;
        }
        let t6 = primary && elements > 3;
        if let Some(sev) = t3 {
            out.push(trait_v(&d.id, sev));
        } else if t5 || t6 {
            out.push(trait_v(&d.id, RuleSeverity::Illegal));
        } else {
            passed[i] = true;
        }
    }
    // Step 4: value range (E-9.56).
    let row = f
        .layouts
        .iter()
        .find(|r| r.positives == n_pos && r.negatives == n_neg);
    if layout_ok && let Some(row) = row {
        for i in 0..n {
            let Some((d, b)) = def[i] else { continue };
            if !passed[i] {
                continue;
            }
            let l = if sgn[i] == 1 {
                Some(row.l_pos)
            } else {
                row.l_neg
            };
            let Some(l) = l else { continue };
            let e0 = e418(f, b, rank, l, 0.0);
            let e1 = e418(f, b, rank, l, 1.0);
            let (lo, hi) = (f64::from(e0.min(e1)), f64::from(e0.max(e1)));
            ranges[i].range = Some(ValueRange { min: lo, max: hi });
            let x = riven.traits[i].value;
            let tol = tolerance(d);
            if x < lo - tol || x > hi + tol {
                out.push(
                    v(K::RivenRange, &slots)
                        .arg("trait_id", &*d.id)
                        .arg("value", x)
                        .arg("min", lo)
                        .arg("max", hi)
                        .done(),
                );
            }
        }
    }
    // E-9.57 (warning): a physical trait on a weapon whose default attack has ≤ 25 % of that type.
    for (i, t) in riven.traits.iter().enumerate() {
        let Some(ty) = def[i].and_then(|(d, _)| physical(d)) else {
            continue;
        };
        if let Some(a) = default_attack(w) {
            let total: f64 = a.base.iter().sum();
            let share = if total > 0.0 {
                a.base[ty.index()] / total
            } else {
                0.0
            };
            if share <= 0.25 {
                out.push(
                    v(K::RivenPhysical, &slots)
                        .severity(RuleSeverity::Warning)
                        .arg("trait_id", &*t.trait_id)
                        .done(),
                );
            }
        }
    }
    (ranges, out)
}

fn class_name(c: RivenClass) -> &'static str {
    match c {
        RivenClass::Rifle => "rifle",
        RivenClass::Shotgun => "shotgun",
        RivenClass::Pistol => "pistol",
        RivenClass::Kitgun => "kitgun",
        RivenClass::Melee => "melee",
        RivenClass::Zaw => "zaw",
        RivenClass::Archgun => "archgun",
        RivenClass::Companion => "companion",
    }
}
