//! Spec-table ingestion (pipeline.md §5.2): the tables `docs/mechanics/` marks as normative or ingestable, read by
//! file, heading and expected column header (a mismatch is an error, so a reformatted table is noticed, never
//! misread). Owner: T18.
//!
//! A typed row parser per table ([`co`]: the CO catalogue of 04 §2.14 and the default rule D1-D6 of 04 §2.5;
//! [`status`]: 03 §4.1; [`enemy`]: 05 §5.1 and §6.1), the generated `data/generated/spec/<id>.json` (also the embedded
//! refresh inputs, AD-13; [`SpecTables::json_files`]), `spec_rev` ([`SpecTables::rev`]) and
//! `wfd-datagen spec-tables --check` ([`check_generated`]). Mapping CO rows onto bundle attacks (and
//! `data/curated/overrides/co_names.toml`) is derive's ([`crate::derive`]).

pub mod co;
pub mod enemy;
pub mod md;
pub mod status;

pub use co::{CoCatalogueRow, CoDataAttack, CoDefaultRow};
pub use enemy::{Curve, CurveRow, FactionModifierRow, ScalingTables};

use crate::{DatagenError, InputFile, InputTree, SPEC_TABLES_FILE, SpecSource};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wfd_model::StatusRule;

/// `data/spec_tables.toml`: the tables to ingest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecTablesConfig {
    /// `[[table]]` entries.
    #[serde(rename = "table")]
    pub tables: Vec<SpecTableDef>,
}

/// One `[[table]]` entry of `data/spec_tables.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecTableDef {
    /// Table id; also the generated file `data/generated/spec/<id>.json`.
    pub id: Box<str>,
    /// The Markdown file, relative to the repository root ([`SpecSource::Docs`]).
    pub file: PathBuf,
    /// The heading text of the section that holds the table (without the `#`s).
    pub heading: Box<str>,
    /// The expected column header, cell by cell; absent = not pinned here (T18 decides whether every table pins it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<Box<str>>>,
}

impl SpecTablesConfig {
    /// Parses the TOML text of `data/spec_tables.toml`; table ids must be unique.
    pub fn parse(text: &str, origin: &Path) -> Result<SpecTablesConfig, DatagenError> {
        let cfg: SpecTablesConfig = toml::from_str(text).map_err(|e| DatagenError::Parse {
            file: origin.display().to_string().into(),
            detail: e.to_string(),
        })?;
        for (i, t) in cfg.tables.iter().enumerate() {
            if cfg.tables[..i].iter().any(|u| u.id == t.id) {
                return Err(DatagenError::Parse {
                    file: origin.display().to_string().into(),
                    detail: format!("duplicate table id `{}`", t.id),
                });
            }
        }
        Ok(cfg)
    }

    /// Reads and parses [`crate::PipelineConfig::spec_tables`] (a file on disk or the text the server embeds).
    pub fn read(input: &InputFile) -> Result<SpecTablesConfig, DatagenError> {
        Self::parse(&input.read()?, Path::new(&*input.name()))
    }

    /// Reads and parses a file.
    pub fn load(path: &Path) -> Result<SpecTablesConfig, DatagenError> {
        let text = std::fs::read_to_string(path).map_err(|source| DatagenError::Io {
            path: path.to_owned(),
            source,
        })?;
        Self::parse(&text, path)
    }
}

/// The ingested tables: one typed row list per table of [`SpecTablesConfig`], ready to become `CoSpec`s on attacks and
/// data in `Rules`. Each field is the row list of the table id of the same name (an id the config does not list
/// stays empty).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpecTables {
    /// `co_catalogue`: 04 §2.14.
    pub co_catalogue: Vec<CoCatalogueRow>,
    /// `co_defaults`: 04 §2.5 (D1-D6).
    pub co_defaults: Vec<CoDefaultRow>,
    /// `status_summary`: 03 §4.1, in `StatusType` order.
    pub status_summary: Vec<StatusRule>,
    /// `faction_modifiers`: 05 §5.1.
    pub faction_modifiers: Vec<FactionModifierRow>,
    /// `scaling_coefficients`: 05 §6.1.
    pub scaling_coefficients: Option<ScalingTables>,
    /// The ids ingested, in config order.
    pub ids: Vec<Box<str>>,
}

/// The table ids this crate has a parser for.
pub const KNOWN_TABLES: [&str; 5] = [
    "co_catalogue",
    "co_defaults",
    "status_summary",
    "faction_modifiers",
    "scaling_coefficients",
];

impl SpecTables {
    /// The canonical JSON of each table: `spec/<id>.json` (pipeline.md §8.1).
    pub fn json_files(&self) -> BTreeMap<PathBuf, String> {
        let mut out = BTreeMap::new();
        for id in &self.ids {
            let text = match &**id {
                "co_catalogue" => crate::emit::canonical_json(&self.co_catalogue),
                "co_defaults" => crate::emit::canonical_json(&self.co_defaults),
                "status_summary" => crate::emit::canonical_json(&self.status_summary),
                "faction_modifiers" => crate::emit::canonical_json(&self.faction_modifiers),
                "scaling_coefficients" => crate::emit::canonical_json(&self.scaling_coefficients),
                _ => continue,
            };
            out.insert(PathBuf::from(format!("spec/{id}.json")), text);
        }
        out
    }

    /// `Manifest.spec_rev`: SHA-256 (first 16 hex digits) of the ingested tables' canonical JSON, in id order.
    pub fn rev(&self) -> Box<str> {
        use sha2::Digest;
        let mut h = sha2::Sha256::new();
        for (path, text) in self.json_files() {
            h.update(path.to_string_lossy().as_bytes());
            h.update([0]);
            h.update(text.as_bytes());
        }
        let d = h.finalize();
        d.iter()
            .take(8)
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
            .into()
    }
}

fn parse_table(
    id: &str,
    md: &str,
    def: &SpecTableDef,
    out: &mut SpecTables,
) -> Result<(), DatagenError> {
    let tables = md::section_tables(md, &def.heading, id)?;
    if let Some(cols) = &def.columns {
        let want: Vec<&str> = cols.iter().map(|c| &**c).collect();
        md::check_header(&tables[0], &want, id)?;
    }
    match id {
        "co_catalogue" => out.co_catalogue = co::parse_catalogue(&tables[0], id)?,
        "co_defaults" => out.co_defaults = co::parse_defaults(&tables[0], id)?,
        "status_summary" => out.status_summary = status::parse_status(&tables[0], id)?,
        "faction_modifiers" => out.faction_modifiers = enemy::parse_factions(&tables[0], id)?,
        "scaling_coefficients" => {
            let prose = md::section_prose(md, &def.heading, id)?;
            out.scaling_coefficients = Some(enemy::parse_scaling(&tables, &prose, id)?);
        }
        _ => return Err(md::err(id, "no parser for this table id")),
    }
    Ok(())
}

fn read_ingested(tree: &InputTree, id: &str, out: &mut SpecTables) -> Result<(), DatagenError> {
    let rel = PathBuf::from(format!("{id}.json"));
    let text = tree.read(&rel)?.ok_or_else(|| DatagenError::Config {
        detail: format!("ingested spec table {id}.json (data/generated/spec/) is missing"),
    })?;
    let bad = |e: serde_json::Error| md::err(id, format!("{id}.json: {e}"));
    match id {
        "co_catalogue" => out.co_catalogue = serde_json::from_str(&text).map_err(bad)?,
        "co_defaults" => out.co_defaults = serde_json::from_str(&text).map_err(bad)?,
        "status_summary" => out.status_summary = serde_json::from_str(&text).map_err(bad)?,
        "faction_modifiers" => out.faction_modifiers = serde_json::from_str(&text).map_err(bad)?,
        "scaling_coefficients" => {
            out.scaling_coefficients = serde_json::from_str(&text).map_err(bad)?
        }
        _ => return Err(md::err(id, "no parser for this table id")),
    }
    Ok(())
}

/// Reads every table of `cfg` from the spec Markdown ([`SpecSource::Docs`], checking headings and column headers) or
/// from the ingested JSON ([`SpecSource::Ingested`], the in-app refresh). A list without tables (the server's
/// placeholder, NEW-CR-1) is [`DatagenError::Config`] naming `data/spec_tables.toml`.
pub fn ingest_spec_tables(
    spec: &SpecSource,
    cfg: &SpecTablesConfig,
) -> Result<SpecTables, DatagenError> {
    if cfg.tables.is_empty() {
        return Err(DatagenError::Config {
            detail: format!(
                "{SPEC_TABLES_FILE} lists no spec tables (missing when this binary was built?)"
            ),
        });
    }
    let mut out = SpecTables::default();
    for def in &cfg.tables {
        let id = &*def.id;
        if !KNOWN_TABLES.contains(&id) {
            return Err(md::err(id, "no parser for this table id"));
        }
        match spec {
            SpecSource::Docs(root) => {
                let path = root.join(&def.file);
                let md = std::fs::read_to_string(&path).map_err(|source| DatagenError::Io {
                    path: path.clone(),
                    source,
                })?;
                parse_table(id, &md, def, &mut out)?;
            }
            SpecSource::Ingested(tree) => read_ingested(tree, id, &mut out)?,
        }
        out.ids.push(def.id.clone());
    }
    Ok(out)
}

/// `wfd-datagen spec-tables --check`: the generated `spec/*.json` under `generated` equal what the Markdown gives now;
/// a difference is [`DatagenError::Stale`] naming the files.
pub fn check_generated(tables: &SpecTables, generated: &Path) -> Result<(), DatagenError> {
    let mut stale = Vec::new();
    for (rel, text) in tables.json_files() {
        let path = generated.join(&rel);
        match std::fs::read_to_string(&path) {
            Ok(t) if t == text => {}
            _ => stale.push(rel.display().to_string()),
        }
    }
    if stale.is_empty() {
        Ok(())
    } else {
        Err(DatagenError::Stale {
            what: "data/generated/spec".into(),
            detail: format!(
                "{} differ from docs/mechanics/ (run `wfd-datagen spec-tables`): {}",
                stale.len(),
                stale.join(", ")
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::pipeline_md;

    /// The example of pipeline.md §5.2 is a valid `data/spec_tables.toml`, and its ids are the generated files of §8.1.
    #[test]
    fn pipeline_md_example_parses() {
        let md = pipeline_md();
        let block = md
            .split("```toml")
            .skip(1)
            .map(|b| b.split("```").next().unwrap())
            .find(|b| b.contains("[[table]]"))
            .expect("the [[table]] example of §5.2");
        let cfg = SpecTablesConfig::parse(block, Path::new("pipeline.md")).unwrap();
        let ids: Vec<&str> = cfg.tables.iter().map(|t| &*t.id).collect();
        // Five tables since the contract review (DC-19: the CO defaults of 04 §2.5 are the fifth).
        assert_eq!(
            ids,
            [
                "co_catalogue",
                "co_defaults",
                "status_summary",
                "faction_modifiers",
                "scaling_coefficients"
            ]
        );
        assert!(md.contains(&format!("spec/{{{}}}.json", ids.join(","))));
        let co = &cfg.tables[0];
        assert_eq!(
            co.file,
            Path::new("docs/mechanics/04-conditional-bonuses-and-buffs.md")
        );
        // The pinned header is the 04 §2.14 header row, "Data attack" included (request T02c-R1).
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = std::fs::read_to_string(root.join(&co.file)).unwrap();
        let header = format!(
            "| {} |",
            co.columns
                .as_ref()
                .expect("co_catalogue pins its columns")
                .join(" | ")
        );
        assert!(spec.lines().any(|l| l == header), "{header}");
        assert!(cfg.tables[2].columns.is_none());
        // Every file named exists and contains its heading.
        for t in &cfg.tables {
            let text = std::fs::read_to_string(root.join(&t.file)).unwrap();
            assert!(
                text.lines()
                    .any(|l| l.starts_with('#') && l.trim_start_matches('#').trim() == &*t.heading),
                "{}",
                t.heading
            );
        }
    }

    fn repo() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn ingest_docs() -> SpecTables {
        let cfg = SpecTablesConfig::load(&repo().join(crate::SPEC_TABLES_FILE)).unwrap();
        ingest_spec_tables(&SpecSource::Docs(repo()), &cfg).unwrap()
    }

    /// testing.md §4 "Spec tables": each ingested table has a golden JSON snapshot.
    #[test]
    fn spec_table_snapshots() {
        let t = ingest_docs();
        assert_eq!(t.ids.len(), KNOWN_TABLES.len());
        assert!(t.co_catalogue.len() >= 202, "04 §2.14 has 202 rows");
        insta::assert_json_snapshot!("co_catalogue", t.co_catalogue);
        insta::assert_json_snapshot!("co_defaults", t.co_defaults);
        insta::assert_json_snapshot!("status_summary", t.status_summary);
        insta::assert_json_snapshot!("faction_modifiers", t.faction_modifiers);
        insta::assert_json_snapshot!("scaling_coefficients", t.scaling_coefficients);
    }

    /// The committed `data/generated/spec/` is current (`wfd-datagen spec-tables --check`).
    #[test]
    fn generated_spec_tables_are_current() {
        check_generated(&ingest_docs(), &repo().join(crate::GENERATED_DIR)).unwrap();
    }

    /// A reformatted table is noticed, never misread: a changed header is an error.
    #[test]
    fn a_changed_header_fails() {
        let cfg = SpecTablesConfig::load(&repo().join(crate::SPEC_TABLES_FILE)).unwrap();
        let def = cfg
            .tables
            .iter()
            .find(|t| &*t.id == "status_summary")
            .unwrap();
        let md = std::fs::read_to_string(repo().join(&def.file))
            .unwrap()
            .replace("| s | Proc | D0 (s) |", "| s | Proc name | D0 (s) |");
        let mut out = SpecTables::default();
        assert!(matches!(
            parse_table("status_summary", &md, def, &mut out),
            Err(DatagenError::SpecTable { .. })
        ));
        // A list without tables (the server's placeholder) names data/spec_tables.toml (NEW-CR-1).
        let empty = SpecTablesConfig { tables: Vec::new() };
        assert!(matches!(
            ingest_spec_tables(&SpecSource::Docs(repo()), &empty),
            Err(DatagenError::Config { detail }) if detail.contains("data/spec_tables.toml")
        ));
    }

    /// The ingested JSON reads back into the same tables (`SpecSource::Ingested`, the in-app refresh).
    #[test]
    fn ingested_json_round_trips() {
        let t = ingest_docs();
        let tree = InputTree::Dir(repo().join(crate::GENERATED_DIR).join("spec"));
        let cfg = SpecTablesConfig::load(&repo().join(crate::SPEC_TABLES_FILE)).unwrap();
        let back = ingest_spec_tables(&SpecSource::Ingested(tree), &cfg).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.rev(), t.rev());
    }

    #[test]
    fn duplicates_and_unknown_keys_are_errors() {
        let dup = "[[table]]\nid = \"a\"\nfile = \"x.md\"\nheading = \"h\"\n[[table]]\nid = \"a\"\nfile = \"y.md\"\nheading = \"g\"\n";
        assert!(matches!(
            SpecTablesConfig::parse(dup, Path::new("t")),
            Err(DatagenError::Parse { .. })
        ));
        let unknown = "[[table]]\nid = \"a\"\nfile = \"x.md\"\nheading = \"h\"\ncolumn = []\n";
        assert!(SpecTablesConfig::parse(unknown, Path::new("t")).is_err());
    }
}
