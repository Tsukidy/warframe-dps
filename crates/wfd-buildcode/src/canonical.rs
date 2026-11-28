//! The canonical compact JSON of a document (AD-18; server-api.md §7): keys sorted, defaults omitted, slots in
//! canonical order, no whitespace. Shared by the `wfd1-` encoder and the tests that compare documents up to canonical
//! form.
//!
//! "Defaults omitted" is decided against the document type itself, not against a hand-written list of defaults: a
//! member is dropped when the document without it deserializes to the same `CalcInput` (serde fills the default
//! back). The members are tried bottom-up, so an object whose members are all defaults disappears as a whole when its
//! parent has a default for it. The result therefore always decodes to the input (the round trip of AD-18), and a new
//! model field with a serde default is omitted without a change here.

use serde_json::{Map, Value};
use wfd_model::CalcInput;

/// The canonical form of a document: slots sorted by slot id (09 §2.1 order; a stable sort, so the order of two entries
/// for one slot is kept) and every other list unchanged.
pub fn canonical_doc(input: &CalcInput) -> CalcInput {
    let mut doc = input.clone();
    doc.build.slots.sort_by_key(|s| s.slot);
    doc
}

/// The canonical JSON value of a document: [`canonical_doc`] with every member that equals its default removed.
pub fn canonical_value(input: &CalcInput) -> Value {
    let doc = canonical_doc(input);
    let mut value = serde_json::to_value(&doc).expect("a CalcInput always serializes to JSON");
    let mut path = Vec::new();
    strip(&mut value.clone(), &mut path, &mut value, &doc);
    value
}

/// One step of a path into a JSON value.
#[derive(Clone)]
enum Seg {
    Key(String),
    Index(usize),
}

/// Walks `node` (a snapshot of the subtree at `path` in `root`) bottom-up and removes, in `root`, every object member
/// whose removal keeps the document equal to `doc`.
fn strip(node: &mut Value, path: &mut Vec<Seg>, root: &mut Value, doc: &CalcInput) {
    match node {
        Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            for k in keys {
                path.push(Seg::Key(k.clone()));
                if let Some(child) = map.get_mut(&k) {
                    strip(child, path, root, doc);
                }
                path.pop();
                try_remove(root, path, &k, doc);
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter_mut().enumerate() {
                path.push(Seg::Index(i));
                strip(child, path, root, doc);
                path.pop();
            }
        }
        _ => {}
    }
}

/// Removes member `key` of the object at `path` in `root` when the document stays equal to `doc` without it.
fn try_remove(root: &mut Value, path: &[Seg], key: &str, doc: &CalcInput) {
    let Some(Value::Object(parent)) = get_mut(root, path) else {
        return;
    };
    let Some(old) = parent.remove(key) else {
        return;
    };
    let same = serde_json::from_value::<CalcInput>(root.clone()).is_ok_and(|d| d == *doc);
    if !same && let Some(Value::Object(parent)) = get_mut(root, path) {
        parent.insert(key.to_owned(), old);
    }
}

fn get_mut<'a>(mut v: &'a mut Value, path: &[Seg]) -> Option<&'a mut Value> {
    for seg in path {
        v = match seg {
            Seg::Key(k) => v.as_object_mut()?.get_mut(k)?,
            Seg::Index(i) => v.as_array_mut()?.get_mut(*i)?,
        };
    }
    Some(v)
}

/// Compact JSON with object keys sorted (byte order), independent of serde_json's map type.
pub fn to_sorted_json(v: &Value) -> String {
    let mut out = String::new();
    write_value(v, &mut out);
    out
}

fn write_value(v: &Value, out: &mut String) {
    match v {
        Value::Object(map) => write_object(map, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(item, out);
            }
            out.push(']');
        }
        scalar => out.push_str(&serde_json::to_string(scalar).expect("JSON scalar")),
    }
}

fn write_object(map: &Map<String, Value>, out: &mut String) {
    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    out.push('{');
    for (i, (k, v)) in entries.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&serde_json::to_string(k).expect("JSON string"));
        out.push(':');
        write_value(v, out);
    }
    out.push('}');
}
