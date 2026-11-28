//! Shared code of `tests/spec_conformance.rs` and `tests/spec_vectors.rs` (engine.md §14, work-breakdown.md T09):
//! the twin files `tests/spec_vectors/nn.toml`, their cases, and the test-vector text of the topic documents.
//!
//! # Twin format
//!
//! ```toml
//! [vector."TV-02-01"]
//! source = "02 §9"                 # document and section of the vector (required)
//! title = "…"                      # the vector's heading (optional)
//! kind = "stage"                   # "stage" | "scenario" | "external" (required)
//! stage = "crit_multiplier"        # stage kind: the registry name (src/stage_registry.rs)
//! scenario = "scenarios/x.json"    # scenario kind: a CalcInput over data/fixtures/mini, relative to this directory
//! setup = "…"                      # the inputs in words, where no machine form exists yet
//! pending = "T13"                  # the task that makes the vector pass (engine.md §14 table)
//! executor = "T04: …"              # external kind: the task and test that run it
//! profile = "compat"               # "game" (default) | "compat" (every CompatFlags bit)
//! tolerance = { rel = 1e-9, abs = 0.0, exact = ["code", "q"] }
//! input = { … }                    # stage input of the implicit first case
//! expect = { … }                   # expected outputs of the implicit first case
//!
//! [[vector."TV-02-01".case]]       # further cases; every field above except source/title/case may be overridden
//! name = "row 2"
//! input = { … }
//! expect = { … }
//! ```
//!
//! Tolerances (`rel` default 1e-9, `abs` default 0): a number passes when |actual − expected| ≤ max(abs,
//! rel·|expected|); keys named in `exact` (f32 values such as Q, 02 §9) and integers compare exactly. Scenario
//! expectations are probe paths (engine.md §11.2) with numbers. Each expected number and string must occur in the
//! Markdown text of its vector (the transcription check of `spec_conformance.rs`).

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Documents with twin files: 00 (TV-00-01) and 01-09.
pub const DOCS: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

/// The id engine.md §14 gives the 00 §3.8 worked example (00 has no TV ids of its own).
pub const TV_00_01: &str = "TV-00-01";

/// Fields a vector may carry.
pub const VECTOR_FIELDS: &[&str] = &[
    "source",
    "title",
    "kind",
    "stage",
    "scenario",
    "setup",
    "pending",
    "executor",
    "profile",
    "tolerance",
    "note",
    "input",
    "expect",
    "case",
];

/// Fields a case may carry.
pub const CASE_FIELDS: &[&str] = &[
    "name",
    "kind",
    "stage",
    "scenario",
    "setup",
    "pending",
    "executor",
    "profile",
    "tolerance",
    "note",
    "input",
    "expect",
];

/// The workspace root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The directory of the twin files.
pub fn twin_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/spec_vectors")
}

/// The twin file of document `nn`.
pub fn twin_path(nn: u8) -> PathBuf {
    twin_dir().join(format!("{nn:02}.toml"))
}

/// The topic document `docs/mechanics/nn-*.md`.
pub fn doc_path(nn: u8) -> PathBuf {
    let dir = root().join("docs/mechanics");
    let prefix = format!("{nn:02}-");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".md"))
        })
        .collect();
    assert_eq!(found.len(), 1, "one docs/mechanics/{prefix}*.md: {found:?}");
    found.pop().unwrap()
}

// ---------------------------------------------------------------------------------------------------------------
// Twin files

/// One twin vector.
#[derive(Debug, Clone)]
pub struct Vector {
    /// `TV-nn-mm`.
    pub id: String,
    /// The document number nn.
    pub doc: u8,
    /// The vector's table (JSON form of the TOML).
    pub fields: Value,
}

/// One executable case of a vector (the vector's fields with the case's overrides).
#[derive(Debug, Clone)]
pub struct Case {
    /// `TV-nn-mm`.
    pub id: String,
    /// 0 = the vector's own `input`/`expect`, then the `[[case]]` entries from 1.
    pub index: usize,
    /// The case's name (or "#index").
    pub name: String,
    /// "stage" | "scenario" | "external".
    pub kind: String,
    /// Registry name of a stage case.
    pub stage: Option<String>,
    /// Scenario file of a scenario case.
    pub scenario: Option<String>,
    /// The task that makes the case pass.
    pub pending: Option<String>,
    /// The external executor.
    pub executor: Option<String>,
    /// "game" | "compat".
    pub profile: String,
    /// Tolerance table (may be `Null`).
    pub tolerance: Value,
    /// Stage input (object; `Null` = none).
    pub input: Value,
    /// Expected outputs.
    pub expect: Value,
}

impl Case {
    /// `TV-nn-mm[index name]`, for messages.
    pub fn label(&self) -> String {
        format!("{}[{} {}]", self.id, self.index, self.name)
    }
}

/// Reads one twin file into its vectors (in id order).
pub fn load_twin(nn: u8) -> Vec<Vector> {
    let path = twin_path(nn);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let table: toml::Table = toml::from_str(&text)
        .unwrap_or_else(|e| panic!("{} is not valid TOML: {e}", path.display()));
    let json = toml_to_json(toml::Value::Table(table));
    let mut out = Vec::new();
    for (k, _) in json.as_object().unwrap() {
        assert_eq!(
            k,
            "vector",
            "{}: only `vector` tables at the top level",
            path.display()
        );
    }
    if let Some(vs) = json.get("vector").and_then(Value::as_object) {
        for (id, fields) in vs {
            out.push(Vector {
                id: id.clone(),
                doc: nn,
                fields: fields.clone(),
            });
        }
    }
    out
}

/// TOML to JSON; a non-finite float (`inf`, `-inf`, `nan`) becomes the string `"inf"`, `"-inf"` or `"nan"`, the form
/// the stage adapters write for non-finite outputs (JSON has no infinity).
pub fn toml_to_json(v: toml::Value) -> Value {
    match v {
        toml::Value::String(s) => Value::String(s),
        toml::Value::Integer(i) => Value::from(i),
        toml::Value::Float(x) if x.is_finite() => Value::from(x),
        toml::Value::Float(x) => Value::String(non_finite_name(x).to_owned()),
        toml::Value::Boolean(b) => Value::Bool(b),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(a) => Value::Array(a.into_iter().map(toml_to_json).collect()),
        toml::Value::Table(t) => {
            Value::Object(t.into_iter().map(|(k, v)| (k, toml_to_json(v))).collect())
        }
    }
}

/// The string form of a non-finite number.
pub fn non_finite_name(x: f64) -> &'static str {
    if x.is_nan() {
        "nan"
    } else if x > 0.0 {
        "inf"
    } else {
        "-inf"
    }
}

/// A number of an expectation or an output: a JSON number, or the strings `"inf"`, `"-inf"`, `"nan"`.
pub fn as_number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => match s.as_str() {
            "inf" => Some(f64::INFINITY),
            "-inf" => Some(f64::NEG_INFINITY),
            "nan" => Some(f64::NAN),
            _ => None,
        },
        _ => None,
    }
}

/// Every twin vector of 00-09.
pub fn load_all() -> Vec<Vector> {
    DOCS.iter().flat_map(|&nn| load_twin(nn)).collect()
}

fn str_of(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_owned)
}

/// The cases of a vector: the vector's own `expect` (if any) and every `[[case]]`.
pub fn cases(v: &Vector) -> Vec<Case> {
    let f = &v.fields;
    let make = |index: usize, c: &Value| -> Case {
        let pick = |k: &str| str_of(c, k).or_else(|| str_of(f, k));
        let kind = pick("kind").unwrap_or_default();
        // An external case is run by its executor: it does not inherit the vector's `pending`.
        let pending = if kind == "external" {
            str_of(c, "pending")
        } else {
            pick("pending")
        };
        Case {
            id: v.id.clone(),
            index,
            name: str_of(c, "name").unwrap_or_else(|| format!("#{index}")),
            kind,
            stage: pick("stage"),
            scenario: pick("scenario"),
            pending,
            executor: pick("executor"),
            profile: pick("profile").unwrap_or_else(|| "game".to_owned()),
            tolerance: c
                .get("tolerance")
                .or_else(|| f.get("tolerance"))
                .cloned()
                .unwrap_or(Value::Null),
            input: c
                .get("input")
                .or_else(|| if index == 0 { None } else { f.get("input") })
                .cloned()
                .unwrap_or(Value::Null),
            expect: c.get("expect").cloned().unwrap_or(Value::Null),
        }
    };
    let mut out = Vec::new();
    if f.get("expect").is_some() {
        out.push(make(0, f));
    }
    if let Some(list) = f.get("case").and_then(Value::as_array) {
        for (i, c) in list.iter().enumerate() {
            out.push(make(i + 1, c));
        }
    }
    out
}

/// Every leaf of an expectation table with its dotted path (numbers, strings, booleans).
pub fn leaves(v: &Value) -> Vec<(String, Value)> {
    fn walk(path: &str, v: &Value, out: &mut Vec<(String, Value)>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}.{k}")
                    };
                    walk(&p, x, out);
                }
            }
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    walk(&format!("{path}[{i}]"), x, out);
                }
            }
            _ => out.push((path.to_owned(), v.clone())),
        }
    }
    let mut out = Vec::new();
    walk("", v, &mut out);
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Markdown

/// The test-vector text of one document: the ids it defines and the text of each.
#[derive(Debug, Clone)]
pub struct DocVectors {
    /// Document number.
    pub nn: u8,
    /// Ids in document order.
    pub ids: Vec<String>,
    /// id → the vector's text: its defining block plus every table row and paragraph of the section naming it.
    pub text: BTreeMap<String, String>,
}

fn is_id_at(s: &str, nn: u8) -> Option<String> {
    let prefix = format!("TV-{nn:02}-");
    let rest = s.strip_prefix(&prefix)?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.len() == 2 {
        Some(format!("{prefix}{digits}"))
    } else {
        None
    }
}

/// Every `TV-nn-mm` id mentioned in `text` (any document).
pub fn mentioned_ids(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("TV-") {
        let s = i + p;
        let t = &b[s + 3..];
        if t.len() >= 5
            && t[0].is_ascii_digit()
            && t[1].is_ascii_digit()
            && t[2] == b'-'
            && t[3].is_ascii_digit()
            && t[4].is_ascii_digit()
            && !t.get(5).is_some_and(u8::is_ascii_digit)
        {
            out.insert(text[s..s + 8].to_owned());
        }
        i = s + 3;
    }
    out
}

/// The test vectors of document `nn` (for 00: TV-00-01 = §3.8).
pub fn doc_vectors(nn: u8) -> DocVectors {
    let path = doc_path(nn);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let lines: Vec<&str> = text.lines().collect();
    if nn == 0 {
        let start = lines
            .iter()
            .position(|l| l.starts_with("### 3.8 "))
            .expect("00 §3.8 worked example");
        let end = (start + 1..lines.len())
            .find(|&i| lines[i].starts_with("## ") || lines[i].starts_with("### "))
            .unwrap_or(lines.len());
        let mut m = BTreeMap::new();
        m.insert(TV_00_01.to_owned(), lines[start..end].join("\n"));
        return DocVectors {
            nn,
            ids: vec![TV_00_01.to_owned()],
            text: m,
        };
    }
    let start = lines
        .iter()
        .position(|l| l.starts_with("## ") && l.to_lowercase().contains("test vectors"))
        .unwrap_or_else(|| panic!("{}: no \"## … Test vectors\" section", path.display()));
    let end = (start + 1..lines.len())
        .find(|&i| lines[i].starts_with("## "))
        .unwrap_or(lines.len());
    let sec = &lines[start..end];

    // Units: each table row; each paragraph of other lines (blank-line separated).
    let mut units: Vec<String> = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    for l in sec {
        if l.trim_start().starts_with('|') {
            if !para.is_empty() {
                units.push(para.join("\n"));
                para.clear();
            }
            units.push((*l).to_owned());
        } else if l.trim().is_empty() {
            if !para.is_empty() {
                units.push(para.join("\n"));
                para.clear();
            }
        } else {
            para.push(l);
        }
    }
    if !para.is_empty() {
        units.push(para.join("\n"));
    }

    // Defining blocks: a bold heading `**TV-nn-mm …` up to the next heading, or a table row `| TV-nn-mm |`.
    let mut ids = Vec::new();
    let mut block: BTreeMap<String, String> = BTreeMap::new();
    let mut i = 0;
    while i < sec.len() {
        let l = sec[i];
        if let Some(id) = l.strip_prefix("**").and_then(|r| is_id_at(r, nn)) {
            let mut j = i + 1;
            while j < sec.len()
                && !sec[j].starts_with("**TV-")
                && !sec[j].starts_with("## ")
                && !sec[j].starts_with("### ")
                && !sec[j].starts_with("---")
            {
                j += 1;
            }
            assert!(
                block.insert(id.clone(), sec[i..j].join("\n")).is_none(),
                "{id} defined twice"
            );
            ids.push(id);
            i = j;
            continue;
        }
        if let Some(id) = l
            .strip_prefix("| ")
            .and_then(|r| is_id_at(r, nn))
            .filter(|id| l[2 + id.len()..].trim_start().starts_with('|'))
        {
            assert!(
                block.insert(id.clone(), l.to_owned()).is_none(),
                "{id} defined twice"
            );
            ids.push(id);
        }
        i += 1;
    }
    let mut text_of = BTreeMap::new();
    for id in &ids {
        let mut t = block[id].clone();
        for u in &units {
            if mentioned_ids(u).contains(id) && !t.contains(u.as_str()) {
                t.push('\n');
                t.push_str(u);
            }
        }
        text_of.insert(id.clone(), t);
    }
    DocVectors {
        nn,
        ids,
        text: text_of,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Numbers in Markdown

/// Every number the text states, in every reading the transcription check accepts: the literal (a leading `-`/`−`
/// is a sign unless it follows a letter or digit), thousands separators removed (`11,496.26`) and each group alone,
/// `x %` as x/100, `a/b` of two integers as the quotient, every integer k as k/32 (k/16) when the text uses the
/// `(/32)` (`(/16)`) column notation, hexadecimal `0x…` as its value, `∞` as ±infinity.
pub fn numbers_in(text: &str) -> Vec<f64> {
    let s: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut ints: Vec<f64> = Vec::new();
    if text.contains('∞') {
        out.push(f64::INFINITY);
        out.push(f64::NEG_INFINITY);
    }
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if !c.is_ascii_digit() {
            i += 1;
            continue;
        }
        if i > 0 && (s[i - 1].is_ascii_digit() || s[i - 1] == '.') {
            i += 1;
            continue;
        }
        // hexadecimal
        if c == '0' && i + 1 < s.len() && (s[i + 1] == 'x' || s[i + 1] == 'X') {
            let mut j = i + 2;
            let mut h = String::new();
            while j < s.len() && (s[j].is_ascii_hexdigit() || s[j] == '_') {
                if s[j] != '_' {
                    h.push(s[j]);
                }
                j += 1;
            }
            if let Ok(v) = u64::from_str_radix(&h, 16) {
                out.push(v as f64);
            }
            i = j;
            continue;
        }
        let neg = i > 0
            && (s[i - 1] == '-' || s[i - 1] == '−')
            && (i < 2 || !(s[i - 2].is_alphanumeric() || s[i - 2] == '_'));
        let sign = if neg { -1.0 } else { 1.0 };
        // integer part with optional thousands groups
        let mut j = i;
        let mut lit = String::new();
        let mut groups: Vec<String> = Vec::new();
        let mut cur = String::new();
        while j < s.len() && s[j].is_ascii_digit() {
            cur.push(s[j]);
            j += 1;
        }
        while j < s.len()
            && s[j] == ','
            && (1..=3).all(|k| s.get(j + k).is_some_and(char::is_ascii_digit))
            && !s.get(j + 4).is_some_and(char::is_ascii_digit)
        {
            groups.push(cur.clone());
            cur = (1..=3).map(|k| s[j + k]).collect();
            j += 4;
        }
        groups.push(cur);
        lit.push_str(&groups.concat());
        // fraction
        let mut frac = String::new();
        if j + 1 < s.len() && s[j] == '.' && s[j + 1].is_ascii_digit() {
            j += 1;
            while j < s.len() && s[j].is_ascii_digit() {
                frac.push(s[j]);
                j += 1;
            }
        }
        // exponent
        let mut exp = String::new();
        if j < s.len() && (s[j] == 'e' || s[j] == 'E') {
            let mut k = j + 1;
            let mut e = String::new();
            if k < s.len() && (s[k] == '-' || s[k] == '−' || s[k] == '+') {
                e.push(if s[k] == '+' { '+' } else { '-' });
                k += 1;
            }
            let d0 = k;
            while k < s.len() && s[k].is_ascii_digit() {
                e.push(s[k]);
                k += 1;
            }
            if k > d0 {
                exp = e;
                j = k;
            }
        }
        let mut text_num = lit.clone();
        if !frac.is_empty() {
            text_num.push('.');
            text_num.push_str(&frac);
        }
        if !exp.is_empty() {
            text_num.push('e');
            text_num.push_str(&exp);
        }
        if let Ok(v) = text_num.parse::<f64>() {
            let v = sign * v;
            out.push(v);
            if frac.is_empty() && exp.is_empty() {
                ints.push(v);
            }
            // percent
            let mut k = j;
            while k < s.len() && s[k] == ' ' {
                k += 1;
            }
            if k < s.len() && s[k] == '%' {
                out.push(v / 100.0);
            }
            // a/b
            if frac.is_empty() && exp.is_empty() && j + 1 < s.len() && s[j] == '/' {
                let mut k = j + 1;
                let mut d = String::new();
                while k < s.len() && s[k].is_ascii_digit() {
                    d.push(s[k]);
                    k += 1;
                }
                if let Ok(den) = d.parse::<f64>()
                    && den != 0.0
                    && !(k < s.len() && s[k] == '.')
                {
                    out.push(v / den);
                }
            }
        }
        if groups.len() > 1 {
            for g in &groups {
                if let Ok(v) = g.parse::<f64>() {
                    out.push(v);
                }
            }
        }
        i = j;
    }
    for (marker, den) in [("(/32)", 32.0), ("(/16)", 16.0)] {
        if text.contains(marker) {
            for k in &ints {
                out.push(k / den);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_reads_the_spec_notations() {
        let n = numbers_in(
            "q: 2/32, 58/32; HP 73,621.375; −0.06 and E-2.5; 35 %; 8.435e-5; 0xD2511F53; q 6, 29 (/32)",
        );
        for x in [
            2.0 / 32.0,
            1.8125,
            73621.375,
            -0.06,
            2.5,
            0.35,
            8.435e-5,
            3_528_531_795.0,
            6.0 / 32.0,
            29.0 / 32.0,
            73.0,
            621.0,
        ] {
            assert!(n.contains(&x), "{x} not read from the text: {n:?}");
        }
        assert!(!n.contains(&-2.5), "the hyphen of E-2.5 is not a sign");
    }

    #[test]
    fn mentioned_ids_are_whole_ids() {
        let m = mentioned_ids("TV-01-01, TV-02-23 rows, TV-1-2, TV-03-100");
        assert_eq!(
            m.into_iter().collect::<Vec<_>>(),
            vec!["TV-01-01".to_owned(), "TV-02-23".to_owned()]
        );
    }
}
