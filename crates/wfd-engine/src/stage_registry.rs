//! Stage registry of the spec-vector harness (engine.md §14): stage vectors call a stage function by name with the
//! vector's JSON input and compare its JSON output (`tests/spec_vectors.rs`). Owner: T09, which registers an adapter
//! for every stage function of the frozen skeleton (engine.md §14: `base_vector`, `combine_elements`, `ratios`,
//! `quantize`, `crit_multiplier`, `crit_tiers`, `crit_chance`, `doughty`, `part_factor`, `status_chance`,
//! `proc_weights`, `multishot`, `np2_blend`, `effective_armor`, `armor_dr`, `instance_on_layer`, `route_layered`,
//! `dot_tick`, `philox`, `rng_mech`, `draw`, `capped_poisson`, `summary`, `oracle_compare`), plus `mc_u`, the keyed
//! uniform of the frozen `McRng` (08 E-8.16, TV-08-02; CONTRACTS.md T09).
//!
//! Registration rule (contract review ENG-17, the C-21 rule): a stage that has no frozen function when T09 runs is
//! registered by the task that writes its function, which adds the adapter and its entry here through a CONTRACTS.md
//! entry; until then the vectors naming it stay `pending = "Txx"`. engine.md §14 names them: `faction` and
//! `zaw_assemble` (T13), `melee_timing`, `combo_gain` and `heavy_hits` (T08b), `heat_strip` (T14: 03 E-3.8, the strip
//! of the step counter k_h), `heat_strip_counter` (T15a: 08 E-8.7 steady; T15b: 08 E-8.6 window) and
//! `parity_buckets` (T16). `heat_strip_counter` is one entry (`registry_names_are_unique`): T15a adds it with the
//! steady adapter, and T15b extends that adapter for the window inputs through a CONTRACTS.md entry (contract review
//! P3-5); T15a's adapter already takes the window inputs of E-8.6, whose function the steady arrival state needs
//! (CONTRACTS.md "T15a"). T15a also registers `live_count`, `dot_survival`, `cond_steady`, `sniper_combo` and
//! `steady_period` (the 08 §17, 04 §15 and 06 §16 vectors restated as stage cases of its functions, R-T09-7). `schedule` (06 §16, T08a's `schedule::ranged::stage_schedule`) was registered by the wave-1 follow-up fixes
//! (R-T09-1, ruling "2026-12-01 · Manager · Rulings on wave 1"); the JSON helpers below are `pub(crate)` for it.
//!
//! # Adapter conventions
//!
//! An adapter reads a JSON object and returns a JSON object. Field names are the spec symbols in ASCII (`cdm0`,
//! `cd_rel`, `sum_ms`); a field the spec defaults (M_cdf = 1, no Vigilante, no strips) may be omitted, and an unknown
//! field is [`StageError::BadInput`] (a misspelt field would otherwise take its default). A per-type value is an
//! object keyed by the spec id (`{ "IMP": 1.75, "COR": 1.8 }`; absent types are 0); a status set is a list of ids.
//! Integers may be written in hexadecimal as strings `"0x…"`. Outputs name the fields of the stage's return type;
//! per-type outputs list the non-zero types only.
//!
//! Stages that need the [`StageCtx`] (`quantize`, `ratios`, `base_vector`, `instance_on_layer`, `route_layered`,
//! `dot_tick`) read the reserved field `"$ctx"`, which the harness adds to every input: `{ "rules": <Rules JSON>,
//! "compat": [<CompatFlags names>] }` (the mini fixture's `rules.json`; a vector with `profile = "compat"` gets every
//! flag). The fields of each adapter are documented on its function below.

use std::fmt;
use std::str::FromStr;

use serde_json::{Map, Value, json};
use wfd_model::{
    Attack, CompatFlags, DamageType, DamageTypeSet, DamageVec, DrClass, EnemyFlags, Layer, N_DT,
    N_ST, Rules, StatKey, StatusSet, StatusType, Weapon,
};

use crate::StageCtx;
use crate::assemble::{AssembledWeapon, ProgenitorBonus};
use crate::elements::{ElemOutcome, OrderKey, OrderedElem};
use crate::enemy::{
    ArmorStrips, InstanceClass, LayeredHit, Pools, ScaledEnemy, ScaledEnemyExt, TargetStateView,
};
use crate::resolve::BaseVector;
use crate::resolve::composition::{ConvResolved, ConvTo, TargetWeakness};
use crate::stats::StatVecF;
use crate::status::{CAP_UNBOUNDED, ProcSnapshot};

/// A stage adapter: JSON input of one vector case to its JSON output.
pub type StageFn = fn(&serde_json::Value) -> Result<serde_json::Value, StageError>;

/// Every stage the vectors may name: `&'static [(&'static str, fn(&serde_json::Value) -> Result<serde_json::Value,
/// StageError>)]` (work-breakdown.md T02a; [`StageFn`] is that function type), in engine.md §14 order. A later task
/// appends its entry here (module doc).
pub fn stage_registry() -> &'static [(&'static str, StageFn)] {
    &[
        ("base_vector", a_base_vector),
        ("combine_elements", a_combine_elements),
        ("ratios", a_ratios),
        ("quantize", a_quantize),
        ("crit_multiplier", a_crit_multiplier),
        ("crit_tiers", a_crit_tiers),
        ("crit_chance", a_crit_chance),
        ("doughty", a_doughty),
        ("part_factor", a_part_factor),
        ("status_chance", a_status_chance),
        ("proc_weights", a_proc_weights),
        ("multishot", a_multishot),
        ("np2_blend", a_np2_blend),
        ("effective_armor", a_effective_armor),
        ("armor_dr", a_armor_dr),
        ("instance_on_layer", a_instance_on_layer),
        ("route_layered", a_route_layered),
        ("dot_tick", a_dot_tick),
        ("philox", a_philox),
        ("rng_mech", a_rng_mech),
        ("mc_u", a_mc_u),
        ("draw", a_draw),
        ("capped_poisson", a_capped_poisson),
        ("summary", a_summary),
        ("oracle_compare", a_oracle_compare),
        // T08b (07 §14; CONTRACTS.md "T08b · Engine melee").
        ("melee_timing", crate::resolve::melee::stage_melee_timing),
        ("combo_gain", crate::resolve::melee::stage_combo_gain),
        ("heavy_hits", crate::resolve::melee::stage_heavy_hits),
        // T08a (06 §16; R-T09-1, CONTRACTS.md "Wave-1 follow-up fixes (engine)").
        ("schedule", crate::schedule::ranged::stage_schedule),
        // T13 (01 E-1.12, 02 E-2.8, 07 E-7.42; R-T09-5, CONTRACTS.md "T13 · Engine resolve").
        ("faction", crate::resolve::stages::stage_faction),
        ("zaw_assemble", crate::resolve::stages::stage_zaw_assemble),
        ("crit_factor", crate::resolve::stages::stage_crit_factor),
        // T14 (03 E-3.3, E-3.8; engine.md §14, CONTRACTS.md "T14").
        ("heat_strip", crate::status::heat::stage_heat_strip),
        // T15a (08 E-8.3, E-8.6, E-8.7, E-8.11, E-8.13, E-8.15b, 04 E-4.9, 06 E-6.16a; CONTRACTS.md "T15a"). One
        // `heat_strip_counter` entry (P3-5): T15a's adapter takes the steady (E-8.7) and the window (E-8.6) inputs.
        (
            "heat_strip_counter",
            crate::ev::steady::stage_heat_strip_counter,
        ),
        ("live_count", crate::ev::poisson::stage_live_count),
        ("dot_survival", crate::ev::dot::stage_dot_survival),
        ("cond_steady", crate::ev::cond_stacks::stage_cond_steady),
        ("sniper_combo", crate::ev::steady::stage_sniper_combo),
        ("steady_period", crate::ev::steady::stage_steady_period),
        // T16 (08 E-8.19, E-8.22; engine.md §14, R-T09-5, CONTRACTS.md "T16").
        ("parity_buckets", crate::mc::parity::stage_parity_buckets),
        ("mc_stats", crate::mc::summary::stage_mc_stats),
    ]
}

/// The adapter registered under `name`.
pub fn lookup(name: &str) -> Option<StageFn> {
    stage_registry()
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

/// Runs the stage `name` on `input` ([`StageError::UnknownStage`] when no adapter has that name).
pub fn run_stage(name: &str, input: &Value) -> Result<Value, StageError> {
    match lookup(name) {
        Some(f) => f(input),
        None => Err(StageError::UnknownStage(name.into())),
    }
}

/// Why a stage vector could not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageError {
    /// No stage of that name.
    UnknownStage(Box<str>),
    /// The input lacks a field or has the wrong type.
    BadInput(Box<str>),
    /// The stage rejected the input (out of its domain).
    Rejected(Box<str>),
}

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StageError::UnknownStage(s) => write!(f, "unknown stage {s:?}"),
            StageError::BadInput(s) => write!(f, "bad stage input: {s}"),
            StageError::Rejected(s) => write!(f, "stage rejected the input: {s}"),
        }
    }
}

impl std::error::Error for StageError {}

// ---------------------------------------------------------------------------------------------------------------
// JSON helpers

pub(crate) type R<T> = Result<T, StageError>;

pub(crate) fn bad(msg: impl Into<String>) -> StageError {
    StageError::BadInput(msg.into().into_boxed_str())
}

fn obj<'v>(v: &'v Value, what: &str) -> R<&'v Map<String, Value>> {
    v.as_object()
        .ok_or_else(|| bad(format!("{what}: expected an object")))
}

/// Rejects fields the adapter does not know; `$`-prefixed fields are the harness's.
pub(crate) fn only(v: &Value, what: &str, known: &[&str]) -> R<()> {
    for k in obj(v, what)?.keys() {
        if !k.starts_with('$') && !known.contains(&k.as_str()) {
            return Err(bad(format!(
                "{what}: unknown field {k:?} (known: {known:?})"
            )));
        }
    }
    Ok(())
}

fn parse_int_str(s: &str) -> Option<u64> {
    let s = s.trim().replace('_', "");
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

/// A JSON number, an integer string (`"0x…"`), or a non-finite number written `"inf"`, `"-inf"`, `"nan"`.
pub(crate) fn as_num(v: &Value, what: &str) -> R<f64> {
    match v {
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| bad(format!("{what}: not a number"))),
        Value::String(s) if s == "inf" => Ok(f64::INFINITY),
        Value::String(s) if s == "-inf" => Ok(f64::NEG_INFINITY),
        Value::String(s) if s == "nan" => Ok(f64::NAN),
        Value::String(s) => parse_int_str(s)
            .map(|x| x as f64)
            .ok_or_else(|| bad(format!("{what}: not a number: {s:?}"))),
        _ => Err(bad(format!("{what}: expected a number"))),
    }
}

pub(crate) fn as_u64(v: &Value, what: &str) -> R<u64> {
    match v {
        Value::Number(n) => n
            .as_u64()
            .ok_or_else(|| bad(format!("{what}: expected a non-negative integer"))),
        Value::String(s) => {
            parse_int_str(s).ok_or_else(|| bad(format!("{what}: not an integer: {s:?}")))
        }
        _ => Err(bad(format!("{what}: expected an integer"))),
    }
}

pub(crate) fn num(v: &Value, k: &str) -> R<f64> {
    match v.get(k) {
        Some(x) => as_num(x, k),
        None => Err(bad(format!("missing field {k:?}"))),
    }
}

pub(crate) fn num_or(v: &Value, k: &str, d: f64) -> R<f64> {
    match v.get(k) {
        Some(Value::Null) | None => Ok(d),
        Some(x) => as_num(x, k),
    }
}

pub(crate) fn bool_or(v: &Value, k: &str, d: bool) -> R<bool> {
    match v.get(k) {
        Some(Value::Null) | None => Ok(d),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(bad(format!("{k}: expected a boolean"))),
    }
}

fn u8_or(v: &Value, k: &str, d: u8) -> R<u8> {
    match v.get(k) {
        Some(Value::Null) | None => Ok(d),
        Some(x) => u8::try_from(as_u64(x, k)?).map_err(|_| bad(format!("{k}: out of range"))),
    }
}

pub(crate) fn str_field<'v>(v: &'v Value, k: &str) -> R<&'v str> {
    v.get(k)
        .and_then(Value::as_str)
        .ok_or_else(|| bad(format!("missing string field {k:?}")))
}

fn num_list(v: &Value, k: &str) -> R<Vec<f64>> {
    let a = v
        .get(k)
        .and_then(Value::as_array)
        .ok_or_else(|| bad(format!("missing list field {k:?}")))?;
    a.iter().map(|x| as_num(x, k)).collect()
}

fn dtype(s: &str) -> R<DamageType> {
    DamageType::from_str(s).map_err(|e| bad(e.to_string()))
}

fn stype(s: &str) -> R<StatusType> {
    StatusType::from_str(s).map_err(|e| bad(e.to_string()))
}

fn layer(s: &str) -> R<Layer> {
    Layer::from_str(s).map_err(|e| bad(e.to_string()))
}

/// A per-type object `{ "IMP": 1.0 }` read into a vector whose absent types are `d`.
fn dvec_from(x: Option<&Value>, what: &str, d: f64) -> R<DamageVec> {
    let mut out = [d; N_DT];
    if let Some(x) = x {
        for (t, val) in obj(x, what)? {
            out[dtype(t)?.index()] = as_num(val, t)?;
        }
    }
    Ok(out)
}

/// The per-type field `k` (absent field or type = 0).
fn dvec(v: &Value, k: &str) -> R<DamageVec> {
    dvec_from(v.get(k), k, 0.0)
}

fn type_set(v: &Value, k: &str) -> R<DamageTypeSet> {
    let mut s = DamageTypeSet::empty();
    if let Some(x) = v.get(k) {
        let a = x
            .as_array()
            .ok_or_else(|| bad(format!("{k}: expected a list of type ids")))?;
        for e in a {
            s |= DamageTypeSet::of(dtype(e.as_str().unwrap_or_default())?);
        }
    }
    Ok(s)
}

fn status_set(v: &Value, k: &str) -> R<StatusSet> {
    let mut s = StatusSet::empty();
    if let Some(x) = v.get(k) {
        let a = x
            .as_array()
            .ok_or_else(|| bad(format!("{k}: expected a list of status ids")))?;
        for e in a {
            s |= StatusSet::of(stype(e.as_str().unwrap_or_default())?);
        }
    }
    Ok(s)
}

/// A number output: non-finite values as the strings `"inf"`, `"-inf"`, `"nan"` (JSON has no infinity; the twins
/// write them `inf`, which the harness reads the same way).
pub(crate) fn num_out(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else if x.is_nan() {
        json!("nan")
    } else if x > 0.0 {
        json!("inf")
    } else {
        json!("-inf")
    }
}

fn pair_out(p: [f64; 2]) -> Value {
    json!([num_out(p[0]), num_out(p[1])])
}

/// Per-type output: the non-zero types.
fn dvec_out(d: &DamageVec) -> Value {
    let mut m = Map::new();
    for t in DamageType::ALL {
        let x = d[t.index()];
        if x != 0.0 {
            m.insert(t.name().to_owned(), json!(x));
        }
    }
    Value::Object(m)
}

/// The `$ctx` field the harness adds: the rules table and the compatibility flags.
pub(crate) fn ctx_parts(v: &Value) -> R<(Rules, CompatFlags)> {
    let c = v
        .get("$ctx")
        .ok_or_else(|| bad("missing \"$ctx\" (the harness adds the rules and compat flags)"))?;
    let rules: Rules = serde_json::from_value(c.get("rules").cloned().unwrap_or(Value::Null))
        .map_err(|e| bad(format!("$ctx.rules: {e}")))?;
    let mut flags = CompatFlags::empty();
    if let Some(list) = c.get("compat").and_then(Value::as_array) {
        for f in list {
            let name = f
                .as_str()
                .ok_or_else(|| bad("$ctx.compat: expected names"))?;
            flags |= CompatFlags::from_name(name)
                .ok_or_else(|| bad(format!("$ctx.compat: unknown flag {name}")))?;
        }
    }
    Ok((rules, flags))
}

/// `{ <stat registry row>: value }` into a stat vector (other slots 0, except `fire_mult`, whose neutral value is the
/// factor 1: ΠM_fr of 06 E-6.2, a `sum→(1+x)` row added by T19, CONTRACTS.md "T19").
fn stats_vec(v: &Value, k: &str) -> R<StatVecF> {
    let mut sv = StatVecF([0.0; wfd_model::N_STATS]);
    sv.0[StatKey::FireMult.index()] = 1.0;
    if let Some(x) = v.get(k) {
        for (name, val) in obj(x, k)? {
            let key =
                StatKey::parse(name).ok_or_else(|| bad(format!("{k}: unknown stat {name}")))?;
            sv.0[key.index()] = as_num(val, name)?;
        }
    }
    Ok(sv)
}

// ---------------------------------------------------------------------------------------------------------------
// 01: base vector, elements, ratios, quantization

/// `base_vector` (00 E-1): `{ weapon: <Weapon JSON>, attack: <index, default 0>, m_str: [per attack], progenitor:
/// { element, v }, stats: { <stat row>: value } }` → `{ b, total, b_ref, x }`.
fn a_base_vector(v: &Value) -> R<Value> {
    only(
        v,
        "base_vector",
        &["weapon", "attack", "m_str", "progenitor", "stats"],
    )?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let weapon: Weapon = serde_json::from_value(v.get("weapon").cloned().unwrap_or(Value::Null))
        .map_err(|e| bad(format!("weapon: {e}")))?;
    let i = usize::try_from(as_u64(v.get("attack").unwrap_or(&json!(0)), "attack")?)
        .map_err(|_| bad("attack: out of range"))?;
    let atk: Attack = weapon
        .attacks
        .get(i)
        .cloned()
        .ok_or_else(|| bad(format!("attack {i} not in the weapon")))?;
    let m_str = match v.get("m_str") {
        Some(_) => num_list(v, "m_str")?.into_iter().collect(),
        None => weapon.attacks.iter().map(|_| 1.0).collect(),
    };
    let progenitor = match v.get("progenitor") {
        Some(p) => Some(ProgenitorBonus {
            element: dtype(str_field(p, "element")?)?,
            v: num(p, "v")?,
        }),
        None => None,
    };
    let w = AssembledWeapon {
        id: Default::default(),
        weapon,
        progenitor,
        m_str,
    };
    let sv = stats_vec(v, "stats")?;
    let b = crate::resolve::base_vector(&ctx, &atk, &w, &sv);
    Ok(json!({ "b": dvec_out(&b.b), "total": b.total, "b_ref": b.b_ref, "x": dvec_out(&b.x) }))
}

/// Class rank of the innate group for `combine_elements` entries ([`OrderKey::class_rank`]: main slots 0-7, exilus 8,
/// weapon arcane and Incarnon perk 9, warframe arcane 10, then the innate group, then the non-combining additions;
/// the ranks after 10 follow that "then" order, and T06 aligns them with its constants).
const RANK_INNATE: u8 = 11;
/// Class rank of the non-combining additions (see [`RANK_INNATE`]).
const RANK_NON_COMBINING: u8 = 12;

/// `combine_elements` (01 §4.11, E-1.8): `{ entries: [ { slot: 0-7 | at: "exilus" | "arcane" | "incarnon" |
/// "frame_arcane" | "innate" | "non_combining", index: <slot index in the class>, sub: <sub-index>, type, v } ] }`
/// (any order; the adapter sorts by position) → `{ sums: { type: E_t }, combined: [secondary, …] (formation order),
/// from: [[a, b], …], types: [types with E_t ≠ 0] }`.
fn a_combine_elements(v: &Value) -> R<Value> {
    only(v, "combine_elements", &["entries"])?;
    let list = v
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("missing list field \"entries\""))?;
    let mut entries: Vec<OrderedElem> = Vec::with_capacity(list.len());
    for e in list {
        only(e, "entry", &["slot", "at", "sub", "index", "type", "v"])?;
        let (class_rank, slot_index) = match (e.get("slot"), e.get("at").and_then(Value::as_str)) {
            (Some(s), None) => (
                u8::try_from(as_u64(s, "slot")?).map_err(|_| bad("slot: out of range"))?,
                0,
            ),
            (None, Some(at)) => {
                let rank = match at {
                    "exilus" => 8,
                    "arcane" | "incarnon" => 9,
                    "frame_arcane" => 10,
                    "innate" => RANK_INNATE,
                    "non_combining" => RANK_NON_COMBINING,
                    _ => return Err(bad(format!("entry: unknown position {at:?}"))),
                };
                (rank, u8_or(e, "index", 0)?)
            }
            _ => return Err(bad("entry: give exactly one of \"slot\" and \"at\"")),
        };
        let key = OrderKey {
            class_rank,
            slot_index,
            sub_index: u8_or(e, "sub", 0)?,
        };
        entries.push((key, dtype(str_field(e, "type")?)?, num(e, "v")?));
    }
    entries.sort_by_key(|e| e.0);
    let out = crate::elements::combine(&entries);
    let combined: Vec<&str> = out.combined.iter().map(|c| c.result.name()).collect();
    let from: Vec<[&str; 2]> = out
        .combined
        .iter()
        .map(|c| [c.from[0].name(), c.from[1].name()])
        .collect();
    let types: Vec<&str> = DamageType::ALL
        .iter()
        .filter(|t| out.sums[t.index()] != 0.0)
        .map(|t| t.name())
        .collect();
    Ok(json!({ "sums": dvec_out(&out.sums), "combined": combined, "from": from, "types": types }))
}

/// `ratios` (00 E-2, 01 E-1.9): `{ b: { type: B'_t }, x: { type: X_t }, stats: { <stat row>: value }, stance_phys:
/// [S_IMP, S_PUN, S_SLA], elem: { type: E_t }, weakness: Σ target_weakness, conv: [ { from: [types] | "all", to:
/// type | "target_weakness", fraction } ], tw: { convert_to: type, element: type } }` → `{ r: { type: r_t } }`.
fn a_ratios(v: &Value) -> R<Value> {
    only(
        v,
        "ratios",
        &[
            "b",
            "x",
            "stats",
            "stance_phys",
            "elem",
            "weakness",
            "conv",
            "tw",
        ],
    )?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let b = dvec(v, "b")?;
    let x = dvec(v, "x")?;
    let total: f64 = b.iter().sum();
    let b_ref = total - x.iter().sum::<f64>();
    let base = BaseVector { b, total, b_ref, x };
    let sv = stats_vec(v, "stats")?;
    let stance_phys = match v.get("stance_phys") {
        Some(_) => <[f64; 3]>::try_from(num_list(v, "stance_phys")?)
            .map_err(|_| bad("stance_phys: three values"))?,
        None => [0.0; 3],
    };
    let el = ElemOutcome {
        sums: dvec(v, "elem")?,
        weakness: num_or(v, "weakness", 0.0)?,
        ..Default::default()
    };
    let mut conv = Vec::new();
    if let Some(list) = v.get("conv").and_then(Value::as_array) {
        for c in list {
            only(c, "conv", &["from", "to", "fraction"])?;
            let from = match c.get("from") {
                Some(Value::String(s)) if s == "all" => DamageTypeSet::all(),
                Some(Value::Array(_)) => type_set(c, "from")?,
                _ => return Err(bad("conv.from: \"all\" or a list of types")),
            };
            let to = match str_field(c, "to")? {
                "target_weakness" => ConvTo::TargetWeakness,
                t => ConvTo::Type(dtype(t)?),
            };
            conv.push(ConvResolved {
                from,
                to,
                fraction: num_or(c, "fraction", 1.0)?,
            });
        }
    }
    let tw = match v.get("tw") {
        Some(t) => TargetWeakness {
            convert_to: t
                .get("convert_to")
                .and_then(Value::as_str)
                .map(dtype)
                .transpose()?,
            element: t
                .get("element")
                .and_then(Value::as_str)
                .map(dtype)
                .transpose()?,
        },
        None => TargetWeakness::default(),
    };
    let r = crate::resolve::ratios(&ctx, &base, &sv, stance_phys, &el, &conv, &tw);
    Ok(json!({ "r": dvec_out(&r) }))
}

/// The 1/32 grid of 00 E-3, for the `q32` output (k/32 as the documents print it).
const Q_GRID: u8 = 32;

/// `quantize` (00 E-3): `{ r: { type: r_t } }` → `{ q: { type: q_t }, q32: { type: 32·q_t }, sum_q, sum_q32 }`.
fn a_quantize(v: &Value) -> R<Value> {
    only(v, "quantize", &["r"])?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let q = crate::resolve::quantize(&ctx, &dvec(v, "r")?);
    let sum: f64 = q.iter().sum();
    let grid = f64::from(Q_GRID);
    let q32: DamageVec = q.map(|x| x * grid);
    Ok(json!({ "q": dvec_out(&q), "q32": dvec_out(&q32), "sum_q": sum, "sum_q32": sum * grid }))
}

// ---------------------------------------------------------------------------------------------------------------
// 02: crit, body part, status, multishot

/// `crit_multiplier` (02 E-2.5): `{ cdm0, cd_base_add | cdm0_plus: [x_1, …], cdm0c, cd_rel, cd_abs, m_cdf }` →
/// `{ x, code, q, cdm }`; with `cdm0_plus` or `cdm0c` the adapter calls `crit_multiplier_terms`.
fn a_crit_multiplier(v: &Value) -> R<Value> {
    only(
        v,
        "crit_multiplier",
        &[
            "cdm0",
            "cd_base_add",
            "cdm0_plus",
            "cdm0c",
            "cd_rel",
            "cd_abs",
            "m_cdf",
        ],
    )?;
    let cdm0 = num(v, "cdm0")?;
    let cd_rel = num_or(v, "cd_rel", 0.0)?;
    let cd_abs = num_or(v, "cd_abs", 0.0)?;
    let m_cdf = num_or(v, "m_cdf", 1.0)?;
    let m = if v.get("cdm0_plus").is_some() || v.get("cdm0c").is_some() {
        let plus = match v.get("cdm0_plus") {
            Some(_) => num_list(v, "cdm0_plus")?,
            None => Vec::new(),
        };
        crate::resolve::crit_multiplier_terms(
            cdm0,
            &plus,
            num_or(v, "cdm0c", 0.0)?,
            cd_rel,
            cd_abs,
            m_cdf,
        )
    } else {
        crate::resolve::crit_multiplier(cdm0, num_or(v, "cd_base_add", 0.0)?, cd_rel, cd_abs, m_cdf)
    };
    Ok(json!({ "x": f64::from(m.x), "code": m.code, "q": m.q, "cdm": m.cdm }))
}

/// `crit_tiers` (02 E-2.7): `{ cc, p_vig, tier_add }` → `{ base, p: [3], p_k: { "<k>": P(k) }, mean, p_crit }`. The
/// tier factors c_k and E[c] of 02 E-2.8 are not computed here: they are T13's `crit_factor` stage (no frozen
/// function exists for E-2.8, so T13 registers it with the function; CONTRACTS.md T09, R-T09-5).
fn a_crit_tiers(v: &Value) -> R<Value> {
    only(v, "crit_tiers", &["cc", "p_vig", "tier_add"])?;
    let d = crate::resolve::crit_tiers(
        num(v, "cc")?,
        num_or(v, "p_vig", 0.0)?,
        u8_or(v, "tier_add", 0)?,
    );
    let mut p_k = Map::new();
    let mut p_crit = 0.0;
    for (j, p) in (0u32..).zip(d.p.iter()) {
        let k = d.base + j;
        if *p != 0.0 {
            p_k.insert(k.to_string(), json!(p));
        }
        if k >= 1 {
            p_crit += p;
        }
    }
    Ok(json!({ "base": d.base, "p": d.p, "p_k": p_k, "mean": d.mean, "p_crit": p_crit }))
}

/// `crit_chance` (02 E-2.4): `{ cc0, cc_base_add, cc_rel, cc_abs, cc_min, m_cc }` → `{ cc }`.
fn a_crit_chance(v: &Value) -> R<Value> {
    only(
        v,
        "crit_chance",
        &["cc0", "cc_base_add", "cc_rel", "cc_abs", "cc_min", "m_cc"],
    )?;
    let cc = crate::resolve::crit_chance(
        num(v, "cc0")?,
        num_or(v, "cc_base_add", 0.0)?,
        num_or(v, "cc_rel", 0.0)?,
        num_or(v, "cc_abs", 0.0)?,
        num_or(v, "cc_min", 0.0)?,
        num_or(v, "m_cc", 1.0)?,
    );
    Ok(json!({ "cc": cc }))
}

/// `doughty` (02 E-2.5a): `{ r_pun_share, sc_w, b_r }` → `{ doughty }`.
fn a_doughty(v: &Value) -> R<Value> {
    only(v, "doughty", &["r_pun_share", "sc_w", "b_r"])?;
    let d = crate::resolve::doughty(num(v, "r_pun_share")?, num(v, "sc_w")?, num(v, "b_r")?);
    Ok(json!({ "doughty": d }))
}

/// `part_factor` (02 E-2.10): `{ p, k_wp, wp, hs, m_son }` → `{ part }`.
fn a_part_factor(v: &Value) -> R<Value> {
    only(v, "part_factor", &["p", "k_wp", "wp", "hs", "m_son"])?;
    let part = crate::resolve::part_factor(
        num(v, "p")?,
        num_or(v, "k_wp", 1.0)?,
        num_or(v, "wp", 0.0)?,
        num_or(v, "hs", 0.0)?,
        num_or(v, "m_son", 1.0)?,
    );
    Ok(json!({ "part": part }))
}

/// `status_chance` (02 E-2.11): `{ sc0, sc_base_add, sc_rel, sc_abs, m_sc }` → `{ sc }`.
fn a_status_chance(v: &Value) -> R<Value> {
    only(
        v,
        "status_chance",
        &["sc0", "sc_base_add", "sc_rel", "sc_abs", "m_sc"],
    )?;
    let sc = crate::resolve::status_chance(
        num(v, "sc0")?,
        num_or(v, "sc_base_add", 0.0)?,
        num_or(v, "sc_rel", 0.0)?,
        num_or(v, "sc_abs", 0.0)?,
        num_or(v, "m_sc", 1.0)?,
    );
    Ok(json!({ "sc": sc }))
}

/// `proc_weights` (02 E-2.12, E-2.13): `{ q: { type: q_t }, immune: [status ids] }` → `{ w: { status: w_s } }`
/// (non-zero weights).
fn a_proc_weights(v: &Value) -> R<Value> {
    only(v, "proc_weights", &["q", "immune"])?;
    let w = crate::resolve::proc_weights(&dvec(v, "q")?, status_set(v, "immune")?);
    let mut m = Map::new();
    for s in StatusType::ALL {
        if w[s.index()] != 0.0 {
            m.insert(s.name().to_owned(), json!(w[s.index()]));
        }
    }
    Ok(json!({ "w": m }))
}

/// `multishot` (02 E-2.1): `{ ms0, ms_base_add, sum_ms, locked }` → `{ ms }`.
fn a_multishot(v: &Value) -> R<Value> {
    only(v, "multishot", &["ms0", "ms_base_add", "sum_ms", "locked"])?;
    let ms = crate::resolve::multishot(
        num(v, "ms0")?,
        num_or(v, "ms_base_add", 0.0)?,
        num_or(v, "sum_ms", 0.0)?,
        bool_or(v, "locked", false)?,
    );
    Ok(json!({ "ms": ms }))
}

// ---------------------------------------------------------------------------------------------------------------
// 05: enemy side

/// `np2_blend` (05 NP-2): `{ f1, f2, s }` (each rounded to f32) → `{ f }` (the f32 result as f64).
fn a_np2_blend(v: &Value) -> R<Value> {
    only(v, "np2_blend", &["f1", "f2", "s"])?;
    let f = crate::enemy::np2_blend(
        num(v, "f1")? as f32,
        num(v, "f2")? as f32,
        num(v, "s")? as f32,
    );
    Ok(json!({ "f": f64::from(f) }))
}

/// `effective_armor` (05 E-5.10): `{ a0, ability, aura, toggle, companion, flat (f_flat, default 1), points,
/// heat_strip, n_cor }` → `{ armor, dr }` (`dr` = DR(A_eff) through `armor_dr`).
fn a_effective_armor(v: &Value) -> R<Value> {
    only(
        v,
        "effective_armor",
        &[
            "a0",
            "ability",
            "aura",
            "toggle",
            "companion",
            "flat",
            "points",
            "heat_strip",
            "n_cor",
        ],
    )?;
    let strips = ArmorStrips {
        ability: num_or(v, "ability", 0.0)?,
        aura: num_or(v, "aura", 0.0)?,
        toggle: num_or(v, "toggle", 0.0)?,
        companion: num_or(v, "companion", 0.0)?,
        flat: num_or(v, "flat", 1.0)?,
        points: num_or(v, "points", 0.0)?,
    };
    let a = crate::enemy::effective_armor(
        num(v, "a0")?,
        &strips,
        num_or(v, "heat_strip", 0.0)?,
        u8_or(v, "n_cor", 0)?,
    );
    Ok(json!({ "armor": a, "dr": crate::enemy::armor_dr(a) }))
}

/// `armor_dr` (05 E-5.10): `{ a }` → `{ dr, factor }` (`factor` = 1 − DR, the arm_t of E-12).
fn a_armor_dr(v: &Value) -> R<Value> {
    only(v, "armor_dr", &["a"])?;
    let dr = crate::enemy::armor_dr(num(v, "a")?);
    Ok(json!({ "dr": dr, "factor": 1.0 - dr }))
}

fn dr_class(v: &Value, k: &str) -> R<DrClass> {
    match v.get(k) {
        None => Ok(DrClass::default()),
        Some(c) => {
            only(c, k, &["radial_or_melee", "non_melee", "radial"])?;
            Ok(DrClass {
                radial_or_melee: num_or(c, "radial_or_melee", 0.0)?,
                non_melee: num_or(c, "non_melee", 0.0)?,
                radial: num_or(c, "radial", 0.0)?,
            })
        }
    }
}

/// A [`ScaledEnemy`] from `{ pools: { OG, SH, HP }, armor0, phi: { <layer>: { type: φ } } | { type: φ } (every
/// layer), innate_dr: { <layer>: fraction }, status_dr, dr_class, dr_class_og, flags: [names], immune: [status ids],
/// guardian_aura, unique_dr (default true), shield_bypass: [types] }`; every other field takes its neutral value.
fn scaled_enemy(v: Option<&Value>) -> R<ScaledEnemy> {
    let empty = json!({});
    let v = v.unwrap_or(&empty);
    only(
        v,
        "enemy",
        &[
            "pools",
            "armor0",
            "phi",
            "innate_dr",
            "status_dr",
            "dr_class",
            "dr_class_og",
            "flags",
            "immune",
            "guardian_aura",
            "unique_dr",
            "shield_bypass",
        ],
    )?;
    let mut pools = [0.0; Layer::N];
    if let Some(p) = v.get("pools") {
        for (l, x) in obj(p, "pools")? {
            pools[layer(l)?.index()] = as_num(x, l)?;
        }
    }
    let mut phi = [[1.0; N_DT]; Layer::N];
    if let Some(p) = v.get("phi") {
        let m = obj(p, "phi")?;
        if m.keys().all(|k| Layer::from_str(k).is_ok()) {
            for (l, row) in m {
                phi[layer(l)?.index()] = dvec_from(Some(row), "phi", 1.0)?;
            }
        } else {
            phi = [dvec_from(Some(p), "phi", 1.0)?; Layer::N];
        }
    }
    let mut dr = [1.0; Layer::N];
    if let Some(p) = v.get("innate_dr") {
        for (l, x) in obj(p, "innate_dr")? {
            dr[layer(l)?.index()] = 1.0 - as_num(x, l)?;
        }
    }
    let mut flags = EnemyFlags::empty();
    if let Some(list) = v.get("flags").and_then(Value::as_array) {
        for f in list {
            let name = f.as_str().unwrap_or_default().to_uppercase();
            flags |= EnemyFlags::from_name(&name)
                .ok_or_else(|| bad(format!("enemy.flags: unknown flag {name}")))?;
        }
    }
    Ok(ScaledEnemy {
        enemy: Default::default(),
        level: 1,
        faction: Default::default(),
        pools,
        armor0: num_or(v, "armor0", 0.0)?,
        phi,
        caps: [CAP_UNBOUNDED; N_ST],
        caps_og: [CAP_UNBOUNDED; N_ST],
        immune: status_set(v, "immune")?,
        shield_bypass: type_set(v, "shield_bypass")?,
        dr,
        status_dr: num_or(v, "status_dr", 0.0)?,
        dr_class: dr_class(v, "dr_class")?,
        dr_class_og: dr_class(v, "dr_class_og")?,
        attenuation: None,
        special_dr: None,
        unique_dr: bool_or(v, "unique_dr", true)?,
        flags,
        guardian_aura: bool_or(v, "guardian_aura", false)?,
        parts: Default::default(),
        is_object: false,
        shield_regen_possible: false,
        ext: ScaledEnemyExt::default(),
    })
}

/// `instance_on_layer` (05 E-5.24, 00 E-12): `{ w: { type: W_t }, layer: "OG" | "SH" | "HP", enemy: <see
/// scaled_enemy>, state: { stacks: { status: n }, armor_eff, vuln: { type: V } (on `layer`; an absent field or type is
/// the neutral factor 1 of 05 E-5.19, as in `TargetStateView::default`), status_instance, part_dr, radial, melee: true
/// | false | null, tick, ms_att (default 1), adapt_res: { type }, shield_up } }` → `{ total, types: { type: D_t } }`
/// (`instance_on_layer` and `instance_on_layer_types`).
fn a_instance_on_layer(v: &Value) -> R<Value> {
    only(v, "instance_on_layer", &["w", "layer", "enemy", "state"])?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let w = dvec(v, "w")?;
    let l = layer(str_field(v, "layer")?)?;
    let en = scaled_enemy(v.get("enemy"))?;
    let empty = json!({});
    let s = v.get("state").unwrap_or(&empty);
    only(
        s,
        "state",
        &[
            "stacks",
            "armor_eff",
            "vuln",
            "status_instance",
            "part_dr",
            "radial",
            "melee",
            "tick",
            "ms_att",
            "adapt_res",
            "shield_up",
        ],
    )?;
    let mut stacks = [0u8; N_ST];
    if let Some(m) = s.get("stacks") {
        for (k, n) in obj(m, "stacks")? {
            stacks[stype(k)?.index()] =
                u8::try_from(as_u64(n, k)?).map_err(|_| bad("stacks: out of range"))?;
        }
    }
    // 05 E-5.19: V_ℓ,t is a factor, 1 without a vulnerability (the adapter convention "an omitted field takes the spec
    // default"; follow-up review of wave 1, harness defect of TV-05-11, -12, -26).
    let mut vuln = [[1.0; N_DT]; Layer::N];
    vuln[l.index()] = dvec_from(s.get("vuln"), "vuln", 1.0)?;
    let melee = match s.get("melee") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err(bad("state.melee: true, false or null")),
    };
    let st = TargetStateView {
        stacks,
        armor_eff: num_or(s, "armor_eff", 0.0)?,
        vuln,
        status_instance: bool_or(s, "status_instance", false)?,
        part_dr: num_or(s, "part_dr", 0.0)?,
        class: InstanceClass {
            radial: bool_or(s, "radial", false)?,
            melee,
            tick: bool_or(s, "tick", false)?,
            ms_att: num_or(s, "ms_att", 1.0)?,
        },
        adapt_res: dvec(s, "adapt_res")?,
        shield_up: bool_or(s, "shield_up", false)?,
    };
    let total = crate::enemy::instance_on_layer(&ctx, &w, l, &st, &en);
    let types = crate::enemy::instance_on_layer_types(&ctx, &w, l, &st, &en);
    Ok(json!({ "total": total, "types": dvec_out(&types) }))
}

/// `route_layered` (05 E-5.25, ST-9): `{ enemy: <see scaled_enemy; pools = the maxima>, pools: { og, sh, hp,
/// gate_until (µs) }, thresholds: [f], gate (default true), steps: [ { t, og, sh, hp_bypass, hp, gate_factor } ] }`
/// → `{ steps: [ { dealt: { OG, SH, HP }, discarded, gate_started, killed, og_broken, sh_broken } ], pools: { og,
/// sh, hp, gate_until } }`, routing the steps in order on one pool state.
fn a_route_layered(v: &Value) -> R<Value> {
    only(
        v,
        "route_layered",
        &["enemy", "pools", "thresholds", "gate", "steps"],
    )?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let en = scaled_enemy(v.get("enemy"))?;
    let p = v
        .get("pools")
        .ok_or_else(|| bad("missing field \"pools\""))?;
    only(p, "pools", &["og", "sh", "hp", "gate_until"])?;
    let mut pools = Pools {
        og: num_or(p, "og", 0.0)?,
        sh: num_or(p, "sh", 0.0)?,
        hp: num(p, "hp")?,
        gate_until: match p.get("gate_until") {
            None | Some(Value::Null) => None,
            Some(x) => Some(as_num(x, "gate_until")? as i64),
        },
        ..Default::default()
    };
    let thresholds = match v.get("thresholds") {
        Some(_) => num_list(v, "thresholds")?,
        None => Vec::new(),
    };
    let gate = bool_or(v, "gate", true)?;
    let steps = v
        .get("steps")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("missing list field \"steps\""))?;
    let mut outs = Vec::new();
    for s in steps {
        only(
            s,
            "step",
            &["t", "og", "sh", "hp_bypass", "hp", "gate_factor"],
        )?;
        let hit = LayeredHit {
            og: num_or(s, "og", 0.0)?,
            sh: num_or(s, "sh", 0.0)?,
            hp_bypass: num_or(s, "hp_bypass", 0.0)?,
            hp: num_or(s, "hp", 0.0)?,
            hp_by_type: [0.0; N_DT],
            gate_factor: num(s, "gate_factor")?,
        };
        let o = crate::enemy::route_layered(
            &ctx,
            &hit,
            &mut pools,
            num_or(s, "t", 0.0)?,
            &en,
            &thresholds,
            gate,
        );
        outs.push(json!({
            "dealt": {
                "OG": o.dealt[Layer::OG.index()],
                "SH": o.dealt[Layer::SH.index()],
                "HP": o.dealt[Layer::HP.index()],
            },
            "discarded": o.discarded,
            "gate_started": o.gate_started,
            "killed": o.killed,
            "og_broken": o.og_broken,
            "sh_broken": o.sh_broken,
        }));
    }
    Ok(json!({
        "steps": outs,
        "pools": { "og": pools.og, "sh": pools.sh, "hp": pools.hp, "gate_until": pools.gate_until },
    }))
}

// ---------------------------------------------------------------------------------------------------------------
// 03: DoT ticks

/// `dot_tick` (00 E-13, 03 E-3.5): `{ status, seed, elem_dot, f_tick, a_sd, a_sd_type, v_sd (default 1), m_og
/// (default 1), t_proc, ticks (default 6), plus_one (default true) }` → `{ tick, tick_og }` (`tick_og`: the tick on
/// overguard, × M_OG,p, 03 §9.4; added by T14, CONTRACTS.md "T14").
fn a_dot_tick(v: &Value) -> R<Value> {
    only(
        v,
        "dot_tick",
        &[
            "status",
            "seed",
            "elem_dot",
            "f_tick",
            "a_sd",
            "a_sd_type",
            "v_sd",
            "m_og",
            "t_proc",
            "ticks",
            "plus_one",
        ],
    )?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let ticks = match v.get("ticks") {
        None => 6,
        Some(t) => u32::try_from(as_u64(t, "ticks")?).map_err(|_| bad("ticks: out of range"))?,
    };
    let snap = ProcSnapshot {
        seed: num(v, "seed")?,
        elem_dot: num_or(v, "elem_dot", 0.0)?,
        f_tick: num_or(v, "f_tick", 0.0)?,
        a_sd: num_or(v, "a_sd", 0.0)?,
        a_sd_type: num_or(v, "a_sd_type", 0.0)?,
        v_sd: num_or(v, "v_sd", 1.0)?,
        m_og: num_or(v, "m_og", 1.0)?,
        t_proc: num_or(v, "t_proc", 0.0)?,
        ticks,
        mbd: 0.0,
        plus_one: bool_or(v, "plus_one", true)?,
    };
    let s = stype(str_field(v, "status")?)?;
    let tick = crate::status::dot_tick(&ctx, &snap, s);
    // `tick_og`: the same tick landing on overguard, × M_OG,p (03 §9.4; T14, TV-03-38).
    let tick_og = crate::status::dot::dot_tick_on_overguard(&ctx, &snap, s);
    Ok(json!({ "tick": tick, "tick_og": tick_og }))
}

// ---------------------------------------------------------------------------------------------------------------
// 08: random numbers, statistics

fn u32_words<const N: usize>(v: &Value, k: &str) -> R<[u32; N]> {
    let a = v
        .get(k)
        .and_then(Value::as_array)
        .ok_or_else(|| bad(format!("missing list field {k:?}")))?;
    if a.len() != N {
        return Err(bad(format!("{k}: expected {N} words")));
    }
    let mut out = [0u32; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = u32::try_from(as_u64(x, k)?).map_err(|_| bad(format!("{k}: word out of range")))?;
    }
    Ok(out)
}

/// `philox` (08 E-8.16): `{ ctr: [4 words], key: [2 words] }` → `{ out: [4 words] }`.
fn a_philox(v: &Value) -> R<Value> {
    only(v, "philox", &["ctr", "key"])?;
    let out = crate::mc::philox4x32_10(u32_words::<4>(v, "ctr")?, u32_words::<2>(v, "key")?);
    Ok(json!({ "out": out }))
}

/// `rng_mech` (08 E-8.16): `{ name }` → `{ id }` (FNV-1a 32-bit).
fn a_rng_mech(v: &Value) -> R<Value> {
    only(v, "rng_mech", &["name"])?;
    Ok(json!({ "id": crate::mc::rng_mech(str_field(v, "name")?) }))
}

/// `mc_u` (08 E-8.16 draw rule): `{ seed, run, anchor: [a, i, j], name, ordinal }` → `{ u }`, the uniform of draw
/// number `ordinal` of mechanic `rng_mech(name)` at `anchor` in run `run` of `seed`, through [`crate::mc::McRng`]
/// (block ordinal >> 1, half ordinal & 1). Integers may be `"0x…"`.
fn a_mc_u(v: &Value) -> R<Value> {
    only(v, "mc_u", &["seed", "run", "anchor", "name", "ordinal"])?;
    let field = |k: &str| as_u64(v.get(k).unwrap_or(&Value::Null), k);
    let a = v
        .get("anchor")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 3)
        .ok_or_else(|| bad("anchor: expected [a, i, j]"))?;
    let word = |i: usize, what: &str| as_u64(&a[i], what);
    let range = |what: &str| bad(format!("{what}: out of range"));
    let anchor = crate::mc::events::Anchor {
        a: u16::try_from(word(0, "anchor a")?).map_err(|_| range("anchor a"))?,
        i: u32::try_from(word(1, "anchor i")?).map_err(|_| range("anchor i"))?,
        j: u16::try_from(word(2, "anchor j")?).map_err(|_| range("anchor j"))?,
    };
    let run = u32::try_from(field("run")?).map_err(|_| range("run"))?;
    let ordinal = field("ordinal")?;
    let mech = crate::mc::keys::MechanicId(crate::mc::rng_mech(str_field(v, "name")?));
    let mut table = crate::mc::OrdinalTable::new();
    let mut rng = crate::mc::McRng::new(field("seed")?, run, &mut table);
    rng.set_anchor(anchor)
        .map_err(|e| StageError::Rejected(e.to_string().into_boxed_str()))?;
    let mut u = rng.next_u(mech);
    for _ in 0..ordinal {
        u = rng.next_u(mech);
    }
    rng.check()
        .map_err(|e| StageError::Rejected(e.to_string().into_boxed_str()))?;
    Ok(json!({ "u": u }))
}

/// `draw` (08 E-8.17): `{ kind: "bernoulli", u, p }` → `{ out: bool }`; `{ kind: "floor_bernoulli", u, x }`,
/// `{ kind: "categorical", u, w: [..] }`, `{ kind: "uniform_index", u, len }` → `{ out: integer }`.
fn a_draw(v: &Value) -> R<Value> {
    only(v, "draw", &["kind", "u", "p", "x", "w", "len"])?;
    let u = num(v, "u")?;
    let out = match str_field(v, "kind")? {
        "bernoulli" => json!(crate::mc::draw::bernoulli(u, num(v, "p")?)),
        "floor_bernoulli" => json!(crate::mc::draw::floor_bernoulli(u, num(v, "x")?)),
        "categorical" => json!(crate::mc::draw::categorical(u, &num_list(v, "w")?)),
        "uniform_index" => {
            let len = usize::try_from(as_u64(v.get("len").unwrap_or(&Value::Null), "len")?)
                .map_err(|_| bad("len: out of range"))?;
            json!(crate::mc::draw::uniform_index(u, len))
        }
        k => return Err(bad(format!("draw: unknown kind {k:?}"))),
    };
    Ok(json!({ "out": out }))
}

/// `capped_poisson` (08 E-8.3): `{ mu, cap }` (`cap` absent = no cap) → `{ mean }`.
fn a_capped_poisson(v: &Value) -> R<Value> {
    only(v, "capped_poisson", &["mu", "cap"])?;
    let cap = u8_or(v, "cap", CAP_UNBOUNDED)?;
    Ok(json!({ "mean": crate::ev::capped_poisson_mean(num(v, "mu")?, cap) }))
}

/// `summary` (08 E-8.19): `{ x: [values] }` → the `Summary` fields (`mean`, `sd`, `ci95`, `ci99`, `median`, `p5`,
/// `p25`, `p75`, `p95`, `min`, `max`; `sd` and the intervals absent for one run, non-finite values as `"inf"`).
fn a_summary(v: &Value) -> R<Value> {
    only(v, "summary", &["x"])?;
    let s = crate::mc::summary(&num_list(v, "x")?);
    let mut out = json!({
        "mean": num_out(s.mean), "median": num_out(s.median), "p5": num_out(s.p5), "p25": num_out(s.p25),
        "p75": num_out(s.p75), "p95": num_out(s.p95), "min": num_out(s.min), "max": num_out(s.max),
    });
    if let Some(sd) = s.sd {
        out["sd"] = num_out(sd);
    }
    if let Some(ci) = s.ci95 {
        out["ci95"] = pair_out(ci);
    }
    if let Some(ci) = s.ci99 {
        out["ci99"] = pair_out(ci);
    }
    Ok(out)
}

/// `oracle_compare` (08 E-8.25): `{ x: [oracle values], y: [our values], q (display quantum; default the DPS
/// quantum) }` → `{ pass, x_median, y_median, x_interval, y_interval }`.
fn a_oracle_compare(v: &Value) -> R<Value> {
    only(v, "oracle_compare", &["x", "y", "q"])?;
    let x = num_list(v, "x")?;
    let y = num_list(v, "y")?;
    let o = match v.get("q") {
        Some(_) => crate::mc::oracle_compare_q(&x, &y, num(v, "q")?),
        None => crate::mc::oracle_compare(&x, &y),
    };
    Ok(json!({
        "pass": o.pass,
        "x_median": num_out(o.x_median),
        "y_median": num_out(o.y_median),
        "x_interval": pair_out(o.x_interval),
        "y_interval": pair_out(o.y_interval),
    }))
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the helpers copy values; exact equality is the point
mod tests {
    use super::*;

    #[test]
    fn registry_names_are_unique() {
        let names: std::collections::BTreeSet<_> =
            stage_registry().iter().map(|(n, _)| *n).collect();
        assert_eq!(names.len(), stage_registry().len());
        assert!(lookup("no_such_stage").is_none());
    }

    #[test]
    fn registry_holds_the_frozen_stage_functions_of_engine_md_14() {
        // engine.md §14 "Stage names and the registry": the entries whose function exists in the frozen skeleton.
        let frozen = [
            "base_vector",
            "combine_elements",
            "ratios",
            "quantize",
            "crit_multiplier",
            "crit_tiers",
            "crit_chance",
            "doughty",
            "part_factor",
            "status_chance",
            "proc_weights",
            "multishot",
            "np2_blend",
            "effective_armor",
            "armor_dr",
            "instance_on_layer",
            "route_layered",
            "dot_tick",
            "philox",
            "rng_mech",
            "draw",
            "capped_poisson",
            "summary",
            "oracle_compare",
            "mc_u",
        ];
        // Later tasks append their entries (work-breakdown.md §2.2), so only membership is checked, not the count;
        // `registry_names_are_unique` keeps the list free of duplicates.
        for name in frozen {
            assert!(lookup(name).is_some(), "{name} is not registered");
        }
    }

    #[test]
    fn unknown_stage_and_bad_input_are_errors_not_panics() {
        // `faction` was the example of an unregistered stage until T13 registered it (CONTRACTS.md T13).
        assert_eq!(
            run_stage("no_such_stage", &json!({})),
            Err(StageError::UnknownStage("no_such_stage".into()))
        );
        for (stage, input) in [
            ("crit_multiplier", json!({ "cd_rel": 1.2 })),
            ("crit_multiplier", json!({ "cdm0": 2.0, "cd_rell": 1.2 })),
            ("philox", json!({ "ctr": [0, 0, 0], "key": [0, 0] })),
            ("quantize", json!({ "r": { "IMP": 0.3 } })),
            ("draw", json!({ "kind": "poisson", "u": 0.5 })),
            (
                "mc_u",
                json!({ "seed": 0, "run": 0, "anchor": [0, 0], "name": "crit_roll", "ordinal": 0 }),
            ),
            (
                "mc_u",
                json!({ "seed": 0, "run": 0, "anchor": [0, 0, 70000], "name": "crit_roll", "ordinal": 0 }),
            ),
            ("crit_tiers", json!({ "cc": 1.2, "cdm": 4.4 })),
            (
                "combine_elements",
                json!({ "entries": [ { "type": "HEA", "v": 0.9 } ] }),
            ),
        ] {
            assert!(
                matches!(run_stage(stage, &input), Err(StageError::BadInput(_))),
                "{stage} {input}"
            );
        }
    }

    #[test]
    fn json_helpers_read_hex_types_and_sets() {
        assert_eq!(parse_int_str("0xD2511F53"), Some(0xD251_1F53));
        assert_eq!(parse_int_str("1_000"), Some(1000));
        let v = json!({ "d": { "IMP": 1.75, "COR": 1.8 }, "s": ["IMP", "COR"] });
        let d = dvec(&v, "d").unwrap();
        assert_eq!(d[DamageType::COR.index()], 1.8);
        assert_eq!(d[DamageType::PUN.index()], 0.0);
        let s = status_set(&v, "s").unwrap();
        assert!(s.has(StatusType::IMP) && s.has(StatusType::COR) && !s.has(StatusType::SLA));
        assert!(dvec(&json!({ "d": { "XYZ": 1 } }), "d").is_err());
        assert_eq!(dvec_out(&d), json!({ "IMP": 1.75, "COR": 1.8 }));
    }

    #[test]
    fn ctx_reads_the_rules_and_compat_names() {
        let rules = serde_json::to_value(crate::test_support::mini_rules()).unwrap();
        let v = json!({ "$ctx": { "rules": rules, "compat": ["D001_QUANTIZATION_GRID"] } });
        let (_, flags) = ctx_parts(&v).unwrap();
        assert_eq!(flags, CompatFlags::D001_QUANTIZATION_GRID);
        let v = json!({ "$ctx": { "rules": v["$ctx"]["rules"], "compat": ["NO_SUCH_FLAG"] } });
        assert!(ctx_parts(&v).is_err());
    }

    #[test]
    fn scaled_enemy_reads_layers_and_defaults() {
        let e = scaled_enemy(Some(&json!({
            "pools": { "HP": 100.0 }, "armor0": 1355, "phi": { "IMP": 1.5 },
            "innate_dr": { "HP": 0.5 }, "flags": ["vip"],
        })))
        .unwrap();
        assert_eq!(e.pools[Layer::HP.index()], 100.0);
        assert_eq!(e.phi[Layer::SH.index()][DamageType::IMP.index()], 1.5);
        assert_eq!(e.phi[Layer::HP.index()][DamageType::PUN.index()], 1.0);
        assert_eq!(e.dr[Layer::HP.index()], 0.5);
        assert_eq!(e.dr[Layer::SH.index()], 1.0);
        assert!(e.flags.contains(EnemyFlags::VIP));
        let e = scaled_enemy(Some(&json!({ "phi": { "OG": { "VOI": 2.0 } } }))).unwrap();
        assert_eq!(e.phi[Layer::OG.index()][DamageType::VOI.index()], 2.0);
        assert_eq!(e.phi[Layer::HP.index()][DamageType::VOI.index()], 1.0);
    }

    #[test]
    fn base_vector_adapter_reads_a_fixture_weapon() {
        // The adapter builds the Attack and AssembledWeapon from a weapon record of the mini fixture; the stage body
        // is T13's, so the call reaches `todo!` (or, once T13 lands, returns a base vector).
        let weapons: Value = serde_json::from_str(include_str!(
            "../../../data/fixtures/mini/weapons/primary.json"
        ))
        .unwrap();
        let rules = serde_json::to_value(crate::test_support::mini_rules()).unwrap();
        let input = json!({ "weapon": weapons[0], "attack": 0, "$ctx": { "rules": rules } });
        match std::panic::catch_unwind(|| a_base_vector(&input)) {
            Ok(Ok(out)) => assert!(out.get("total").is_some()),
            Ok(Err(e)) => panic!("adapter rejected a fixture weapon: {e}"),
            Err(p) => {
                let msg = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                    .unwrap_or_default();
                assert!(msg.contains("not yet implemented"), "{msg}");
            }
        }
    }
}
