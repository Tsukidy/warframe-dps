//! The data report (pipeline.md §7, §8.1: `REPORT.md`, `report.json`, the UI's data page) and the bundle diff.
//! Owner: T18 (the [`Report`] fields are shared: T05 counts unknown fields, T18 adds joins and corrections, T19
//! validation results).

mod diff;

pub use diff::{DataDiff, DiffRecord, DiffSection, FieldChange, diff_bundles};

use crate::SourceKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wfd_model::message::{Message, Severity};
use wfd_model::{Coverage, EffectStatus, EffectTier, UniqueName};

/// What a pipeline run found. Errors stop a build (pipeline.md §7); everything else is information for the curator and
/// the UI (`DataReport` of the in-app refresh). `#[non_exhaustive]`: build one with `Report::default()`; a field added
/// later does not break callers outside this crate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Report {
    /// Validation errors (severity error); a run with any fails.
    pub errors: Vec<Message>,
    /// Validation warnings (severity warning).
    pub warnings: Vec<Message>,
    /// Conflicts the join resolved by precedence (`data.conflict`, pipeline.md §5.1).
    pub conflicts: Vec<Message>,
    /// Corrections made while deriving, one line each (stance normalisation, 07 E-7.0; pipeline.md §5.3).
    pub corrections: Vec<Message>,
    /// Records of one source without a partner in another (pipeline.md §5.1).
    pub unmatched: Vec<Unmatched>,
    /// Upstream fields the wire structs do not know (kept in their `rest` maps, pipeline.md §4.1): wire type → field →
    /// count, so a new upstream field is noticed.
    pub unknown_fields: BTreeMap<Box<str>, BTreeMap<Box<str>, u32>>,
    /// Counts per item kind and effect status (also `Manifest.coverage`).
    pub coverage: Coverage,
    /// Counts per item kind (the keys of [`coverage`](Self::coverage)) and the tier that produced the effects
    /// (pipeline.md §6.2: "the coverage report counts each tier"; `Item.effect_tier`). Filled by T19.
    #[serde(default)]
    pub tiers: BTreeMap<Box<str>, TierCounts>,
    /// Progress towards the coverage targets of pipeline.md §7 (every item of the inspiration's parity set modelled,
    /// every arcane with a damage `UpgradeType`): reported, never an error. Filled by T19.
    #[serde(default)]
    pub targets: Vec<TargetProgress>,
    /// Items without a global stable key before this run (`unmodelled` until curated).
    pub new_items: Vec<UniqueName>,
    /// Curated items whose upstream text changed (fingerprint check, pipeline.md §7).
    pub stale: Vec<UniqueName>,
    /// Stale curated items whose numbers were patched from the new text (pipeline.md §7).
    pub auto_patched: Vec<UniqueName>,
    /// The effect status of every set bonus placed from a `set/` file (domain-model.md §15.3), by the set's
    /// uniqueName (T18b). The bundle carries it too, as `SetDef.status` (T19b; CONTRACTS.md T18b-R3). Absent from a
    /// `report.json` without set files.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set_bonuses: BTreeMap<UniqueName, EffectStatus>,
}

impl Report {
    /// Adds a validation error (severity set to error).
    pub fn error(&mut self, m: Message) {
        self.errors.push(m.with_severity(Severity::Error));
    }

    /// Adds a warning (severity set to warning).
    pub fn warning(&mut self, m: Message) {
        self.warnings.push(m.with_severity(Severity::Warning));
    }

    /// `true` when the run must fail.
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Counts one item of `kind` whose effects come from `tier` (`None`: no effects).
    pub fn count_tier(&mut self, kind: &str, tier: Option<EffectTier>) {
        let c = self.tiers.entry(kind.into()).or_default();
        *match tier {
            Some(EffectTier::StatLine) => &mut c.stat_line,
            Some(EffectTier::SpecTable) => &mut c.spec_table,
            Some(EffectTier::Curated) => &mut c.curated,
            None => &mut c.none,
        } += 1;
    }

    /// Counts one occurrence of an unknown upstream field.
    pub fn count_unknown_field(&mut self, wire_type: &str, field: &str) {
        *self
            .unknown_fields
            .entry(wire_type.into())
            .or_default()
            .entry(field.into())
            .or_default() += 1;
    }
}

/// Items of one kind per effect tier (pipeline.md §6.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TierCounts {
    /// Tier 1: stat-line import.
    pub stat_line: u32,
    /// Tier 2: spec-table ingestion.
    pub spec_table: u32,
    /// Tier 3: curated TOML.
    pub curated: u32,
    /// No effects (`unmodelled` or `no_damage_effect` without a curated file).
    pub none: u32,
}

/// Progress towards one coverage target of pipeline.md §7.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TargetProgress {
    /// The target (`parity_set`, `damage_arcanes`; T19 names them).
    pub target: Box<str>,
    /// Items of the target that are modelled.
    pub modelled: u32,
    /// Items in the target.
    pub total: u32,
    /// The items not modelled yet, excluding those allowed by an `allow_unmodelled` entry.
    pub missing: Vec<UniqueName>,
}

/// A record of one source that has no partner in another (pipeline.md §5.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unmatched {
    /// The source of the record.
    pub source: SourceKind,
    /// Its uniqueName, or its name when the source has none.
    pub id: Box<str>,
    /// Why it has no partner.
    pub reason: UnmatchedReason,
}

/// Reason classes of unmatched records (pipeline.md §5.1). `#[non_exhaustive]`: T18 may add a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum UnmatchedReason {
    /// Beast (companion) weapons.
    BeastWeapon,
    /// Innate upgrades (`DefaultUpgrades`).
    InnateUpgrade,
    /// Antique arcanes.
    AntiqueArcane,
    /// Railjack items.
    Railjack,
    /// Records of a kind the bundle does not carry (overview §1.3: amps, gear, vehicles, Parazon, unique and
    /// emplacement weapons, item kinds outside the item catalogue; T18-R7). Added by T18 (the enum is
    /// `#[non_exhaustive]` for this).
    OutOfScope,
    /// None of the known classes: a join-threshold candidate.
    Unexplained,
}

/// One firing attack whose ammo cost is at least its magazine (06 §6.4): `cost0 ≥ Mag0 > 1`, not in the whole-magazine
/// hand list (role `whole_magazine`).
#[derive(Debug, Clone, PartialEq)]
pub struct MagazineCostAttack {
    /// The weapon's uniqueName.
    pub weapon: UniqueName,
    /// The weapon's English name.
    pub weapon_name: Box<str>,
    /// The attack's slug (`AttackKey.slug`).
    pub attack: Box<str>,
    /// Ammo cost cost0 per shot.
    pub cost: f64,
    /// Magazine Mag0: the attack's own (`Attack.magazine_override`, Incarnon forms) or the weapon's.
    pub magazine: f64,
    /// The attack's roles (readable names): `unsupported`, `incarnon_form`, `alt` … tell how each is handled.
    pub roles: Vec<String>,
}

/// 06 §6.4: "The data build MUST report every attack with `cost0 ≥ Mag0 > 1` that is not in the [whole-magazine]
/// list" (T21-R7). Firing attacks only: a child's data `AmmoCost` is never paid (06 §9.1, children are not scheduled on
/// their own; Tenet Tetra "Grenade AoE"). In bundle order.
pub fn magazine_cost_attacks(b: &wfd_model::Bundle) -> Vec<MagazineCostAttack> {
    let mut out = Vec::new();
    for w in &b.weapons {
        let mag = w.magazine.as_ref().map(|m| m.size);
        for a in &w.attacks {
            if a.parent.is_some() || a.roles.contains(wfd_model::AttackRoles::WHOLE_MAGAZINE) {
                continue;
            }
            let Some(m) = a.magazine_override.or(mag) else {
                continue;
            };
            if m > 1.0 && a.ammo_cost >= m {
                out.push(MagazineCostAttack {
                    weapon: w.unique_name.clone(),
                    weapon_name: b
                        .names
                        .get("en", &w.name)
                        .unwrap_or(w.unique_name.as_str())
                        .into(),
                    attack: a.key.slug.clone(),
                    cost: a.ammo_cost,
                    magazine: m,
                    roles: a.roles.names(),
                });
            }
        }
    }
    out
}

/// The data name of an effect status (`draft`, `no_damage_effect`).
fn status_name(st: EffectStatus) -> String {
    serde_json::to_value(st)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The text of one message for `REPORT.md`: its key and arguments (`data.conflict path=… chosen=…`).
fn line(m: &Message) -> String {
    let mut s = m.key.as_str().to_owned();
    for (k, v) in &m.args {
        let v = match v {
            wfd_model::MsgArg::Str(x) => x.to_string(),
            other => format!("{other:?}"),
        };
        s.push_str(&format!(" {k}={v}"));
    }
    s.replace('|', "\\|")
}

/// `REPORT.md` (pipeline.md §8.1): the precedence table, counts, coverage per kind and status, and every error,
/// warning, conflict, correction and unmatched record of the run, in a stable order.
pub fn render_markdown(
    r: &Report,
    b: &wfd_model::Bundle,
    lock: &crate::fetch::SourcesLock,
    stats: &crate::join::JoinStats,
) -> String {
    let mut s = String::new();
    s.push_str("# Data report\n\n");
    s.push_str(&format!(
        "Data version `{}`, game baseline {}, created {} (the newest input timestamp). Generated by `wfd-datagen \
         build` from `data/sources.lock.toml` (pipeline.md §8.1); do not edit.\n\n",
        b.manifest.data_version, b.manifest.game_baseline, b.manifest.created_at
    ));
    if let Some(pe) = &lock.pe {
        s.push_str(&format!(
            "Public Export: {}; WFCD {}.\n\n",
            pe.label().unwrap_or_default(),
            lock.wfcd.as_ref().map(|w| w.tag.as_str()).unwrap_or("-")
        ));
    }
    s.push_str("## Join precedence (pipeline.md §5.1)\n\n| Field group | First source | Fallback | Conflict handling |\n|---|---|---|---|\n");
    for (a, b2, c, d) in crate::join::PRECEDENCE {
        s.push_str(&format!("| {a} | {b2} | {c} | {d} |\n"));
    }
    s.push_str("\n## Join match counts (testing.md §4; minimums in data/validation/base.toml)\n\n| Join | Matched | Of |\n|---|---|---|\n");
    for (k, (m, of)) in [
        ("WFCD weapons → PE", stats.wfcd_weapons_in_pe),
        ("wiki weapons → PE", stats.wiki_weapons_in_pe),
        ("wiki mods → PE", stats.wiki_mods_in_pe),
        ("wiki warframes → PE", stats.wiki_frames_in_pe),
    ] {
        s.push_str(&format!("| {k} | {m} | {of} |\n"));
    }
    s.push_str("\n## Counts\n\n| Record | Count |\n|---|---|\n");
    for (k, n) in [
        ("weapons", b.weapons.len()),
        ("attacks", b.weapons.iter().map(|w| w.attacks.len()).sum()),
        ("items", b.items.len()),
        ("sets", b.sets.len()),
        ("stances", b.stances.len()),
        ("combo tables", b.combo_tables.len()),
        ("kitgun chambers", b.modular.chambers.len()),
        ("zaw strikes", b.modular.strikes.len()),
        ("frames", b.frames.len()),
        ("enemies", b.enemies.len()),
        ("stable keys (live)", b.stable_keys.len()),
        ("stable keys (retired)", b.retired_keys.len()),
    ] {
        s.push_str(&format!("| {k} | {n} |\n"));
    }
    s.push_str("\n## Coverage (items per kind and effect status)\n\n| Kind | Status | Count |\n|---|---|---|\n");
    for (k, m) in &r.coverage.0 {
        for (st, n) in m {
            s.push_str(&format!("| {k} | {} | {n} |\n", status_name(*st)));
        }
    }
    // Tiers and targets (T19; pipeline.md §6.2 "the coverage report counts each tier", §7 "Coverage" targets).
    s.push_str(
        "\n## Effect tiers (items per kind and the tier that produced their effects; pipeline.md §6.2)\n\n\
         | Kind | Tier 1 (stat lines) | Tier 2 (spec tables) | Tier 3 (curated) | None | Tier-1 share |\n|---|---|---|---|---|---|\n",
    );
    for (k, c) in &r.tiers {
        let total = c.stat_line + c.spec_table + c.curated + c.none;
        let share = if total == 0 {
            0.0
        } else {
            100.0 * f64::from(c.stat_line) / f64::from(total)
        };
        s.push_str(&format!(
            "| {k} | {} | {} | {} | {} | {share:.1} % |\n",
            c.stat_line, c.spec_table, c.curated, c.none
        ));
    }
    if !r.targets.is_empty() {
        s.push_str("\n## Coverage targets (progress, never an error; pipeline.md §7)\n\n| Target | Modelled | Of |\n|---|---|---|\n");
        for t in &r.targets {
            s.push_str(&format!(
                "| {} | {} | {} |\n",
                t.target, t.modelled, t.total
            ));
        }
    }
    if !r.set_bonuses.is_empty() {
        s.push_str(
            "\n## Set bonuses (effect status per curated set file; domain-model.md §15.3)\n\n| Set | Status |\n|---|---|\n",
        );
        for (u, st) in &r.set_bonuses {
            s.push_str(&format!("| {u} | {} |\n", status_name(*st)));
        }
    }
    // 06 §6.4 (T21-R7): ammo cost ≥ magazine outside the whole-magazine hand list.
    let heavy = magazine_cost_attacks(b);
    s.push_str(&format!(
        "\n## Attacks with ammo cost ≥ magazine > 1 outside the whole-magazine list (06 §6.4) ({})\n\n\
         Each is an ordinary shot, an Incarnon form attack (06 §6.6) or `unsupported` (not scheduled); a new line here \
         needs a decision (06 §6.4 hand list).\n\n| Weapon | Attack | cost0 | Mag0 | Roles |\n|---|---|---|---|---|\n",
        heavy.len()
    ));
    for h in &heavy {
        s.push_str(&format!(
            "| {} (`{}`) | {} | {} | {} | {} |\n",
            h.weapon_name,
            h.weapon,
            h.attack,
            h.cost,
            h.magazine,
            h.roles.join(", ")
        ));
    }
    let mut section = |title: &str, list: &[Message]| {
        s.push_str(&format!("\n## {title} ({})\n\n", list.len()));
        for m in list {
            s.push_str(&format!("- {}\n", line(m)));
        }
    };
    section("Errors", &r.errors);
    section("Warnings", &r.warnings);
    section("Conflicts resolved by precedence", &r.conflicts);
    section("Corrections", &r.corrections);
    s.push_str(&format!(
        "\n## Unmatched records ({})\n\n",
        r.unmatched.len()
    ));
    for u in &r.unmatched {
        s.push_str(&format!(
            "- {} {} ({:?})\n",
            u.source.as_str(),
            u.id,
            u.reason
        ));
    }
    s.push_str(&format!("\n## New items ({})\n\n", r.new_items.len()));
    for u in &r.new_items {
        s.push_str(&format!("- {u}\n"));
    }
    if !r.unknown_fields.is_empty() {
        s.push_str("\n## Unknown upstream fields\n\n");
        for (t, m) in &r.unknown_fields {
            for (f, n) in m {
                s.push_str(&format!("- {t}.{f}: {n}\n"));
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_model::message::DataKey;

    #[test]
    fn errors_and_warnings_get_their_severity() {
        let mut r = Report::default();
        assert!(!r.has_errors());
        r.warning(
            DataKey::CheckCrossSource
                .message()
                .arg("weapon", "Kuva Bramma")
                .arg("field", "fire_rate"),
        );
        assert!(!r.has_errors());
        r.error(DataKey::CheckSpecAnchors.message().arg("item", "Serration"));
        assert!(r.has_errors());
        assert_eq!(r.errors[0].severity, Some(Severity::Error));
        assert_eq!(r.warnings[0].severity, Some(Severity::Warning));
    }

    #[test]
    fn tiers_are_counted_per_kind() {
        let mut r = Report::default();
        r.count_tier("weapon_mod", Some(EffectTier::StatLine));
        r.count_tier("weapon_mod", Some(EffectTier::StatLine));
        r.count_tier("weapon_mod", Some(EffectTier::Curated));
        r.count_tier("weapon_mod", None);
        r.count_tier("aura", Some(EffectTier::SpecTable));
        let w = r.tiers["weapon_mod"];
        assert_eq!((w.stat_line, w.spec_table, w.curated, w.none), (2, 0, 1, 1));
        assert_eq!(r.tiers["aura"].spec_table, 1);
    }

    #[test]
    fn unknown_fields_are_counted() {
        let mut r = Report::default();
        r.count_unknown_field("WikiAttack", "NewField");
        r.count_unknown_field("WikiAttack", "NewField");
        r.count_unknown_field("WikiEnemy", "Other");
        assert_eq!(r.unknown_fields["WikiAttack"]["NewField"], 2);
        assert_eq!(r.unknown_fields["WikiEnemy"]["Other"], 1);
    }

    /// `report.json` round-trips.
    #[test]
    fn json_round_trip() {
        let mut r = Report::default();
        r.error(
            DataKey::CheckSchema
                .message()
                .arg("file", "aura/x.toml")
                .arg("detail", "unknown field"),
        );
        r.unmatched.push(Unmatched {
            source: SourceKind::Wiki,
            id: "Example Claws".into(),
            reason: UnmatchedReason::BeastWeapon,
        });
        r.new_items
            .push(UniqueName::from("/Lotus/Upgrades/Mods/Example"));
        r.count_tier("aura", Some(EffectTier::Curated));
        r.set_bonuses.insert(
            UniqueName::from("/Lotus/Upgrades/Mods/Sets/Example"),
            EffectStatus::Draft,
        );
        r.targets.push(TargetProgress {
            target: "parity_set".into(),
            modelled: 1,
            total: 2,
            missing: vec![UniqueName::from("/Lotus/Upgrades/Mods/Missing")],
        });
        let text = serde_json::to_string(&r).unwrap();
        assert!(
            text.contains("\"beast_weapon\"") && text.contains("\"wiki\""),
            "{text}"
        );
        assert_eq!(serde_json::from_str::<Report>(&text).unwrap(), r);
        // A report.json written before the tier and target fields still reads.
        let old: Report = serde_json::from_str(
            r#"{"errors":[],"warnings":[],"conflicts":[],"corrections":[],"unmatched":[],"unknown_fields":{},
                "coverage":{},"new_items":[],"stale":[],"auto_patched":[]}"#,
        )
        .unwrap();
        assert_eq!(old, Report::default());
    }
}
