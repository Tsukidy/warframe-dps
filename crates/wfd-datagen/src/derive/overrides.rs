//! The override and alias files of `data/curated/` that `wfd_model::curated::load_curated_files` leaves out
//! (`overrides/`, `aliases/`; contract review M-6, DC-18), read through their authoring types: `WeaponOverrideFile`
//! (`overrides/weapons/<slot>/*.toml`), `AttackOverrideFile` (`overrides/attacks/*.toml`), `EnemyOverrideFile`
//! (`overrides/enemies/*.toml`), `ProgenitorFile` (`overrides/progenitor.toml`), `EnemyAliasFile`
//! (`aliases/enemies.toml`), the CO name map `overrides/co_names.toml` ([`CoNamesFile`], T18; names only,
//! never numbers, pipeline.md §5.2), and the Primary Compression table
//! `overrides/attacks/compression/primary_compression.toml` ([`CompressionFile`], T18; 04 §3.1, pipeline.md §5.3).

use crate::{DatagenError, InputTree};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use wfd_model::curated::{
    AttackOverrideFile, CuratedError, CuratedErrors, EnemyAliasFile, EnemyOverrideFile,
    ProgenitorFile, WeaponOverrideFile, parse_toml,
};

/// `overrides/co_names.toml`: where a 04 §2.14 row's weapon or data-attack name does not name a bundle weapon or one
/// of its `AttackName`s as written, the names it means (pipeline.md §5.2: "rows that do not map are listed in the
/// report and fixed in `data/curated/overrides/co_names.toml` (names only, never numbers)").
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoNamesFile {
    #[serde(default = "one")]
    pub schema: u32,
    #[serde(default)]
    pub sources: Vec<Box<str>>,
    #[serde(default)]
    pub notes: Box<str>,
    /// `[[row]]`: the data attacks of one catalogue row (replacing those of its `Data attack` cell), for every weapon
    /// of the row or one of them.
    #[serde(default)]
    pub row: Vec<CoNameRow>,
    /// `[[weapon]]`: a catalogue weapon name → the bundle weapon's English name.
    #[serde(default)]
    pub weapon: Vec<CoWeaponName>,
}

fn one() -> u32 {
    1
}

/// One `[[row]]` of `overrides/co_names.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoNameRow {
    /// The catalogue row id (`#`).
    pub row: u16,
    /// The row's weapon the names are for; absent = every weapon of the row.
    #[serde(default)]
    pub weapon: Option<Box<str>>,
    /// The data `AttackName`s the row means.
    pub data_attacks: Vec<Box<str>>,
    #[serde(default)]
    pub source: Box<str>,
}

/// One `[[weapon]]` of `overrides/co_names.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoWeaponName {
    /// The name in the catalogue.
    pub catalogue: Box<str>,
    /// The bundle weapon's English name.
    pub weapon: Box<str>,
    #[serde(default)]
    pub source: Box<str>,
}

/// `overrides/attacks/compression/primary_compression.toml`: the per-attack table of `W:Primary_Compression`
/// ("Primary Compression Effectiveness"), transcribed with the data `AttackName`s each page row means (04 §3.1:
/// "The page's effectiveness table is imported as per-attack data (owner of import: data pipeline)"; pipeline.md §5.3
/// row "Primary Compression"; DC-8). Its rows set `Attack.compression_eff` and `Attack.compression_mode`; an attack
/// no row names keeps `None` (no bonus: the page's "Doesn't Work" rows and unlisted attacks).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompressionFile {
    #[serde(default = "one")]
    pub schema: u32,
    #[serde(default)]
    pub sources: Vec<Box<str>>,
    #[serde(default)]
    pub notes: Box<str>,
    #[serde(default)]
    pub row: Vec<CompressionRow>,
}

/// One `[[row]]` of the Primary Compression table: one page row for the weapons that share its data attack names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompressionRow {
    /// Bundle weapons (English names, the wiki `Name`).
    pub weapons: Vec<Box<str>>,
    /// The page's "Attack Name" cell.
    pub attack: Box<str>,
    /// The data `AttackName`s of each weapon the page row covers.
    pub data_attacks: Vec<Box<str>>,
    /// The page's "Compression Effectiveness" as a fraction (1.0 = 100 %).
    pub effectiveness: f64,
    /// The page's "Stacking Behavior with Damage Bonuses".
    pub mode: wfd_model::CompressionMode,
    /// The page line (`W:Primary_Compression L…`) and any Decision.
    pub source: Box<str>,
}

/// Every override and alias file of a curated tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overrides {
    pub weapons: Vec<(PathBuf, WeaponOverrideFile)>,
    pub attacks: Vec<(PathBuf, AttackOverrideFile)>,
    pub enemies: Vec<(PathBuf, EnemyOverrideFile)>,
    pub progenitor: Option<ProgenitorFile>,
    pub enemy_aliases: Option<EnemyAliasFile>,
    pub co_names: CoNamesFile,
    pub compression: CompressionFile,
}

fn is_toml(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "toml")
}

/// Reads the override and alias files of `tree` (every parse error is reported, all at once).
pub fn load_overrides(tree: &InputTree) -> Result<Overrides, DatagenError> {
    let mut out = Overrides::default();
    let mut errors = Vec::new();
    let mut files = tree.files()?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    for (rel, text) in files {
        if !is_toml(&rel) {
            continue;
        }
        let parts: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        let res: Result<(), CuratedError> = match parts.as_slice() {
            ["overrides", "weapons", _, _] => {
                parse_toml(&rel, &text).map(|f| out.weapons.push((rel.clone(), f)))
            }
            ["overrides", "attacks", _] => {
                parse_toml(&rel, &text).map(|f| out.attacks.push((rel.clone(), f)))
            }
            ["overrides", "enemies", _] => {
                parse_toml(&rel, &text).map(|f| out.enemies.push((rel.clone(), f)))
            }
            ["overrides", "progenitor.toml"] => {
                parse_toml(&rel, &text).map(|f| out.progenitor = Some(f))
            }
            ["overrides", "co_names.toml"] => parse_toml(&rel, &text).map(|f| out.co_names = f),
            [
                "overrides",
                "attacks",
                "compression",
                "primary_compression.toml",
            ] => parse_toml(&rel, &text).map(|f| out.compression = f),
            ["aliases", "enemies.toml"] => {
                parse_toml(&rel, &text).map(|f| out.enemy_aliases = Some(f))
            }
            _ => Ok(()),
        };
        if let Err(e) = res {
            errors.push(e);
        }
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(DatagenError::Curated(CuratedErrors(errors)))
    }
}
