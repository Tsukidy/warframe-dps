//! The bundle file framing of pipeline.md §8.2, shared by the library ([`crate::encode_bundle`],
//! [`crate::read_header`], [`crate::decode_bundle`]) and `build.rs` (which includes this file with `#[path]` and passes
//! its zstd level-19 compressor), so both write the same layout:
//!
//! ```text
//! file   = magic "WFDPSB01" | u32 schema_version (LE) | u32 header_len (LE) | header | body
//! header = postcard(BundleHeader)
//! body   = zstd frame of postcard(Bundle)
//! ```

use crate::error::DataError;
use serde::{Deserialize, Serialize};
use wfd_model::{BUNDLE_SCHEMA_VERSION, Bundle, LicenceNotice};

/// The magic bytes every bundle file starts with (pipeline.md §8.2).
pub const MAGIC: &[u8; 8] = b"WFDPSB01";

/// Length of the fixed prefix: magic, schema version, header length.
const PREFIX_LEN: usize = 16;

/// The header of a bundle file (pipeline.md §8.2), postcard-encoded between the fixed prefix and the body. The field
/// order is the postcard layout, so a change of it is a `BUNDLE_SCHEMA_VERSION` change; the prefix carries the schema
/// version before the header, so a reader rejects a foreign layout without decoding it. Addition of the contract
/// review (API-2, DC-28; CONTRACTS.md "Contract review fixes (crates)").
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct BundleHeader {
    /// `wfd_model::BUNDLE_SCHEMA_VERSION` of the writer (equal to the prefix's).
    pub schema_version: u32,
    /// `Manifest.data_version` of the bundle.
    pub data_version: Box<str>,
    /// blake3 of the body bytes (the compressed frame), checked by [`crate::decode_bundle`].
    pub content_hash: [u8; 32],
    /// `Manifest.created_at` (RFC 3339).
    pub created_at: Box<str>,
    /// `Manifest.game_baseline`.
    pub game_baseline: Box<str>,
    /// `Manifest.licences` (pipeline.md §10).
    pub licences: Vec<LicenceNotice>,
    /// Record counts of the body.
    pub counts: BundleCounts,
}

/// Record counts of a bundle (`BundleHeader.counts`): the lengths of the `Bundle` vectors a bundle listing shows.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleCounts {
    /// `Bundle.weapons`.
    pub weapons: u32,
    /// `Bundle.items`.
    pub items: u32,
    /// `Bundle.enemies`.
    pub enemies: u32,
    /// `Bundle.frames`.
    pub frames: u32,
    /// `Bundle.stable_keys`.
    pub stable_keys: u32,
}

impl BundleCounts {
    /// The counts of a bundle.
    pub fn of(b: &Bundle) -> BundleCounts {
        let n = |len: usize| u32::try_from(len).unwrap_or(u32::MAX);
        BundleCounts {
            weapons: n(b.weapons.len()),
            items: n(b.items.len()),
            enemies: n(b.enemies.len()),
            frames: n(b.frames.len()),
            stable_keys: n(b.stable_keys.len()),
        }
    }
}

/// Writes `b` in the file format, compressing the postcard body with `compress` (one zstd frame: `ruzstd` at run time,
/// `zstd` level 19 in `build.rs`). Deterministic for a deterministic compressor.
///
/// # Panics
///
/// When postcard cannot encode the bundle, which the bundle types rule out (every bundle type has a compact form,
/// `wfd_model::serde_util`; the fixture test `bundle_round_trips_in_both_encodings` checks it).
pub fn write_file(b: &Bundle, compress: impl FnOnce(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let raw = postcard::to_stdvec(b).expect("bundle types have a postcard form");
    let body = compress(&raw);
    let header = BundleHeader {
        schema_version: BUNDLE_SCHEMA_VERSION,
        data_version: b.manifest.data_version.clone(),
        content_hash: *blake3::hash(&body).as_bytes(),
        created_at: b.manifest.created_at.clone(),
        game_baseline: b.manifest.game_baseline.clone(),
        licences: b.manifest.licences.clone(),
        counts: BundleCounts::of(b),
    };
    let head = postcard::to_stdvec(&header).expect("the header has a postcard form");
    let head_len = u32::try_from(head.len()).expect("a header shorter than 4 GiB");
    let mut out = Vec::with_capacity(PREFIX_LEN + head.len() + body.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&BUNDLE_SCHEMA_VERSION.to_le_bytes());
    out.extend_from_slice(&head_len.to_le_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(&body);
    out
}

/// Reads the prefix and the header of a bundle file and returns them with the body bytes (still compressed, hash not
/// checked): magic ([`DataError::BadMagic`]), prefix schema version ([`DataError::SchemaVersion`]), header
/// ([`DataError::Corrupt`]).
pub fn split_file(bytes: &[u8]) -> Result<(BundleHeader, &[u8]), DataError> {
    if bytes.len() < MAGIC.len() || &bytes[..MAGIC.len()] != MAGIC {
        return Err(DataError::BadMagic);
    }
    if bytes.len() < PREFIX_LEN {
        return Err(DataError::Corrupt("truncated prefix".into()));
    }
    let word =
        |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let found = word(8);
    if found != BUNDLE_SCHEMA_VERSION {
        return Err(DataError::SchemaVersion {
            found,
            expected: BUNDLE_SCHEMA_VERSION,
        });
    }
    let head_len = word(12) as usize;
    let head_end = PREFIX_LEN
        .checked_add(head_len)
        .filter(|end| *end <= bytes.len())
        .ok_or_else(|| DataError::Corrupt("truncated header".into()))?;
    let header: BundleHeader = postcard::from_bytes(&bytes[PREFIX_LEN..head_end])
        .map_err(|e| DataError::Corrupt(format!("header: {e}").into()))?;
    if header.schema_version != found {
        return Err(DataError::Corrupt(
            format!(
                "header schema version {} differs from the prefix's {found}",
                header.schema_version
            )
            .into(),
        ));
    }
    Ok((header, &bytes[head_end..]))
}
