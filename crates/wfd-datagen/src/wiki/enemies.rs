//! `Module:Enemies/data/<faction>` (`DS:wiki` §6): one record per enemy, `{ General = {…}, Stats = {…} }`.

use super::de::{Rest, Wire, opt_ext, seq};
use crate::Report;
use serde::Deserialize;

/// One enemy record.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiEnemy {
    /// `General`: identity and faction.
    #[serde(rename = "General")]
    pub general: EnemyGeneral,
    /// `Stats`: base-level pools, defences, body parts (`Grineer Queens` has `Stats = {}`).
    #[serde(rename = "Stats")]
    pub stats: EnemyStats,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiEnemy {
    const TYPE: &'static str = "wiki:Enemy";
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        super::de::count_unknown(report, [&self.general]);
        super::de::count_unknown(report, [&self.stats]);
    }
}

/// `General` of an enemy record.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct EnemyGeneral {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `InternalName` (uniqueName).
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Faction` (22 values incl. sub-factions such as `Kuva Grineer`, `Corpus Amalgam`).
    #[serde(rename = "Faction")]
    pub faction: Option<Box<str>>,
    /// `FactionDamageOverride`: the damage table that applies instead of the faction's.
    #[serde(rename = "FactionDamageOverride")]
    pub faction_damage_override: Option<Box<str>>,
    /// `Type` (`Heavy Ranged`, …).
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Description`.
    #[serde(rename = "Description")]
    pub description: Option<Box<str>>,
    /// `Image`.
    #[serde(rename = "Image")]
    pub image: Option<Box<str>>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `Introduced`.
    #[serde(rename = "Introduced")]
    pub introduced: Option<Box<str>>,
    /// `Weapons` (names).
    #[serde(rename = "Weapons", deserialize_with = "seq")]
    pub weapons: Vec<Box<str>>,
    /// `EximusDefault`.
    #[serde(rename = "EximusDefault")]
    pub eximus_default: Option<bool>,
    /// `EmpoweredDefault`.
    #[serde(rename = "EmpoweredDefault")]
    pub empowered_default: Option<bool>,
    /// `SteelPathDefault`.
    #[serde(rename = "SteelPathDefault")]
    pub steel_path_default: Option<bool>,
    /// `ExcludedFromSimulacrum` (also the variant `ExcludeFromSimulacrum`, `DS:wiki` §11).
    #[serde(rename = "ExcludedFromSimulacrum", alias = "ExcludeFromSimulacrum")]
    pub excluded_from_simulacrum: Option<bool>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for EnemyGeneral {
    const TYPE: &'static str = "wiki:EnemyGeneral";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "1",
        "Abilities",
        "Actor",
        "CodexSecret",
        "Missions",
        "Planets",
        "Scans",
        "TileSets",
        "Tilesets",
        "Tileset",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// `Stats` of an enemy record: values at `BaseLevel`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct EnemyStats {
    /// `Health`.
    #[serde(rename = "Health", deserialize_with = "opt_ext")]
    pub health: Option<f64>,
    /// `Shield`.
    #[serde(rename = "Shield", deserialize_with = "opt_ext")]
    pub shield: Option<f64>,
    /// `Armor`.
    #[serde(rename = "Armor", deserialize_with = "opt_ext")]
    pub armor: Option<f64>,
    /// `Overguard` (12 enemies; meaning open, `DS:wiki` open question).
    #[serde(rename = "Overguard", deserialize_with = "opt_ext")]
    pub overguard: Option<f64>,
    /// `BaseLevel`.
    #[serde(rename = "BaseLevel", deserialize_with = "opt_ext")]
    pub base_level: Option<f64>,
    /// `SpawnLevel` (a number or a text such as a range).
    #[serde(rename = "SpawnLevel")]
    pub spawn_level: Option<serde_json::Value>,
    /// `EximusHealth`.
    #[serde(rename = "EximusHealth", deserialize_with = "opt_ext")]
    pub eximus_health: Option<f64>,
    /// `EximusShield` (also the typo `EximusSHield`).
    #[serde(
        rename = "EximusShield",
        alias = "EximusSHield",
        deserialize_with = "opt_ext"
    )]
    pub eximus_shield: Option<f64>,
    /// `EximusArmor`.
    #[serde(rename = "EximusArmor", deserialize_with = "opt_ext")]
    pub eximus_armor: Option<f64>,
    /// `EximusOverguard`.
    #[serde(rename = "EximusOverguard", deserialize_with = "opt_ext")]
    pub eximus_overguard: Option<f64>,
    /// `SteelPathHealthBonus`.
    #[serde(rename = "SteelPathHealthBonus", deserialize_with = "opt_ext")]
    pub steel_path_health_bonus: Option<f64>,
    /// `SteelPathShieldBonus`.
    #[serde(rename = "SteelPathShieldBonus", deserialize_with = "opt_ext")]
    pub steel_path_shield_bonus: Option<f64>,
    /// `ArchimedeaHealthBonus`.
    #[serde(rename = "ArchimedeaHealthBonus", deserialize_with = "opt_ext")]
    pub archimedea_health_bonus: Option<f64>,
    /// `FactionScaling`.
    #[serde(rename = "FactionScaling")]
    pub faction_scaling: Option<Box<str>>,
    /// `Multis`: body-part multipliers as prose (`"Head: 3.0x"`).
    #[serde(rename = "Multis", deserialize_with = "seq")]
    pub multis: Vec<Box<str>>,
    /// `ProcResists`: immune procs.
    #[serde(rename = "ProcResists", deserialize_with = "seq")]
    pub proc_resists: Vec<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for EnemyStats {
    const TYPE: &'static str = "wiki:EnemyStats";
    const KNOWN_UNUSED: &'static [&'static str] = &["Affinity", "Attacks", "EximusAffinity"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typo_and_empty_stats() {
        let e: WikiEnemy = serde_json::from_value(json!({
            "General": { "Name": "X", "Faction": "Grineer", "ExcludeFromSimulacrum": true },
            "Stats": { "EximusSHield": 50, "Multis": {}, "Health": 300 }
        }))
        .unwrap();
        assert_eq!(e.stats.eximus_shield, Some(50.0));
        assert_eq!(e.general.excluded_from_simulacrum, Some(true));
        assert!(e.stats.multis.is_empty());
        let q: WikiEnemy =
            serde_json::from_value(json!({ "General": { "Name": "Q" }, "Stats": {} })).unwrap();
        assert_eq!(q.stats, EnemyStats::default());
    }
}
