//! warframe-damage.com build links (feature parity, spec 00 §6; AD-18): `?p=<LZString>&n=1` and the legacy base64
//! `?p=` without `n`. The link object carries the keys `w e l sp ex j jv z k m`, `o.{…}` (toggles), `p.{a … aa}`
//! (custom stats) and `r` (riven rows); its serialisation is `reCalc` in `min.pretty.js@7bb6 L9676-9785`
//! (research/findings/inspiration-update-2026-11-27.md §3.3), and the key map is `I:feat` §15 and `I:model` §16.
//!
//! Import maps names through `data/curated/aliases/inspiration.toml` and the items' `inspiration_name`, slots exactly
//! as spec 09 §2.4 (slots 0-29, Incarnon `{mId, pId}`, riven rows with the unit rules of 04 §8.2), `o.*` toggles and
//! `p.*` custom stats, and reports what it could not map; it never rejects a link it could parse (09 §2.4), except
//! one whose weapon or enemy it cannot name (a document has both; [`CodeError::Invalid`]).
//!
//! The mapping works on the loaded bundle only ([`GameData::bundle`]): names, keys and the `x` entries of
//! session-local keys come from its records and key table, so neither direction needs `GameData::resolve`.

mod aliases;
mod export;
mod import;
mod link;
mod names;
mod table;

use crate::error::CodeError;
use wfd_data::GameData;
use wfd_model::api::{CodeSource, ImportReport};
use wfd_model::{Bundle, CalcInput};

/// Imports an inspiration link: a full URL, a query string, or the bare `p` parameter (LZString when `n=1`, else
/// legacy base64; a bare parameter is tried as LZString, then as base64). Names, slots, rivens, toggles and custom
/// stats are mapped against `data` (09 §2.4); everything that has no mapping is listed in the report (`unmapped`,
/// with an `import.unmapped` warning each; `converted`, `defaults_applied`, `warnings`) and never rejects the link.
/// Errors only for text that is no link ([`CodeError::Unrecognized`]), a link that does not decode
/// ([`CodeError::Corrupt`]), and a link whose weapon or enemy has no mapping ([`CodeError::Invalid`] with the
/// `import.unmapped` messages of `w` / `e`: a document needs both).
///
/// The custom stat `p.u` (`abilityCombo`, 00 §6.3) is the T-11 value: it is written to `toggles.ability_combo`, not
/// to `ScenarioDoc.custom` (contract review M-18), converted as the `ScenarioDoc.custom` doc states (N-8), and
/// ignored when `o.ac` sets T-11. Session-local keys of the result carry their uniqueNames in `x` (AD-18), taken from
/// the bundle's key table, so the document is already in `GameData::to_doc` form for the encoder.
///
/// The [`CodeSource`] says which encoding the link used ([`CodeSource::InspirationLz`] or
/// [`CodeSource::InspirationBase64`], never [`CodeSource::Wfd1`]): `DecodeResponse.source` of server-api.md §7, which
/// only the importer knows for a bare `p` parameter (it carries no `n`). The plan's `(CalcInput, ImportReport)` has
/// no place for it (CONTRACTS.md T02b, request T02b-4); the order is that of `DecodeResponse`.
pub fn import_inspiration(
    url_or_param: &str,
    data: &GameData,
) -> Result<(CalcInput, CodeSource, ImportReport), CodeError> {
    import_bundle(url_or_param, data.bundle())
}

/// Exports a document as an inspiration URL (`https://warframe-damage.com/?p=<LZString>&n=1`) for the oracle harness
/// (T36; hidden in the UI). Fails with [`CodeError::ExportUnsupported`] (naming the document field) when the scenario
/// uses something the inspiration cannot express: a weapon or mod rank below the maximum, polarities, a warframe
/// identity, warframe slots beyond the site's four mods, one aura, two arcanes and five shards, a riven's rank,
/// polarity or family, enemy options other than level, Steel Path and Eximus, condition overrides or `simulated`, a
/// buff without a link key, a custom stat without one, a toggle the link has no field for set away from its
/// default, or a value the import would read back as something else (outside the range it clamps to, or a 0 that the
/// site writes for an untouched input; CONTRACTS.md T10). `eval` and `profile` are evaluation settings and are not exported. Fails with [`CodeError::Invalid`]
/// (`doc.key_unknown`) when a key of the document is not in `data`. For the supported scenarios, export followed by
/// import gives the document back (work-breakdown.md T10).
pub fn export_inspiration(input: &CalcInput, data: &GameData) -> Result<String, CodeError> {
    export_bundle(input, data.bundle())
}

/// [`import_inspiration`] on a bundle.
pub(crate) fn import_bundle(
    text: &str,
    b: &Bundle,
) -> Result<(CalcInput, CodeSource, ImportReport), CodeError> {
    let (link, source) = link::read_link(text)?;
    let (doc, report) = import::import_object(&link, b)?;
    Ok((doc, source, report))
}

/// [`export_inspiration`] on a bundle.
pub(crate) fn export_bundle(input: &CalcInput, b: &Bundle) -> Result<String, CodeError> {
    let json = export::export_object(input, b)?;
    Ok(link::write_link(&json))
}

#[cfg(test)]
mod tests;
