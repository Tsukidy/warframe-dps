//! Placement of the non-catalogue curated files (T18b; T19-R8, CONTRACTS.md "2026-12-02 · Manager · Rulings on T19 and
//! SF18", ruling 2): records that no upstream source exports enter the catalogue from their curated file
//! (pipeline.md §6.1, §6.2 tier 3; domain-model.md §6, §15.1):
//!
//! - `buff/<group>/<slug>.toml` and `custom/<slug>.toml` with a `wfd:` id become items of source
//!   [`JoinedItemSource::Buff`] / [`JoinedItemSource::CustomStat`] carrying their kind fields
//!   (`ItemKind::Buff`, `ItemKind::CustomStat`; [`PlacedItem`]);
//! - `set/<slug>.toml` fills the bonus of its mod set ([`JoinedSet::bonus`], `noncounting`, `member_scale`; 09 E-9.40);
//! - `incarnon/<slot>/<family>.toml` becomes a [`JoinedIncarnon`] family and one item of source
//!   [`JoinedItemSource::IncarnonPerk`] per perk (09 §13, domain-model.md §16.10).
//!
//! Each record goes through the merge of its effects like a catalogue item (`curated::merge::apply_parts`: ids, the
//! item-level scope, stale detection, the R-2 `draft` cap). Derive turns the items into `Item` records, the families
//! into `Weapon.incarnon`/`Weapon.family`, the set fields into `SetDef` (`derive::placed`). A file whose id names
//! nothing (a set path without a mod set, a catalogue kind with an unknown id) is not placed: it is the References
//! check's error (validate). Placement errors (a buff without a group, a custom stat without `inspiration_key`, a
//! duplicate id or a perk outside tiers 1..=5) fail the build.

use super::{Joined, JoinedIncarnon, JoinedItem, JoinedItemSource, JoinedSet, PlacedItem};
use crate::Report;
use crate::curated::merge::{CuratedParts, apply_parts};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use wfd_model::curated::{CuratedItemFile, CuratedKind, CuratedTree, IncarnonFamilyFile};
use wfd_model::message::DataKey;
use wfd_model::{BuffGroup, FamilyId, ItemKind, UniqueName};

/// The placeholder `FamilyId` of a perk before derive numbers the families (`derive::placed`).
pub const UNNUMBERED_FAMILY: FamilyId = FamilyId(u16::MAX);

fn file_name(p: &Path) -> Box<str> {
    p.display().to_string().replace('\\', "/").into()
}

fn schema_error(report: &mut Report, file: &str, detail: impl Into<String>) {
    report.error(
        DataKey::CheckSchema
            .message()
            .arg("file", file)
            .arg("detail", detail.into()),
    );
}

/// The buff group a `buff/<group>/…` path names.
fn group_of_path(p: &Path) -> Option<BuffGroup> {
    let mut c = p.components().map(|c| c.as_os_str().to_string_lossy());
    if c.next()? != "buff" {
        return None;
    }
    let g = c.next()?;
    serde_json::from_value(serde_json::Value::String(g.into_owned())).ok()
}

/// The item kind of a buff or custom-stat file (domain-model.md §6, §15.1 "Non-catalogue items add kind fields").
pub fn placed_kind(path: &Path, f: &CuratedItemFile, report: &mut Report) -> Option<ItemKind> {
    let file = file_name(path);
    match f.kind {
        CuratedKind::Buff => {
            let dir = group_of_path(path);
            let group = match (f.group, dir) {
                (Some(g), Some(d)) if g != d => {
                    schema_error(
                        report,
                        &file,
                        format!(
                            "`group = {g:?}` but the file is under buff/{d:?}/ (pipeline.md §6.1)"
                        ),
                    );
                    return None;
                }
                (Some(g), _) | (None, Some(g)) => g,
                (None, None) => {
                    schema_error(
                        report,
                        &file,
                        "a buff needs `group` (or a buff/<group>/ directory)",
                    );
                    return None;
                }
            };
            Some(ItemKind::Buff {
                group,
                toggle: f.toggle.clone(),
                strength_scaled: f.strength_scaled.unwrap_or(false),
                duration_scaled: f.duration_scaled.unwrap_or(false),
                default_caster: f.default_caster.unwrap_or_default(),
                subsumable: f.subsumable.unwrap_or(false),
                inspiration_key: f.inspiration_key.clone(),
                ability_source: f.ability_source.unwrap_or(false),
            })
        }
        CuratedKind::CustomStat => match &f.inspiration_key {
            Some(k) => Some(ItemKind::CustomStat {
                inspiration_key: k.clone(),
            }),
            None => {
                schema_error(
                    report,
                    &file,
                    "a custom stat needs `inspiration_key` (domain-model.md §6 `ItemKind::CustomStat`)",
                );
                None
            }
        },
        _ => None,
    }
}

/// The current upstream text of a field of a mod set (stale detection of a set file, pipeline.md §7): the wiki
/// `Description` of `Mods/data.Sets`, or the Public Export `stats` (the bonus per equipped piece count, one line
/// each).
pub fn set_current_text(s: &JoinedSet, field: &str) -> Option<String> {
    use crate::effects::field;
    let t = match field {
        field::WIKI_DESCRIPTION => s.wiki.as_ref()?.description.as_deref()?.to_owned(),
        field::PE_LEVEL_STATS => {
            s.pe.as_ref()?
                .stats
                .iter()
                .map(|l| &**l)
                .collect::<Vec<_>>()
                .join("\n")
        }
        _ => return None,
    };
    (!t.trim().is_empty()).then_some(t)
}

/// Places every non-catalogue curated file of `tree` into `j` (module doc). Called by the merge after the catalogue
/// items took their files.
pub fn place_noncatalogue(j: &mut Joined, tree: &CuratedTree, report: &mut Report) {
    let catalogue: BTreeSet<UniqueName> = j.items.iter().map(|i| i.unique_name.clone()).collect();
    let mut placed: BTreeSet<UniqueName> = BTreeSet::new();
    let mut set_files: BTreeMap<UniqueName, Box<str>> = BTreeMap::new();
    for (path, f) in &tree.items {
        if catalogue.contains(&f.id) {
            continue;
        }
        let file = file_name(path);
        match f.kind {
            CuratedKind::Set => {
                let Some(s) = j.sets.iter_mut().find(|s| s.unique_name == f.id) else {
                    continue;
                };
                if let Some(first) = set_files.insert(f.id.clone(), file.clone()) {
                    report.error(DataKey::CheckReferences.message().arg("file", &*file).arg(
                        "id",
                        format!("{}: the mod set already has a bonus file ({first})", f.id),
                    ));
                    continue;
                }
                place_set(s, &file, f, report);
            }
            CuratedKind::Buff | CuratedKind::CustomStat if f.id.as_str().starts_with("wfd:") => {
                let Some(kind) = placed_kind(path, f, report) else {
                    continue;
                };
                if !placed.insert(f.id.clone()) {
                    report.error(
                        DataKey::CheckReferences
                            .message()
                            .arg("file", &*file)
                            .arg("id", format!("{}: the id is used by two files", f.id)),
                    );
                    continue;
                }
                let source = if f.kind == CuratedKind::Buff {
                    JoinedItemSource::Buff
                } else {
                    JoinedItemSource::CustomStat
                };
                let mut it = JoinedItem::new(f.id.clone(), f.name.clone(), source);
                it.placed = Some(PlacedItem {
                    file,
                    kind,
                    family: None,
                    max_rank: f.max_rank.unwrap_or(0),
                    params: f.params.clone(),
                });
                apply_parts(
                    &mut it,
                    &CuratedParts::from(f),
                    &crate::effects::current_text,
                    report,
                );
                j.items.push(it);
            }
            // Any other kind without a catalogue record: the References check's error.
            _ => {}
        }
    }
    let mut families: BTreeSet<Box<str>> = BTreeSet::new();
    for (path, fam) in &tree.incarnon {
        let file = file_name(path);
        if !families.insert(fam.family.clone()) {
            report.error(DataKey::CheckIncarnon.message().arg(
                "family",
                format!("{} ({file}: a second file of the family)", fam.family),
            ));
            continue;
        }
        place_family(j, &file, fam, &catalogue, &mut placed, report);
    }
    j.items.sort_by(|a, b| a.unique_name.cmp(&b.unique_name));
    j.incarnon.sort_by(|a, b| a.family.cmp(&b.family));
}

/// A set file onto its mod set: the bonus effects (merged like an item: ids, scope, stale detection against the set's
/// own texts, the R-2 cap), `noncounting` and `member_scale`. The bonus is kept only when the resulting status is in
/// the optimizer pool (domain-model.md §15.3, I-6: an `unmodelled` or `no_damage_effect` file contributes nothing).
fn place_set(s: &mut JoinedSet, file: &str, f: &CuratedItemFile, report: &mut Report) {
    let mut tmp = JoinedItem::new(s.unique_name.clone(), s.name.clone(), JoinedItemSource::Mod);
    let set = s.clone();
    apply_parts(
        &mut tmp,
        &CuratedParts::from(f),
        &|_, field| set_current_text(&set, field),
        report,
    );
    s.curated = Some(file.into());
    s.status = Some(tmp.status);
    s.bonus = if tmp.status.in_optimizer_pool() {
        tmp.effects
    } else {
        Vec::new()
    };
    s.noncounting = f.noncounting.clone();
    s.member_scale = f.member_scale.clone();
    s.sources = tmp.sources;
}

/// An Incarnon family file: the family record and one item per perk (09 §13). Tiers outside 1..=5, a duplicate
/// (tier, index) and a perk id already in the catalogue are errors.
fn place_family(
    j: &mut Joined,
    file: &str,
    fam: &IncarnonFamilyFile,
    catalogue: &BTreeSet<UniqueName>,
    placed: &mut BTreeSet<UniqueName>,
    report: &mut Report,
) {
    let mut rec = JoinedIncarnon {
        file: file.into(),
        family: fam.family.clone(),
        variants: fam.variants.clone(),
        native: fam.native,
        sources: fam.sources.clone(),
        perks: Vec::new(),
    };
    let mut slots: BTreeSet<(u8, u8)> = BTreeSet::new();
    for p in &fam.perks {
        let bad = |detail: String, report: &mut Report| {
            report.error(
                DataKey::CheckIncarnon
                    .message()
                    .arg("family", format!("{} ({file}: {detail})", fam.family)),
            );
        };
        if !(1..=5).contains(&p.tier) {
            bad(
                format!("perk {} has tier {} (1..=5, 09 §13)", p.id, p.tier),
                report,
            );
            continue;
        }
        if !slots.insert((p.tier, p.index)) {
            bad(
                format!("two perks at tier {} index {}", p.tier, p.index),
                report,
            );
            continue;
        }
        if catalogue.contains(&p.id) || !placed.insert(p.id.clone()) {
            bad(format!("perk id {} is used twice", p.id), report);
            continue;
        }
        let mut it = JoinedItem::new(p.id.clone(), p.name.clone(), JoinedItemSource::IncarnonPerk);
        it.placed = Some(PlacedItem {
            file: file.into(),
            kind: ItemKind::IncarnonPerk {
                family: UNNUMBERED_FAMILY,
                tier: p.tier,
                index: p.index,
            },
            family: Some(fam.family.clone()),
            max_rank: 0,
            params: Vec::new(),
        });
        apply_parts(
            &mut it,
            &CuratedParts::from(p),
            &crate::effects::current_text,
            report,
        );
        if it.sources.is_empty() {
            it.sources = fam.sources.clone();
        }
        rec.perks.push((p.id.clone(), p.tier, p.index));
        j.items.push(it);
    }
    // Perk indices of each tier are positions in `IncarnonDef.tiers[t - 1]` (`Pick::Perk.index`), so they run 0..n.
    for t in 1..=5u8 {
        let mut sorted: Vec<u8> = rec.perks.iter().filter(|p| p.1 == t).map(|p| p.2).collect();
        sorted.sort_unstable();
        if sorted.iter().enumerate().any(|(i, x)| usize::from(*x) != i) {
            report.error(DataKey::CheckIncarnon.message().arg(
                "family",
                format!(
                    "{} ({file}: the perk indices of tier {t} are {sorted:?}, not 0..{})",
                    fam.family,
                    sorted.len()
                ),
            ));
        }
    }
    j.incarnon.push(rec);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use wfd_model::curated::parse_curated;
    use wfd_model::{CasterKind, EffectStatus};

    fn item_file(text: &str) -> CuratedItemFile {
        parse_curated(Path::new("x.toml"), text).unwrap()
    }

    fn tree(items: &[(&str, &str)], families: &[&str]) -> CuratedTree {
        CuratedTree {
            items: items
                .iter()
                .map(|(p, t)| (PathBuf::from(p), item_file(t)))
                .collect(),
            incarnon: families
                .iter()
                .map(|t| {
                    (
                        PathBuf::from("incarnon/primary/f.toml"),
                        parse_curated::<IncarnonFamilyFile>(Path::new("f.toml"), t).unwrap(),
                    )
                })
                .collect(),
            rules: Default::default(),
        }
    }

    const BUFF: &str = "schema = 1\nid = \"wfd:buff/x\"\nname = \"X\"\nkind = \"buff\"\nstatus = \"draft\"\n\
                        [[effect]]\nstat = \"base_dmg\"\nvalue = 0.5\n";

    fn errors(r: &Report) -> Vec<String> {
        r.errors.iter().map(|m| format!("{m:?}")).collect()
    }

    /// A buff takes its group from the file or, without one, from its `buff/<group>/` directory; defaults of the
    /// optional kind fields are false / `self`; the effects are merged (ids assigned).
    #[test]
    fn placed_buff_group_from_the_directory() {
        let mut j = Joined::default();
        let mut r = Report::default();
        place_noncatalogue(&mut j, &tree(&[("buff/squad/x.toml", BUFF)], &[]), &mut r);
        assert!(r.errors.is_empty(), "{:?}", errors(&r));
        let it = &j.items[0];
        assert_eq!(it.source, JoinedItemSource::Buff);
        assert_eq!(
            it.placed.as_ref().unwrap().kind,
            ItemKind::Buff {
                group: BuffGroup::Squad,
                toggle: None,
                strength_scaled: false,
                duration_scaled: false,
                default_caster: CasterKind::default(),
                subsumable: false,
                inspiration_key: None,
                ability_source: false,
            }
        );
        assert_eq!(&*it.effects[0].id, "e0");
        assert_eq!(it.status, EffectStatus::Draft);
    }

    /// Placement errors: a buff without a group (outside `buff/<group>/`), a group that contradicts the directory, a
    /// custom stat without `inspiration_key`, one `wfd:` id in two files.
    #[test]
    fn placed_kind_field_errors() {
        let custom = "schema = 1\nid = \"wfd:custom/y\"\nname = \"Y\"\nkind = \"custom_stat\"\nstatus = \"draft\"\n";
        let grouped = BUFF.replace(
            "status = \"draft\"\n",
            "status = \"draft\"\ngroup = \"focus\"\n",
        );
        for (files, needle) in [
            (vec![("buff/x.toml", BUFF)], "needs `group`"),
            (
                vec![("buff/squad/x.toml", grouped.as_str())],
                "but the file is under",
            ),
            (vec![("custom/y.toml", custom)], "inspiration_key"),
            (
                vec![("buff/squad/x.toml", BUFF), ("buff/squad/x2.toml", BUFF)],
                "used by two files",
            ),
        ] {
            let mut j = Joined::default();
            let mut r = Report::default();
            place_noncatalogue(&mut j, &tree(&files, &[]), &mut r);
            assert!(
                errors(&r).iter().any(|e| e.contains(needle)),
                "{needle}: {:?}",
                errors(&r)
            );
        }
    }

    /// An id of the catalogue is the merge's (never placed twice); a catalogue kind with an unknown `wfd:` id is not
    /// placed (the References check reports it).
    #[test]
    fn placed_only_noncatalogue_buffs_and_custom_stats() {
        let mut j = Joined::default();
        j.items.push(JoinedItem::new(
            UniqueName::from("wfd:buff/x"),
            "X".into(),
            JoinedItemSource::Mod,
        ));
        let wm = "schema = 1\nid = \"wfd:weapon_mod/z\"\nname = \"Z\"\nkind = \"weapon_mod\"\nstatus = \"draft\"\n";
        let mut r = Report::default();
        place_noncatalogue(
            &mut j,
            &tree(
                &[("buff/squad/x.toml", BUFF), ("weapon_mod/rifle/z.toml", wm)],
                &[],
            ),
            &mut r,
        );
        assert!(r.errors.is_empty(), "{:?}", errors(&r));
        assert_eq!(j.items.len(), 1);
        assert_eq!(j.items[0].source, JoinedItemSource::Mod);
    }

    fn set_joined(desc: &str) -> Joined {
        let mut j = Joined::default();
        j.sets.push(JoinedSet {
            unique_name: UniqueName::from("/Lotus/Upgrades/Mods/Sets/S"),
            name: "S".into(),
            wiki: Some(
                serde_json::from_value(serde_json::json!({ "Name": "S", "Description": desc }))
                    .unwrap(),
            ),
            ..JoinedSet::default()
        });
        j
    }

    const SET: &str = "schema = 1\nid = \"/Lotus/Upgrades/Mods/Sets/S\"\nname = \"S\"\nkind = \"set\"\n\
                       status = \"verified\"\nsources = [\"W:S\"]\n\
                       upstream = { field = \"wiki.Description\", text = \"+10% Critical Chance per piece\" }\n\
                       noncounting = [\"/Lotus/Upgrades/Mods/Test/C\"]\nmember_scale = [1.0, 2.0]\n\
                       [[effect]]\nstat = \"cc_rel\"\nvalue = { max = 0.10, bind = \"n1%\" }\nper = [\"set_piece\"]\n";

    /// A set file fills its mod set; its fingerprint is checked against the set's own wiki `Description` (pipeline.md
    /// §7): number-only drift is auto-patched and the bonus becomes `stale`.
    #[test]
    fn placed_set_fields_and_stale_detection() {
        let mut j = set_joined("+10% Critical Chance per piece");
        let mut r = Report::default();
        place_noncatalogue(&mut j, &tree(&[("set/s.toml", SET)], &[]), &mut r);
        let s = &j.sets[0];
        assert_eq!(s.status, Some(EffectStatus::Verified));
        assert_eq!(s.curated.as_deref(), Some("set/s.toml"));
        assert_eq!(s.bonus.len(), 1);
        assert_eq!(s.noncounting.len(), 1);
        assert_eq!(s.member_scale.as_deref(), Some(&[1.0, 2.0][..]));
        assert_eq!(&*s.sources, &["W:S".into()]);
        let mut j = set_joined("+15% Critical Chance per piece");
        let mut r = Report::default();
        place_noncatalogue(&mut j, &tree(&[("set/s.toml", SET)], &[]), &mut r);
        let s = &j.sets[0];
        assert_eq!(s.status, Some(EffectStatus::Stale));
        assert!(
            matches!(&s.bonus[0].value, wfd_model::ValueExpr::Ranked { max, .. } if (max - 0.15).abs() < 1e-12)
        );
        // Two files for one set.
        let mut r = Report::default();
        place_noncatalogue(
            &mut set_joined(""),
            &tree(&[("set/s.toml", SET), ("set/s2.toml", SET)], &[]),
            &mut r,
        );
        assert!(
            errors(&r)
                .iter()
                .any(|e| e.contains("already has a bonus file"))
        );
    }

    /// I-6: an `unmodelled` set file places no bonus (its status is kept for the report).
    #[test]
    fn placed_set_unmodelled_has_no_bonus() {
        let mut j = set_joined("");
        let mut r = Report::default();
        let f = SET.replace("status = \"verified\"", "status = \"unmodelled\"");
        place_noncatalogue(&mut j, &tree(&[("set/s.toml", f.as_str())], &[]), &mut r);
        assert_eq!(j.sets[0].status, Some(EffectStatus::Unmodelled));
        assert!(j.sets[0].bonus.is_empty());
    }

    const FAMILY: &str = "schema = 1\nfamily = \"f\"\nvariants = { f = \"/Lotus/Weapons/W\" }\nsources = [\"W:F\"]\n";

    fn perk(id: &str, tier: u8, index: u8) -> String {
        format!(
            "[[perk]]\nid = \"wfd:perk/f/{id}\"\nname = \"{id}\"\ntier = {tier}\nindex = {index}\nstatus = \"draft\"\n"
        )
    }

    /// A family and its perks: one item per perk with the family slug, tier and index; the family record lists them.
    #[test]
    fn placed_family_and_perks() {
        let text = format!("{FAMILY}{}{}", perk("a", 2, 0), perk("b", 2, 1));
        let mut j = Joined::default();
        let mut r = Report::default();
        place_noncatalogue(&mut j, &tree(&[], &[&text]), &mut r);
        assert!(r.errors.is_empty(), "{:?}", errors(&r));
        assert_eq!(j.incarnon.len(), 1);
        assert_eq!(j.incarnon[0].perks.len(), 2);
        let b = j
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == "wfd:perk/f/b")
            .unwrap();
        assert_eq!(b.source, JoinedItemSource::IncarnonPerk);
        let p = b.placed.as_ref().unwrap();
        assert_eq!(p.family.as_deref(), Some("f"));
        assert_eq!(
            p.kind,
            ItemKind::IncarnonPerk {
                family: UNNUMBERED_FAMILY,
                tier: 2,
                index: 1
            }
        );
        assert_eq!(&*b.sources, &["W:F".into()]);
    }

    /// Perk errors: a tier outside 1..=5, two perks at one (tier, index), indices that are not 0..n, a perk id used
    /// twice, two files of one family.
    #[test]
    fn placed_family_errors() {
        for (text, needle) in [
            (format!("{FAMILY}{}", perk("a", 6, 0)), "has tier 6"),
            (
                format!("{FAMILY}{}{}", perk("a", 2, 0), perk("b", 2, 0)),
                "two perks at tier 2 index 0",
            ),
            (format!("{FAMILY}{}", perk("a", 3, 1)), "not 0..1"),
            (
                format!("{FAMILY}{}{}", perk("a", 2, 0), perk("a", 3, 0)),
                "used twice",
            ),
        ] {
            let mut j = Joined::default();
            let mut r = Report::default();
            place_noncatalogue(&mut j, &tree(&[], &[&text]), &mut r);
            assert!(
                errors(&r).iter().any(|e| e.contains(needle)),
                "{needle}: {:?}",
                errors(&r)
            );
        }
        let mut j = Joined::default();
        let mut r = Report::default();
        place_noncatalogue(&mut j, &tree(&[], &[FAMILY, FAMILY]), &mut r);
        assert!(errors(&r).iter().any(|e| e.contains("a second file")));
        assert_eq!(j.incarnon.len(), 1);
    }
}
