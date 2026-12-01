//! `Module:Weapons/data/<slot>` and `Module:Modular/data/kitgun` (`DS:wiki` §3): weapon records and their attacks.

use super::de::{Rest, Wire, ext, opt_ext, seq};
use crate::Report;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

/// One weapon of `Module:Weapons/data/<slot>` (or a pre-expanded kitgun of `Module:Modular/data/kitgun`). Every
/// field upstream may omit is optional; lists may arrive as empty tables (`DS:wiki` §3 "Weapon-level fields").
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiWeapon {
    /// `Name` (the display name, also the module key).
    #[serde(rename = "Name")]
    pub name: Box<str>,
    /// `InternalName`: the uniqueName, the join key to the Public Export and WFCD (`DS:wiki` §3; absent on 9 of 754).
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Slot` (`Primary`, `Secondary`, `Melee`, `Archgun`, …).
    #[serde(rename = "Slot")]
    pub slot: Option<Box<str>>,
    /// `Class` (`Rifle`, `Shotgun`, `Nikana`, …).
    #[serde(rename = "Class")]
    pub class: Option<Box<str>>,
    /// `Family` (variants share one).
    #[serde(rename = "Family")]
    pub family: Option<Box<str>>,
    /// `Trigger`: free text (`Auto`, `Semi-Auto`, `Burst / Semi`, …; 33 strings, `DS:wiki` §3).
    #[serde(rename = "Trigger")]
    pub trigger: Option<Box<str>>,
    /// `Traits` (`Prime`, `Kuva Lich`, `Tenet`, `Incarnon`, …).
    #[serde(rename = "Traits", deserialize_with = "seq")]
    pub traits: Vec<Box<str>>,
    /// `Polarities` (absent = none listed; `DS:wiki` open question).
    #[serde(rename = "Polarities", deserialize_with = "seq")]
    pub polarities: Vec<Box<str>>,
    /// `ExilusPolarity`.
    #[serde(rename = "ExilusPolarity")]
    pub exilus_polarity: Option<Box<str>>,
    /// `StancePolarity` (melee).
    #[serde(rename = "StancePolarity")]
    pub stance_polarity: Option<Box<str>>,
    /// `CompatibilityTags` (`PROJECTILE`, `AOE`, …).
    #[serde(rename = "CompatibilityTags", deserialize_with = "seq")]
    pub compatibility_tags: Vec<Box<str>>,
    /// `DefaultUpgrades`: innate upgrade paths (resolved in `Mods/data.DefaultUpgrades`).
    #[serde(rename = "DefaultUpgrades", deserialize_with = "seq")]
    pub default_upgrades: Vec<Box<str>>,
    /// `Mastery`.
    #[serde(rename = "Mastery")]
    pub mastery: Option<u32>,
    /// `MaxRank` (30 or 40).
    #[serde(rename = "MaxRank")]
    pub max_rank: Option<u32>,
    /// `Disposition` (1.2 since Hotfix 44.1.3; `DS:wiki` §3).
    #[serde(rename = "Disposition", deserialize_with = "opt_ext")]
    pub disposition: Option<f64>,
    /// `Magazine`.
    #[serde(rename = "Magazine", deserialize_with = "opt_ext")]
    pub magazine: Option<f64>,
    /// `Reload` (s).
    #[serde(rename = "Reload", deserialize_with = "opt_ext")]
    pub reload: Option<f64>,
    /// `AmmoMax` (`math.huge` on companion and some misc weapons).
    #[serde(rename = "AmmoMax", deserialize_with = "opt_ext")]
    pub ammo_max: Option<f64>,
    /// `AmmoType`.
    #[serde(rename = "AmmoType")]
    pub ammo_type: Option<Box<str>>,
    /// `ReloadStyle` (battery / regenerating magazines).
    #[serde(rename = "ReloadStyle")]
    pub reload_style: Option<Box<str>>,
    /// `ReloadDelay` (s).
    #[serde(rename = "ReloadDelay", deserialize_with = "opt_ext")]
    pub reload_delay: Option<f64>,
    /// `ReloadDelayEmpty` (s).
    #[serde(rename = "ReloadDelayEmpty", deserialize_with = "opt_ext")]
    pub reload_delay_empty: Option<f64>,
    /// `ReloadRate` (rounds/s).
    #[serde(rename = "ReloadRate", deserialize_with = "opt_ext")]
    pub reload_rate: Option<f64>,
    /// `Spool`: shots to full spool.
    #[serde(rename = "Spool", deserialize_with = "opt_ext")]
    pub spool: Option<f64>,
    /// `SniperComboMin`.
    #[serde(rename = "SniperComboMin", deserialize_with = "opt_ext")]
    pub sniper_combo_min: Option<f64>,
    /// `SniperComboReset` (s).
    #[serde(rename = "SniperComboReset", deserialize_with = "opt_ext")]
    pub sniper_combo_reset: Option<f64>,
    /// `Zoom`: zoom levels as prose (`2x Zoom (-50% Recoil, …)`).
    #[serde(rename = "Zoom", deserialize_with = "seq")]
    pub zoom: Vec<Box<str>>,
    /// `IsLichWeapon`.
    #[serde(rename = "IsLichWeapon")]
    pub is_lich_weapon: bool,
    /// `IncarnonImage` (marks an Incarnon-capable weapon).
    #[serde(rename = "IncarnonImage")]
    pub incarnon_image: Option<Box<str>>,
    /// `IncarnonChargeGain`.
    #[serde(rename = "IncarnonChargeGain", deserialize_with = "opt_ext")]
    pub incarnon_charge_gain: Option<f64>,
    /// `IncarnonDuration` (s; melee).
    #[serde(rename = "IncarnonDuration", deserialize_with = "opt_ext")]
    pub incarnon_duration: Option<f64>,
    /// `_TooltipAttackDisplay`: the attack the wiki shows by default (1-based index).
    #[serde(rename = "_TooltipAttackDisplay")]
    pub tooltip_attack_display: Option<u32>,
    /// `_RetiredDisposition` (pre-H44.1.3 value).
    #[serde(rename = "_RetiredDisposition", deserialize_with = "opt_ext")]
    pub retired_disposition: Option<f64>,
    /// `UniqueTrait` (`{ Name, Description }`).
    #[serde(rename = "UniqueTrait")]
    pub unique_trait: Option<serde_json::Value>,
    /// `SyndicateEffect`.
    #[serde(rename = "SyndicateEffect")]
    pub syndicate_effect: Option<Box<str>>,
    /// Melee: `HeavyAttack` (one total, no type split; `DS:wiki` §3).
    #[serde(rename = "HeavyAttack", deserialize_with = "opt_ext")]
    pub heavy_attack: Option<f64>,
    /// Melee: `HeavyRadialDmg`.
    #[serde(rename = "HeavyRadialDmg", deserialize_with = "opt_ext")]
    pub heavy_radial_dmg: Option<f64>,
    /// Melee: `HeavySlamAttack`.
    #[serde(rename = "HeavySlamAttack", deserialize_with = "opt_ext")]
    pub heavy_slam_attack: Option<f64>,
    /// Melee: `HeavySlamRadius` (m).
    #[serde(rename = "HeavySlamRadius", deserialize_with = "opt_ext")]
    pub heavy_slam_radius: Option<f64>,
    /// Melee: `HeavySlamElement`.
    #[serde(rename = "HeavySlamElement")]
    pub heavy_slam_element: Option<Box<str>>,
    /// Melee: `HeavySlamForcedProcs`.
    #[serde(rename = "HeavySlamForcedProcs", deserialize_with = "seq")]
    pub heavy_slam_forced_procs: Vec<Box<str>>,
    /// Melee: `SlamAttack`.
    #[serde(rename = "SlamAttack", deserialize_with = "opt_ext")]
    pub slam_attack: Option<f64>,
    /// Melee: `SlamRadius` (m).
    #[serde(rename = "SlamRadius", deserialize_with = "opt_ext")]
    pub slam_radius: Option<f64>,
    /// Melee: `SlamElement`.
    #[serde(rename = "SlamElement")]
    pub slam_element: Option<Box<str>>,
    /// Melee: `SlamForcedProcs`.
    #[serde(rename = "SlamForcedProcs", deserialize_with = "seq")]
    pub slam_forced_procs: Vec<Box<str>>,
    /// Melee: `SlideAttack`.
    #[serde(rename = "SlideAttack", deserialize_with = "opt_ext")]
    pub slide_attack: Option<f64>,
    /// Melee: `SlideElement`.
    #[serde(rename = "SlideElement")]
    pub slide_element: Option<Box<str>>,
    /// Melee: `WindUp` (s).
    #[serde(rename = "WindUp", deserialize_with = "opt_ext")]
    pub wind_up: Option<f64>,
    /// Melee: `FollowThrough`.
    #[serde(rename = "FollowThrough", deserialize_with = "opt_ext")]
    pub follow_through: Option<f64>,
    /// Melee: `MeleeRange` (m).
    #[serde(rename = "MeleeRange", deserialize_with = "opt_ext")]
    pub melee_range: Option<f64>,
    /// Melee: `SweepRadius` (m).
    #[serde(rename = "SweepRadius", deserialize_with = "opt_ext")]
    pub sweep_radius: Option<f64>,
    /// Melee: `BlockAngle` (°).
    #[serde(rename = "BlockAngle", deserialize_with = "opt_ext")]
    pub block_angle: Option<f64>,
    /// Melee: `ComboDur` (s).
    #[serde(rename = "ComboDur", deserialize_with = "opt_ext")]
    pub combo_dur: Option<f64>,
    /// `Range` on the weapon (7 exalted/misc weapons).
    #[serde(rename = "Range", deserialize_with = "opt_ext")]
    pub range: Option<f64>,
    /// `Image`.
    #[serde(rename = "Image")]
    pub image: Option<Box<str>>,
    /// `Link` (the wiki page).
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `Introduced` (update number as text).
    #[serde(rename = "Introduced")]
    pub introduced: Option<Box<str>>,
    /// `Attacks`, in module order (`AttackIndex` is 1-based when present).
    #[serde(rename = "Attacks", deserialize_with = "seq")]
    pub attacks: Vec<WikiAttack>,
    /// `_IgnoreEntry`.
    #[serde(rename = "_IgnoreEntry")]
    pub ignore_entry: bool,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiWeapon {
    const TYPE: &'static str = "wiki:Weapon";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "Accuracy",
        "AmmoPickup",
        "CodexSecret",
        "Conclave",
        "GripType",
        "SellPrice",
        "Tradable",
        "Users",
        "_IgnoreInMasteryCount",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        super::de::count_unknown(report, &self.attacks);
        for a in &self.attacks {
            if let Some(f) = &a.falloff {
                super::de::count_unknown(report, [f]);
            }
        }
    }
}

/// One attack of a weapon (`DS:wiki` §3 "Attack-level fields"). `Damage` is per pellet; `CritChance` and
/// `StatusChance` are fractions; `FireRate` is attacks/s (`math.huge` on Lanka's charged attacks).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiAttack {
    /// `AttackName`.
    #[serde(rename = "AttackName")]
    pub attack_name: Box<str>,
    /// `AttackIndex` (1-based).
    #[serde(rename = "AttackIndex")]
    pub attack_index: Option<u32>,
    /// `AttackParentIndex`: the attack this one belongs to (an explosion's impact; used inconsistently, `DS:wiki` §11).
    #[serde(rename = "AttackParentIndex")]
    pub attack_parent_index: Option<u32>,
    /// `Damage`: damage type → per-pellet value.
    #[serde(rename = "Damage")]
    pub damage: BTreeMap<Box<str>, f64>,
    /// `CritChance` (fraction).
    #[serde(rename = "CritChance", deserialize_with = "opt_ext")]
    pub crit_chance: Option<f64>,
    /// `CritMultiplier`.
    #[serde(rename = "CritMultiplier", deserialize_with = "opt_ext")]
    pub crit_multiplier: Option<f64>,
    /// `StatusChance` (fraction, per pellet).
    #[serde(rename = "StatusChance", deserialize_with = "opt_ext")]
    pub status_chance: Option<f64>,
    /// `FireRate` (attacks/s; `math.huge` possible).
    #[serde(rename = "FireRate", deserialize_with = "opt_ext")]
    pub fire_rate: Option<f64>,
    /// `Multishot` (absent on melee and on 11 gun attacks: default 1, `DS:wiki` §3).
    #[serde(rename = "Multishot", deserialize_with = "opt_ext")]
    pub multishot: Option<f64>,
    /// `ShotType` (the typo `Hitscan` reads as [`ShotType::HitScan`]).
    #[serde(rename = "ShotType")]
    pub shot_type: Option<ShotType>,
    /// `Falloff` (also the radial falloff of AoE attacks).
    #[serde(rename = "Falloff")]
    pub falloff: Option<WikiFalloff>,
    /// `Range` (m; hitscan range, beam length or AoE radius; `math.huge` possible).
    #[serde(rename = "Range", deserialize_with = "opt_ext")]
    pub range: Option<f64>,
    /// `PunchThrough` (m; `math.huge` on Fluctus).
    #[serde(rename = "PunchThrough", deserialize_with = "opt_ext")]
    pub punch_through: Option<f64>,
    /// `ForcedProcs` (also the typo `ForcedProc`).
    #[serde(rename = "ForcedProcs", alias = "ForcedProc", deserialize_with = "seq")]
    pub forced_procs: Vec<Box<str>>,
    /// `ChargeTime` (s).
    #[serde(rename = "ChargeTime", deserialize_with = "opt_ext")]
    pub charge_time: Option<f64>,
    /// `BurstCount`.
    #[serde(rename = "BurstCount", deserialize_with = "opt_ext")]
    pub burst_count: Option<f64>,
    /// `BurstDelay` (s).
    #[serde(rename = "BurstDelay", deserialize_with = "opt_ext")]
    pub burst_delay: Option<f64>,
    /// `BurstReloadDelay` (s).
    #[serde(rename = "BurstReloadDelay", deserialize_with = "opt_ext")]
    pub burst_reload_delay: Option<f64>,
    /// `AmmoCost` (also the typo `Ammocost`; beams 0.5).
    #[serde(rename = "AmmoCost", alias = "Ammocost", deserialize_with = "opt_ext")]
    pub ammo_cost: Option<f64>,
    /// `IncarnonCharges` (an Incarnon form's "magazine").
    #[serde(rename = "IncarnonCharges", deserialize_with = "opt_ext")]
    pub incarnon_charges: Option<f64>,
    /// `ExplosionDelay` (s).
    #[serde(rename = "ExplosionDelay", deserialize_with = "opt_ext")]
    pub explosion_delay: Option<f64>,
    /// `EmbedDelay` (s).
    #[serde(rename = "EmbedDelay", deserialize_with = "opt_ext")]
    pub embed_delay: Option<f64>,
    /// `EffectDuration` (s).
    #[serde(rename = "EffectDuration", deserialize_with = "opt_ext")]
    pub effect_duration: Option<f64>,
    /// `ExtraHeadshotDmg` (semantics undocumented, `DS:wiki` open question).
    #[serde(rename = "ExtraHeadshotDmg", deserialize_with = "opt_ext")]
    pub extra_headshot_dmg: Option<f64>,
    /// `IsSilent` (also the typo `IsSlilent`).
    #[serde(rename = "IsSilent", alias = "IsSlilent")]
    pub is_silent: Option<bool>,
    /// `ShotSpeed` (m/s; also `ProjectileSpeed` on 2 attacks).
    #[serde(
        rename = "ShotSpeed",
        alias = "ProjectileSpeed",
        deserialize_with = "opt_ext"
    )]
    pub shot_speed: Option<f64>,
    /// `Trigger` of this attack (overrides the weapon's).
    #[serde(rename = "Trigger")]
    pub trigger: Option<Box<str>>,
    /// `Reload` of this attack (s).
    #[serde(rename = "Reload", deserialize_with = "opt_ext")]
    pub reload: Option<f64>,
    /// `ReloadDelay` of this attack (s).
    #[serde(rename = "ReloadDelay", deserialize_with = "opt_ext")]
    pub reload_delay: Option<f64>,
    /// `ReloadRate` of this attack.
    #[serde(rename = "ReloadRate", deserialize_with = "opt_ext")]
    pub reload_rate: Option<f64>,
    /// `MeleeRange` of this attack (m).
    #[serde(rename = "MeleeRange", deserialize_with = "opt_ext")]
    pub melee_range: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiAttack {
    const TYPE: &'static str = "wiki:Attack";
    const KNOWN_UNUSED: &'static [&'static str] = &["Accuracy", "MinSpread", "MaxSpread"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// `Falloff = { StartRange, EndRange, Reduction }`: `Reduction` is the damage removed at `EndRange`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiFalloff {
    /// `StartRange` (m).
    #[serde(rename = "StartRange", deserialize_with = "ext")]
    pub start_range: f64,
    /// `EndRange` (m).
    #[serde(rename = "EndRange", deserialize_with = "ext")]
    pub end_range: f64,
    /// `Reduction` (fraction removed at `EndRange`; absent on 4 attacks).
    #[serde(rename = "Reduction", deserialize_with = "opt_ext")]
    pub reduction: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiFalloff {
    const TYPE: &'static str = "wiki:Falloff";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// `ShotType` (`DS:wiki` §3: `Hit-Scan`, `Projectile`, `AoE`, `Thrown`, `DoT`, and the typo `Hitscan`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShotType {
    /// `Hit-Scan` (and the typo `Hitscan`, `DS:wiki` §11).
    HitScan,
    /// `Projectile`.
    Projectile,
    /// `AoE`.
    AoE,
    /// `Thrown`.
    Thrown,
    /// `DoT`.
    DoT,
    /// A value not seen before (kept, so the join can report it).
    Other(Box<str>),
}

impl<'de> Deserialize<'de> for ShotType {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(match s.as_str() {
            "Hit-Scan" | "Hitscan" => ShotType::HitScan,
            "Projectile" => ShotType::Projectile,
            "AoE" => ShotType::AoE,
            "Thrown" => ShotType::Thrown,
            "DoT" => ShotType::DoT,
            _ => ShotType::Other(s.into()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typos_read_as_their_field() {
        let a: WikiAttack = serde_json::from_value(json!({
            "AttackName": "Normal", "ShotType": "Hitscan", "ForcedProc": ["Heat"], "Ammocost": 2,
            "IsSlilent": true, "Range": "Infinity", "Damage": { "Impact": 10 }, "NewField": 1
        }))
        .unwrap();
        assert_eq!(a.shot_type, Some(ShotType::HitScan));
        assert_eq!(&*a.forced_procs, [Box::from("Heat")]);
        assert_eq!(a.ammo_cost, Some(2.0));
        assert_eq!(a.is_silent, Some(true));
        assert_eq!(a.range, Some(f64::INFINITY));
        assert_eq!(
            a.rest.keys().map(|k| &**k).collect::<Vec<_>>(),
            ["NewField"]
        );
        let mut report = Report::default();
        super::super::de::count_unknown(&mut report, [&a]);
        assert_eq!(report.unknown_fields["wiki:Attack"]["NewField"], 1);
    }

    #[test]
    fn empty_tables_are_empty_lists() {
        let w: WikiWeapon = serde_json::from_value(json!({
            "Name": "X", "Attacks": {}, "Polarities": {}, "Traits": ["Prime"], "Users": {}
        }))
        .unwrap();
        assert!(w.attacks.is_empty() && w.polarities.is_empty());
        assert_eq!(&*w.traits, [Box::from("Prime")]);
        let mut report = Report::default();
        super::super::de::count_unknown(&mut report, [&w]);
        assert!(
            report.unknown_fields.is_empty(),
            "Users is known: {:?}",
            report.unknown_fields
        );
    }
}
