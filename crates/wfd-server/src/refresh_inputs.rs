//! The in-app refresh's embedded inputs (feature `refresh`; server-api.md §10, pipeline.md §9.2, overview.md AD-13):
//! `data/curated/`, the table list `data/spec_tables.toml` and the ingested spec tables `data/generated/spec/*.json`,
//! copied into `OUT_DIR` by `build.rs`. Owner: T11; the refresh job (T34) passes them to
//! `wfd_datagen::PipelineConfig::in_app`.
//!
//! While `data/spec_tables.toml` or `data/generated/spec/` does not exist (before T18 writes them) the build embeds a
//! placeholder: a table list without tables and an empty spec directory, so the build never fails for them and a
//! refresh then fails with `DatagenError::Config` naming the missing input (rulings T02c-R6, NEW-CR-1).

use include_dir::{Dir, include_dir};
use wfd_datagen::{InputFile, InputTree};

/// `data/curated/` at build time.
pub static CURATED: Dir<'static> = include_dir!("$OUT_DIR/refresh/curated");

/// `data/generated/spec/` at build time (empty while it is missing).
pub static SPEC: Dir<'static> = include_dir!("$OUT_DIR/refresh/spec");

/// `data/spec_tables.toml` at build time (a list without tables while it is missing).
pub static SPEC_TABLES_TEXT: &str =
    include_str!(concat!(env!("OUT_DIR"), "/refresh/spec_tables.toml"));

/// The repository path of the table list, for diagnostics.
pub const SPEC_TABLES_NAME: &str = "data/spec_tables.toml";

/// The marker of the placeholder table list `build.rs` writes.
pub const SPEC_TABLES_PLACEHOLDER_MARKER: &str = "Placeholder written by wfd-server/build.rs";

/// The curated tree for `PipelineConfig::in_app`.
pub fn curated() -> InputTree {
    InputTree::Embedded(&CURATED)
}

/// The ingested spec tables for `PipelineConfig::in_app` (`SpecSource::Ingested`).
pub fn ingested_spec() -> InputTree {
    InputTree::Embedded(&SPEC)
}

/// The table list for `PipelineConfig::in_app`.
pub fn spec_tables() -> InputFile {
    InputFile::Embedded {
        name: SPEC_TABLES_NAME,
        text: SPEC_TABLES_TEXT,
    }
}

/// The embedded table list is the placeholder (`data/spec_tables.toml` was missing at build time).
pub fn spec_tables_missing() -> bool {
    SPEC_TABLES_TEXT.contains(SPEC_TABLES_PLACEHOLDER_MARKER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use wfd_datagen::SpecTablesConfig;

    fn repo(rel: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel)
    }

    /// Every file of `data/curated/` is embedded with its contents.
    #[test]
    fn curated_tree_is_embedded() {
        let files = curated().files().expect("embedded curated tree");
        let on_disk = walk(&repo("data/curated"));
        assert_eq!(files.len(), on_disk.len());
        for (rel, text) in &files {
            let disk = std::fs::read_to_string(repo("data/curated").join(rel)).unwrap();
            assert_eq!(&disk, text, "{}", rel.display());
        }
        curated()
            .load_curated()
            .expect("the embedded curated tree loads");
    }

    fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push(p);
            }
        }
        out
    }

    /// The placeholder rule (NEW-CR-1): a missing `data/spec_tables.toml` is embedded as a list without tables, which
    /// parses; a missing `data/generated/spec/` as an empty directory.
    #[test]
    fn missing_spec_inputs_are_placeholders() {
        let list = SpecTablesConfig::read(&spec_tables()).expect("the embedded table list parses");
        if repo(SPEC_TABLES_NAME).is_file() {
            assert!(!spec_tables_missing());
            assert_eq!(
                SPEC_TABLES_TEXT,
                std::fs::read_to_string(repo(SPEC_TABLES_NAME)).unwrap()
            );
        } else {
            assert!(spec_tables_missing());
            assert!(list.tables.is_empty());
        }
        if !repo("data/generated/spec").is_dir() {
            assert_eq!(SPEC.entries().len(), 0);
        }
        assert_eq!(spec_tables().name(), SPEC_TABLES_NAME);
    }

    /// With the placeholders a refresh fails with `DatagenError::Config` naming the missing table list (NEW-CR-1).
    #[test]
    #[ignore = "T18: ingest_spec_tables is todo!() until T18"]
    fn refresh_with_placeholders_fails_with_config_error() {
        if !spec_tables_missing() {
            return;
        }
        let list = SpecTablesConfig::read(&spec_tables()).unwrap();
        let err = wfd_datagen::ingest_spec_tables(
            &wfd_datagen::SpecSource::Ingested(ingested_spec()),
            &list,
        )
        .unwrap_err();
        assert!(
            matches!(&err, wfd_datagen::DatagenError::Config { detail } if detail.contains(SPEC_TABLES_NAME)),
            "{err}"
        );
    }
}
