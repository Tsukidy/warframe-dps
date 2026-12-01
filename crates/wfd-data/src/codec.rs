//! The binary bundle (pipeline.md §8.2): the embedded `bundle.bin` that `build.rs` writes and the user bundles that an
//! in-app refresh writes (`<data_dir>/bundles/*.bin`, pipeline.md §9.2).
//!
//! ```text
//! file   = magic "WFDPSB01" | u32 schema_version | u32 header_len | header | body
//! header = postcard(BundleHeader { schema_version, data_version, content_hash: [u8; 32] /* blake3(body) */,
//!                                  created_at, game_baseline, licences, counts })
//! body   = zstd frame of postcard(Bundle)
//! ```
//!
//! Both integers of the prefix are little-endian. Compression (contract review API-4, DC-28; pipeline.md §8.2):
//! `build.rs` compresses the embedded bundle at zstd level 19 with its build-dependency `zstd`; [`encode_bundle`],
//! which runs in the shipped code (`wfd-datagen build --bundle`, the in-app refresh), compresses with the pure-Rust
//! encoder of `ruzstd` (its `Fastest` level, the only compressing level ruzstd 0.9 implements), so `wfd-data` links no
//! C library at run time and a WebAssembly build stays possible (overview.md §3.1). The file format is the same either
//! way and [`decode_bundle`] reads both. The framing is written once (`framing.rs`, which `build.rs` includes) and
//! takes the compressor as an argument.
//!
//! Decoding uses `ruzstd` (pure Rust) and `postcard`, target < 100 ms on one core (the `load` benchmark).
//! [`read_header`] reads the header alone (no decompression): listing user bundles (`DataStatus.bundles`, pipeline.md
//! §9.2 "Activate" and "Rollback", `warframe-dps data list`) and choosing the newest loadable bundle at startup
//! (server-api.md §1.2 step 2).

use crate::error::DataError;
use crate::framing::{split_file, write_file};
use std::io::Read;
use wfd_model::Bundle;

pub use crate::framing::{BundleCounts, BundleHeader};

/// Encodes a bundle into the pipeline.md §8.2 file format (magic, schema version, header with the blake3 content
/// hash, zstd-compressed postcard body) with the run-time compressor (`ruzstd`, module doc). Used by `wfd-datagen`
/// (`build --bundle`) and the in-app refresh; `build.rs` shares the framing and compresses at zstd level 19.
/// Deterministic: equal bundles give equal bytes.
pub fn encode_bundle(b: &Bundle) -> Vec<u8> {
    write_file(b, |raw| {
        ruzstd::encoding::compress_to_vec(raw, ruzstd::encoding::CompressionLevel::Fastest)
    })
}

/// Reads the header of a pipeline.md §8.2 file without decompressing the body: checks the magic
/// ([`DataError::BadMagic`]) and the prefix's schema version against `wfd_model::BUNDLE_SCHEMA_VERSION`
/// ([`DataError::SchemaVersion`], whose `found` names the foreign version), then decodes the header
/// ([`DataError::Corrupt`] when it is truncated or does not decode). The content hash is not checked (it needs the
/// body). [`decode_bundle`] starts with it.
pub fn read_header(bytes: &[u8]) -> Result<BundleHeader, DataError> {
    split_file(bytes).map(|(h, _)| h)
}

/// Decodes a pipeline.md §8.2 file: [`read_header`] (magic, schema version), then the content hash
/// ([`DataError::HashMismatch`]), then decompresses and deserializes the body ([`DataError::Corrupt`] for a broken
/// zstd frame, a postcard error or trailing bytes).
pub fn decode_bundle(bytes: &[u8]) -> Result<Bundle, DataError> {
    let (header, body) = split_file(bytes)?;
    if *blake3::hash(body).as_bytes() != header.content_hash {
        return Err(DataError::HashMismatch);
    }
    let mut raw = Vec::new();
    let mut decoder = ruzstd::decoding::StreamingDecoder::new(body)
        .map_err(|e| DataError::Corrupt(format!("zstd: {e}").into()))?;
    decoder
        .read_to_end(&mut raw)
        .map_err(|e| DataError::Corrupt(format!("zstd: {e}").into()))?;
    let (bundle, rest) = postcard::take_from_bytes::<Bundle>(&raw)
        .map_err(|e| DataError::Corrupt(format!("body: {e}").into()))?;
    if !rest.is_empty() {
        return Err(DataError::Corrupt(
            format!("{} trailing bytes after the bundle", rest.len()).into(),
        ));
    }
    Ok(bundle)
}
