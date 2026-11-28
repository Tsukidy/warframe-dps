//! `data/curated/aliases/inspiration.toml`: inspiration names → our uniqueNames (pipeline.md §6.1; T10). Embedded at
//! compile time and parsed once; the file's header documents the tables and the lookup order.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The embedded alias file.
const ALIASES_TOML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/curated/aliases/inspiration.toml"
));

/// Parsed form of `aliases/inspiration.toml`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aliases {
    /// File format version (1).
    pub schema: u32,
    /// Citations of the file (checked to be present by the tests, not used by the import).
    #[serde(default)]
    #[allow(
        dead_code,
        reason = "documentation field of the file, read by the tests only"
    )]
    pub sources: Vec<String>,
    /// `w`: weapon name → uniqueName.
    #[serde(default)]
    pub weapons: BTreeMap<String, String>,
    /// `e`: enemy name → uniqueName.
    #[serde(default)]
    pub enemies: BTreeMap<String, String>,
    /// `m.<slot>` names of mods, arcanes, stances and auras → uniqueName.
    #[serde(default)]
    pub items: BTreeMap<String, String>,
    /// `z.*`, `k.*` part names → uniqueName.
    #[serde(default)]
    pub parts: BTreeMap<String, String>,
    /// Archon shard names.
    #[serde(default)]
    pub shard: Vec<ShardAlias>,
    /// Incarnon perk index remaps.
    #[serde(default)]
    pub incarnon: Vec<IncarnonAlias>,
}

/// One `[[shard]]` row.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShardAlias {
    /// The inspiration's shard name.
    pub name: String,
    /// Our shard item.
    pub unique_name: String,
    /// The name is the tauforged variant.
    pub tauforged: bool,
}

/// One `[[incarnon]]` row.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncarnonAlias {
    /// The weapon's uniqueName.
    pub weapon: String,
    /// The inspiration's evolution slot, 19 ..= 22.
    pub slot: u8,
    /// The inspiration's perk index `pId`.
    pub p_id: u8,
    /// Our perk index (`SlotContent::Perk.index`).
    pub index: u8,
}

impl Aliases {
    /// Parses an alias file.
    pub fn parse(text: &str) -> Result<Aliases, String> {
        let a: Aliases = toml::from_str(text).map_err(|e| e.to_string())?;
        if a.schema != 1 {
            return Err(format!("unsupported schema {}", a.schema));
        }
        for r in &a.incarnon {
            if !(19..=22).contains(&r.slot) {
                return Err(format!(
                    "incarnon alias of {}: slot {} is not 19 ..= 22",
                    r.weapon, r.slot
                ));
            }
        }
        Ok(a)
    }

    /// The embedded file, parsed on first use. A broken file is a build defect caught by the crate's tests.
    pub fn embedded() -> &'static Aliases {
        static CELL: OnceLock<Aliases> = OnceLock::new();
        CELL.get_or_init(|| {
            Aliases::parse(ALIASES_TOML)
                .unwrap_or_else(|e| panic!("data/curated/aliases/inspiration.toml: {e}"))
        })
    }

    /// Our perk index for the inspiration's `(slot, p_id)` on a weapon.
    pub fn perk_index(&self, weapon: &str, slot: u8, p_id: u8) -> u8 {
        self.incarnon
            .iter()
            .find(|r| r.weapon == weapon && r.slot == slot && r.p_id == p_id)
            .map_or(p_id, |r| r.index)
    }

    /// The inspiration's `p_id` for our perk index (the inverse of [`Aliases::perk_index`]).
    pub fn p_id(&self, weapon: &str, slot: u8, index: u8) -> u8 {
        self.incarnon
            .iter()
            .find(|r| r.weapon == weapon && r.slot == slot && r.index == index)
            .map_or(index, |r| r.p_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_file_parses() {
        let a = Aliases::embedded();
        assert_eq!(a.schema, 1);
        assert!(!a.sources.is_empty());
        // One name maps to one record per table (a TOML table already rejects a repeated key).
        let mut names = std::collections::BTreeSet::new();
        for s in &a.shard {
            assert!(names.insert(s.name.as_str()), "shard {} twice", s.name);
        }
    }

    #[test]
    fn bad_files_are_rejected() {
        assert!(Aliases::parse("schema = 2").is_err());
        assert!(Aliases::parse("schema = 1\nunknown = 1").is_err());
        assert!(
            Aliases::parse(
                "schema = 1\n[[incarnon]]\nweapon = \"w\"\nslot = 18\np_id = 0\nindex = 0\n"
            )
            .is_err()
        );
    }
}
