//! Derive support for the records placed from non-catalogue curated files (T18b; `join::placed`): Incarnon families
//! (`FamilyId` numbering, `ItemKind::IncarnonPerk.family`, `Weapon.family` and `Weapon.incarnon`, 09 §13,
//! domain-model.md §6 `IncarnonDef`) and the curated fields of a mod set (`SetDef.bonus`, `noncounting`,
//! `member_scale`; 09 E-9.40). Buffs and custom stats need nothing beyond `items::kind_of` and `items::derive_item`,
//! which read their [`crate::join::PlacedItem`].

use crate::Report;
use crate::join::{Joined, JoinedIncarnon, JoinedItem, JoinedSet};
use std::collections::BTreeMap;
use wfd_model::message::DataKey;
use wfd_model::{EffectDef, FamilyId, IncarnonDef, Item, ItemId, ItemKind, UniqueName, Weapon};

/// The `FamilyId` of every placed Incarnon family: the families in slug order (`Joined.incarnon` is sorted).
pub fn family_ids(j: &Joined) -> BTreeMap<Box<str>, FamilyId> {
    j.incarnon
        .iter()
        .enumerate()
        .map(|(i, f)| (f.family.clone(), FamilyId(i as u16)))
        .collect()
}

/// A perk's kind with its family numbered (other kinds unchanged).
pub fn number_family(
    kind: ItemKind,
    it: &JoinedItem,
    ids: &BTreeMap<Box<str>, FamilyId>,
) -> ItemKind {
    match kind {
        ItemKind::IncarnonPerk { tier, index, .. } => {
            let family = it
                .placed
                .as_ref()
                .and_then(|p| p.family.as_ref())
                .and_then(|f| ids.get(f).copied())
                .unwrap_or(crate::join::placed::UNNUMBERED_FAMILY);
            ItemKind::IncarnonPerk {
                family,
                tier,
                index,
            }
        }
        k => k,
    }
}

fn incarnon_error(report: &mut Report, f: &JoinedIncarnon, detail: String) {
    report.error(
        DataKey::CheckIncarnon
            .message()
            .arg("family", format!("{} ({}: {detail})", f.family, f.file)),
    );
}

/// Every placed family onto the weapons of its variants: `Weapon.family` and `Weapon.incarnon` (`IncarnonDef`: the
/// variant column, `native`, the perk items of each evolution by index). A variant weapon that is not in the bundle
/// (out of scope or unknown; validate's References check reports an unknown one), a weapon named by two families,
/// and a weapon whose data already has an Incarnon line are errors.
pub fn place_families(
    j: &Joined,
    ids: &BTreeMap<Box<str>, FamilyId>,
    weapons: &mut [Weapon],
    items: &[Item],
    item_by_un: &BTreeMap<UniqueName, ItemId>,
    report: &mut Report,
) {
    let by_un: BTreeMap<UniqueName, usize> = weapons
        .iter()
        .enumerate()
        .map(|(i, w)| (w.unique_name.clone(), i))
        .collect();
    for f in &j.incarnon {
        let Some(&family) = ids.get(&f.family) else {
            continue;
        };
        let mut def = IncarnonDef {
            family,
            variant: "".into(),
            native: f.native,
            tiers: Default::default(),
        };
        let mut perks: Vec<(u8, u8, ItemId)> = f
            .perks
            .iter()
            .filter_map(|(u, t, i)| item_by_un.get(u).map(|id| (*t, *i, *id)))
            .collect();
        perks.sort_unstable();
        let top = crate::join::placed::evolutions(f.native);
        for (t, _, id) in perks {
            // The item derived from the perk is in the bundle (placement rejected the bad ones).
            debug_assert!(matches!(
                items[id.0 as usize].kind,
                ItemKind::IncarnonPerk { .. }
            ));
            // `JoinedIncarnon` is public: a record not built by `join::placed` may carry any tier. Evolutions run
            // 1..=T(W) (09 E-9.60).
            match def.tiers.get_mut(usize::from(t).wrapping_sub(1)) {
                Some(slot) if t <= top => slot.push(id),
                _ => incarnon_error(
                    report,
                    f,
                    format!(
                        "a perk has tier {t}, outside the line's evolutions 1..={top} (09 E-9.60)"
                    ),
                ),
            }
        }
        for (variant, u) in &f.variants {
            let Some(&wi) = by_un.get(u) else {
                incarnon_error(
                    report,
                    f,
                    format!("variant `{variant}` names {u}, which is not a bundle weapon"),
                );
                continue;
            };
            let w = &mut weapons[wi];
            if let Some(other) = &w.incarnon {
                incarnon_error(
                    report,
                    f,
                    format!(
                        "{u} already has the Incarnon line of family {} (variant `{}`)",
                        other.family.0, other.variant
                    ),
                );
                continue;
            }
            w.family = Some(family);
            w.incarnon = Some(IncarnonDef {
                variant: variant.clone(),
                ..def.clone()
            });
        }
    }
}

/// The curated fields of a mod set as `SetDef` fields: the bonus effects, `noncounting` as item ids (a uniqueName
/// that is not a member of the set is an error) and `member_scale` (its length must not exceed the member count).
pub fn set_fields(
    s: &JoinedSet,
    members: &[ItemId],
    item_by_un: &BTreeMap<UniqueName, ItemId>,
    report: &mut Report,
) -> (Vec<EffectDef>, Vec<ItemId>, Option<Vec<f64>>) {
    let file = s.curated.as_deref().unwrap_or("set/");
    let err = |detail: String, report: &mut Report| {
        report.error(
            DataKey::CheckReferences
                .message()
                .arg("file", file)
                .arg("id", format!("{}: {detail}", s.unique_name)),
        );
    };
    let mut noncounting: Vec<ItemId> = Vec::new();
    for u in &s.noncounting {
        match item_by_un.get(u) {
            Some(id) if members.contains(id) => noncounting.push(*id),
            _ => err(
                format!("noncounting {u} is not a member of the set (09 E-9.40)"),
                report,
            ),
        }
    }
    if let Some(ms) = &s.member_scale
        && ms.len() > members.len()
    {
        err(
            format!(
                "member_scale has {} entries for {} members (index = pieces − 1)",
                ms.len(),
                members.len()
            ),
            report,
        );
    }
    (s.bonus.clone(), noncounting, s.member_scale.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::join::JoinedIncarnon;

    fn errors(r: &Report) -> Vec<String> {
        r.errors.iter().map(|m| format!("{m:?}")).collect()
    }

    /// `noncounting` must name members; `member_scale` has at most one entry per member.
    #[test]
    fn placed_set_fields_check_members() {
        let s = JoinedSet {
            unique_name: UniqueName::from("/S"),
            curated: Some("set/s.toml".into()),
            noncounting: vec![UniqueName::from("/A"), UniqueName::from("/X")],
            member_scale: Some(vec![1.0, 1.5, 2.0]),
            ..JoinedSet::default()
        };
        let by_un: BTreeMap<UniqueName, ItemId> = [
            (UniqueName::from("/A"), ItemId(0)),
            (UniqueName::from("/X"), ItemId(5)),
        ]
        .into_iter()
        .collect();
        let mut r = Report::default();
        let (_, nc, ms) = set_fields(&s, &[ItemId(0), ItemId(1)], &by_un, &mut r);
        assert_eq!(nc, [ItemId(0)]);
        assert_eq!(ms.as_deref(), Some(&[1.0, 1.5, 2.0][..]));
        let e = errors(&r);
        assert!(e.iter().any(|m| m.contains("/X is not a member")), "{e:?}");
        assert!(
            e.iter().any(|m| m.contains("3 entries for 2 members")),
            "{e:?}"
        );
    }

    /// A family's variants: an unknown weapon and a weapon that already has a line are errors; the others get the line.
    #[test]
    fn placed_families_onto_weapons() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini");
        let b = wfd_data::GameData::from_json_dir(&dir)
            .unwrap()
            .bundle()
            .clone();
        let mut weapons = b.weapons.clone();
        for w in &mut weapons {
            w.incarnon = None;
            w.family = None;
        }
        let (w0, w1) = (
            weapons[0].unique_name.clone(),
            weapons[1].unique_name.clone(),
        );
        let fam = |slug: &str, variants: &[(&str, &UniqueName)]| JoinedIncarnon {
            file: format!("incarnon/primary/{slug}.toml").into(),
            family: slug.into(),
            variants: variants
                .iter()
                .map(|(v, u)| ((*v).into(), (*u).clone()))
                .collect(),
            ..JoinedIncarnon::default()
        };
        let missing = UniqueName::from("/Lotus/Weapons/Missing");
        let j = Joined {
            incarnon: vec![
                fam("a", &[("a0", &w0), ("gone", &missing)]),
                fam("b", &[("b0", &w0), ("b1", &w1)]),
            ],
            ..Joined::default()
        };
        let ids = family_ids(&j);
        let mut r = Report::default();
        place_families(&j, &ids, &mut weapons, &b.items, &BTreeMap::new(), &mut r);
        let e = errors(&r);
        assert!(e.iter().any(|m| m.contains("not a bundle weapon")), "{e:?}");
        assert!(
            e.iter()
                .any(|m| m.contains("already has the Incarnon line")),
            "{e:?}"
        );
        assert_eq!(weapons[0].family, Some(FamilyId(0)));
        assert_eq!(
            weapons[0].incarnon.as_ref().map(|i| &*i.variant),
            Some("a0")
        );
        assert_eq!(weapons[1].family, Some(FamilyId(1)));
        assert_eq!(
            weapons[1].incarnon.as_ref().map(|i| &*i.variant),
            Some("b1")
        );
    }

    /// A hand-built family whose perk tiers are outside 1..=T(W) (tier 0, tier 6, tier 5 on a Genesis line) is
    /// reported, never indexed out of range (09 E-9.60).
    #[test]
    fn placed_families_reject_tiers_outside_the_line() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini");
        let b = wfd_data::GameData::from_json_dir(&dir)
            .unwrap()
            .bundle()
            .clone();
        let mut weapons = b.weapons.clone();
        for w in &mut weapons {
            w.incarnon = None;
            w.family = None;
        }
        let ids: Vec<(UniqueName, ItemId)> = b
            .items
            .iter()
            .take(4)
            .map(|it| (it.unique_name.clone(), it.id))
            .collect();
        let fam = JoinedIncarnon {
            file: "incarnon/primary/g.toml".into(),
            family: "g".into(),
            variants: [("g".into(), weapons[0].unique_name.clone())].into(),
            native: false,
            perks: vec![
                (ids[0].0.clone(), 0, 0),
                (ids[1].0.clone(), 6, 0),
                (ids[2].0.clone(), 5, 0),
                (ids[3].0.clone(), 4, 0),
            ],
            ..JoinedIncarnon::default()
        };
        let j = Joined {
            incarnon: vec![fam],
            ..Joined::default()
        };
        let by_un: BTreeMap<UniqueName, ItemId> = ids.into_iter().collect();
        let items: Vec<Item> = b
            .items
            .iter()
            .cloned()
            .map(|mut it| {
                it.kind = ItemKind::IncarnonPerk {
                    family: FamilyId(0),
                    tier: 2,
                    index: 0,
                };
                it
            })
            .collect();
        let mut r = Report::default();
        place_families(&j, &family_ids(&j), &mut weapons, &items, &by_un, &mut r);
        let e = errors(&r);
        for t in [0, 6, 5] {
            assert!(
                e.iter().any(|m| m.contains(&format!(
                    "a perk has tier {t}, outside the line's evolutions 1..=4"
                ))),
                "{t}: {e:?}"
            );
        }
        let inc = weapons[0].incarnon.as_ref().unwrap();
        assert_eq!(inc.tiers.iter().map(|t| t.len()).sum::<usize>(), 1);
        assert_eq!(inc.tiers[3].len(), 1);
    }
}
