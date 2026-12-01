//! `Module:Modular/data` (`DS:wiki` §3 "Kitgun / Zaw"): kitgun chambers, grips and loaders, zaw strikes, grips and
//! links, MOA and Hound parts. Grips set a chamber's damage and fire rate per chamber (tables keyed by grip name);
//! loaders add to crit and status and pick a magazine tier. The pre-expanded combos of `Module:Modular/data/kitgun`
//! use the weapon schema ([`super::WikiWeapon`]) and serve as a cross-check (pipeline.md §11).

use super::de::{Rest, Wire, opt_ext, seq};
use super::weapons::WikiFalloff;
use crate::Report;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The module's value.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiModular {
    /// `KitgunPrimary`.
    #[serde(rename = "KitgunPrimary")]
    pub kitgun_primary: KitgunParts,
    /// `KitgunSecondary`.
    #[serde(rename = "KitgunSecondary")]
    pub kitgun_secondary: KitgunParts,
    /// `Zaw`.
    #[serde(rename = "Zaw")]
    pub zaw: ZawParts,
    /// `MOA`: part category → part name → record (companion parts, not damage inputs).
    #[serde(rename = "MOA")]
    pub moa: BTreeMap<Box<str>, BTreeMap<Box<str>, serde_json::Value>>,
    /// `Hound`: as [`Self::moa`].
    #[serde(rename = "Hound")]
    pub hound: BTreeMap<Box<str>, BTreeMap<Box<str>, serde_json::Value>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiModular {
    const TYPE: &'static str = "wiki:Modular";
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        for k in [&self.kitgun_primary, &self.kitgun_secondary] {
            super::de::count_unknown(report, [k]);
            super::de::count_unknown(report, k.chamber.values());
            super::de::count_unknown(report, k.grip.values());
            super::de::count_unknown(report, k.loader.values());
        }
        super::de::count_unknown(report, [&self.zaw]);
        super::de::count_unknown(report, self.zaw.strike.values());
        super::de::count_unknown(report, self.zaw.grip.values());
        super::de::count_unknown(report, self.zaw.link.values());
    }
}

/// `KitgunPrimary` / `KitgunSecondary`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct KitgunParts {
    /// `Chamber`: by name.
    #[serde(rename = "Chamber")]
    pub chamber: BTreeMap<Box<str>, KitgunChamber>,
    /// `Grip`: by name.
    #[serde(rename = "Grip")]
    pub grip: BTreeMap<Box<str>, KitgunGrip>,
    /// `Loader`: by name.
    #[serde(rename = "Loader")]
    pub loader: BTreeMap<Box<str>, KitgunLoader>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for KitgunParts {
    const TYPE: &'static str = "wiki:KitgunParts";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One kitgun chamber.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct KitgunChamber {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `CritChance`.
    #[serde(rename = "CritChance", deserialize_with = "opt_ext")]
    pub crit_chance: Option<f64>,
    /// `CritMultiplier`.
    #[serde(rename = "CritMultiplier", deserialize_with = "opt_ext")]
    pub crit_multiplier: Option<f64>,
    /// `StatusChance`.
    #[serde(rename = "StatusChance", deserialize_with = "opt_ext")]
    pub status_chance: Option<f64>,
    /// `Damage`: grip name (and `Base`) → damage type → value.
    #[serde(rename = "Damage")]
    pub damage: BTreeMap<Box<str>, BTreeMap<Box<str>, f64>>,
    /// `FireRate`: grip name → attacks/s.
    #[serde(rename = "FireRate")]
    pub fire_rate: BTreeMap<Box<str>, f64>,
    /// `ChargeTime`: grip name → s (one chamber).
    #[serde(rename = "ChargeTime")]
    pub charge_time: BTreeMap<Box<str>, f64>,
    /// `Magazine`: tier name (`Lowest` … `GigaHighest`) → rounds.
    #[serde(rename = "Magazine")]
    pub magazine: BTreeMap<Box<str>, f64>,
    /// `Falloff`.
    #[serde(rename = "Falloff")]
    pub falloff: Option<WikiFalloff>,
    /// `ForcedProcs`.
    #[serde(rename = "ForcedProcs", deserialize_with = "seq")]
    pub forced_procs: Vec<Box<str>>,
    /// `Multishot`.
    #[serde(rename = "Multishot", deserialize_with = "opt_ext")]
    pub multishot: Option<f64>,
    /// `Trigger`.
    #[serde(rename = "Trigger")]
    pub trigger: Option<Box<str>>,
    /// `ShotType` (raw text).
    #[serde(rename = "ShotType")]
    pub shot_type: Option<Box<str>>,
    /// `Range`: a number or a table per grip.
    #[serde(rename = "Range")]
    pub range: Option<serde_json::Value>,
    /// `PunchThrough` (m).
    #[serde(rename = "PunchThrough", deserialize_with = "opt_ext")]
    pub punch_through: Option<f64>,
    /// `AmmoCost`.
    #[serde(rename = "AmmoCost", deserialize_with = "opt_ext")]
    pub ammo_cost: Option<f64>,
    /// `AmmoMax`.
    #[serde(rename = "AmmoMax", deserialize_with = "opt_ext")]
    pub ammo_max: Option<f64>,
    /// `Disposition`.
    #[serde(rename = "Disposition", deserialize_with = "opt_ext")]
    pub disposition: Option<f64>,
    /// `CompatibilityTags`.
    #[serde(rename = "CompatibilityTags", deserialize_with = "seq")]
    pub compatibility_tags: Vec<Box<str>>,
    /// `IsSilent`.
    #[serde(rename = "IsSilent")]
    pub is_silent: Option<bool>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for KitgunChamber {
    const TYPE: &'static str = "wiki:KitgunChamber";
    const KNOWN_UNUSED: &'static [&'static str] =
        &["Accuracy", "AmmoPickup", "MaxSpread", "MinSpread"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One kitgun grip (its effect is in the chamber tables).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct KitgunGrip {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `Recoil`.
    #[serde(rename = "Recoil", deserialize_with = "opt_ext")]
    pub recoil: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for KitgunGrip {
    const TYPE: &'static str = "wiki:KitgunGrip";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One kitgun loader.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct KitgunLoader {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `CritChance` (added).
    #[serde(rename = "CritChance", deserialize_with = "opt_ext")]
    pub crit_chance: Option<f64>,
    /// `CritMultiplier` (added).
    #[serde(rename = "CritMultiplier", deserialize_with = "opt_ext")]
    pub crit_multiplier: Option<f64>,
    /// `StatusChance` (added).
    #[serde(rename = "StatusChance", deserialize_with = "opt_ext")]
    pub status_chance: Option<f64>,
    /// `Magazine`: the chamber's magazine tier this loader picks.
    #[serde(rename = "Magazine")]
    pub magazine: Option<Box<str>>,
    /// `Reload` (s).
    #[serde(rename = "Reload", deserialize_with = "opt_ext")]
    pub reload: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for KitgunLoader {
    const TYPE: &'static str = "wiki:KitgunLoader";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// `Zaw`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ZawParts {
    /// `Strike`: by name.
    #[serde(rename = "Strike")]
    pub strike: BTreeMap<Box<str>, ZawStrike>,
    /// `Grip`: by name.
    #[serde(rename = "Grip")]
    pub grip: BTreeMap<Box<str>, ZawGrip>,
    /// `Link`: by name.
    #[serde(rename = "Link")]
    pub link: BTreeMap<Box<str>, ZawLink>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for ZawParts {
    const TYPE: &'static str = "wiki:ZawParts";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One zaw strike.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ZawStrike {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `CritChance`.
    #[serde(rename = "CritChance", deserialize_with = "opt_ext")]
    pub crit_chance: Option<f64>,
    /// `CritMultiplier`.
    #[serde(rename = "CritMultiplier", deserialize_with = "opt_ext")]
    pub crit_multiplier: Option<f64>,
    /// `StatusChance`.
    #[serde(rename = "StatusChance", deserialize_with = "opt_ext")]
    pub status_chance: Option<f64>,
    /// `Damage`: damage type → value (the grip's `Damage` is added).
    #[serde(rename = "Damage")]
    pub damage: BTreeMap<Box<str>, f64>,
    /// `Speed`: added to the grip's speed.
    #[serde(rename = "Speed", deserialize_with = "opt_ext")]
    pub speed: Option<f64>,
    /// `Disposition`.
    #[serde(rename = "Disposition", deserialize_with = "opt_ext")]
    pub disposition: Option<f64>,
    /// `Type`: grip hand (`OneHanded`, `TwoHanded`) → melee class.
    #[serde(rename = "Type")]
    pub kind: BTreeMap<Box<str>, Box<str>>,
    /// `Multi`: grip hand → attack (`Base`, `Slide`, `Leap`, `Wall`) → multiplier.
    #[serde(rename = "Multi")]
    pub multi: BTreeMap<Box<str>, BTreeMap<Box<str>, f64>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for ZawStrike {
    const TYPE: &'static str = "wiki:ZawStrike";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One zaw grip.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ZawGrip {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `Damage`: added to every damage type of the strike.
    #[serde(rename = "Damage", deserialize_with = "opt_ext")]
    pub damage: Option<f64>,
    /// `Speed`.
    #[serde(rename = "Speed", deserialize_with = "opt_ext")]
    pub speed: Option<f64>,
    /// `Type` (`OneHanded`, `TwoHanded`).
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for ZawGrip {
    const TYPE: &'static str = "wiki:ZawGrip";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// One zaw link.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ZawLink {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `CritChance` (added).
    #[serde(rename = "CritChance", deserialize_with = "opt_ext")]
    pub crit_chance: Option<f64>,
    /// `StatusChance` (added).
    #[serde(rename = "StatusChance", deserialize_with = "opt_ext")]
    pub status_chance: Option<f64>,
    /// `Damage` (added).
    #[serde(rename = "Damage", deserialize_with = "opt_ext")]
    pub damage: Option<f64>,
    /// `Speed` (added).
    #[serde(rename = "Speed", deserialize_with = "opt_ext")]
    pub speed: Option<f64>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for ZawLink {
    const TYPE: &'static str = "wiki:ZawLink";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}
