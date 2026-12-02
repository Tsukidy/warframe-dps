//! Emit (pipeline.md §8): canonical JSON of `data/generated/`, `REPORT.md`, `report.json`, licences, the optional
//! bundle; and the build driver behind [`crate::build()`]. Owner: T18.
//!
//! Canonical JSON (§8.1): pretty-printed, keys sorted, two-space indent, floats in the shortest round-trip form,
//! records sorted by uniqueName (within each file, in the dense-id order of `crate::derive`), so a game patch shows as a
//! small, readable diff. Every field that would vary between two builds of the same inputs is derived from the inputs:
//! `created_at` is the newest input timestamp, `curated_rev` a hash of the curated tree, `data_version`
//! `<PePin::label()>+<hash of the inputs>`, so `build --offline` twice gives identical files (testing.md §4).

use crate::derive::{self, Derived, PrevKeys};
use crate::fetch::{self, SourcesLock};
use crate::join;
use crate::join::base::{BaseValidation, check_join_thresholds};
use crate::spec_tables::{SpecTables, SpecTablesConfig, ingest_spec_tables};
use crate::{
    DatagenError, LuaLimits, PeRecords, PipelineConfig, PipelineStep, Progress, Report,
    StableKeySource, WfcdRecords, WikiRecords, check_cancel,
};
use serde::Serialize;
use sha2::Digest;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use wfd_model::{
    Bundle, Coverage, EffectStatus, LicenceNotice, SourceStamp, StableKey, UniqueName,
};

/// The game baseline of the spec (00 §1.1: Hotfix 44.1.4).
pub const GAME_BASELINE: &str = "Hotfix 44.1.4";

/// The result of [`crate::build()`] (pipeline.md §2).
#[derive(Debug, Clone)]
pub struct BuildOutput {
    /// The bundle (`wfd_data::encode_bundle` writes `bundle.bin`).
    pub bundle: Bundle,
    /// Its canonical JSON form.
    pub json: GeneratedJson,
    /// Coverage, unmatched records, conflicts, stale entries, warnings.
    pub report: Report,
}

/// The files of `data/generated/` (pipeline.md §8.1): path relative to the output directory → canonical text
/// (`manifest.json`, `weapons/primary.json`, …, `stable_keys.json`, `spec/*.json`, `REPORT.md`, `report.json`,
/// `LICENSE`). Writing them is the caller's choice (`wfd-datagen build --out DIR`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GeneratedJson {
    /// Relative path → file content.
    pub files: BTreeMap<PathBuf, String>,
}

/// The top-level files of the generated layout (pipeline.md §8.1) besides the directories of [`GENERATED_DIRS`].
pub const GENERATED_TOP_FILES: [&str; 12] = [
    "manifest.json",
    "sets.json",
    "stances.json",
    "combo_tables.json",
    "modular.json",
    "frames.json",
    "rules.json",
    "stable_keys.json",
    "retired_keys.json",
    "report.json",
    "REPORT.md",
    "LICENSE",
];

/// The directories of the generated layout (pipeline.md §8.1), whose `*.json` files a build owns.
pub const GENERATED_DIRS: [&str; 5] = ["weapons", "items", "enemies", "spec", "names"];

/// `true` when `rel` (relative to the output directory) is a path of the generated layout.
fn in_generated_layout(rel: &Path) -> bool {
    let parts: Vec<&std::ffi::OsStr> = rel.iter().collect();
    match parts.as_slice() {
        [f] => GENERATED_TOP_FILES
            .iter()
            .any(|g| std::ffi::OsStr::new(g) == *f),
        [d, _] => {
            GENERATED_DIRS.iter().any(|g| std::ffi::OsStr::new(g) == *d)
                && rel.extension().is_some_and(|e| e == "json")
        }
        _ => false,
    }
}

impl GeneratedJson {
    /// Writes every file under `dir` (directories created). A file of `dir` that the output does not have is removed
    /// only when its path belongs to the generated layout ([`GENERATED_TOP_FILES`], `*.json` directly under
    /// [`GENERATED_DIRS`]), so a stale generated file never survives a build and nothing else in `dir` is touched.
    pub fn write(&self, dir: &Path) -> Result<(), DatagenError> {
        let io = |path: &Path| {
            let path = path.to_owned();
            move |source| DatagenError::Io { path, source }
        };
        if dir.is_dir() {
            let mut stale = Vec::new();
            collect_files(dir, dir, &mut stale).map_err(io(dir))?;
            for rel in stale {
                if in_generated_layout(&rel) && !self.files.contains_key(&rel) {
                    std::fs::remove_file(dir.join(&rel)).map_err(io(&dir.join(&rel)))?;
                }
            }
        }
        for (rel, text) in &self.files {
            let path = dir.join(rel);
            if let Some(p) = path.parent() {
                std::fs::create_dir_all(p).map_err(io(p))?;
            }
            std::fs::write(&path, text).map_err(io(&path))?;
        }
        Ok(())
    }
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            collect_files(root, &p, out)?;
        } else if let Ok(rel) = p.strip_prefix(root) {
            out.push(rel.to_owned());
        }
    }
    Ok(())
}

/// The canonical JSON text of a value (pipeline.md §8.1): keys sorted, two-space indent, shortest round-trip floats,
/// one trailing newline.
pub fn canonical_json<T: Serialize + ?Sized>(v: &T) -> String {
    let value = serde_json::to_value(v).expect("bundle types serialize to JSON");
    let mut s = serde_json::to_string_pretty(&sort(value)).expect("JSON values serialize");
    s.push('\n');
    s
}

fn sort(v: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Object(m) => {
            let sorted: BTreeMap<String, Value> =
                m.into_iter().map(|(k, v)| (k, sort(v))).collect();
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sort).collect()),
        x => x,
    }
}

fn hex(bytes: &[u8], n: usize) -> String {
    bytes.iter().take(n).map(|b| format!("{b:02x}")).collect()
}

/// The parsed sources plus the raw evaluated `Module:Stances/data` (07 E-7.0 needs the module value itself).
struct Parsed {
    lock: SourcesLock,
    wiki: WikiRecords,
    pe: PeRecords,
    wfcd: WfcdRecords,
    stances_raw: serde_json::Value,
}

fn parse(cfg: &PipelineConfig, report: &mut Report) -> Result<Parsed, DatagenError> {
    let inputs = fetch::read_inputs(cfg)?;
    let values = crate::eval_wiki_modules(&inputs.wiki, &LuaLimits::default())?;
    let revids: BTreeMap<&str, u32> = inputs.wiki.iter().map(|s| (&*s.title, s.revid)).collect();
    let mut wiki = WikiRecords::from_modules(&values, report)?;
    wiki.modules = values.keys().map(|t| (t.clone(), revids[&**t])).collect();
    let mut pe = PeRecords::parse(&inputs.pe, report)?;
    if let Some(pin) = &inputs.lock.pe {
        pe.build_label = pin.label().map(Into::into);
        pe.hashes = pin
            .manifests
            .iter()
            .map(|(k, v)| (k.as_str().into(), v.as_str().into()))
            .collect();
    }
    let wfcd = WfcdRecords::parse(
        inputs.lock.wfcd.as_ref().map(|w| w.tag.as_str()),
        &inputs.wfcd,
        report,
    )?;
    let stances_raw = values
        .get("Module:Stances/data")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    Ok(Parsed {
        lock: inputs.lock,
        wiki,
        pe,
        wfcd,
        stances_raw,
    })
}

/// The previous key tables of a build (pipeline.md §5.3).
fn prev_keys(cfg: &PipelineConfig) -> Result<PrevKeys, DatagenError> {
    match &cfg.stable_keys {
        StableKeySource::File(path) => {
            let read = |p: &Path| -> Result<Vec<(StableKey, UniqueName)>, DatagenError> {
                match std::fs::read_to_string(p) {
                    Ok(t) => serde_json::from_str(&t).map_err(|e| DatagenError::Parse {
                        file: p.display().to_string().into(),
                        detail: e.to_string(),
                    }),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
                    Err(source) => Err(DatagenError::Io {
                        path: p.to_owned(),
                        source,
                    }),
                }
            };
            let retired = path.with_file_name("retired_keys.json");
            Ok(PrevKeys {
                live: read(path)?,
                retired: read(&retired)?,
                global: true,
            })
        }
        StableKeySource::Embedded(list) => Ok(PrevKeys {
            live: list.clone(),
            retired: Vec::new(),
            global: false,
        }),
    }
}

/// SHA-256 of the curated tree's files (path and content), the build's `curated_rev`.
fn curated_rev(cfg: &PipelineConfig) -> Result<String, DatagenError> {
    let mut h = sha2::Sha256::new();
    for (p, text) in cfg.curated.files()? {
        if p.extension().is_some_and(|e| e == "toml") {
            h.update(p.to_string_lossy().as_bytes());
            h.update([0]);
            h.update(text.as_bytes());
        }
    }
    Ok(format!("sha256:{}", hex(&h.finalize(), 8)))
}

fn licences(wiki_modules: &[(Box<str>, u32)], wfcd_tag: Option<&str>) -> Vec<LicenceNotice> {
    vec![
        LicenceNotice {
            source: "wiki".into(),
            licence: "CC BY-NC-SA 3.0".into(),
            url: "https://creativecommons.org/licenses/by-nc-sa/3.0/".into(),
            attribution: "Contains data from wiki.warframe.com Lua modules (Warframe Wiki contributors), CC BY-NC-SA \
                          3.0; modified: converted, joined, normalized"
                .into(),
            modules: wiki_modules.to_vec(),
        },
        LicenceNotice {
            source: "pe".into(),
            licence: "Digital Extremes Public Export (identifiers and numbers WFCD already redistributes)".into(),
            url: "https://content.warframe.com/PublicExport/".into(),
            attribution: "Warframe content and data © Digital Extremes Ltd.; this project is not affiliated with \
                          Digital Extremes"
                .into(),
            modules: Vec::new(),
        },
        LicenceNotice {
            source: "wfcd".into(),
            licence: "MIT".into(),
            url: "https://github.com/WFCD/warframe-items".into(),
            attribution: format!(
                "WFCD warframe-items {}: Copyright (c) 2017 Kaptard",
                wfcd_tag.unwrap_or("")
            )
            .into(),
            modules: Vec::new(),
        },
    ]
}

/// `data/generated/LICENSE` (pipeline.md §10).
pub const LICENSE_TEXT: &str = "The data in this directory is derived from the Warframe Wiki (wiki.warframe.com) Lua \
data modules, licensed under the Creative Commons Attribution-NonCommercial-ShareAlike 3.0 Unported licence\n\
(CC BY-NC-SA 3.0): https://creativecommons.org/licenses/by-nc-sa/3.0/\n\n\
Changes: converted from Lua to JSON, joined with the DE Public Export (identifiers and numbers) and WFCD\n\
warframe-items (MIT, Copyright (c) 2017 Kaptard), normalized. The module titles and revision ids are listed in\n\
manifest.json (`licences`) and in data/NOTICE.md. You may share and adapt this data for non-commercial purposes\n\
under the same licence, with attribution.\n\n\
Warframe content and data © Digital Extremes Ltd. This project is not affiliated with Digital Extremes.\n";

/// `data/NOTICE.md` (pipeline.md §10): wiki modules with revids, WFCD MIT line, Public Export notice.
pub fn notice_md(m: &wfd_model::Manifest) -> String {
    let mut s = String::from(
        "# Data notices\n\nGenerated by `wfd-datagen build` from `data/sources.lock.toml` (pipeline.md §10). Publication of \
         the wiki-derived data is the user's decision (AD-11, Q-U1, pending): until then `data/generated/` is committed \
         to the private repository only, and nothing is published.\n\n## wiki.warframe.com\n\nContains data from \
         wiki.warframe.com Lua modules, CC BY-NC-SA 3.0 (https://creativecommons.org/licenses/by-nc-sa/3.0/); \
         modified: converted, joined, normalized.\n\n| Module | Revision |\n|---|---|\n",
    );
    if let Some(w) = m.licences.iter().find(|l| &*l.source == "wiki") {
        for (t, r) in &w.modules {
            s.push_str(&format!("| {t} | {r} |\n"));
        }
    }
    s.push_str(
        "\n## WFCD warframe-items\n\nMIT licence. Copyright (c) 2017 Kaptard. Names, descriptions and image names.\n\n\
         ## DE Public Export\n\nWarframe content and data © Digital Extremes Ltd.; used for identifiers and numbers that \
         WFCD already redistributes. This project is not affiliated with Digital Extremes.\n\n## Curated tables\n\n\
         `data/curated/` and `data/spec_tables.toml`: project licence.\n",
    );
    s
}

/// The build driver of [`crate::build()`]: parse (from the source cache only, never the network), join, derive,
/// effects, validate, emit, reporting each step to `progress` and checking `cancel` between steps. Its inputs are the
/// fields of [`PipelineConfig`]: the cache and lock, `curated`, `spec` with the list `spec_tables`, `validation`, and
/// `stable_keys` (pipeline.md §5.3: extended and emitted as `stable_keys.json` for
/// [`crate::StableKeySource::File`], session-local keys for [`crate::StableKeySource::Embedded`]).
pub fn run_build(
    cfg: &PipelineConfig,
    progress: &dyn Progress,
    cancel: &AtomicBool,
) -> Result<BuildOutput, DatagenError> {
    let mut report = Report::default();
    progress.step(PipelineStep::Parse, 0, 1);
    let p = parse(cfg, &mut report)?;
    check_cancel(cancel)?;
    progress.step(PipelineStep::Join, 0, 1);
    let mut j = join::join(&p.wiki, &p.pe, &p.wfcd)?;
    merge_report(&mut report, std::mem::take(&mut j.report));
    check_cancel(cancel)?;
    progress.step(PipelineStep::Derive, 0, 1);
    let curated = cfg.curated.load_curated()?;
    let ov = derive::overrides::load_overrides(&cfg.curated)?;
    let spec = ingest_spec_tables(&cfg.spec, &SpecTablesConfig::read(&cfg.spec_tables)?)?;
    let base = BaseValidation::load(cfg.validation.as_ref())?;
    check_join_thresholds(&j.stats, &base, &mut report);
    let prev = prev_keys(cfg)?;
    check_cancel(cancel)?;
    // Effects (tier 1, tier 3: T19's `effects::attach_effects`) and the checks of pipeline.md §7 (T19's
    // `validate::validate` on the catalogue, `validate::validate_bundle` on the derived bundle); tier 2 is the CO data
    // and `Rules` that derive writes (CONTRACTS.md "T18", "T19").
    progress.step(PipelineStep::Effects, 0, 1);
    crate::effects::attach_effects(
        &mut j,
        &crate::effects::EffectInputs::from_curated(&curated),
        &mut report,
    )?;
    let vcfg = crate::validate::ValidationConfig::load(cfg, &curated, &ov)?;
    crate::validate::validate(&j, &vcfg, &mut report)?;
    let derived =
        derive::derive_bundle(&j, &p.stances_raw, &curated, &ov, &spec, &prev, &mut report)?;
    check_cancel(cancel)?;
    progress.step(PipelineStep::Validate, 0, 1);
    crate::join::base::cross_source(&j, &derived.bundle, &base, &mut report);
    crate::validate::validate_bundle(&derived.bundle, &vcfg, &mut report);
    report.new_items = if prev.live.is_empty() && prev.retired.is_empty() {
        Vec::new()
    } else {
        derived.new_keys.clone()
    };
    if report.has_errors() {
        return Err(DatagenError::Validation {
            report: Box::new(report),
        });
    }
    progress.step(PipelineStep::Emit, 0, 1);
    let out = emit(cfg, &p, derived, &spec, &j.stats, report)?;
    check_cancel(cancel)?;
    Ok(out)
}

/// Merges `b` into `a`.
pub fn merge_report(a: &mut Report, b: Report) {
    a.errors.extend(b.errors);
    a.warnings.extend(b.warnings);
    a.conflicts.extend(b.conflicts);
    a.corrections.extend(b.corrections);
    a.unmatched.extend(b.unmatched);
    a.set_bonuses.extend(b.set_bonuses);
    for (t, m) in b.unknown_fields {
        for (f, n) in m {
            *a.unknown_fields
                .entry(t.clone())
                .or_default()
                .entry(f)
                .or_default() += n;
        }
    }
}

fn emit(
    cfg: &PipelineConfig,
    p: &Parsed,
    d: Derived,
    spec: &SpecTables,
    stats: &crate::join::JoinStats,
    mut report: Report,
) -> Result<BuildOutput, DatagenError> {
    let mut bundle = d.bundle;
    // Coverage per kind and status (domain-model.md §15.3).
    let mut cov: BTreeMap<Box<str>, BTreeMap<EffectStatus, u32>> = BTreeMap::new();
    for it in &bundle.items {
        *cov.entry(it.kind.slug().into())
            .or_default()
            .entry(it.status)
            .or_default() += 1;
        report.count_tier(it.kind.slug(), it.effect_tier);
    }
    report.coverage = Coverage(cov.clone());
    let sources: Vec<SourceStamp> = fetch::stamps(&p.lock);
    let created_at = sources
        .iter()
        .filter_map(|s| s.timestamp.as_deref())
        .max()
        .unwrap_or("")
        .to_owned();
    let curated_rev = curated_rev(cfg)?;
    let spec_rev = spec.rev();
    let mut h = sha2::Sha256::new();
    h.update(p.lock.to_toml().as_bytes());
    h.update(curated_rev.as_bytes());
    h.update(spec_rev.as_bytes());
    let label = p
        .lock
        .pe
        .as_ref()
        .and_then(|pin| pin.label())
        .unwrap_or_else(|| "unlabelled".into());
    let mut stamps = sources;
    stamps.push(SourceStamp {
        source: "spec".into(),
        id: "data/spec_tables.toml".into(),
        revision: spec_rev.clone(),
        timestamp: None,
    });
    stamps.push(SourceStamp {
        source: "curated".into(),
        id: "data/curated".into(),
        revision: curated_rev.as_str().into(),
        timestamp: None,
    });
    bundle.manifest = wfd_model::Manifest {
        schema_version: wfd_model::BUNDLE_SCHEMA_VERSION,
        data_version: format!("{label}+{}", hex(&h.finalize(), 4)).into(),
        game_baseline: GAME_BASELINE.into(),
        created_at: created_at.into(),
        sources: stamps,
        curated_rev: curated_rev.into(),
        spec_rev,
        licences: licences(
            &p.wiki.modules,
            p.lock.wfcd.as_ref().map(|w| w.tag.as_str()),
        ),
        coverage: Coverage(cov),
    };
    let mut files = bundle_files(&bundle, &d.weapon_files, &d.enemy_files);
    for (rel, text) in spec.json_files() {
        files.insert(rel, text);
    }
    files.insert(PathBuf::from("LICENSE"), LICENSE_TEXT.to_owned());
    files.insert(PathBuf::from("report.json"), canonical_json(&report));
    files.insert(
        PathBuf::from("REPORT.md"),
        crate::report::render_markdown(&report, &bundle, &p.lock, stats),
    );
    Ok(BuildOutput {
        bundle,
        json: GeneratedJson { files },
        report,
    })
}

/// The bundle records as the canonical JSON files of the `data/generated/` layout (pipeline.md §8.1): `manifest.json`,
/// `weapons/<file>.json`, `items/<file>.json` (every kind of `derive::ITEM_FILES`, the placed buffs, custom stats and
/// Incarnon perks included, T18b), `enemies/<module>.json`, `sets.json`, `stances.json`, `combo_tables.json`,
/// `modular.json`, `frames.json`, `rules.json`, `names/<locale>.json`, `stable_keys.json` and `retired_keys.json`
/// (when not empty). `weapon_files` and `enemy_files` name the file of each weapon and enemy (index = id). The spec
/// tables, the licence and the report are added by the build.
pub fn bundle_files(
    bundle: &wfd_model::Bundle,
    weapon_files: &[&str],
    enemy_files: &[Box<str>],
) -> BTreeMap<PathBuf, String> {
    let mut files: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut put = |rel: &str, text: String| {
        files.insert(PathBuf::from(rel), text);
    };
    put("manifest.json", canonical_json(&bundle.manifest));
    for f in derive::WEAPON_FILES {
        let list: Vec<&wfd_model::Weapon> = bundle
            .weapons
            .iter()
            .zip(weapon_files)
            .filter(|(_, wf)| **wf == f)
            .map(|(w, _)| w)
            .collect();
        put(&format!("weapons/{f}.json"), canonical_json(&list));
    }
    for (f, slug) in derive::ITEM_FILES {
        let list: Vec<&wfd_model::Item> = bundle
            .items
            .iter()
            .filter(|i| i.kind.slug() == slug)
            .collect();
        put(&format!("items/{f}.json"), canonical_json(&list));
    }
    let mut by_file: BTreeMap<&str, Vec<&wfd_model::Enemy>> = BTreeMap::new();
    for (e, f) in bundle.enemies.iter().zip(enemy_files) {
        by_file.entry(f).or_default().push(e);
    }
    for (f, list) in by_file {
        put(&format!("enemies/{f}.json"), canonical_json(&list));
    }
    put("sets.json", canonical_json(&bundle.sets));
    put("stances.json", canonical_json(&bundle.stances));
    put("combo_tables.json", canonical_json(&bundle.combo_tables));
    put("modular.json", canonical_json(&bundle.modular));
    put("frames.json", canonical_json(&bundle.frames));
    put("rules.json", canonical_json(&bundle.rules));
    for (loc, m) in &bundle.names.0 {
        put(&format!("names/{loc}.json"), canonical_json(m));
    }
    put("stable_keys.json", canonical_json(&bundle.stable_keys));
    if !bundle.retired_keys.is_empty() {
        put("retired_keys.json", canonical_json(&bundle.retired_keys));
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_json_sorts_keys_and_ends_with_a_newline() {
        let v = serde_json::json!({"b": 1, "a": {"d": 0.1, "c": [3, 2]}});
        assert_eq!(
            canonical_json(&v),
            "{\n  \"a\": {\n    \"c\": [\n      3,\n      2\n    ],\n    \"d\": 0.1\n  },\n  \"b\": 1\n}\n"
        );
    }

    /// `write` removes stale files of the generated layout only: a foreign `*.json` in the output directory or in a
    /// directory outside the layout survives.
    #[test]
    fn write_removes_only_stale_generated_files() {
        let dir = std::env::temp_dir().join(format!("wfd-datagen-write-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for rel in [
            "weapons/old.json",
            "retired_keys.json",
            "notes.json",
            "other/keep.json",
            "weapons/readme.txt",
        ] {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
        }
        let mut files = BTreeMap::new();
        files.insert(PathBuf::from("weapons/primary.json"), "[]\n".to_owned());
        GeneratedJson { files }.write(&dir).unwrap();
        assert!(dir.join("weapons/primary.json").is_file());
        assert!(
            !dir.join("weapons/old.json").exists(),
            "stale generated file"
        );
        assert!(
            !dir.join("retired_keys.json").exists(),
            "stale generated file"
        );
        for kept in ["notes.json", "other/keep.json", "weapons/readme.txt"] {
            assert!(dir.join(kept).is_file(), "{kept} is not a generated path");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn repo() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// testing.md §4 "Anchors" (pipeline.md §7 "Spec anchors"): the inputs of spec 00 §3.8 are in the committed bundle
    /// with exactly those values (Braton Prime normal attack, Lancer; the mods exist at their max rank; their effect
    /// values are T19's).
    #[test]
    fn spec_anchors_of_00_3_8() {
        let gd = wfd_data::GameData::from_json_dir(&repo().join(crate::GENERATED_DIR))
            .expect("data/generated/ loads (run `wfd-datagen build --offline`)");
        let b = gd.bundle();
        let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
        let braton = b
            .weapons
            .iter()
            .find(|w| w.unique_name.as_str() == "/Lotus/Weapons/Tenno/Rifle/BratonPrime")
            .expect("Braton Prime");
        assert_eq!(en(&braton.name), "Braton Prime");
        let a = &braton.attacks[0];
        assert_eq!(
            &*a.key.slug, "normal_attack",
            "the `_TooltipAttackDisplay` attack first (T04-R1)"
        );
        use wfd_model::DamageType as D;
        assert_eq!(
            (
                a.base[D::IMP.index()],
                a.base[D::PUN.index()],
                a.base[D::SLA.index()]
            ),
            (1.75, 12.25, 21.0)
        );
        assert_eq!(a.base.iter().sum::<f64>(), 35.0);
        assert_eq!(
            (a.cc, a.cd, a.sc, a.fire.rate, a.multishot),
            (0.12, 2.0, 0.26, 9.58, 1.0)
        );
        assert_eq!(a.fire.trigger, wfd_model::Trigger::Auto);
        assert_eq!(a.shot, wfd_model::ShotType::HitScan);
        assert_eq!(braton.magazine.as_ref().map(|m| m.size), Some(75.0));
        assert_eq!(
            braton.reload,
            wfd_model::ReloadSpec::Standard { time: 2.15 }
        );
        for (name, rank) in [
            ("Serration", 10),
            ("Split Chamber", 5),
            ("Point Strike", 5),
            ("Vital Sense", 5),
            ("Infected Clip", 5),
            ("Stormbringer", 5),
            ("Primed Bane of Grineer", 10),
            ("Speed Trigger", 5),
        ] {
            let it = b
                .items
                .iter()
                .find(|i| {
                    en(&i.name) == name && matches!(i.kind, wfd_model::ItemKind::WeaponMod { .. })
                })
                .unwrap_or_else(|| panic!("{name}"));
            assert_eq!(it.max_rank, rank, "{name}");
        }
        let lancer = b
            .enemies
            .iter()
            .find(|e| e.unique_name.as_str() == "wfd:enemy/grineer/lancer")
            .expect("Lancer");
        assert_eq!(
            (lancer.health, lancer.armor, lancer.base_level),
            (100.0, 100.0, 1)
        );
        assert_eq!(
            &*b.rules.factions[lancer.faction.0 as usize].slug,
            "grineer"
        );
        let head = lancer.parts.iter().find(|p| p.is_head).expect("head");
        assert_eq!(head.part_mult, 3.0);
        assert!(lancer.parts.iter().any(|p| p.is_default && !p.is_head));
    }

    fn full_cache_config() -> crate::PipelineConfig {
        let mut cfg = crate::PipelineConfig::developer(&repo());
        cfg.lock = crate::LockMode::Pinned;
        cfg
    }

    /// testing.md §4, full data (`-- --ignored full_cache`, after `wfd-datagen fetch --from-lock`): the build runs,
    /// the join thresholds of `data/validation/base.toml` hold, every melee weapon resolves a Neutral combo table
    /// (07 E-7.0b; the spec's exceptions: Bayonet, Diwata and the pseudo-exalted weapons, the Necramech Ironbride),
    /// and the build is reproducible.
    #[test]
    #[ignore = "full_cache: needs `wfd-datagen fetch --from-lock`"]
    fn full_cache_build_join_thresholds_and_neutral_tables() {
        let cancel = AtomicBool::new(false);
        let out = crate::build(&full_cache_config(), &crate::NoProgress, &cancel).unwrap();
        let again = crate::build(&full_cache_config(), &crate::NoProgress, &cancel).unwrap();
        assert_eq!(out.json, again.json, "reproducible");
        let b = &out.bundle;
        assert!(b.weapons.len() > 650 && b.items.len() > 1200 && b.enemies.len() > 1000);
        let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
        let mut missing = Vec::new();
        for w in &b.weapons {
            let Some(m) = &w.melee else { continue };
            let has = |t: Option<wfd_model::ComboTableId>| {
                t.and_then(|t| b.combo_tables.get(t.0 as usize))
                    .is_some_and(|t| {
                        t.combos
                            .iter()
                            .any(|c| c.kind == wfd_model::ComboType::Neutral)
                    })
            };
            let fixed = m
                .fixed_stance
                .and_then(|s| b.stances.get(s.0 as usize))
                .map(|s| s.table);
            let exception = m.class == wfd_model::MeleeClass::Bayonet
                || w.traits.contains(wfd_model::WeaponTraits::PSEUDO_EXALTED)
                || w.traits.contains(wfd_model::WeaponTraits::NECRAMECH)
                || m.family.as_deref() == Some("Diwata");
            if !(has(m.unique) || has(fixed) || has(Some(m.stanceless)) || exception) {
                missing.push(en(&w.name));
            }
        }
        assert!(
            missing.is_empty(),
            "melee weapons without a Neutral table: {missing:?}"
        );
        let n_melee = b.weapons.iter().filter(|w| w.melee.is_some()).count();
        assert!(n_melee > 200, "{n_melee}");
        // 07 E-7.40 rule 1, §9.7: every weapon with a table 9-C heavy row has a synthesized heavy (gunblades use the
        // rules of 07 §9.5), and every Ranged heavy entry it keeps spawns a resolved 9-C attack.
        let mut no_heavy = Vec::new();
        for w in &b.weapons {
            let Some(m) = &w.melee else { continue };
            let heavy_rows = m
                .triggers
                .iter()
                .any(|r| matches!(r.trigger, wfd_model::MeleeTriggerSource::Heavy { .. }));
            if !heavy_rows || m.class == wfd_model::MeleeClass::Gunblade {
                continue;
            }
            match &m.heavy {
                None => no_heavy.push(en(&w.name)),
                Some(h) => {
                    for a in h.hits.iter().flatten().filter_map(|s| s.spawns) {
                        assert!(
                            m.triggers.iter().any(|r| r.attack_idx == Some(a)),
                            "{}: spawn {a:?}",
                            en(&w.name)
                        );
                    }
                }
            }
        }
        assert!(
            no_heavy.is_empty(),
            "9-C heavy rows without a HeavyDef: {no_heavy:?}"
        );
        // pipeline.md §5.1 "mod sets" (identity PE first; T18b): every set has its own uniqueName, and the wiki's
        // Gladiator Set (whose InternalName is the Augur Set's) takes its members' Public Export modSet.
        let mut set_names: Vec<&str> = b.sets.iter().map(|s| s.unique_name.as_str()).collect();
        set_names.sort_unstable();
        let n = set_names.len();
        set_names.dedup();
        assert_eq!(set_names.len(), n, "two sets share a uniqueName");
        let gladiator = b
            .sets
            .iter()
            .find(|s| en(&s.name) == "Gladiator Set")
            .expect("Gladiator Set");
        assert_eq!(
            gladiator.unique_name.as_str(),
            "/Lotus/Upgrades/Mods/Sets/Gladiator/GladiatorSetMod"
        );
        assert_eq!(gladiator.members.len(), 6);
    }

    /// testing.md §4 "Modular assembly" on the pipeline side: the kitgun tables reproduce every pre-expanded combo
    /// of `Module:Modular/data/kitgun` (chamber × grip × loader) on damage and fire rate. The engine's `assemble`
    /// (T13) reads these tables; its own equality test runs on them there.
    #[test]
    #[ignore = "full_cache: needs `wfd-datagen fetch --from-lock`"]
    fn full_cache_kitgun_tables_match_the_pre_expanded_combos() {
        let cfg = full_cache_config();
        let mut report = Report::default();
        let p = parse(&cfg, &mut report).unwrap();
        let cancel = AtomicBool::new(false);
        let out = crate::build(&cfg, &crate::NoProgress, &cancel).unwrap();
        let b = &out.bundle;
        let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
        let (mut checked, mut bad) = (0usize, Vec::new());
        for (key, combo) in &p.wiki.kitgun_combos {
            // Keys `<Chamber>-<Loader>-<Grip>` (wiki convention).
            let parts: Vec<&str> = key.split('-').collect();
            let (Some(chamber), Some(grip)) = (parts.first(), parts.last()) else {
                continue;
            };
            let slot = match combo.slot.as_deref() {
                Some("Primary") => wfd_model::WeaponSlot::Primary,
                _ => wfd_model::WeaponSlot::Secondary,
            };
            let Some(c) = b
                .modular
                .chambers
                .iter()
                .find(|c| c.slot == slot && en(&c.name).split(" (").next() == Some(*chamber))
            else {
                continue;
            };
            let Some(g) = c.by_grip.iter().find(|g| {
                b.modular
                    .grips
                    .get(g.grip as usize)
                    .is_some_and(|x| en(&x.name) == *grip)
            }) else {
                continue;
            };
            let Some(a) = combo.attacks.first() else {
                continue;
            };
            checked += 1;
            let mut want = [0.0; wfd_model::N_DT];
            for (k, v) in &a.damage {
                if let Some(t) = crate::derive::names::damage_type(k) {
                    want[t.index()] += *v;
                }
            }
            let rate_ok = a.fire_rate.is_none_or(|r| (r - g.fire_rate).abs() < 1e-6);
            let dmg_ok = want
                .iter()
                .zip(&g.damage)
                .all(|(x, y)| (x - y).abs() < 1e-6);
            if !(rate_ok && dmg_ok) {
                bad.push(key.to_string());
            }
        }
        assert_eq!(
            checked,
            p.wiki.kitgun_combos.len(),
            "every combo resolves to a chamber and grip"
        );
        assert_eq!(checked, 1200, "testing.md §4: 1,200 combos");
        assert!(
            bad.is_empty(),
            "{} of {checked} combos differ: {:?}",
            bad.len(),
            &bad[..bad.len().min(20)]
        );
    }
}
