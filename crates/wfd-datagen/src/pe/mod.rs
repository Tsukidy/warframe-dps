//! DE Public Export: the LZMA index and the manifests (pipeline.md §3.2, §4.2). Owner: T05.
//!
//! The index ([`index`]: legacy LZMA-alone with `lzma-rs`, CRLF lines used verbatim in manifest URLs), the build
//! label, and the manifest wire structs ([`wire`]: strict `serde_json` with a lenient fallback that strips raw control
//! characters; float32 noise rounded to 6 significant digits on import), incl. `ExportWarframes` and `ExportManifest`.

pub mod index;
pub mod wire;

pub use index::{PeIndex, PeIndexEntry};
pub use wire::{
    PeAbility, PeArcane, PeLevelStats, PeModSet, PeSentinel, PeTexture, PeUpgrade, PeUpgradeEntry,
    PeUpgradeValue, PeWarframe, PeWeapon,
};

use crate::wiki::de::count_unknown;
use crate::{DatagenError, Report};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

/// Base URL of the Public Export (pipeline.md §3.2): the index is `<base>index_en.txt.lzma`, a manifest
/// `<base>Manifest/<index line>`, an image `<base><textureLocation>`.
pub const PE_BASE_URL: &str = "https://content.warframe.com/PublicExport/";

/// The index file (pipeline.md §11).
pub const PE_INDEX: &str = "index_en.txt.lzma";

/// The manifests the pipeline reads (pipeline.md §11), by the name before `!<hash>` in the index.
/// `ExportWarframes_en.json` also holds `ExportAbilities` (Helminth abilities, for buff ids).
pub const PE_MANIFESTS: [&str; 6] = [
    "ExportWeapons_en.json",
    "ExportUpgrades_en.json",
    "ExportRelicArcane_en.json",
    "ExportWarframes_en.json",
    "ExportSentinels_en.json",
    "ExportManifest.json",
];

/// The typed wire records of the Public Export manifests (weapons, upgrades and mod sets with riven `upgradeEntries`,
/// arcanes, warframes and abilities, sentinels, `textureLocation`s) and the build label. The name and module path are
/// the contract (CONTRACTS.md T02c); the fields are T05's.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PeRecords {
    /// The label of the Public Export the manifests came from ([`crate::fetch::PePin::label`]): DE's `buildLabel`
    /// when the lock pins one, else the index's stand-in [`index_label`] (`index-20261028T171419Z`; request T05-R1).
    pub build_label: Option<Box<str>>,
    /// Manifest name → content hash of the manifests read.
    pub hashes: BTreeMap<Box<str>, Box<str>>,
    /// `ExportWeapons_en.json` `ExportWeapons`.
    pub weapons: Vec<PeWeapon>,
    /// `ExportWeapons_en.json` `ExportRailjackWeapons` (not joined; pipeline.md §11 excludes railjack).
    pub railjack_weapons: Vec<PeWeapon>,
    /// `ExportUpgrades_en.json` `ExportUpgrades`.
    pub upgrades: Vec<PeUpgrade>,
    /// `ExportUpgrades_en.json` `ExportModSet`.
    pub mod_sets: Vec<PeModSet>,
    /// `ExportRelicArcane_en.json` records without `relicRewards`: the arcanes.
    pub arcanes: Vec<PeArcane>,
    /// Relics skipped from `ExportRelicArcane`.
    pub relics_skipped: u32,
    /// `ExportWarframes_en.json` `ExportWarframes`.
    pub warframes: Vec<PeWarframe>,
    /// `ExportWarframes_en.json` `ExportAbilities` (Helminth abilities).
    pub abilities: Vec<PeAbility>,
    /// `ExportSentinels_en.json` `ExportSentinels`.
    pub sentinels: Vec<PeSentinel>,
    /// `ExportManifest.json` `Manifest`: uniqueName → `textureLocation`.
    pub textures: BTreeMap<Box<str>, Box<str>>,
}

impl PeRecords {
    /// Parses the manifests of [`PE_MANIFESTS`] (name → bytes; every one must be present) and counts unknown fields.
    /// `hashes` and `build_label` are the caller's (the cache and the index know them).
    pub fn parse(
        manifests: &BTreeMap<Box<str>, Vec<u8>>,
        report: &mut Report,
    ) -> Result<PeRecords, DatagenError> {
        let file = |name: &str| -> Result<serde_json::Value, DatagenError> {
            let bytes = manifests.get(name).ok_or_else(|| DatagenError::Parse {
                file: name.into(),
                detail: "manifest missing".into(),
            })?;
            parse_json(name, bytes)
        };
        let mut r = PeRecords::default();
        let weapons = file("ExportWeapons_en.json")?;
        r.weapons = array(&weapons, "ExportWeapons_en.json", "ExportWeapons")?;
        r.railjack_weapons = array_opt(&weapons, "ExportWeapons_en.json", "ExportRailjackWeapons")?;
        let upgrades = file("ExportUpgrades_en.json")?;
        r.upgrades = array(&upgrades, "ExportUpgrades_en.json", "ExportUpgrades")?;
        r.mod_sets = array(&upgrades, "ExportUpgrades_en.json", "ExportModSet")?;
        let relic_arcane = file("ExportRelicArcane_en.json")?;
        let records = relic_arcane
            .get("ExportRelicArcane")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| missing("ExportRelicArcane_en.json", "ExportRelicArcane"))?;
        for (i, v) in records.iter().enumerate() {
            if v.get("relicRewards").is_some() {
                r.relics_skipped += 1;
            } else {
                r.arcanes.push(record(
                    "ExportRelicArcane_en.json",
                    "ExportRelicArcane",
                    i,
                    v,
                )?);
            }
        }
        let warframes = file("ExportWarframes_en.json")?;
        r.warframes = array(&warframes, "ExportWarframes_en.json", "ExportWarframes")?;
        r.abilities = array_opt(&warframes, "ExportWarframes_en.json", "ExportAbilities")?;
        let sentinels = file("ExportSentinels_en.json")?;
        r.sentinels = array(&sentinels, "ExportSentinels_en.json", "ExportSentinels")?;
        let textures: Vec<PeTexture> = array(
            &file("ExportManifest.json")?,
            "ExportManifest.json",
            "Manifest",
        )?;
        count_unknown(report, &textures);
        r.textures = textures
            .into_iter()
            .map(|t| (t.unique_name, t.texture_location))
            .collect();
        count_unknown(report, &r.weapons);
        count_unknown(report, &r.railjack_weapons);
        count_unknown(report, &r.upgrades);
        count_unknown(report, &r.mod_sets);
        count_unknown(report, &r.arcanes);
        count_unknown(report, &r.warframes);
        count_unknown(report, &r.abilities);
        count_unknown(report, &r.sentinels);
        Ok(r)
    }
}

/// The label that stands in for DE's `buildLabel` (pipeline.md §3.2 "The live `buildLabel` is read from the index
/// metadata"; CONTRACTS.md T05 request T05-R1, provisional): the index has no build label (`DS:pe` §1.1) and DE's
/// `buildLabel` is in the world state, on no allowed host, so the pipeline cannot know it. What it knows is when the
/// index changed: its `Last-Modified`, recorded in the lock as `index_last_modified` (RFC 3339). This label is that
/// time, marked as such so nobody takes it for DE's label: `index-<ISO 8601 basic UTC>` (`index-20261028T171419Z`
/// for the index of 2026-10-28 17:14:19 GMT, whose live build was `2026.10.28.09.54`); safe in a bundle file name.
/// `None` when `index_last_modified` is not an RFC 3339 UTC time.
pub fn index_label(index_last_modified: &str) -> Option<Box<str>> {
    crate::fetch::time::rfc3339_to_basic(index_last_modified).map(|b| format!("index-{b}").into())
}

/// Parses a manifest: strict `serde_json`, then a lenient retry with raw control characters removed (older exports
/// had them inside strings; `DS:pe` §1.1).
pub fn parse_json(name: &str, bytes: &[u8]) -> Result<serde_json::Value, DatagenError> {
    match serde_json::from_slice(bytes) {
        Ok(v) => Ok(v),
        Err(strict) => {
            let cleaned: Vec<u8> = bytes.iter().copied().filter(|b| *b >= 0x20).collect();
            serde_json::from_slice(&cleaned).map_err(|_| DatagenError::Parse {
                file: name.into(),
                detail: strict.to_string(),
            })
        }
    }
}

fn missing(file: &str, key: &str) -> DatagenError {
    DatagenError::Parse {
        file: file.into(),
        detail: format!("no array {key}"),
    }
}

fn record<T: DeserializeOwned>(
    file: &str,
    key: &str,
    i: usize,
    v: &serde_json::Value,
) -> Result<T, DatagenError> {
    let what = v
        .get("uniqueName")
        .and_then(serde_json::Value::as_str)
        .map_or_else(|| format!("{key}[{i}]"), |u| format!("{key}[{i}] {u}"));
    crate::wiki::de::from_value(file, &what, v)
}

fn array<T: DeserializeOwned>(
    v: &serde_json::Value,
    file: &str,
    key: &str,
) -> Result<Vec<T>, DatagenError> {
    let items = v
        .get(key)
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| missing(file, key))?;
    items
        .iter()
        .enumerate()
        .map(|(i, x)| record(file, key, i, x))
        .collect()
}

fn array_opt<T: DeserializeOwned>(
    v: &serde_json::Value,
    file: &str,
    key: &str,
) -> Result<Vec<T>, DatagenError> {
    if v.get(key).is_none() {
        return Ok(Vec::new());
    }
    array(v, file, key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{code_spans, pipeline_md, table_cell};

    #[test]
    fn files_are_those_of_pipeline_md_section_11() {
        let spans = code_spans(&table_cell(&pipeline_md(), "Public Export"));
        assert_eq!(spans[0], PE_INDEX);
        let manifests: Vec<&str> = spans
            .iter()
            .map(String::as_str)
            .filter(|s| s.ends_with(".json"))
            .collect();
        assert_eq!(manifests, PE_MANIFESTS);
        assert!(pipeline_md().contains(&format!("{PE_BASE_URL}{PE_INDEX}")));
    }

    /// The fixture manifests of `tests/fixtures/upstream/pe/` parse; float32 noise is rounded; relics are skipped;
    /// the fixture index (compressed here) names every manifest.
    #[test]
    fn fixture_manifests_parse() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/upstream/pe");
        let files: BTreeMap<Box<str>, Vec<u8>> = PE_MANIFESTS
            .iter()
            .map(|m| (Box::from(*m), std::fs::read(dir.join(m)).unwrap()))
            .collect();
        let mut report = Report::default();
        let r = PeRecords::parse(&files, &mut report).unwrap();
        let furis = &r.weapons[0];
        assert_eq!(
            (furis.critical_chance, furis.fire_rate),
            (Some(0.05), Some(10.0))
        );
        assert_eq!(&furis.damage_per_shot[..3], [3.0, 14.0, 3.0]);
        assert_eq!(r.weapons[1].heavy_attack_damage, Some(990.0));
        assert_eq!(r.weapons[1].follow_through, Some(0.7));
        let riven = r
            .upgrades
            .iter()
            .find(|u| !u.upgrade_entries.is_empty())
            .unwrap();
        assert_eq!(riven.upgrade_entries[1].upgrade_values[0].value, 0.01);
        assert_eq!(r.upgrades[1].description.len(), 1);
        assert_eq!((r.arcanes.len(), r.relics_skipped), (1, 1));
        assert_eq!(
            r.warframes[0].abilities[0].ability_name.as_ref(),
            "Rhino Charge"
        );
        assert_eq!(r.abilities.len(), 1);
        assert_eq!(
            r.textures["/Lotus/Weapons/Tenno/Pistol/AutoPistol"].as_ref(),
            "/Lotus/Interface/Icons/Store/Furis.png!00_abc"
        );
        assert!(
            report.unknown_fields.is_empty(),
            "{:?}",
            report.unknown_fields
        );

        let text = std::fs::read_to_string(dir.join("index_en.txt")).unwrap();
        let mut lz = Vec::new();
        lzma_rs::lzma_compress(&mut std::io::Cursor::new(text.as_bytes()), &mut lz).unwrap();
        let index = PeIndex::from_lzma(&lz).unwrap();
        for m in PE_MANIFESTS {
            assert!(index.get(m).is_some(), "{m}");
        }
        let mut missing = files.clone();
        missing.remove("ExportSentinels_en.json");
        assert!(PeRecords::parse(&missing, &mut report).is_err());
    }

    #[test]
    fn lenient_fallback_strips_raw_control_characters() {
        let raw = b"{\"a\": \"line\r\nbreak\"}";
        assert_eq!(
            parse_json("x", raw).unwrap(),
            serde_json::json!({ "a": "linebreak" })
        );
        assert!(parse_json("x", b"{").is_err());
    }

    #[test]
    fn the_stand_in_label_is_the_index_time_and_not_a_build_label() {
        let label = index_label("2026-10-28T17:14:19Z").unwrap();
        assert_eq!(&*label, "index-20261028T171419Z");
        // Not in DE's `YYYY.MM.DD.HH.MM` form (pipeline.md §3.3 example `2026.10.28.09.54`).
        assert!(!label.contains('.'));
        assert_eq!(index_label("Wed, 28 Oct 2026 17:14:19 GMT"), None);
        assert_eq!(index_label("yesterday"), None);
    }
}
