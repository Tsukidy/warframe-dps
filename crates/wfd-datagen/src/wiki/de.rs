//! Deserialization helpers shared by the wire structs of the three sources (`wiki`, `pe`, `wfcd`; pipeline.md §4).
//!
//! - Lua has one table type, so an empty list arrives as `{}` (pipeline.md §4.1 "empty tables become `{}` and the typed
//!   wire struct resolves the ambiguity"): [`seq`] reads a list field from either.
//! - `math.huge` arrives as the string `"Infinity"` (§4.1): [`ext`] and [`opt_ext`] read numbers through
//!   `wfd_model::serde_util::ext_f64`.
//! - Unknown fields are kept in a `rest` map and counted in the report ([`Wire`], [`count_unknown`]), so a new
//!   upstream field is noticed; fields the pipeline knows and does not use are listed in [`Wire::KNOWN_UNUSED`] and
//!   kept in `rest` without being counted.

use crate::Report;
use serde::de::{self, Deserializer, IgnoredAny};
use serde::{Deserialize, de::DeserializeOwned};
use std::collections::BTreeMap;

/// The `rest` map of a wire struct: every field the struct does not name, as JSON.
pub type Rest = BTreeMap<Box<str>, serde_json::Value>;

/// A wire struct with a `rest` map.
pub trait Wire {
    /// The name the report counts its unknown fields under (`wiki:Weapon`, `pe:Upgrade`, …).
    const TYPE: &'static str;
    /// Upstream fields that are known and deliberately not typed (display-only, cosmetic, economy): kept in `rest`,
    /// not counted.
    const KNOWN_UNUSED: &'static [&'static str] = &[];
    /// The fields the struct does not name.
    fn rest(&self) -> &Rest;
    /// Counts the unknown fields of nested wire structs (attacks of a weapon, …).
    fn count_nested(&self, _report: &mut Report) {}
}

/// Counts the unknown fields of `records` (pipeline.md §4.1): every `rest` key not in [`Wire::KNOWN_UNUSED`].
pub fn count_unknown<'a, W: Wire + 'a>(
    report: &mut Report,
    records: impl IntoIterator<Item = &'a W>,
) {
    for r in records {
        for k in r.rest().keys() {
            if !W::KNOWN_UNUSED.contains(&&**k) {
                report.count_unknown_field(W::TYPE, k);
            }
        }
        r.count_nested(report);
    }
}

/// A list field that may arrive as an empty Lua table (`{}`) or as `null`: both read as an empty list.
pub fn seq<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SeqOrEmpty<T> {
        Seq(Vec<T>),
        Empty(BTreeMap<String, IgnoredAny>),
        Null(()),
    }
    match SeqOrEmpty::<T>::deserialize(d)? {
        SeqOrEmpty::Seq(v) => Ok(v),
        SeqOrEmpty::Empty(m) if m.is_empty() => Ok(Vec::new()),
        SeqOrEmpty::Null(()) => Ok(Vec::new()),
        SeqOrEmpty::Empty(_) => Err(de::Error::custom(
            "expected a list, found a table with keys",
        )),
    }
}

/// A list field that may arrive as a sparse Lua table (`{ [1] = "", [3] = "" }`, converted to the object
/// `{"1": "", "3": ""}`), as a list, as `{}` or as `null`: a sparse table becomes a list as long as its highest
/// index, with `T::default()` in the holes.
pub fn sparse_seq<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SeqOrMap<T> {
        Seq(Vec<T>),
        Map(BTreeMap<String, T>),
        Null(()),
    }
    match SeqOrMap::<T>::deserialize(d)? {
        SeqOrMap::Seq(v) => Ok(v),
        SeqOrMap::Null(()) => Ok(Vec::new()),
        SeqOrMap::Map(m) => {
            let mut out: Vec<T> = Vec::new();
            for (k, v) in m {
                let i: usize = k
                    .parse()
                    .ok()
                    .filter(|i| (1..=4096).contains(i))
                    .ok_or_else(|| {
                        de::Error::custom(format!("expected a list, found the key {k:?}"))
                    })?;
                if out.len() < i {
                    out.resize_with(i, T::default);
                }
                out[i - 1] = v;
            }
            Ok(out)
        }
    }
}

/// A list of strings that may arrive as one string (or as an empty table).
pub fn one_or_seq<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Box<str>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrSeq {
        One(Box<str>),
        Seq(#[serde(deserialize_with = "seq")] Vec<Box<str>>),
    }
    Ok(match OneOrSeq::deserialize(d)? {
        OneOrSeq::One(s) => vec![s],
        OneOrSeq::Seq(v) => v,
    })
}

/// A number that may be `math.huge` (`"Infinity"`, `"-Infinity"`).
pub fn ext<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    wfd_model::serde_util::ext_f64::deserialize(d)
}

/// An optional number that may be `math.huge`.
pub fn opt_ext<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    #[derive(Deserialize)]
    struct W(#[serde(deserialize_with = "ext")] f64);
    Ok(Option::<W>::deserialize(d)?.map(|w| w.0))
}

/// Deserializes one wire record from a JSON value, naming the record in the error.
pub fn from_value<T: DeserializeOwned>(
    file: &str,
    what: &str,
    v: &serde_json::Value,
) -> Result<T, crate::DatagenError> {
    T::deserialize(v).map_err(|e| crate::DatagenError::Parse {
        file: file.into(),
        detail: format!("{what}: {e}"),
    })
}

/// Rounds float32 noise of the Public Export (`0.050000001`, `10.000001`) to 6 significant digits (pipeline.md §4.2).
pub fn round6(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    format!("{x:.5e}").parse().unwrap_or(x)
}

/// A Public Export number, rounded with [`round6`].
pub fn pe_f64<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    Ok(round6(f64::deserialize(d)?))
}

/// An optional Public Export number, rounded with [`round6`].
pub fn pe_opt_f64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    Ok(Option::<f64>::deserialize(d)?.map(round6))
}

/// A list of Public Export numbers, each rounded with [`round6`].
pub fn pe_vec_f64<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f64>, D::Error> {
    Ok(Vec::<f64>::deserialize(d)?
        .into_iter()
        .map(round6)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Deserialize, Debug, PartialEq)]
    struct T {
        #[serde(default, deserialize_with = "seq")]
        list: Vec<u32>,
        #[serde(default, deserialize_with = "opt_ext")]
        x: Option<f64>,
    }

    #[test]
    fn empty_tables_read_as_empty_lists_and_infinity_as_infinite() {
        let t: T = serde_json::from_value(json!({ "list": {}, "x": "Infinity" })).unwrap();
        assert_eq!(
            t,
            T {
                list: vec![],
                x: Some(f64::INFINITY)
            }
        );
        let t: T = serde_json::from_value(json!({ "list": [1, 2], "x": -1.5 })).unwrap();
        assert_eq!(
            t,
            T {
                list: vec![1, 2],
                x: Some(-1.5)
            }
        );
        let t: T = serde_json::from_value(json!({})).unwrap();
        assert_eq!(
            t,
            T {
                list: vec![],
                x: None
            }
        );
        assert!(serde_json::from_value::<T>(json!({ "list": { "a": 1 } })).is_err());
        assert!(serde_json::from_value::<T>(json!({ "x": "lots" })).is_err());
    }

    #[test]
    fn sparse_tables_fill_their_holes() {
        #[derive(Deserialize)]
        struct S(#[serde(deserialize_with = "sparse_seq")] Vec<String>);
        let s: S = serde_json::from_value(json!({ "1": "a", "3": "c" })).unwrap();
        assert_eq!(s.0, ["a", "", "c"]);
        let s: S = serde_json::from_value(json!(["a"])).unwrap();
        assert_eq!(s.0, ["a"]);
        let s: S = serde_json::from_value(json!({})).unwrap();
        assert!(s.0.is_empty());
        assert!(serde_json::from_value::<S>(json!({ "x": "a" })).is_err());
    }

    #[test]
    fn float32_noise_rounds_to_six_digits() {
        assert_eq!(round6(0.050000001), 0.05);
        assert_eq!(round6(10.000001), 10.0);
        assert_eq!(round6(2.9999995), 3.0);
        assert_eq!(round6(0.0099999998), 0.01);
        assert_eq!(round6(0.016666), 0.016666);
        assert_eq!(round6(1234567.0), 1234570.0);
        assert_eq!(round6(0.0), 0.0);
    }
}
