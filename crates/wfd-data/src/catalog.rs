//! Catalogue, detail and schema assembly (server-api.md §5.2-§5.6): the DTOs of `wfd_model::api::catalog` and
//! `::schema` built from the bundle. Entities are referenced by StableKey; dense ids never leave the server.
//!
//! Known-incomplete: the `effects_text`, `bonus_text` and `scope_text` lists are left empty. Rendering effects as
//! messages needs message keys that no area defines yet (frontend.md §8; the data pages are T35's); CONTRACTS.md T04-R2
//! asks the manager for the owner of those keys and the follow-up that fills these fields.

use crate::GameData;
use crate::legality;
use std::collections::BTreeMap;
use wfd_model::api::{
    AttackDetail, AttackGroupView, BatteryView, BodyPartView, BuffSchema, BurstView, Catalog,
    ChoiceView, CoView, ComboSourceKind, ComboView, CompatView, CondClass, ConditionClassSchema,
    ConditionsSchema, ControlSchema, CustomStatSchema, CustomUnit, EffectClass,
    EffectConditionView, EffectTargetView, EffectView, EnemyBase, EnemyDetail, EnemyLayer,
    EnemySummary, EximusView, FactionSummary, FalloffView, FireView, FrameAbilitySummary,
    FrameSummary, IncarnonTierView, IncarnonView, ItemDetail, ItemKindName, ItemSummary,
    LayerValues, MagazineView, MeleePlanKind, MeleePlanParam, MeleePlanSchema, MeleeView,
    ModularView, ParamView, PartSummary, PerDamageType, PerkView, PlanParamKind, ProgenitorView,
    ProvenanceView, ReloadKindName, ReloadView, RivenTraitSchema, ScenarioSchema, SetSummary,
    SetView, SlotLayoutSchema, SlotLayoutView, SpecialDrView, StacksView, StanceView, ToggleSchema,
    ViewSchema, VisibilitySchema, WeaponDetail, WeaponSummary, ZoomView,
};
use wfd_model::message::{EngineKey, Message};
use wfd_model::{
    AttackRoles, Build, Combo, ComboType, ConditionMode, DisplayValue, ElemSel, EquipmentClass,
    Item, ItemKind, ModularKind, ModularPart, ModularPartKind, ParamKind, ParamSpec, ReloadSpec,
    RivenClass, RivenColumn, RivenTraitDef, SlotId, StableKey, StatKey, Target, ToggleId, View,
    Weapon, WeaponSlot,
};

/// The JSON string of a serde enum (`View::Health` → `"health"`).
fn slug<T: serde::Serialize>(v: &T) -> Box<str> {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => s.into(),
        Ok(other) => other.to_string().into(),
        Err(_) => "".into(),
    }
}

/// The stat keys an item's effects target (search by stat, `ItemSummary.stats`).
pub(crate) fn item_stats(it: &Item) -> Vec<StatKey> {
    let mut v: Vec<StatKey> = it
        .effects
        .iter()
        .filter_map(|e| match e.target {
            Target::Stat(k) => Some(k),
            _ => None,
        })
        .collect();
    v.sort_by_key(|k| k.index());
    v.dedup();
    v
}

fn faction_slug(gd: &GameData, f: wfd_model::FactionId) -> Box<str> {
    gd.bundle()
        .rules
        .factions
        .get(f.idx())
        .map_or_else(|| "".into(), |x| x.slug.clone())
}

fn weapon_summary(gd: &GameData, w: &Weapon) -> WeaponSummary {
    WeaponSummary {
        key: w.key,
        name: gd.name(&w.name),
        slot: w.slot,
        class: w.class,
        traits: w.traits,
        image: w.image.is_some(),
        incarnon: w.incarnon.is_some(),
        modular: w.modular.as_ref().map(|m| m.kind),
        progenitor: w.progenitor.is_some(),
        mastery: w.mastery,
    }
}

fn item_summary(gd: &GameData, it: &Item) -> ItemSummary {
    ItemSummary {
        key: it.key,
        name: gd.name(&it.name),
        kind: ItemKindName::of(&it.kind),
        polarity: it.polarity,
        drain: i16::from(it.base_drain),
        max_rank: it.max_rank,
        rarity: it.rarity,
        set: it.set.map(|s| s.0),
        image: it.image.is_some(),
        status: it.status,
        stats: item_stats(it),
        exilus: match it.kind {
            ItemKind::WeaponMod { exilus, .. } | ItemKind::FrameMod { exilus } => Some(exilus),
            _ => None,
        },
        color: match it.kind {
            ItemKind::Shard { color, .. } => Some(color),
            _ => None,
        },
        subsumable: match it.kind {
            ItemKind::Buff { subsumable, .. } => Some(subsumable),
            _ => None,
        },
    }
}

fn enemy_layers(e: &wfd_model::Enemy) -> Vec<EnemyLayer> {
    let mut v = Vec::new();
    if e.overguard > 0.0 {
        v.push(EnemyLayer::OG);
    }
    if e.shield > 0.0 {
        v.push(EnemyLayer::SH);
    }
    v.push(EnemyLayer::HP);
    if e.armor > 0.0 {
        v.push(EnemyLayer::AR);
    }
    v
}

/// See [`GameData::catalog`].
pub(crate) fn catalog(gd: &GameData) -> Catalog {
    let b = gd.bundle();
    let key_of_item = |i: wfd_model::ItemId| b.items.get(i.idx()).map(|it| it.key);
    Catalog {
        data_version: b.manifest.data_version.clone(),
        weapons: b.weapons.iter().map(|w| weapon_summary(gd, w)).collect(),
        items: b.items.iter().map(|it| item_summary(gd, it)).collect(),
        enemies: b
            .enemies
            .iter()
            .map(|e| EnemySummary {
                key: e.key,
                name: gd.name(&e.name),
                faction: faction_slug(gd, e.faction),
                base_level: e.base_level,
                layers: enemy_layers(e),
            })
            .collect(),
        frames: b
            .frames
            .iter()
            .map(|f| FrameSummary {
                key: f.key,
                name: gd.name(&f.name),
                variant_of: f
                    .variant_of
                    .and_then(|v| b.frames.get(v.idx()))
                    .map(|v| v.key),
                polarities: f.polarities.to_vec(),
                aura_polarities: f.aura_polarities.to_vec(),
                exilus_polarity: f.exilus_polarity,
                aura_slots: f.aura_slots,
                abilities: f
                    .abilities
                    .iter()
                    .map(|a| FrameAbilitySummary {
                        name: gd.name(&a.name),
                        self_buff: a.self_buff.and_then(key_of_item),
                    })
                    .collect(),
                helminth_host: f.helminth_host.and_then(key_of_item),
                image: f.image.is_some(),
            })
            .collect(),
        factions: b
            .rules
            .factions
            .iter()
            .map(|f| FactionSummary {
                slug: f.slug.clone(),
                name: gd.name(&f.name),
            })
            .collect(),
        sets: b
            .sets
            .iter()
            .map(|s| SetSummary {
                id: s.id.0,
                name: gd.name(&s.name),
                members: s.members.iter().filter_map(|m| key_of_item(*m)).collect(),
            })
            .collect(),
        names: b.names.0.get("en").cloned().unwrap_or_default(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Weapon detail
// ---------------------------------------------------------------------------------------------------------------

/// The combo table of each combo type for a weapon with stance `st` (07 E-7.0b).
pub(crate) fn resolve_combos<'g>(
    gd: &'g GameData,
    w: &Weapon,
    st: Option<wfd_model::StanceId>,
) -> Vec<(&'g Combo, ComboSourceKind)> {
    let b = gd.bundle();
    let Some(md) = &w.melee else {
        return Vec::new();
    };
    let table = |id: wfd_model::ComboTableId| b.combo_tables.get(id.idx());
    let exalted = md.class == wfd_model::MeleeClass::ExaltedWeapon || md.fixed_stance.is_some();
    let stance = md
        .fixed_stance
        .or(st)
        .and_then(|s| b.stances.get(s.idx()))
        .and_then(|s| table(s.table));
    let unique = md.unique.and_then(table);
    let stanceless =
        table(md.stanceless).filter(|_| md.class != wfd_model::MeleeClass::ExaltedWeapon);
    let mut out = Vec::new();
    for k in ComboType::ALL {
        let find = |t: Option<&'g wfd_model::ComboTable>| {
            t.and_then(|t| t.combos.iter().find(|c| c.kind == k))
        };
        if let Some(c) = find(unique).filter(|c| !c.from_weapon) {
            out.push((c, ComboSourceKind::Unique));
        } else if let Some(c) = find(stance).filter(|c| !c.from_weapon) {
            out.push((c, ComboSourceKind::Stance));
        } else if let Some(c) = find(stance).filter(|_| exalted) {
            out.push((c, ComboSourceKind::Stance));
        } else if let Some(c) = find(stanceless) {
            out.push((c, ComboSourceKind::Stanceless));
        }
    }
    out
}

fn part_summary(gd: &GameData, p: &ModularPart) -> PartSummary {
    let mut display = BTreeMap::new();
    let mut put = |k: &str, x: f64| {
        if x != 0.0 {
            display.insert(k.into(), DisplayValue::Num(x));
        }
    };
    put("damage", p.damage);
    put("speed", p.speed);
    put("crit_chance", p.cc);
    put("crit_mult", p.cd);
    put("status_chance", p.sc);
    if let Some(r) = p.reload {
        put("reload", r);
    }
    if let Some(t) = &p.magazine_tier {
        display.insert("magazine_tier".into(), DisplayValue::Text(t.clone()));
    }
    PartSummary {
        key: p.key,
        name: gd.name(&p.name),
        image: p.image.is_some(),
        display,
    }
}

/// The 07 §8.1 plans that can drive some attack of the weapon.
fn plans_for(w: &Weapon, combos: &[(&Combo, ComboSourceKind)]) -> Vec<MeleePlanKind> {
    let has_role = |r: AttackRoles| w.attacks.iter().any(|a| a.roles.intersects(r));
    let has_combo = |k: ComboType| combos.iter().any(|(c, _)| c.kind == k);
    let heavy = has_role(AttackRoles::HEAVY) || has_combo(ComboType::Heavy);
    let light = has_combo(ComboType::Neutral);
    let mut v = vec![MeleePlanKind::Auto];
    if light {
        v.push(MeleePlanKind::LightLoop);
    }
    if has_role(AttackRoles::SLIDE) || has_combo(ComboType::Slide) {
        v.push(MeleePlanKind::SlideLoop);
    }
    if heavy {
        v.push(MeleePlanKind::HeavyLoop);
        if light {
            v.push(MeleePlanKind::BuildSpend);
            v.push(MeleePlanKind::Tennokai);
        }
    }
    if has_role(AttackRoles::SLAM) || has_combo(ComboType::Slam) {
        v.push(MeleePlanKind::SlamLoop);
    }
    if has_role(AttackRoles::HEAVY_SLAM) || has_combo(ComboType::HeavySlam) {
        v.push(MeleePlanKind::HeavySlamLoop);
    }
    if has_role(AttackRoles::THROWN) {
        v.push(MeleePlanKind::GlaiveCycle);
    }
    if !light {
        v.push(MeleePlanKind::CycleLoop);
    }
    v.push(MeleePlanKind::DataAttackLoop);
    v
}

/// The stance items that fit a melee weapon (09 E-9.8; a fixed stance only).
fn compatible_stances<'g>(gd: &'g GameData, w: &Weapon) -> Vec<&'g Item> {
    let b = gd.bundle();
    if let Some(fixed) = w.melee.as_ref().and_then(|m| m.fixed_stance) {
        return b
            .stances
            .get(fixed.idx())
            .and_then(|s| b.items.get(s.item.idx()))
            .into_iter()
            .collect();
    }
    let mut build = empty_build(w);
    b.items
        .iter()
        .filter(|it| matches!(it.kind, ItemKind::Stance { .. }))
        .filter(|it| {
            build.stance = None;
            legality::stance_fits(gd, &build, it).is_ok()
        })
        .collect()
}

/// A build of `w` with nothing equipped.
pub(crate) fn empty_build(w: &Weapon) -> Build {
    Build {
        weapon: w.id,
        item: wfd_model::WeaponItem {
            rank: w.max_rank,
            catalyst: true,
            capacity_override: None,
            polarities: BTreeMap::new(),
        },
        variant: Default::default(),
        r#gen: Default::default(),
        exilus: wfd_model::Slot::Empty,
        stance: None,
        stance_rank: None,
        combo: ComboType::Neutral,
        arcanes: [None, None],
        genesis_installed: w.incarnon.is_some(),
        incarnon: [None; 4],
        frame: Default::default(),
        companion_set_mods: Default::default(),
        companion_kind: Default::default(),
    }
}

/// See [`GameData::weapon_detail`].
pub(crate) fn weapon_detail(gd: &GameData, k: StableKey) -> Option<WeaponDetail> {
    let crate::Entity::Weapon(w) = gd.by_key(k)? else {
        return None;
    };
    let b = gd.bundle();
    let attacks = w
        .attacks
        .iter()
        .map(|a| AttackDetail {
            key: a.key.clone(),
            name: gd.name(&a.name),
            roles: a.roles,
            shot: a.shot,
            parent: a.parent.map(|p| p.0),
            base: PerDamageType::from_vec(&a.base),
            cc: a.cc,
            cd: a.cd,
            sc: a.sc,
            multishot: a.multishot,
            fire: FireView {
                trigger: a.fire.trigger,
                rate: a.fire.rate,
                charge_time: a.fire.charge_time,
                burst: a.fire.burst.as_ref().map(|x| BurstView {
                    count: x.count,
                    delay: x.delay,
                }),
            },
            falloff: a.falloff.as_ref().map(|f| FalloffView {
                start: f.start,
                end: f.end,
                min_factor: f.min_factor,
            }),
            radius: a.radius,
            forced: a.forced.to_vec(),
            is_heavy: a.is_heavy.unwrap_or(a.roles.contains(AttackRoles::HEAVY)),
            incarnon_charges: None,
            co: CoView {
                behaviour: a.co.behaviour,
                ratio: a.co.ratio,
                row: a.co.row,
            },
        })
        .collect();
    let incarnon = w.incarnon.as_ref().map(|inc| {
        let n = if inc.native { 5 } else { 4 };
        IncarnonView {
            tiers: (2..=n)
                .map(|t| IncarnonTierView {
                    tier: t,
                    perks: inc.tiers[usize::from(t) - 1]
                        .iter()
                        .enumerate()
                        .filter_map(|(i, id)| {
                            let it = b.items.get(id.idx())?;
                            Some(PerkView {
                                index: i as u8,
                                key: it.key,
                                name: gd.name(&it.name),
                                effects_text: Vec::new(),
                            })
                        })
                        .collect(),
                })
                .collect(),
        }
    });
    let modular = w.modular.as_ref().map(|m| {
        let parts = |list: &[ModularPart], kind: ModularPartKind| -> Vec<PartSummary> {
            list.iter()
                .filter(|p| p.kind == kind)
                .filter(|p| {
                    kind != ModularPartKind::KitgunGrip || p.slot.is_none_or(|s| s == w.slot)
                })
                .map(|p| part_summary(gd, p))
                .collect()
        };
        match m.kind {
            ModularKind::Kitgun => ModularView {
                kind: m.kind,
                grips: parts(&b.modular.grips, ModularPartKind::KitgunGrip),
                loaders: Some(parts(&b.modular.loaders, ModularPartKind::KitgunLoader)),
                links: None,
            },
            ModularKind::Zaw => ModularView {
                kind: m.kind,
                grips: parts(&b.modular.grips, ModularPartKind::ZawGrip),
                loaders: None,
                links: Some(parts(&b.modular.links, ModularPartKind::ZawLink)),
            },
        }
    });
    let stances = if w.melee.is_some() {
        compatible_stances(gd, w)
            .into_iter()
            .map(|it| {
                let st = match it.kind {
                    ItemKind::Stance { stance } => Some(stance),
                    _ => None,
                };
                StanceView {
                    key: it.key,
                    name: gd.name(&it.name),
                    combos: resolve_combos(gd, w, st)
                        .into_iter()
                        .map(|(c, source)| ComboView {
                            key: c.key.clone(),
                            kind: c.kind,
                            name: gd.name(&c.name),
                            source,
                        })
                        .collect(),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let melee = w.melee.as_ref().map(|md| MeleeView {
        class: md.class,
        plans: plans_for(w, &resolve_combos(gd, w, None)),
        heavy: w
            .attacks
            .iter()
            .position(|a| a.roles.contains(AttackRoles::HEAVY))
            .map(|i| i as u8),
        ability_combo: md.ability_combo,
    });
    let lay = legality::layout(gd, legality::equipment_class(w));
    Some(WeaponDetail {
        key: w.key,
        unique_name: w.unique_name.0.clone(),
        name: gd.name(&w.name),
        slot: w.slot,
        class: w.class,
        trigger: w.attacks.first().map_or(w.trigger, |a| a.fire.trigger),
        magazine: w.magazine.as_ref().map(|m| MagazineView {
            size: m.size,
            ammo_max: m.ammo_max,
            infinite: m.infinite,
            battery: m.battery.as_ref().map(|x| BatteryView {
                delay: x.delay,
                delay_empty: x.delay_empty,
                rate: x.rate,
            }),
        }),
        reload: match &w.reload {
            ReloadSpec::Standard { time } => ReloadView {
                kind: ReloadKindName::Standard,
                time: Some(*time),
            },
            ReloadSpec::PerShell { start_end, .. } => ReloadView {
                kind: ReloadKindName::PerShell,
                time: Some(*start_end),
            },
            ReloadSpec::Regenerate => ReloadView {
                kind: ReloadKindName::Regenerate,
                time: None,
            },
            ReloadSpec::None => ReloadView {
                kind: ReloadKindName::None,
                time: None,
            },
        },
        attacks,
        groups: w
            .groups
            .iter()
            .map(|g| AttackGroupView {
                members: g.members.iter().map(|m| m.0).collect(),
                combinable: g.combinable,
                summed: g.summed,
            })
            .collect(),
        incarnon,
        modular,
        progenitor: w.progenitor.as_ref().map(|p| ProgenitorView {
            elements: p.elements.to_vec(),
            min: p.min,
            max: p.max,
            default: p.default,
        }),
        stances,
        melee,
        zoom: w
            .zoom
            .iter()
            .map(|z| ZoomView {
                name: gd.name(&z.name),
                effects_text: Vec::new(),
            })
            .collect(),
        slot_layout: SlotLayoutView {
            slots: lay.iter().map(|s| s.id).collect(),
            arcane_slots: lay
                .iter()
                .filter(|s| matches!(s.id, SlotId::Arcane(_)))
                .count() as u8,
        },
        polarities: w.polarities.to_vec(),
        exilus_polarity: w.exilus_polarity,
        max_rank: w.max_rank,
        mastery: w.mastery,
        display: w.display.values.clone(),
        image: w.image.is_some(),
        provenance: w
            .provenance
            .sources
            .iter()
            .map(|s| ProvenanceView {
                source: s.source.clone(),
                revision: s.revision.clone(),
            })
            .collect(),
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Item detail
// ---------------------------------------------------------------------------------------------------------------

/// The API form of a parameter (also the buff parameters of the schema).
pub(crate) fn param_view(p: &ParamSpec) -> ParamView {
    let key = p.key.as_str();
    let (min, max, choices) = match &p.kind {
        ParamKind::Percent { min, max } | ParamKind::Number { min, max, .. } => {
            (Some(*min), Some(*max), None)
        }
        ParamKind::Choice(cs) => (
            None,
            None,
            Some(
                cs.iter()
                    .map(|c| ChoiceView {
                        value: c.value.clone(),
                        label: c.label.as_ref().map_or_else(
                            || format!("param.{key}.{}", c.value).into(),
                            |l| l.as_str().into(),
                        ),
                    })
                    .collect(),
            ),
        ),
        ParamKind::Bool => (None, None, None),
    };
    ParamView {
        key: key.into(),
        kind: wfd_model::ParamSpecRepr::from(p).kind,
        min,
        max,
        choices,
        default: p.default.clone(),
        label: p
            .label
            .as_ref()
            .map_or_else(|| format!("param.{key}").into(), |l| l.as_str().into()),
    }
}

fn json_str(v: &serde_json::Value) -> Box<str> {
    match v {
        serde_json::Value::String(s) => s.as_str().into(),
        serde_json::Value::Array(a) => a
            .iter()
            .map(|x| json_str(x).into_string())
            .collect::<Vec<_>>()
            .join(",")
            .into(),
        other => other.to_string().into(),
    }
}

/// The display form of one effect (domain-model.md §11), read from its readable serde form.
fn effect_view(e: &wfd_model::EffectDef) -> EffectView {
    let j = serde_json::to_value(e).unwrap_or(serde_json::Value::Null);
    let field = |k: &str| j.get(k).filter(|v| !v.is_null()).map(json_str);
    let value_max = match j.get("value") {
        Some(serde_json::Value::Number(n)) => n.as_f64(),
        Some(v) => v.get("max").and_then(|m| m.as_f64()),
        None => None,
    };
    let per = match j.get("per") {
        Some(serde_json::Value::Array(a)) => a.iter().map(json_str).collect(),
        _ => Vec::new(),
    };
    let classes: Vec<String> = match j.get("class") {
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    };
    let conditional = j.get("when").is_some() || e.stacks.is_some() || !classes.is_empty();
    let condition = conditional.then(|| EffectConditionView {
        class: if classes.iter().any(|c| c == "schedule") {
            EffectClass::Schedule
        } else if classes.iter().any(|c| c == "a") {
            EffectClass::A
        } else if classes.iter().any(|c| c == "c" || c == "u") {
            EffectClass::C
        } else {
            EffectClass::B
        },
        trigger: None,
        chance: None,
        stacks: e.stacks.as_ref().map(|s| StacksView {
            max: s.max,
            duration: s.duration,
        }),
    });
    EffectView {
        id: e.id.clone(),
        target: EffectTargetView {
            stat: field("stat"),
            element: match &e.target {
                Target::Element(ElemSel::Param(p)) => Some(format!("param:{}", p.as_str()).into()),
                _ => field("element"),
            },
            faction: field("faction"),
            mult: field("mult"),
            mechanic: field("mechanic"),
        },
        value_max,
        per,
        condition,
        scope_text: Vec::new(),
        note: e.note.clone(),
    }
}

/// The slot kinds an item fits (`CompatView.slots`; 09 E-9.3).
fn compat_slots(it: &Item) -> Vec<Box<str>> {
    let v: &[&str] = match it.kind {
        ItemKind::WeaponMod { exilus: true, .. } | ItemKind::FrameMod { exilus: true } => {
            &["general", "exilus"]
        }
        ItemKind::WeaponMod { .. } | ItemKind::FrameMod { .. } => &["general"],
        ItemKind::Stance { .. } => &["stance"],
        ItemKind::Aura => &["aura"],
        ItemKind::WeaponArcane { .. } | ItemKind::FrameArcane => &["arcane"],
        ItemKind::Shard { .. } => &["shard"],
        ItemKind::IncarnonPerk { .. } => &["incarnon_perk"],
        ItemKind::Buff {
            subsumable: true, ..
        } => &["subsumed"],
        ItemKind::Buff { .. } | ItemKind::CustomStat { .. } => &[],
    };
    v.iter().map(|s| (*s).into()).collect()
}

/// See [`GameData::item_detail`].
pub(crate) fn item_detail(gd: &GameData, k: StableKey) -> Option<ItemDetail> {
    let crate::Entity::Item(it) = gd.by_key(k)? else {
        return None;
    };
    let b = gd.bundle();
    let key_of = |i: wfd_model::ItemId| b.items.get(i.idx()).map(|x| x.key);
    Some(ItemDetail {
        key: it.key,
        unique_name: it.unique_name.0.clone(),
        name: gd.name(&it.name),
        kind: ItemKindName::of(&it.kind),
        polarity: it.polarity,
        drain: i16::from(it.base_drain),
        max_rank: it.max_rank,
        rarity: it.rarity,
        set: it.set.and_then(|s| b.sets.get(s.idx())).map(|s| SetView {
            id: s.id.0,
            name: gd.name(&s.name),
            members: s.members.iter().filter_map(|m| key_of(*m)).collect(),
            bonus_text: Vec::new(),
        }),
        params: it.params.iter().map(param_view).collect(),
        effects: it.effects.iter().map(effect_view).collect(),
        status: it.status,
        sources: it.sources.clone(),
        upstream_text: it.upstream_text.clone(),
        incompatible: it.incompat.iter().filter_map(|i| key_of(*i)).collect(),
        compat: CompatView {
            slots: compat_slots(it),
            trigger: it.compat.trigger,
            categories: legality::category_names(gd, it.compat.categories)
                .into_iter()
                .map(Into::into)
                .collect(),
        },
        image: it.image.is_some(),
    })
}

/// See [`GameData::enemy_detail`].
pub(crate) fn enemy_detail(gd: &GameData, k: StableKey) -> Option<EnemyDetail> {
    let crate::Entity::Enemy(e) = gd.by_key(k)? else {
        return None;
    };
    let b = gd.bundle();
    let faction = b.rules.factions.get(e.faction.idx());
    let mods = e
        .type_mod_override
        .or_else(|| faction.map(|f| f.type_mods))
        .unwrap_or([1.0; wfd_model::N_DT]);
    let mut caps = BTreeMap::new();
    for (i, c) in e.caps.iter().enumerate() {
        if let (Some(c), Some(st)) = (c, wfd_model::StatusType::from_index(i)) {
            caps.insert(st, u16::from(*c));
        }
    }
    let special = e
        .special_dr
        .and_then(|i| b.rules.special_dr.get(usize::from(i)));
    let defaults = &e.defaults;
    Some(EnemyDetail {
        key: e.key,
        name: gd.name(&e.name),
        faction: faction_slug(gd, e.faction),
        base_level: e.base_level,
        base: EnemyBase {
            health: e.health,
            shield: e.shield,
            armor: e.armor,
            overguard: e.overguard,
        },
        eximus: EximusView {
            health: e.eximus.health,
            shield: e.eximus.shield,
            available: !e.eximus.off,
            kinds: e.eximus.kinds.clone(),
        },
        parts: e
            .parts
            .iter()
            .map(|p| BodyPartView {
                key: p.name.clone(),
                name: gd.name(&p.name),
                mult: p.part_mult,
                weak_point: p.is_weak_point,
                head: p.is_head,
                head_crit: p.headcrit != 1.0,
            })
            .collect(),
        immune: wfd_model::StatusType::ALL
            .iter()
            .copied()
            .filter(|s| e.immune.has(*s))
            .collect(),
        caps,
        innate_dr: LayerValues {
            OG: e.innate_dr[0],
            SH: e.innate_dr[1],
            HP: e.innate_dr[2],
        },
        status_dr: e.status_dr,
        special_dr: special.map(|s| SpecialDrView {
            kind: s.id.clone(),
            note: Message::new(if s.attenuation.is_some() {
                EngineKey::EnemyAttenuation
            } else if s.adaptation.is_some() {
                EngineKey::EnemyAdaptation
            } else {
                EngineKey::EnemyFlatDr
            }),
        }),
        flags: e.flags,
        party_scaled: e.party_scaling.is_some(),
        faction_mods: PerDamageType::from_vec(&mods),
        spawn_level: e.spawn_level,
        defaults: (defaults.steel_path || defaults.eximus || defaults.mission.is_some())
            .then(|| defaults.clone()),
        overguard_context: e.overguard_context.clone(),
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Schema
// ---------------------------------------------------------------------------------------------------------------

/// The riven classes whose column a trait has a coefficient in (04 §8.3; 09 E-9.50).
fn trait_classes(t: &RivenTraitDef) -> Vec<RivenClass> {
    if !t.classes.is_empty() {
        return t.classes.to_vec();
    }
    let has = |c: RivenColumn| t.coeff.contains_key(&c);
    let mut v = Vec::new();
    for (class, col) in [
        (RivenClass::Rifle, RivenColumn::Rifle),
        (RivenClass::Shotgun, RivenColumn::Shotgun),
        (RivenClass::Pistol, RivenColumn::Pistol),
        (RivenClass::Kitgun, RivenColumn::Pistol),
        (RivenClass::Melee, RivenColumn::Melee),
        (RivenClass::Zaw, RivenColumn::Melee),
        (RivenClass::Archgun, RivenColumn::Archgun),
    ] {
        if has(col) {
            v.push(class);
        }
    }
    if [
        RivenColumn::Rifle,
        RivenColumn::Shotgun,
        RivenColumn::Pistol,
        RivenColumn::Melee,
    ]
    .iter()
    .any(|c| has(*c))
    {
        v.push(RivenClass::Companion);
    }
    v
}

fn plan_param(
    key: &str,
    kind: PlanParamKind,
    default: serde_json::Value,
    options: Option<&[&str]>,
) -> MeleePlanParam {
    MeleePlanParam {
        key: key.into(),
        kind,
        default,
        options: options.map(|o| o.iter().map(|s| (*s).into()).collect()),
    }
}

/// See [`GameData::schema`].
pub(crate) fn schema(gd: &GameData) -> ScenarioSchema {
    let b = gd.bundle();
    let toggles = b
        .rules
        .toggles
        .iter()
        .map(|t| ToggleSchema {
            id: t.id.clone(),
            field: t.field.clone(),
            group: t.group.clone(),
            label: t.label.as_str().into(),
            help: t.help.as_str().into(),
            control: ControlSchema {
                kind: t.control.kind,
                min: t.control.min,
                max: t.control.max,
                step: t.control.step,
                options: (!t.control.options.is_empty()).then(|| {
                    t.control
                        .options
                        .iter()
                        .map(|o| ChoiceView {
                            value: o.value.clone(),
                            label: o.label.as_str().into(),
                        })
                        .collect()
                }),
            },
            default: t.default.clone(),
            visible_if: t.visible_if.as_ref().map(|r| VisibilitySchema {
                weapon_slot: r.weapon_slot.clone(),
                attack_role: r.attack_role,
                traits: r.traits,
            }),
            advanced: t.advanced,
        })
        .collect();
    let buffs = b
        .items
        .iter()
        .filter_map(|it| match &it.kind {
            ItemKind::Buff {
                group,
                toggle,
                strength_scaled,
                duration_scaled,
                default_caster,
                subsumable,
                inspiration_key,
                ..
            } => Some(BuffSchema {
                key: it.key,
                id: it
                    .unique_name
                    .as_str()
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .into(),
                name: gd.name(&it.name),
                group: *group,
                toggle: toggle.clone(),
                inspiration_key: inspiration_key.clone(),
                strength_scaled: *strength_scaled,
                duration_scaled: *duration_scaled,
                default_caster: *default_caster,
                subsumable: *subsumable,
                params: it.params.iter().map(param_view).collect(),
            }),
            _ => None,
        })
        .collect();
    let null = serde_json::Value::Null;
    let melee_plans = MeleePlanKind::ALL
        .iter()
        .map(|k| {
            let id = slug(k);
            let params = match k {
                MeleePlanKind::HeavyLoop => vec![
                    plan_param(
                        "policy",
                        PlanParamKind::Select,
                        "full_regen".into(),
                        Some(&["full_regen", "back_to_back"]),
                    ),
                    plan_param("heavy_cancel", PlanParamKind::Number, null.clone(), None),
                ],
                MeleePlanKind::BuildSpend => {
                    vec![plan_param("k", PlanParamKind::Number, null.clone(), None)]
                }
                MeleePlanKind::SlamLoop | MeleePlanKind::HeavySlamLoop => {
                    vec![plan_param(
                        "t_slam",
                        PlanParamKind::Number,
                        1.0.into(),
                        None,
                    )]
                }
                MeleePlanKind::GlaiveCycle => vec![plan_param(
                    "throw",
                    PlanParamKind::Select,
                    "charged".into(),
                    Some(&["charged", "quick"]),
                )],
                MeleePlanKind::DataAttackLoop => vec![plan_param(
                    "t_cyc",
                    PlanParamKind::Number,
                    null.clone(),
                    None,
                )],
                _ => Vec::new(),
            };
            MeleePlanSchema {
                id: *k,
                label: format!("plan.{id}.label").into(),
                help: format!("plan.{id}.help").into(),
                params,
            }
        })
        .collect();
    let custom_stats = b
        .items
        .iter()
        .filter_map(|it| match &it.kind {
            ItemKind::CustomStat { inspiration_key } => {
                let p = it.params.first();
                let (unit, min, max) = match p.map(|p| &p.kind) {
                    Some(ParamKind::Percent { min, max }) => (CustomUnit::Percent, *min, *max),
                    Some(ParamKind::Number { min, max, .. }) => (CustomUnit::Number, *min, *max),
                    _ => (CustomUnit::Number, 0.0, 0.0),
                };
                Some(CustomStatSchema {
                    id: inspiration_key.clone(),
                    key: it.key,
                    label: format!("custom.{inspiration_key}").into(),
                    unit,
                    min,
                    max,
                    inspiration_key: inspiration_key.clone(),
                    toggle: (&**inspiration_key == crate::resolve::ABILITY_COMBO)
                        .then(|| ToggleId::new("T-11")),
                })
            }
            _ => None,
        })
        .collect();
    let riven_traits = b
        .rules
        .riven_traits
        .iter()
        .map(|t| RivenTraitSchema {
            id: t.id.clone(),
            label: t.label.as_ref().map_or_else(
                || format!("riven.trait.{}", t.id).into(),
                |l| l.as_str().into(),
            ),
            unit: t.input,
            classes: trait_classes(t),
            element: match t.template.as_ref().map(|e| &e.target) {
                Some(Target::Element(ElemSel::Type(d))) => Some(*d),
                _ => None,
            },
            range: None,
        })
        .collect();
    let mut slot_layouts = BTreeMap::new();
    for (slot, class) in [
        (WeaponSlot::Primary, EquipmentClass::Primary),
        (WeaponSlot::Secondary, EquipmentClass::Secondary),
        (WeaponSlot::Melee, EquipmentClass::Melee),
        (WeaponSlot::ArchGun, EquipmentClass::Archgun),
        (WeaponSlot::ArchMelee, EquipmentClass::Archmelee),
        (WeaponSlot::Exalted, EquipmentClass::ExaltedMelee),
        (WeaponSlot::Companion, EquipmentClass::Robotic),
    ] {
        let mut slots: Vec<SlotId> = legality::layout(gd, class).iter().map(|s| s.id).collect();
        slots.extend(
            legality::layout(gd, EquipmentClass::Warframe)
                .iter()
                .map(|s| s.id),
        );
        slot_layouts.insert(slot, SlotLayoutSchema { slots });
    }
    let views = View::ALL
        .iter()
        .map(|v| {
            let s = slug(v);
            ViewSchema {
                view: *v,
                label: format!("view.{s}.label").into(),
                help: format!("view.{s}.help").into(),
            }
        })
        .collect();
    let classes = [CondClass::A, CondClass::B, CondClass::C, CondClass::U]
        .into_iter()
        .map(|c| {
            let s = slug(&c);
            ConditionClassSchema {
                id: c,
                label: format!("condclass.{s}.label").into(),
                help: format!("condclass.{s}.help").into(),
            }
        })
        .collect();
    ScenarioSchema {
        toggles,
        buffs,
        melee_plans,
        custom_stats,
        riven_traits,
        slot_layouts,
        views,
        conditions: ConditionsSchema {
            modes: vec![
                ConditionMode::AllMax,
                ConditionMode::None,
                ConditionMode::Simulated,
            ],
            classes,
        },
    }
}
