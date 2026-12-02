//! Coverage (pipeline.md §7 "Coverage"): `data/validation/coverage/<task>.toml`, one file per curation batch with
//! ratcheting minimums (0 until the batch raises its own), and the coverage targets reported as progress
//! (`data/curated/priority.toml`: the inspiration's parity set; every arcane with a damage `UpgradeType`).

use super::ValidationConfig;
use crate::Report;
use crate::join::{Joined, JoinedItemSource};
use crate::report::TargetProgress;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::message::DataKey;
use wfd_model::{EffectStatus, UniqueName};

fn one() -> u32 {
    1
}

/// `data/validation/coverage/<task>.toml` (owned by the curation task named in `task`).
///
/// ```toml
/// schema = 1
/// task = "T20"
/// dirs = ["weapon_mod/rifle", "weapon_mod/shotgun"]   # the batch's directories under data/curated/
/// [min_modelled]
/// weapon_mod = 0                                      # curated files of the kind under `dirs`, status ≠ unmodelled
/// [[allow_unmodelled]]
/// id = "/Lotus/Upgrades/Mods/…"
/// reason = "count_within (R-2)"
/// ```
///
/// T29's file also takes the key `exalted`: the number of `Class = "Exalted Weapon"` records with an `exalted` entry
/// (pipeline.md §7 "Exalted and zoom gates", P3-2).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageFile {
    /// File format version (1).
    #[serde(default = "one")]
    pub schema: u32,
    /// The curation task (`"T20"`).
    pub task: Box<str>,
    /// The batch's directories under `data/curated/` (a file counts when its path starts with one).
    #[serde(default)]
    pub dirs: Vec<Box<str>>,
    /// Minimum modelled count per kind directory (`weapon_mod`, `incarnon`, …) or `exalted`.
    #[serde(default)]
    pub min_modelled: BTreeMap<Box<str>, u32>,
    /// Items that cannot be encoded yet, with the reason (an R-2 construct): left out of the targets' missing lists.
    #[serde(default)]
    pub allow_unmodelled: Vec<AllowUnmodelled>,
    /// Free-text remarks of the batch (not read by the checks).
    #[serde(default)]
    pub notes: Box<str>,
}

/// One `[[allow_unmodelled]]` row.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowUnmodelled {
    /// The item (uniqueName, or the `wfd:` id of a non-catalogue item).
    pub id: UniqueName,
    /// Why it cannot be encoded yet (the R-2 construct, the missing engine feature).
    pub reason: Box<str>,
}

/// `data/curated/priority.toml` (owner T19): the order of `curate todo` and the parity-set target.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriorityFile {
    /// File format version (1).
    #[serde(default = "one")]
    pub schema: u32,
    /// Where the lists come from (the inspiration bundle's lines, spec sections).
    #[serde(default)]
    pub sources: Vec<Box<str>>,
    /// Free-text remarks (not read by the checks).
    #[serde(default)]
    pub notes: Box<str>,
    /// English names of the items of the inspiration's parity set (first in `curate todo`; the `parity_set` target).
    #[serde(default)]
    pub parity: Vec<Box<str>>,
    /// English names of further meta items (after the parity set in `curate todo`).
    #[serde(default)]
    pub meta: Vec<Box<str>>,
}

impl PriorityFile {
    /// The priority of an English name: 0 parity set, 1 meta, 2 the rest.
    pub fn rank(&self, name: &str) -> u8 {
        if self.parity.iter().any(|n| &**n == name) {
            0
        } else if self.meta.iter().any(|n| &**n == name) {
            1
        } else {
            2
        }
    }
}

/// The modelled count of one coverage file per key (`exalted` excluded: [`super::validate_bundle`] counts it).
pub fn counts(f: &CoverageFile, v: &ValidationConfig) -> BTreeMap<Box<str>, u32> {
    let mut out: BTreeMap<Box<str>, u32> = BTreeMap::new();
    let under = |p: &std::path::Path| f.dirs.iter().any(|d| p.starts_with(&**d));
    for (p, it) in &v.curated.items {
        if under(p) && it.status != EffectStatus::Unmodelled {
            *out.entry(it.kind.dir().into()).or_default() += 1;
        }
    }
    for (p, fam) in &v.curated.incarnon {
        if under(p) {
            *out.entry("incarnon".into()).or_default() += fam
                .perks
                .iter()
                .filter(|x| x.status != EffectStatus::Unmodelled)
                .count() as u32;
        }
    }
    out
}

/// Coverage minimums (error below a stated minimum) and the targets (progress, never an error).
pub fn check_coverage(j: &Joined, v: &ValidationConfig, report: &mut Report) {
    let mut allowed: BTreeSet<&str> = BTreeSet::new();
    for (path, f) in &v.coverage {
        let c = counts(f, v);
        for (kind, min) in &f.min_modelled {
            if &**kind == "exalted" {
                continue;
            }
            let n = c.get(kind).copied().unwrap_or(0);
            if n < *min {
                report.error(
                    DataKey::CheckCoverage
                        .message()
                        .arg("kind", format!("{kind} ({})", path.display()))
                        .arg("count", n)
                        .arg("minimum", *min),
                );
            }
        }
        allowed.extend(f.allow_unmodelled.iter().map(|a| a.id.as_str()));
    }
    let modelled = |s: EffectStatus| s.in_optimizer_pool();
    if let Some(p) = &v.priority {
        let mut t = TargetProgress {
            target: "parity_set".into(),
            ..Default::default()
        };
        let mut unresolved: Vec<&str> = Vec::new();
        for name in p.parity.iter().chain(&p.meta) {
            if !j.items.iter().any(|i| *i.name == **name) {
                unresolved.push(name);
            }
        }
        if !unresolved.is_empty() {
            report.warning(
                DataKey::CheckReferences
                    .message()
                    .arg("file", "priority.toml")
                    .arg(
                        "id",
                        format!("not in the catalogue: {}", unresolved.join(", ")),
                    ),
            );
        }
        for name in &p.parity {
            let Some(it) = j.items.iter().find(|i| *i.name == **name) else {
                continue;
            };
            t.total += 1;
            if modelled(it.status) {
                t.modelled += 1;
            } else if !allowed.contains(it.unique_name.as_str()) {
                t.missing.push(it.unique_name.clone());
            }
        }
        report.targets.push(t);
    }
    let mut t = TargetProgress {
        target: "damage_arcanes".into(),
        ..Default::default()
    };
    for it in j
        .items
        .iter()
        .filter(|i| i.source == JoinedItemSource::Arcane)
    {
        let damage = it.wiki_arcane.as_ref().is_some_and(|a| {
            a.upgrade_types.iter().any(|u| {
                u.contains("DAMAGE")
                    || u.starts_with("WEAPON_CRIT")
                    || u.contains("FIRE_ITERATIONS")
            })
        });
        if !damage {
            continue;
        }
        t.total += 1;
        if modelled(it.status) {
            t.modelled += 1;
        } else if !allowed.contains(it.unique_name.as_str()) {
            t.missing.push(it.unique_name.clone());
        }
    }
    report.targets.push(t);
}
