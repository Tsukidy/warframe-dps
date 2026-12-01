//! Test-only loader of the mini fixture bundle (`data/fixtures/mini/`, pipeline.md §8.1 layout plus `extra/*.json`),
//! so the link mapping can be tested before `GameData::from_json_dir` (T04) exists. The merge rule follows
//! `data/fixtures/README.md` "Extension files" (reference: `apply_extra` in `crates/wfd-model/tests/fixtures.rs`),
//! without its validation: the fixture test checks the files.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use wfd_model::*;

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures")
}

fn read<T: DeserializeOwned>(path: &Path) -> T {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn json_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

const WEAPON_FILES: [&str; 8] = [
    "primary",
    "secondary",
    "melee",
    "archgun",
    "archmelee",
    "exalted",
    "companion",
    "modular",
];
const ITEM_FILES: [&str; 10] = [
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

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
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

fn deep_merge(base: &mut serde_json::Value, ext: serde_json::Value) {
    use serde_json::Value;
    match (base, ext) {
        (Value::Object(b), Value::Object(e)) => {
            for (k, v) in e {
                match b.get_mut(&k) {
                    None | Some(Value::Null) => {
                        b.insert(k, v);
                    }
                    Some(slot) => deep_merge(slot, v),
                }
            }
        }
        (Value::Array(b), Value::Array(e)) => b.extend(e),
        (b, e) => panic!("extension collision: {b} vs {e}"),
    }
}

fn merge<T: serde::Serialize + DeserializeOwned>(section: &mut T, ext: serde_json::Value) {
    let mut v = serde_json::to_value(&*section).unwrap();
    deep_merge(&mut v, ext);
    *section = serde_json::from_value(v).unwrap();
}

/// The mini bundle with its extension files, loaded once.
pub fn mini() -> &'static Bundle {
    static CELL: OnceLock<Bundle> = OnceLock::new();
    CELL.get_or_init(load_mini)
}

fn load_mini() -> Bundle {
    let dir = fixtures().join("mini");
    let mut weapons = Vec::new();
    for f in WEAPON_FILES {
        weapons.extend(read::<Vec<Weapon>>(&dir.join(format!("weapons/{f}.json"))));
    }
    let mut items = Vec::new();
    for f in ITEM_FILES {
        items.extend(read::<Vec<Item>>(&dir.join(format!("items/{f}.json"))));
    }
    let mut enemies = Vec::new();
    for p in json_files(&dir.join("enemies")) {
        enemies.extend(read::<Vec<Enemy>>(&p));
    }
    let mut names: BTreeMap<NameKey, Box<str>> = read(&dir.join("names/en.json"));
    let mut b = Bundle {
        manifest: read(&dir.join("manifest.json")),
        weapons,
        items,
        sets: read(&dir.join("sets.json")),
        stances: read(&dir.join("stances.json")),
        modular: read(&dir.join("modular.json")),
        combo_tables: read(&dir.join("combo_tables.json")),
        frames: read(&dir.join("frames.json")),
        enemies,
        rules: read(&dir.join("rules.json")),
        names: NameTable::default(),
        stable_keys: read(&dir.join("stable_keys.json")),
        retired_keys: Vec::new(),
    };
    for p in json_files(&dir.join("extra")) {
        let x: Extra = read(&p);
        b.weapons.extend(x.weapons);
        b.items.extend(x.items);
        b.enemies.extend(x.enemies);
        b.sets.extend(x.sets);
        b.frames.extend(x.frames);
        b.combo_tables.extend(x.combo_tables);
        b.stances.extend(x.stances);
        names.extend(x.names);
        b.stable_keys.extend(x.stable_keys);
        if let Some(r) = x.rules {
            merge(&mut b.rules, r);
        }
        if let Some(m) = x.modular {
            merge(&mut b.modular, m);
        }
    }
    b.names.0.insert("en".into(), names);
    b
}

/// The mini bundle renumbered as a user bundle would number new uniqueNames: every key of `pick` becomes a
/// session-local key (≥ `LOCAL_KEY_BASE`), assigned in the order given starting at `LOCAL_KEY_BASE + offset`.
/// Records and the key table follow, so the result is a consistent bundle with different numbering (AD-18).
pub fn renumbered(pick: &[StableKey], offset: u32) -> (Bundle, BTreeMap<StableKey, StableKey>) {
    let mut b = mini().clone();
    let map: BTreeMap<StableKey, StableKey> = pick
        .iter()
        .enumerate()
        .map(|(i, k)| {
            (
                *k,
                StableKey(LOCAL_KEY_BASE + offset + u32::try_from(i).unwrap()),
            )
        })
        .collect();
    let re = |k: &mut StableKey| {
        if let Some(n) = map.get(k) {
            *k = *n;
        }
    };
    b.weapons.iter_mut().for_each(|w| re(&mut w.key));
    b.items.iter_mut().for_each(|i| re(&mut i.key));
    b.enemies.iter_mut().for_each(|e| re(&mut e.key));
    for p in b
        .modular
        .grips
        .iter_mut()
        .chain(b.modular.loaders.iter_mut())
        .chain(b.modular.links.iter_mut())
    {
        re(&mut p.key);
    }
    b.stable_keys.iter_mut().for_each(|(k, _)| re(k));
    (b, map)
}

/// The mini bundle with the full curated riven trait table (`data/curated/rules/riven_traits.toml`, T03b) in place of
/// the fixture's four traits, so the link rows of every trait kind can be tested: negative coefficients (Recoil, Ammo
/// Efficiency), faction multipliers, raw units and the keys two traits share (`base`, `speed`).
pub fn mini_with_curated_riven_traits() -> &'static Bundle {
    static CELL: OnceLock<Bundle> = OnceLock::new();
    CELL.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/curated/rules/riven_traits.toml");
        let text = std::fs::read_to_string(&path).unwrap();
        // The `[[trait]]` rows only (`wfd_model::curated::RivenTraitsFile` needs the model's `curated` feature).
        #[derive(Deserialize)]
        struct TraitsFile {
            #[serde(rename = "trait")]
            traits: Vec<RivenTraitDef>,
        }
        let file: TraitsFile =
            toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut b = mini().clone();
        b.rules.riven_traits = file.traits;
        b
    })
}
