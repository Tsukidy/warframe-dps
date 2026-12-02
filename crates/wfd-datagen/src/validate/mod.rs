//! Validation (pipeline.md §7): schema, references, class, element order, applicability, squad auras (no buff item for
//! a squadmate's Corrosive Projection or Shield Disruption, which are T-23 options; contract review M-19), binding,
//! unbound numbers, rank scaling, fingerprint, upgrade types, ranges and units (`duration` ≥ 0, 0 = no expiry; DC-21),
//! rule invariants, Incarnon completeness, cross-source, coverage, exalted and zoom gates (N-1, P3-2), spec anchors,
//! and the carried rules of T19: the Tennokai window entry (07 E-7.17, T08b-3) and the one-row "Fire/Charge Rate" line
//! (06 E-6.4, T08a-R1). Owner: T19 (each check with a passing and a failing fixture under `tests/fixtures/curated/`,
//! testing.md §3; tests `validate::tests`).
//!
//! [`validate`] runs the checks that read the curated files and the joined catalogue (before derive); the checks that
//! need derived records (compatibility slots, rule tables, the bundle's anchors) run in [`validate_bundle`] after
//! derive (`emit::run_build`). The fingerprint check and its auto-patching are part of the merge
//! (`curated::merge::apply_file`), which already changed the generated data when the checks run. Cross-source is
//! T18's (`join::base::cross_source`).

mod bundle;
mod checks;
mod coverage;
#[cfg(test)]
mod tests;

pub use bundle::{
    MELEE_ROLES, SPEC_ANCHORS, exalted_counts, melee_only, ranged_only, validate_bundle,
};
pub use checks::{ItemCtx, check_item};
pub use coverage::{AllowUnmodelled, CoverageFile, CoverageRow, PriorityFile, coverage_rows};

use crate::derive::overrides::Overrides;
use crate::{DatagenError, Joined, PipelineConfig, Report, SpecSource};
use std::collections::BTreeMap;
use std::path::PathBuf;
use wfd_model::curated::{AttackOverrideFile, CuratedTree, WeaponOverrideFile};

/// One row of 01 Table 4.3-A (the exalted Strength models): the weapons it names, the model and the per-rank values.
#[derive(Debug, Clone, PartialEq)]
pub struct ExaltedRow {
    /// Data names of the weapons of the row.
    pub weapons: Vec<String>,
    /// 1, 2 or 3; 0 for `none` / `out_of_scope`.
    pub model: u8,
    /// The first four values of the row (ranks 0-3).
    pub values: Vec<f64>,
    /// Further four-value series of the row's value cell, for the attacks that have their own table (Noctua's
    /// active attack 2000 / 2250 / 2500 / 2750, Glory's alternate fire, Balefire's charged shot): the values an
    /// `AttackFireOverride.exalted_s` may take besides `values` (contract review N-1). Series inside a remark marked
    /// UNVERIFIED (Shadow Claws' infobox row) are not listed.
    pub attack_values: Vec<Vec<f64>>,
}

/// Thresholds and allow-lists of `data/validation/`: `base.toml` (T18: cross-source allow-lists, join thresholds) and
/// `coverage/<task>.toml` (ratcheting minimums per curation batch), plus what the checks read besides the catalogue:
/// the curated tree, the override files, `data/curated/priority.toml` and the cited spec rows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ValidationConfig {
    /// The curated tree (item files, Incarnon families, rule tables).
    pub curated: CuratedTree,
    /// `overrides/weapons/**` (the exalted and zoom gates).
    pub weapon_overrides: Vec<(PathBuf, WeaponOverrideFile)>,
    /// `overrides/attacks/*.toml` (zoom levels).
    pub attack_overrides: Vec<(PathBuf, AttackOverrideFile)>,
    /// `data/validation/coverage/*.toml` by path.
    pub coverage: Vec<(PathBuf, CoverageFile)>,
    /// `data/curated/priority.toml`.
    pub priority: Option<PriorityFile>,
    /// 01 Table 4.3-A rows (from the spec Markdown; empty when the run reads ingested tables only).
    pub exalted_rows: Vec<ExaltedRow>,
}

impl ValidationConfig {
    /// Reads the validation inputs of a run.
    pub fn load(
        cfg: &PipelineConfig,
        curated: &CuratedTree,
        ov: &Overrides,
    ) -> Result<ValidationConfig, DatagenError> {
        let mut coverage = Vec::new();
        if let Some(tree) = &cfg.validation {
            let mut files = tree.files()?;
            files.sort_by(|a, b| a.0.cmp(&b.0));
            for (rel, text) in files {
                let in_cov = rel.parent().is_some_and(|p| p.ends_with("coverage"));
                if in_cov && rel.extension().is_some_and(|e| e == "toml") {
                    let f: CoverageFile = wfd_model::curated::parse_toml(&rel, &text)
                        .map_err(|e| schema_error(&rel.display().to_string(), &e.message))?;
                    coverage.push((rel, f));
                }
            }
        }
        let priority = match cfg.curated.read(std::path::Path::new("priority.toml"))? {
            Some(text) => Some(
                wfd_model::curated::parse_toml(std::path::Path::new("priority.toml"), &text)
                    .map_err(|e| schema_error("priority.toml", &e.message))?,
            ),
            None => None,
        };
        let exalted_rows = match &cfg.spec {
            SpecSource::Docs(dir) => {
                let p = dir.join("01-damage-composition.md");
                std::fs::read_to_string(&p)
                    .map(|t| parse_table_4_3_a(&t))
                    .unwrap_or_default()
            }
            SpecSource::Ingested(_) => Vec::new(),
        };
        Ok(ValidationConfig {
            curated: curated.clone(),
            weapon_overrides: ov.weapons.clone(),
            attack_overrides: ov.attacks.clone(),
            coverage,
            priority,
            exalted_rows,
        })
    }
}

fn schema_error(file: &str, detail: &str) -> DatagenError {
    let mut r = Report::default();
    r.error(
        wfd_model::message::DataKey::CheckSchema
            .message()
            .arg("file", file)
            .arg("detail", detail),
    );
    DatagenError::Validation {
        report: Box::new(r),
    }
}

/// The rows of 01 Table 4.3-A: weapon names (first cell, comma-separated, parenthesised remarks dropped), the model
/// (third cell: 1, 2, 3, else 0) and the first four numbers after `s =`, `m =` or `p =` in the fourth cell.
pub fn parse_table_4_3_a(md: &str) -> Vec<ExaltedRow> {
    let mut out = Vec::new();
    let Some(start) = md.find("Table 4.3-A. ") else {
        return out;
    };
    let mut in_table = false;
    for line in md[start..].lines() {
        let l = line.trim();
        if !l.starts_with('|') {
            if in_table {
                break;
            }
            continue;
        }
        in_table = true;
        let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() < 4 || cells[0].starts_with("---") || cells[0].starts_with("Weapons") {
            continue;
        }
        let model = cells[2]
            .chars()
            .next()
            .and_then(|c| c.to_digit(10))
            .unwrap_or(0) as u8;
        let names: Vec<String> = cells[0]
            .split(',')
            .map(|s| s.split('(').next().unwrap_or("").trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        let v = cells[3];
        let after = ["s = ", "m = ", "p = "]
            .iter()
            .find_map(|k| v.find(k).map(|i| &v[i + k.len()..]));
        let values: Vec<f64> = after
            .map(|t| {
                t.split('/')
                    .take(4)
                    .filter_map(|x| {
                        x.split_whitespace()
                            .next()
                            .and_then(|n| n.trim_end_matches(';').parse().ok())
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(ExaltedRow {
            weapons: names,
            model,
            attack_values: four_value_series(v)
                .into_iter()
                .filter(|s| *s != values)
                .collect(),
            values,
        });
    }
    out
}

/// Every `a / b / c / d` series of numbers in a Table 4.3-A value cell, in order, outside parenthesised remarks that
/// say UNVERIFIED.
fn four_value_series(cell: &str) -> Vec<Vec<f64>> {
    let mut text = String::with_capacity(cell.len());
    let mut rest = cell;
    while let Some(open) = rest.find('(') {
        text.push_str(&rest[..open]);
        let close = rest[open..].find(')').map_or(rest.len(), |c| open + c + 1);
        let remark = &rest[open..close];
        if !remark.contains("UNVERIFIED") {
            text.push_str(remark);
        }
        rest = &rest[close..];
    }
    text.push_str(rest);
    let re = regex::Regex::new(
        r"(\d+(?:\.\d+)?)\s*/\s*(\d+(?:\.\d+)?)\s*/\s*(\d+(?:\.\d+)?)\s*/\s*(\d+(?:\.\d+)?)",
    )
    .expect("static pattern");
    re.captures_iter(&text)
        .map(|c| (1..=4).filter_map(|i| c[i].parse().ok()).collect())
        .collect()
}

/// Runs every check of pipeline.md §7 that reads the curated files and the catalogue on `j`: errors and warnings go
/// into `report` (a check that finds an error does not stop the others); `Err` only when the checks cannot run at all.
pub fn validate(j: &Joined, v: &ValidationConfig, report: &mut Report) -> Result<(), DatagenError> {
    let index: BTreeMap<&str, usize> = j
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| (it.unique_name.as_str(), i))
        .collect();
    let weapons: BTreeMap<&str, &str> = j
        .weapons
        .iter()
        .map(|w| (w.unique_name.as_str(), &*w.name))
        .collect();
    let sets: std::collections::BTreeSet<&str> =
        j.sets.iter().map(|s| s.unique_name.as_str()).collect();
    for (path, f) in &v.curated.items {
        let item = index.get(f.id.as_str()).map(|i| &j.items[*i]);
        let cx = ItemCtx {
            path,
            file: f,
            item,
            rules: &v.curated.rules,
            weapons: &weapons,
            set_exists: sets.contains(f.id.as_str()),
        };
        check_item(&cx, report);
    }
    checks::check_duplicate_ids(&v.curated, report);
    checks::check_perks(&v.curated, &v.curated.rules, &weapons, report);
    checks::check_incarnon(&v.curated, &weapons, report);
    // Upgrade types: every item with effects (tier 1 included).
    for it in &j.items {
        checks::check_upgrade_types(it, report);
        // Tier-1 text loss (T20-R1): what WFCD `levelStats` drops of the wiki Description.
        checks::check_tier1_text_loss(it, report);
    }
    coverage::check_coverage(j, v, report);
    Ok(())
}
