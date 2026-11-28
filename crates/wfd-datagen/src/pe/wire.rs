//! Wire structs of the Public Export manifests (`DS:pe` §1.2 …). Numbers are float32 printed as-is upstream
//! (`0.050000001`) and are rounded to 6 significant digits on import (pipeline.md §4.2, [`round6`](crate::wiki::de::round6)).

use crate::Report;
use crate::wiki::de::{Rest, Wire, pe_f64, pe_opt_f64, pe_vec_f64};
use serde::Deserialize;

/// One record of `ExportWeapons` (or `ExportRailjackWeapons`). One attack per weapon; melee totals only.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeWeapon {
    /// `uniqueName`: the join key.
    pub unique_name: Box<str>,
    /// `name` (not unique; archwing guns carry a `<ARCHWING> ` token).
    pub name: Box<str>,
    /// `damagePerShot`: 20 values in DE's order (impact, puncture, slash, heat, cold, electricity, toxin, blast,
    /// radiation, gas, magnetic, viral, corrosive, void, tau, cinematic, shieldDrain, healthDrain, energyDrain, true).
    #[serde(deserialize_with = "pe_vec_f64")]
    pub damage_per_shot: Vec<f64>,
    /// `totalDamage`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub total_damage: Option<f64>,
    /// `criticalChance`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub critical_chance: Option<f64>,
    /// `criticalMultiplier`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub critical_multiplier: Option<f64>,
    /// `procChance` (per pellet).
    #[serde(deserialize_with = "pe_opt_f64")]
    pub proc_chance: Option<f64>,
    /// `fireRate` (burst weapons: the in-burst rate).
    #[serde(deserialize_with = "pe_opt_f64")]
    pub fire_rate: Option<f64>,
    /// `multishot`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub multishot: Option<f64>,
    /// `magazineSize`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub magazine_size: Option<f64>,
    /// `reloadTime`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub reload_time: Option<f64>,
    /// `trigger` (`AUTO`, `SEMI`, `CHARGE`, `HELD`, `BURST`, `ACTIVE`, `DUPLEX`, …).
    pub trigger: Option<Box<str>>,
    /// `masteryReq`.
    pub mastery_req: Option<u32>,
    /// `productCategory` (`Pistols`, `LongGuns`, `Melee`, `SpaceGuns`, …).
    pub product_category: Option<Box<str>>,
    /// `slot` (0 secondary, 1 primary, 5 melee, 7 archgun, 14 railjack).
    pub slot: Option<u32>,
    /// `omegaAttenuation`: riven disposition.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub omega_attenuation: Option<f64>,
    /// `maxLevelCap` (40 for Kuva, Tenet, Coda …).
    pub max_level_cap: Option<u32>,
    /// `sentinel`.
    pub sentinel: Option<bool>,
    /// `excludeFromCodex` (PvP variants, internal items).
    pub exclude_from_codex: Option<bool>,
    /// Melee: `heavyAttackDamage`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub heavy_attack_damage: Option<f64>,
    /// Melee: `slamAttack`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub slam_attack: Option<f64>,
    /// Melee: `slamRadialDamage`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub slam_radial_damage: Option<f64>,
    /// Melee: `slamRadius`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub slam_radius: Option<f64>,
    /// Melee: `slideAttack`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub slide_attack: Option<f64>,
    /// Melee: `heavySlamAttack`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub heavy_slam_attack: Option<f64>,
    /// Melee: `heavySlamRadialDamage`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub heavy_slam_radial_damage: Option<f64>,
    /// Melee: `heavySlamRadius`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub heavy_slam_radius: Option<f64>,
    /// Melee: `windUp`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub wind_up: Option<f64>,
    /// Melee: `comboDuration`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub combo_duration: Option<f64>,
    /// Melee: `followThrough`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub follow_through: Option<f64>,
    /// Melee: `range`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub range: Option<f64>,
    /// Melee: `blockingAngle`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub blocking_angle: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeWeapon {
    const TYPE: &'static str = "pe:Weapon";
    const KNOWN_UNUSED: &'static [&'static str] =
        &["accuracy", "codexSecret", "description", "noise"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// `levelStats[r]`: the display lines of one rank.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct PeLevelStats {
    /// `stats`: display lines (with `<DT_…>` tokens).
    pub stats: Vec<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeLevelStats {
    const TYPE: &'static str = "pe:LevelStats";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One record of `ExportUpgrades` (mods, incl. rivens with `upgradeEntries`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeUpgrade {
    /// `uniqueName`.
    pub unique_name: Box<str>,
    /// `name`.
    pub name: Box<str>,
    /// `polarity` (`AP_ATTACK`, …).
    pub polarity: Option<Box<str>>,
    /// `rarity` (`COMMON`, …).
    pub rarity: Option<Box<str>>,
    /// `baseDrain`.
    pub base_drain: Option<i32>,
    /// `fusionLimit`: max rank.
    pub fusion_limit: Option<u32>,
    /// `compatName` (coarse compatibility class).
    pub compat_name: Option<Box<str>>,
    /// `type`.
    #[serde(rename = "type")]
    pub kind: Option<Box<str>>,
    /// `subtype`.
    pub subtype: Option<Box<str>>,
    /// `description` (some mods; a list of lines upstream).
    #[serde(deserialize_with = "crate::wiki::de::one_or_seq")]
    pub description: Vec<Box<str>>,
    /// `levelStats`: display text per rank.
    pub level_stats: Vec<PeLevelStats>,
    /// `modSet`: the set's uniqueName.
    pub mod_set: Option<Box<str>>,
    /// `modSetValues`.
    #[serde(deserialize_with = "pe_vec_f64")]
    pub mod_set_values: Vec<f64>,
    /// `isUtility` (exilus).
    pub is_utility: Option<bool>,
    /// `upgradeEntries`: riven stat base values per class (`DS:pe` §1.4).
    pub upgrade_entries: Vec<PeUpgradeEntry>,
    /// `excludeFromCodex`.
    pub exclude_from_codex: Option<bool>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeUpgrade {
    const TYPE: &'static str = "pe:Upgrade";
    const KNOWN_UNUSED: &'static [&'static str] = &["availableChallenges", "codexSecret"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        crate::wiki::de::count_unknown(report, &self.level_stats);
        crate::wiki::de::count_unknown(report, &self.upgrade_entries);
    }
}

/// One riven stat of `upgradeEntries`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeUpgradeEntry {
    /// `tag` (`WeaponCritChanceMod`).
    pub tag: Box<str>,
    /// `prefixTag`.
    pub prefix_tag: Option<Box<str>>,
    /// `suffixTag`.
    pub suffix_tag: Option<Box<str>>,
    /// `upgradeValues`.
    pub upgrade_values: Vec<PeUpgradeValue>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeUpgradeEntry {
    const TYPE: &'static str = "pe:UpgradeEntry";
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        crate::wiki::de::count_unknown(report, &self.upgrade_values);
    }
}

/// One value of an upgrade entry.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeUpgradeValue {
    /// `value` (base value per point).
    #[serde(deserialize_with = "pe_f64")]
    pub value: f64,
    /// `locTag` (display template).
    pub loc_tag: Option<Box<str>>,
    /// `reverseValueSymbol`: the display shows the value with the opposite sign (2 values upstream, both
    /// `WeaponMeleeComboPointsOnHitMod` at `-0.01165`, whose riven sign 04 derives from the stat itself).
    pub reverse_value_symbol: Option<bool>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeUpgradeValue {
    const TYPE: &'static str = "pe:UpgradeValue";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One record of `ExportModSet`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeModSet {
    /// `uniqueName`.
    pub unique_name: Box<str>,
    /// `numUpgradesInSet`.
    pub num_upgrades_in_set: Option<u32>,
    /// `stats`: the bonus text per number of equipped pieces.
    pub stats: Vec<Box<str>>,
    /// `buffSet`.
    pub buff_set: Option<bool>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeModSet {
    const TYPE: &'static str = "pe:ModSet";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// An arcane of `ExportRelicArcane` (the records without `relicRewards`; relics are skipped).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeArcane {
    /// `uniqueName`.
    pub unique_name: Box<str>,
    /// `name`.
    pub name: Box<str>,
    /// `rarity`.
    pub rarity: Option<Box<str>>,
    /// `levelStats`: display text per rank.
    pub level_stats: Vec<PeLevelStats>,
    /// `excludeFromCodex`.
    pub exclude_from_codex: Option<bool>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeArcane {
    const TYPE: &'static str = "pe:Arcane";
    const KNOWN_UNUSED: &'static [&'static str] = &["codexSecret", "description"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        crate::wiki::de::count_unknown(report, &self.level_stats);
    }
}

/// One record of `ExportWarframes` (warframes, archwings, necramechs).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeWarframe {
    /// `uniqueName`.
    pub unique_name: Box<str>,
    /// `name`.
    pub name: Box<str>,
    /// `parentName`.
    pub parent_name: Option<Box<str>>,
    /// `productCategory` (`Suits`, `SpaceSuits`, `MechSuits`).
    pub product_category: Option<Box<str>>,
    /// `abilities`, in ability order.
    pub abilities: Vec<PeAbility>,
    /// `exalted`: uniqueNames of the frame's exalted weapons.
    pub exalted: Vec<Box<str>>,
    /// `health`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub health: Option<f64>,
    /// `shield`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub shield: Option<f64>,
    /// `armor`.
    #[serde(deserialize_with = "pe_opt_f64")]
    pub armor: Option<f64>,
    /// `power` (energy).
    #[serde(deserialize_with = "pe_opt_f64")]
    pub power: Option<f64>,
    /// `masteryReq`.
    pub mastery_req: Option<u32>,
    /// `passiveDescription`.
    pub passive_description: Option<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeWarframe {
    const TYPE: &'static str = "pe:Warframe";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "codexSecret",
        "description",
        "excludeFromCodex",
        "longDescription",
        "sprintSpeed",
        "stamina",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        crate::wiki::de::count_unknown(report, &self.abilities);
    }
}

/// An ability of a frame, or a Helminth ability of `ExportAbilities`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeAbility {
    /// `abilityUniqueName`.
    pub ability_unique_name: Box<str>,
    /// `abilityName`.
    pub ability_name: Box<str>,
    /// `description`.
    pub description: Option<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeAbility {
    const TYPE: &'static str = "pe:Ability";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One record of `ExportSentinels`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeSentinel {
    /// `uniqueName`.
    pub unique_name: Box<str>,
    /// `name`.
    pub name: Box<str>,
    /// `productCategory`.
    pub product_category: Option<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeSentinel {
    const TYPE: &'static str = "pe:Sentinel";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "armor",
        "codexSecret",
        "description",
        "excludeFromCodex",
        "health",
        "power",
        "shield",
        "stamina",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One record of `ExportManifest.json`'s `Manifest`: the image path of an item (pipeline.md §3.2 "Images").
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeTexture {
    /// `uniqueName`.
    pub unique_name: Box<str>,
    /// `textureLocation` (`/Lotus/Interface/Icons/…png!00_…`).
    pub texture_location: Box<str>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for PeTexture {
    const TYPE: &'static str = "pe:Texture";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}
