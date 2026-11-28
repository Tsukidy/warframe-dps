//! The source cache (pipeline.md §3.3): `index.json` (input URL → `{ file, sha256, etag, last_modified, revid,
//! fetched_at, status }`), `wiki/<Module_Name>@<revid>.lua`, `pe/index_en.txt.lzma`, `pe/<manifest>!<hash>`,
//! `wfcd/<tag>/<file>`, and `latest.lock.toml` (the newest inputs the cache holds, in the lock-file format, written by
//! a [`crate::LockMode::Latest`] fetch and read by a build in that mode). Files are written atomically (temporary
//! file, then rename), so an interrupted fetch never leaves a truncated input.

use crate::DatagenError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The index file of the cache.
pub const INDEX_FILE: &str = "index.json";
/// The newest inputs the cache holds (lock-file format).
pub const LATEST_LOCK_FILE: &str = "latest.lock.toml";

/// One cached input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheEntry {
    /// The file, relative to the cache directory.
    pub file: String,
    /// SHA-256 of the file, lowercase hex.
    pub sha256: String,
    /// `ETag` of the response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// `Last-Modified` of the response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// The wiki revision id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revid: Option<u32>,
    /// When it was fetched (RFC 3339).
    pub fetched_at: String,
    /// The HTTP status of the response that delivered the body (200).
    pub status: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct IndexFile {
    entries: BTreeMap<String, CacheEntry>,
}

/// The cache directory and its index.
#[derive(Debug, Clone)]
pub struct SourceCache {
    dir: PathBuf,
    index: IndexFile,
}

/// SHA-256 of `bytes`, lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in digest.iter() {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> DatagenError + '_ {
    move |source| DatagenError::Io {
        path: path.to_owned(),
        source,
    }
}

impl SourceCache {
    /// Opens (or starts) the cache at `dir`; a missing directory is an empty cache, created on the first write.
    pub fn open(dir: &Path) -> Result<SourceCache, DatagenError> {
        let path = dir.join(INDEX_FILE);
        let index = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| DatagenError::Parse {
                file: path.display().to_string().into(),
                detail: e.to_string(),
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => IndexFile::default(),
            Err(source) => return Err(DatagenError::Io { path, source }),
        };
        Ok(SourceCache {
            dir: dir.to_owned(),
            index,
        })
    }

    /// The cache directory.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The absolute path of a cache file.
    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
    }

    /// The index entry of an input URL.
    pub fn entry(&self, url: &str) -> Option<&CacheEntry> {
        self.index.entries.get(url)
    }

    /// The content of a cache file; `None` when it does not exist.
    pub fn read(&self, rel: &str) -> Result<Option<Vec<u8>>, DatagenError> {
        let path = self.path(rel);
        match std::fs::read(&path) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(DatagenError::Io { path, source }),
        }
    }

    /// The content of a cache file when it exists and (when `sha256` is given) has that hash.
    pub fn read_verified(
        &self,
        rel: &str,
        sha256: Option<&str>,
    ) -> Result<Option<Vec<u8>>, DatagenError> {
        Ok(self
            .read(rel)?
            .filter(|b| sha256.is_none_or(|want| strip_sha(want) == sha256_hex(b))))
    }

    /// Writes a file atomically and records it under `url`; returns its SHA-256.
    pub fn store(
        &mut self,
        url: &str,
        rel: &str,
        bytes: &[u8],
        meta: StoreMeta,
    ) -> Result<String, DatagenError> {
        write_atomic(&self.path(rel), bytes)?;
        let sha256 = sha256_hex(bytes);
        self.index.entries.insert(
            url.to_owned(),
            CacheEntry {
                file: rel.to_owned(),
                sha256: sha256.clone(),
                etag: meta.etag,
                last_modified: meta.last_modified,
                revid: meta.revid,
                fetched_at: super::time::now_rfc3339(),
                status: 200,
            },
        );
        Ok(sha256)
    }

    /// Writes `index.json`.
    pub fn save_index(&self) -> Result<(), DatagenError> {
        let text = serde_json::to_string_pretty(&self.index).map_err(|e| DatagenError::Parse {
            file: INDEX_FILE.into(),
            detail: e.to_string(),
        })?;
        write_atomic(&self.path(INDEX_FILE), text.as_bytes())
    }
}

/// Response metadata stored with a cached input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoreMeta {
    /// `ETag`.
    pub etag: Option<String>,
    /// `Last-Modified`.
    pub last_modified: Option<String>,
    /// Wiki revision id.
    pub revid: Option<u32>,
}

/// `sha256:<hex>` or `<hex>` → `<hex>`.
pub fn strip_sha(s: &str) -> &str {
    s.strip_prefix("sha256:").unwrap_or(s)
}

/// Writes `bytes` to `path` through a temporary file in the same directory and a rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), DatagenError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, bytes).map_err(io(&tmp))?;
    std::fs::rename(&tmp, path).map_err(io(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_read_and_index_round_trip() {
        let dir = super::super::tests::temp_dir("cache");
        let mut c = SourceCache::open(&dir).unwrap();
        assert_eq!(c.read("pe/x").unwrap(), None);
        let sha = c
            .store(
                "https://h/x",
                "pe/x",
                b"abc",
                StoreMeta {
                    etag: Some("\"e\"".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            sha,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        c.save_index().unwrap();
        let c2 = SourceCache::open(&dir).unwrap();
        assert_eq!(
            c2.entry("https://h/x").unwrap().etag.as_deref(),
            Some("\"e\"")
        );
        assert_eq!(
            c2.read_verified("pe/x", Some(&format!("sha256:{sha}")))
                .unwrap()
                .as_deref(),
            Some(&b"abc"[..])
        );
        assert_eq!(c2.read_verified("pe/x", Some("00")).unwrap(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
