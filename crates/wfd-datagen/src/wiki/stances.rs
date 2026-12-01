//! `Module:Stances/data` (`DS:wiki` §8; evaluated with its `addSharedCombos`, which copies the weapon type's shared
//! Heavy/Slide/Aerial/Wall/Finisher/Slam combos into each stance): per-hit damage percentages, hit counts, procs. The
//! normalisation into combo tables is T18's (07 E-7.0).

use super::de::{Rest, Wire, ext, opt_ext, seq, sparse_seq};
use crate::Report;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

/// The module key of the legend table (display only, "nothing to do with in-game stances" per the module header).
pub const LEGEND_KEY: &str = "__Legend";

/// One entry of `Stances/data`: a stance, or (with `StancelessStance = true`) the shared combo table of a weapon type
/// (`Bayonet`, `Dual Nikanas`, …).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WikiStance {
    /// `StanceName`.
    pub stance_name: Box<str>,
    /// `WeaponType` (the class whose shared combos fill the missing ones).
    pub weapon_type: Option<Box<str>>,
    /// `ConclaveOnly`.
    pub conclave_only: bool,
    /// `StancelessStance`: the entry is a weapon type's shared table.
    pub stanceless_stance: bool,
    /// `UniqueToWeapon`.
    pub unique_to_weapon: bool,
    /// Combo name (`Neutral`, `Forward`, `Block`, `Forward Block`, `Heavy`, `Slide`, `Aerial`, `Wall`, `Finisher`,
    /// `Slam`, `Heavy Slam`, …) → combo.
    pub combos: BTreeMap<Box<str>, WikiCombo>,
    /// Fields that are neither the fixed fields nor tables.
    pub rest: Rest,
}

/// The fixed fields are `StanceName`, `WeaponType`, `ConclaveOnly`, `StancelessStance`, `UniqueToWeapon`; every other
/// field whose value is a table is a combo.
impl<'de> Deserialize<'de> for WikiStance {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let raw = BTreeMap::<Box<str>, serde_json::Value>::deserialize(d)?;
        let mut s = WikiStance::default();
        for (k, v) in raw {
            let flag = |v: &serde_json::Value| {
                v.as_bool()
                    .ok_or_else(|| D::Error::custom(format!("{k}: expected a boolean")))
            };
            match &*k {
                "StanceName" => {
                    s.stance_name = v
                        .as_str()
                        .ok_or_else(|| D::Error::custom("StanceName: expected a string"))?
                        .into()
                }
                "WeaponType" => s.weapon_type = v.as_str().map(Into::into),
                "ConclaveOnly" => s.conclave_only = flag(&v)?,
                "StancelessStance" => s.stanceless_stance = flag(&v)?,
                "UniqueToWeapon" => s.unique_to_weapon = flag(&v)?,
                _ if v.is_object() => {
                    let combo = WikiCombo::deserialize(&v)
                        .map_err(|e| D::Error::custom(format!("combo {k}: {e}")))?;
                    s.combos.insert(k, combo);
                }
                _ => {
                    s.rest.insert(k, v);
                }
            }
        }
        Ok(s)
    }
}

impl Wire for WikiStance {
    const TYPE: &'static str = "wiki:Stance";
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        super::de::count_unknown(report, self.combos.values());
    }
}

/// One combo of a stance.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiCombo {
    /// `Name`.
    #[serde(rename = "Name")]
    pub name: Option<Box<str>>,
    /// `Image`.
    #[serde(rename = "Image")]
    pub image: Option<Box<str>>,
    /// `FromWeapon`: set by `addSharedCombos` on combos copied from the weapon type.
    #[serde(rename = "FromWeapon")]
    pub from_weapon: bool,
    /// `Duration` (s; on 445 of 1,250 combos).
    #[serde(rename = "Duration", deserialize_with = "opt_ext")]
    pub duration: Option<f64>,
    /// `Attacks`: the hits of the combo, in order.
    #[serde(rename = "Attacks", deserialize_with = "seq")]
    pub attacks: Vec<WikiComboAttack>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiCombo {
    const TYPE: &'static str = "wiki:Combo";
    fn rest(&self) -> &Rest {
        &self.rest
    }
    fn count_nested(&self, report: &mut Report) {
        super::de::count_unknown(report, &self.attacks);
    }
}

/// One attack of a combo: parallel lists `Dmg` (percent of the base damage) and `Hits`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WikiComboAttack {
    /// `Dmg`: damage percentages.
    #[serde(rename = "Dmg", deserialize_with = "seq_f64")]
    pub dmg: Vec<f64>,
    /// `Hits`: hit counts.
    #[serde(rename = "Hits", deserialize_with = "seq_f64")]
    pub hits: Vec<f64>,
    /// `Types` (`360`, `Slam`, …).
    #[serde(rename = "Types", deserialize_with = "sparse_seq")]
    pub types: Vec<Box<str>>,
    /// `Procs`: the forced procs of each hit (`Knockdown`, `Bleed`, …), parallel to `Dmg` when as long (9 of 1,181
    /// lists are not). Upstream an element is a name, `""` (none) or a list of names; here always a list (`""` → `[]`).
    #[serde(rename = "Procs", deserialize_with = "per_hit_names")]
    pub procs: Vec<Vec<Box<str>>>,
    /// `Shape`.
    #[serde(rename = "Shape")]
    pub shape: Option<Box<str>>,
    /// `ImpactMultiplier`.
    #[serde(rename = "ImpactMultiplier", deserialize_with = "seq_f64")]
    pub impact_multiplier: Vec<f64>,
    /// `PunctureMultiplier`.
    #[serde(rename = "PunctureMultiplier", deserialize_with = "seq_f64")]
    pub puncture_multiplier: Vec<f64>,
    /// `SlashMultiplier`.
    #[serde(rename = "SlashMultiplier", deserialize_with = "seq_f64")]
    pub slash_multiplier: Vec<f64>,
    /// `StatusMultiplier`.
    #[serde(rename = "StatusMultiplier", deserialize_with = "seq_f64")]
    pub status_multiplier: Vec<f64>,
    /// `Note`.
    #[serde(rename = "Note")]
    pub note: Option<Box<str>>,
    /// Every other field.
    #[serde(flatten)]
    pub rest: Rest,
}

impl Wire for WikiComboAttack {
    const TYPE: &'static str = "wiki:ComboAttack";
    fn rest(&self) -> &Rest {
        &self.rest
    }
}

/// A per-hit list whose elements are a name, `""` or a list of names.
fn per_hit_names<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<Box<str>>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Names {
        One(Box<str>),
        Many(#[serde(deserialize_with = "seq")] Vec<Box<str>>),
    }
    impl Default for Names {
        fn default() -> Self {
            Names::One("".into())
        }
    }
    Ok(sparse_seq::<D, Names>(d)?
        .into_iter()
        .map(|n| match n {
            Names::One(s) if s.is_empty() => Vec::new(),
            Names::One(s) => vec![s],
            Names::Many(v) => v,
        })
        .collect())
}

/// A list of numbers that may be an empty table, each possibly `math.huge`.
fn seq_f64<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f64>, D::Error> {
    #[derive(Deserialize)]
    struct N(#[serde(deserialize_with = "ext")] f64);
    Ok(seq::<D, N>(d)?.into_iter().map(|n| n.0).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn combos_are_the_table_fields() {
        let s: WikiStance = serde_json::from_value(json!({
            "StanceName": "Argent Scourge", "WeaponType": "Polearm", "ConclaveOnly": true,
            "Neutral": { "Name": "Roaring Whirlwind", "Attacks": [ { "Dmg": [100, 100], "Hits": [1, 1] } ] },
            "Slam": { "Name": "Slam Attack", "FromWeapon": true, "Attacks": [ { "Dmg": [200], "Hits": [1], "Types": ["Slam"], "Procs": {} } ] },
            "Heavy": { "Attacks": [ { "Dmg": [100, 100, 100], "Hits": [3, 2, 1], "Procs": ["", "Bleed", ["Bleed", "Knockdown"]] },
                                     { "Dmg": [200, 400, 100], "Hits": [1, 1, 1], "Procs": { "1": "", "3": "" }, "Types": ["Sweep", "", "Slam"] } ] }
        }))
        .unwrap();
        assert_eq!(&*s.stance_name, "Argent Scourge");
        assert!(s.conclave_only && !s.stanceless_stance);
        assert_eq!(s.combos.len(), 3);
        let heavy: Vec<Vec<&str>> = s.combos["Heavy"].attacks[0]
            .procs
            .iter()
            .map(|p| p.iter().map(|x| &**x).collect())
            .collect();
        assert_eq!(heavy, [vec![], vec!["Bleed"], vec!["Bleed", "Knockdown"]]);
        assert_eq!(
            s.combos["Heavy"].attacks[1].procs,
            [Vec::<Box<str>>::new(), vec![], vec![]]
        );
        assert!(s.combos["Slam"].from_weapon);
        assert_eq!(s.combos["Neutral"].attacks[0].dmg, [100.0, 100.0]);
        assert!(s.combos["Slam"].attacks[0].procs.is_empty());
    }
}
