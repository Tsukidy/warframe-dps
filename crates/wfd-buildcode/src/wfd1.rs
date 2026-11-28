//! Our share codes (AD-18; server-api.md §7): `wfd1-` + base64url (no padding) of raw DEFLATE of the canonical compact
//! JSON of a `CalcInput`: keys sorted, defaults omitted, StableKeys as integers, `x` with the uniqueName of every
//! session-local key, `eval.seed = "auto"` stored as such. URL form `/?b=<code>` (relative; the port varies between
//! runs, server-api.md §7 "Sharing"). Sample codes of every released document version stay in `tests/codes/v<n>/` as
//! tests forever (work-breakdown.md T10).

use crate::canonical::{canonical_value, to_sorted_json};
use crate::error::{CodeError, DecodeStage};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use wfd_model::api::DecodeReport;
use wfd_model::message::{ImportKey, Message};
use wfd_model::{CalcInput, DOC_VERSION};

/// Prefix of a version-1 share code (AD-18).
pub const CODE_PREFIX: &str = "wfd1-";

/// DEFLATE level of the encoder (miniz 0-10; 9 = best compression of the standard levels). Any level decodes; a fixed
/// level keeps equal documents at equal codes.
const DEFLATE_LEVEL: u8 = 9;

/// Largest inflated document a code may carry (1 MiB; a real document is a few kB), so a crafted code cannot make the
/// decoder allocate without bound.
const MAX_INFLATED: usize = 1 << 20;

/// Encodes a document as a `wfd1-…` code (AD-18): canonical compact JSON (keys sorted, defaults omitted, slots in
/// canonical order), raw DEFLATE, base64url without padding. Deterministic: equal documents give equal codes.
///
/// `input.x` must already map every session-local key the document uses (AD-18): the encoder has no game data and
/// cannot add the uniqueNames, and a code without them does not decode on another machine. Every caller therefore
/// encodes a document made by `GameData::to_doc` (after `GameData::resolve` for a document from the frontend): the
/// routes `/api/build/encode` and `/api/calc` (`CalcReport.code`) and `RankedBuild.code` of the optimizer
/// (server-api.md §7; contract review API-21, API-7).
///
/// [`decode`] returns the canonical form of the input: the input itself when its slots are already in slot order
/// (09 §2.1), as in every document `GameData::to_doc` makes.
///
/// Every number of `input` must be finite. JSON has no NaN or infinity (serde_json writes them as `null`), so a
/// document holding one gives a code that [`decode`] rejects (`Corrupt { json }`). Documents parsed from JSON cannot
/// hold one; a caller that builds documents itself (the optimizer's generated rivens, `RankedBuild.code`) must not
/// produce one, and a debug build asserts it here.
pub fn encode(input: &CalcInput) -> String {
    let value = canonical_value(input);
    debug_assert!(
        serde_json::from_value::<CalcInput>(value.clone())
            .is_ok_and(|d| d == crate::canonical::canonical_doc(input)),
        "encode: the document does not survive JSON (a non-finite number?)"
    );
    let json = to_sorted_json(&value);
    let deflated = miniz_oxide::deflate::compress_to_vec(json.as_bytes(), DEFLATE_LEVEL);
    format!("{CODE_PREFIX}{}", URL_SAFE_NO_PAD.encode(deflated))
}

/// Decodes our code or URL: a bare `wfd1-…` code, `/?b=wfd1-…`, or a full `http://127.0.0.1:<port>/?b=…` URL; older
/// document versions are migrated ([`migrate`]) and reported. Inspiration links are not ours: they are
/// [`crate::import_inspiration`]'s, and give [`CodeError::Unrecognized`] here. The decoder does not look keys up (it
/// has no game data); `GameData::resolve` does, by uniqueName for the keys of `x` (AD-18). The decode route
/// (server-api.md §7) therefore runs decode → `GameData::resolve` → `GameData::to_doc` and returns that document, with
/// the resolve warnings in `DecodeReport.warnings` and the keys of `doc.item_retired` in `retired_items` (contract
/// review API-21).
///
/// Leading and trailing whitespace is ignored; padding (`=`) after the base64url text is accepted.
pub fn decode(text: &str) -> Result<(CalcInput, DecodeReport), CodeError> {
    let code = extract_code(text.trim()).ok_or(CodeError::Unrecognized)?;
    let payload = code[CODE_PREFIX.len()..].trim_end_matches('=');
    let deflated = URL_SAFE_NO_PAD
        .decode(payload)
        .map_err(|e| corrupt(DecodeStage::Base64, e))?;
    let json = miniz_oxide::inflate::decompress_to_vec_with_limit(&deflated, MAX_INFLATED)
        .map_err(|e| corrupt(DecodeStage::Deflate, e))?;
    let raw: serde_json::Value =
        serde_json::from_slice(&json).map_err(|e| corrupt(DecodeStage::Json, e))?;
    let v = doc_version(&raw)?;
    let input = migrate(v, raw)?;
    let mut report = DecodeReport::default();
    if v < DOC_VERSION {
        report.warnings.push(
            Message::new(ImportKey::Migrated)
                .arg("from", u32::from(v))
                .arg("to", u32::from(DOC_VERSION)),
        );
    }
    Ok((input, report))
}

/// Reads the JSON of a code of document version `v` as the current `CalcInput` (`wfd_model::DOC_VERSION`), applying
/// each version step in turn; `v` above `DOC_VERSION` is [`CodeError::VersionUnsupported`], JSON that is not a
/// version-`v` document (and `v = 0`, which no release wrote) [`CodeError::Corrupt`] at stage `json`. The result
/// carries `v = DOC_VERSION`.
///
/// Version steps: none yet (`DOC_VERSION` = 1 is the first released version). A step `n → n + 1` is a function on the
/// JSON value applied below, and the sample codes of version `n` stay in `tests/codes/v<n>/`.
pub fn migrate(v: u16, mut raw: serde_json::Value) -> Result<CalcInput, CodeError> {
    if v > DOC_VERSION {
        return Err(CodeError::VersionUnsupported {
            v,
            max: DOC_VERSION,
        });
    }
    if v == 0 {
        return Err(CodeError::Corrupt {
            stage: DecodeStage::Json,
            detail: "document version 0 does not exist".into(),
        });
    }
    // Version steps v → v + 1 go here (none before DOC_VERSION 1).
    let obj = raw.as_object_mut().ok_or_else(|| CodeError::Corrupt {
        stage: DecodeStage::Json,
        detail: "the document is not a JSON object".into(),
    })?;
    obj.insert("v".into(), serde_json::Value::from(DOC_VERSION));
    serde_json::from_value(raw).map_err(|e| corrupt(DecodeStage::Json, e))
}

/// The `wfd1-…` code inside the text: the text itself, or the `b` parameter of a URL or query string.
fn extract_code(text: &str) -> Option<&str> {
    if text.starts_with(CODE_PREFIX) {
        return Some(text);
    }
    let query = match text.find('?') {
        Some(i) => &text[i + 1..],
        None if text.starts_with("b=") => text,
        None => return None,
    };
    let query = query.split('#').next().unwrap_or("");
    query
        .split('&')
        .find_map(|kv| kv.strip_prefix("b="))
        .filter(|c| c.starts_with(CODE_PREFIX))
}

/// The `v` member of a decoded document (a missing or non-integer `v` is corrupt).
fn doc_version(raw: &serde_json::Value) -> Result<u16, CodeError> {
    raw.get("v")
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u16::try_from(v).ok())
        .ok_or_else(|| CodeError::Corrupt {
            stage: DecodeStage::Json,
            detail: "missing or invalid document version `v`".into(),
        })
}

pub(crate) fn corrupt(stage: DecodeStage, e: impl std::fmt::Display) -> CodeError {
    CodeError::Corrupt {
        stage,
        detail: e.to_string().into(),
    }
}
