//! The Public Export index (`DS:pe` §1.1): a legacy LZMA-alone file (`.lzma`, not `.xz`) that decompresses to one
//! `<file>!<hash>` line per manifest, CRLF-terminated. A manifest URL is `<PE_BASE_URL>Manifest/<line>` with the line
//! used verbatim (no `\r`, no re-encoding of `+`).

use crate::DatagenError;
use std::collections::BTreeMap;

/// One index line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeIndexEntry {
    /// The manifest name (`ExportWeapons_en.json`).
    pub name: Box<str>,
    /// The content hash after `!` (`00_Lp7tYn3OPr4R3amRyHcSaA`).
    pub hash: Box<str>,
}

impl PeIndexEntry {
    /// The index line, `<name>!<hash>`: the manifest's path under `Manifest/` and its cache file name.
    pub fn line(&self) -> String {
        format!("{}!{}", self.name, self.hash)
    }
}

/// The decompressed index: manifest name → entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeIndex {
    /// Every manifest of the index, by name.
    pub entries: BTreeMap<Box<str>, PeIndexEntry>,
}

impl PeIndex {
    /// Decompresses (`lzma-rs`, LZMA-alone) and parses the index file.
    pub fn from_lzma(bytes: &[u8]) -> Result<PeIndex, DatagenError> {
        let mut out = Vec::new();
        lzma_rs::lzma_decompress(&mut std::io::Cursor::new(bytes), &mut out).map_err(|e| {
            DatagenError::Parse {
                file: super::PE_INDEX.into(),
                detail: format!("LZMA: {e}"),
            }
        })?;
        let text = String::from_utf8(out).map_err(|_| DatagenError::Parse {
            file: super::PE_INDEX.into(),
            detail: "the decompressed index is not UTF-8".into(),
        })?;
        PeIndex::parse(&text)
    }

    /// Parses the decompressed text: CRLF (or LF) lines `<name>!<hash>`; blank lines are skipped.
    pub fn parse(text: &str) -> Result<PeIndex, DatagenError> {
        let mut entries = BTreeMap::new();
        for line in text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)) {
            if line.trim().is_empty() {
                continue;
            }
            let (name, hash) = line.split_once('!').ok_or_else(|| DatagenError::Parse {
                file: super::PE_INDEX.into(),
                detail: format!("index line without `!`: {line:?}"),
            })?;
            entries.insert(
                name.into(),
                PeIndexEntry {
                    name: name.into(),
                    hash: hash.into(),
                },
            );
        }
        Ok(PeIndex { entries })
    }

    /// The entry of a manifest.
    pub fn get(&self, name: &str) -> Option<&PeIndexEntry> {
        self.entries.get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_round_trips_through_lzma_with_crlf_lines() {
        let text = "ExportWeapons_en.json!00_Lp7tYn3OPr4R3amRyHcSaA\r\nExportManifest.json!00_y10Y6QId+-io-dCB3GMEmg\r\n";
        let mut lz = Vec::new();
        lzma_rs::lzma_compress(&mut std::io::Cursor::new(text.as_bytes()), &mut lz).unwrap();
        let index = PeIndex::from_lzma(&lz).unwrap();
        assert_eq!(index.entries.len(), 2);
        // Verbatim: `+` stays, no `\r`.
        assert_eq!(
            index.get("ExportManifest.json").unwrap().line(),
            "ExportManifest.json!00_y10Y6QId+-io-dCB3GMEmg"
        );
        assert!(PeIndex::parse("no-bang\r\n").is_err());
        assert!(PeIndex::from_lzma(b"not lzma").is_err());
    }
}
