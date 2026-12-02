//! Field-level bundle diff (pipeline.md §2 `wfd-datagen diff`, §9). Owner: T18.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use wfd_model::Bundle;
use wfd_model::api::{DataDiffSummary, DiffSample};

/// The part of a bundle a record belongs to. `#[non_exhaustive]`: a new `Bundle` vector becomes a new section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DiffSection {
    /// `Bundle.weapons`.
    Weapon,
    /// `Bundle.items`.
    Item,
    /// `Bundle.sets`.
    Set,
    /// `Bundle.stances`.
    Stance,
    /// `Bundle.combo_tables`.
    ComboTable,
    /// `Bundle.modular`.
    Modular,
    /// `Bundle.frames`.
    Frame,
    /// `Bundle.enemies`.
    Enemy,
    /// `Bundle.rules`.
    Rules,
    /// `Bundle.names`.
    Names,
}

/// A record present in only one of the two bundles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffRecord {
    /// Its section.
    pub section: DiffSection,
    /// Its uniqueName (or the table id for rules and combo tables).
    pub id: Box<str>,
}

/// One changed field of a record present in both bundles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldChange {
    /// The record's section.
    pub section: DiffSection,
    /// The record's uniqueName (or table id).
    pub id: Box<str>,
    /// The record's English name (`Furis`), for display.
    pub name: Box<str>,
    /// The field inside the record as the diff prints it (`normal_attack cc`).
    pub path: Box<str>,
    /// The old value as text.
    pub old: Box<str>,
    /// The new value as text.
    pub new: Box<str>,
}

impl fmt::Display for FieldChange {
    /// `Furis/normal_attack cc 0.05 → 0.07` (pipeline.md §2).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{} {} → {}", self.name, self.path, self.old, self.new)
    }
}

/// The difference of two bundles ([`crate::diff()`]). `#[non_exhaustive]`: a field added later does not break callers
/// outside this crate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DataDiff {
    /// Records only in the new bundle.
    pub added: Vec<DiffRecord>,
    /// Records only in the old bundle.
    pub removed: Vec<DiffRecord>,
    /// Changed fields of records in both, in record order.
    pub changed: Vec<FieldChange>,
}

impl DataDiff {
    /// No record added, removed or changed.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }

    /// The summary of the in-app refresh report (server-api.md §9, `DataReport.diff`): weapons, items and enemies with
    /// at least one changed field, and the first `max_samples` changes.
    pub fn summary(&self, max_samples: usize) -> DataDiffSummary {
        let count = |section: DiffSection| {
            let ids: BTreeSet<&str> = self
                .changed
                .iter()
                .filter(|c| c.section == section)
                .map(|c| &*c.id)
                .collect();
            u32::try_from(ids.len()).unwrap_or(u32::MAX)
        };
        DataDiffSummary {
            weapons_changed: count(DiffSection::Weapon),
            items_changed: count(DiffSection::Item),
            enemies_changed: count(DiffSection::Enemy),
            samples: self
                .changed
                .iter()
                .take(max_samples)
                .map(|c| DiffSample {
                    path: format!("{}/{}", c.name, c.path).into(),
                    old: c.old.clone(),
                    new: c.new.clone(),
                })
                .collect(),
        }
    }
}

/// Flattens a JSON value into `path → text` (objects by key, arrays by index), skipping the dense ids and keys that
/// differ between bundles without a data change.
fn flatten(v: &serde_json::Value, prefix: &str, out: &mut BTreeMap<String, String>) {
    use serde_json::Value;
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if prefix.is_empty() && matches!(k.as_str(), "id" | "key" | "name" | "attacks") {
                    continue;
                }
                let p = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten(x, &p, out);
            }
        }
        Value::Array(a) => {
            if a.is_empty() {
                out.insert(prefix.to_owned(), "[]".into());
            }
            for (i, x) in a.iter().enumerate() {
                flatten(x, &format!("{prefix}[{i}]"), out);
            }
        }
        Value::String(s) => {
            out.insert(prefix.to_owned(), s.clone());
        }
        other => {
            out.insert(prefix.to_owned(), other.to_string());
        }
    }
}

/// The flattened fields of a record; a weapon's attacks are keyed by attack slug (`normal_attack cc`).
fn fields(v: &serde_json::Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    flatten(v, "", &mut out);
    if let Some(serde_json::Value::Array(atts)) = v.get("attacks") {
        for a in atts {
            let slug = a
                .get("key")
                .and_then(|k| k.get("slug"))
                .and_then(|s| s.as_str())
                .unwrap_or("?")
                .to_owned();
            let mut f = BTreeMap::new();
            flatten(a, "", &mut f);
            for (k, x) in f {
                out.insert(format!("{slug} {k}"), x);
            }
        }
    }
    out
}

fn stance_key(b: &Bundle, s: &wfd_model::Stance) -> String {
    b.items
        .get(s.item.0 as usize)
        .map(|i| i.unique_name.to_string())
        .unwrap_or_default()
}

fn english(b: &Bundle, key: &str) -> Box<str> {
    b.names
        .get("en", &wfd_model::NameKey::new(key))
        .unwrap_or(key)
        .into()
}

fn records<T: Serialize>(
    list: &[T],
    id: impl Fn(&T) -> String,
) -> BTreeMap<String, serde_json::Value> {
    list.iter()
        .map(|r| {
            (
                id(r),
                serde_json::to_value(r).unwrap_or(serde_json::Value::Null),
            )
        })
        .collect()
}

fn compare(
    d: &mut DataDiff,
    section: DiffSection,
    old: BTreeMap<String, serde_json::Value>,
    new: BTreeMap<String, serde_json::Value>,
    name_of: impl Fn(&str) -> Box<str>,
) {
    for k in old.keys().filter(|k| !new.contains_key(*k)) {
        d.removed.push(DiffRecord {
            section,
            id: k.as_str().into(),
        });
    }
    for (k, nv) in &new {
        let Some(ov) = old.get(k) else {
            d.added.push(DiffRecord {
                section,
                id: k.as_str().into(),
            });
            continue;
        };
        if ov == nv {
            continue;
        }
        let (fo, fnew) = (fields(ov), fields(nv));
        let paths: BTreeSet<&String> = fo.keys().chain(fnew.keys()).collect();
        for p in paths {
            let (a, b) = (fo.get(p), fnew.get(p));
            if a != b {
                d.changed.push(FieldChange {
                    section,
                    id: k.as_str().into(),
                    name: name_of(k),
                    path: p.as_str().into(),
                    old: a.map(|s| s.as_str()).unwrap_or("–").into(),
                    new: b.map(|s| s.as_str()).unwrap_or("–").into(),
                });
            }
        }
    }
}

/// [`crate::diff()`]: compares two bundles record by record (matched by uniqueName, never by dense id). Dense ids and
/// stable keys are not compared; a weapon's attacks are matched by attack slug.
pub fn diff_bundles(old: &Bundle, new: &Bundle) -> DataDiff {
    let mut d = DataDiff::default();
    let nm = |k: &str| english(new, k);
    compare(
        &mut d,
        DiffSection::Weapon,
        records(&old.weapons, |w| w.unique_name.to_string()),
        records(&new.weapons, |w| w.unique_name.to_string()),
        nm,
    );
    compare(
        &mut d,
        DiffSection::Item,
        records(&old.items, |w| w.unique_name.to_string()),
        records(&new.items, |w| w.unique_name.to_string()),
        nm,
    );
    compare(
        &mut d,
        DiffSection::Set,
        records(&old.sets, |w| w.unique_name.to_string()),
        records(&new.sets, |w| w.unique_name.to_string()),
        nm,
    );
    compare(
        &mut d,
        DiffSection::Stance,
        records(&old.stances, |s| stance_key(old, s)),
        records(&new.stances, |s| stance_key(new, s)),
        nm,
    );
    let table_key =
        |t: &wfd_model::ComboTable| serde_json::to_string(&t.source).unwrap_or_default();
    compare(
        &mut d,
        DiffSection::ComboTable,
        records(&old.combo_tables, table_key),
        records(&new.combo_tables, table_key),
        |k| k.into(),
    );
    compare(
        &mut d,
        DiffSection::Modular,
        records(std::slice::from_ref(&old.modular), |_| "modular".into()),
        records(std::slice::from_ref(&new.modular), |_| "modular".into()),
        |k| k.into(),
    );
    compare(
        &mut d,
        DiffSection::Frame,
        records(&old.frames, |w| w.unique_name.to_string()),
        records(&new.frames, |w| w.unique_name.to_string()),
        nm,
    );
    compare(
        &mut d,
        DiffSection::Enemy,
        records(&old.enemies, |w| w.unique_name.to_string()),
        records(&new.enemies, |w| w.unique_name.to_string()),
        nm,
    );
    compare(
        &mut d,
        DiffSection::Rules,
        records(std::slice::from_ref(&old.rules), |_| "rules".into()),
        records(std::slice::from_ref(&new.rules), |_| "rules".into()),
        |k| k.into(),
    );
    compare(
        &mut d,
        DiffSection::Names,
        records(std::slice::from_ref(&old.names), |_| "names".into()),
        records(std::slice::from_ref(&new.names), |_| "names".into()),
        |k| k.into(),
    );
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(
        section: DiffSection,
        id: &str,
        name: &str,
        path: &str,
        old: &str,
        new: &str,
    ) -> FieldChange {
        FieldChange {
            section,
            id: id.into(),
            name: name.into(),
            path: path.into(),
            old: old.into(),
            new: new.into(),
        }
    }

    #[test]
    fn display_is_the_cli_line() {
        let c = change(
            DiffSection::Weapon,
            "furis",
            "Furis",
            "normal_attack cc",
            "0.05",
            "0.07",
        );
        assert_eq!(c.to_string(), "Furis/normal_attack cc 0.05 → 0.07");
    }

    #[test]
    fn summary_counts_records_not_fields() {
        let d = DataDiff {
            added: vec![DiffRecord {
                section: DiffSection::Item,
                id: "new".into(),
            }],
            removed: vec![],
            changed: vec![
                change(
                    DiffSection::Weapon,
                    "w1",
                    "Furis",
                    "normal_attack cc",
                    "0.05",
                    "0.07",
                ),
                change(
                    DiffSection::Weapon,
                    "w1",
                    "Furis",
                    "normal_attack cd",
                    "1.5",
                    "1.7",
                ),
                change(
                    DiffSection::Weapon,
                    "w2",
                    "Lato",
                    "normal_attack sc",
                    "0.1",
                    "0.12",
                ),
                change(DiffSection::Enemy, "e1", "Lancer", "armor", "100", "150"),
                change(
                    DiffSection::Rules,
                    "factions",
                    "factions",
                    "grineer COR",
                    "1.5",
                    "1.75",
                ),
            ],
        };
        assert!(!d.is_empty() && DataDiff::default().is_empty());
        let s = d.summary(2);
        assert_eq!(
            (s.weapons_changed, s.items_changed, s.enemies_changed),
            (2, 0, 1)
        );
        assert_eq!(s.samples.len(), 2);
        assert_eq!(&*s.samples[1].path, "Furis/normal_attack cd");
        assert_eq!((&*s.samples[1].old, &*s.samples[1].new), ("1.5", "1.7"));
    }

    /// testing.md §4 "Diff": the diff of two fixture versions (the mini fixture and a copy with one changed attack
    /// field, one changed enemy field, one removed and one added item), as `wfd-datagen diff` prints it.
    #[test]
    fn diff_snapshot_on_two_fixture_versions() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini");
        let old = wfd_data::GameData::from_json_dir(&dir)
            .unwrap()
            .bundle()
            .clone();
        let mut new = old.clone();
        let w = new
            .weapons
            .iter_mut()
            .find(|w| w.unique_name.as_str() == "/Lotus/Weapons/Tenno/Rifle/BratonPrime")
            .unwrap();
        w.attacks[0].cc = 0.14;
        w.attacks[0].fire.rate = 10.0;
        let e = new
            .enemies
            .iter_mut()
            .find(|e| e.unique_name.as_str() == "wfd:enemy/grineer/lancer")
            .unwrap();
        e.armor = 150.0;
        // A named item of the base fixture (Serration, `data/fixtures/mini/items/weapon_mod.json`) is removed and a
        // new one takes its place, so the snapshot does not depend on which item a fixture extension file adds last
        // and no other record's item index moves (T18b; ruling 2 on T19).
        let pos = new
            .items
            .iter()
            .position(|i| {
                i.unique_name.as_str() == "/Lotus/Upgrades/Mods/Rifle/WeaponDamageAmountMod"
            })
            .expect("Serration is in the mini fixture");
        new.items[pos].unique_name =
            wfd_model::UniqueName::from("/Lotus/Upgrades/Mods/Test/NewMod");
        let d = diff_bundles(&old, &new);
        let mut lines: Vec<String> = Vec::new();
        for r in &d.added {
            lines.push(format!("+ {:?} {}", r.section, r.id));
        }
        for r in &d.removed {
            lines.push(format!("- {:?} {}", r.section, r.id));
        }
        lines.extend(d.changed.iter().map(ToString::to_string));
        insta::assert_snapshot!("fixture_diff", lines.join("\n"));
        assert!(diff_bundles(&old, &old).is_empty());
    }
}
