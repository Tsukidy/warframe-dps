//! Synthesized heavy attacks (07 §9.1, E-7.40, E-7.41; pipeline.md §5.3). Owner: T18.

use crate::{JoinedWeapon, Report};
use wfd_model::message::DataKey;
use wfd_model::{
    AttackIdx, Combo, ComboSource, ComboTable, ComboType, HeavyDef, HeavySource, HeavyStrike,
    MeleeClass, MeleeRules, StrikeType,
};

/// The heavy combo E-7.0b resolves for `w` from `tables`, with whether it is weapon-unique or stance-defined (rule 1)
/// and the class whose 9-A row applies (rule 2).
fn resolve_heavy<'t>(
    w: &JoinedWeapon,
    class: MeleeClass,
    tables: &'t [ComboTable],
) -> Option<(&'t Combo, bool, MeleeClass)> {
    let heavy = |t: &'t ComboTable| t.combos.iter().find(|c| c.kind == ComboType::Heavy);
    let names = [Some(&*w.wiki.name), w.wiki.family.as_deref()];
    // U: the UniqueToWeapon table named like the weapon, else like its Family.
    let unique = names.iter().flatten().find_map(|n| {
        tables
            .iter()
            .find(|t| matches!(&t.source, ComboSource::Unique { name } if &**name == *n))
    });
    if let Some(c) = unique.and_then(heavy).filter(|c| !c.from_weapon) {
        return Some((c, true, class));
    }
    if class == MeleeClass::ExaltedWeapon {
        // The fixed stance (the caller passes it among `tables`): its own Heavy (rule 1), else its FromWeapon copy
        // with the stance's WeaponType as the class (E-7.0b last line, rule 2).
        let st = tables
            .iter()
            .find(|t| matches!(t.source, ComboSource::Stance(_)))?;
        let c = heavy(st)?;
        return if c.from_weapon {
            Some((c, false, st.weapon_type.unwrap_or(class)))
        } else {
            Some((c, true, class))
        };
    }
    let t = tables
        .iter()
        .find(|t| t.source == ComboSource::Stanceless(class))?;
    heavy(t).map(|c| (c, false, class))
}

/// The `HeavyDef` of a melee weapon with a heavy attack: the hit lists H_j of E-7.40 (the weapon's unique override,
/// else the class row of table 9-A with σ, else the 9-A breakdown) and κ_w of E-7.41 (table 9-B, the hand table of
/// the members E-7.41 computes from Public Export data; the computation is checked against it over the whole class by
/// `derive::melee::check_kappa`, which reports a mismatch). The synthesized `Attack` has roles `HEAVY` and
/// `synthesized = HeavyFrom { normal }`; it is placed right after the weapon's data attacks, so `HeavyDef.attack` is
/// the number of data attacks. The engine resolves its damage per scenario. `None` for classes without heavies
/// (glaives and gunblades use their own rules, 07 §9.4-9.5; Diwata and the pseudo-exalted weapons have none) and when
/// E-7.0b gives no Heavy combo. TV-07-10 is its spec vector (`tests/spec_vectors_07.rs`). `report` added by the
/// contract review (API-22; T18 is the only caller).
///
/// `tables` holds the combo tables E-7.0b may draw the heavy from: the bundle's tables (its UniqueToWeapon tables are
/// matched by the weapon's name or Family, its class's stanceless table by class); for an exalted weapon the caller
/// passes its fixed stance's table among them (the only `ComboSource::Stance` table of the slice). The weapon's
/// combo specials (`rules.combo_specials`, `heavy_slam_entries`: Hysteria heavy 1) make a heavy's `Slam` entries
/// instances (07 §9.8; T08b-8).
pub fn heavy_def(
    w: &JoinedWeapon,
    tables: &[ComboTable],
    rules: &MeleeRules,
    report: &mut Report,
) -> Option<HeavyDef> {
    let class = super::melee::melee_class(w)?;
    if matches!(class, MeleeClass::Glaive | MeleeClass::Gunblade) {
        return None;
    }
    let (combo, rule1, table_class) = resolve_heavy(w, class, tables)?;
    let n_inputs = combo.n_inputs.max(1);
    let slam_heavies: Vec<u8> = rules
        .combo_specials
        .iter()
        .find(|(u, _)| *u == w.unique_name)
        .map(|(_, s)| s.heavy_slam_entries.clone())
        .unwrap_or_default();
    let kappa = rules
        .heavy_kappa
        .iter()
        .find(|(u, _)| *u == w.unique_name)
        .map_or(1.0, |(_, k)| *k);
    let row = rules.heavy_class.iter().find(|r| r.class == table_class);
    let mut hits: [Vec<HeavyStrike>; 2] = [Vec::new(), Vec::new()];
    let mut sigma = [1.0f64; 2];
    let mut breakdown_used = [false; 2];
    for h in 0..2usize {
        // A heavy combo with one attack uses it for h = 1 and h = 2 (Edun).
        let input = if usize::from(n_inputs) > h {
            h as u8
        } else {
            0
        };
        let keep_slam = slam_heavies.contains(&(h as u8 + 1));
        let strikes: Vec<_> = combo
            .strikes
            .iter()
            .filter(|s| s.input == input)
            .filter(|s| match s.ty {
                StrikeType::Slam => rule1 && keep_slam,
                StrikeType::Ranged => !rule1,
                _ => true,
            })
            .collect();
        if rule1 {
            hits[h] = strikes
                .iter()
                .map(|s| HeavyStrike {
                    mult: s.mult,
                    procs: s.procs.clone(),
                    cc: s.cc.clone(),
                    spawns: None,
                })
                .collect();
            continue;
        }
        let breakdown = row.map(|r| &r.breakdown[h]).filter(|b| !b.is_empty());
        if let Some(b) = breakdown
            && b.len() != strikes.len()
        {
            breakdown_used[h] = true;
            hits[h] = b.to_vec();
            continue;
        }
        let direct: f64 = strikes.iter().map(|s| s.mult).sum();
        if let Some(total) = row.and_then(|r| r.total[h])
            && direct > 0.0
        {
            sigma[h] = total / direct;
        }
        hits[h] = strikes
            .iter()
            .map(|s| HeavyStrike {
                mult: sigma[h] * s.mult,
                procs: s.procs.clone(),
                cc: s.cc.clone(),
                spawns: None,
            })
            .collect();
    }
    if hits.iter().all(Vec::is_empty) {
        report.warning(DataKey::CheckRuleInvariants.message().arg(
            "what",
            format!(
                "{}: the resolved Heavy combo has no direct strike (07 E-7.40)",
                w.unique_name
            ),
        ));
        return None;
    }
    for list in &mut hits {
        for s in list.iter_mut() {
            s.mult *= kappa;
        }
    }
    let source = if rule1 {
        HeavySource::UniqueOverride
    } else if breakdown_used == [true, true] {
        HeavySource::Breakdown9A
    } else {
        HeavySource::ClassTable { sigma }
    };
    let [h1, h2] = hits;
    Some(HeavyDef {
        attack: AttackIdx(w.wiki.attacks.len() as u8),
        hits: [h1.into_iter().collect(), h2.into_iter().collect()],
        kappa,
        source,
    })
}
