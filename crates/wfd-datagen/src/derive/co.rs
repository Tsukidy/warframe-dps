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

/// The tolerance of "differs from the listed one" (04 §2.6, report lines of family `parent` rows): half a unit in the
/// fourth decimal, the most the 04 §2.14 ρ_co column lists (0.7143, 3.3333, 3.8163), so a recomputed ratio that
/// rounds to the listed value is the listed ratio and any larger difference is reported (Decision; 04 §2.6 gives no
/// tolerance). A family row listing fewer decimals (as the single-weapon row 181 lists 0.33 for 1000/3000) would have
/// each variant reported against its data ratio.
const LISTED_RATIO_ROUNDING: f64 = 5e-5;

/// `true` for a weapon family row with `co_ref = parent` (04 §2.6 "Family rows with `co_ref = parent`"): its ratio is
/// recomputed for every variant. The catalogue has no such row today (rows 11, 14 and 148 are `self` rows, 04 §2.14
/// "Incarnon radial rows"); the rule applies to any row the catalogue gains.
fn is_family_parent(row: &CoCatalogueRow) -> bool {
    row.weapons.len() > 1 && row.co_ref == wfd_model::CoRef::Parent
}

/// 04 §2.6 "Family rows with `co_ref = parent`": ρ_co(v) = B(parent of v)/B(a of v) for attack `ai` of variant `w`,
/// where B is the data attack's total base (unmodded, without the Incarnon flat: the computation of D4 and D5a). `Err`
/// names why the listed ratio is used instead: the attack has no parent link, or either base is 0.
fn family_parent_ratio(w: &Weapon, ai: usize) -> Result<f64, String> {
    let a = &w.attacks[ai];
    let Some(p) = a.parent else {
        return Err("the attack has no parent link (06 E-6.23)".to_owned());
    };
    let (bp, ba) = (total(&w.attacks[p.0 as usize].base), total(&a.base));
    if bp > 0.0 && ba > 0.0 {
        Ok(bp / ba)
    } else {
        Err(format!("B(parent) {bp} / B(a) {ba}: a base is 0"))
    }
}

/// The `CoSpec` of the row on attack `ai` of `w`, and the report line it needs. On a family row with `co_ref = parent`
/// the ratio is the variant's (04 §2.6, the one exception to the kept ratio of the 04 §2.14 column notes): a ratio
/// that differs from the listed one by more than the column's rounding ([`LISTED_RATIO_ROUNDING`]) is reported, and where the parent link is missing or a base is 0 the listed
/// ratio is kept and reported (Decision). On every other row the listed ratio is kept, and where the page's `B listed`
/// differs from the data attack's total base the line says so ("the data-build report lists every such row"; the
/// tolerance covers the page's rounding to whole numbers: 0.5 or 1 %, whichever is larger).
fn variant_spec(
    w: &Weapon,
    ai: usize,
    row: &CoCatalogueRow,
    spec: &CoSpec,
    wname: &str,
    attack: &str,
) -> (CoSpec, Option<String>) {
    let mut s = spec.clone();
    let data = total(&w.attacks[ai].base);
    if is_family_parent(row) {
        let what = match family_parent_ratio(w, ai) {
            Ok(r) => {
                s.ratio = r;
                ((r - row.ratio).abs() > LISTED_RATIO_ROUNDING).then(|| {
                    format!(
                        "04 §2.14 row {} {wname} `{attack}`: family row with co_ref = parent, ρ_co = {r:.4} \
                         = B(parent)/B(a) of this variant, listed {} (04 §2.6)",
                        row.row, row.ratio
                    )
                })
            }
            Err(why) => Some(format!(
                "04 §2.14 row {} {wname} `{attack}`: family row with co_ref = parent, listed ratio {} kept: {why} \
                 (04 §2.6)",
                row.row, row.ratio
            )),
        };
        return (s, what);
    }
    let differs = listed_base(&row.b_listed)
        .is_some_and(|l| (l - data).abs() > (0.01 * l.max(data)).max(0.5));
    let what = differs.then(|| {
        format!(
            "04 §2.14 row {} {wname} `{attack}`: B listed {} vs data total base {data}; ratio {} kept (04 §2.14 \
             column notes)",
            row.row, row.b_listed, row.ratio
        )
    });
    (s, what)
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
                    let (spec, what) = variant_spec(&weapons[wi], ai, row, &spec, wname, n);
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
                    weapons[wi].attacks[ai].co = spec;
                    assigned.insert((wi, ai), row.row);
                    if let Some(what) = what {
                        report.warning(DataKey::CheckRuleInvariants.message().arg("what", what));
                    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_model::{AttackIdx, CoRef, DamageType};

    /// The weapon of the hand-authored mini fixture (`data/fixtures/mini`, T03; not the build output) with two
    /// attacks: a hitscan parent of total base `parent` and its radial child of total base `child` (`parent` link set
    /// when `linked`).
    fn weapon(parent: f64, child: f64, linked: bool) -> Weapon {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/fixtures/mini/weapons/secondary.json");
        let text = std::fs::read_to_string(&path).expect("mini fixture secondary.json");
        let list: Vec<Weapon> = serde_json::from_str(&text).expect("mini fixture weapons");
        let mut w = list
            .into_iter()
            .find(|w| !w.attacks.is_empty())
            .expect("a mini fixture secondary with an attack");
        let mut p = w.attacks[0].clone();
        p.parent = None;
        p.shot = ShotType::HitScan;
        p.base = [0.0; wfd_model::N_DT];
        p.base[DamageType::IMP.index()] = parent;
        let mut c = p.clone();
        c.shot = ShotType::Aoe;
        c.base = [0.0; wfd_model::N_DT];
        c.base[DamageType::HEA.index()] = child;
        c.parent = linked.then_some(AttackIdx(0));
        w.attacks = vec![p, c].into();
        w
    }

    /// A constructed family row with `co_ref = parent` (the catalogue has none today, 04 §2.6) whose numbers are
    /// listed for the second variant: B listed 700, B_co wiki 500, ρ_co 0.7143.
    fn family_parent_row() -> CoCatalogueRow {
        CoCatalogueRow {
            row: 900,
            class: "Secondary".into(),
            weapon_cell: "Testgun/Prime".into(),
            weapons: vec!["Testgun".into(), "Testgun Prime".into()],
            attack: "Radial".into(),
            data_attacks: vec![crate::spec_tables::CoDataAttack {
                weapon: None,
                name: "Radial".into(),
                parent: None,
                parent_variant: None,
            }],
            behaviour: CoBehaviour::Adding,
            b_listed: "700".into(),
            b_co_wiki: "500".into(),
            ratio: 0.7143,
            co_ref: CoRef::Parent,
            fixed_abs: None,
            flags: vec!["direct_target_only".into()],
        }
    }

    fn run(ws: &mut [Weapon], row: CoCatalogueRow) -> Report {
        let names: AttackNames = ws
            .iter()
            .map(|_| vec!["Hitscan".into(), "Radial".into()])
            .collect();
        let english: BTreeMap<String, Vec<usize>> = row
            .weapons
            .iter()
            .enumerate()
            .filter(|(i, _)| *i < ws.len())
            .map(|(i, n)| (n.to_string(), vec![i]))
            .collect();
        let mut r = Report::default();
        assign_co(
            ws,
            &names,
            &english,
            &[row],
            &crate::spec_tables::co::co_defaults(&[]),
            &[],
            &CoNamesFile::default(),
            &BTreeMap::new(),
            &Default::default(),
            &mut r,
        );
        r
    }

    /// 04 §2.6 "Family rows with `co_ref = parent`": every variant, the named one included, gets
    /// ρ_co(v) = B(parent of v)/B(a of v); a ratio that differs from the listed one is reported, and the named variant's
    /// own ratio (500/700, within the page's rounding of 0.7143) is not.
    #[test]
    fn family_parent_rows_recompute_the_ratio_per_variant() {
        let mut ws = vec![weapon(400.0, 600.0, true), weapon(500.0, 700.0, true)];
        let r = run(&mut ws, family_parent_row());
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert!((ws[0].attacks[1].co.ratio - 400.0 / 600.0).abs() < 1e-12);
        assert!((ws[1].attacks[1].co.ratio - 500.0 / 700.0).abs() < 1e-12);
        assert_eq!(ws[0].attacks[1].co.behaviour, CoBehaviour::Adding);
        assert_eq!(ws[0].attacks[1].co.co_ref, CoRef::Parent);
        assert_eq!(ws[0].attacks[1].co.row, Some(900));
        let lines = format!("{:?}", r.warnings);
        assert_eq!(r.warnings.len(), 1, "{lines}");
        assert!(
            lines.contains("Testgun `Radial`") && lines.contains("ρ_co = 0.6667"),
            "{lines}"
        );
    }

    /// 04 §2.6 with [`LISTED_RATIO_ROUNDING`] (Decision): a variant ratio within the 4-decimal rounding of the listed
    /// 0.7143 (500/700) is not reported; one that differs by less than 1e-3 but more than the rounding (500/699.5 =
    /// 0.71480) is applied and reported.
    #[test]
    fn family_parent_ratio_report_tolerance_is_the_listed_rounding() {
        let mut ws = vec![weapon(500.0, 699.5, true), weapon(500.0, 700.0, true)];
        let r = run(&mut ws, family_parent_row());
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert!((ws[0].attacks[1].co.ratio - 500.0 / 699.5).abs() < 1e-12);
        let lines = format!("{:?}", r.warnings);
        assert_eq!(r.warnings.len(), 1, "{lines}");
        assert!(
            lines.contains("Testgun `Radial`") && lines.contains("ρ_co = 0.7148"),
            "{lines}"
        );
    }

    /// 04 §2.6 (Decision): where the parent link is missing or a base is 0, the listed ratio is used and reported.
    #[test]
    fn family_parent_rows_fall_back_to_the_listed_ratio() {
        let mut ws = vec![weapon(400.0, 600.0, false), weapon(0.0, 700.0, true)];
        let r = run(&mut ws, family_parent_row());
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!(ws[0].attacks[1].co.ratio, 0.7143);
        assert_eq!(ws[1].attacks[1].co.ratio, 0.7143);
        let lines = format!("{:?}", r.warnings);
        assert_eq!(r.warnings.len(), 2, "{lines}");
        assert!(
            lines.contains("no parent link") && lines.contains("a base is 0"),
            "{lines}"
        );
        assert!(lines.contains("listed ratio 0.7143 kept"), "{lines}");
    }

    /// 04 §2.14 column notes: every other row keeps its listed ratio on every variant (here a `self` family row like
    /// rows 11, 14 and 148) and reports a `B listed` that differs from the data total base.
    #[test]
    fn other_family_rows_keep_the_listed_ratio() {
        let mut row = family_parent_row();
        row.co_ref = CoRef::SelfAttack;
        row.ratio = 1.0;
        row.b_listed = "700 or 776 (with Evolution II)".into();
        let mut ws = vec![weapon(400.0, 600.0, true), weapon(500.0, 700.0, true)];
        let r = run(&mut ws, row);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!(ws[0].attacks[1].co.ratio, 1.0);
        assert_eq!(ws[1].attacks[1].co.ratio, 1.0);
        let lines = format!("{:?}", r.warnings);
        assert_eq!(r.warnings.len(), 1, "{lines}");
        assert!(
            lines.contains("Testgun `Radial`: B listed 700 or 776")
                && lines.contains("ratio 1 kept"),
            "{lines}"
        );
    }
}
