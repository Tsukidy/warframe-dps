//! The 05 tables: faction modifiers (§5.1, `faction_modifiers`) and the level-scaling curve coefficients (§6.1,
//! `scaling_coefficients`).

use super::md::{MdTable, check_header, err, first_number, is_blank};
use crate::DatagenError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wfd_model::DamageType;

/// The header of 05 §5.1.
pub const FACTION_COLUMNS: [&str; 16] = [
    "damage_faction",
    "IMP",
    "PUN",
    "SLA",
    "HEA",
    "COL",
    "ELE",
    "TOX",
    "BLA",
    "RAD",
    "GAS",
    "MAG",
    "VIR",
    "COR",
    "VOI",
    "Update",
];

/// The header of the 05 §6.1 health table (the shield table's first cell is `Shield class`).
pub const HEALTH_COLUMNS: [&str; 7] = ["Health class", "C1", "E1", "C2", "E2", "Factions", "Note"];
/// The header of the 05 §6.1 shield table.
pub const SHIELD_COLUMNS: [&str; 7] = ["Shield class", "C1", "E1", "C2", "E2", "Factions", "Note"];

/// One row of 05 §5.1: the factions the row names (`"Stalker, Tenno, Neutral"` names three) and their modifiers
/// φ_t (absent = 1.0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactionModifierRow {
    /// The `damage_faction` cell as written.
    pub label: Box<str>,
    /// The faction names of the cell (`Orokin (Corrupted)` → `Orokin`; `Overguard layer (any faction)` → none).
    pub factions: Vec<Box<str>>,
    /// The overguard-layer row (05 §5.1 last row; `Rules` has no field for it, the engine's 05 code applies it).
    pub overguard_layer: bool,
    /// φ_t of the non-empty cells.
    pub mods: BTreeMap<DamageType, f64>,
    pub update: Box<str>,
}

/// One curve of 05 §6.1: `f = 1 + C·q^E` for each endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Curve {
    pub c1: f64,
    pub e1: f64,
    pub c2: f64,
    pub e2: f64,
}

/// One class row of a 05 §6.1 table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveRow {
    /// `Grineer`, `Corpus`, `Corrupted`, `Default` …
    pub class: Box<str>,
    pub curve: Curve,
    /// The `Factions` cell as written.
    pub factions: Box<str>,
}

/// 05 §6.1: the health and shield class tables, the armor and overguard curves and the transition bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScalingTables {
    pub health: Vec<CurveRow>,
    pub shield: Vec<CurveRow>,
    /// "Armor, every faction: C1 …, E1 …, C2 …, E2 …".
    pub armor: Curve,
    /// "Overguard, every enemy: C1 …, E1 …, C2 …, E2 …".
    pub overguard: Curve,
    /// Health, shield, armor transition `[Lo, Hi]`.
    pub bounds: [f64; 2],
    /// Overguard transition `[Lo, Hi]`.
    pub overguard_bounds: [f64; 2],
}

/// Parses 05 §5.1.
pub fn parse_factions(t: &MdTable, id: &str) -> Result<Vec<FactionModifierRow>, DatagenError> {
    check_header(t, &FACTION_COLUMNS, id)?;
    let mut out = Vec::new();
    for r in &t.rows {
        let label = r[0].trim();
        let overguard_layer = label.starts_with("Overguard layer");
        let factions = if overguard_layer {
            Vec::new()
        } else {
            label
                .split(',')
                .map(|f| {
                    let f = f.trim();
                    f.split(" (").next().unwrap_or(f).trim().into()
                })
                .collect()
        };
        let mut mods = BTreeMap::new();
        for (i, col) in FACTION_COLUMNS[1..15].iter().enumerate() {
            let cell = &r[i + 1];
            if is_blank(cell) {
                continue;
            }
            let v =
                first_number(cell).ok_or_else(|| err(id, format!("{label}/{col}: `{cell}`")))?;
            let t: DamageType = col.parse().map_err(|_| err(id, format!("column {col}")))?;
            mods.insert(t, v);
        }
        out.push(FactionModifierRow {
            label: label.into(),
            factions,
            overguard_layer,
            mods,
            update: r[15].as_str().into(),
        });
    }
    Ok(out)
}

fn curve_rows(t: &MdTable, id: &str) -> Result<Vec<CurveRow>, DatagenError> {
    t.rows
        .iter()
        .map(|r| {
            let n = |i: usize| {
                first_number(&r[i]).ok_or_else(|| err(id, format!("{}: `{}`", r[0], r[i])))
            };
            Ok(CurveRow {
                class: r[0].trim().into(),
                curve: Curve {
                    c1: n(1)?,
                    e1: n(2)?,
                    c2: n(3)?,
                    e2: n(4)?,
                },
                factions: r[5].as_str().into(),
            })
        })
        .collect()
}

fn prose_curve(prose: &str, lead: &str, id: &str) -> Result<Curve, DatagenError> {
    const N: &str = r"([0-9]+(?:\.[0-9]+)?)";
    let re = regex::Regex::new(&format!(
        r"{lead}[^:]*:\s*C1 {N},\s*E1 {N},\s*C2 {N},\s*E2 {N}"
    ))
    .expect("static regex");
    let c = re
        .captures(prose)
        .ok_or_else(|| err(id, format!("`{lead}` curve sentence not found")))?;
    let f = |i: usize| c[i].parse::<f64>().map_err(|e| err(id, e.to_string()));
    Ok(Curve {
        c1: f(1)?,
        e1: f(2)?,
        c2: f(3)?,
        e2: f(4)?,
    })
}

/// Parses 05 §6.1 from its tables and its prose.
pub fn parse_scaling(
    tables: &[MdTable],
    prose: &str,
    id: &str,
) -> Result<ScalingTables, DatagenError> {
    let health = tables
        .iter()
        .find(|t| t.header.first().map(String::as_str) == Some("Health class"))
        .ok_or_else(|| err(id, "health table missing"))?;
    check_header(health, &HEALTH_COLUMNS, id)?;
    let shield = tables
        .iter()
        .find(|t| t.header.first().map(String::as_str) == Some("Shield class"))
        .ok_or_else(|| err(id, "shield table missing"))?;
    check_header(shield, &SHIELD_COLUMNS, id)?;
    let bounds_re = regex::Regex::new(
        r"Lo = ([0-9]+(?:\.[0-9]+)?), Hi = ([0-9]+(?:\.[0-9]+)?) on q = L − L0; overguard Lo = ([0-9]+(?:\.[0-9]+)?), Hi = ([0-9]+(?:\.[0-9]+)?)",
    )
    .expect("static regex");
    let b = bounds_re
        .captures(prose)
        .ok_or_else(|| err(id, "transition-bounds sentence not found"))?;
    let f = |i: usize| b[i].parse::<f64>().map_err(|e| err(id, e.to_string()));
    Ok(ScalingTables {
        health: curve_rows(health, id)?,
        shield: curve_rows(shield, id)?,
        armor: prose_curve(prose, "Armor", id)?,
        overguard: prose_curve(prose, "Overguard", id)?,
        bounds: [f(1)?, f(2)?],
        overguard_bounds: [f(3)?, f(4)?],
    })
}
