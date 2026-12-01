//! Game-data bundles at startup and on disk (server-api.md §1.2 step 2, §9; pipeline.md §9.2 "Startup", "Activate",
//! "Rollback"). Owner: T11.
//!
//! User bundles live in `<data_dir>/bundles/<id>.bin` (`id` = `wfdata-<build_label>-<hash8>`, written by an in-app
//! refresh, T34). They are listed from their headers ([`wfd_data::read_header`], no body decoded); a file whose header
//! does not read (another schema version, a foreign or corrupt file) is logged and skipped. At startup the newest
//! listed bundle that decodes is loaded, else the embedded one; `--bundle FILE` forces one file (an error when it does
//! not load).

use std::path::{Path, PathBuf};

use anyhow::Context;
use wfd_data::{BundleHeader, GameData};
use wfd_model::BUNDLE_SCHEMA_VERSION;
use wfd_model::api::{ActiveBundle, BundleEntry, BundleSource};

use crate::config::Config;

/// The id of the embedded bundle (`DataStatus.active.id`, `POST /api/data/activate { bundle: "embedded" }`).
pub const EMBEDDED_ID: &str = "embedded";

/// File extension of user bundles.
pub const BUNDLE_EXT: &str = "bin";

/// Where the active bundle came from (`Meta.bundle`, `DataStatus.active`).
#[derive(Debug, Clone, PartialEq)]
pub struct BundleIdentity {
    /// [`EMBEDDED_ID`] or the user bundle's id (its file stem).
    pub id: Box<str>,
    /// Embedded or user.
    pub source: BundleSource,
    /// The file of a user bundle.
    pub file: Option<PathBuf>,
}

impl BundleIdentity {
    /// The embedded bundle.
    pub fn embedded() -> Self {
        BundleIdentity {
            id: EMBEDDED_ID.into(),
            source: BundleSource::Embedded,
            file: None,
        }
    }

    /// A user bundle file (its id is the file stem).
    pub fn user(file: &Path) -> Self {
        BundleIdentity {
            id: bundle_id(file).into(),
            source: BundleSource::User,
            file: Some(file.to_owned()),
        }
    }

    /// `DataStatus.active` for this bundle and its data.
    pub fn active(&self, data: &GameData) -> ActiveBundle {
        let m = &data.bundle().manifest;
        ActiveBundle {
            id: self.id.clone(),
            source: self.source,
            data_version: m.data_version.clone(),
            game_baseline: m.game_baseline.clone(),
            created_at: m.created_at.clone(),
        }
    }
}

/// A user bundle on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct UserBundle {
    /// The file stem.
    pub id: Box<str>,
    /// The file.
    pub path: PathBuf,
    /// File size in bytes.
    pub size: u64,
    /// Its header.
    pub header: BundleHeader,
}

impl UserBundle {
    /// `DataStatus.bundles[]`.
    pub fn entry(&self, active_id: &str) -> BundleEntry {
        BundleEntry {
            id: self.id.clone(),
            data_version: self.header.data_version.clone(),
            created_at: self.header.created_at.clone(),
            size: self.size,
            active: *self.id == *active_id,
        }
    }
}

/// `<data_dir>/bundles`.
pub fn bundles_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bundles")
}

fn bundle_id(file: &Path) -> String {
    file.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The user bundles of `dir` whose header reads and names this binary's schema version, newest first
/// ([`newest_first`]). A missing directory has none.
pub fn list_user_bundles(dir: &Path) -> Vec<UserBundle> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some(BUNDLE_EXT) || !path.is_file() {
            continue;
        }
        match read_file_header(&path) {
            Ok((header, size)) => out.push(UserBundle {
                id: bundle_id(&path).into(),
                size,
                path,
                header,
            }),
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %format!("{e:#}"), "user bundle skipped")
            }
        }
    }
    newest_first(out)
}

/// Bytes read for a header before the whole file is (pipeline.md §8.2: the header follows a 16-byte prefix and holds
/// a few short strings, the licences and the counts, far below this).
pub const HEADER_PREFIX: u64 = 64 * 1024;

/// The header and size of a bundle file: [`wfd_data::read_header`] on the first [`HEADER_PREFIX`] bytes, on the whole
/// file only when that prefix does not hold the header (a header this large would be unusual, not wrong).
pub fn read_file_header(path: &Path) -> anyhow::Result<(BundleHeader, u64)> {
    use std::io::Read;
    let file = std::fs::File::open(path).context("opening")?;
    let size = file.metadata().context("reading the file size")?.len();
    let mut prefix = Vec::new();
    file.take(HEADER_PREFIX)
        .read_to_end(&mut prefix)
        .context("reading")?;
    match wfd_data::read_header(&prefix) {
        Ok(h) => Ok((h, size)),
        Err(e) if size <= HEADER_PREFIX => Err(e).context("reading the header"),
        Err(_) => {
            let bytes = std::fs::read(path).context("reading")?;
            let h = wfd_data::read_header(&bytes).context("reading the header")?;
            Ok((h, size))
        }
    }
}

/// Keeps the bundles of this binary's schema version and orders them newest first: `created_at` descending as a time
/// ([`crate::time::parse_rfc3339`]: fractions and offsets compare by the instant they name; a value that does not
/// parse sorts after every one that does), then id descending.
pub fn newest_first(mut bundles: Vec<UserBundle>) -> Vec<UserBundle> {
    bundles.retain(|b| b.header.schema_version == BUNDLE_SCHEMA_VERSION);
    let mut keyed: Vec<_> = bundles
        .into_iter()
        .map(|b| (crate::time::parse_rfc3339(&b.header.created_at), b))
        .collect();
    keyed.sort_by(|(ta, a), (tb, b)| tb.cmp(ta).then_with(|| b.id.cmp(&a.id)));
    keyed.into_iter().map(|(_, b)| b).collect()
}

/// Loads a user bundle file.
pub fn load_file(path: &Path) -> anyhow::Result<GameData> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    GameData::from_bytes(&bytes).with_context(|| format!("loading bundle {}", path.display()))
}

/// The data of server-api.md §1.2 step 2: `--bundle FILE` when given, else the newest user bundle that loads (a
/// corrupt one is logged and skipped), else the embedded bundle.
pub fn load_startup(cfg: &Config) -> anyhow::Result<(GameData, BundleIdentity)> {
    if let Some(file) = &cfg.bundle {
        let data = load_file(file)?;
        return Ok((data, BundleIdentity::user(file)));
    }
    for b in list_user_bundles(&bundles_dir(&cfg.data_dir())) {
        match load_file(&b.path) {
            Ok(data) => return Ok((data, BundleIdentity::user(&b.path))),
            Err(e) => {
                tracing::warn!(path = %b.path.display(), error = %format!("{e:#}"), "user bundle skipped")
            }
        }
    }
    let data = GameData::embedded().context("loading the embedded bundle")?;
    Ok((data, BundleIdentity::embedded()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_data::BundleCounts;

    fn bundle(id: &str, created_at: &str, schema_version: u32) -> UserBundle {
        UserBundle {
            id: id.into(),
            path: PathBuf::from(format!("/b/{id}.bin")),
            size: 10,
            header: BundleHeader {
                schema_version,
                data_version: format!("dv-{id}").into(),
                content_hash: [0; 32],
                created_at: created_at.into(),
                game_baseline: "Hotfix 44.1.4".into(),
                licences: Vec::new(),
                counts: BundleCounts::default(),
            },
        }
    }

    #[test]
    fn newest_bundle_of_this_schema_first() {
        let v = newest_first(vec![
            bundle("wfdata-a", "2026-11-01T00:00:00Z", BUNDLE_SCHEMA_VERSION),
            bundle(
                "wfdata-c",
                "2026-11-20T00:00:00Z",
                BUNDLE_SCHEMA_VERSION + 1,
            ),
            bundle("wfdata-b", "2026-11-10T00:00:00Z", BUNDLE_SCHEMA_VERSION),
            bundle("wfdata-d", "2026-11-10T00:00:00Z", BUNDLE_SCHEMA_VERSION),
        ]);
        let ids: Vec<&str> = v.iter().map(|b| &*b.id).collect();
        assert_eq!(ids, ["wfdata-d", "wfdata-b", "wfdata-a"]);
        let e = v[1].entry("wfdata-b");
        assert!(e.active && e.size == 10 && &*e.data_version == "dv-wfdata-b");
        assert!(!v[0].entry("wfdata-b").active);
        // The instant counts, not the text: fractions, offsets; a value that does not parse goes last.
        let v = newest_first(vec![
            bundle("wfdata-e", "not a time", BUNDLE_SCHEMA_VERSION),
            bundle("wfdata-f", "2026-11-10T00:00:00Z", BUNDLE_SCHEMA_VERSION),
            bundle("wfdata-g", "2026-11-10T00:00:00.5Z", BUNDLE_SCHEMA_VERSION),
            bundle(
                "wfdata-h",
                "2026-11-10T01:30:00+02:00",
                BUNDLE_SCHEMA_VERSION,
            ),
        ]);
        let ids: Vec<&str> = v.iter().map(|b| &*b.id).collect();
        assert_eq!(ids, ["wfdata-g", "wfdata-f", "wfdata-h", "wfdata-e"]);
    }

    #[test]
    fn identities() {
        let u = BundleIdentity::user(Path::new("/d/bundles/wfdata-2026.11.27-1a2b3c4d.bin"));
        assert_eq!(&*u.id, "wfdata-2026.11.27-1a2b3c4d");
        assert_eq!(u.source, BundleSource::User);
        assert_eq!(&*BundleIdentity::embedded().id, EMBEDDED_ID);
        assert_eq!(bundles_dir(Path::new("/d")), PathBuf::from("/d/bundles"));
    }

    #[test]
    fn a_missing_or_empty_directory_lists_nothing() {
        assert!(list_user_bundles(Path::new("/nonexistent/wfd/bundles")).is_empty());
        let dir = std::env::temp_dir().join(format!("wfd-server-bundles-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), "not a bundle").unwrap();
        assert!(list_user_bundles(&dir).is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
