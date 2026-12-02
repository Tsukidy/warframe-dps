//! Stance normalisation (07 E-7.0; pipeline.md §5.3). Owner: T18.

use crate::Report;
use crate::derive::names::{ProcName, proc_name, slugify};
use serde_json::Value;
use std::collections::BTreeMap;
use wfd_model::message::DataKey;
use wfd_model::{
    Combo, ComboKey, ComboSource, ComboTable, ComboTableId, ComboType, CrowdControl, MeleeClass,
    NameKey, StanceId, StatusType, Strike, StrikeType,
};

/// The combo keys of `Module:Stances/data` in 07 E-7.0b order.
pub const COMBO_KEYS: [(&str, ComboType); 11] = [
    ("Neutral", ComboType::Neutral),
    ("Forward", ComboType::Forward),
    ("Block", ComboType::Block),
    ("Forward Block", ComboType::ForwardBlock),
    ("Slide", ComboType::Slide),
    ("Aerial", ComboType::Aerial),
    ("Wall", ComboType::Wall),
    ("Finisher", ComboType::Finisher),
    ("Slam", ComboType::Slam),
    ("Heavy", ComboType::Heavy),
    ("Heavy Slam", ComboType::HeavySlam),
];

/// One entry of the step-0 override table: table key, combo key, input index, field, replacement.
type StanceOverride = (
    &'static str,
    &'static str,
    usize,
    &'static str,
    &'static [&'static str],
);

/// 07 E-7.0 step 0: the pipeline's override table of known data errors. High Noon Block input 1 `Types ["Slam"]` →
/// `["", "Slam"]` (Decision, UNVERIFIED, OQ-730).
const OVERRIDES: [StanceOverride; 1] = [("High Noon", "Block", 0, "Types", &["", "Slam"])];

/// The name keys of the combos `normalise_stances` writes (`wfd:combo/<table slug>/<combo slug>`), with their English
/// names: the combo's `Name`, else "<table key> <combo key>".
pub fn combo_names(raw: &Value) -> BTreeMap<NameKey, Box<str>> {
    let mut out = BTreeMap::new();
    if let Some(m) = raw.as_object() {
        for (key, t) in m {
            for (ck, kind) in COMBO_KEYS {
                if let Some(c) = t.get(ck).filter(|c| c.is_object()) {
                    let name = c
                        .get("Name")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("{key} {ck}"));
                    out.insert(combo_name_key(key, kind), name.into());
                }
            }
        }
    }
    out
}

fn combo_name_key(table: &str, kind: ComboType) -> NameKey {
    NameKey::new(format!("wfd:combo/{}/{}", slugify(table), kind.slug()))
}

fn correction(report: &mut Report, what: String, detail: impl Into<String>) {
    report.corrections.push(
        DataKey::Correction
            .message()
            .arg("what", what)
            .arg("detail", detail.into()),
    );
}

/// A JSON array as a list; `{}` and absent are empty.
fn list(v: Option<&Value>) -> Vec<Value> {
    match v {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    }
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

/// The proc names of one `Procs` element: a name, `""`, or a list of names.
fn names_of(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) if s.is_empty() => Vec::new(),
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a.iter().flat_map(names_of).collect(),
        _ => Vec::new(),
    }
}

/// E-7.0 steps 1-6 for input `u` of a combo; corrections reported under `what`.
fn strikes_of(input: &Value, u: usize, what: &str, report: &mut Report) -> Vec<Strike> {
    let dmg: Vec<f64> = list(input.get("Dmg")).iter().filter_map(num).collect();
    let n = dmg.len();
    let mut out = Vec::new();
    let at = format!("{what} input {}", u + 1);
    if n == 0 {
        correction(report, at, "no Dmg entries: input dropped");
        return out;
    }
    let mut padded = |field: &str, default: Value| -> Vec<Value> {
        let mut a = list(input.get(field));
        if input.get(field).is_some() && a.len() != n {
            correction(
                report,
                at.clone(),
                format!(
                    "{field} has {} elements for {n} entries: {} (E-7.0 steps 1, 3)",
                    a.len(),
                    if a.len() < n { "padded" } else { "cut" }
                ),
            );
        }
        a.truncate(n);
        while a.len() < n {
            a.push(default.clone());
        }
        a
    };
    let hits = padded("Hits", Value::from(1));
    let types = padded("Types", Value::from(""));
    let sla = padded("SlashMultiplier", Value::from(1));
    let imp = padded("ImpactMultiplier", Value::from(1));
    let pun = padded("PunctureMultiplier", Value::from(1));
    let sm = padded("StatusMultiplier", Value::from(1));
    // Steps 2-4: procs.
    let mut procs: Vec<Vec<String>> = match input.get("Procs") {
        Some(Value::Object(m)) => {
            correction(
                report,
                at.clone(),
                "Procs is a map with holes: read as a list, a missing index has no proc (E-7.0 step 2)",
            );
            let len = m
                .keys()
                .filter_map(|k| k.parse::<usize>().ok())
                .max()
                .unwrap_or(0);
            (1..=len.max(n))
                .map(|i| m.get(&i.to_string()).map(names_of).unwrap_or_default())
                .collect()
        }
        Some(Value::Array(a)) => a.iter().map(names_of).collect(),
        Some(v @ Value::String(_)) => vec![names_of(v)],
        _ => Vec::new(),
    };
    if procs.len() > n {
        let extra: Vec<String> = procs.drain(n..).flatten().collect();
        if !extra.is_empty() {
            correction(
                report,
                at.clone(),
                format!("extra Procs {extra:?} appended to entry {n} (E-7.0 step 3)"),
            );
        }
        procs[n - 1].extend(extra);
    } else if matches!(input.get("Procs"), Some(Value::Array(_))) && procs.len() < n {
        correction(
            report,
            at.clone(),
            format!(
                "Procs has {} elements for {n} entries: padded (E-7.0 step 1)",
                procs.len()
            ),
        );
    }
    procs.resize(n, Vec::new());
    for e in 0..n {
        let ty_s = types[e].as_str().unwrap_or("");
        let ty = StrikeType::from_wiki(ty_s).unwrap_or_else(|| {
            correction(
                report,
                format!("{at} entry {}", e + 1),
                format!("unknown Types value `{ty_s}`: plain strike"),
            );
            StrikeType::Plain
        });
        let mut st: Vec<StatusType> = Vec::new();
        let mut cc: Vec<CrowdControl> = Vec::new();
        for p in &procs[e] {
            match proc_name(p) {
                Some(ProcName::Status(s)) => st.push(s),
                Some(ProcName::Cc(Some(c))) => cc.push(c),
                Some(ProcName::Cc(None)) => {}
                None => report.error(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!("{at}: unknown proc name `{p}` (02 §4.7, 03 §4.2)"),
                )),
            }
        }
        let f = |a: &[Value]| num(&a[e]).unwrap_or(1.0);
        let round = |x: f64| (x * 1e10).round() / 1e10;
        let strike = Strike {
            input: u as u8,
            entry: e as u8,
            mult: dmg[e] / 100.0,
            ty,
            phys: [
                round(f(&sla) - 1.0),
                round(f(&imp) - 1.0),
                round(f(&pun) - 1.0),
            ],
            procs: st.into_iter().collect(),
            cc: cc.into_iter().collect(),
            status_mult: f(&sm),
        };
        let h = num(&hits[e]).unwrap_or(1.0).max(0.0) as usize;
        for _ in 0..h {
            out.push(strike.clone());
        }
    }
    out
}

/// Applies the step-0 override table to a copy of a combo.
fn with_overrides(table: &str, combo_key: &str, c: &Value, report: &mut Report) -> Value {
    let mut c = c.clone();
    for (t, k, u, field, repl) in OVERRIDES {
        if t == table
            && k == combo_key
            && let Some(obj) = c
                .get_mut("Attacks")
                .and_then(|a| a.get_mut(u))
                .and_then(Value::as_object_mut)
        {
            obj.insert(
                field.to_owned(),
                Value::Array(repl.iter().map(|s| Value::from(*s)).collect()),
            );
            correction(
                report,
                format!("{table} {combo_key} input {}", u + 1),
                format!(
                    "{field} overridden to {repl:?} (07 E-7.0 step 0; Decision, UNVERIFIED, OQ-730)"
                ),
            );
        }
    }
    c
}

/// 07 E-7.0 on every input of every combo of the evaluated `Module:Stances/data` (`addSharedCombos` already run in
/// Lua): defaults, padding, proc holes, extra procs, strike expansion by `Hits[e]`, `Types[e]` → `StrikeType`; one
/// report line per correction; Conclave-only tables dropped. Returns `Bundle.combo_tables` (stance, stanceless class
/// and UniqueToWeapon tables, `from_weapon` kept), indexed by `ComboTableId`. TV-07-12 (Blind Justice) is its spec
/// vector (`tests/spec_vectors_07.rs`).
///
/// `stance_ids` maps the module's stance names (its table keys) to the dense `StanceId`s of `Bundle.stances`, which
/// the join assigns before this step, so a stance table's `ComboSource::Stance` names its stance; a stance the map
/// lacks is reported and its tables dropped. Parameter added by the contract review (API-22; T18 is the only caller).
///
/// Order of the result (so `ComboTableId`s follow the data, not the module's key order): the stance tables by
/// `StanceId`, then the stanceless class tables by `MeleeClass`, then the UniqueToWeapon tables by key.
pub fn normalise_stances(
    raw: &serde_json::Value,
    stance_ids: &BTreeMap<Box<str>, StanceId>,
    report: &mut Report,
) -> Vec<ComboTable> {
    let Some(map) = raw.as_object() else {
        report.error(
            DataKey::CheckRuleInvariants
                .message()
                .arg("what", "Module:Stances/data is not a table"),
        );
        return Vec::new();
    };
    let mut tables: Vec<((u8, String), ComboTable)> = Vec::new();
    for (key, t) in map {
        if key == crate::wiki::stances::LEGEND_KEY || !t.is_object() {
            continue;
        }
        let flag = |f: &str| t.get(f).and_then(Value::as_bool).unwrap_or(false);
        if flag("ConclaveOnly") {
            correction(
                report,
                format!("stance table {key}"),
                "Conclave-only: dropped (07 E-7.0b)",
            );
            continue;
        }
        let weapon_type = t
            .get("WeaponType")
            .and_then(Value::as_str)
            .and_then(MeleeClass::from_wiki);
        let (source, sort) = if flag("StancelessStance") {
            let Some(c) = weapon_type else {
                correction(
                    report,
                    format!("stance table {key}"),
                    "stanceless table without a known WeaponType: dropped",
                );
                continue;
            };
            (
                ComboSource::Stanceless(c),
                (1u8, format!("{:03}", class_index(c))),
            )
        } else if flag("UniqueToWeapon") {
            (
                ComboSource::Unique {
                    name: key.as_str().into(),
                },
                (2u8, key.clone()),
            )
        } else {
            let name = t.get("StanceName").and_then(Value::as_str).unwrap_or(key);
            match stance_ids
                .get(key.as_str())
                .or_else(|| stance_ids.get(name))
            {
                Some(id) => (ComboSource::Stance(*id), (0u8, format!("{:05}", id.0))),
                None => {
                    correction(
                        report,
                        format!("stance table {key}"),
                        "no stance mod of that name in the bundle: dropped",
                    );
                    continue;
                }
            }
        };
        let mut combos = Vec::new();
        for (ck, kind) in COMBO_KEYS {
            let Some(c) = t.get(ck).filter(|c| c.is_object()) else {
                continue;
            };
            let c = with_overrides(key, ck, c, report);
            let what = format!("{key} {ck}");
            let inputs = list(c.get("Attacks"));
            let mut strikes = Vec::new();
            for (u, inp) in inputs.iter().enumerate() {
                strikes.extend(strikes_of(inp, u, &what, report));
            }
            combos.push(Combo {
                kind,
                key: ComboKey::new(kind.slug()),
                name: combo_name_key(key, kind),
                duration: c.get("Duration").and_then(num),
                from_weapon: c
                    .get("FromWeapon")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                n_inputs: inputs.len() as u8,
                strikes,
            });
        }
        tables.push((
            sort,
            ComboTable {
                id: ComboTableId(0),
                source,
                weapon_type,
                combos: combos.into_iter().collect(),
            },
        ));
    }
    tables.sort_by(|a, b| a.0.cmp(&b.0));
    tables
        .into_iter()
        .enumerate()
        .map(|(i, (_, mut t))| {
            t.id = ComboTableId(i as u16);
            t
        })
        .collect()
}

fn class_index(c: MeleeClass) -> usize {
    MeleeClass::ALL
        .iter()
        .position(|x| *x == c)
        .unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn e_7_0_steps() {
        let mut r = Report::default();
        // Steps 5 and 6 and the padding of Types and Procs (Gaia's Tragedy Forward Block input 1, TV-07-12).
        let inp = json!({"Dmg": [200, 100], "Hits": [2, 1], "Types": ["", "Slam"], "Procs": ["Knockback"],
                         "SlashMultiplier": [2]});
        let s = strikes_of(&inp, 0, "t", &mut r);
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].procs.as_slice(), [StatusType::IMP]);
        assert_eq!(s[0].phys, [1.0, 0.0, 0.0]);
        assert_eq!(s[2].ty, StrikeType::Slam);
        assert!(s[2].procs.is_empty());
        assert_eq!(s[2].phys, [0.0, 0.0, 0.0]);
        // Step 3: extra procs on the last entry (Hysteria Neutral input 5).
        let inp = json!({"Dmg": [300], "Procs": ["Slash", "Stagger"]});
        let s = strikes_of(&inp, 4, "t", &mut r);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].procs.as_slice(), [StatusType::SLA]);
        assert_eq!(s[0].cc.as_slice(), [CrowdControl::Stagger]);
        // Step 2: a map with holes (Blind Justice Forward Block input 3).
        let inp = json!({"Dmg": [200, 400, 100], "Procs": {"1": "", "3": ""}, "Types": ["Sweep", "", "Slam"]});
        let s = strikes_of(&inp, 2, "t", &mut r);
        assert_eq!(s.len(), 3);
        assert!(s.iter().all(|x| x.procs.is_empty()));
        assert!(!r.corrections.is_empty() && r.errors.is_empty());
    }
}
