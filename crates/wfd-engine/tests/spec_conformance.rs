//! Transcription check of the spec test vectors (engine.md §14 step 2; work-breakdown.md T09): every `TV-nn-mm` id
//! of `docs/mechanics/nn-*.md` (01-09, read from the Markdown, plus `TV-00-01` for the 00 §3.8 worked example) has a
//! twin entry in `tests/spec_vectors/nn.toml` and vice versa, every twin entry is well formed, and every expected
//! number and string of a twin occurs in the Markdown text of its vector (`twin::numbers_in` lists the notations
//! read), so a transcription typo fails the build.

#[path = "spec_vectors/twin.rs"]
mod twin;

use std::collections::BTreeSet;

use serde_json::Value;
use twin::{CASE_FIELDS, DOCS, VECTOR_FIELDS};

/// Task ids a `pending` value may name (work-breakdown.md: the engine tasks that make vectors pass).
const ENGINE_TASKS: &[&str] = &[
    "T06", "T07", "T08a", "T08b", "T13", "T14", "T15a", "T15b", "T15c", "T16", "T17",
];

#[test]
fn every_document_id_has_a_twin_and_every_twin_a_document_id() {
    let mut total = 0;
    let mut problems = Vec::new();
    for nn in DOCS {
        let doc: BTreeSet<String> = twin::doc_vectors(nn).ids.into_iter().collect();
        let tw: BTreeSet<String> = twin::load_twin(nn).into_iter().map(|v| v.id).collect();
        for id in doc.difference(&tw) {
            problems.push(format!("{id}: in {nn:02}-*.md, no entry in {nn:02}.toml"));
        }
        for id in tw.difference(&doc) {
            problems.push(format!(
                "{id}: in {nn:02}.toml, not a vector of {nn:02}-*.md"
            ));
        }
        if nn > 0 {
            total += doc.len();
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    // The count is derived from the documents (323 ids in 01-09 on 2026-11-27, engine.md §14); printed for the log.
    println!("{total} TV ids in 01-09 plus TV-00-01, every one with a twin");
    assert!(total > 0);
}

#[test]
fn vector_ids_named_anywhere_in_the_spec_exist() {
    let defined: BTreeSet<String> = DOCS
        .iter()
        .flat_map(|&nn| twin::doc_vectors(nn).ids)
        .collect();
    let mut dangling = Vec::new();
    for nn in DOCS {
        let path = twin::doc_path(nn);
        let text = std::fs::read_to_string(&path).unwrap();
        for id in twin::mentioned_ids(&text) {
            let doc: u8 = id[3..5].parse().unwrap();
            if (1..=9).contains(&doc) && !defined.contains(&id) {
                dangling.push(format!(
                    "{}: names {id}, which no document defines",
                    path.display()
                ));
            }
        }
    }
    assert!(dangling.is_empty(), "{}", dangling.join("\n"));
}

fn check_tolerance(label: &str, t: &Value, problems: &mut Vec<String>) {
    let Some(m) = t.as_object() else {
        if !t.is_null() {
            problems.push(format!("{label}: tolerance is not a table"));
        }
        return;
    };
    for (k, v) in m {
        match k.as_str() {
            "rel" | "abs" if v.as_f64().is_some_and(|x| x >= 0.0) => {}
            "exact" if v.as_array().is_some_and(|a| a.iter().all(Value::is_string)) => {}
            _ => problems.push(format!("{label}: bad tolerance field {k} = {v}")),
        }
    }
}

#[test]
fn twin_entries_are_well_formed() {
    let mut problems = Vec::new();
    for v in twin::load_all() {
        let f = &v.fields;
        let Some(m) = f.as_object() else {
            problems.push(format!("{}: not a table", v.id));
            continue;
        };
        for k in m.keys() {
            if !VECTOR_FIELDS.contains(&k.as_str()) {
                problems.push(format!("{}: unknown field {k}", v.id));
            }
        }
        match f.get("source").and_then(Value::as_str) {
            Some(s) if s.starts_with(&format!("{:02} ", v.doc)) => {}
            s => problems.push(format!(
                "{}: source must start with \"{:02} \", is {s:?}",
                v.id, v.doc
            )),
        }
        if let Some(list) = f.get("case") {
            for c in list.as_array().into_iter().flatten() {
                for k in c.as_object().into_iter().flat_map(|m| m.keys()) {
                    if !CASE_FIELDS.contains(&k.as_str()) {
                        problems.push(format!("{}: case field {k} unknown", v.id));
                    }
                }
            }
        }
        let cases = twin::cases(&v);
        if cases.is_empty() {
            problems.push(format!("{}: no case with an `expect` table", v.id));
        }
        for c in &cases {
            let label = c.label();
            if !c.expect.is_object() || twin::leaves(&c.expect).is_empty() {
                problems.push(format!("{label}: `expect` must be a non-empty table"));
            }
            check_tolerance(&label, &c.tolerance, &mut problems);
            if !matches!(c.profile.as_str(), "game" | "compat") {
                problems.push(format!("{label}: profile {:?}", c.profile));
            }
            if let Some(p) = &c.pending
                && !ENGINE_TASKS.contains(&p.as_str())
            {
                problems.push(format!("{label}: pending {p:?} is not an engine task"));
            }
            match c.kind.as_str() {
                "stage" => {
                    if c.stage.is_none() {
                        problems.push(format!("{label}: stage case without `stage`"));
                    }
                    if !c.input.is_object() {
                        problems.push(format!("{label}: stage case without an `input` table"));
                    }
                }
                "scenario" => {
                    if c.scenario.is_none() && c.pending.is_none() {
                        problems.push(format!(
                            "{label}: a scenario case without a scenario file must be pending"
                        ));
                    }
                    for (k, x) in twin::leaves(&c.expect) {
                        if twin::as_number(&x).is_none() {
                            problems.push(format!("{label}: probe {k} expects a non-number {x}"));
                        }
                    }
                    if let Some(s) = &c.scenario
                        && !twin::twin_dir().join(s).is_file()
                    {
                        problems.push(format!("{label}: scenario file {s} does not exist"));
                    }
                }
                "external" => {
                    if c.executor.is_none() {
                        problems.push(format!("{label}: external case without `executor`"));
                    }
                    if c.pending.is_some() {
                        problems.push(format!(
                            "{label}: an external case is run by its executor, not pending here"
                        ));
                    }
                }
                k => problems.push(format!("{label}: kind {k:?}")),
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_expected_number_occurs_in_its_vector() {
    let mut problems = Vec::new();
    let mut checked = 0usize;
    for nn in DOCS {
        let doc = twin::doc_vectors(nn);
        for v in twin::load_twin(nn) {
            let Some(text) = doc.text.get(&v.id) else {
                continue; // reported by the id test
            };
            let numbers = twin::numbers_in(text);
            for c in twin::cases(&v) {
                for (path, x) in twin::leaves(&c.expect) {
                    checked += 1;
                    let missing = match &x {
                        // exact equality: the twin must state the number the text states (`numbers_in` lists the
                        // readings), so no tolerance applies
                        x if twin::as_number(x).is_some() => {
                            let e = twin::as_number(x).unwrap();
                            !numbers
                                .iter()
                                .any(|m| m.to_bits() == e.to_bits() || (*m == 0.0 && e == 0.0))
                        }
                        Value::String(s) => !text.contains(s.as_str()),
                        _ => false,
                    };
                    if missing {
                        problems.push(format!(
                            "{}: expected {path} = {x} does not occur in the text of {}",
                            c.label(),
                            v.id
                        ));
                    }
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} of {checked} expected values not found:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
