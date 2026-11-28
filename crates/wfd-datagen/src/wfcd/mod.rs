//! WFCD warframe-items at a pinned tag (pipeline.md §3.2, §4.2). Owner: T05.
//!
//! The files are fetched raw at the tag and verified by SHA-256 from `data/sources.lock.toml`
//! ([`mod@crate::fetch`]); the newest release is found through the npm registry (`dist-tags.latest`; the git tag is `v` +
//! version). The wire struct [`WfcdItem`] reads plain JSON; `levelStats` lines keep DE colour tokens such as
//! `<DT_FIRE_COLOR>`.

use crate::wiki::de::{Rest, Wire, count_unknown, opt_ext, seq};
use crate::{DatagenError, Report};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Raw files: `<WFCD_RAW_BASE><tag>/data/json/<file>` (pipeline.md §3.2).
pub const WFCD_RAW_BASE: &str = "https://raw.githubusercontent.com/WFCD/warframe-items/";

/// The npm registry document whose `dist-tags.latest` is the newest WFCD release (pipeline.md §3.2).
pub const WFCD_REGISTRY_URL: &str = "https://registry.npmjs.org/@wfcd/items";

/// The dist-tags of the same package on the same host (`{"latest":"1.1276.51"}`, 22 bytes instead of the 4.7 MB
/// document of [`WFCD_REGISTRY_URL`]): what the fetcher asks (CONTRACTS.md T05).
pub const WFCD_DIST_TAGS_URL: &str = "https://registry.npmjs.org/-/package/@wfcd/items/dist-tags";

/// The git tag of an npm version (`1.1276.51` → `v1.1276.51`).
pub fn tag_of_version(version: &str) -> String {
    format!("v{version}")
}

/// The files the pipeline reads (pipeline.md §11; `i18n/<locale>.json` later).
pub const WFCD_FILES: [&str; 10] = [
    "Primary.json",
    "Secondary.json",
    "Melee.json",
    "Arch-Gun.json",
    "Arch-Melee.json",
    "SentinelWeapons.json",
    "Warframes.json",
    "Mods.json",
    "Arcanes.json",
    "Misc.json",
];

/// The typed wire records of the WFCD files (English names, descriptions, image names, per-rank `levelStats`, the
/// catalogue cross-check). The name and module path are the contract (CONTRACTS.md T02c); the fields are T05's.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WfcdRecords {
    /// The tag the files were read at (`v1.1276.51`).
    pub tag: Option<Box<str>>,
    /// File name (of [`WFCD_FILES`]) → its records, in file order.
    pub files: BTreeMap<Box<str>, Vec<WfcdItem>>,
}

impl WfcdRecords {
    /// Parses the files of [`WFCD_FILES`] (name → bytes; every one must be present) and counts unknown fields.
    pub fn parse(
        tag: Option<&str>,
        files: &BTreeMap<Box<str>, Vec<u8>>,
        report: &mut Report,
    ) -> Result<WfcdRecords, DatagenError> {
        let mut r = WfcdRecords {
            tag: tag.map(Into::into),
            files: BTreeMap::new(),
        };
        for name in WFCD_FILES {
            let bytes = files.get(name).ok_or_else(|| DatagenError::Parse {
                file: name.into(),
                detail: "file missing".into(),
            })?;
            let items: Vec<serde_json::Value> =
                serde_json::from_slice(bytes).map_err(|e| DatagenError::Parse {
                    file: name.into(),
                    detail: e.to_string(),
                })?;
            let mut parsed = Vec::with_capacity(items.len());
            for (i, v) in items.iter().enumerate() {
                let what = v
                    .get("uniqueName")
                    .and_then(serde_json::Value::as_str)
                    .map_or_else(|| format!("[{i}]"), |u| format!("[{i}] {u}"));
                parsed.push(crate::wiki::de::from_value::<WfcdItem>(name, &what, v)?);
            }
            count_unknown(report, &parsed);
            r.files.insert(name.into(), parsed);
        }
        Ok(r)
    }

    /// Every record of every file, in file order.
    pub fn items(&self) -> impl Iterator<Item = (&str, &WfcdItem)> {
        self.files
            .iter()
            .flat_map(|(f, v)| v.iter().map(move |i| (&**f, i)))
    }
}

/// One WFCD record (every category shares the shape; fields a category lacks are absent).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WfcdItem {
    /// `uniqueName`: the join key.
    pub unique_name: Box<str>,
    /// `name` (title-cased by WFCD).
    pub name: Box<str>,
    /// `category` (`Primary`, `Mods`, `Misc`, …).
    pub category: Option<Box<str>>,
    /// `type` (`Rifle`, `Primary Mod`, `Exalted Weapon`, `Kitgun Component`, …).
    #[serde(rename = "type")]
    pub kind: Option<Box<str>>,
    /// `description`.
    pub description: Option<Box<str>>,
    /// `imageName` (display fallback name, pipeline.md §3.2 "Images").
    pub image_name: Option<Box<str>>,
    /// `levelStats`: display lines per rank (DE colour tokens kept).
    #[serde(deserialize_with = "seq")]
    pub level_stats: Vec<WfcdLevelStats>,
    /// `productCategory`.
    pub product_category: Option<Box<str>>,
    /// `polarity` (mods).
    pub polarity: Option<Box<str>>,
    /// `polarities` (weapons, frames).
    #[serde(deserialize_with = "seq")]
    pub polarities: Vec<Box<str>>,
    /// `rarity`.
    pub rarity: Option<Box<str>>,
    /// `baseDrain`.
    pub base_drain: Option<i32>,
    /// `fusionLimit`.
    pub fusion_limit: Option<u32>,
    /// `compatName`.
    pub compat_name: Option<Box<str>>,
    /// `masteryReq`.
    pub mastery_req: Option<u32>,
    /// `isAugment`.
    pub is_augment: Option<bool>,
    /// `isExilus`.
    pub is_exilus: Option<bool>,
    /// `isPrime`.
    pub is_prime: Option<bool>,
    /// `modSet`.
    pub mod_set: Option<Box<str>>,
    /// `exalted`: uniqueNames of exalted weapons (frames).
    #[serde(deserialize_with = "seq")]
    pub exalted: Vec<Box<str>>,
    /// `exaltedSlot` (`Melee`, `Primary`, …; exalted weapons in `Misc.json`).
    pub exalted_slot: Option<Box<str>>,
    /// `abilities` (frames): `{ uniqueName, name, description, imageName }`.
    #[serde(deserialize_with = "seq")]
    pub abilities: Vec<serde_json::Value>,
    /// `tags`.
    #[serde(deserialize_with = "seq")]
    pub tags: Vec<Box<str>>,
    /// `parentUniqueNames`.
    #[serde(deserialize_with = "seq")]
    pub parent_unique_names: Vec<Box<str>>,
    /// `releaseDate`.
    pub release_date: Option<Box<str>>,
    /// `wikiaUrl`.
    pub wikia_url: Option<Box<str>>,
    /// `omegaAttenuation`.
    #[serde(deserialize_with = "opt_ext")]
    pub omega_attenuation: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

/// `levelStats[r]`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WfcdLevelStats {
    /// `stats`: display lines.
    pub stats: Vec<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WfcdLevelStats {
    const TYPE: &'static str = "wfcd:LevelStats";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

impl Wire for WfcdItem {
    const TYPE: &'static str = "wfcd:Item";
    /// Catalogue, crafting, drop and base-stat fields the pipeline takes from the Public Export or does not need.
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "accuracy",
        "armor",
        "attacks",
        "aura",
        "availableChallenges",
        "binCapacity",
        "binCount",
        "blockingAngle",
        "bpCost",
        "buffSet",
        "buildPrice",
        "buildQuantity",
        "buildTime",
        "capacityMultiplier",
        "codexSecret",
        "color",
        "comboDuration",
        "components",
        "conclave",
        "consumeOnBuild",
        "criticalChance",
        "criticalMultiplier",
        "damage",
        "damagePerShot",
        "disposition",
        "drops",
        "durability",
        "estimatedVaultDate",
        "excludeFromCodex",
        "exilusPolarity",
        "fillRate",
        "fireRate",
        "followThrough",
        "fusionPoints",
        "health",
        "heavyAttackDamage",
        "heavySlamAttack",
        "heavySlamRadialDamage",
        "heavySlamRadius",
        "introduced",
        "isUtility",
        "itemCount",
        "magazineSize",
        "marketCost",
        "masterable",
        "maxLevelCap",
        "modSetValues",
        "multishot",
        "noise",
        "numUpgradesInSet",
        "parents",
        "passiveDescription",
        "power",
        "probability",
        "procChance",
        "range",
        "reloadTime",
        "repairRate",
        "required",
        "rewardName",
        "sentinel",
        "sex",
        "shield",
        "showInInventory",
        "skipBuildTimePrice",
        "slamAttack",
        "slamRadialDamage",
        "slamRadius",
        "slideAttack",
        "slot",
        "specialities",
        "sprint",
        "sprintSpeed",
        "stamina",
        "stancePolarity",
        "standing",
        "stats",
        "tier",
        "totalDamage",
        "tradable",
        "transmutable",
        "trigger",
        "upgradeEntries",
        "vaultDate",
        "vaulted",
        "wikiAvailable",
        "wikiaThumbnail",
        "windUp",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        count_unknown(report, &self.level_stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{code_spans, pipeline_md, table_cell};

    #[test]
    fn files_are_those_of_pipeline_md_section_11() {
        let md = pipeline_md();
        let cell = table_cell(&md, "WFCD");
        let (now, _later) = cell
            .split_once("; later")
            .expect("`; later` in the §11 WFCD row");
        assert_eq!(code_spans(now), WFCD_FILES);
        // §3.2 lists the same files by category name (the Markdown wraps lines: compare with whitespace collapsed).
        let flat = md.split_whitespace().collect::<Vec<_>>().join(" ");
        let listed = WFCD_FILES.map(|f| f.trim_end_matches(".json")).join(", ");
        assert!(flat.contains(&format!("({listed})")), "{listed}");
        assert!(flat.contains(&format!("{WFCD_RAW_BASE}<tag>/data/json/<Category>.json")));
        assert!(flat.contains(&format!("GET {WFCD_REGISTRY_URL}")));
        assert!(WFCD_DIST_TAGS_URL.starts_with("https://registry.npmjs.org/"));
        assert_eq!(tag_of_version("1.1276.51"), "v1.1276.51");
    }

    /// The fixture files of `tests/fixtures/upstream/wfcd/` parse (colour tokens kept, empty file allowed).
    #[test]
    fn fixture_files_parse() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/upstream/wfcd");
        let files: BTreeMap<Box<str>, Vec<u8>> = WFCD_FILES
            .iter()
            .map(|f| (Box::from(*f), std::fs::read(dir.join(f)).unwrap()))
            .collect();
        let mut report = Report::default();
        let r = WfcdRecords::parse(Some("v1.0.0"), &files, &mut report).unwrap();
        assert_eq!(r.items().count(), 9);
        let mods = &r.files["Mods.json"][0];
        assert_eq!(mods.level_stats[1].stats[0].as_ref(), "+165% Damage");
        let arcane = &r.files["Arcanes.json"][0];
        assert!(arcane.level_stats[0].stats[0].contains("<DT_FIRE_COLOR>"));
        assert_eq!(
            r.files["Misc.json"][0].exalted_slot.as_deref(),
            Some("Melee")
        );
        assert!(
            report.unknown_fields.is_empty(),
            "{:?}",
            report.unknown_fields
        );
        let mut bad = files.clone();
        bad.insert("Mods.json".into(), b"{".to_vec());
        assert!(
            matches!(WfcdRecords::parse(None, &bad, &mut report), Err(DatagenError::Parse { file, .. }) if &*file == "Mods.json")
        );
    }
}
