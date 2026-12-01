//! Wiki Lua modules in an mlua sandbox, converted to JSON (pipeline.md §4.1). Owner: T05.
//!
//! A port of the proof of concept of `DS:wiki` §9: `mlua` 0.12 (`lua51`, `vendored`, `send`) with only the `math`,
//! `string` and `table` libraries (no `io`, `os`, `package`, `debug`, `load`, `dofile`, `require` of the standard
//! library; also no `loadstring` and `loadfile`, which the Lua 5.1 base library that mlua always opens provides:
//! `loadfile` reads files from disk; CONTRACTS.md T02c request T02c-R7); stubs `mw.loadData(title)` and
//! `require(title)` that return an already-evaluated module of the batch (`DamageTypes/data` and `Stances/data` run
//! code at load; `Stances/data` with `addSharedCombos`), minimal `mw.site` and `mw.text`; the instruction and memory
//! limits of [`LuaLimits`]; and the table → JSON rules (keys exactly 1..n → array, other tables → object with string
//! keys, empty table → `{}`, integers stay integers). `math.huge` and `-math.huge` become the JSON strings
//! `"Infinity"` and `"-Infinity"` in the [`serde_json::Value`] (which cannot hold ±∞; pipeline.md §4.1 "written as the
//! string `"Infinity"`"); the typed wire structs read them as `f64::INFINITY` through `wfd_model::serde_util::ext_f64`.
//!
//! Each module of the batch is evaluated in a fresh Lua state with its own limits; a module it loads with
//! `mw.loadData`/`require` is evaluated in the same state on first use and shared by later loads (as Scribunto caches
//! `mw.loadData`). `print` is a no-op. Values the JSON form has no place for (functions, userdata, threads) become
//! the strings `"<function>"`, `"<userdata>"`, `"<thread>"`, as in the proof of concept; a table that contains itself
//! is an error.
//!
//! Time: the instruction limit counts VM instructions only, so work inside a C library function (a backtracking
//! `string.find`/`match`/`gsub` pattern) is not bounded by it. Each module therefore also has a wall-clock limit
//! ([`MAX_EVAL_TIME`]): the instruction hook checks it, and the module runs on its own thread, which is abandoned
//! when it is still busy at the limit (a C call cannot be interrupted); the module fails with its title, and the
//! abandoned thread keeps its state, bounded by the memory limit, until the C call returns or the process exits.

use crate::{DatagenError, WikiSource};
use mlua::{HookTriggers, Lua, LuaOptions, StdLib, Table, Value, VmState};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Longest wall-clock time one module may run (pipeline.md §4.1 "Modules are untrusted code"; the slowest real
/// module, `Stances/data`, evaluates in well under a second, and the 10^9-instruction limit takes a few seconds).
pub const MAX_EVAL_TIME: Duration = Duration::from_secs(60);

/// Stack of a sandbox thread (the Lua parser and the conversion recurse; the main thread's 8 MiB is the reference).
const SANDBOX_STACK: usize = 16 << 20;

/// Sandbox limits (pipeline.md §4.1): modules are untrusted code, and one that trips a limit fails the build with its
/// title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaLimits {
    /// The instruction hook runs every this many VM instructions (`set_hook`).
    pub hook_every: u32,
    /// Evaluation aborts after this many instructions in one module.
    pub max_instructions: u64,
    /// `Lua::set_memory_limit`, bytes.
    pub max_memory: usize,
}

impl Default for LuaLimits {
    /// The limits of pipeline.md §4.1: hook every 10^6 instructions, abort after 10^9, 256 MiB.
    fn default() -> Self {
        LuaLimits {
            hook_every: 1_000_000,
            max_instructions: 1_000_000_000,
            max_memory: 256 << 20,
        }
    }
}

/// The JSON string of `math.huge` (pipeline.md §4.1; `wfd_model::serde_util::ext_f64::INFINITY`).
pub const INFINITY: &str = wfd_model::serde_util::ext_f64::INFINITY;
/// The JSON string of `-math.huge`.
pub const NEG_INFINITY: &str = wfd_model::serde_util::ext_f64::NEG_INFINITY;

/// Deepest table nesting the conversion accepts (the deepest real module, `Stances/data`, nests 7 levels).
const MAX_DEPTH: usize = 64;

/// The registry table of the modules already evaluated in a state (title → value).
const LOADED: &str = "wfd_loaded";
/// The registry table of the modules being evaluated in a state (title → true), to report load cycles.
const LOADING: &str = "wfd_loading";

/// Evaluates a batch of wiki modules (in an order where every `mw.loadData`/`require` target precedes its user, or
/// resolving them on demand within the batch) and converts each module's return value to JSON. Returns title → value
/// for every source. A Lua error or a tripped limit is [`DatagenError::Lua`] with the module's title.
pub fn eval_wiki_modules(
    sources: &[WikiSource],
    limits: &LuaLimits,
) -> Result<BTreeMap<Box<str>, serde_json::Value>, DatagenError> {
    eval_wiki_modules_within(sources, limits, MAX_EVAL_TIME)
}

/// [`eval_wiki_modules`] with another wall-clock limit per module than [`MAX_EVAL_TIME`].
pub fn eval_wiki_modules_within(
    sources: &[WikiSource],
    limits: &LuaLimits,
    max_time: Duration,
) -> Result<BTreeMap<Box<str>, serde_json::Value>, DatagenError> {
    let texts: Arc<BTreeMap<Box<str>, Arc<str>>> = Arc::new(
        sources
            .iter()
            .map(|s| (s.title.clone(), Arc::<str>::from(s.text.as_str())))
            .collect(),
    );
    let mut out = BTreeMap::new();
    for s in sources {
        let value = eval_on_thread(&s.title, &texts, limits, max_time).map_err(|detail| {
            DatagenError::Lua {
                title: s.title.clone(),
                detail,
            }
        })?;
        out.insert(s.title.clone(), value);
    }
    Ok(out)
}

/// Evaluates one module on its own thread and waits at most `max_time` (plus a moment for the hook's own error).
fn eval_on_thread(
    title: &str,
    texts: &Arc<BTreeMap<Box<str>, Arc<str>>>,
    limits: &LuaLimits,
    max_time: Duration,
) -> Result<serde_json::Value, String> {
    let deadline = Instant::now() + max_time;
    let (tx, rx) = std::sync::mpsc::channel();
    let (t, texts, limits) = (title.to_owned(), Arc::clone(texts), *limits);
    std::thread::Builder::new()
        .name(format!("lua {title}"))
        .stack_size(SANDBOX_STACK)
        .spawn(move || {
            let r = eval_one(&t, &texts, &limits, deadline).map_err(|e| describe(&e));
            let _ = tx.send(r);
        })
        .map_err(|e| format!("cannot start the sandbox thread: {e}"))?;
    match rx.recv_timeout(max_time + Duration::from_millis(250)) {
        Ok(r) => r,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(format!(
            "time limit exceeded: still running after {max_time:?} inside a library call (the instruction limit \
             does not count it; the evaluation is abandoned)"
        )),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err("the sandbox thread stopped without a result".into())
        }
    }
}

/// Why a module failed: the Lua error, or the limit that tripped.
#[derive(Debug)]
enum EvalError {
    Lua(mlua::Error),
    Convert(String),
}

impl From<mlua::Error> for EvalError {
    fn from(e: mlua::Error) -> Self {
        EvalError::Lua(e)
    }
}

/// The detail text of [`DatagenError::Lua`]: the innermost Lua error (a callback error wraps the error of the module
/// that `require` evaluated), with "memory limit" named for an allocation failure.
fn describe(e: &EvalError) -> String {
    match e {
        EvalError::Convert(s) => s.clone(),
        EvalError::Lua(e) => {
            let mut inner = e;
            while let mlua::Error::CallbackError { cause, .. } = inner {
                inner = cause;
            }
            match inner {
                mlua::Error::MemoryError(m) => format!("memory limit exceeded ({m})"),
                other => other.to_string(),
            }
        }
    }
}

/// Evaluates one module in a fresh sandbox and converts its value.
fn eval_one(
    title: &str,
    texts: &Arc<BTreeMap<Box<str>, Arc<str>>>,
    limits: &LuaLimits,
    deadline: Instant,
) -> Result<serde_json::Value, EvalError> {
    let lua = sandbox(texts, limits, deadline)?;
    let value = load_module(&lua, texts, title)?;
    // The conversion runs no Lua code; lift the limits so a large module's tables do not trip them while being read.
    lua.remove_hook();
    to_json(&value, &mut Vec::new())
}

/// A Lua 5.1 state with `math`, `string`, `table`, the base library without its loaders, the `mw`/`require` stubs and
/// the limits.
fn sandbox(
    texts: &Arc<BTreeMap<Box<str>, Arc<str>>>,
    limits: &LuaLimits,
    deadline: Instant,
) -> mlua::Result<Lua> {
    let lua = Lua::new_with(
        StdLib::MATH | StdLib::STRING | StdLib::TABLE,
        LuaOptions::default(),
    )?;
    let g = lua.globals();
    for name in ["load", "loadstring", "loadfile", "dofile"] {
        g.raw_set(name, Value::Nil)?;
    }
    g.raw_set("print", lua.create_function(|_, ()| Ok(()))?)?;
    lua.set_named_registry_value(LOADED, lua.create_table()?)?;
    lua.set_named_registry_value(LOADING, lua.create_table()?)?;

    let loader = {
        let texts = Arc::clone(texts);
        lua.create_function(move |lua, title: String| load_module(lua, &texts, &title))?
    };
    g.raw_set("require", loader.clone())?;
    let mw = lua.create_table()?;
    mw.raw_set("loadData", loader)?;
    let site = lua.create_table()?;
    let namespaces = lua.create_table()?;
    for (id, name) in [(0, ""), (828, "Module")] {
        let ns = lua.create_table()?;
        ns.raw_set("id", id)?;
        ns.raw_set("name", name)?;
        ns.raw_set("canonicalName", name)?;
        namespaces.raw_set(id, ns)?;
    }
    site.raw_set("namespaces", namespaces)?;
    site.raw_set("server", "https://wiki.warframe.com")?;
    site.raw_set("siteName", "WARFRAME Wiki")?;
    mw.raw_set("site", site)?;
    let text: Table = lua.load(MW_TEXT).set_name("=mw.text stub").eval()?;
    mw.raw_set("text", text)?;
    g.raw_set("mw", mw)?;

    let count = Arc::new(AtomicU64::new(0));
    let (every, max) = (limits.hook_every.max(1), limits.max_instructions);
    lua.set_hook(
        HookTriggers::new().every_nth_instruction(every),
        move |_, _| {
            let n = count.fetch_add(u64::from(every), Ordering::Relaxed) + u64::from(every);
            if n > max {
                Err(mlua::Error::runtime(format!(
                    "instruction limit exceeded: more than {max} VM instructions"
                )))
            } else if Instant::now() > deadline {
                Err(mlua::Error::runtime(
                    "time limit exceeded: the module ran past its wall-clock limit",
                ))
            } else {
                Ok(VmState::Continue)
            }
        },
    )?;
    lua.set_memory_limit(limits.max_memory)?;
    Ok(lua)
}

/// `mw.text` with the two helpers data modules use: `trim` and `split` (plain separator).
const MW_TEXT: &str = r#"
local text = {}
function text.trim(s) return (string.gsub(s, '^%s*(.-)%s*$', '%1')) end
function text.split(s, sep)
  local out, i = {}, 1
  if sep == nil or sep == '' then
    for c in string.gmatch(s, '.') do out[#out + 1] = c end
    return out
  end
  while true do
    local a, b = string.find(s, sep, i, true)
    if a == nil then out[#out + 1] = string.sub(s, i) return out end
    out[#out + 1] = string.sub(s, i, a - 1)
    i = b + 1
  end
end
return text
"#;

/// `mw.loadData(title)` / `require(title)`: the value of a module of the batch, evaluated in this state on first use.
/// A title outside the batch is an error naming it (never a file search); `Module:` is implied.
fn load_module(
    lua: &Lua,
    texts: &BTreeMap<Box<str>, Arc<str>>,
    title: &str,
) -> mlua::Result<Value> {
    let full = if title.starts_with("Module:") {
        title.to_owned()
    } else {
        format!("Module:{title}")
    };
    let loaded: Table = lua.named_registry_value(LOADED)?;
    let cached: Value = loaded.raw_get(full.as_str())?;
    if !cached.is_nil() {
        return Ok(cached);
    }
    let Some(text) = texts.get(full.as_str()) else {
        return Err(mlua::Error::runtime(format!(
            "module {full} is not in the batch (mw.loadData/require load only the modules being evaluated)"
        )));
    };
    let loading: Table = lua.named_registry_value(LOADING)?;
    if loading.raw_get::<bool>(full.as_str()).unwrap_or(false) {
        return Err(mlua::Error::runtime(format!("module {full} loads itself")));
    }
    loading.raw_set(full.as_str(), true)?;
    let value: Value = lua.load(&**text).set_name(format!("={full}")).eval()?;
    loading.raw_set(full.as_str(), Value::Nil)?;
    // Scribunto's mw.loadData of a module that returns nothing is an error; store `false` only to mark it loaded.
    let stored = if value.is_nil() {
        Value::Boolean(false)
    } else {
        value.clone()
    };
    loaded.raw_set(full.as_str(), stored)?;
    Ok(value)
}

/// Lua value → JSON (pipeline.md §4.1). `ancestors` holds the tables being converted, to reject a table that contains
/// itself (a table shared by two branches is converted twice, which is what the data means).
fn to_json(
    v: &Value,
    ancestors: &mut Vec<*const std::ffi::c_void>,
) -> Result<serde_json::Value, EvalError> {
    use serde_json::Value as J;
    Ok(match v {
        Value::Nil => J::Null,
        Value::Boolean(b) => J::Bool(*b),
        Value::Integer(i) => J::from(*i),
        Value::Number(x) => number(*x),
        Value::String(s) => J::String(s.to_string_lossy()),
        Value::Table(t) => table_to_json(t, ancestors)?,
        Value::Function(_) => J::String("<function>".into()),
        Value::Thread(_) => J::String("<thread>".into()),
        Value::Error(e) => J::String(format!("<error: {e}>")),
        _ => J::String("<userdata>".into()),
    })
}

/// A Lua number: integral values within ±2^53 as JSON integers, ±∞ as the strings of [`INFINITY`] and
/// [`NEG_INFINITY`], NaN as `"NaN"`.
fn number(x: f64) -> serde_json::Value {
    const EXACT: f64 = 9_007_199_254_740_992.0; // 2^53
    if x.is_nan() {
        serde_json::Value::String("NaN".into())
    } else if x == f64::INFINITY {
        serde_json::Value::String(INFINITY.into())
    } else if x == f64::NEG_INFINITY {
        serde_json::Value::String(NEG_INFINITY.into())
    } else if x.fract() == 0.0 && x.abs() <= EXACT {
        serde_json::Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(serde_json::Value::Null, serde_json::Value::Number)
    }
}

/// A table key as an integer index (for the array test) when it is a positive integral number.
fn index_of(k: &Value) -> Option<u64> {
    match k {
        Value::Integer(i) if *i >= 1 => Some(*i as u64),
        Value::Number(x) if *x >= 1.0 && x.fract() == 0.0 && *x <= 9.0e15 => Some(*x as u64),
        _ => None,
    }
}

/// A table key as an object key: strings as they are, numbers in their JSON form, booleans as `"true"`/`"false"`.
fn key_string(k: &Value) -> Result<String, EvalError> {
    Ok(match k {
        Value::String(s) => s.to_string_lossy(),
        Value::Integer(i) => i.to_string(),
        Value::Number(x) => number(*x).to_string().trim_matches('"').to_owned(),
        Value::Boolean(b) => b.to_string(),
        other => {
            return Err(EvalError::Convert(format!(
                "a table key of type {} has no JSON form",
                other.type_name()
            )));
        }
    })
}

fn table_to_json(
    t: &Table,
    ancestors: &mut Vec<*const std::ffi::c_void>,
) -> Result<serde_json::Value, EvalError> {
    let ptr = t.to_pointer();
    if ancestors.contains(&ptr) {
        return Err(EvalError::Convert("a table contains itself".into()));
    }
    if ancestors.len() >= MAX_DEPTH {
        return Err(EvalError::Convert(format!(
            "tables nest deeper than {MAX_DEPTH} levels"
        )));
    }
    let mut entries: Vec<(Value, Value)> = Vec::new();
    for pair in t.pairs::<Value, Value>() {
        entries.push(pair?);
    }
    ancestors.push(ptr);
    let out = if entries.is_empty() {
        serde_json::Value::Object(serde_json::Map::new())
    } else if let Some(order) = array_order(&entries) {
        let mut items = Vec::with_capacity(entries.len());
        for i in order {
            items.push(to_json(&entries[i].1, ancestors)?);
        }
        serde_json::Value::Array(items)
    } else {
        let mut keyed: Vec<(String, &Value)> = Vec::with_capacity(entries.len());
        for (k, v) in &entries {
            keyed.push((key_string(k)?, v));
        }
        keyed.sort_by(|a, b| a.0.cmp(&b.0));
        let mut map = serde_json::Map::new();
        for (k, v) in keyed {
            if map.contains_key(&k) {
                return Err(EvalError::Convert(format!(
                    "two keys of one table have the JSON form {k:?}"
                )));
            }
            let j = to_json(v, ancestors)?;
            map.insert(k, j);
        }
        serde_json::Value::Object(map)
    };
    ancestors.pop();
    Ok(out)
}

/// When the keys are exactly 1..n: the entry positions in key order.
fn array_order(entries: &[(Value, Value)]) -> Option<Vec<usize>> {
    let n = entries.len();
    let mut slots = vec![usize::MAX; n];
    for (pos, (k, _)) in entries.iter().enumerate() {
        let i = index_of(k)?;
        let i = usize::try_from(i).ok()?.checked_sub(1)?;
        if i >= n || slots[i] != usize::MAX {
            return None;
        }
        slots[i] = pos;
    }
    Some(slots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::pipeline_md;
    use serde_json::json;

    fn module(title: &str, text: &str) -> WikiSource {
        WikiSource {
            title: title.into(),
            revid: 1,
            text: text.into(),
        }
    }

    /// The limit of the pipeline.md §4.1 bullet "Modules are untrusted code: instruction limit via `set_hook` every
    /// 10^6 instructions, abort after 10^9; memory limit `Lua::set_memory_limit(256 MiB)`".
    #[test]
    fn default_limits_are_those_of_pipeline_md() {
        let md = pipeline_md();
        // The whole bullet: its first line and the indented continuation lines.
        let (_, from) = md
            .split_once("- Modules are untrusted code")
            .expect("the §4.1 limits bullet");
        let line: String = from
            .lines()
            .take_while(|l| !l.trim_start().starts_with("- ") && !l.trim().is_empty())
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" ");
        let line = line.as_str();
        let num = |re: &str| -> u64 {
            let caps = regex::Regex::new(re)
                .unwrap()
                .captures(line)
                .unwrap_or_else(|| panic!("`{re}` in: {line}"));
            caps[1].parse().unwrap()
        };
        let hook = 10u64.pow(num(r"every 10\^(\d+) instructions") as u32);
        let max = 10u64.pow(num(r"abort after 10\^(\d+)") as u32);
        let mem = num(r"set_memory_limit\((\d+) MiB\)") << 20;
        let l = LuaLimits::default();
        assert_eq!(
            (
                u64::from(l.hook_every),
                l.max_instructions,
                l.max_memory as u64
            ),
            (hook, max, mem)
        );
    }

    #[test]
    fn tables_convert_to_json() {
        let src = module(
            "Module:T",
            "return { List = { 'a', 'b' }, Map = { x = 1, y = 2.5 }, Empty = {}, Inf = math.huge, \
             NegInf = -math.huge, Holes = { [1] = 1, [3] = 3 } }",
        );
        let out = eval_wiki_modules(&[src], &LuaLimits::default()).unwrap();
        // `serde_json::Value` cannot hold ±∞: `math.huge` is the string "Infinity", its JSON output form (§4.1) and
        // the readable form of `serde_util::ext_f64`.
        assert_eq!(
            out["Module:T"],
            json!({ "List": ["a", "b"], "Map": { "x": 1, "y": 2.5 }, "Empty": {}, "Inf": "Infinity",
                    "NegInf": "-Infinity", "Holes": { "1": 1, "3": 3 } })
        );
    }

    #[test]
    fn load_data_and_require_resolve_within_the_batch() {
        let a = module("Module:A", "return { n = 2 }");
        let b = module(
            "Module:B",
            "local a = mw.loadData('Module:A') local r = require('Module:A') return { m = a.n + r.n }",
        );
        let out = eval_wiki_modules(&[b, a], &LuaLimits::default()).unwrap();
        assert_eq!(out["Module:B"], json!({ "m": 4 }));
    }

    /// The standard-library entry points of pipeline.md §4.1 are absent, and so are `loadstring` and `loadfile` of the
    /// Lua 5.1 base library (`loadfile` reads a file from disk, and its parse error would echo the file's text). The
    /// check is by `type()`, so a present function cannot pass by failing for another reason (`dofile('x')` raises
    /// for a missing file too).
    #[test]
    fn sandbox_has_no_io_os_package_or_load() {
        let absent = [
            "io",
            "os",
            "package",
            "debug",
            "load",
            "loadstring",
            "loadfile",
            "dofile",
        ];
        let code = format!(
            "return {{ {} }}",
            absent
                .iter()
                .map(|g| format!("{g} = type({g})"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let out =
            eval_wiki_modules(&[module("Module:Probe", &code)], &LuaLimits::default()).unwrap();
        let expected: serde_json::Map<String, serde_json::Value> = absent
            .iter()
            .map(|g| (g.to_string(), json!("nil")))
            .collect();
        assert_eq!(out["Module:Probe"], serde_json::Value::Object(expected));
        // `require` is the batch stub: an unknown title is an error with the module's title, never a file search.
        for code in [
            "return require('Module:Missing')",
            "return mw.loadData('Module:Missing')",
        ] {
            let err = eval_wiki_modules(&[module("Module:Evil", code)], &LuaLimits::default())
                .unwrap_err();
            assert!(
                matches!(&err, DatagenError::Lua { title, .. } if &**title == "Module:Evil"),
                "{code}: {err}"
            );
        }
    }

    /// Integral numbers become JSON integers, fractions stay floats; a table reachable twice is converted twice; a
    /// table that contains itself, a syntax error and a runtime error fail with the module's title.
    #[test]
    fn numbers_shared_tables_and_errors() {
        let out = eval_wiki_modules(
            &[module(
                "Module:N",
                "local t = { 1 } print('ignored') return { a = 2.0, b = 0.5, c = 2^53, d = t, e = t, f = { [2.5] = 1, [true] = 2 } }",
            )],
            &LuaLimits::default(),
        )
        .unwrap();
        assert_eq!(
            out["Module:N"],
            json!({ "a": 2, "b": 0.5, "c": 9007199254740992i64, "d": [1], "e": [1], "f": { "2.5": 1, "true": 2 } })
        );
        assert!(out["Module:N"]["a"].is_i64());
        for code in [
            "local t = {} t.self = t return t",
            "return {",
            "error('boom')",
            "return require('Module:Loop')",
        ] {
            let loop_ = module("Module:Loop", "return require('Module:Loop')");
            let err =
                eval_wiki_modules(&[module("Module:Bad", code), loop_], &LuaLimits::default())
                    .unwrap_err();
            assert!(
                matches!(&err, DatagenError::Lua { title, .. } if &**title == "Module:Bad"),
                "{code}: {err}"
            );
        }
        // `Module:` is implied, as in Scribunto; the stubs of `mw.site` and `mw.text` answer.
        let out = eval_wiki_modules(
            &[
                module("Module:A", "return { n = 1 }"),
                module(
                    "Module:B",
                    "return { a = require('A').n, ns = mw.site.namespaces[828].name, t = mw.text.trim('  x '), \
                     s = mw.text.split('a,b', ',') }",
                ),
            ],
            &LuaLimits::default(),
        )
        .unwrap();
        assert_eq!(
            out["Module:B"],
            json!({ "a": 1, "ns": "Module", "t": "x", "s": ["a", "b"] })
        );
    }

    /// Each limit trips on its own (the other one set high) and the error names the module and the limit.
    #[test]
    fn limits_trip_with_the_module_title() {
        let instructions = LuaLimits {
            hook_every: 1_000,
            max_instructions: 100_000,
            ..LuaLimits::default()
        };
        let memory = LuaLimits {
            max_memory: 1 << 20,
            ..LuaLimits::default()
        };
        for (code, limits, name) in [
            ("while true do end", instructions, "instruction"),
            // One 4 MiB string, built inside `string.rep`: no VM instructions to count, only memory.
            ("return ('x'):rep(2^22)", memory, "memory"),
        ] {
            let err = eval_wiki_modules(&[module("Module:Hog", code)], &limits).unwrap_err();
            let DatagenError::Lua { title, detail } = &err else {
                panic!("{code}: {err}");
            };
            assert_eq!(&**title, "Module:Hog");
            assert!(detail.to_lowercase().contains(name), "{code}: {detail}");
        }
    }

    /// Work inside a C library call has no VM instructions to count: a quadratic `string.find` (each of 30,000 start
    /// positions scans to the end for a `b` that is not there, about 4.5·10^8 steps in `lstrlib`) passes the
    /// instruction limit, and the wall-clock limit stops it; a VM loop below the instruction limit is stopped by the
    /// hook's clock check.
    #[test]
    fn the_wall_clock_limit_stops_work_the_instruction_limit_cannot_see() {
        let max = Duration::from_millis(200);
        for (code, every) in [
            ("return { (string.rep('a', 30000)):find('.-b') }", 1_000_000),
            ("while true do end", 1_000),
        ] {
            let limits = LuaLimits {
                hook_every: every,
                max_instructions: u64::MAX,
                ..LuaLimits::default()
            };
            let t = Instant::now();
            let err =
                eval_wiki_modules_within(&[module("Module:Slow", code)], &limits, max).unwrap_err();
            let DatagenError::Lua { title, detail } = &err else {
                panic!("{code}: {err}");
            };
            assert_eq!(&**title, "Module:Slow");
            assert!(detail.contains("time limit"), "{code}: {detail}");
            assert!(
                t.elapsed() < Duration::from_secs(2),
                "{code}: {:?}",
                t.elapsed()
            );
        }
        // A quick module is unaffected.
        let out = eval_wiki_modules_within(
            &[module("Module:Q", "return { 1 }")],
            &LuaLimits::default(),
            max,
        )
        .unwrap();
        assert_eq!(out["Module:Q"], json!([1]));
    }
}
