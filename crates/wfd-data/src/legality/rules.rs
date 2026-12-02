//! The checks of spec 09 over a build: per slot (E-9.2, E-9.3, §3, §4, E-9.11, §7, §8, §9, §12, §13) and per build
//! (E-9.16 `cap.rank`, E-9.18 capacity, §10 Helminth, E-9.41, §14 valence). Violations come out in canonical order
//! (slot order, then rule key; AD-19).

use super::capacity::{self, frame_problem, weapon_mains};
use super::ctx::{
    CompatFail, WeaponCtx, arcane_family, category_names, layout, mod_compat, stance_compat,
    tag_name,
};
use super::riven::check_riven;
use super::{CapacityModel, v};
use crate::GameData;
use smallvec::SmallVec;
use wfd_model::message::LegalityKey as K;
use wfd_model::{
    Build, CapacityMode, CompanionKind, DamageType, EquipmentClass, FormaTypes, Item, ItemId,
    ItemKind, ModSlotType, Pick, RuleSeverity, Scenario, ShardColor, ShardPick, Slot, SlotId,
    SlotKind, Violation,
};

/// Which rules run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// Every rule ([`super::check`]).
    Build,
    /// The per-slot rules ([`super::check_slot`]): no capacity, Helminth, valence or companion pieces.
    Slot,
}

fn key_arg(it: &Item) -> f64 {
    f64::from(it.key.0)
}

/// The content kind of an item in a mod or arcane slot (09 E-9.3).
fn content_kind(it: &Item) -> Option<SlotKind> {
    Some(match it.kind {
        ItemKind::WeaponMod { .. } | ItemKind::FrameMod { .. } => SlotKind::General,
        ItemKind::Stance { .. } => SlotKind::Stance,
        ItemKind::Aura => SlotKind::Aura,
        ItemKind::WeaponArcane { .. } | ItemKind::FrameArcane => SlotKind::Arcane,
        ItemKind::Shard { .. } => SlotKind::Shard,
        ItemKind::IncarnonPerk { .. } => SlotKind::IncarnonPerk,
        ItemKind::Buff { .. } | ItemKind::CustomStat { .. } => return None,
    })
}

/// `exilus_ok(m)` of 09 E-9.3 (PE `isUtility`).
fn exilus_ok(it: &Item) -> bool {
    matches!(
        it.kind,
        ItemKind::WeaponMod { exilus: true, .. } | ItemKind::FrameMod { exilus: true }
    )
}

fn slot_kind(slot: SlotId, kind: &str) -> Violation {
    v(K::SlotKind, &[slot])
        .arg("slot", slot.to_string())
        .arg("kind", kind)
        .done()
}

fn slot_count(slot: SlotId) -> Violation {
    v(K::SlotCount, &[slot])
        .arg("slot", slot.to_string())
        .done()
}

fn rank_check(it: &Item, r: u8, slot: SlotId, out: &mut Vec<Violation>) {
    if r > it.max_rank {
        out.push(
            v(K::RankRange, &[slot])
                .arg("item", key_arg(it))
                .arg("rank", f64::from(r))
                .arg("max", f64::from(it.max_rank))
                .done(),
        );
    }
}

fn compat_violation(gd: &GameData, it: &Item, slot: SlotId, f: CompatFail) -> Violation {
    match f {
        CompatFail::Type => v(K::CompatType, &[slot]).arg("item", key_arg(it)).done(),
        CompatFail::Tags(t) => v(K::CompatTags, &[slot])
            .arg("item", key_arg(it))
            .arg("tag", t.map_or_else(|| "".into(), |t| tag_name(gd, t)))
            .done(),
        CompatFail::Semi => v(K::CompatSemi, &[slot]).arg("item", key_arg(it)).done(),
        CompatFail::Magazine => v(K::CompatMagazine, &[slot])
            .arg("item", key_arg(it))
            .done(),
    }
}

/// E-9.9 and E-9.10 D1 over the mods of one item (weapon: general, exilus, stance; warframe: general, exilus, auras).
fn exclusion(gd: &GameData, mods: &[(SlotId, ItemId)], out: &mut Vec<Violation>) {
    let items = &gd.bundle().items;
    for (i, (sa, a)) in mods.iter().enumerate() {
        for (sb, b) in &mods[i + 1..] {
            let (Some(ia), Some(ib)) = (items.get(a.idx()), items.get(b.idx())) else {
                continue;
            };
            if a == b {
                out.push(v(K::DupMod, &[*sa, *sb]).arg("item", key_arg(ia)).done());
            } else if ia.incompat.contains(b) || ib.incompat.contains(a) {
                out.push(
                    v(K::ExclPair, &[*sa, *sb])
                        .arg("a", key_arg(ia))
                        .arg("b", key_arg(ib))
                        .done(),
                );
            }
        }
    }
}

/// The weapon's slot rules.
fn weapon_rules(cx: &WeaponCtx<'_>, b: &Build, out: &mut Vec<Violation>) {
    let gd = cx.gd;
    let items = &gd.bundle().items;
    let mut mods: Vec<(SlotId, ItemId)> = Vec::new();
    let mut rivens: Vec<SlotId> = Vec::new();
    let general = b
        .r#gen
        .iter()
        .enumerate()
        .map(|(i, s)| (SlotId::Gen(i as u8), s))
        .chain(std::iter::once((SlotId::Exilus, &b.exilus)));
    for (id, s) in general {
        if matches!(s, Slot::Empty) {
            continue;
        }
        if cx.slot_def(id).is_none() {
            out.push(slot_count(id));
            continue;
        }
        match s {
            Slot::Empty => {}
            Slot::Riven(r) => {
                if id == SlotId::Exilus {
                    out.push(slot_kind(id, "riven"));
                    continue;
                }
                rivens.push(id);
                out.extend(check_riven(gd, cx.w, r, Some(id)).1);
            }
            Slot::Mod { item, rank, .. } => {
                let Some(it) = items.get(item.idx()) else {
                    continue;
                };
                let kind_ok = content_kind(it) == Some(SlotKind::General)
                    && (id != SlotId::Exilus || exilus_ok(it));
                if !kind_ok {
                    out.push(slot_kind(id, it.kind.slug()));
                } else if let Err(f) = mod_compat(cx, b, it) {
                    out.push(compat_violation(gd, it, id, f));
                }
                rank_check(it, *rank, id, out);
                mods.push((id, *item));
            }
        }
    }
    // Stance slot (E-9.3, E-9.8, X-STANCE).
    if let Some(st) = b.stance.and_then(|s| gd.bundle().stances.get(s.idx()))
        && let Some(it) = items.get(st.item.idx())
    {
        let id = SlotId::Stance;
        if cx.slot_def(id).is_none() {
            out.push(slot_count(id));
        } else {
            let fixed =
                cx.w.melee
                    .as_ref()
                    .and_then(|m| m.fixed_stance)
                    .and_then(|s| gd.bundle().stances.get(s.idx()))
                    .map(|s| s.item);
            if cx.stance_fixed {
                if fixed != Some(it.id) {
                    out.push(slot_kind(id, "stance"));
                }
                if b.stance_rank.is_some_and(|r| r != 3) {
                    out.push(
                        v(K::RankRange, &[id])
                            .arg("item", key_arg(it))
                            .arg("rank", f64::from(b.stance_rank.unwrap_or(3)))
                            .arg("max", 3.0)
                            .done(),
                    );
                }
            } else {
                if let Err(f) = stance_compat(cx, it) {
                    out.push(compat_violation(gd, it, id, f));
                }
                if let Some(r) = b.stance_rank {
                    rank_check(it, r, id, out);
                }
            }
            mods.push((id, it.id));
        }
    }
    exclusion(gd, &mods, out);
    if rivens.len() > 1 {
        out.push(
            v(K::DupRiven, &rivens)
                .severity(RuleSeverity::IllegalUnverified)
                .done(),
        );
    }
    // Arcane slots (E-9.30, E-9.30a, E-9.10 D2).
    for (i, a) in b.arcanes.iter().enumerate() {
        let Some((item, rank)) = a else { continue };
        let id = SlotId::Arcane(i as u8);
        let Some(it) = items.get(item.idx()) else {
            continue;
        };
        if cx.slot_def(id).is_none() {
            out.push(slot_count(id));
            continue;
        }
        if content_kind(it) != Some(SlotKind::Arcane) {
            out.push(slot_kind(id, it.kind.slug()));
            continue;
        }
        if !arcane_family(it).is_some_and(|f| cx.arcane_families(id).contains(&f)) {
            out.push(v(K::ArcaneFamily, &[id]).arg("item", key_arg(it)).done());
        } else if let Some(t) = it.compat.forbid_tags.iter().find(|t| cx.has_tag(**t)) {
            out.push(
                v(K::ArcaneGate, &[id])
                    .arg("item", key_arg(it))
                    .arg("tag", tag_name(gd, *t))
                    .done(),
            );
        }
        rank_check(it, *rank, id, out);
    }
    if let [Some((a, _)), Some((b2, _))] = b.arcanes
        && a == b2
        && let Some(it) = items.get(a.idx())
    {
        out.push(
            v(K::DupArcane, &[SlotId::Arcane(0), SlotId::Arcane(1)])
                .arg("item", key_arg(it))
                .done(),
        );
    }
    // Incarnon evolutions (E-9.60).
    for (k, choice) in b.incarnon.iter().enumerate() {
        let Some(index) = choice else { continue };
        let t = k as u8 + 2;
        let id = SlotId::Inc(t);
        match &cx.w.incarnon {
            None => out.push(v(K::IncarnonLine, &[id]).done()),
            Some(_) if cx.slot_def(id).is_none() => out.push(slot_count(id)),
            Some(inc) => {
                let tiers = if inc.native { 5 } else { 4 };
                let listed = inc.tiers.get(usize::from(t) - 1).map_or(0, |p| p.len());
                if t > tiers || usize::from(*index) >= listed {
                    out.push(v(K::IncarnonTier, &[id]).arg("tier", f64::from(t)).done());
                }
                if !cx.form_available {
                    out.push(v(K::IncarnonForm, &[id]).done());
                }
            }
        }
    }
}

/// 09 E-9.8 for warframe mods: PE type WARFRAME or AURA; an augment (a `Type` naming a warframe) only on that
/// warframe when the frame identity is set (Decision: allowed otherwise).
fn frame_mod_compat(gd: &GameData, b: &Build, it: &Item) -> bool {
    if !matches!(
        it.compat.slot_type,
        Some(ModSlotType::Warframe | ModSlotType::Aura)
    ) {
        return false;
    }
    let names = category_names(gd, it.compat.categories);
    if names.is_empty() || names.iter().any(|n| matches!(*n, "Warframe" | "Aura")) {
        return true;
    }
    let Some(frame) = b.frame.frame.and_then(|f| gd.bundle().frames.get(f.idx())) else {
        return true;
    };
    let base = frame
        .variant_of
        .and_then(|v| gd.bundle().frames.get(v.idx()))
        .unwrap_or(frame);
    [frame, base].iter().any(|f| {
        let name = gd.name(&f.name);
        let short = name
            .trim_end_matches(" Prime")
            .trim_end_matches(" Umbra")
            .to_ascii_lowercase();
        names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(&name) || n.to_ascii_lowercase() == short)
    })
}

/// The warframe's slot rules.
fn frame_rules(gd: &GameData, b: &Build, out: &mut Vec<Violation>) {
    let fl = &b.frame;
    let items = &gd.bundle().items;
    let lay = layout(gd, EquipmentClass::Warframe);
    let has = |id: SlotId| lay.iter().any(|s| s.id == id);
    let frame = fl.frame.and_then(|f| gd.bundle().frames.get(f.idx()));
    let mut mods: Vec<(SlotId, ItemId)> = Vec::new();
    let slots = fl
        .r#gen
        .iter()
        .enumerate()
        .map(|(i, s)| (SlotId::FGen(i as u8), s))
        .chain(std::iter::once((SlotId::FExilus, &fl.exilus)))
        .chain(
            fl.auras
                .iter()
                .enumerate()
                .map(|(i, s)| (SlotId::Aura(i as u8), s)),
        );
    for (id, s) in slots {
        if matches!(s, Slot::Empty) {
            continue;
        }
        let aura_missing =
            matches!(id, SlotId::Aura(i) if frame.is_some_and(|f| i >= f.aura_slots));
        if !has(id) || aura_missing {
            out.push(slot_count(id));
            continue;
        }
        match s {
            Slot::Empty => {}
            Slot::Riven(_) => out.push(slot_kind(id, "riven")),
            Slot::Mod { item, rank, .. } => {
                let Some(it) = items.get(item.idx()) else {
                    continue;
                };
                let want = if matches!(id, SlotId::Aura(_)) {
                    SlotKind::Aura
                } else {
                    SlotKind::General
                };
                let kind_ok =
                    content_kind(it) == Some(want) && (id != SlotId::FExilus || exilus_ok(it));
                if !kind_ok {
                    out.push(slot_kind(id, it.kind.slug()));
                } else if !frame_mod_compat(gd, b, it) {
                    out.push(v(K::CompatType, &[id]).arg("item", key_arg(it)).done());
                }
                rank_check(it, *rank, id, out);
                mods.push((id, *item));
            }
        }
    }
    exclusion(gd, &mods, out);
    for (i, a) in fl.arcanes.iter().enumerate() {
        let Some((item, rank)) = a else { continue };
        let id = SlotId::FArcane(i as u8);
        let Some(it) = items.get(item.idx()) else {
            continue;
        };
        if !has(id) {
            out.push(slot_count(id));
            continue;
        }
        if content_kind(it) != Some(SlotKind::Arcane) {
            out.push(slot_kind(id, it.kind.slug()));
            continue;
        }
        if arcane_family(it) != Some(wfd_model::ArcaneFamily::Warframe) {
            out.push(v(K::ArcaneFamily, &[id]).arg("item", key_arg(it)).done());
        }
        rank_check(it, *rank, id, out);
    }
    if let [Some((a, _)), Some((b2, _))] = fl.arcanes
        && a == b2
        && let Some(it) = items.get(a.idx())
    {
        out.push(
            v(K::DupArcane, &[SlotId::FArcane(0), SlotId::FArcane(1)])
                .arg("item", key_arg(it))
                .done(),
        );
    }
    // Archon shards (E-9.31); repeats are allowed (D3).
    for (i, sh) in fl.shards.iter().enumerate() {
        let Some(ShardPick { item, .. }) = sh else {
            continue;
        };
        let id = SlotId::Shard(i as u8);
        let Some(it) = items.get(item.idx()) else {
            continue;
        };
        if !has(id) {
            out.push(slot_count(id));
            continue;
        }
        match it.kind {
            ItemKind::Shard { color, .. } => {
                if !shard_bonus_ok(it, color) {
                    out.push(v(K::ShardBonus, &[id]).arg("item", key_arg(it)).done());
                }
            }
            _ => out.push(slot_kind(id, it.kind.slug())),
        }
    }
    if let Some(sub) = &fl.subsumed
        && let Some(it) = items.get(sub.ability.idx())
    {
        let id = SlotId::Subsumed;
        if !has(id) {
            out.push(slot_count(id));
        } else if !matches!(
            it.kind,
            ItemKind::Buff {
                subsumable: true,
                ..
            }
        ) {
            out.push(slot_kind(id, it.kind.slug()));
        }
    }
}

/// `bonus_z ∈ bonuses(colour_z)` (E-9.31): a shard item is one colour and one bonus (`wfd:shard/<colour>/<bonus>`),
/// so the bonus belongs to the colour exactly when the item's path names the colour of its kind.
fn shard_bonus_ok(it: &Item, color: ShardColor) -> bool {
    // The validator guarantees the name form (`validate::shard_name_color`); a name it cannot read fails the rule.
    crate::validate::shard_name_color(&it.unique_name) == Some(color)
}

/// E-9.18 for the weapon and, when `frame_complete`, the warframe.
fn capacity_rules(
    gd: &GameData,
    b: &Build,
    mode: CapacityMode,
    forma: FormaTypes,
    out: &mut Vec<Violation>,
) {
    if mode == CapacityMode::Ignore {
        return;
    }
    let model = CapacityModel::new(gd, b, mode, forma);
    if let (Some(p), Some(o)) = (
        capacity::weapon_problem(gd, b, forma),
        model.outcome(&weapon_mains(gd, b)),
    ) && let Some(used) = p.exceeded(&o, mode)
    {
        out.push(
            v(K::CapExceeded, &[])
                .arg("used", f64::from(used))
                .arg("capacity", f64::from(p.cap))
                .done(),
        );
    }
    if b.frame.frame_complete {
        let p = frame_problem(gd, b, forma);
        let o = p.solve(&[]);
        if let Some(used) = p.exceeded(&o, mode) {
            let slots: SmallVec<[SlotId; 2]> = SmallVec::from_slice(&[SlotId::FGen(0)]);
            out.push(
                v(K::CapExceeded, &slots)
                    .arg("used", f64::from(used))
                    .arg("capacity", f64::from(p.cap))
                    .done(),
            );
        }
    }
}

/// 09 §14 E-9.70.
fn valence_rules(cx: &WeaponCtx<'_>, b: &Build, out: &mut Vec<Violation>) {
    use wfd_model::WeaponTraits as T;
    let tr = cx.w.traits;
    match &b.variant.progenitor {
        None => {
            if tr.is_adversary() {
                out.push(
                    v(K::ValenceUnset, &[])
                        .severity(RuleSeverity::Warning)
                        .done(),
                );
            }
        }
        Some(p) => {
            if !tr.is_adversary() {
                out.push(v(K::ValenceWeapon, &[]).done());
            }
            const ELEMENTS: [DamageType; 7] = [
                DamageType::IMP,
                DamageType::HEA,
                DamageType::COL,
                DamageType::ELE,
                DamageType::TOX,
                DamageType::MAG,
                DamageType::RAD,
            ];
            if !ELEMENTS.contains(&p.element) {
                out.push(
                    v(K::ValenceElement, &[])
                        .arg("element", p.element.name())
                        .done(),
                );
            }
            if !((250..=579).contains(&p.v10) || p.v10 == 600) {
                let sev = if tr.intersects(T::KUVA | T::TENET) || !tr.contains(T::CODA) {
                    RuleSeverity::Illegal
                } else {
                    RuleSeverity::IllegalUnverified
                };
                out.push(
                    v(K::ValenceValue, &[])
                        .severity(sev)
                        .arg("v10", f64::from(p.v10))
                        .done(),
                );
            }
        }
    }
}

/// 09 §10 E-9.32: H1 (one subsumed ability), H2 (the replaced native ability is not a self-cast buff in use), H3 (the
/// host rule), H6 (Prime and Umbra variants are the base frame). Without the frame identity only H1 is checked
/// (H5 is the engine's), as 09 §10 decides.
fn helminth_rules(gd: &GameData, b: &Build, s: &Scenario, out: &mut Vec<Violation>) {
    let items = &gd.bundle().items;
    let frames = &gd.bundle().frames;
    let Some(frame) = b.frame.frame.and_then(|f| frames.get(f.idx())) else {
        return;
    };
    let base = frame
        .variant_of
        .and_then(|v| frames.get(v.idx()))
        .unwrap_or(frame);
    let native: SmallVec<[ItemId; 4]> = frame
        .abilities
        .iter()
        .chain(&base.abilities)
        .filter_map(|a| a.self_buff)
        .collect();
    let host = frame.helminth_host.or(base.helminth_host);
    let restricted = |id: ItemId| {
        items.get(id.idx()).is_some_and(|it| {
            gd.bundle()
                .rules
                .helminth
                .restricted
                .contains(&it.unique_name)
        })
    };
    let subsumable = |id: ItemId| {
        items.get(id.idx()).is_some_and(|it| {
            matches!(
                it.kind,
                ItemKind::Buff {
                    subsumable: true,
                    ..
                }
            )
        })
    };
    let self_buffs: SmallVec<[ItemId; 4]> = s
        .buffs
        .iter()
        .filter(|bi| bi.caster.is_self())
        .map(|bi| bi.item)
        .collect();
    // The abilities the Helminth slot must provide: the declared one and every self-cast subsumable buff that is not
    // one of the frame's own abilities.
    let mut needs: SmallVec<[ItemId; 2]> = SmallVec::new();
    if let Some(sub) = &b.frame.subsumed {
        needs.push(sub.ability);
    }
    for id in &self_buffs {
        if !native.contains(id) && (restricted(*id) || subsumable(*id)) && !needs.contains(id) {
            needs.push(*id);
        }
    }
    let key = |id: ItemId| items.get(id.idx()).map_or(0.0, key_arg);
    if needs.len() > 1 {
        out.push(v(K::HelminthCount, &[SlotId::Subsumed]).done());
    }
    let host_ability = host.and_then(|h| {
        frame
            .abilities
            .iter()
            .chain(&base.abilities)
            .find(|a| a.self_buff == Some(h))
    });
    // The subsumed abilities H3 already reported: H2 does not report the same replaced host buff a second time.
    let mut host_reported: SmallVec<[ItemId; 2]> = SmallVec::new();
    for sb in &needs {
        if let Some(h) = host
            && restricted(*sb)
        {
            let replaced_other = b.frame.subsumed.as_ref().is_some_and(|sub| {
                sub.ability == *sb
                    && sub
                        .replaced
                        .as_deref()
                        .is_some_and(|r| host_ability.is_some_and(|a| !names_ability(gd, a, r)))
            });
            if self_buffs.contains(&h) || replaced_other {
                host_reported.push(*sb);
                out.push(
                    v(K::HelminthHost, &[SlotId::Subsumed])
                        .arg("ability", key(*sb))
                        .arg("host", key(h))
                        .done(),
                );
            }
        }
    }
    if let Some(sub) = &b.frame.subsumed
        && let Some(r) = sub.replaced.as_deref()
        && let Some(a) = frame
            .abilities
            .iter()
            .chain(&base.abilities)
            .find(|a| names_ability(gd, a, r))
        && let Some(buff) = a.self_buff
        && self_buffs.contains(&buff)
        && !(Some(buff) == host && host_reported.contains(&sub.ability))
    {
        out.push(
            v(K::HelminthReplaced, &[SlotId::Subsumed])
                .arg("ability", r)
                .done(),
        );
    }
}

/// Whether the replaced-ability text `r` names ability `a` (its name key or its English name).
fn names_ability(gd: &GameData, a: &wfd_model::FrameAbility, r: &str) -> bool {
    a.name.as_str() == r || gd.name(&a.name).eq_ignore_ascii_case(r)
}

/// 09 E-9.41: a declared piece must be a set mod a companion or robotic weapon of `companion_kind` can equip. A
/// companion piece fits when its `Type` (`norm_type(m.Type)`, the mod's compatibility categories) is a node of
/// `cnodes(k)` ([`companion_type_ok`]); a robotic-weapon piece (PE type PRIMARY or SECONDARY, E-9.4) fits a sentinel or
/// a MOA, the companions with ranged robotic weapons (a hound's weapons are melee and cannot hold set mods); any other
/// piece, and any piece with `companion_kind = none`, never fits. The PE type is not the companion test: PE files the
/// beast-claw pieces (Hunter Synergy, Mecha Overdrive, Strain Fever) under MELEE.
fn companion_rules(gd: &GameData, b: &Build, out: &mut Vec<Violation>) {
    let items = &gd.bundle().items;
    for id in &b.companion_set_mods {
        let Some(it) = items.get(id.idx()) else {
            continue;
        };
        let k = b.companion_kind;
        let ok = it.set.is_some()
            && k != CompanionKind::None
            && (companion_type_ok(gd, it, k)
                || (matches!(k, CompanionKind::Sentinel | CompanionKind::Moa)
                    && matches!(
                        it.compat.slot_type,
                        Some(ModSlotType::Primary | ModSlotType::Secondary)
                    )));
        if !ok {
            out.push(v(K::SetCompanion, &[]).arg("item", key_arg(it)).done());
        }
    }
}

/// The companion and beast-claw nodes of companion kind `k` (09 E-9.41 `cnodes(k)`; `W:Mod/Compatibility` L203-253): a
/// Helminth Charger is entered as `kubrow`.
fn companion_nodes(k: CompanionKind) -> &'static [&'static str] {
    match k {
        CompanionKind::None => &[],
        CompanionKind::Kubrow => &[
            "Companion",
            "Beast",
            "Kubrow",
            "Helminth Charger",
            "Claws",
            "Kubrow Claws",
            "Helminth Claws",
        ],
        CompanionKind::Predasite => &[
            "Companion",
            "Beast",
            "Kubrow",
            "Predasite",
            "Claws",
            "Kubrow Claws",
            "Predasite Claws",
        ],
        CompanionKind::Kavat => &["Companion", "Beast", "Kavat", "Claws", "Kavat Claws"],
        CompanionKind::Vulpaphyla => &[
            "Companion",
            "Beast",
            "Kavat",
            "Vulpaphyla",
            "Claws",
            "Kavat Claws",
            "Vulpaphyla Claws",
        ],
        CompanionKind::Sentinel => &["Companion", "Robotic", "Sentinel"],
        CompanionKind::Moa => &["Companion", "Robotic", "MOA"],
        CompanionKind::Hound => &["Companion", "Robotic", "Hound"],
    }
}

/// 09 E-9.41, companion piece: `norm_type(m.Type) ∈ cnodes(k)`, read from the mod's compatibility categories (the
/// companion set pieces carry no companion `CompatibilityTags` in `M:Mods` or PE, so tags are not the test).
fn companion_type_ok(gd: &GameData, it: &Item, k: CompanionKind) -> bool {
    let nodes = companion_nodes(k);
    category_names(gd, it.compat.categories)
        .iter()
        .any(|c| nodes.iter().any(|n| n.eq_ignore_ascii_case(c)))
}

/// Every rule of `scope` over `b` (and `s` for the scenario-dependent ones), in canonical order.
pub(crate) fn check(
    gd: &GameData,
    b: &Build,
    s: Option<&Scenario>,
    scope: Scope,
) -> Vec<Violation> {
    let mut out = Vec::new();
    let cx = WeaponCtx::new(gd, b);
    if let Some(cx) = &cx {
        weapon_rules(cx, b, &mut out);
    }
    frame_rules(gd, b, &mut out);
    if scope == Scope::Build {
        if let Some(cx) = &cx {
            if b.item.rank > cx.w.max_rank {
                out.push(
                    v(K::CapRank, &[])
                        .arg("rank", f64::from(b.item.rank))
                        .done(),
                );
            }
            if b.genesis_installed && cx.w.incarnon.is_none() {
                out.push(v(K::IncarnonLine, &[]).done());
            }
            valence_rules(cx, b, &mut out);
        }
        let (mode, forma) = s.map_or((CapacityMode::AnyForma, FormaTypes::all()), |s| {
            (s.toggles.capacity, s.toggles.forma_types)
        });
        capacity_rules(gd, b, mode, forma, &mut out);
        if let Some(s) = s {
            helminth_rules(gd, b, s, &mut out);
        }
        companion_rules(gd, b, &mut out);
    }
    canonical(&mut out);
    out
}

/// Slot order, then rule key, then arguments (AD-19); violations without a slot last.
pub(crate) fn canonical(out: &mut [Violation]) {
    out.sort_by(|a, b| {
        (a.slots.is_empty(), &a.slots, &a.key)
            .cmp(&(b.slots.is_empty(), &b.slots, &b.key))
            .then_with(|| format!("{:?}", a.args).cmp(&format!("{:?}", b.args)))
    });
}

/// Puts `pick` into `slot` of `b` (the table of [`super::check_slot`]); `Err` names the pick's kind when the pair is not
/// in the table.
fn place(gd: &GameData, b: &mut Build, slot: SlotId, pick: &Pick) -> Result<(), &'static str> {
    let kind = match pick {
        Pick::Mod { .. } => "mod",
        Pick::Riven(_) => "riven",
        Pick::Arcane { .. } => "arcane",
        Pick::Perk { .. } => "perk",
        Pick::Shard { .. } => "shard",
        Pick::Stance { .. } => "stance",
        Pick::FrameMod { .. } => "frame_mod",
        Pick::Aura { .. } => "aura",
        Pick::KitgunParts { .. } => "kitgun_parts",
        Pick::ZawParts { .. } => "zaw_parts",
        Pick::Progenitor { .. } => "progenitor",
    };
    let m = |item: ItemId,
             rank: u8,
             params: &SmallVec<[(wfd_model::ParamKey, wfd_model::ParamValue); 1]>| {
        Slot::Mod {
            item,
            rank,
            params: params.clone(),
        }
    };
    match (slot, pick) {
        (SlotId::Gen(i), Pick::Mod { item, rank, params }) if i < 8 => {
            b.r#gen[usize::from(i)] = m(*item, *rank, params)
        }
        (SlotId::Exilus, Pick::Mod { item, rank, params }) => b.exilus = m(*item, *rank, params),
        (SlotId::Gen(i), Pick::Riven(r)) if i < 8 => {
            b.r#gen[usize::from(i)] = Slot::Riven(r.clone())
        }
        (SlotId::Arcane(i), Pick::Arcane { item, rank }) if i < 2 => {
            b.arcanes[usize::from(i)] = Some((*item, *rank))
        }
        (SlotId::FArcane(i), Pick::Arcane { item, rank }) if i < 2 => {
            b.frame.arcanes[usize::from(i)] = Some((*item, *rank))
        }
        (SlotId::Inc(t), Pick::Perk { tier, index }) if t == *tier && (2..=5).contains(&t) => {
            b.incarnon[usize::from(t) - 2] = Some(*index)
        }
        (SlotId::Stance, Pick::Stance { item, .. }) => {
            match gd.bundle().items.get(item.idx()).map(|it| &it.kind) {
                Some(ItemKind::Stance { stance }) => {
                    b.stance = Some(*stance);
                    b.stance_rank = None;
                }
                _ => return Err(kind),
            }
        }
        (SlotId::FGen(i), Pick::FrameMod { item, rank }) if i < 8 => {
            b.frame.r#gen[usize::from(i)] = m(*item, *rank, &SmallVec::new())
        }
        (SlotId::FExilus, Pick::FrameMod { item, rank }) => {
            b.frame.exilus = m(*item, *rank, &SmallVec::new())
        }
        (SlotId::Aura(i), Pick::Aura { item, rank }) if i < 2 => {
            b.frame.auras[usize::from(i)] = m(*item, *rank, &SmallVec::new())
        }
        (SlotId::Shard(i), Pick::Shard { item, tauforged }) if i < 5 => {
            b.frame.shards[usize::from(i)] = Some(ShardPick {
                item: *item,
                tauforged: *tauforged,
            })
        }
        _ => return Err(kind),
    }
    Ok(())
}

/// See [`super::check_slot`].
pub(crate) fn check_slot(gd: &GameData, b: &Build, slot: SlotId, pick: &Pick) -> Vec<Violation> {
    if let (SlotId::Shard(i), Pick::Shard { .. }) = (slot, pick)
        && i >= 5
    {
        // E-9.31: at most five shards.
        return vec![
            v(K::ShardCount, &[slot])
                .arg("count", f64::from(i) + 1.0)
                .done(),
        ];
    }
    if !slot.is_valid() {
        return vec![slot_count(slot)];
    }
    let mut nb = b.clone();
    if let Err(kind) = place(gd, &mut nb, slot, pick) {
        return vec![slot_kind(slot, kind)];
    }
    check(gd, &nb, None, Scope::Slot)
        .into_iter()
        .filter(|v| v.slots.contains(&slot))
        .collect()
}
