//! Document resolution in both directions (domain-model.md §9.1, §9.2; AD-18): [`resolve`] turns a `CalcInput` of
//! StableKeys into the dense-id [`Resolved`] form with its spec 09 violations, and [`to_doc`] turns a resolved build
//! and scenario back into the canonical document.

use crate::GameData;
use crate::game_data::EntityRef;
use crate::legality;
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::message::{DocKey, LegalityKey, Message};
use wfd_model::{
    AttackKey, BuffInstance, BuffPick, Build, BuildDoc, CalcInput, CasterKind, ComboKey, ComboType,
    DOC_VERSION, EffectKey, EnemyInstance, EnemySetup, FrameLoadout, ItemId, ItemKind, KitgunPicks,
    ModularPartKind, ParamKey, ParamKind, ParamValue, Resolved, RuleSeverity, Scenario,
    ScenarioDoc, ShardPick, Slot, SlotContent, SlotEntry, SlotId, StableKey, Subsumed, Variant,
    VariantDoc, Violation, WarframeDoc, Weapon, WeaponItem, WeaponItemDoc, ZawPicks,
};

/// The custom stat that is an alias of T-11 (`ScenarioDoc.custom` doc; contract review M-18, N-8).
pub(crate) const ABILITY_COMBO: &str = "abilityCombo";

type Params = SmallVec<[(ParamKey, ParamValue); 1]>;

/// The issues of one resolution: rejecting ones and ones dropped with a warning, in document order.
struct Issues<'g> {
    gd: &'g GameData,
    x: &'g BTreeMap<StableKey, wfd_model::UniqueName>,
    errors: Vec<Message>,
    warnings: Vec<Message>,
}

fn key_num(k: StableKey) -> f64 {
    f64::from(k.0)
}

impl<'g> Issues<'g> {
    fn err(&mut self, m: Message) {
        self.errors.push(m);
    }

    /// Looks a document key up (AD-18: a session-local key through `x` by uniqueName). An unknown local uniqueName and
    /// a retired key are dropped with a warning where `droppable`, else rejected; an unmapped local key and an unknown
    /// global key are always rejected.
    fn lookup(&mut self, k: StableKey, what: &str, droppable: bool) -> Option<EntityRef> {
        if k.is_local() {
            let Some(un) = self.x.get(&k) else {
                self.err(Message::new(DocKey::LocalKeyUnmapped).arg("key", key_num(k)));
                return None;
            };
            if let Some(r) = self.gd.entity_ref_by_name(un.as_str()) {
                return Some(r);
            }
            let m = Message::new(DocKey::ItemUnknown)
                .arg("key", key_num(k))
                .arg("unique_name", un.as_str());
            if droppable {
                self.warnings.push(m);
            } else {
                self.err(m);
            }
            return None;
        }
        if let Some(r) = self.gd.entity_ref(k) {
            return Some(r);
        }
        if self.gd.is_retired(k) {
            let m = Message::new(DocKey::ItemRetired).arg("key", key_num(k));
            if droppable {
                self.warnings.push(m);
            } else {
                self.err(m);
            }
        } else {
            self.err(
                Message::new(DocKey::KeyUnknown)
                    .arg("what", what)
                    .arg("key", key_num(k)),
            );
        }
        None
    }

    fn wrong_kind(&mut self, k: StableKey, expected: &str) {
        self.err(
            Message::new(DocKey::KeyWrongKind)
                .arg("key", key_num(k))
                .arg("expected", expected),
        );
    }

    /// An item key (`expected` names the kind for `doc.key_wrong_kind`).
    fn item(&mut self, k: StableKey, expected: &str, droppable: bool) -> Option<ItemId> {
        match self.lookup(k, "item", droppable)? {
            EntityRef::Item(i) => Some(ItemId(i)),
            _ => {
                self.wrong_kind(k, expected);
                None
            }
        }
    }

    /// The parameter values of a pick, checked against the item's `ParamSpec`s.
    fn params(
        &mut self,
        k: StableKey,
        item: ItemId,
        map: &BTreeMap<ParamKey, ParamValue>,
    ) -> Params {
        let it = &self.gd.bundle().items[item.idx()];
        let mut out = Params::new();
        for (p, val) in map {
            let Some(spec) = it.params.iter().find(|s| s.key == *p) else {
                self.err(
                    Message::new(DocKey::ParamUnknown)
                        .arg("key", key_num(k))
                        .arg("param", p.as_str()),
                );
                continue;
            };
            let ok = match (&spec.kind, val) {
                (ParamKind::Percent { min, max }, ParamValue::Num(x))
                | (ParamKind::Number { min, max, .. }, ParamValue::Num(x)) => {
                    x.is_finite() && *x >= *min && *x <= *max
                }
                (ParamKind::Choice(cs), ParamValue::Choice(c)) => cs.iter().any(|o| o.value == *c),
                (ParamKind::Bool, ParamValue::Bool(_)) => true,
                _ => false,
            };
            if ok {
                out.push((p.clone(), val.clone()));
            } else {
                self.err(
                    Message::new(DocKey::ParamInvalid)
                        .arg("key", key_num(k))
                        .arg("param", p.as_str()),
                );
            }
        }
        out
    }
}

/// The name of a document slot content for `doc.slot_content`.
fn content_name(c: &SlotContent) -> &'static str {
    match c {
        SlotContent::Item { .. } => "item",
        SlotContent::Riven(_) => "riven",
        SlotContent::Perk { .. } => "perk",
        SlotContent::Shard { .. } => "shard",
        SlotContent::Subsumed { .. } => "subsumed",
    }
}

/// Items that can sit in a mod or arcane slot (legality judges which slot; 09 E-9.3).
fn equippable(kind: &ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::WeaponMod { .. }
            | ItemKind::FrameMod { .. }
            | ItemKind::Stance { .. }
            | ItemKind::Aura
            | ItemKind::WeaponArcane { .. }
            | ItemKind::FrameArcane
    )
}

/// The attack of `w` a document key names: the slug first (the same index preferred), then the index (ids.rs
/// `AttackKey`). Returns the weapon's own key.
fn attack_of(w: &Weapon, k: &AttackKey) -> Option<AttackKey> {
    let by_slug: Vec<&AttackKey> = w
        .attacks
        .iter()
        .map(|a| &a.key)
        .filter(|a| a.slug == k.slug)
        .collect();
    if let Some(a) = by_slug.iter().find(|a| a.idx == k.idx).or(by_slug.first()) {
        return Some((*a).clone());
    }
    w.attacks.get(usize::from(k.idx)).map(|a| a.key.clone())
}

/// Whether an effect key (`"<uniqueName>#<effect id>"`) names an effect of the bundle.
fn effect_exists(gd: &GameData, k: &EffectKey) -> bool {
    let Some((un, id)) = k.split() else {
        return false;
    };
    let has = |list: &[wfd_model::EffectDef]| list.iter().any(|e| &*e.id == id);
    if let Some(r) = gd.entity_ref_by_name(un) {
        return match gd.entity(r) {
            crate::Entity::Item(it) => has(&it.effects),
            crate::Entity::Weapon(w) => {
                has(&w.passives) || w.attacks.iter().any(|a| has(&a.passives))
            }
            crate::Entity::Frame(f) => has(&f.passives),
            _ => false,
        };
    }
    gd.bundle()
        .sets
        .iter()
        .any(|s| s.unique_name.as_str() == un && has(&s.bonus))
}

/// See [`GameData::resolve`].
pub(crate) fn resolve(
    gd: &GameData,
    input: &CalcInput,
) -> Result<(Resolved, Vec<Message>), Vec<Message>> {
    if input.v > DOC_VERSION {
        return Err(vec![
            Message::new(DocKey::VersionUnsupported)
                .arg("v", f64::from(input.v))
                .arg("max", f64::from(DOC_VERSION)),
        ]);
    }
    let mut is = Issues {
        gd,
        x: &input.x,
        errors: Vec::new(),
        warnings: Vec::new(),
    };
    let doc = &input.build;
    let b = gd.bundle();

    // The weapon.
    let weapon = match is.lookup(doc.weapon, "weapon", false) {
        Some(EntityRef::Weapon(i)) => Some(&b.weapons[i as usize]),
        Some(_) => {
            is.wrong_kind(doc.weapon, "weapon");
            None
        }
        None => None,
    };

    // Variant (T-24, T-25).
    let mut variant = Variant {
        kitgun: None,
        zaw: None,
        progenitor: doc.variant.progenitor.clone(),
    };
    let modular = weapon.and_then(|w| w.modular.as_ref()).map(|m| m.kind);
    if let Some(k) = &doc.variant.kitgun {
        if weapon.is_some() && modular != Some(wfd_model::ModularKind::Kitgun) {
            is.err(Message::new(DocKey::VariantInvalid).arg("field", "variant.kitgun"));
        }
        let grip = part(
            &mut is,
            k.grip,
            ModularPartKind::KitgunGrip,
            "variant.kitgun.grip",
        );
        let loader = part(
            &mut is,
            k.loader,
            ModularPartKind::KitgunLoader,
            "variant.kitgun.loader",
        );
        variant.kitgun = grip.zip(loader);
    }
    if let Some(z) = &doc.variant.zaw {
        if weapon.is_some() && modular != Some(wfd_model::ModularKind::Zaw) {
            is.err(Message::new(DocKey::VariantInvalid).arg("field", "variant.zaw"));
        }
        let grip = part(
            &mut is,
            z.grip,
            ModularPartKind::ZawGrip,
            "variant.zaw.grip",
        );
        let link = part(
            &mut is,
            z.link,
            ModularPartKind::ZawLink,
            "variant.zaw.link",
        );
        variant.zaw = grip.zip(link);
    }

    // Slots.
    let mut build = Build {
        weapon: weapon.map_or(wfd_model::WeaponId(0), |w| w.id),
        item: WeaponItem {
            rank: doc
                .weapon_item
                .rank
                .unwrap_or_else(|| weapon.map_or(30, |w| w.max_rank)),
            catalyst: doc.weapon_item.catalyst,
            capacity_override: doc.weapon_item.capacity_override,
            polarities: doc.weapon_item.polarities.clone(),
        },
        variant,
        r#gen: Default::default(),
        exilus: Slot::Empty,
        stance: None,
        stance_rank: None,
        combo: ComboType::Neutral,
        arcanes: [None, None],
        genesis_installed: doc
            .weapon_item
            .genesis_installed
            .unwrap_or_else(|| weapon.is_some_and(|w| w.incarnon.is_some())),
        incarnon: [None; 4],
        frame: FrameLoadout {
            frame: None,
            reactor: doc.warframe.reactor,
            polarities: doc.warframe.polarities.clone(),
            frame_complete: doc.warframe.frame_complete,
            ..FrameLoadout::default()
        },
        companion_set_mods: SmallVec::new(),
        companion_kind: doc.companion_kind,
    };
    let mut seen: BTreeSet<SlotId> = BTreeSet::new();
    let mut extra_violations: Vec<Violation> = Vec::new();
    for entry in &doc.slots {
        if !seen.insert(entry.slot) {
            if entry.slot == SlotId::Subsumed {
                // 09 E-9.32 H1: a second subsumed ability is a rule violation, not a malformed document (validation
                // never blocks evaluation, 09 §1.5); the first one is kept.
                extra_violations.push(Violation {
                    key: LegalityKey::HelminthCount.into(),
                    severity: RuleSeverity::Illegal,
                    slots: SmallVec::from_slice(&[SlotId::Subsumed]),
                    args: BTreeMap::new(),
                });
            } else {
                is.err(Message::new(DocKey::SlotDuplicate).arg("slot", entry.slot.to_string()));
            }
            continue;
        }
        resolve_slot(&mut is, weapon, entry, &mut build);
    }
    if let Some(k) = &doc.stance_combo {
        match ComboType::from_slug(k.as_str()) {
            Some(c) => build.combo = c,
            None => is.err(Message::new(DocKey::ComboUnknown).arg("combo", k.as_str())),
        }
    }
    if let Some(fk) = doc.warframe.frame {
        match is.lookup(fk, "frame", true) {
            Some(EntityRef::Frame(i)) => build.frame.frame = Some(wfd_model::FrameId(i)),
            Some(_) => is.wrong_kind(fk, "frame"),
            None => {}
        }
    }
    for k in &doc.companion_set_mods {
        if let Some(id) = is.item(*k, "mod", true) {
            build.companion_set_mods.push(id);
        }
    }

    // Scenario.
    let sd = &input.scenario;
    let enemy = match is.lookup(sd.enemy.enemy, "enemy", false) {
        Some(EntityRef::Enemy(i)) => Some(wfd_model::EnemyId(i)),
        Some(_) => {
            is.wrong_kind(sd.enemy.enemy, "enemy");
            None
        }
        None => None,
    };
    let mut toggles = sd.toggles.clone();
    if let Some(w) = weapon {
        let mut plans = Vec::new();
        let mut keys = BTreeSet::new();
        for p in &toggles.melee_plans {
            match attack_of(w, &p.attack) {
                None => is.warnings.push(
                    Message::new(DocKey::AttackUnknown)
                        .arg("field", "toggles.melee_plans")
                        .arg("attack", p.attack.slug.clone()),
                ),
                Some(a) if !keys.insert(a.clone()) => is.err(
                    Message::new(DocKey::AttackDuplicate)
                        .arg("field", "toggles.melee_plans")
                        .arg("attack", a.slug.clone()),
                ),
                Some(a) => plans.push(wfd_model::AttackPlan {
                    attack: a,
                    plan: p.plan.clone(),
                }),
            }
        }
        toggles.melee_plans = plans;
        let mut fractions = Vec::new();
        let mut keys = BTreeSet::new();
        for p in &toggles.pellet_hit {
            match attack_of(w, &p.attack) {
                None => is.warnings.push(
                    Message::new(DocKey::AttackUnknown)
                        .arg("field", "toggles.pellet_hit")
                        .arg("attack", p.attack.slug.clone()),
                ),
                Some(a) if !keys.insert(a.clone()) => is.err(
                    Message::new(DocKey::AttackDuplicate)
                        .arg("field", "toggles.pellet_hit")
                        .arg("attack", a.slug.clone()),
                ),
                Some(a) => fractions.push(wfd_model::AttackFraction {
                    attack: a,
                    fraction: p.fraction,
                }),
            }
        }
        toggles.pellet_hit = fractions;
    }
    let mut buffs: SmallVec<[BuffInstance; 4]> = SmallVec::new();
    for p in &sd.buffs {
        let Some(id) = is.item(p.buff, "buff", true) else {
            continue;
        };
        let it = &b.items[id.idx()];
        let ItemKind::Buff { default_caster, .. } = it.kind else {
            is.wrong_kind(p.buff, "buff");
            continue;
        };
        let params = is.params(p.buff, id, &p.params);
        buffs.push(BuffInstance {
            item: id,
            params,
            caster: p.caster.clone().unwrap_or_else(|| default_caster.caster()),
        });
    }
    // T24-R10: a squadmate's augment buff cast by the build itself next to the same augment in its frame (a warning).
    for (buff, m) in crate::validate::squadmate_augment_double_counts(b, &build.frame, &buffs) {
        is.warnings.push(
            Message::new(DocKey::BuffDoubleCount)
                .arg("buff", &*gd.name(&b.items[buff.idx()].name))
                .arg("item", &*gd.name(&b.items[m.idx()].name)),
        );
    }
    let mut custom: SmallVec<[(ItemId, f64); 4]> = SmallVec::new();
    for (id, x) in &sd.custom {
        if &**id == ABILITY_COMBO {
            // T-11 alias (N-8): 0 = no alias; else round half away from zero, clamped to 1..=12.
            if toggles.ability_combo.is_none() && *x != 0.0 && x.is_finite() {
                let r = x.round();
                let c = r.clamp(1.0, 12.0);
                if c != r {
                    is.warnings.push(
                        Message::new(DocKey::ValueRange)
                            .arg("field", "custom.abilityCombo")
                            .arg("min", 1.0)
                            .arg("max", 12.0),
                    );
                }
                toggles.ability_combo = Some(c as u8);
            }
            continue;
        }
        let item = b.items.iter().find(|it| {
            matches!(&it.kind, ItemKind::CustomStat { inspiration_key } if inspiration_key == id)
        });
        match item {
            Some(it) => custom.push((it.id, *x)),
            None => is.err(Message::new(DocKey::CustomUnknown).arg("id", &**id)),
        }
    }
    let mut conditions = sd.conditions.clone();
    conditions.overrides.retain(|k, _| {
        let ok = effect_exists(gd, k);
        if !ok {
            is.warnings
                .push(Message::new(DocKey::EffectUnknown).arg("effect", k.as_str()));
        }
        ok
    });

    if !is.errors.is_empty() {
        return Err(is.errors);
    }
    let (Some(_), Some(enemy)) = (weapon, enemy) else {
        unreachable!("a missing weapon or enemy is an error above")
    };
    let e = &sd.enemy;
    let scenario = Scenario {
        enemy: EnemyInstance {
            enemy,
            level: e.level,
            steel_path: e.steel_path,
            eximus: e.eximus,
            party: e.party,
            mission: e.mission,
            context_overguard: e.context_overguard,
            eximus_kind: e.eximus_kind,
            armor_hydroid: e.armor_hydroid,
            squad_cp: e.squad_cp,
            squad_shield_disruption: e.squad_shield_disruption,
            shield_strips: e.shield_strips.clone(),
            flat_strip_rate: e.flat_strip_rate,
            aura_guardian: e.aura_guardian,
            aura_prosecutor: e.aura_prosecutor.clone(),
            shield_removed_externally: e.shield_removed_externally,
            pt_shield_type: e.pt_shield_type,
        },
        toggles,
        buffs,
        custom,
        conditions,
        eval: sd.eval.clone(),
        profile: sd.profile.clone(),
    };
    let mut violations = legality::check(gd, &build, &scenario);
    if !extra_violations.is_empty() {
        violations.extend(extra_violations);
        legality::canonical(&mut violations);
    }
    Ok((
        Resolved {
            build,
            scenario,
            violations,
        },
        is.warnings,
    ))
}

/// A modular part key of the expected kind (index into its `ModularTables` list).
fn part(is: &mut Issues<'_>, k: StableKey, kind: ModularPartKind, field: &str) -> Option<u16> {
    let r = is.lookup(k, "part", true)?;
    let m = &is.gd.bundle().modular;
    let ok = match (r, kind) {
        (EntityRef::Grip(i), ModularPartKind::KitgunGrip | ModularPartKind::ZawGrip) => {
            (m.grips[usize::from(i)].kind == kind).then_some(i)
        }
        (EntityRef::Loader(i), ModularPartKind::KitgunLoader) => Some(i),
        (EntityRef::Link(i), ModularPartKind::ZawLink) => Some(i),
        _ => None,
    };
    if ok.is_none() {
        is.err(Message::new(DocKey::VariantInvalid).arg("field", field));
    }
    ok
}

fn resolve_slot(
    is: &mut Issues<'_>,
    weapon: Option<&Weapon>,
    entry: &SlotEntry,
    build: &mut Build,
) {
    let gd = is.gd;
    let items = &gd.bundle().items;
    let slot = entry.slot;
    // A `SlotId` built in code can carry an index the build's fixed arrays do not have (`gen8`, `aura2`, `inc1` …);
    // the JSON parser rejects those as `doc.slot_unknown`, and so does resolve (no panic on external input).
    if !slot.is_valid() {
        is.err(Message::new(DocKey::SlotUnknown).arg("slot", slot.to_string()));
        return;
    }
    let bad_content = |is: &mut Issues<'_>| {
        is.err(
            Message::new(DocKey::SlotContent)
                .arg("slot", slot.to_string())
                .arg("content", content_name(&entry.content)),
        );
    };
    match (&entry.content, slot) {
        (SlotContent::Riven(r), SlotId::Gen(i)) => {
            let mut ok = true;
            for t in &r.traits {
                if !gd
                    .bundle()
                    .rules
                    .riven_traits
                    .iter()
                    .any(|d| d.id == t.trait_id)
                {
                    is.err(Message::new(DocKey::RivenTraitUnknown).arg("trait_id", &*t.trait_id));
                    ok = false;
                }
            }
            if ok {
                build.r#gen[usize::from(i)] = Slot::Riven(r.clone());
            }
        }
        (SlotContent::Item { item, rank, params }, s) => {
            let mod_like = matches!(
                s,
                SlotId::Gen(_)
                    | SlotId::Exilus
                    | SlotId::FGen(_)
                    | SlotId::FExilus
                    | SlotId::Aura(_)
            );
            if !(mod_like || matches!(s, SlotId::Stance | SlotId::Arcane(_) | SlotId::FArcane(_))) {
                bad_content(is);
                return;
            }
            let expected = match s {
                SlotId::Stance => "stance",
                SlotId::Arcane(_) | SlotId::FArcane(_) => "arcane",
                _ => "mod",
            };
            let Some(id) = is.item(*item, expected, true) else {
                return;
            };
            let it = &items[id.idx()];
            if !equippable(&it.kind) {
                is.wrong_kind(*item, expected);
                return;
            }
            let r = rank.unwrap_or(it.max_rank);
            match s {
                SlotId::Stance => match it.kind {
                    ItemKind::Stance { stance } => {
                        build.stance = Some(stance);
                        build.stance_rank = *rank;
                    }
                    _ => is.wrong_kind(*item, "stance"),
                },
                SlotId::Arcane(i) => build.arcanes[usize::from(i)] = Some((id, r)),
                SlotId::FArcane(i) => build.frame.arcanes[usize::from(i)] = Some((id, r)),
                _ => {
                    let params = is.params(*item, id, params);
                    let m = Slot::Mod {
                        item: id,
                        rank: r,
                        params,
                    };
                    match s {
                        SlotId::Gen(i) => build.r#gen[usize::from(i)] = m,
                        SlotId::Exilus => build.exilus = m,
                        SlotId::FGen(i) => build.frame.r#gen[usize::from(i)] = m,
                        SlotId::FExilus => build.frame.exilus = m,
                        SlotId::Aura(i) => build.frame.auras[usize::from(i)] = m,
                        _ => unreachable!("mod-like slots only"),
                    }
                }
            }
        }
        (SlotContent::Perk { index }, SlotId::Inc(t)) => {
            if let Some(inc) = weapon.and_then(|w| w.incarnon.as_ref()) {
                let tiers = if inc.native { 5 } else { 4 };
                let listed = inc.tiers.get(usize::from(t) - 1).map_or(0, |p| p.len());
                if t <= tiers && usize::from(*index) >= listed {
                    is.err(
                        Message::new(DocKey::PerkIndex)
                            .arg("slot", slot.to_string())
                            .arg("index", f64::from(*index)),
                    );
                    return;
                }
            }
            build.incarnon[usize::from(t) - 2] = Some(*index);
        }
        (SlotContent::Shard { item, tauforged }, SlotId::Shard(i)) => {
            let Some(id) = is.item(*item, "shard", true) else {
                return;
            };
            if !matches!(items[id.idx()].kind, ItemKind::Shard { .. }) {
                is.wrong_kind(*item, "shard");
                return;
            }
            build.frame.shards[usize::from(i)] = Some(ShardPick {
                item: id,
                tauforged: *tauforged,
            });
        }
        (SlotContent::Subsumed { ability, replaced }, SlotId::Subsumed) => {
            let Some(id) = is.item(*ability, "buff", true) else {
                return;
            };
            if !matches!(items[id.idx()].kind, ItemKind::Buff { .. }) {
                is.wrong_kind(*ability, "buff");
                return;
            }
            build.frame.subsumed = Some(Subsumed {
                ability: id,
                replaced: replaced.clone(),
            });
        }
        _ => bad_content(is),
    }
}

/// See [`GameData::to_doc`].
pub(crate) fn to_doc(gd: &GameData, b: &Build, s: &Scenario) -> CalcInput {
    let bd = gd.bundle();
    let mut x: BTreeMap<StableKey, wfd_model::UniqueName> = BTreeMap::new();
    let mut note = |k: StableKey, un: &wfd_model::UniqueName| {
        if k.is_local() {
            x.insert(k, un.clone());
        }
    };
    let w = &bd.weapons[b.weapon.idx()];
    note(w.key, &w.unique_name);
    let item_key = |id: ItemId, note: &mut dyn FnMut(StableKey, &wfd_model::UniqueName)| {
        let it = &bd.items[id.idx()];
        note(it.key, &it.unique_name);
        it.key
    };
    let rank_doc = |id: ItemId, r: u8| (r != bd.items[id.idx()].max_rank).then_some(r);
    let params_doc = |p: &Params| -> BTreeMap<ParamKey, ParamValue> { p.iter().cloned().collect() };

    let mut slots = Vec::new();
    let mut push = |slot: SlotId, content: SlotContent| slots.push(SlotEntry { slot, content });
    let mods = b
        .r#gen
        .iter()
        .enumerate()
        .map(|(i, s)| (SlotId::Gen(i as u8), s))
        .chain(std::iter::once((SlotId::Exilus, &b.exilus)));
    for (id, s) in mods {
        match s {
            Slot::Empty => {}
            Slot::Mod { item, rank, params } => push(
                id,
                SlotContent::Item {
                    item: item_key(*item, &mut note),
                    rank: rank_doc(*item, *rank),
                    params: params_doc(params),
                },
            ),
            Slot::Riven(r) => push(id, SlotContent::Riven(r.clone())),
        }
    }
    if let Some(st) = b.stance.and_then(|s| bd.stances.get(s.idx())) {
        push(
            SlotId::Stance,
            SlotContent::Item {
                item: item_key(st.item, &mut note),
                rank: b.stance_rank,
                params: BTreeMap::new(),
            },
        );
    }
    for (i, a) in b.arcanes.iter().enumerate() {
        if let Some((item, rank)) = a {
            push(
                SlotId::Arcane(i as u8),
                SlotContent::Item {
                    item: item_key(*item, &mut note),
                    rank: rank_doc(*item, *rank),
                    params: BTreeMap::new(),
                },
            );
        }
    }
    for (k, c) in b.incarnon.iter().enumerate() {
        if let Some(index) = c {
            push(
                SlotId::Inc(k as u8 + 2),
                SlotContent::Perk { index: *index },
            );
        }
    }
    let fl = &b.frame;
    let fmods = fl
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
    for (id, s) in fmods {
        match s {
            Slot::Empty => {}
            Slot::Mod { item, rank, params } => push(
                id,
                SlotContent::Item {
                    item: item_key(*item, &mut note),
                    rank: rank_doc(*item, *rank),
                    params: params_doc(params),
                },
            ),
            Slot::Riven(r) => push(id, SlotContent::Riven(r.clone())),
        }
    }
    for (i, a) in fl.arcanes.iter().enumerate() {
        if let Some((item, rank)) = a {
            push(
                SlotId::FArcane(i as u8),
                SlotContent::Item {
                    item: item_key(*item, &mut note),
                    rank: rank_doc(*item, *rank),
                    params: BTreeMap::new(),
                },
            );
        }
    }
    for (i, sh) in fl.shards.iter().enumerate() {
        if let Some(sh) = sh {
            push(
                SlotId::Shard(i as u8),
                SlotContent::Shard {
                    item: item_key(sh.item, &mut note),
                    tauforged: sh.tauforged,
                },
            );
        }
    }
    if let Some(sub) = &fl.subsumed {
        push(
            SlotId::Subsumed,
            SlotContent::Subsumed {
                ability: item_key(sub.ability, &mut note),
                replaced: sub.replaced.clone(),
            },
        );
    }
    let m = &bd.modular;
    let mut part_key = |p: &wfd_model::ModularPart| {
        note(p.key, &p.unique_name);
        p.key
    };
    let variant = VariantDoc {
        kitgun: b.variant.kitgun.map(|(g, l)| KitgunPicks {
            grip: part_key(&m.grips[usize::from(g)]),
            loader: part_key(&m.loaders[usize::from(l)]),
        }),
        zaw: b.variant.zaw.map(|(g, l)| ZawPicks {
            grip: part_key(&m.grips[usize::from(g)]),
            link: part_key(&m.links[usize::from(l)]),
        }),
        progenitor: b.variant.progenitor.clone(),
    };
    let frame_key = fl.frame.map(|f| {
        let f = &bd.frames[f.idx()];
        note(f.key, &f.unique_name);
        f.key
    });
    let companion_set_mods = b
        .companion_set_mods
        .iter()
        .map(|i| item_key(*i, &mut note))
        .collect();
    let genesis_default = w.incarnon.is_some();
    let build = BuildDoc {
        weapon: w.key,
        weapon_item: WeaponItemDoc {
            rank: (b.item.rank != w.max_rank).then_some(b.item.rank),
            catalyst: b.item.catalyst,
            capacity_override: b.item.capacity_override,
            polarities: b.item.polarities.clone(),
            genesis_installed: (b.genesis_installed != genesis_default)
                .then_some(b.genesis_installed),
        },
        variant,
        slots,
        stance_combo: (b.combo != ComboType::Neutral).then(|| ComboKey::new(b.combo.slug())),
        warframe: WarframeDoc {
            frame: frame_key,
            reactor: fl.reactor,
            polarities: fl.polarities.clone(),
            frame_complete: fl.frame_complete,
        },
        companion_set_mods,
        companion_kind: b.companion_kind,
    };

    let e = &s.enemy;
    let en = &bd.enemies[e.enemy.idx()];
    note(en.key, &en.unique_name);
    let enemy = EnemySetup {
        enemy: en.key,
        level: e.level,
        steel_path: e.steel_path,
        eximus: e.eximus,
        party: e.party,
        mission: e.mission,
        context_overguard: e.context_overguard,
        eximus_kind: e.eximus_kind,
        armor_hydroid: e.armor_hydroid,
        squad_cp: e.squad_cp,
        squad_shield_disruption: e.squad_shield_disruption,
        shield_strips: e.shield_strips.clone(),
        flat_strip_rate: e.flat_strip_rate,
        aura_guardian: e.aura_guardian,
        aura_prosecutor: e.aura_prosecutor.clone(),
        shield_removed_externally: e.shield_removed_externally,
        pt_shield_type: e.pt_shield_type,
    };
    let buffs = s
        .buffs
        .iter()
        .map(|bi| {
            let it = &bd.items[bi.item.idx()];
            note(it.key, &it.unique_name);
            let default = match it.kind {
                ItemKind::Buff { default_caster, .. } => default_caster,
                _ => CasterKind::SelfCast,
            };
            BuffPick {
                buff: it.key,
                params: bi.params.iter().cloned().collect(),
                caster: (bi.caster != default.caster()).then(|| bi.caster.clone()),
            }
        })
        .collect();
    let custom = s
        .custom
        .iter()
        .filter_map(|(id, x)| match &bd.items[id.idx()].kind {
            ItemKind::CustomStat { inspiration_key } => Some((inspiration_key.clone(), *x)),
            _ => None,
        })
        .collect();
    let scenario = ScenarioDoc {
        enemy,
        toggles: s.toggles.clone(),
        buffs,
        custom,
        conditions: s.conditions.clone(),
        eval: s.eval.clone(),
        profile: s.profile.clone(),
    };
    CalcInput {
        v: DOC_VERSION,
        build,
        scenario,
        x,
    }
}
