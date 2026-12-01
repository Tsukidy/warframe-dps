//! `Module:Warframes/data` (`DS:wiki` §8): `Warframes` (126), `Archwings`, `Necramechs`, `Operators`: polarities, aura
//! and exilus polarity, abilities by name (pipeline.md §1). Base stats are read but are not damage inputs.

use super::de::{Rest, Wire, one_or_seq, opt_ext, seq};
use serde::Deserialize;

/// One frame (warframe, archwing, necramech or operator) of `Warframes/data`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiWarframe {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Box<str>,
    /// `InternalName`.
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Type` (`Warframe`, …).
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Polarities`.
    #[serde(rename = "Polarities", deserialize_with = "seq")]
    pub polarities: Vec<Box<str>>,
    /// `AuraPolarity`: one polarity, or a list (Jade: `{ "Aura", "Vazarin" }`).
    #[serde(rename = "AuraPolarity", deserialize_with = "one_or_seq")]
    pub aura_polarity: Vec<Box<str>>,
    /// `ExilusPolarity`.
    #[serde(rename = "ExilusPolarity")]
    pub exilus_polarity: Option<Box<str>>,
    /// `Abilities` (names, in ability order).
    #[serde(rename = "Abilities", deserialize_with = "seq")]
    pub abilities: Vec<Box<str>>,
    /// `Passive` (prose).
    #[serde(rename = "Passive")]
    pub passive: Option<Box<str>>,
    /// `Progenitor`: the element of a Kuva Lich weapon this frame grants.
    #[serde(rename = "Progenitor")]
    pub progenitor: Option<Box<str>>,
    /// `Subsumed`: the ability Helminth can take.
    #[serde(rename = "Subsumed")]
    pub subsumed: Option<Box<str>>,
    /// `Mastery`.
    #[serde(rename = "Mastery")]
    pub mastery: Option<u32>,
    /// `MaxRank`.
    #[serde(rename = "MaxRank")]
    pub max_rank: Option<u32>,
    /// `Health` at rank 0.
    #[serde(rename = "Health", deserialize_with = "opt_ext")]
    pub health: Option<f64>,
    /// `Shield` at rank 0.
    #[serde(rename = "Shield", deserialize_with = "opt_ext")]
    pub shield: Option<f64>,
    /// `Armor`.
    #[serde(rename = "Armor", deserialize_with = "opt_ext")]
    pub armor: Option<f64>,
    /// `Energy` at rank 0.
    #[serde(rename = "Energy", deserialize_with = "opt_ext")]
    pub energy: Option<f64>,
    /// `Sprint`.
    #[serde(rename = "Sprint", deserialize_with = "opt_ext")]
    pub sprint: Option<f64>,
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

impl Wire for WikiWarframe {
    const TYPE: &'static str = "wiki:Warframe";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "AdditionalNotes",
        "ArmorRank30",
        "AugmentShop",
        "CodexSecret",
        "CompatibilityTags",
        "Conclave",
        "Description",
        "EnergyRank30",
        "FullImages",
        "HealthRank30",
        "Helmet",
        "InitialEnergy",
        "Playstyle",
        "Portrait",
        "SellPrice",
        "Sex",
        "ShieldRank30",
        "SquadPortrait",
        "Stamina",
        "Tactical",
        "Themes",
        "Vaulted",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}
