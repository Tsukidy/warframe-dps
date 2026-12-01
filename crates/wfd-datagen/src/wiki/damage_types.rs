//! `Module:DamageTypes/data` (`DS:wiki` §7; runs code at load): the faction and health tables (`Health`, with
//! `Positives`/`Negatives`/`Bypass` as `{ {DamageType, percent}, … }`), the damage types (`Types`) and the procs
//! (`Procs`, descriptive only).

use super::de::{Rest, Wire, one_or_seq, seq};
use crate::Report;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The module's value.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiDamageTypes {
    /// `Health`: faction tables (`Introduced = "36"`+) and legacy health classes, by name.
    #[serde(rename = "Health")]
    pub health: BTreeMap<Box<str>, WikiHealthType>,
    /// `Types`: damage types by name.
    #[serde(rename = "Types")]
    pub types: BTreeMap<Box<str>, WikiDamageType>,
    /// `Procs`: status effects by name (descriptive; no numbers, `DS:wiki` §7).
    #[serde(rename = "Procs")]
    pub procs: BTreeMap<Box<str>, serde_json::Value>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiDamageTypes {
    const TYPE: &'static str = "wiki:DamageTypes";
    const KNOWN_UNUSED: &'static [&'static str] = &["Notes", "dictionary", "total"];
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        super::de::count_unknown(report, self.health.values());
        super::de::count_unknown(report, self.types.values());
    }
}

/// One entry of `Health`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiHealthType {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `Type` (`Health`, `Armor`, `Shield`, …).
    #[serde(rename = "Type")]
    pub kind: Option<Box<str>>,
    /// `Faction`: the factions the table applies to.
    #[serde(rename = "Faction", deserialize_with = "one_or_seq")]
    pub faction: Vec<Box<str>>,
    /// `InternalName` (`RK_GRINEER_FACTION`).
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `Introduced` (`"36"` for the current faction tables).
    #[serde(rename = "Introduced")]
    pub introduced: Option<Box<str>>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// `Positives`: damage type and percent bonus.
    #[serde(rename = "Positives", deserialize_with = "seq")]
    pub positives: Vec<TypePercent>,
    /// `Negatives`: damage type and percent malus.
    #[serde(rename = "Negatives", deserialize_with = "seq")]
    pub negatives: Vec<TypePercent>,
    /// `Bypass`: damage types that bypass, either whole (`"Toxin"`) or by a percent (`{"True", 50}`).
    #[serde(rename = "Bypass", deserialize_with = "seq")]
    pub bypass: Vec<Bypass>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiHealthType {
    const TYPE: &'static str = "wiki:HealthType";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "CSSBackgroundColorClass",
        "CSSBorderColorClass",
        "CSSTextColorClass",
        "Color",
        "ColorBackground",
        "ColorBorder",
        "DarkModeColor",
        "Icon",
        "Nickname",
        "Status",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// `{ DamageType, percent }`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TypePercent(
    pub Box<str>,
    #[serde(deserialize_with = "super::de::ext")] pub f64,
);

/// One `Bypass` element.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Bypass {
    /// The whole damage type bypasses (`"Toxin"`).
    Whole(Box<str>),
    /// A percent of the damage type bypasses (`{"True", 50}`).
    Percent(TypePercent),
}

/// One entry of `Types`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiDamageType {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `InternalName` (`DT_SLASH`).
    #[serde(rename = "InternalName")]
    pub internal_name: Option<Box<str>>,
    /// `ProcInternalName` (`PT_BLEEDING`).
    #[serde(rename = "ProcInternalName")]
    pub proc_internal_name: Option<Box<str>>,
    /// `Status`: prose summary lines.
    #[serde(rename = "Status", deserialize_with = "seq")]
    pub status: Vec<Box<str>>,
    /// `Positives`: health types this type is strong against.
    #[serde(rename = "Positives", deserialize_with = "seq")]
    pub positives: Vec<Box<str>>,
    /// `Negatives`: health types this type is weak against.
    #[serde(rename = "Negatives", deserialize_with = "seq")]
    pub negatives: Vec<Box<str>>,
    /// `Types`: the component types of a combined element (Corrosive: Electricity, Toxin).
    #[serde(rename = "Types", deserialize_with = "seq")]
    pub components: Vec<Box<str>>,
    /// `Link`.
    #[serde(rename = "Link")]
    pub link: Option<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiDamageType {
    const TYPE: &'static str = "wiki:DamageType";
    const KNOWN_UNUSED: &'static [&'static str] = &[
        "Bypass",
        "BypassNotes",
        "CSSBackgroundColorClass",
        "CSSBorderColorClass",
        "CSSTextColorClass",
        "Color",
        "ColorBackground",
        "ColorBorder",
        "DarkModeColor",
        "GlyphImage",
        "Icon",
        "Negative",
        "StatusNotes",
    ];
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn faction_tables_and_bypass_forms() {
        let h: WikiHealthType = serde_json::from_value(json!({
            "Name": "Shield", "Introduced": "11", "Faction": "Tenno",
            "Positives": [["Magnetic", 75], ["Cold", 50]], "Negatives": {},
            "Bypass": ["Toxin", ["True", 50]]
        }))
        .unwrap();
        assert_eq!(h.positives[0], TypePercent("Magnetic".into(), 75.0));
        assert!(h.negatives.is_empty());
        assert_eq!(
            h.bypass,
            [
                Bypass::Whole("Toxin".into()),
                Bypass::Percent(TypePercent("True".into(), 50.0))
            ]
        );
        assert_eq!(&*h.faction, [Box::from("Tenno")]);
    }
}
