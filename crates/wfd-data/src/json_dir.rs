//! The canonical JSON layout of pipeline.md §8.1 (`data/generated/`, `data/fixtures/mini/`) read into one [`Bundle`],
//! with the extension files `extra/*.json` merged by the rule of `data/fixtures/README.md` ("Extension files"; the
//! reference implementation is `crates/wfd-model/tests/fixtures.rs`). Shared by [`crate::GameData::from_json_dir`] and
//! `build.rs` (included with `#[path]`), so the embedded bundle and the test bundle are read by the same code.

use crate::error::DataError;
use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use wfd_model::{
    Bundle, ComboTable, Enemy, Frame, Item, NameKey, NameTable, SetDef, StableKey, Stance,
    UniqueName, Weapon,
};

/// Weapon files of the §8.1 layout, in the order that defines the dense `WeaponId`s.
pub const WEAPON_FILES: [&str; 8] = [
    "primary",
    "secondary",
    "melee",
    "archgun",
    "archmelee",
    "exalted",
    "companion",
    "modular",
];

/// Item files of the §8.1 layout, in the order that defines the dense `ItemId`s.
pub const ITEM_FILES: [&str; 10] = [
    "weapon_mod",
    "weapon_arcane",
    "frame_mod",
    "aura",
    "frame_arcane",
    "shard",
    "stance",
    "incarnon",
    "buff",
    "custom",
];

/// The extensible lists of `rules` and `modular` (readable JSON paths) and the natural keys of their rows
/// (`data/fixtures/README.md` "Extension files" rule 3). Each inner slice is one key: the listed fields together; a
/// field `"0"` indexes a tuple row; an empty key is the row itself; a field `f[]` makes every element of the row's list
/// `f` a key.
const LIST_KEYS: &[(&str, &[&[&str]])] = &[
    ("rules.factions", &[&["id"], &["slug"]]),
    ("rules.scaling", &[&["name"]]),
    ("rules.mult_groups", &[&["id"]]),
    ("rules.slot_layouts", &[&["class"]]),
    ("rules.body_parts.faction_heads", &[&["factions[]"]]),
    ("rules.special_dr", &[&["id"]]),
    ("rules.riven_traits", &[&["id"]]),
    (
        "rules.riven_formula.layouts",
        &[&["positives", "negatives"]],
    ),
    ("rules.toggles", &[&["id"]]),
    ("rules.melee.heavy_class", &[&["class"]]),
    ("rules.melee.heavy_kappa", &[&["0"]]),
    (
        "rules.melee.attack_triggers",
        &[&["weapons", "trigger", "attack", "attack_idx"]],
    ),
    ("rules.melee.stance_co", &[&["stance", "class"]]),
    ("rules.melee.finishers", &[&["class", "weapons"]]),
    ("rules.melee.combo_specials", &[&["0"]]),
    ("rules.helminth.restricted", &[&[]]),
    ("rules.helminth.hosts", &[&["frame"]]),
    ("rules.categories", &[&["bit"], &["name"]]),
    ("rules.tags", &[&["id"], &["name"]]),
    ("modular.chambers", &[&["unique_name"], &["key"]]),
    ("modular.grips", &[&["unique_name"], &["key"]]),
    ("modular.loaders", &[&["unique_name"], &["key"]]),
    ("modular.strikes", &[&["unique_name"], &["key"]]),
    ("modular.links", &[&["unique_name"], &["key"]]),
];

/// One `extra/<task>.json` file.
#[derive(serde::Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Extra {
    weapons: Vec<Weapon>,
    items: Vec<Item>,
    enemies: Vec<Enemy>,
    sets: Vec<SetDef>,
    frames: Vec<Frame>,
    combo_tables: Vec<ComboTable>,
    stances: Vec<Stance>,
    names: BTreeMap<NameKey, Box<str>>,
    stable_keys: Vec<(StableKey, UniqueName)>,
    rules: Option<serde_json::Value>,
    modular: Option<serde_json::Value>,
}

fn json_error(path: &Path, message: impl std::fmt::Display) -> DataError {
    DataError::Json {
        path: path.to_path_buf(),
        message: message.to_string().into(),
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, DataError> {
    let text = std::fs::read_to_string(path).map_err(|source| DataError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|e| json_error(path, e))
}

/// `dir/*.json` in file-name order (empty when the directory does not exist).
fn json_files(dir: &Path) -> Result<Vec<PathBuf>, DataError> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(DataError::Io {
                path: dir.to_path_buf(),
                source,
            });
        }
    };
    let mut v = Vec::new();
    for e in rd {
        let p = e
            .map_err(|source| DataError::Io {
                path: dir.to_path_buf(),
                source,
            })?
            .path();
        if p.extension().is_some_and(|x| x == "json") {
            v.push(p);
        }
    }
    v.sort();
    Ok(v)
}

fn row_keys(row: &serde_json::Value, key: &[&str]) -> Vec<String> {
    let field = |f: &str| match row {
        serde_json::Value::Array(a) => f.parse::<usize>().ok().and_then(|i| a.get(i)).cloned(),
        _ => row.get(f).cloned(),
    };
    match key {
        [] => vec![row.to_string()],
        [f] if f.ends_with("[]") => match field(&f[..f.len() - 2]) {
            Some(serde_json::Value::Array(a)) => a.iter().map(|v| v.to_string()).collect(),
            other => vec![format!("{other:?}")],
        },
        _ => vec![
            serde_json::Value::Array(
                key.iter()
                    .map(|f| field(f).unwrap_or(serde_json::Value::Null))
                    .collect(),
            )
            .to_string(),
        ],
    }
}

fn check_list_keys(root: &serde_json::Value, what: &str) -> Result<(), String> {
    for (path, keys) in LIST_KEYS {
        let Some(rest) = path.strip_prefix(what).and_then(|p| p.strip_prefix('.')) else {
            continue;
        };
        let Some(serde_json::Value::Array(rows)) = rest.split('.').try_fold(root, |v, k| v.get(k))
        else {
            continue;
        };
        for key in *keys {
            let mut seen = BTreeSet::new();
            for row in rows {
                for k in row_keys(row, key) {
                    if !seen.insert(k.clone()) {
                        return Err(format!(
                            "{path}: two rows with the key {key:?} = {k}; an extension adds rows, it never \
                             overrides one"
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

/// The merge rule of rule 3: objects merge key by key, a key absent or `null` in the base takes the extension's
/// value, the keyed lists and the citation lists (`…sources`) are concatenated, every other collision is an error.
fn deep_merge(
    base: &mut serde_json::Value,
    ext: serde_json::Value,
    path: &str,
) -> Result<(), String> {
    use serde_json::Value;
    match (base, ext) {
        (Value::Object(b), Value::Object(e)) => {
            for (k, v) in e {
                let p = format!("{path}.{k}");
                match b.get_mut(&k) {
                    None | Some(Value::Null) => {
                        b.insert(k, v);
                    }
                    Some(slot) => deep_merge(slot, v, &p)?,
                }
            }
            Ok(())
        }
        (Value::Array(b), Value::Array(e))
            if path.ends_with(".sources") || LIST_KEYS.iter().any(|(p, _)| *p == path) =>
        {
            b.extend(e);
            Ok(())
        }
        (Value::Array(_), Value::Array(_)) => Err(format!(
            "{path}: not an extensible list (data/fixtures/README.md \"Extension files\" rule 3)"
        )),
        (_, _) => Err(format!(
            "{path}: an extension cannot override an existing value"
        )),
    }
}

fn merge_section<T: serde::Serialize + DeserializeOwned>(
    section: &mut T,
    ext: serde_json::Value,
    what: &str,
) -> Result<(), String> {
    let mut v = serde_json::to_value(&*section).map_err(|e| e.to_string())?;
    if !ext.is_object() {
        return Err(format!("{what}: the extension must be an object"));
    }
    deep_merge(&mut v, ext, what)?;
    check_list_keys(&v, what)?;
    *section = serde_json::from_value(v).map_err(|e| format!("{what}: {e}"))?;
    Ok(())
}

fn apply_extra(
    b: &mut Bundle,
    names: &mut BTreeMap<NameKey, Box<str>>,
    x: Extra,
) -> Result<(), String> {
    b.weapons.extend(x.weapons);
    for it in &x.items {
        *b.manifest
            .coverage
            .0
            .entry(it.kind.slug().into())
            .or_default()
            .entry(it.status)
            .or_default() += 1;
    }
    b.items.extend(x.items);
    b.enemies.extend(x.enemies);
    b.sets.extend(x.sets);
    b.frames.extend(x.frames);
    b.combo_tables.extend(x.combo_tables);
    b.stances.extend(x.stances);
    for (k, v) in x.names {
        if names.insert(k.clone(), v).is_some() {
            return Err(format!("names: {k} exists"));
        }
    }
    b.stable_keys.extend(x.stable_keys);
    if let Some(r) = x.rules {
        merge_section(&mut b.rules, r, "rules")?;
    }
    if let Some(m) = x.modular {
        merge_section(&mut b.modular, m, "modular")?;
    }
    Ok(())
}

/// Reads a directory of the §8.1 layout: the per-kind files in the order that defines the dense ids, `enemies/*.json`
/// and `names/*.json` (one locale per file) in file-name order, the optional `retired_keys.json` (`Bundle.retired_keys`
/// as `[[key, uniqueName], …]`; absent = none), then `extra/*.json` in file-name order. Not validated: callers run
/// [`crate::validate::validate`].
pub fn load_json_dir(dir: &Path) -> Result<Bundle, DataError> {
    let mut weapons = Vec::new();
    for f in WEAPON_FILES {
        weapons.extend(read::<Vec<Weapon>>(&dir.join(format!("weapons/{f}.json")))?);
    }
    let mut items = Vec::new();
    for f in ITEM_FILES {
        items.extend(read::<Vec<Item>>(&dir.join(format!("items/{f}.json")))?);
    }
    let mut enemies = Vec::new();
    for p in json_files(&dir.join("enemies"))? {
        enemies.extend(read::<Vec<Enemy>>(&p)?);
    }
    let mut locales: BTreeMap<Box<str>, BTreeMap<NameKey, Box<str>>> = BTreeMap::new();
    for p in json_files(&dir.join("names"))? {
        let locale: Box<str> = p
            .file_stem()
            .map(|s| s.to_string_lossy().into())
            .unwrap_or_default();
        locales.insert(locale, read(&p)?);
    }
    let retired_path = dir.join("retired_keys.json");
    let retired_keys = if retired_path.is_file() {
        read(&retired_path)?
    } else {
        Vec::new()
    };
    let mut b = Bundle {
        manifest: read(&dir.join("manifest.json"))?,
        weapons,
        items,
        sets: read(&dir.join("sets.json"))?,
        stances: read(&dir.join("stances.json"))?,
        modular: read(&dir.join("modular.json"))?,
        combo_tables: read(&dir.join("combo_tables.json"))?,
        frames: read(&dir.join("frames.json"))?,
        enemies,
        rules: read(&dir.join("rules.json"))?,
        names: NameTable::default(),
        stable_keys: read(&dir.join("stable_keys.json"))?,
        retired_keys,
    };
    let mut en = locales.remove("en").unwrap_or_default();
    for p in json_files(&dir.join("extra"))? {
        let x: Extra = read(&p)?;
        apply_extra(&mut b, &mut en, x).map_err(|e| json_error(&p, e))?;
    }
    locales.insert("en".into(), en);
    b.names = NameTable(locales);
    Ok(b)
}
