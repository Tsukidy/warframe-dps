//! `data/validation/base.toml` (pipeline.md §7, owner T18): the join thresholds of testing.md §4 and the
//! cross-source allow-list of pipeline.md §5.1 (weapons whose Public Export top-level stats sum or differ from the
//! wiki attacks for a documented reason). The coverage files `coverage/<task>.toml` are T19's.

use super::{JoinStats, Joined};
use crate::{DatagenError, InputTree, Report};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use wfd_model::message::DataKey;
use wfd_model::{Bundle, UniqueName};

/// A minimum match count `matched / of`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Threshold {
    /// At least this many records match.
    pub min_matched: u32,
    /// Out of (informational; the measured total is reported).
    #[serde(default)]
    pub of: u32,
}

/// The `[join]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JoinThresholds {
    #[serde(default)]
    pub wfcd_weapons_in_pe: Option<Threshold>,
    #[serde(default)]
    pub wiki_weapons_in_pe: Option<Threshold>,
    #[serde(default)]
    pub wiki_mods_in_pe: Option<Threshold>,
    #[serde(default)]
    pub wiki_frames_in_pe: Option<Threshold>,
}

/// The `[cross_source]` table.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossSource {
    /// Relative difference above which a field is reported (pipeline.md §5.1: 1e-4).
    #[serde(default = "tolerance")]
    pub tolerance: f64,
    /// Weapons (uniqueNames) whose difference is expected, each with its reason in a comment.
    #[serde(default)]
    pub allow: Vec<UniqueName>,
}

fn tolerance() -> f64 {
    1e-4
}

/// `data/validation/base.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseValidation {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub sources: Vec<Box<str>>,
    #[serde(default)]
    pub notes: Box<str>,
    #[serde(default)]
    pub join: JoinThresholds,
    #[serde(default)]
    pub cross_source: CrossSource,
}

impl BaseValidation {
    /// Reads `base.toml` of the validation tree; none (the in-app refresh, ruling T02c-R6) = no thresholds.
    pub fn load(tree: Option<&InputTree>) -> Result<BaseValidation, DatagenError> {
        let Some(t) = tree else {
            return Ok(BaseValidation {
                cross_source: CrossSource {
                    tolerance: tolerance(),
                    allow: Vec::new(),
                },
                ..BaseValidation::default()
            });
        };
        match t.read(Path::new("base.toml"))? {
            Some(text) => toml::from_str(&text).map_err(|e| DatagenError::Parse {
                file: "data/validation/base.toml".into(),
                detail: e.to_string(),
            }),
            None => Ok(BaseValidation::default()),
        }
    }
}

/// testing.md §4 "Join thresholds": a match count below its minimum is an error.
pub fn check_join_thresholds(s: &JoinStats, b: &BaseValidation, report: &mut Report) {
    for (name, (m, of), t) in [
        (
            "wfcd_weapons_in_pe",
            s.wfcd_weapons_in_pe,
            b.join.wfcd_weapons_in_pe,
        ),
        (
            "wiki_weapons_in_pe",
            s.wiki_weapons_in_pe,
            b.join.wiki_weapons_in_pe,
        ),
        ("wiki_mods_in_pe", s.wiki_mods_in_pe, b.join.wiki_mods_in_pe),
        (
            "wiki_frames_in_pe",
            s.wiki_frames_in_pe,
            b.join.wiki_frames_in_pe,
        ),
    ] {
        if let Some(t) = t
            && m < t.min_matched
        {
            report.error(DataKey::CheckRuleInvariants.message().arg(
                "what",
                format!("join {name}: {m}/{of} matched, minimum {}", t.min_matched),
            ));
        }
    }
}

/// Cross-source check (pipeline.md §5.1, §7): the wiki's first firing attack against the Public Export top-level
/// crit, status, fire rate, and the magazine and reload; a relative difference above the tolerance is a warning
/// unless the weapon is on the allow-list.
pub fn cross_source(j: &Joined, b: &Bundle, base: &BaseValidation, report: &mut Report) {
    let allow: BTreeSet<&UniqueName> = base.cross_source.allow.iter().collect();
    let tol = base.cross_source.tolerance;
    for w in &b.weapons {
        if allow.contains(&w.unique_name) {
            continue;
        }
        let Some(jw) = j.weapons.iter().find(|x| x.unique_name == w.unique_name) else {
            continue;
        };
        let Some(pe) = &jw.pe else { continue };
        let Some(a) = w.attacks.first() else { continue };
        let mut check = |field: &str, wiki: f64, pe: Option<f64>| {
            // The wiki rounds to its displayed decimals (2.67 for 2.66667): a difference within half a unit of the
            // wiki value's last decimal is rounding, not a conflict.
            let rounding = |x: f64| {
                let s = format!("{x}");
                let d = s.split_once('.').map_or(0, |(_, f)| f.len()) as i32;
                0.5 * 10f64.powi(-d)
            };
            if let Some(p) = pe
                && wiki.is_finite()
                && p.is_finite()
                && (wiki - p).abs() > (tol * wiki.abs().max(p.abs())).max(rounding(wiki)) + 1e-12
            {
                report.warning(
                    DataKey::CheckCrossSource
                        .message()
                        .arg("weapon", w.unique_name.to_string())
                        .arg("field", format!("{field}: wiki {wiki}, PE {p}")),
                );
            }
        };
        check("crit_chance", a.cc, pe.critical_chance);
        check("status_chance", a.sc, pe.proc_chance);
        if w.melee.is_none() {
            check("fire_rate", a.fire.rate, pe.fire_rate);
            if let Some(m) = &w.magazine {
                check("magazine", m.size, pe.magazine_size);
            }
            if let wfd_model::ReloadSpec::Standard { time } = w.reload {
                check("reload", time, pe.reload_time);
            }
        }
    }
}
