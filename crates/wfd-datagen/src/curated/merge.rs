//! Tier 3 (pipeline.md §6.2, §7): curated item files onto the joined catalogue. A curated file replaces the automatic
//! effects of its item entirely; its fingerprint is checked against the current upstream text (stale detection and
//! number-only auto-patching, applied to the generated data, never to the curated source); a `verified` item whose
//! effects use a DSL construct without a spec vector is capped at `draft` (overview R-2, work-breakdown.md §2.4).

use crate::Report;
use crate::effects::text::{BindingToken, fingerprint, number_tokens, token_structure};
use crate::join::{Joined, JoinedItem, JoinedItemSource};
use std::collections::BTreeMap;
use wfd_model::curated::{CuratedItemFile, CuratedPerk, CuratedTree, ExcludedLine, Upstream};
use wfd_model::message::DataKey;
use wfd_model::{
    Binding, Cond, CounterReset, EffectDef, EffectStatus, EffectTier, Mechanic, Per, RankCurve,
    ResolvedCurve, ResolvedStat, Scope, TriggerId, UniqueName, ValueExpr,
};

/// A joined item with no upstream records (tests and fixtures).
pub fn bare_item(name: &str) -> JoinedItem {
    JoinedItem {
        unique_name: UniqueName::new(format!(
            "/Lotus/Upgrades/Mods/Test/{}",
            name.replace(' ', "")
        )),
        name: name.into(),
        source: JoinedItemSource::Mod,
        wiki_mod: None,
        wiki_arcane: None,
        pe_upgrade: None,
        pe_arcane: None,
        wfcd: None,
        shard: None,
        effects: Vec::new(),
        status: EffectStatus::Unmodelled,
        effect_tier: None,
        auto_patched: false,
        sources: Vec::new(),
        upstream_text: None,
        inspiration_name: None,
        placed: None,
    }
}

/// The DSL constructs of an effect that have no spec vector yet (overview R-2, pipeline.md §6.2): `count_within`,
/// `counter_bonus.reset_on = heavy`, hit-outcome gates, `Per::Resolved` power curves and `Per::ReloadedFraction`
/// beyond the Plated Round form of TV-04-16 (`magazine` read as `0.15·sqrt(5·Mag)`: `Pow { scale: 5, exp: 0.5 }` on
/// `ResolvedStat::MagazineNormalForm` (or `Magazine`), with the reloaded fraction; domain-model.md §17 Primary Plated
/// Round).
pub fn r2_constructs(e: &EffectDef) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut conds: Vec<&Cond> = vec![&e.when];
    if let Some(g) = e.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
        conds.push(g);
    }
    while let Some(c) = conds.pop() {
        match c {
            Cond::Trigger { trigger, .. } => {
                let mut t = trigger;
                loop {
                    match t {
                        TriggerId::CountWithin { .. } => {
                            out.push("count_within");
                            break;
                        }
                        TriggerId::NextShotAfter(inner) => t = inner,
                        _ => break,
                    }
                }
            }
            Cond::All(v) | Cond::Any(v) => conds.extend(v.iter()),
            _ => {}
        }
    }
    if let wfd_model::Target::Mechanic(Mechanic::CounterBonus(p)) = &e.target
        && matches!(p.reset_on, Some(CounterReset::Heavy))
    {
        out.push("counter_bonus.reset_on = heavy");
    }
    if e.scope.hit.outcome.is_some() || e.scope_factor.iter().any(|f| f.when.hit.outcome.is_some())
    {
        out.push("hit-outcome gate");
    }
    let plated = e.per.iter().any(|p| {
        matches!(p, Per::Resolved { stat: ResolvedStat::Magazine | ResolvedStat::MagazineNormalForm, curve: ResolvedCurve::Pow { scale, exp } }
            if (*scale - 5.0).abs() < 1e-12 && (*exp - 0.5).abs() < 1e-12)
    });
    for p in &e.per {
        match p {
            Per::Resolved {
                curve: ResolvedCurve::Pow { .. },
                ..
            } if !plated => out.push("Per::Resolved power curve"),
            Per::ReloadedFraction if !plated => out.push("Per::ReloadedFraction"),
            _ => {}
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The effects of a curated file as the bundle carries them: ids assigned (`e<index>` for an empty id) and the
/// item-level scope given to every effect whose own scope is the default (domain-model.md §15.1).
pub fn lower_effects(effects: &[EffectDef], item_scope: Option<&Scope>) -> Vec<EffectDef> {
    effects
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let mut e = e.clone();
            if e.id.is_empty() {
                e.id = format!("e{i}").into();
            }
            if let Some(s) = item_scope
                && e.scope.is_any()
            {
                e.scope = s.clone();
            }
            e
        })
        .collect()
}

/// The bindings of an effect: (field name, token, model value) for `value`, `chance`, `stacks.max`, `stacks.duration`.
pub fn bindings(e: &EffectDef) -> Vec<(&'static str, &Binding, f64)> {
    let mut out = Vec::new();
    if let ValueExpr::Ranked {
        max, bind: Some(b), ..
    } = &e.value
    {
        out.push(("value", b, *max));
    }
    if let Cond::Trigger {
        chance,
        bind_chance: Some(b),
        ..
    } = &e.when
    {
        out.push(("chance", b, *chance));
    }
    if let Some(s) = &e.stacks {
        if let Some(b) = &s.bind_max {
            out.push(("stacks.max", b, f64::from(s.max)));
        }
        if let Some(b) = &s.bind_duration {
            out.push(("stacks.duration", b, s.duration));
        }
    }
    out
}

/// Rewrites the bound values of `effects` from `new_text` (pipeline.md §7 auto-patching): every bound number takes
/// the value of its token in the new text, converted and with the sign of the old value. Returns the changes
/// `(field, old, new)`, or `Err` with the fields that cannot be patched from the text alone, leaving `effects`
/// unchanged: a bound value whose rank curve is a `table` (an X-RANK series, 09 §5.3) whose maximum changed, since
/// `RankCurve::value` reads the table at every rank and ignores `max`, and the new per-rank values are not in the one
/// text (the item stays `stale` without patching, for a curator to re-curate).
pub fn auto_patch(
    effects: &mut [EffectDef],
    new_text: &str,
) -> Result<Vec<(String, f64, f64)>, Vec<String>> {
    let mut trial = effects.to_vec();
    let changes = auto_patch_values(&mut trial, new_text);
    let unpatchable: Vec<String> = changes
        .iter()
        .filter(|(field, _, _)| {
            field.strip_suffix(".value").is_some_and(|id| {
                trial.iter().any(|e| {
                    &*e.id == id
                        && matches!(
                            &e.value,
                            ValueExpr::Ranked {
                                rank: RankCurve::Table(_),
                                ..
                            }
                        )
                })
            })
        })
        .map(|(field, _, _)| field.clone())
        .collect();
    if !unpatchable.is_empty() {
        return Err(unpatchable);
    }
    effects.clone_from_slice(&trial);
    Ok(changes)
}

fn auto_patch_values(effects: &mut [EffectDef], new_text: &str) -> Vec<(String, f64, f64)> {
    let toks = number_tokens(new_text);
    let new_of = |b: &Binding, old: f64| -> Option<f64> {
        let t = BindingToken::parse(&b.0)?;
        let w = toks.get(t.k - 1)?.value;
        let v = t.convert(w);
        Some(if old < 0.0 { -v.abs() } else { v })
    };
    let mut out = Vec::new();
    for e in effects.iter_mut() {
        let id = e.id.clone();
        if let ValueExpr::Ranked {
            max, bind: Some(b), ..
        } = &mut e.value
            && let Some(n) = new_of(b, *max)
            && (n - *max).abs() > 1e-12
        {
            out.push((format!("{id}.value"), *max, n));
            *max = n;
        }
        if let Cond::Trigger {
            chance,
            bind_chance: Some(b),
            ..
        } = &mut e.when
            && let Some(n) = new_of(b, *chance)
            && (n - *chance).abs() > 1e-12
        {
            out.push((format!("{id}.chance"), *chance, n));
            *chance = n;
        }
        if let Some(s) = &mut e.stacks {
            if let Some(b) = s.bind_max.clone()
                && let Some(n) = new_of(&b, f64::from(s.max))
                && (n - f64::from(s.max)).abs() > 1e-12
                && n >= 1.0
            {
                out.push((format!("{id}.stacks.max"), f64::from(s.max), n.round()));
                s.max = n.round() as u16;
            }
            if let Some(b) = s.bind_duration.clone()
                && let Some(n) = new_of(&b, s.duration)
                && (n - s.duration).abs() > 1e-12
            {
                out.push((format!("{id}.stacks.duration"), s.duration, n));
                s.duration = n;
            }
        }
    }
    out
}

/// The stale state of a curated file against the current upstream text: `None` when the fingerprint holds (or the
/// file stores no upstream), else whether the token structure is unchanged (patchable).
pub fn stale_state(stored: &wfd_model::curated::Upstream, current: &str) -> Option<bool> {
    let stored_sha = stored
        .sha256
        .clone()
        .map(String::from)
        .unwrap_or_else(|| fingerprint(&stored.text));
    if fingerprint(current) == stored_sha {
        return None;
    }
    Some(token_structure(current) == token_structure(&stored.text))
}

/// Merges the curated item files into the catalogue (tier 3): a file whose id is a catalogue item replaces that item's
/// effects; the non-catalogue files (`wfd:` buffs and custom stats, `set/` bonuses, `incarnon/` families) are placed
/// by [`crate::join::placed::place_noncatalogue`] (T18b), which applies them the same way.
pub fn merge_curated(j: &mut Joined, tree: &CuratedTree, report: &mut Report) {
    let index: BTreeMap<UniqueName, usize> = j
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| (it.unique_name.clone(), i))
        .collect();
    for (_, f) in &tree.items {
        // A file without a catalogue record is placed below or, with an unknown id, the References check's error
        // (validate).
        if let Some(&i) = index.get(&f.id) {
            apply_file(&mut j.items[i], f, report);
        }
    }
    crate::join::placed::place_noncatalogue(j, tree, report);
}

/// The fields of a curated record that the merge reads: an item file ([`CuratedItemFile`]) or an Incarnon perk
/// ([`CuratedPerk`], T18b).
#[derive(Debug, Clone, Copy)]
pub struct CuratedParts<'a> {
    /// The `[[effect]]` rows as written (lowered and given ids by the merge).
    pub effects: &'a [EffectDef],
    /// The record-level `scope`, merged into every effect's scope.
    pub scope: Option<&'a Scope>,
    /// The curated status (`stale` and the R-2 `draft` cap may lower it).
    pub status: EffectStatus,
    /// The reviewed upstream text and its field, for stale detection and auto-patching (pipeline.md §7).
    pub upstream: Option<&'a Upstream>,
    /// Conditional upstream lines no effect implements (04 §5.3).
    pub excluded_lines: &'a [ExcludedLine],
    /// Source citations of the record.
    pub sources: &'a [Box<str>],
    /// The inspiration's name of the record, when it differs (an item file's `inspiration_name`; `None` for a perk).
    pub inspiration_name: Option<&'a str>,
}

impl<'a> From<&'a CuratedItemFile> for CuratedParts<'a> {
    fn from(f: &'a CuratedItemFile) -> Self {
        CuratedParts {
            effects: &f.effects,
            scope: f.scope.as_ref(),
            status: f.status,
            upstream: f.upstream.as_ref(),
            excluded_lines: &f.excluded_lines,
            sources: &f.sources,
            inspiration_name: f.inspiration_name.as_deref(),
        }
    }
}

impl<'a> From<&'a CuratedPerk> for CuratedParts<'a> {
    fn from(p: &'a CuratedPerk) -> Self {
        CuratedParts {
            effects: &p.effects,
            scope: p.scope.as_ref(),
            status: p.status,
            upstream: p.upstream.as_ref(),
            excluded_lines: &p.excluded_lines,
            sources: &p.sources,
            inspiration_name: None,
        }
    }
}

/// Applies one curated file to its catalogue item.
pub fn apply_file(it: &mut JoinedItem, f: &CuratedItemFile, report: &mut Report) {
    apply_parts(it, &f.into(), &crate::effects::current_text, report);
}

/// Applies the fields of a curated record to an item: `current(item, field)` is the current upstream text of a
/// field (`effects::current_text` for catalogue items; a mod set's own texts for set bonuses, T18b).
pub fn apply_parts(
    it: &mut JoinedItem,
    f: &CuratedParts<'_>,
    current: &dyn Fn(&JoinedItem, &str) -> Option<String>,
    report: &mut Report,
) {
    let mut effects = lower_effects(f.effects, f.scope);
    let mut status = f.status;
    let mut text = f.upstream.map(|u| u.text.clone());
    let mut patched = false;
    if let Some(up) = f.upstream
        && let Some(cur) = current(it, &up.field)
        && let Some(same_structure) = stale_state(up, &cur)
    {
        report.warning(
            DataKey::CheckFingerprint
                .message()
                .arg("item", it.unique_name.as_str()),
        );
        // domain-model.md §15.3: `stale` is a reviewed entry whose upstream text changed. An `unmodelled` or
        // `no_damage_effect` file keeps its status (and stays out of the optimizer pool, I-6); the fingerprint
        // warning above tells the curator to look again.
        if matches!(status, EffectStatus::Verified | EffectStatus::Draft) {
            report.stale.push(it.unique_name.clone());
            status = EffectStatus::Stale;
            if same_structure {
                match auto_patch(&mut effects, &cur) {
                    Ok(changes) => {
                        for (field, old, new) in changes {
                            report.warning(
                                DataKey::AutoPatched
                                    .message()
                                    .arg("item", it.unique_name.as_str())
                                    .arg("field", field)
                                    .arg("old", old)
                                    .arg("new", new),
                            );
                        }
                        patched = true;
                        report.auto_patched.push(it.unique_name.clone());
                        text = Some(cur.into());
                    }
                    Err(fields) => report.warning(
                        DataKey::Correction
                            .message()
                            .arg("what", it.unique_name.as_str())
                            .arg(
                                "detail",
                                format!(
                                    "not auto-patched: {} bound to a per-rank table (X-RANK, 09 §5.3); re-curate",
                                    fields.join(", ")
                                ),
                            ),
                    ),
                }
            }
        }
    }
    if status == EffectStatus::Verified {
        let r2: Vec<&str> = effects.iter().flat_map(r2_constructs).collect();
        if !r2.is_empty() {
            status = EffectStatus::Draft;
            report.warning(
                DataKey::Correction
                    .message()
                    .arg("what", it.unique_name.as_str())
                    .arg(
                        "detail",
                        format!(
                            "capped at draft: no spec vector for {} (overview R-2)",
                            r2.join(", ")
                        ),
                    ),
            );
        }
    }
    for l in f.excluded_lines {
        report.warning(
            DataKey::CheckConditionalLineExcluded
                .message()
                .arg("item", it.unique_name.as_str())
                .arg("line", l.line.as_ref()),
        );
    }
    it.effects = effects;
    it.status = status;
    it.effect_tier = Some(EffectTier::Curated);
    it.auto_patched = patched;
    it.sources = f.sources.to_vec();
    if text.is_some() {
        it.upstream_text = text;
    }
    if let Some(n) = f.inspiration_name {
        it.inspiration_name = Some(n.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_model::curated::Upstream;

    fn file(text: &str, sha: Option<&str>, toml_effects: &str) -> CuratedItemFile {
        let t = format!(
            "schema = 1\nid = \"/Lotus/Upgrades/Mods/Test/GalvanizedAptitude\"\nname = \"Galvanized Aptitude\"\n\
             kind = \"weapon_mod\"\nstatus = \"verified\"\nsources = [\"W:Galvanized_Aptitude\"]\n\
             upstream = {{ field = \"wiki.Description\", text = {text:?}{} }}\n{toml_effects}",
            sha.map(|s| format!(", sha256 = {s:?}")).unwrap_or_default()
        );
        wfd_model::curated::parse_curated(std::path::Path::new("x.toml"), &t).unwrap()
    }

    const GA: &str = "[[effect]]\nstat = \"sc_rel\"\nvalue = { max = 0.80, bind = \"n1%\" }\n\n[[effect]]\nid = \"co\"\n\
                      stat = \"co_per_status\"\nvalue = { max = 0.40, bind = \"n2%\" }\nper = [\"stack\"]\n\
                      when = { trigger = \"on_kill\" }\nstacks = { max = 2, bind_max = \"n4\", duration = 20.0, \
                      bind_duration = \"n3\", stack_timer = \"shared_lose_one\" }\n";

    fn ga_item(desc: &str) -> JoinedItem {
        let mut it = bare_item("Galvanized Aptitude");
        it.wiki_mod = Some(
            serde_json::from_value(
                serde_json::json!({ "Name": "Galvanized Aptitude", "Description": desc }),
            )
            .unwrap(),
        );
        it
    }

    const OLD: &str = "+80% Status Chance\nOn Kill:\n+40% Direct Damage per Status Type affecting the target for 20s. \
                       Stacks up to 2x.";

    /// A file replaces the automatic effects; ids are assigned; the fingerprint holds.
    #[test]
    fn curated_file_replaces_effects() {
        let f = file(OLD, Some(&fingerprint(OLD)), GA);
        let mut it = ga_item(OLD);
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        assert_eq!(it.status, EffectStatus::Verified);
        assert_eq!(it.effect_tier, Some(EffectTier::Curated));
        assert_eq!(it.effects.len(), 2);
        assert_eq!(&*it.effects[0].id, "e0");
        assert_eq!(&*it.effects[1].id, "co");
        assert!(r.warnings.is_empty() && r.stale.is_empty());
    }

    /// pipeline.md §7 example: "+40% Direct Damage …" becomes "+45% …": same token structure, the bound value is
    /// patched to 0.45, the item is `stale` with `auto_patched`.
    #[test]
    fn curated_number_drift_is_auto_patched() {
        let f = file(OLD, Some(&fingerprint(OLD)), GA);
        let new = OLD.replace("+40%", "+45%");
        let mut it = ga_item(&new);
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        assert_eq!(it.status, EffectStatus::Stale);
        assert!(it.auto_patched);
        assert!(
            matches!(&it.effects[1].value, ValueExpr::Ranked { max, .. } if (max - 0.45).abs() < 1e-12)
        );
        assert_eq!(r.auto_patched.len(), 1);
        assert_eq!(it.upstream_text.as_deref(), Some(new.as_str()));
    }

    /// A changed token structure makes the item stale without patching; the old numbers stay.
    #[test]
    fn curated_structure_change_is_stale_only() {
        let f = file(OLD, None, GA);
        let mut it = ga_item("+80% Status Chance\nOn Kill:\n+40% Damage for 20s");
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        assert_eq!(it.status, EffectStatus::Stale);
        assert!(!it.auto_patched);
        assert!(
            matches!(&it.effects[1].value, ValueExpr::Ranked { max, .. } if (max - 0.40).abs() < 1e-12)
        );
        assert_eq!(r.stale.len(), 1);
        assert!(r.auto_patched.is_empty());
        let _ = Upstream {
            field: "wiki.Description".into(),
            text: "".into(),
            sha256: None,
        };
    }

    /// A drifted value with a per-rank table (X-RANK) is not patched: `RankCurve::value` reads the table at every
    /// rank, so patching `max` alone would change nothing the engine reads. The item is `stale`, not `auto_patched`,
    /// and every number keeps its curated value.
    #[test]
    fn curated_table_curve_is_stale_without_patching() {
        let eff = "[[effect]]\nstat = \"base_dmg\"\nvalue = { max = 0.60, bind = \"n1%\", rank = { table = [0.10, 0.20, 0.60] } }\n";
        let f = file("+60% Damage", None, eff);
        let mut it = ga_item("+70% Damage");
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        assert_eq!(it.status, EffectStatus::Stale);
        assert!(!it.auto_patched);
        assert!(r.auto_patched.is_empty());
        assert!(
            matches!(&it.effects[0].value, ValueExpr::Ranked { max, rank: RankCurve::Table(t), .. }
                if (max - 0.60).abs() < 1e-12 && t == &[0.10, 0.20, 0.60])
        );
        assert!(
            r.warnings
                .iter()
                .any(|m| m.key.as_str() == "data.correction")
        );
        assert_eq!(it.upstream_text.as_deref(), Some("+60% Damage"));
    }

    /// domain-model.md §15.3: only reviewed entries become `stale`. An `unmodelled` or `no_damage_effect` file whose
    /// upstream text changed keeps its status (I-6: never in the optimizer pool) and still reports the fingerprint.
    #[test]
    fn curated_unreviewed_status_is_kept_on_drift() {
        for status in [EffectStatus::Unmodelled, EffectStatus::NoDamageEffect] {
            let mut f = file(OLD, None, "");
            f.status = status;
            let mut it = ga_item(&OLD.replace("+40%", "+45%"));
            let mut r = Report::default();
            apply_file(&mut it, &f, &mut r);
            assert_eq!(it.status, status);
            assert!(!it.status.in_optimizer_pool());
            assert!(!it.auto_patched);
            assert!(r.stale.is_empty());
            assert!(
                r.warnings
                    .iter()
                    .any(|m| m.key.as_str() == "data.check.fingerprint")
            );
        }
    }

    /// Overview R-2: a verified item with `count_within` is capped at draft (pipeline.md §6.2).
    #[test]
    fn curated_r2_construct_caps_at_draft() {
        let eff = "[[effect]]\nstat = \"base_dmg\"\nvalue = { max = 1.00, bind = \"n2%\" }\n\
                   when = { trigger = { count_within = { of = \"on_hit\", n = 4, window = 0.05 } }, hit_unit = \"pellet\" }\n";
        let text = "On 4 Hits within 0.05s:\n+100% Damage for 0.2s";
        let f = file(text, None, eff);
        let mut it = ga_item(text);
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        assert_eq!(it.status, EffectStatus::Draft);
        assert_eq!(r2_constructs(&it.effects[0]), ["count_within"]);
        assert_eq!(r2_constructs(&f.effects[0]).len(), 1);
    }
}
