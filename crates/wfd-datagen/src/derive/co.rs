//! Tier 2 on attacks (pipeline.md §5.2, §6.2): the Condition Overload data of every attack. A 04 §2.14 catalogue row
//! (D1) resolves to bundle attacks by weapon name and data `AttackName` (with `overrides/co_names.toml`); every other
//! attack takes the first matching default of 04 §2.5 (D2-D6). An unresolved row is a build error (04 §2.14
//! "Resolution rule": it never falls back to a default).

use super::overrides::CoNamesFile;
use crate::Report;
use crate::spec_tables::{CoCatalogueRow, CoDefaultRow};
use std::collections::BTreeMap;
use wfd_model::message::DataKey;
use wfd_model::{
    AttackRoles, CoBehaviour, CoDefaults, CoSpec, ItemId, ShotType, Weapon, WeaponSlot,
};

/// Attack names of each weapon in bundle order (the wiki `AttackName`s).
pub type AttackNames = Vec<Vec<Box<str>>>;

fn total(b: &wfd_model::DamageVec) -> f64 {
    b.iter().sum()
}

/// The 04 §2.5 default of attack `i` of `w` (D2-D6).
fn default_for(w: &Weapon, i: usize, d: &CoDefaults, ratio_rows: &[CoDefaultRow]) -> CoSpec {
    let a = &w.attacks[i];
    let melee = matches!(w.slot, WeaponSlot::Melee | WeaponSlot::ArchMelee) || w.melee.is_some();
    let parent = a.parent.map(|p| &w.attacks[p.0 as usize]);
    let formula = |id: &str| {
        ratio_rows
            .iter()
            .any(|r| &*r.id == id && r.ratio_formula.is_some())
    };
    let parent_ratio = |spec: &mut CoSpec| {
        if let Some(p) = parent
            && total(&a.base) > 0.0
        {
            spec.ratio = total(&p.base) / total(&a.base);
        }
    };
    if melee
        && (a.shot == ShotType::Aoe
            || a.roles
                .intersects(AttackRoles::SLAM | AttackRoles::HEAVY_SLAM | AttackRoles::EXPLOSION))
    {
        return d.melee_radial.clone();
    }
    if a.shot == ShotType::Aoe
        && let Some(p) = parent
    {
        return match p.shot {
            ShotType::Projectile | ShotType::Thrown => d.projectile_radial_child.clone(),
            ShotType::Beam => d.beam_aoe.clone(),
            _ => {
                let mut s = d.hitscan_radial_child.clone();
                if formula("D4") {
                    parent_ratio(&mut s);
                }
                s
            }
        };
    }
    if a.shot == ShotType::Projectile
        && parent.is_some_and(|p| matches!(p.shot, ShotType::Projectile | ShotType::Thrown))
    {
        let mut s = d.projectile_child.clone();
        if formula("D5a") {
            parent_ratio(&mut s);
        }
        return s;
    }
    if (a.shot == ShotType::Aoe && parent.is_none()) || a.shot == ShotType::Discharge {
        return d.standalone_aoe.clone();
    }
    d.other.clone()
}

/// The first value of a `B listed` cell (`35`, `100 or 124 (with Evolution II)`, `500 + 100` → 500); `None` for `–`
/// and cells without a leading number (`2x Zaw Base`).
fn listed_base(cell: &str) -> Option<f64> {
    cell.split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
        .filter(|v| *v > 0.0)
}

/// 04 §2.14 column notes: where the page's `B listed` differs from the data attack's total base, the ratio is kept
/// unchanged and "the data-build report lists every such row" (one warning per row, weapon and attack; the tolerance
/// covers the page's rounding to whole numbers: 0.5 or 1 %, whichever is larger). For a weapon family row with
/// `co_ref = parent`, the line also gives the per-variant ratio of 04 §2.6, B(parent of this variant)/B(a of this
/// variant), which the pipeline does not apply (Decision T18-R15: §2.14 keeps the row's ratio and names the Braton
/// family among its examples).
fn listed_vs_data(
    w: &Weapon,
    ai: usize,
    row: &CoCatalogueRow,
    wname: &str,
    attack: &str,
    report: &mut Report,
) {
    let a = &w.attacks[ai];
    let data = total(&a.base);
    let family = row.weapons.len() > 1 && row.co_ref == wfd_model::CoRef::Parent;
    let recompute = a
        .parent
        .map(|p| total(&w.attacks[p.0 as usize].base))
        .filter(|p| family && *p > 0.0 && data > 0.0)
        .map(|p| p / data);
    let differs = listed_base(&row.b_listed)
        .is_some_and(|l| (l - data).abs() > (0.01 * l.max(data)).max(0.5));
    let recompute_differs = recompute.is_some_and(|r| (r - row.ratio).abs() > 1e-3);
    if !(differs || recompute_differs) {
        return;
    }
    let mut what = format!(
        "04 §2.14 row {} {wname} `{attack}`: B listed {} vs data total base {data}; ratio {} kept (04 §2.14 column \
         notes)",
        row.row, row.b_listed, row.ratio
    );
    if let Some(r) = recompute.filter(|_| recompute_differs) {
        what.push_str(&format!(
            "; family row with co_ref = parent: 04 §2.6 per-variant ratio B(parent)/B(a) = {r:.4}, not applied \
             (T18-R15)"
        ));
    }
    report.warning(DataKey::CheckRuleInvariants.message().arg("what", what));
}

/// Sets `Attack.co` on every attack of `weapons`: catalogue rows first (D1), then the defaults. `english` maps a
/// weapon's English name to its index; `item_by_name` resolves `off_with=…` augments; `out_of_scope` names the data
/// weapons the bundle does not carry (a row naming one is reported, not an error).
#[allow(clippy::too_many_arguments)]
pub fn assign_co(
    weapons: &mut [Weapon],
    attack_names: &AttackNames,
    english: &BTreeMap<String, Vec<usize>>,
    rows: &[CoCatalogueRow],
    defaults: &CoDefaults,
    default_rows: &[CoDefaultRow],
    co_names: &CoNamesFile,
    item_by_name: &BTreeMap<String, ItemId>,
    out_of_scope: &std::collections::BTreeSet<String>,
    report: &mut Report,
) {
    let mut assigned: BTreeMap<(usize, usize), u16> = BTreeMap::new();
    let mut child_none: Vec<(usize, usize)> = Vec::new();
    let weapon_alias: BTreeMap<&str, &str> = co_names
        .weapon
        .iter()
        .map(|w| (&*w.catalogue, &*w.weapon))
        .collect();
    let unresolved = |report: &mut Report, row: u16, what: String| {
        report.error(
            DataKey::CheckReferences
                .message()
                .arg("file", format!("04 §2.14 row {row}"))
                .arg("id", what),
        );
    };
    for row in rows {
        // A row without a data attack applies to an attack another document synthesizes under the row's attack name
        // (07 E-7.43 waves `Light Waves`, `Heavy Waves`; 04 §2.14 column note); otherwise it is not modelled.
        let synthesized_only = row.has_flag("no_data_attack");
        if synthesized_only
            && !matches!(
                &*row.attack,
                wfd_model::LIGHT_WAVES | wfd_model::HEAVY_WAVES
            )
        {
            continue;
        }
        let mut spec = row.co_spec();
        if let Some(aug) = row.flag_value("off_with") {
            match item_by_name.get(aug) {
                Some(id) => spec.off_with.push(*id),
                None => unresolved(report, row.row, format!("off_with item `{aug}`")),
            }
        }
        for wname in &row.weapons {
            let bundle_name = weapon_alias.get(&**wname).copied().unwrap_or(wname);
            let Some(ws) = english.get(bundle_name) else {
                if out_of_scope.contains(bundle_name) {
                    // A data weapon outside the tool's scope (amps, overview §1.3): the row resolves to a data
                    // weapon the bundle does not carry.
                    report.warning(DataKey::CheckReferences.message().arg("file", format!("04 §2.14 row {}", row.row)).arg(
                        "id",
                        format!("weapon `{wname}` is outside the bundle's scope (overview §1.3): row not applied"),
                    ));
                } else {
                    unresolved(report, row.row, format!("weapon `{wname}`"));
                }
                continue;
            };
            let overridden: Vec<&Box<str>> = co_names
                .row
                .iter()
                .filter(|r| r.row == row.row && r.weapon.as_deref().is_none_or(|w| w == &**wname))
                .flat_map(|r| r.data_attacks.iter())
                .collect();
            let names: Vec<(Box<str>, Option<&str>)> = if synthesized_only {
                vec![(row.attack.clone(), None)]
            } else if overridden.is_empty() {
                row.data_attacks
                    .iter()
                    .filter(|d| d.weapon.as_deref().is_none_or(|w| w == &**wname))
                    .map(|d| (d.name.clone(), d.parent_variant.as_deref()))
                    .collect()
            } else {
                overridden.into_iter().map(|n| (n.clone(), None)).collect()
            };
            if names.is_empty() {
                unresolved(
                    report,
                    row.row,
                    format!("{wname}: no data attack for this weapon"),
                );
            }
            for &wi in ws {
                for (n, parent_variant) in &names {
                    let Some(ai) = attack_names[wi].iter().position(|x| x == n) else {
                        if !synthesized_only {
                            unresolved(report, row.row, format!("{wname}: attack `{n}`"));
                        }
                        continue;
                    };
                    if let Some(prev) = assigned.get(&(wi, ai)) {
                        let old = &weapons[wi].attacks[ai].co;
                        let agree = old.behaviour == spec.behaviour
                            && (old.ratio - spec.ratio).abs() < 1e-9;
                        if !agree && parent_variant.is_none() {
                            report.error(DataKey::CheckRuleInvariants.message().arg(
                                "what",
                                format!(
                                    "04 §2.14 rows {prev} and {} disagree on {wname} `{n}`",
                                    row.row
                                ),
                            ));
                        } else if parent_variant.is_some() {
                            report.warning(DataKey::CheckRuleInvariants.message().arg(
                                "what",
                                format!(
                                    "04 §2.14 row {} (parent_variant {}) on {wname} `{n}`: the attack keeps row {prev} \
                                     (one CoSpec per attack)",
                                    row.row,
                                    parent_variant.unwrap_or_default()
                                ),
                            ));
                        }
                        continue;
                    }
                    weapons[wi].attacks[ai].co = spec.clone();
                    assigned.insert((wi, ai), row.row);
                    listed_vs_data(&weapons[wi], ai, row, wname, n, report);
                    if row.child_none() {
                        child_none.push((wi, ai));
                    }
                }
            }
        }
    }
    for (wi, w) in weapons.iter_mut().enumerate() {
        for ai in 0..w.attacks.len() {
            if assigned.contains_key(&(wi, ai)) {
                continue;
            }
            let mut spec = default_for(w, ai, defaults, default_rows);
            if let Some(p) = w.attacks[ai].parent
                && child_none.contains(&(wi, p.0 as usize))
            {
                spec.behaviour = CoBehaviour::None;
            }
            w.attacks[ai].co = spec;
        }
    }
}
