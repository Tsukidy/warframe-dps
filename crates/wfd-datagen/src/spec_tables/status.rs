//! 03 §4.1 "Summary table (normative; the engine transcribes this)" → `Rules.status` (`status_summary`).

use super::md::{MdTable, check_header, err, first_number, is_blank};
use crate::DatagenError;
use std::collections::BTreeMap;
use wfd_model::{DamageType, N_ST, StatusRule, StatusStacking, StatusType};

/// The header of 03 §4.1.
pub const STATUS_COLUMNS: [&str; 14] = [
    "s",
    "Proc",
    "D0 (s)",
    "SD scales",
    "Base cap",
    "Stacking and replacement",
    "First tick δ (s)",
    "Interval",
    "Ticks N",
    "K_s",
    "E^dot_s",
    "Tick type",
    "Debuff function (consumer)",
    "Counts in n",
];

fn yes(cell: &str) -> bool {
    cell.trim().starts_with("yes")
}

/// The tick type of a `Tick type` cell (`Cinematic: …` → CIN, `Heat` → HEA, `Blast; no "+1"` → BLA …).
fn tick_type(cell: &str) -> Option<DamageType> {
    if is_blank(cell) {
        return None;
    }
    let word: String = cell
        .trim()
        .chars()
        .take_while(|c| c.is_alphabetic())
        .collect();
    Some(match word.as_str() {
        "Cinematic" => DamageType::CIN,
        "Heat" => DamageType::HEA,
        "Electricity" => DamageType::ELE,
        "Toxin" => DamageType::TOX,
        "Blast" => DamageType::BLA,
        "Gas" => DamageType::GAS,
        "Cold" => DamageType::COL,
        "Impact" => DamageType::IMP,
        "Puncture" => DamageType::PUN,
        "Slash" => DamageType::SLA,
        "Radiation" => DamageType::RAD,
        "Magnetic" => DamageType::MAG,
        "Viral" => DamageType::VIR,
        "Corrosive" => DamageType::COR,
        "Void" => DamageType::VOI,
        "Tau" => DamageType::TAU,
        "True" => DamageType::TRU,
        _ => return None,
    })
}

fn stacking(cell: &str) -> StatusStacking {
    let c = cell.trim();
    if c.starts_with("one episode") {
        StatusStacking::Pool
    } else if c.contains("fuse") {
        StatusStacking::Fuse
    } else if c.starts_with("single") {
        StatusStacking::Single
    } else if c.starts_with("permanent") {
        StatusStacking::Permanent
    } else {
        StatusStacking::Independent
    }
}

/// Named per-stack constants of the debuff cell: `punc_cc(n) = 0.05·n` → `punc_cc` 0.05; `factor 1 + 0.10·n` →
/// `per_stack` 0.1; the Frozen duration of the D0 cell (`6; Frozen 3` → `frozen_duration` 3).
fn params(d0: &str, debuff: &str) -> BTreeMap<Box<str>, f64> {
    let mut p = BTreeMap::new();
    if let Some((_, rest)) = d0.split_once("Frozen")
        && let Some(v) = first_number(rest)
    {
        p.insert("frozen_duration".into(), v);
    }
    let re = regex::Regex::new(r"`?([a-z_]+)\(n\) = ([0-9.]+)·n").expect("static regex");
    for c in re.captures_iter(debuff) {
        if let Ok(v) = c[2].parse::<f64>() {
            p.insert(c[1].into(), v);
        }
    }
    let re = regex::Regex::new(r"`1 \+ ([0-9.]+)·n`").expect("static regex");
    if let Some(c) = re.captures(debuff)
        && let Ok(v) = c[1].parse::<f64>()
    {
        p.insert("per_stack".into(), v);
    }
    p
}

/// Parses 03 §4.1 into the 18 `StatusRule`s in `StatusType` order.
pub fn parse_status(t: &MdTable, id: &str) -> Result<Vec<StatusRule>, DatagenError> {
    check_header(t, &STATUS_COLUMNS, id)?;
    let mut by: BTreeMap<usize, StatusRule> = BTreeMap::new();
    for r in &t.rows {
        let s: StatusType = r[0]
            .trim()
            .parse()
            .map_err(|_| err(id, format!("unknown status `{}`", r[0])))?;
        let unverified = |c: &str| c.contains("UNVERIFIED");
        let mut source = String::from("03 §4.1");
        if unverified(&r[2]) {
            source.push_str(&format!(" ({} duration UNVERIFIED)", r[0].trim()));
        }
        let rule = StatusRule {
            status: s,
            duration: if r[2].contains('∞') || r[2].trim().starts_with("M(") {
                None
            } else {
                first_number(&r[2])
            },
            sd_scales: yes(&r[3]),
            cap: if r[4].trim().starts_with('∞') {
                None
            } else {
                first_number(&r[4]).map(|v| v as u8)
            },
            stacking: stacking(&r[5]),
            replace_oldest: r[5].contains("oldest replaced") || r[5].contains("oldest is replaced"),
            first_tick: first_number(&r[6]),
            interval: first_number(&r[7]),
            k_dot: first_number(&r[9]),
            tick_type: tick_type(&r[11]),
            counts_in_n: yes(&r[13]),
            params: params(&r[2], &r[12]),
            source: source.into(),
        };
        if by.insert(s.index(), rule).is_some() {
            return Err(err(id, format!("status {} twice", r[0])));
        }
    }
    if by.len() != N_ST {
        return Err(err(id, format!("{} of {N_ST} statuses", by.len())));
    }
    Ok(by.into_values().collect())
}
