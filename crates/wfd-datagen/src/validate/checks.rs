//! The item-level checks of pipeline.md §7 on one curated file and its catalogue item.

use crate::Report;
use crate::curated::merge::bindings;
use crate::effects::text::{
    BindConv, BindingToken, binding_matches, is_header, normalise_lines, number_tokens,
};
use crate::effects::{current_text, field, rank_texts};
use crate::join::{JoinedItem, JoinedItemSource};
use crate::render::{Written, matches_written_dec, render_effect};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use wfd_model::curated::{CuratedItemFile, CuratedKind, CuratedRules, CuratedTree};
use wfd_model::message::{DataKey, Message};
use wfd_model::{
    BuffGroup, ClassSet, Cond, DamageType, EffectDef, EffectStatus, EffectTier, ElemOrder, ElemSel,
    InstanceFlags, MultStage, StatKey, Target, ValueExpr,
};

/// What one item check reads.
pub struct ItemCtx<'a> {
    /// The file's path under `data/curated/`.
    pub path: &'a Path,
    /// The curated file.
    pub file: &'a CuratedItemFile,
    /// The catalogue item of `file.id`, if any.
    pub item: Option<&'a JoinedItem>,
    /// The rule tables (multiplier groups).
    pub rules: &'a CuratedRules,
    /// Weapon uniqueName → English name of the catalogue.
    pub weapons: &'a BTreeMap<&'a str, &'a str>,
    /// `file.id` is a mod set of the catalogue.
    pub set_exists: bool,
}

impl ItemCtx<'_> {
    fn file_name(&self) -> String {
        self.path.display().to_string()
    }

    fn effect_name(&self, e: &EffectDef, i: usize) -> String {
        if e.id.is_empty() {
            format!("{}#e{i}", self.file.id)
        } else {
            format!("{}#{}", self.file.id, e.id)
        }
    }

    /// Error for `verified`, warning for the other statuses (pipeline.md §7 "error for verified").
    fn strict(&self, report: &mut Report, m: Message) {
        if self.file.status == EffectStatus::Verified {
            report.error(m);
        } else {
            report.warning(m);
        }
    }
}

/// Every item check of one curated file.
pub fn check_item(cx: &ItemCtx<'_>, report: &mut Report) {
    check_schema(cx, report);
    check_references(cx, report);
    check_class(cx, report);
    check_element_order(cx, report);
    check_squad_auras(cx, report);
    check_binding(cx, report);
    check_unbound_numbers(cx, report);
    check_rank_scaling(cx, report);
    check_ranges(cx, report);
    check_tennokai(cx, report);
    check_fire_charge_rate(cx, report);
    check_layer_scope(cx, report);
}

fn schema_msg(cx: &ItemCtx<'_>, detail: impl Into<String>) -> Message {
    DataKey::CheckSchema
        .message()
        .arg("file", cx.file_name())
        .arg("detail", detail.into())
}

/// Schema (beyond deserialization, which the loader does): the schema version, the authoring statuses, multiplier
/// group names and their `spot` / `vuln` fields (domain-model.md §14), parameter references, unique effect ids.
pub fn check_schema(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    if f.schema != wfd_model::curated::CURATED_SCHEMA {
        report.error(schema_msg(
            cx,
            format!(
                "schema = {} (expected {})",
                f.schema,
                wfd_model::curated::CURATED_SCHEMA
            ),
        ));
    }
    if matches!(f.status, EffectStatus::Auto | EffectStatus::Stale) {
        report.error(schema_msg(
            cx,
            "`auto` and `stale` are pipeline states, not authoring statuses",
        ));
    }
    let groups: BTreeMap<&str, &wfd_model::MultGroupDef> = cx
        .rules
        .mult_groups
        .iter()
        .flat_map(|g| g.group.iter())
        .map(|g| (&*g.id, g))
        .collect();
    let params: BTreeSet<&str> = f.params.iter().map(|p| p.key.as_str()).collect();
    let mut ids = BTreeSet::new();
    for (i, e) in f.effects.iter().enumerate() {
        if !e.id.is_empty() && !ids.insert(e.id.clone()) {
            report.error(schema_msg(
                cx,
                format!("effect id `{}` is used twice", e.id),
            ));
        }
        if let Target::Mult(g) = &e.target {
            match groups.get(&**g) {
                None if cx.rules.mult_groups.is_some() => report.error(schema_msg(
                    cx,
                    format!("{}: unknown multiplier group `{g}`", cx.effect_name(e, i)),
                )),
                Some(def) => {
                    if e.spot.is_some() != (def.stage == MultStage::Spot) {
                        report.error(schema_msg(
                            cx,
                            format!(
                                "{}: `spot` belongs exactly to the members of a `spot` group",
                                cx.effect_name(e, i)
                            ),
                        ));
                    }
                    if e.vuln.is_some() && def.stage != MultStage::TargetVuln {
                        report.error(schema_msg(
                            cx,
                            format!(
                                "{}: `vuln` on a group that is not `target_vuln`",
                                cx.effect_name(e, i)
                            ),
                        ));
                    }
                }
                None => {}
            }
        }
        if let ValueExpr::Param(p) = &e.value
            && !params.contains(p.as_str())
        {
            report.error(schema_msg(
                cx,
                format!(
                    "{}: value parameter `{p}` has no `[[param]]`",
                    cx.effect_name(e, i)
                ),
            ));
        }
    }
}

/// References: the id exists in the catalogue (or is a `wfd:` item, or a mod set for `set/` files), the name equals
/// the catalogue English name, the kind matches the catalogue record, and every weapon a scope names exists.
pub fn check_references(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    let msg = |id: String| {
        DataKey::CheckReferences
            .message()
            .arg("file", cx.file_name())
            .arg("id", id)
    };
    match (cx.item, f.kind) {
        (_, CuratedKind::Set) if !cx.set_exists => {
            report.error(msg(format!("{} (no mod set)", f.id)))
        }
        (None, k) if k != CuratedKind::Set && !f.id.as_str().starts_with("wfd:") => {
            report.error(msg(f.id.to_string()))
        }
        (Some(it), k) => {
            if *it.name != *f.name {
                report.error(msg(format!(
                    "{}: name `{}` is `{}` in the catalogue",
                    f.id, f.name, it.name
                )));
            }
            let ok = match it.source {
                JoinedItemSource::Mod => matches!(
                    k,
                    CuratedKind::WeaponMod
                        | CuratedKind::FrameMod
                        | CuratedKind::Aura
                        | CuratedKind::Stance
                ),
                JoinedItemSource::Arcane => {
                    matches!(k, CuratedKind::WeaponArcane | CuratedKind::FrameArcane)
                }
                JoinedItemSource::Shard => k == CuratedKind::Shard,
                // Placed from this very file (T18b, `join::placed`).
                JoinedItemSource::Buff => k == CuratedKind::Buff,
                JoinedItemSource::CustomStat => k == CuratedKind::CustomStat,
                // A perk id is never an item file's id.
                JoinedItemSource::IncarnonPerk => false,
            };
            if !ok {
                report.error(msg(format!(
                    "{}: kind `{}` does not match the catalogue record",
                    f.id,
                    k.dir()
                )));
            }
        }
        _ => {}
    }
    let scopes = f
        .scope
        .iter()
        .chain(f.effects.iter().map(|e| &e.scope))
        .chain(
            f.effects
                .iter()
                .flat_map(|e| e.scope_factor.iter().map(|s| &s.when)),
        );
    for s in scopes {
        for w in &s.weapon.weapons {
            if !cx.weapons.contains_key(w.as_str()) {
                report.error(msg(format!("weapon {w}")));
            }
        }
    }
}

/// Class: a declared class equals the derived one (domain-model.md §12.1; class (u) of buffs is the author's).
pub fn check_class(cx: &ItemCtx<'_>, report: &mut Report) {
    for (i, e) in cx.file.effects.iter().enumerate() {
        let Some(declared) = e.class else { continue };
        let mut derived = e.derived_class();
        if cx.file.kind == CuratedKind::Buff {
            derived |= declared & ClassSet::U;
        }
        if derived != declared {
            report.error(
                DataKey::CheckClass
                    .message()
                    .arg("effect", cx.effect_name(e, i))
                    .arg("derived", format!("{derived:?}"))
                    .arg("declared", format!("{declared:?}")),
            );
        }
    }
}

fn combining(t: DamageType) -> bool {
    matches!(
        t,
        DamageType::HEA | DamageType::COL | DamageType::ELE | DamageType::TOX
    )
}

/// Element order (domain-model.md §13): `slot` only for primary elements of items in an element-ordered slot (weapon
/// mods and arcanes), `riven` never in an item file, `warframe_arcane` only on warframe arcanes; a primary element of
/// an item whose slot has no `element_order` (frame mods, auras, stances, shards, buffs) needs an explicit
/// non-slot order; `elem_nc` slots take no combining order.
pub fn check_element_order(cx: &ItemCtx<'_>, report: &mut Report) {
    let k = cx.file.kind;
    let slot_kind = matches!(k, CuratedKind::WeaponMod | CuratedKind::WeaponArcane);
    for (i, e) in cx.file.effects.iter().enumerate() {
        let bad = match (&e.target, e.order) {
            (Target::Element(ElemSel::Type(t)), o) => match o {
                Some(ElemOrder::Slot) => !combining(*t) || !slot_kind,
                Some(ElemOrder::Riven) => true,
                Some(ElemOrder::WarframeArcane) => !combining(*t) || k != CuratedKind::FrameArcane,
                None => combining(*t) && !slot_kind && k != CuratedKind::FrameArcane,
                Some(ElemOrder::Innate | ElemOrder::NonCombining) => false,
            },
            (Target::Stat(StatKey::ElemNc(_)), Some(o)) => o != ElemOrder::NonCombining,
            (_, Some(_)) if !matches!(e.target, Target::Element(_)) => true,
            _ => false,
        };
        if bad {
            report.error(
                DataKey::CheckElementOrder
                    .message()
                    .arg("effect", cx.effect_name(e, i)),
            );
        }
    }
}

/// Squad auras (contract review M-19): a `squad` buff never encodes a squadmate's Corrosive Projection or Shield
/// Disruption; those are the T-23 options `squad_cp` and `squad_shield_disruption` (05 E-5.10, E-5.16).
pub fn check_squad_auras(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    if f.kind != CuratedKind::Buff || f.group != Some(BuffGroup::Squad) {
        return;
    }
    let named = ["corrosive projection", "shield disruption"]
        .iter()
        .any(|n| f.name.to_lowercase().contains(n));
    let strips = f.effects.iter().any(|e| {
        matches!(
            e.target,
            Target::Stat(StatKey::StripAura | StatKey::ShieldStripAura)
        )
    });
    if named || strips {
        report.error(
            DataKey::CheckApplicability
                .message()
                .arg("effect", f.id.to_string())
                .arg("stat", "squad_cp / squad_shield_disruption (T-23, M-19)"),
        );
    }
}

/// `true` when an effect carries a number the upstream text could state: a constant or ranked value, a trigger
/// chance, a stack count or duration.
fn has_numbers(e: &EffectDef) -> bool {
    matches!(
        e.value,
        ValueExpr::Const(_) | ValueExpr::Ranked { .. } | ValueExpr::Linear { .. }
    ) || matches!(e.when, Cond::Trigger { .. })
        || e.stacks.is_some()
}

/// Binding (domain-model.md §15.2): every `bind` names a number token of the upstream text and equals it after
/// conversion. Error for `verified`, warning for `draft`. A file without `upstream` whose effects bind numbers, or
/// whose catalogue item has an upstream text while its effects carry numbers, cannot be checked: the same message
/// ("run `curate rebind`"), so leaving `upstream` out never bypasses the check (pipeline.md §7).
pub fn check_binding(cx: &ItemCtx<'_>, report: &mut Report) {
    let Some(up) = &cx.file.upstream else {
        let f = cx.file;
        let bound = f.effects.iter().any(|e| !bindings(e).is_empty());
        let catalogue = cx.item.is_some() && f.effects.iter().any(has_numbers);
        if bound || catalogue {
            cx.strict(
                report,
                DataKey::CheckBinding
                    .message()
                    .arg("effect", f.id.to_string())
                    .arg("token", "no `upstream` text (run `curate rebind`)"),
            );
        }
        return;
    };
    let toks = number_tokens(&up.text);
    for (i, e) in cx.file.effects.iter().enumerate() {
        for (what, b, v) in bindings(e) {
            let ok = BindingToken::parse(&b.0)
                .and_then(|t| {
                    toks.get(t.k.wrapping_sub(1))
                        .map(|n| binding_matches(t, n.value, v))
                })
                .unwrap_or(false);
            if !ok {
                cx.strict(
                    report,
                    DataKey::CheckBinding
                        .message()
                        .arg("effect", format!("{}.{what}", cx.effect_name(e, i)))
                        .arg("token", b.0.as_ref()),
                );
            }
        }
    }
}

/// Unbound numbers: every number of the upstream max-rank text is bound, listed in `ignore_numbers`, or inside an
/// `excluded_lines` line. Error for `verified` (warning for `draft`).
pub fn check_unbound_numbers(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    let Some(up) = &f.upstream else {
        // A catalogue item has an upstream text whose numbers must be accounted for: without `upstream` they cannot
        // be (error for `verified`). A `wfd:` item (buff, custom stat) has no upstream text.
        if cx.item.is_some() && f.effects.iter().any(has_numbers) {
            cx.strict(
                report,
                DataKey::CheckUnboundNumbers
                    .message()
                    .arg("item", f.id.to_string())
                    .arg("number", "no `upstream` text (run `curate rebind`)"),
            );
        }
        return;
    };
    let toks = number_tokens(&up.text);
    let mut covered: BTreeSet<usize> = BTreeSet::new();
    for e in &f.effects {
        for (_, b, _) in bindings(e) {
            if let Some(t) = BindingToken::parse(&b.0) {
                covered.insert(t.k);
            }
        }
    }
    for n in &f.ignore_numbers {
        if let Some(t) = BindingToken::parse(&n.token) {
            covered.insert(t.k);
        }
    }
    for l in &f.excluded_lines {
        if let Some(start) = up.text.find(&*l.line) {
            let end = start + l.line.len();
            for t in &toks {
                if t.span.0 >= start && t.span.1 <= end {
                    covered.insert(t.k);
                }
            }
        }
    }
    for t in &toks {
        if !covered.contains(&t.k) {
            cx.strict(
                report,
                DataKey::CheckUnboundNumbers
                    .message()
                    .arg("item", f.id.to_string())
                    .arg("number", format!("n{} = {}", t.k, t.value)),
            );
        }
    }
}

/// Rank scaling: for every rank of WFCD `levelStats`, the bound value at that rank (09 E-9.13), rendered by the
/// canonical English renderer, matches the rank text's number within one display unit (09 §5.3, `DS:wfcd` §3.4). The
/// bound numbers checked are the value (`value.rank`), the stack duration (`stacks.duration_rank`; `None` = the
/// same duration at every rank; T20-R17: a missing `duration_rank` on a duration that scales with rank fails) and a
/// trigger chance with `bind_chance` (`chance_rank`, in `when` and `stacks.gain_on`, inside `all` / `any` too; T13d,
/// T23-R7). Ranks whose text has another number structure (rank-gated lines) are skipped. The unbound rank curves of
/// T13d (`proc_on_event` `count_rank`, `hit.min_distance_rank`; T23-R7, T29-R7) are checked for shape: a table
/// has one entry per rank 0 ..= R, and the curve gives the field's own value at rank R (a count ≥ 1 at every rank, a
/// distance ≥ 0); a `min_distance_rank` needs `min_distance`; the count is compared with the rank texts where they
/// state it ([`check_rank_curve_shapes`]). Error for `verified`.
pub fn check_rank_scaling(cx: &ItemCtx<'_>, report: &mut Report) {
    let Some(it) = cx.item else { return };
    let ranks = rank_texts(it, field::WFCD_LEVEL_STATS);
    check_rank_curve_shapes(cx, crate::effects::max_rank(it), ranks.as_deref(), report);
    let Some(ranks) = ranks else {
        return;
    };
    let Some(top) = ranks.last() else { return };
    let r_max = (ranks.len() - 1).min(255) as u8;
    let top_n = number_tokens(top).len();
    for (i, e) in cx.file.effects.iter().enumerate() {
        // (field, bound value at maximum rank, its rank curve (`None` = constant), binding)
        let mut bound: Vec<(
            &str,
            f64,
            Option<&wfd_model::RankCurve>,
            &wfd_model::Binding,
        )> = Vec::new();
        if let ValueExpr::Ranked {
            max,
            rank,
            bind: Some(b),
        } = &e.value
        {
            bound.push(("value", *max, Some(rank), b));
        }
        if let Some(s) = &e.stacks
            && let Some(b) = &s.bind_duration
        {
            bound.push(("stacks.duration", s.duration, s.duration_rank.as_ref(), b));
        }
        let mut chances: Vec<&Cond> = vec![&e.when];
        if let Some(g) = e.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
            chances.push(g);
        }
        while let Some(c) = chances.pop() {
            match c {
                Cond::Trigger {
                    chance,
                    bind_chance: Some(b),
                    chance_rank,
                    ..
                } => bound.push(("when.chance", *chance, chance_rank.as_ref(), b)),
                Cond::All(v) | Cond::Any(v) => chances.extend(v.iter()),
                _ => {}
            }
        }
        for (what, max, curve, b) in bound {
            let Some(tok) = BindingToken::parse(&b.0) else {
                continue;
            };
            let form = match tok.conv {
                BindConv::Percent => Written::Percent,
                BindConv::Multiplier => Written::Multiplier,
                BindConv::Raw => Written::Absolute,
            };
            for (r, text) in ranks.iter().enumerate() {
                let toks = number_tokens(text);
                if toks.len() != top_n {
                    continue;
                }
                let Some(w) = toks.get(tok.k - 1) else {
                    continue;
                };
                let dec = text[w.span.0..w.span.1]
                    .split_once('.')
                    .map_or(0, |(_, d)| d.len().min(9) as u8);
                let v = curve.map_or(max, |c| c.value(max, r as u8, r_max));
                if !matches_written_dec(v, form, w.value, dec) {
                    let shown = if what == "value" {
                        render_effect(e, r as u8, r_max).unwrap_or_default()
                    } else {
                        format!("{what} {v}")
                    };
                    cx.strict(
                        report,
                        DataKey::CheckRankScaling
                            .message()
                            .arg(
                                "item",
                                format!("{} ({shown} vs {})", cx.effect_name(e, i), w.value),
                            )
                            .arg("rank", r as u32),
                    );
                    break;
                }
            }
        }
    }
}

/// The unbound rank curves (T13d): `count_rank` of `proc_on_event` (Secondary Cryogenic 1 / 1 / 2 / 2 / 3 / 3) and
/// `hit.min_distance_rank` (Spring-Loaded Broadhead 45 … 15 m; in the effect scope, the scope factors and a
/// `counter_bonus` `applies_to`) on an item of maximum rank R: a table of R + 1 entries whose rank-R entry is the
/// field's value; every rank's count ≥ 1 and distance ≥ 0 (09 E-9.13); a `min_distance_rank` without the
/// `min_distance` it scales (L1 would ignore it). The per-rank count is also compared with the rank texts (`ranks`,
/// WFCD `levelStats`) when every rank text has the number structure of the top rank's and exactly one of its numbers
/// is the field's count at rank R: L1's count (rounded, ≥ 1) must be that number at every rank.
fn check_rank_curve_shapes(
    cx: &ItemCtx<'_>,
    r_max: u8,
    ranks: Option<&[String]>,
    report: &mut Report,
) {
    use wfd_model::{Mechanic, RankCurve, Scope};
    let bad = |what: String, r: u8, report: &mut Report| {
        cx.strict(
            report,
            DataKey::CheckRankScaling
                .message()
                .arg("item", what)
                .arg("rank", u32::from(r)),
        );
    };
    for (i, e) in cx.file.effects.iter().enumerate() {
        let name = cx.effect_name(e, i);
        let mut curves: Vec<(&str, f64, &RankCurve, f64)> = Vec::new();
        let mut scopes: Vec<&Scope> = vec![&e.scope];
        scopes.extend(e.scope_factor.iter().map(|f| &f.when));
        match &e.target {
            Target::Mechanic(Mechanic::ProcOnEvent(p)) => {
                if let Some(c) = &p.count_rank {
                    curves.push(("count", f64::from(p.count), c, 1.0));
                }
            }
            Target::Mechanic(Mechanic::CounterBonus(p)) => {
                scopes.extend(p.applies_to.as_deref());
            }
            _ => {}
        }
        for sc in scopes {
            match (&sc.hit.min_distance_rank, sc.hit.min_distance) {
                (Some(c), Some(d)) => curves.push(("min_distance", d, c, 0.0)),
                (Some(_), None) => bad(
                    format!("{name} (min_distance_rank without min_distance)"),
                    r_max,
                    report,
                ),
                _ => {}
            }
        }
        if r_max == 0 {
            // An unranked item (or no rank source): nothing to compare a curve with.
            continue;
        }
        for (what, max, curve, floor) in curves {
            let name = format!("{name} ({what})");
            if let RankCurve::Table(t) = curve
                && t.len() != usize::from(r_max) + 1
            {
                bad(
                    format!("{name}: {} entries for ranks 0 ..= {r_max}", t.len()),
                    r_max,
                    report,
                );
                continue;
            }
            let top = curve.value(max, r_max, r_max);
            if (top - max).abs() > 1e-9 {
                bad(
                    format!("{name}: rank {r_max} gives {top}, the field {max}"),
                    r_max,
                    report,
                );
                continue;
            }
            if let Some(r) = (0..=r_max).find(|r| curve.value(max, *r, r_max) < floor) {
                bad(format!("{name}: below {floor}"), r, report);
                continue;
            }
            if what == "count"
                && let Some(r) = count_text_mismatch(max, curve, r_max, ranks)
            {
                bad(
                    format!(
                        "{name}: rank {r} gives {}, the rank text another count",
                        curve.value(max, r, r_max).round().max(1.0)
                    ),
                    r,
                    report,
                );
            }
        }
    }
}

/// The first rank whose L1 count (`count_rank` at rank r, rounded, ≥ 1; `compile::lower` `mechanic`) differs from the
/// rank text's count (see [`check_rank_curve_shapes`]); `None` when it matches at every rank or the texts do not say
/// (another number of ranks or number structure, no number or several numbers equal to the count at rank R).
fn count_text_mismatch(
    count: f64,
    curve: &wfd_model::RankCurve,
    r_max: u8,
    ranks: Option<&[String]>,
) -> Option<u8> {
    let ranks = ranks?;
    if ranks.len() != usize::from(r_max) + 1 {
        return None;
    }
    let toks: Vec<Vec<f64>> = ranks
        .iter()
        .map(|t| number_tokens(t).iter().map(|w| w.value).collect())
        .collect();
    let top = toks.last()?;
    if toks.iter().any(|t| t.len() != top.len()) {
        return None;
    }
    let mut at = top
        .iter()
        .enumerate()
        .filter(|(_, v)| (**v - count).abs() < 1e-9)
        .map(|(k, _)| k);
    let k = at.next()?;
    if at.next().is_some() {
        return None;
    }
    (0..=r_max).find(|&r| {
        let n = curve.value(count, r, r_max).round().max(1.0);
        (n - toks[usize::from(r)][k]).abs() > 1e-9
    })
}

/// Ranges and units: finite values of plausible size, stacks ≥ 1 and gain ≥ 1, durations ≥ 0 (0 = no expiry, DC-21),
/// chances in [0, 1] (of `when` and `stacks.gain_on`, inside `all` / `any` too), the Tauforged factor 1.5.
pub fn check_ranges(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    let msg = |what: String, v: f64| {
        DataKey::CheckRanges
            .message()
            .arg("effect", what)
            .arg("value", v)
    };
    if let Some(t) = f.tauforged_factor
        && (t - 1.5).abs() > 1e-12
    {
        report.error(msg(format!("{}.tauforged_factor", f.id), t));
    }
    for (i, e) in f.effects.iter().enumerate() {
        let name = cx.effect_name(e, i);
        let mut values: Vec<f64> = Vec::new();
        match &e.value {
            ValueExpr::Const(x) => values.push(*x),
            ValueExpr::Ranked { max, rank, .. } => {
                values.push(*max);
                if let wfd_model::RankCurve::Table(t) = rank {
                    values.extend(t.iter().copied());
                }
            }
            ValueExpr::Variants { by } => values.extend(by.values().copied()),
            ValueExpr::TableBy { values: v, .. } => values.extend(v.iter().copied()),
            _ => {}
        }
        for v in values {
            if !v.is_finite() || v.abs() > 1000.0 {
                report.error(msg(format!("{name}.value"), v));
            }
        }
        let mut conds: Vec<(&str, &Cond)> = vec![("when", &e.when)];
        if let Some(g) = e.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
            conds.push(("stacks.gain_on", g));
        }
        while let Some((at, c)) = conds.pop() {
            match c {
                Cond::Trigger { chance, .. } if !(0.0..=1.0).contains(chance) => {
                    report.error(msg(format!("{name}.{at}.chance"), *chance));
                }
                Cond::All(v) | Cond::Any(v) => conds.extend(v.iter().map(|x| (at, x))),
                _ => {}
            }
        }
        if let Some(s) = &e.stacks {
            if s.max < 1 && !s.unbounded {
                report.error(msg(format!("{name}.stacks.max"), f64::from(s.max)));
            }
            if s.gain < 1 {
                report.error(msg(format!("{name}.stacks.gain"), f64::from(s.gain)));
            }
            if !(s.duration >= 0.0 && s.duration.is_finite()) {
                report.error(msg(format!("{name}.stacks.duration"), s.duration));
            }
        }
    }
}

/// The Tennokai rule (07 E-7.17 as decided by the spec round of 2026-12-01; T08b-3): every Tennokai mod (an effect
/// gated on the `tennokai` flag, or a text that says "Enables Tennokai") carries a window entry `tennokai_window` of
/// at least 2 s, and at least the window its text names ("Increases opportunity window to 4.0s": Opportunity's Reach
/// 4 s, the larger value wins), so a mod without a stat of its own (Mentor's Legacy) still enables it; a
/// `tennokai_chance` entry of 0 is no substitute.
pub fn check_tennokai(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    if f.status == EffectStatus::Unmodelled || f.status == EffectStatus::NoDamageEffect {
        return;
    }
    let gated = f
        .scope
        .iter()
        .chain(f.effects.iter().map(|e| &e.scope))
        .any(|s| s.hit.flags.contains(InstanceFlags::TENNOKAI));
    let text = f
        .upstream
        .as_ref()
        .map(|u| u.text.to_lowercase())
        .unwrap_or_default();
    if !gated && !text.contains("enables tennokai") {
        return;
    }
    // The window the text names ("Increases opportunity window to 4.0s", Opportunity's Reach), else the 2 s default.
    let named = regex::Regex::new(r"opportunity window to (\d+(?:\.\d+)?)\s*s")
        .expect("static pattern")
        .captures(&text)
        .and_then(|c| c[1].parse::<f64>().ok());
    let need = named.unwrap_or(2.0).max(2.0);
    let window = f.effects.iter().any(|e| {
        e.target == Target::Stat(StatKey::TennokaiWindow)
            && crate::render::max_value(&e.value).is_some_and(|v| v >= need - 1e-9)
    });
    if !window {
        report.error(
            DataKey::CheckApplicability
                .message()
                .arg("effect", f.id.to_string())
                .arg(
                    "stat",
                    format!(
                        "tennokai_window ≥ {need} s (07 E-7.17: every Tennokai mod carries T_tk; Opportunity's \
                         Reach the window its text names)"
                    ),
                ),
        );
    }
}

/// The "Fire/Charge Rate" rule (06 E-6.4 Decision, spec round; T08a-R1): the line is one bonus through ΣFR, so the
/// number of such a line is bound by exactly one effect, on `fire_rate`, and the file has no `charge_rate` row at all
/// (bound or a constant).
pub fn check_fire_charge_rate(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    let Some(up) = &f.upstream else { return };
    let toks = number_tokens(&up.text);
    let mut ks: BTreeSet<usize> = BTreeSet::new();
    for (offset, line) in line_spans(&up.text) {
        if line.contains("Fire/Charge Rate") {
            for t in &toks {
                if t.span.0 >= offset && t.span.1 <= offset + line.len() {
                    ks.insert(t.k);
                }
            }
        }
    }
    if !ks.is_empty()
        && let Some((i, e)) = f
            .effects
            .iter()
            .enumerate()
            .find(|(_, e)| e.target == Target::Stat(StatKey::ChargeRate))
    {
        // Bound or not: the line is one bonus through ΣFR, so no `charge_rate` row may stand beside it.
        report.error(
            DataKey::CheckApplicability
                .message()
                .arg("effect", cx.effect_name(e, i))
                .arg(
                    "stat",
                    "no charge_rate row for a \"Fire/Charge Rate\" line (06 E-6.4)",
                ),
        );
    }
    for k in ks {
        let rows: Vec<&EffectDef> = f
            .effects
            .iter()
            .filter(|e| {
                matches!(&e.value, ValueExpr::Ranked { bind: Some(b), .. }
                    if BindingToken::parse(&b.0).is_some_and(|t| t.k == k))
            })
            .collect();
        let bad = rows.len() > 1
            || rows
                .iter()
                .any(|e| e.target != Target::Stat(StatKey::FireRate));
        if bad {
            report.error(
                DataKey::CheckApplicability
                    .message()
                    .arg("effect", format!("{} n{k}", f.id))
                    .arg(
                        "stat",
                        "one fire_rate row for a \"Fire/Charge Rate\" line (06 E-6.4)",
                    ),
            );
        }
    }
}

/// Whether an effect's target enters a draw of 02 (§4.8 "Rolls do not depend on the layer", EC-02-91): the multishot
/// (MS, E-2.1), the critical chance (CC, E-2.4), the Vigilante tier raise (p_vig, E-2.6), the status chance (SC,
/// E-2.11), the type weights w_s through the damage-type quantities q_t (physical and elemental rows, 01 §4.10; a
/// damage conversion), the forced procs φ_s (02 §4.7.2) and the chance mechanics of E-2.15 to E-2.20 (`proc_on_event`,
/// `proc_after_ticks`, `random_multiplier`). Vulnerabilities (`vuln_add`, a `target_vuln` group), the crit damage
/// multiplier (CDM, E-2.5) and the damage multipliers of E-12 enter no draw.
pub fn enters_draw(t: &Target) -> bool {
    use wfd_model::Mechanic as M;
    match t {
        Target::Stat(k) => matches!(
            k,
            StatKey::Multishot
                | StatKey::MultishotBaseAdd
                | StatKey::LockMultishot
                | StatKey::CcBaseAdd
                | StatKey::CcRel
                | StatKey::CcAbs
                | StatKey::CcFloor
                | StatKey::CcFinalMul
                | StatKey::CcSet
                | StatKey::TierRaise
                | StatKey::ScBaseAdd
                | StatKey::ScRel
                | StatKey::ScAbs
                | StatKey::ScMul
                | StatKey::ScSet
                | StatKey::Forced(_)
                | StatKey::Phys(_)
                | StatKey::PhoenixTalons
                | StatKey::ElemNc(_)
        ),
        Target::Element(_) => true,
        Target::Mechanic(M::CounterBonus(p)) => enters_draw(&Target::Stat(p.stat)),
        Target::Mechanic(
            M::ProcOnEvent(_) | M::ProcAfterTicks(_) | M::RandomMultiplier(_) | M::ConvertDamage(_),
        ) => true,
        _ => false,
    }
}

/// Layer scope on draw inputs (error; pipeline.md §7 row "Layer scope on draw inputs", 02 §4.8, EC-02-91, open-items
/// §17): an effect whose target enters a draw ([`enters_draw`]) carries no layer mask (`Scope.layers` other than all
/// three) on any scope the engine evaluates for it: the effect's scope, the file's default scope it inherits, the
/// sub-scope `when` of each `scope_factor` (L0 gates a scope factor through the same scope test, a non-full layer set
/// becoming a `Layers` gate) and a `counter_bonus.applies_to`. Pellets, tier and procs of an instance are the same on
/// every layer its damage reaches. Vulnerability, CDM and E-12 masks stay allowed. Reported with the schema key
/// (`{file}: {detail}`), the effect, its target and the mask's layer names in the detail.
pub fn check_layer_scope(cx: &ItemCtx<'_>, report: &mut Report) {
    let f = cx.file;
    for (i, e) in f.effects.iter().enumerate() {
        if !enters_draw(&e.target) {
            continue;
        }
        let mut scopes: Vec<(&str, &wfd_model::Scope)> = vec![("scope", &e.scope)];
        if e.scope == wfd_model::Scope::default()
            && let Some(s) = &f.scope
        {
            scopes.push(("the file's default scope", s));
        }
        for sf in &e.scope_factor {
            scopes.push(("a scope_factor sub-scope", &sf.when));
        }
        if let Target::Mechanic(wfd_model::Mechanic::CounterBonus(p)) = &e.target
            && let Some(at) = &p.applies_to
        {
            scopes.push(("counter_bonus.applies_to", at));
        }
        for (place, s) in scopes {
            if s.layers == wfd_model::LayerSet::all() {
                continue;
            }
            report.error(schema_msg(
                cx,
                format!(
                    "effect {}: {} enters a draw, but {place} masks the layers to {}; a draw input takes no layer \
                     mask, its rolls do not depend on the layer (02 §4.8, EC-02-91; pipeline.md §7 \"Layer scope on \
                     draw inputs\")",
                    cx.effect_name(e, i),
                    draw_target_name(&e.target),
                    layer_names(s.layers),
                ),
            ));
        }
    }
}

/// The readable name of a draw input ([`enters_draw`]) as the curated TOML writes it: `cc_rel`, `forced.SLA`,
/// `element`, `proc_on_event`, `counter_bonus on cc_rel`.
fn draw_target_name(t: &Target) -> String {
    match t {
        Target::Stat(k) => k.to_string(),
        Target::Element(_) => "element".into(),
        Target::Mechanic(wfd_model::Mechanic::CounterBonus(p)) => {
            format!("counter_bonus on {}", p.stat)
        }
        Target::Mechanic(m) => serde_json::to_value(m.kind())
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("{:?}", m.kind())),
        _ => "this target".into(),
    }
}

/// The layer names of a mask, in spec order (`OG, SH`; `none` for the empty set).
fn layer_names(s: wfd_model::LayerSet) -> String {
    let v: Vec<&str> = wfd_model::Layer::ALL
        .iter()
        .filter(|l| s.has(**l))
        .map(|l| l.name())
        .collect();
    if v.is_empty() {
        "none".into()
    } else {
        v.join(", ")
    }
}

/// The lines of an upstream text with their byte offsets: a line ends at a newline or at the literal two characters
/// `\n` of WFCD strings (T29-R12: Archgun Ace's WFCD text "On Headshot Kill:\\n+50% Fire/Charge Rate\\n…"; the same
/// breaks as `effects::text::normalise_lines`). A `\r` before a newline stays in its line (it holds no number).
pub fn line_spans(text: &str) -> Vec<(usize, &str)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        let width = match b[i] {
            b'\n' => 1,
            b'\\' if b.get(i + 1) == Some(&b'n') => 2,
            _ => 0,
        };
        if width == 0 {
            i += 1;
            continue;
        }
        out.push((start, &text[start..i]));
        i += width;
        start = i;
    }
    out.push((start, &text[start..]));
    out
}

/// The comparison key of an upstream line: markup (`<DT_FIRE_COLOR>`) dropped, letters and digits only, lower case
/// ("+1.5 Punch Through" and "+1.5 punch through." are one line).
fn line_key(line: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in line.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag && c.is_alphanumeric() => out.extend(c.to_lowercase()),
            _ => {}
        }
    }
    out
}

/// What a tier-1 item's WFCD text lacks of its wiki Description (T20-R1): every normalised wiki line (pipeline.md
/// §6.2 line rules, `normalise_lines`) without an equal WFCD line, as (line, what it carries: a condition prefix
/// "When Aiming:", a number the WFCD text does not have, or a line "Fire Rate cannot be modified"). A line with
/// neither a prefix nor a lost number is reported only when it carries a lock, a condition or a damage-model term
/// ([`carries_rule`]); descriptive prose ("Improves the Blast Radius of weapons with Radial Attacks", which restates
/// the numeric line WFCD keeps) loses nothing the model reads.
pub fn wfcd_text_loss(wiki: &str, wfcd: &str) -> Vec<(String, &'static str)> {
    let have: BTreeSet<String> = normalise_lines(wfcd).iter().map(|l| line_key(l)).collect();
    let mut numbers: Vec<f64> = number_tokens(wfcd).iter().map(|t| t.value).collect();
    let mut out = Vec::new();
    for l in normalise_lines(wiki) {
        let lost: Vec<f64> = number_tokens(&l)
            .iter()
            .map(|t| t.value)
            .filter(
                |v| match numbers.iter().position(|x| (x - v).abs() < 1e-9) {
                    Some(i) => {
                        numbers.swap_remove(i);
                        false
                    }
                    None => true,
                },
            )
            .collect();
        if have.contains(&line_key(&l)) {
            continue;
        }
        let what = if is_header(&l) {
            "condition prefix"
        } else if !lost.is_empty() {
            "number"
        } else if carries_rule(&l) {
            "line"
        } else {
            continue;
        };
        out.push((l, what));
    }
    out
}

/// Whether a wiki line without a number or condition prefix still says something the damage model reads: a lock or
/// a condition word ("cannot be modified", "Only compatible with …", "when dealing damage") or a damage-model term
/// (damage, critical, status, multishot, fire rate, …). Whole words, case ignored.
pub fn carries_rule(line: &str) -> bool {
    const WORDS: &[&str] = &[
        "cannot",
        "can't",
        "only",
        "not",
        "unless",
        "except",
        "when",
        "while",
        "if",
        "after",
        "until",
        "during",
        "instead",
        "damage",
        "critical",
        "status",
        "proc",
        "procs",
        "multishot",
        "headshot",
        "headshots",
        "combo",
        "reload",
        "magazine",
    ];
    const PHRASES: &[&str] = &["fire rate", "attack speed", "weak point", "charge rate"];
    let lower = line.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
    let joined = format!(" {} ", words.join(" "));
    words.iter().any(|w| WORDS.contains(w))
        || PHRASES.iter().any(|p| joined.contains(&format!(" {p} ")))
}

/// Tier-1 text loss (warning; T20-R1): a tier-1 (`auto`) item reads WFCD `levelStats` first (pipeline.md §5.1,
/// `effects::best_texts`), and WFCD sometimes drops a line, a number or a condition prefix of the pinned wiki
/// Description ("When Aiming:" of Measured Burst, "Fire Rate cannot be modified" of the Cannonades, the random-proc
/// line of Amanata Pressure and Higasa Serration). Each such wiki line is reported, so a batch curates the item from
/// `wiki.Description`; the tier-1 import would otherwise apply a conditional line unconditionally or drop a lock.
pub fn check_tier1_text_loss(it: &JoinedItem, report: &mut Report) {
    if it.effect_tier != Some(EffectTier::StatLine) {
        return;
    }
    let (Some(wiki), Some(wfcd)) = (
        current_text(it, field::WIKI_DESCRIPTION),
        current_text(it, field::WFCD_LEVEL_STATS),
    ) else {
        return;
    };
    for (line, what) in wfcd_text_loss(&wiki, &wfcd) {
        report.warning(
            DataKey::CheckCrossSource
                .message()
                .arg("weapon", format!("{} ({})", it.name, it.unique_name))
                .arg(
                    "field",
                    format!(
                        "the wiki.Description {what} \"{line}\" (absent from wfcd.levelStats, which tier 1 \
                         imports: curate the item from wiki.Description; T20-R1)"
                    ),
                ),
        );
    }
}

/// One id per curated record (T22-R2): two item files with one `id` would both apply to the same catalogue item (the
/// later one silently winning), and a perk id is an item id too, so every id of the tree (item and set files, the
/// perks of Incarnon family files) names one file or perk. Error, naming both files.
pub fn check_duplicate_ids(tree: &CuratedTree, report: &mut Report) {
    let mut seen: BTreeMap<&str, String> = BTreeMap::new();
    let records = tree
        .items
        .iter()
        .map(|(p, f)| (f.id.as_str(), p.display().to_string()))
        .chain(tree.incarnon.iter().flat_map(|(p, f)| {
            f.perks
                .iter()
                .map(move |k| (k.id.as_str(), format!("{} (perk)", p.display())))
        }));
    for (id, file) in records {
        if let Some(first) = seen.get(id) {
            report.error(
                DataKey::CheckReferences
                    .message()
                    .arg("file", file.clone())
                    .arg(
                        "id",
                        format!("{id}: the id of {first} as well (one curated file per id)"),
                    ),
            );
        } else {
            seen.insert(id, file);
        }
    }
}

/// The item checks of pipeline.md §7 on every perk of every Incarnon family file (T18b-R1): a perk is checked like an
/// item file of a weapon-slot kind (its element entries take the `Slot` order of the perk slot `inc<t>`,
/// domain-model.md §13), against its own `upstream` text. No upstream record carries perk text, so a perk has no
/// catalogue item: the Rank-scaling check does not apply (perks have no ranks) and binding reads the stored text.
pub fn check_perks(
    tree: &CuratedTree,
    rules: &CuratedRules,
    weapons: &BTreeMap<&str, &str>,
    report: &mut Report,
) {
    for (path, fam) in &tree.incarnon {
        for p in &fam.perks {
            let f = perk_file(p, fam);
            let cx = ItemCtx {
                path,
                file: &f,
                item: None,
                rules,
                weapons,
                set_exists: false,
            };
            check_item(&cx, report);
        }
    }
}

/// A perk as an item file for the item checks (kind `weapon_mod`: a weapon-slot item, domain-model.md §13).
pub fn perk_file(
    p: &wfd_model::curated::CuratedPerk,
    fam: &wfd_model::curated::IncarnonFamilyFile,
) -> CuratedItemFile {
    CuratedItemFile {
        schema: fam.schema,
        id: p.id.clone(),
        name: p.name.clone(),
        kind: CuratedKind::WeaponMod,
        status: p.status,
        sources: p.sources.clone(),
        upstream: p.upstream.clone(),
        ignore_numbers: p.ignore_numbers.clone(),
        excluded_lines: p.excluded_lines.clone(),
        notes: p.notes.clone(),
        scope: p.scope.clone(),
        effects: p.effects.clone(),
        group: None,
        toggle: None,
        strength_scaled: None,
        duration_scaled: None,
        default_caster: None,
        subsumable: None,
        color: None,
        tauforged_factor: None,
        inspiration_key: None,
        inspiration_name: None,
        max_rank: None,
        member_scale: None,
        noncounting: Vec::new(),
        ability_source: None,
        params: Vec::new(),
    }
}

/// Incarnon completeness: every curated family has perks for the evolutions with a choice, 2..=T(W) (09 E-9.60: T(W)
/// = 5 for a native line, 4 for a Genesis; error, the file exists; T18b), no perk above T(W) ("no choice for t >
/// T(W)"; also a placement error, `join::placed`), and its variants name catalogue weapons (References).
pub fn check_incarnon(tree: &CuratedTree, weapons: &BTreeMap<&str, &str>, report: &mut Report) {
    for (path, f) in &tree.incarnon {
        let tiers: BTreeSet<u8> = f.perks.iter().map(|p| p.tier).collect();
        let tw = crate::join::placed::evolutions(f.native);
        if let Some(t) = tiers.iter().copied().find(|t| *t > tw) {
            report.error(DataKey::CheckIncarnon.message().arg(
                "family",
                format!(
                    "{} (a perk at tier {t}, but the line has {tw} evolutions; 09 E-9.60 T(W))",
                    f.family
                ),
            ));
        }
        for t in 2..=tw {
            if !tiers.contains(&t) {
                report.error(
                    DataKey::CheckIncarnon
                        .message()
                        .arg("family", format!("{} (tier {t} has no perk)", f.family)),
                );
            }
        }
        for w in f.variants.values() {
            if !weapons.contains_key(w.as_str()) {
                report.error(
                    DataKey::CheckReferences
                        .message()
                        .arg("file", path.display().to_string())
                        .arg("id", w.to_string()),
                );
            }
        }
    }
}

/// Upgrade types (warning): the wiki `UpgradeTypes` of a modelled item map to the expected targets
/// (`WEAPON_DAMAGE_AMOUNT` → `base_dmg`, `WEAPON_FIRE_ITERATIONS` → `multishot`, `WEAPON_DAMAGE_IF_VICTIM_PROC_ACTIVE`
/// → the CO family; the tags are sometimes wrong, `DS:wiki` §11).
pub fn check_upgrade_types(it: &JoinedItem, report: &mut Report) {
    if it.effects.is_empty() {
        return;
    }
    let Some(m) = &it.wiki_mod else { return };
    let has = |pred: &dyn Fn(&Target) -> bool| it.effects.iter().any(|e| pred(&e.target));
    for u in &m.upgrade_types {
        let ok = match &**u {
            "WEAPON_DAMAGE_AMOUNT" => has(&|t| *t == Target::Stat(StatKey::BaseDmg)),
            "WEAPON_FIRE_ITERATIONS" => has(&|t| *t == Target::Stat(StatKey::Multishot)),
            "WEAPON_DAMAGE_IF_VICTIM_PROC_ACTIVE" => has(&|t| {
                matches!(
                    t,
                    Target::Stat(
                        StatKey::CoPerStatus
                            | StatKey::CoFlat
                            | StatKey::CoPerColdStack
                            | StatKey::CoFlatExcluded
                    )
                )
            }),
            _ => true,
        };
        if !ok {
            report.warning(
                DataKey::CheckUpgradeTypes
                    .message()
                    .arg("item", it.unique_name.as_str())
                    .arg("upgrade_type", u.as_ref()),
            );
        }
    }
}
