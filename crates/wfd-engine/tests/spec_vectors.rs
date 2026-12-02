//! Execution of the spec test vectors (engine.md §14 step 3; work-breakdown.md T09).
//!
//! Every case of the twin files `tests/spec_vectors/nn.toml` (format: `spec_vectors/twin.rs`) is one of:
//!
//! - **stage**: the adapter of `src/stage_registry.rs` named by `stage` runs on `input` (plus the `$ctx` field with
//!   the mini fixture's rules and the compatibility flags of the case's profile) and its JSON output is compared with
//!   `expect` (a key `name[i]` reads element i of a list, a dotted key a nested field);
//! - **scenario**: the CalcInput file `scenario` over `data/fixtures/mini/` is resolved by `wfd-data` and each key of
//!   `expect` is a probe path (engine.md §11.2) read with `Engine::probe`;
//! - **external**: run by another crate's harness (09 by T04, TV-07-10/-12 by T18) or by the unit test it names (the
//!   TV-06 cases the `schedule` adapter cannot express, by T08a's tests); counted, not run here.
//!
//! A case with `pending = "Txx"` waits for that task (engine.md §14 assignment). [`non_pending_vectors_pass`] runs
//! every other case and prints the pending count per task (`cargo test -p wfd-engine --test spec_vectors --
//! --nocapture`); each task's pending cases run in its own ignored test (`cargo test -p wfd-engine --test
//! spec_vectors -- --ignored pending_t13`), which fails until all of them pass, so the implementing task removes the
//! `pending` lines it satisfies (and registers its stage adapters, `stage_registry.rs` module doc).

#[path = "spec_vectors/twin.rs"]
mod twin;

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Once, OnceLock};

use serde_json::{Map, Value};
use twin::Case;
use wfd_engine::stage_registry::{self, StageError};

/// Engine tasks that make vectors pass, each with an ignored runner below.
const RUNNERS: &[&str] = &[
    "T06", "T07", "T08a", "T08b", "T13", "T14", "T15a", "T15b", "T15c", "T16", "T16b", "T17",
    "T17v",
];

// ---------------------------------------------------------------------------------------------------------------
// Context

fn rules_json() -> &'static Value {
    static RULES: OnceLock<Value> = OnceLock::new();
    RULES.get_or_init(|| {
        let p = twin::root().join("data/fixtures/mini/rules.json");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str(&text).expect("rules.json is JSON")
    })
}

/// The `CompatFlags` names of a profile: none for `game`, every flag for `compat` (the oracle profile).
fn compat_names(profile: &str) -> Vec<Value> {
    if profile != "compat" {
        return Vec::new();
    }
    wfd_model::CompatFlags::all()
        .iter_names()
        .map(|(n, _)| Value::String(n.to_owned()))
        .collect()
}

fn stage_input(c: &Case) -> Value {
    let mut m = match &c.input {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    m.insert(
        "$ctx".to_owned(),
        serde_json::json!({ "rules": rules_json(), "compat": compat_names(&c.profile) }),
    );
    Value::Object(m)
}

/// Silences the panic messages of `todo!` bodies reached on purpose (pending cases, adapter checks); every other panic
/// prints as usual. Only a panic raised outside this file counts as such a body: the assertions of the runners below
/// quote the `todo!` text in their per-case failure lists, and those messages must still print.
fn quiet_todo_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !is_quiet_todo(
                &panic_text(info.payload()),
                info.location().map(|l| l.file()),
            ) {
                default(info);
            }
        }));
    });
}

/// A `todo!` panic of a skeleton body: its message is the `todo!` text and it was raised outside this test file.
fn is_quiet_todo(msg: &str, file: Option<&str>) -> bool {
    msg.contains("not yet implemented") && file.is_some_and(|f| !f.ends_with(THIS_FILE))
}

/// The tail of this file's path as `Location::file` reports it.
const THIS_FILE: &str = "spec_vectors.rs";

fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_else(|| "<non-string panic>".to_owned())
}

// ---------------------------------------------------------------------------------------------------------------
// Comparison

/// The tolerance of a case (twin format, `spec_vectors/twin.rs`): `rel` (default 1e-9) and `abs` (default 0) for
/// every number, `keys` with a per-key `abs` (a number) or `{ rel, abs }` for values printed to another precision,
/// `exact` (keys compared bit for bit: integers and binary32 values the document states exactly), and `mc` for Monte
/// Carlo means, whose bound is the standard error of the engine's own run, never a fixed number ([`mc_pass`]):
/// `"ci99"` (|e − x̄| ≤ 2.5758·SE, "the MC mean MUST lie within CI of e") or `"e824"` (08 E-8.24, adds 0.02·|x̄|).
#[derive(Debug, Clone)]
struct Tolerance {
    rel: f64,
    abs: f64,
    exact: Vec<String>,
    keys: Vec<(String, f64, f64)>,
    mc: Option<McTest>,
}

/// The Monte Carlo comparison of a case (`tolerance.mc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum McTest {
    /// |e − x̄| ≤ 2.5758293035489004·SE.
    Ci99,
    /// 08 E-8.24: |e − x̄| ≤ 2.5758293035489004·SE + 0.02·|x̄|.
    E824,
}

/// `key` names `path`: the whole path, a prefix of it ending at a segment boundary (`q32` names `q32.IMP`), a suffix
/// starting at one (`hit.k0.total`), its last segment, or that segment without its index (`k0` names `hit.k0[IMP]`).
/// A state selector (`@…`) is not part of the name.
fn key_names(key: &str, path: &str) -> bool {
    let name = path.split('@').next().unwrap_or(path);
    if key == path || key == name {
        return true;
    }
    if let Some(rest) = name.strip_prefix(key)
        && (rest.starts_with('.') || rest.starts_with('['))
    {
        return true;
    }
    if let Some(head) = name.strip_suffix(key)
        && head.ends_with('.')
    {
        return true;
    }
    let last = name.rsplit('.').next().unwrap_or(name);
    let base = last.split('[').next().unwrap_or(last);
    key == last || key == base
}

impl Tolerance {
    fn of(v: &Value) -> Tolerance {
        let rel = v.get("rel").and_then(Value::as_f64).unwrap_or(1e-9);
        let keys = v
            .get("keys")
            .and_then(Value::as_object)
            .map(|m| {
                m.iter()
                    .map(|(k, x)| match x.as_f64() {
                        Some(abs) => (k.clone(), rel, abs),
                        None => (
                            k.clone(),
                            x.get("rel").and_then(Value::as_f64).unwrap_or(rel),
                            x.get("abs").and_then(Value::as_f64).unwrap_or(0.0),
                        ),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Tolerance {
            rel,
            abs: v.get("abs").and_then(Value::as_f64).unwrap_or(0.0),
            exact: v
                .get("exact")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            keys,
            mc: match v.get("mc").and_then(Value::as_str) {
                Some("ci99") => Some(McTest::Ci99),
                Some("e824") => Some(McTest::E824),
                _ => None,
            },
        }
    }

    fn is_exact(&self, path: &str) -> bool {
        self.exact.iter().any(|k| key_names(k, path))
    }

    /// (rel, abs) for `path`: the first `keys` entry naming it, else the case's.
    fn bounds(&self, path: &str) -> (f64, f64) {
        self.keys
            .iter()
            .find(|(k, _, _)| key_names(k, path))
            .map_or((self.rel, self.abs), |(_, r, a)| (*r, *a))
    }
}

/// Numbers close enough: `exact` keys bit for bit, non-finite values by identity, otherwise |a − e| ≤ max(abs,
/// rel·|e|) with the key's bounds. An integral literal is not exact by itself: 05 §24 states f64 results to 1e-12
/// relative, and 2700·(1 − 0.8) is 539.9999999999999, not 540.
fn numbers_match(path: &str, e: &Value, a: f64, tol: &Tolerance) -> bool {
    let ev = twin::as_number(e).expect("a number");
    if !ev.is_finite() || !a.is_finite() {
        return ev.to_bits() == a.to_bits() || (ev.is_nan() && a.is_nan());
    }
    if tol.is_exact(path) {
        return ev.to_bits() == a.to_bits() || (ev == 0.0 && a == 0.0);
    }
    let (rel, abs) = tol.bounds(path);
    (a - ev).abs() <= abs.max(rel * ev.abs())
}

/// 08 E-8.24: the two-sided 99 % normal quantile.
const Z_99: f64 = 2.5758293035489004;

/// `e` (the value the document states) against the engine's Monte Carlo mean `mean` of standard error `se`: within the
/// 99 % interval (`Ci99`), or 08 E-8.24 (§12, `E824`): |e − x̄| ≤ 2.5758293035489004·SE + 0.02·|x̄|.
fn mc_pass(test: McTest, e: f64, mean: f64, se: f64) -> bool {
    let slack = match test {
        McTest::Ci99 => 0.0,
        McTest::E824 => 0.02 * mean.abs(),
    };
    (e - mean).abs() <= Z_99 * se + slack
}

/// Splits `a.b[2].c` into the segments `a`, `b`, `[2]`, `c`.
fn path_segments(key: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in key.split('.') {
        let mut rest = part;
        if let Some(i) = rest.find('[') {
            if i > 0 {
                out.push(rest[..i].to_owned());
            }
            rest = &rest[i..];
            while let Some(j) = rest.find(']') {
                out.push(rest[..=j].to_owned());
                rest = &rest[j + 1..];
            }
            if !rest.is_empty() {
                out.push(rest.to_owned());
            }
        } else {
            out.push(rest.to_owned());
        }
    }
    out
}

/// The value at `key` in `v`: a literal field first, else the path `a.b[2]`.
fn lookup<'v>(v: &'v Value, key: &str) -> Option<&'v Value> {
    if let Some(x) = v.get(key) {
        return Some(x);
    }
    let mut cur = v;
    for seg in path_segments(key) {
        cur = if let Some(idx) = seg.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            cur.get(idx.parse::<usize>().ok()?)?
        } else {
            cur.get(seg.as_str())?
        };
    }
    Some(cur)
}

/// Compares `expect` with `actual` (every expected leaf must be present and match; extra output is ignored).
fn compare(path: &str, expect: &Value, actual: &Value, tol: &Tolerance, out: &mut Vec<String>) {
    match expect {
        Value::Object(m) => {
            for (k, e) in m {
                let p = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                match lookup(actual, k) {
                    Some(a) => compare(&p, e, a, tol, out),
                    None => out.push(format!("{p}: missing from the output")),
                }
            }
        }
        Value::Array(es) => match actual.as_array() {
            Some(a) if a.len() == es.len() => {
                for (i, (e, x)) in es.iter().zip(a).enumerate() {
                    compare(&format!("{path}[{i}]"), e, x, tol, out);
                }
            }
            _ => out.push(format!("{path}: expected {expect}, got {actual}")),
        },
        e if twin::as_number(e).is_some() => match twin::as_number(actual) {
            Some(a) if numbers_match(path, e, a, tol) => {}
            _ => out.push(format!("{path}: expected {e}, got {actual}")),
        },
        e => {
            if e != actual {
                out.push(format!("{path}: expected {e}, got {actual}"));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Running

/// Runs one case; `Err` lists what did not match.
fn run_case(c: &Case) -> Result<(), String> {
    let tol = Tolerance::of(&c.tolerance);
    match c.kind.as_str() {
        "stage" => {
            let stage = c.stage.as_deref().ok_or("stage case without `stage`")?;
            let out = stage_registry::run_stage(stage, &stage_input(c)).map_err(|e| match e {
                StageError::UnknownStage(_) => format!(
                    "stage {stage:?} is not registered (src/stage_registry.rs; its task adds it)"
                ),
                e => e.to_string(),
            })?;
            let mut diffs = Vec::new();
            compare("", &c.expect, &out, &tol, &mut diffs);
            if diffs.is_empty() {
                Ok(())
            } else {
                Err(diffs.join("; "))
            }
        }
        "scenario" => run_scenario(c, &tol),
        "external" => Ok(()),
        k => Err(format!("unknown kind {k:?}")),
    }
}

fn run_scenario(c: &Case, tol: &Tolerance) -> Result<(), String> {
    let file = c.scenario.as_deref().ok_or(
        "scenario case without a scenario file (CONTRACTS.md T09 names the task that writes it)",
    )?;
    let path = twin::scenario_path(file);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut input: wfd_model::CalcInput =
        serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
    if c.profile == "compat" {
        input.scenario.profile = wfd_model::Profile::Compat(wfd_model::CompatFlags::all());
    }
    let gd = wfd_data::GameData::from_json_dir(&twin::root().join("data/fixtures/mini"))
        .map_err(|e| format!("mini fixture: {e}"))?;
    let (resolved, _) = gd
        .resolve(&input)
        .map_err(|m| format!("{file} does not resolve: {m:?}"))?;
    let engine = wfd_engine::Engine::new(gd.bundle());
    let probe = |p: &str| -> Result<f64, String> {
        let parsed = wfd_engine::ProbePath::parse(p).map_err(|e| e.to_string())?;
        engine
            .probe(&resolved.build, &resolved.scenario, &parsed)
            .map(|v| v.value)
            .map_err(|e| format!("{p}: {e}"))
    };
    let mut diffs = Vec::new();
    for (key, e) in c.expect.as_object().into_iter().flatten() {
        if let Some(test) = tol.mc {
            // `key` is the Monte Carlo mean x̄ of the engine's run, its sibling `se` the standard error; the expected
            // number is the value the mean must agree with (an EV value for E-8.24, an exact model for a CI check).
            let ev = twin::as_number(e).ok_or("an mc test expects numbers")?;
            let se_key = mc_se_key(key)
                .ok_or_else(|| format!("{key}: an mc test needs a `….mc.mean` probe"))?;
            match (probe(key), probe(&se_key)) {
                (Ok(mean), Ok(se)) if mc_pass(test, ev, mean, se) => {}
                (Ok(mean), Ok(se)) => diffs.push(format!(
                    "{key}: {test:?} fails: |{ev} − {mean}| with SE {se} (n_runs of the scenario)"
                )),
                (Err(err), _) | (_, Err(err)) => diffs.push(err),
            }
            continue;
        }
        match probe(key) {
            Ok(v) => {
                let a = if v.is_finite() {
                    serde_json::json!(v)
                } else {
                    Value::String(twin::non_finite_name(v).to_owned())
                };
                compare(key, e, &a, tol, &mut diffs);
            }
            Err(err) => diffs.push(err),
        }
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        Err(diffs.join("; "))
    }
}

/// The standard-error probe beside a Monte Carlo mean probe: `….mc.mean` → `….mc.se` (the state selector kept).
fn mc_se_key(key: &str) -> Option<String> {
    let (name, state) = match key.find('@') {
        Some(i) => (&key[..i], &key[i..]),
        None => (key, ""),
    };
    name.strip_suffix(".mc.mean")
        .map(|stem| format!("{stem}.mc.se{state}"))
}

fn all_cases() -> Vec<Case> {
    twin::load_all().iter().flat_map(twin::cases).collect()
}

/// Pending cases per task and external cases per executor task, for the report.
fn report(cases: &[Case]) -> String {
    let mut pending: BTreeMap<&str, (usize, std::collections::BTreeSet<&str>)> = BTreeMap::new();
    let mut external: BTreeMap<&str, usize> = BTreeMap::new();
    let mut run = 0;
    for c in cases {
        if c.kind == "external" {
            let task = c
                .executor
                .as_deref()
                .and_then(|e| e.split(':').next())
                .unwrap_or("?");
            *external.entry(task).or_default() += 1;
        } else if let Some(p) = &c.pending {
            let e = pending.entry(p.as_str()).or_default();
            e.0 += 1;
            e.1.insert(c.id.as_str());
        } else {
            run += 1;
        }
    }
    let mut s = format!(
        "spec vectors: {} cases of {} vectors; {run} run here",
        cases.len(),
        twin::load_all().len()
    );
    s.push_str("\npending per task (cases / vectors):");
    for (t, (n, v)) in &pending {
        s.push_str(&format!("\n  {t:5} {n:4} / {}", v.len()));
    }
    s.push_str("\nexternal (run by another crate):");
    for (t, n) in &external {
        s.push_str(&format!("\n  {t:5} {n:4}"));
    }
    s
}

#[test]
fn non_pending_vectors_pass() {
    quiet_todo_panics();
    let cases = all_cases();
    let mut failures = Vec::new();
    for c in cases
        .iter()
        .filter(|c| c.pending.is_none() && c.kind != "external")
    {
        match catch_unwind(AssertUnwindSafe(|| run_case(c))) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => failures.push(format!("{}: {e}", c.label())),
            Err(p) => failures.push(format!("{}: panicked: {}", c.label(), panic_text(&*p))),
        }
    }
    println!("{}", report(&cases));
    assert!(
        failures.is_empty(),
        "{} non-pending cases fail:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn pending_tasks_have_a_runner() {
    for c in all_cases() {
        if let Some(p) = &c.pending {
            assert!(
                RUNNERS.contains(&p.as_str()),
                "{}: pending {p} has no runner",
                c.label()
            );
        }
    }
}

/// Every stage case whose stage is registered reaches the stage function with its input: the adapter accepts the
/// transcription (a `todo!` panic of a skeleton body counts as reached; `BadInput` is a transcription error).
#[test]
fn registered_adapters_accept_every_case_of_their_stage() {
    quiet_todo_panics();
    let mut problems = Vec::new();
    let mut reached = 0;
    for c in all_cases().iter().filter(|c| c.kind == "stage") {
        let Some(stage) = c.stage.as_deref() else {
            continue;
        };
        if stage_registry::lookup(stage).is_none() {
            continue;
        }
        let input = stage_input(c);
        match catch_unwind(AssertUnwindSafe(|| {
            stage_registry::run_stage(stage, &input)
        })) {
            Ok(Ok(_)) | Ok(Err(StageError::Rejected(_))) => reached += 1,
            Ok(Err(e)) => problems.push(format!("{}: {e}", c.label())),
            Err(p) => {
                let msg = panic_text(&*p);
                if msg.contains("not yet implemented") {
                    reached += 1;
                } else {
                    problems.push(format!("{}: panicked: {msg}", c.label()));
                }
            }
        }
    }
    println!("{reached} stage cases reach their registered stage function");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(reached > 0);
}

/// Every scenario file deserializes into a `CalcInput`, and every stable key it names (`weapon`, `item`, `enemy`,
/// `buff`) is a key of the mini fixture (`data/fixtures/mini/stable_keys.json`): resolution is T04's, so this is the
/// part of "the file builds over the mini fixture" that can be checked now.
#[test]
fn scenario_files_are_calc_inputs_over_the_mini_fixture() {
    let keys: std::collections::BTreeSet<u64> = {
        let p = twin::root().join("data/fixtures/mini/stable_keys.json");
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        v.as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e.get(0).and_then(Value::as_u64))
            .collect()
    };
    fn walk(v: &Value, keys: &std::collections::BTreeSet<u64>, f: &str, bad: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    if matches!(k.as_str(), "weapon" | "item" | "enemy" | "buff")
                        && let Some(n) = x.as_u64()
                        && !keys.contains(&n)
                    {
                        bad.push(format!("{f}: {k} = {n} is not a key of the mini fixture"));
                    }
                    walk(x, keys, f, bad);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, keys, f, bad)),
            _ => {}
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut bad = Vec::new();
    for c in all_cases() {
        if let Some(f) = &c.scenario
            && seen.insert(f.clone())
        {
            let text = std::fs::read_to_string(twin::scenario_path(f))
                .unwrap_or_else(|e| panic!("{f}: {e}"));
            let _: wfd_model::CalcInput = serde_json::from_str(&text)
                .unwrap_or_else(|e| panic!("{f} is not a CalcInput: {e}"));
            walk(&serde_json::from_str(&text).unwrap(), &keys, f, &mut bad);
        }
    }
    println!("{} scenario files", seen.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(!seen.is_empty());
}

fn run_pending_of(task: &str) {
    quiet_todo_panics();
    let cases: Vec<Case> = all_cases()
        .into_iter()
        .filter(|c| c.pending.as_deref() == Some(task))
        .collect();
    let mut failures = Vec::new();
    for c in &cases {
        match catch_unwind(AssertUnwindSafe(|| run_case(c))) {
            Ok(Ok(())) => println!("now passes (remove its `pending`): {}", c.label()),
            Ok(Err(e)) => failures.push(format!("{}: {e}", c.label())),
            Err(p) => failures.push(format!("{}: panicked: {}", c.label(), panic_text(&*p))),
        }
    }
    println!(
        "{task}: {} pending cases, {} pass",
        cases.len(),
        cases.len() - failures.len()
    );
    assert!(
        failures.is_empty(),
        "{} of {} pending {task} cases fail:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

macro_rules! pending_runners {
    ($($name:ident => $task:literal),* $(,)?) => {
        $(
            #[test]
            #[ignore = $task]
            fn $name() {
                run_pending_of($task);
            }
        )*

        #[test]
        fn every_runner_task_is_listed() {
            let names: &[&str] = &[$($task),*];
            assert_eq!(names, RUNNERS);
        }
    };
}

pending_runners! {
    pending_t06 => "T06",
    pending_t07 => "T07",
    pending_t08a => "T08a",
    pending_t08b => "T08b",
    pending_t13 => "T13",
    pending_t14 => "T14",
    pending_t15a => "T15a",
    pending_t15b => "T15b",
    pending_t15c => "T15c",
    pending_t16 => "T16",
    pending_t16b => "T16b",
    pending_t17 => "T17",
    pending_t17v => "T17v",
}

// ---------------------------------------------------------------------------------------------------------------
// Harness self-tests

#[test]
fn compare_applies_relative_absolute_and_exact_tolerances() {
    let tol = Tolerance::of(&serde_json::json!({ "rel": 1e-9, "exact": ["q", "q32"] }));
    let mut d = Vec::new();
    compare(
        "",
        &serde_json::json!({ "cdm": 4.401074743270875, "q": 2.000488519668579, "code": 256, "q32": { "COR": 58 } }),
        &serde_json::json!({ "cdm": 4.401074743270876, "q": 2.000488519668579, "code": 256.0, "q32": { "COR": 58.0 }, "x": 1 }),
        &tol,
        &mut d,
    );
    assert!(d.is_empty(), "{d:?}");
    compare(
        "",
        &serde_json::json!({ "q": 2.000488519668579, "q32": { "COR": 58 } }),
        &serde_json::json!({ "q": 2.0004885196685794, "q32": { "COR": 58.000000001 } }),
        &tol,
        &mut d,
    );
    assert_eq!(
        d.len(),
        2,
        "exact keys (and the leaves under an exact prefix) differ by one ulp: {d:?}"
    );
    let mut d = Vec::new();
    let tol = Tolerance::of(&serde_json::json!({ "abs": 5e-7 }));
    compare(
        "",
        &serde_json::json!({ "w": 8.985156, "n": 3 }),
        &serde_json::json!({ "w": 8.98515625, "n": 3.0000001 }),
        &tol,
        &mut d,
    );
    assert!(d.is_empty(), "{d:?}");
    compare(
        "",
        &serde_json::json!({ "w": 8.985156 }),
        &serde_json::json!({ "w": 8.9851575 }),
        &tol,
        &mut d,
    );
    assert_eq!(d.len(), 1);
}

#[test]
fn an_integral_literal_is_compared_by_tolerance_unless_exact() {
    // 05 §24: f64 results within 1e-12 relative; A_eff = 2700·(1 − 0.8) is 539.9999999999999 in f64.
    let a0: f64 = 2700.0;
    let armor = a0 * (1.0 - 0.8);
    assert_ne!(armor.to_bits(), 540.0_f64.to_bits());
    let mut d = Vec::new();
    let tol = Tolerance::of(&serde_json::json!({ "rel": 1e-12 }));
    compare(
        "",
        &serde_json::json!({ "armor": 540 }),
        &serde_json::json!({ "armor": armor }),
        &tol,
        &mut d,
    );
    assert!(d.is_empty(), "{d:?}");
    let tol = Tolerance::of(&serde_json::json!({ "rel": 1e-12, "exact": ["armor"] }));
    compare(
        "",
        &serde_json::json!({ "armor": 540 }),
        &serde_json::json!({ "armor": armor }),
        &tol,
        &mut d,
    );
    assert_eq!(d.len(), 1);
}

#[test]
fn per_key_tolerances_follow_the_printed_precision() {
    let tol = Tolerance::of(&serde_json::json!({
        "rel": 1e-9, "keys": { "per_pellet": 5e-5, "attack[a].view[armor].e_c": { "abs": 5e-8 } }
    }));
    let mut d = Vec::new();
    compare(
        "",
        &serde_json::json!({ "attack[a].view[armor].per_pellet@stacks(COR=10,PUN=5)": 1106.3037, "attack[a].view[armor].e_c": 2.8705911, "attack[a].cc": 0.55 }),
        &serde_json::json!({ "attack[a].view[armor].per_pellet@stacks(COR=10,PUN=5)": 1106.30372, "attack[a].view[armor].e_c": 2.87059113, "attack[a].cc": 0.55 }),
        &tol,
        &mut d,
    );
    assert!(d.is_empty(), "{d:?}");
    compare(
        "",
        &serde_json::json!({ "attack[a].view[armor].e_c": 2.8705911, "attack[a].cc": 0.55 }),
        &serde_json::json!({ "attack[a].view[armor].e_c": 2.8705912, "attack[a].cc": 0.5500001 }),
        &tol,
        &mut d,
    );
    assert_eq!(d.len(), 2, "{d:?}");
}

#[test]
fn mc_tests_apply_the_se_bound_of_the_run() {
    // 08 §17 TV-08-20: EV 22,443.15 vs an MC mean 22,455.18 with SE 37.44 at 1000 runs: E-8.24 bound ≈ 546.
    assert!(mc_pass(McTest::E824, 22443.1508993, 22455.18, 37.44));
    assert!(!mc_pass(McTest::E824, 22443.1508993, 23100.0, 37.44));
    // 08 §17 TV-08-03: |1177.05 − 1174.89| = 2.16 ≤ 2.5758 × 1.8331 + 0.02 × 1174.89, and within 1.15 SE: ci99 too.
    assert!(mc_pass(McTest::E824, 1177.05, 1174.89, 1.8331));
    assert!(mc_pass(McTest::Ci99, 1177.05, 1174.89, 1.8331));
    assert!(!mc_pass(McTest::Ci99, 1177.05, 1170.0, 1.8331));
    // The SE term alone: a zero mean leaves 2.5758·SE.
    assert!(mc_pass(McTest::E824, 2.5, 0.0, 1.0) && !mc_pass(McTest::E824, 2.6, 0.0, 1.0));
    assert_eq!(
        mc_se_key("attack[normal_attack].view[armor].mc.mean").as_deref(),
        Some("attack[normal_attack].view[armor].mc.se")
    );
    assert_eq!(
        mc_se_key("attack[normal_attack].view[armor].dps_window"),
        None
    );
}

#[test]
fn compare_reads_indexed_and_nested_keys_and_infinity() {
    let tol = Tolerance::of(&Value::Null);
    let actual = serde_json::json!({
        "shots": [0.0, 0.5, 1.0], "reloads": [{ "start": 4.8, "end": 7.0 }], "p_k": { "1": 0.8 }, "p95": "inf",
        "steps": [{ "dealt": { "OG": 1000.0 }, "og_broken": true }], "types": ["COR"],
    });
    let mut d = Vec::new();
    compare(
        "",
        &serde_json::json!({
            "shots[2]": 1.0, "reloads[0].end": 7.0, "p_k": { "1": 0.8 }, "p95": "inf",
            "steps": [{ "dealt": { "OG": 1000 }, "og_broken": true }], "types": ["COR"],
        }),
        &actual,
        &tol,
        &mut d,
    );
    assert!(d.is_empty(), "{d:?}");
    compare(
        "",
        &serde_json::json!({ "shots[3]": 1.5, "types": ["COR", "HEA"], "p95": 1.0, "missing": 1 }),
        &actual,
        &tol,
        &mut d,
    );
    assert_eq!(d.len(), 4, "{d:?}");
}

#[test]
fn only_todo_panics_outside_this_file_are_silenced() {
    let here = std::panic::Location::caller().file();
    assert!(here.ends_with(THIS_FILE), "{here}");
    assert!(is_quiet_todo(
        "not yet implemented: T17",
        Some("crates/wfd-engine/src/probe.rs")
    ));
    // A runner's final assertion quotes the todo! text of its failing cases: it must print.
    assert!(!is_quiet_todo(
        "1 of 1 pending T07 cases fail:\nTV-05-01: panicked: not yet implemented: T17",
        Some(here)
    ));
    assert!(!is_quiet_todo(
        "index out of bounds",
        Some("crates/wfd-engine/src/probe.rs")
    ));
    assert!(!is_quiet_todo("not yet implemented", None));
}

#[test]
fn pending_report_counts_tasks_and_executors() {
    // Tasks with pending cases (T13's scenario cases without scenario files, awaiting the manager's ruling of
    // CONTRACTS.md "T13 · review fixes"; T17, which waits on the probe registry) and the external executors.
    let r = report(&all_cases());
    assert!(
        r.contains("T13") && r.contains("T17") && r.contains("T04") && r.contains("T18"),
        "{r}"
    );
}
