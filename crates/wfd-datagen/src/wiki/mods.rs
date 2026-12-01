//! `Module:Mods/data` (`Mods`, `Sets`, `DefaultUpgrades`; `DS:wiki` §4) and `Module:Arcane/data` (`Arcanes`, §5):
//! identity, polarity, drain, compatibility, exclusion and the max-rank prose. Effect values are not here (§6).

use super::de::{Rest, Wire, seq};
use serde::Deserialize;

/// One mod of `Mods/data.Mods`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiMod {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Box<str>,
    /// `InternalName` (uniqueName; absent on 15).
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Type`: the compatibility class, or a weapon/warframe name for augments (262 values).
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Class` (`Galvanized`, `Amalgam`, `Riven`, …).
    #[serde(rename = "Class")]
    pub class: Option<Box<str>>,
    /// `Polarity`.
    #[serde(rename = "Polarity")]
    pub polarity: Option<Box<str>>,
    /// `Rarity`.
    #[serde(rename = "Rarity")]
    pub rarity: Option<Box<str>>,
    /// `BaseDrain`.
    #[serde(rename = "BaseDrain")]
    pub base_drain: Option<i32>,
    /// `MaxRank`.
    #[serde(rename = "MaxRank")]
    pub max_rank: Option<u32>,
    /// `Description`: the max-rank effect as prose (`\r\n` line breaks, `<DT_*_COLOR>` tokens).
    #[serde(rename = "Description")]
    pub description: Option<Box<str>>,
    /// `Incompatible`: names of mutually exclusive mods.
    #[serde(rename = "Incompatible", deserialize_with = "seq")]
    pub incompatible: Vec<Box<str>>,
    /// `IncompatibilityTags`.
    #[serde(rename = "IncompatibilityTags", deserialize_with = "seq")]
    pub incompatibility_tags: Vec<Box<str>>,
    /// `CompatibilityTags`.
    #[serde(rename = "CompatibilityTags", deserialize_with = "seq")]
    pub compatibility_tags: Vec<Box<str>>,
    /// `UpgradeTypes`: the internal upgrade enum per effect line.
    #[serde(rename = "UpgradeTypes", deserialize_with = "seq")]
    pub upgrade_types: Vec<Box<str>>,
    /// `Set`: the set this mod belongs to.
    #[serde(rename = "Set")]
    pub set: Option<Box<str>>,
    /// `IsExilus`.
    #[serde(rename = "IsExilus")]
    pub is_exilus: bool,
    /// `IsFlawed`.
    #[serde(rename = "IsFlawed")]
    pub is_flawed: bool,
    /// `IsAbilityAugment`.
    #[serde(rename = "IsAbilityAugment")]
    pub is_ability_augment: bool,
    /// `IsWeaponAugment`.
    #[serde(rename = "IsWeaponAugment")]
    pub is_weapon_augment: bool,
    /// `NotUpgradable`.
    #[serde(rename = "NotUpgradable")]
    pub not_upgradable: bool,
    /// `Image`.
    #[serde(rename = "Image")]
    pub image: Option<Box<str>>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `Introduced`.
    #[serde(rename = "Introduced")]
    pub introduced: Option<Box<str>>,
    /// `_IgnoreEntry`.
    #[serde(rename = "_IgnoreEntry")]
    pub ignore_entry: bool,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiMod {
    const TYPE: &'static str = "wiki:Mod";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "CodexSecret",
        "Conclave",
        "Icon",
        "Tradable",
        "Transmutable",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One set of `Mods/data.Sets` (the set bonus as prose). Every set carries `_IgnoreEntry = true` upstream; the flag
/// is kept and the entry is not skipped (it would drop every set; CONTRACTS.md T05).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiModSet {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Box<str>,
    /// `InternalName` (the `ExportModSet` uniqueName).
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Type`.
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Description`: the set bonus as prose.
    #[serde(rename = "Description")]
    pub description: Option<Box<str>>,
    /// `NumUpgradesInSet`.
    #[serde(rename = "NumUpgradesInSet")]
    pub num_upgrades_in_set: Option<u32>,
    /// `UpgradeTypes`.
    #[serde(rename = "UpgradeTypes", deserialize_with = "seq")]
    pub upgrade_types: Vec<Box<str>>,
    /// `IncompatibilityTags`.
    #[serde(rename = "IncompatibilityTags", deserialize_with = "seq")]
    pub incompatibility_tags: Vec<Box<str>>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `_IgnoreEntry`.
    #[serde(rename = "_IgnoreEntry")]
    pub ignore_entry: bool,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiModSet {
    const TYPE: &'static str = "wiki:ModSet";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One innate weapon upgrade of `Mods/data.DefaultUpgrades` (the `DefaultUpgrades` paths of weapons resolve here).
/// Every entry carries `_IgnoreEntry = true` upstream; kept like [`WikiModSet`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiDefaultUpgrade {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Box<str>,
    /// `InternalName`.
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Type`.
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Description` (empty on the Incarnon evolution ids).
    #[serde(rename = "Description")]
    pub description: Option<Box<str>>,
    /// `IsDefaultUpgrade`.
    #[serde(rename = "IsDefaultUpgrade")]
    pub is_default_upgrade: Option<bool>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `_IgnoreEntry`.
    #[serde(rename = "_IgnoreEntry")]
    pub ignore_entry: bool,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiDefaultUpgrade {
    const TYPE: &'static str = "wiki:DefaultUpgrade";
    const KNOWN_UNUSED: &'static [&'static str] = &["CodexSecret"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One arcane of `Arcane/data.Arcanes`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiArcane {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Box<str>,
    /// `InternalName`.
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Type` (`Warframe`, `Primary`, `Operator`, …).
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Description`: the max-rank effect as prose.
    #[serde(rename = "Description")]
    pub description: Option<Box<str>>,
    /// `MaxRank`.
    #[serde(rename = "MaxRank")]
    pub max_rank: Option<u32>,
    /// `Rarity`.
    #[serde(rename = "Rarity")]
    pub rarity: Option<Box<str>>,
    /// `UpgradeTypes` (sometimes misleading, `DS:wiki` §5).
    #[serde(rename = "UpgradeTypes", deserialize_with = "seq")]
    pub upgrade_types: Vec<Box<str>>,
    /// `IncompatibilityTags`.
    #[serde(rename = "IncompatibilityTags", deserialize_with = "seq")]
    pub incompatibility_tags: Vec<Box<str>>,
    /// `CompatibilityTags`.
    #[serde(rename = "CompatibilityTags", deserialize_with = "seq")]
    pub compatibility_tags: Vec<Box<str>>,
    /// `IsRefreshable`.
    #[serde(rename = "IsRefreshable")]
    pub is_refreshable: Option<bool>,
    /// `Image`.
    #[serde(rename = "Image")]
    pub image: Option<Box<str>>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `Introduced`.
    #[serde(rename = "Introduced")]
    pub introduced: Option<Box<str>>,
    /// `_IgnoreEntry`.
    #[serde(rename = "_IgnoreEntry")]
    pub ignore_entry: bool,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiArcane {
    const TYPE: &'static str = "wiki:Arcane";
    const KNOWN_UNUSED: &'static [&'static str] = &["CodexSecret", "Dissolution", "Icon"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}
