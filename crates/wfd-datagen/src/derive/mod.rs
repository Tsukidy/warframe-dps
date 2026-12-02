//! Derive (pipeline.md §5.3): attack keys and roles, parent links and groups, triggers, the hand tables of 06 §4.3,
//! enemy body parts and special DR, compatibility, modular parts, stance normalisation and combo-table links, heavy
//! attacks, melee triggers and specials, frames, stable keys. Owner: T18.
//!
//! [`derive_bundle`] turns the [`Joined`] catalogue, the curated tables and the ingested spec tables into a
//! [`Bundle`] (without its manifest, which emit writes) and the English name table. Record order (the dense ids):
//! weapons by bundle weapon file (pipeline.md §8.1, in the order of `wfd_data`'s loader) then uniqueName; items by item
//! file then uniqueName; sets, stances, frames by uniqueName; enemies by wiki sub-module then uniqueName; combo tables
//! as [`normalise_stances`] orders them.

pub mod co;
pub mod compression;
pub mod enemies;
pub mod frames;
mod heavy;
pub mod items;
pub mod keys;
pub mod melee;
pub mod modular;
pub mod names;
pub mod overrides;
pub mod placed;
pub mod rules;
mod stances;
pub mod weapons;

pub use heavy::heavy_def;
pub use stances::{COMBO_KEYS, combo_names, normalise_stances};

use crate::join::{Joined, JoinedItem};
use crate::spec_tables::SpecTables;
use crate::{DatagenError, Report};
use overrides::Overrides;
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::curated::CuratedTree;
use wfd_model::message::DataKey;
use wfd_model::{
    Bundle, ComboSource, ComboTable, ComboTableId, Coverage, Item, ItemId, ItemKind, Manifest,
    ModSlotType, ModularKind, ModularRef, NameKey, NameTable, SetDef, SetId, StableKey, Stance,
    StanceId, TagId, UniqueName, WeaponId, WeaponSlot,
};

/// Weapon files of the §8.1 layout in loader order (`wfd_data::json_dir::WEAPON_FILES`).
pub const WEAPON_FILES: [&str; 8] = [
    "primary",
    "secondary",
    "melee",
    "archgun",
    "archmelee",
    "exalted",
    "companion",
    "modular",
];

/// Item files of the §8.1 layout in loader order (`wfd_data::json_dir::ITEM_FILES`) and the kind slug of each.
pub const ITEM_FILES: [(&str, &str); 10] = [
    ("weapon_mod", "weapon_mod"),
    ("weapon_arcane", "weapon_arcane"),
    ("frame_mod", "frame_mod"),
    ("aura", "aura"),
    ("frame_arcane", "frame_arcane"),
    ("shard", "shard"),
    ("stance", "stance"),
    ("incarnon", "incarnon_perk"),
    ("buff", "buff"),
    ("custom", "custom_stat"),
];

/// The result of [`derive_bundle`].
#[derive(Debug, Clone)]
pub struct Derived {
    /// The bundle; `manifest` is a placeholder that emit fills.
    pub bundle: Bundle,
    /// The bundle weapon file of every weapon (index = `WeaponId`).
    pub weapon_files: Vec<&'static str>,
    /// The enemy file (wiki sub-module) of every enemy (index = `EnemyId`).
    pub enemy_files: Vec<Box<str>>,
    /// uniqueNames without a key before this build.
    pub new_keys: Vec<UniqueName>,
}

/// The previous key tables (pipeline.md §5.3): live and retired, and whether new keys are global.
#[derive(Debug, Clone, Default)]
pub struct PrevKeys {
    pub live: Vec<(StableKey, UniqueName)>,
    pub retired: Vec<(StableKey, UniqueName)>,
    pub global: bool,
}

fn name_key(u: &UniqueName) -> NameKey {
    NameKey::new(u.as_str())
}

/// Builds the bundle (pipeline.md §5.3).
#[allow(clippy::too_many_lines)]
pub fn derive_bundle(
    j: &Joined,
    stances_raw: &serde_json::Value,
    curated: &CuratedTree,
    ov: &Overrides,
    spec: &SpecTables,
    prev: &PrevKeys,
    report: &mut Report,
) -> Result<Derived, DatagenError> {
    let cr = &curated.rules;
    let cats = cr.categories.as_ref().ok_or_else(|| DatagenError::Config {
        detail: "data/curated/rules/categories.toml is missing".into(),
    })?;
    let mut names: BTreeMap<NameKey, Box<str>> = BTreeMap::new();

    // ---- weapons in scope, in file order ----
    let mut placed: Vec<(usize, WeaponSlot, &'static str)> = Vec::new();
    for (i, jw) in j.weapons.iter().enumerate() {
        if jw.wiki.ignore_entry {
            continue;
        }
        match weapons::placement(jw) {
            Some((slot, file)) => placed.push((i, slot, file)),
            None => report.unmatched.push(crate::report::Unmatched {
                source: crate::SourceKind::Wiki,
                id: format!(
                    "{} ({}, out of scope: overview §1.3)",
                    jw.unique_name,
                    jw.wiki.slot.as_deref().unwrap_or("?")
                )
                .into(),
                reason: crate::join::weapon_reason(&jw.wiki, &jw.module),
            }),
        }
    }
    placed.sort_by_key(|(i, _, f)| {
        (
            WEAPON_FILES.iter().position(|x| x == f),
            j.weapons[*i].unique_name.clone(),
        )
    });

    let placed_set: BTreeSet<usize> = placed.iter().map(|(i, _, _)| *i).collect();
    let out_of_scope: BTreeSet<String> = j
        .weapons
        .iter()
        .enumerate()
        .filter(|(i, _)| !placed_set.contains(i))
        .map(|(_, w)| w.name.to_string())
        .collect();

    // ---- items in scope (kinds need the weapon index) ----
    let mut weapon_index = items::WeaponIndex {
        by_name: BTreeMap::new(),
        by_family: BTreeMap::new(),
        slot_of: BTreeMap::new(),
        unique_of: BTreeMap::new(),
    };
    for (wid, (i, _, _)) in placed.iter().enumerate() {
        let jw = &j.weapons[*i];
        let id = WeaponId(wid as u32);
        weapon_index
            .by_name
            .entry(jw.name.to_string())
            .or_default()
            .push(id);
        if let Some(f) = &jw.wiki.family {
            weapon_index
                .by_family
                .entry(f.to_string())
                .or_default()
                .push(id);
        }
        let slot = match jw.wiki.slot.as_deref() {
            Some("Secondary") => ModSlotType::Secondary,
            Some("Melee") => ModSlotType::Melee,
            Some("Archgun" | "Archgun (Atmosphere)") => ModSlotType::ArchGun,
            Some("Archmelee") => ModSlotType::ArchMelee,
            Some("Robotic" | "Hound") => ModSlotType::Companion,
            _ => ModSlotType::Primary,
        };
        weapon_index.slot_of.insert(id, slot);
        weapon_index.unique_of.insert(id, jw.unique_name.clone());
    }
    let frame_names: BTreeMap<String, UniqueName> = j
        .frames
        .iter()
        .map(|f| (f.name.to_string(), f.unique_name.clone()))
        .collect();
    let mut set_ids: BTreeMap<String, SetId> = BTreeMap::new();
    for (i, s) in j.sets.iter().enumerate() {
        set_ids.insert(s.name.to_string(), SetId(i as u16));
        set_ids.insert(s.unique_name.to_string(), SetId(i as u16));
    }
    let set_of = |it: &JoinedItem| -> Option<SetId> {
        it.wiki_mod
            .as_ref()
            .and_then(|m| m.set.as_deref())
            .and_then(|s| set_ids.get(s).copied())
            .or_else(|| {
                it.pe_upgrade
                    .as_ref()
                    .and_then(|p| p.mod_set.as_deref())
                    .and_then(|s| set_ids.get(s).copied())
            })
    };

    // ---- the tag registry (09 §3.2): weapon, mod and X-EXALT tags ----
    let mut tag_names: BTreeSet<String> = [
        "SEMI_AUTO",
        "MODULAR_GUN",
        "POWER_WEAPON",
        "NO_AIM",
        "NO_SLIDE",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for (i, _, _) in &placed {
        tag_names.extend(weapons::weapon_tag_names(&j.weapons[*i], cats));
    }
    for it in &j.items {
        tag_names.extend(items::item_tag_names(it, cats));
    }
    let tags: BTreeMap<String, TagId> = tag_names
        .into_iter()
        .enumerate()
        .map(|(i, n)| (n, TagId(i as u16)))
        .collect();

    let item_cx_cat_bits: BTreeMap<String, u8> = cats
        .category
        .iter()
        .map(|c| (c.name.to_string(), c.bit))
        .collect();
    let item_cx = items::ItemCtx {
        cats,
        cat_bits: item_cx_cat_bits,
        tags: &tags,
        weapons: &weapon_index,
        frames: &frame_names,
        sets: &set_ids,
        textures: &j.textures,
    };
    let mut item_plan: Vec<(&JoinedItem, items::Kind, Option<ModSlotType>, &'static str)> =
        Vec::new();
    for it in &j.items {
        let in_set = set_of(it).is_some();
        match items::kind_of(it, &item_cx, in_set) {
            Some((kind, slot)) => {
                let file = match &kind {
                    items::Kind::Stance => "stance",
                    items::Kind::Item(k) => {
                        let slug = k.slug();
                        ITEM_FILES
                            .iter()
                            .find(|(_, s)| *s == slug)
                            .map(|(f, _)| *f)
                            .unwrap_or("weapon_mod")
                    }
                };
                item_plan.push((it, kind, slot, file));
            }
            None => report.unmatched.push(crate::report::Unmatched {
                source: crate::SourceKind::Wiki,
                id: format!("{} (item out of scope: overview §1.3)", it.unique_name).into(),
                reason: if crate::join::is_default_upgrade(&j.wiki, it.unique_name.as_str()) {
                    crate::report::UnmatchedReason::InnateUpgrade
                } else {
                    crate::report::UnmatchedReason::OutOfScope
                },
            }),
        }
    }
    item_plan.sort_by_key(|(it, _, _, f)| {
        (
            ITEM_FILES.iter().position(|(x, _)| x == f),
            it.unique_name.clone(),
        )
    });
    // Stance ids: stance items in uniqueName order.
    let stance_items: Vec<usize> = item_plan
        .iter()
        .enumerate()
        .filter(|(_, p)| p.1 == items::Kind::Stance)
        .map(|(i, _)| i)
        .collect();
    let mut stance_by_wiki: BTreeMap<Box<str>, StanceId> = BTreeMap::new();
    let mut stance_by_lower: BTreeMap<String, StanceId> = BTreeMap::new();
    let mut stance_types: BTreeMap<StanceId, Box<str>> = BTreeMap::new();
    for (sid, pi) in stance_items.iter().enumerate() {
        let it = item_plan[*pi].0;
        let id = StanceId(sid as u16);
        if let Some(m) = &it.wiki_mod {
            stance_by_wiki.insert(m.name.clone(), id);
            if let Some(t) = &m.kind {
                stance_types.insert(id, t.clone());
            }
        }
        stance_by_wiki.insert(it.name.clone(), id);
        stance_by_lower.insert(it.name.to_ascii_lowercase(), id);
    }

    // ---- items ----
    let mut items_out: Vec<Item> = Vec::new();
    let mut item_by_name: BTreeMap<String, ItemId> = BTreeMap::new();
    let mut item_by_un: BTreeMap<UniqueName, ItemId> = BTreeMap::new();
    let mut stance_n = 0u16;
    let family_ids = placed::family_ids(j);
    // The user parameters of a catalogue item's curated file (`[[param]]`; Chromatic Blade's `element`, T22-R3): a
    // placed item carries its own (`PlacedItem.params`).
    let curated_params: BTreeMap<&UniqueName, &Vec<wfd_model::ParamSpec>> = curated
        .items
        .iter()
        .filter(|(_, f)| !f.params.is_empty())
        .map(|(_, f)| (&f.id, &f.params))
        .collect();
    for (k, (it, kind, slot, _)) in item_plan.iter().enumerate() {
        let kind = match kind {
            items::Kind::Item(k) => placed::number_family(k.clone(), it, &family_ids),
            items::Kind::Stance => {
                stance_n += 1;
                ItemKind::Stance {
                    stance: StanceId(stance_n - 1),
                }
            }
        };
        let mut item = items::derive_item(it, kind, *slot, &item_cx, report);
        if it.placed.is_none()
            && let Some(p) = curated_params.get(&it.unique_name)
        {
            item.params = (*p).clone();
        }
        item.id = ItemId(k as u32);
        item.set = set_of(it);
        names.insert(name_key(&it.unique_name), it.name.clone());
        item_by_name.entry(it.name.to_string()).or_insert(item.id);
        item_by_un.insert(it.unique_name.clone(), item.id);
        items_out.push(item);
    }
    // Exclusions: the union of both directions (D-093, 09 E-9.9).
    let mut incompat: BTreeMap<ItemId, BTreeSet<ItemId>> = BTreeMap::new();
    for (k, (it, ..)) in item_plan.iter().enumerate() {
        let Some(m) = &it.wiki_mod else { continue };
        for other in &m.incompatible {
            if let Some(o) = item_by_name.get(&**other) {
                let a = ItemId(k as u32);
                if *o != a {
                    incompat.entry(a).or_default().insert(*o);
                    incompat.entry(*o).or_default().insert(a);
                }
            }
        }
    }
    for (a, set) in incompat {
        items_out[a.0 as usize].incompat = set.into_iter().collect();
    }

    // ---- sets ----
    let sets: Vec<SetDef> = j
        .sets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            names.insert(name_key(&s.unique_name), s.name.clone());
            let members: Vec<ItemId> = items_out
                .iter()
                .filter(|it| it.set == Some(SetId(i as u16)))
                .map(|it| it.id)
                .collect();
            // The curated set file (T18b, `join::placed`): bonus, noncounting, member scale.
            let (bonus, noncounting, member_scale) =
                placed::set_fields(s, &members, &item_by_un, report);
            SetDef {
                id: SetId(i as u16),
                unique_name: s.unique_name.clone(),
                name: name_key(&s.unique_name),
                members: members.into_iter().collect(),
                noncounting: noncounting.into_iter().collect(),
                bonus,
                member_scale,
                // The status of the set's curated file (`join::placed::place_set`); a set without one has no bonus
                // encoded (domain-model.md §15.3: `unmodelled`). T18b-R3.
                status: s.status.unwrap_or(wfd_model::EffectStatus::Unmodelled),
            }
        })
        .collect();

    // ---- stances and combo tables (07 E-7.0) ----
    let mut combo_tables: Vec<ComboTable> = normalise_stances(stances_raw, &stance_by_wiki, report);
    let mut stance_tables: BTreeMap<StanceId, ComboTableId> = BTreeMap::new();
    for t in &combo_tables {
        if let ComboSource::Stance(s) = t.source {
            stance_tables.entry(s).or_insert(t.id);
        }
    }
    let mut stances: Vec<Stance> = Vec::new();
    for (sid, pi) in stance_items.iter().enumerate() {
        let id = StanceId(sid as u16);
        let table = match stance_tables.get(&id) {
            Some(t) => *t,
            None => {
                let t = ComboTableId(combo_tables.len() as u16);
                combo_tables.push(ComboTable {
                    id: t,
                    source: ComboSource::Stance(id),
                    weapon_type: None,
                    combos: Default::default(),
                });
                report.warnings.push(
                    DataKey::Correction
                        .message()
                        .arg("what", format!("stance {}", item_plan[*pi].0.name))
                        .arg(
                            "detail",
                            "no Module:Stances/data table: an empty combo table (07 E-7.0b)",
                        ),
                );
                stance_tables.insert(id, t);
                t
            }
        };
        let class = combo_tables[table.0 as usize]
            .weapon_type
            .or_else(|| {
                stance_types.get(&id).and_then(|t| {
                    let t = cats
                        .type_alias
                        .iter()
                        .find(|(_, v)| ***v == **t)
                        .map(|(k, _)| &**k)
                        .unwrap_or(t);
                    wfd_model::MeleeClass::from_wiki(t)
                })
            })
            .unwrap_or(wfd_model::MeleeClass::ExaltedWeapon);
        stances.push(Stance {
            id,
            item: ItemId(*pi as u32),
            class,
            table,
        });
    }
    names.extend(combo_names(stances_raw));

    // ---- rules (the melee tables are needed by the weapons) ----
    let factions_file = cr.factions.as_ref().ok_or_else(|| DatagenError::Config {
        detail: "data/curated/rules/factions.toml is missing".into(),
    })?;
    let scaling_tables =
        spec.scaling_coefficients
            .as_ref()
            .ok_or_else(|| DatagenError::Config {
                detail: "spec table scaling_coefficients was not ingested".into(),
            })?;
    let (scaling, scaling_index) = rules::scaling_classes(factions_file, scaling_tables, report);
    // pipeline.md §5.1 "faction damage-type table": 05 §5.1 against the wiki DamageTypes/data, cell by cell.
    rules::check_faction_table(
        &j.wiki.damage_types,
        &spec.faction_modifiers,
        &factions_file.faction,
        report,
    );
    let rules = rules::rules(
        cr,
        spec,
        &tags,
        &stance_by_lower,
        scaling,
        &scaling_index,
        report,
    )?;
    for f in &rules.factions {
        if let Some(row) = factions_file.faction.iter().find(|r| r.slug == f.slug) {
            names.insert(f.name.clone(), row.name.clone());
        }
    }

    // ---- weapons ----
    let role_rules = cr
        .attack_roles
        .as_ref()
        .map(|f| f.rule.as_slice())
        .unwrap_or_default();
    let wcx = weapons::WeaponCtx::new(cats, &tags, role_rules, ov, report);
    let revisions: BTreeMap<&str, u32> = j.wiki.modules.iter().map(|(t, r)| (&**t, *r)).collect();
    let mut derived: Vec<weapons::DerivedWeapon> = Vec::new();
    for (wid, (i, slot, file)) in placed.iter().enumerate() {
        let jw = &j.weapons[*i];
        let rev = revisions
            .get(&*jw.module)
            .map(|r| r.to_string())
            .unwrap_or_default();
        let mut d = weapons::derive_weapon(&wcx, jw, *slot, file, &rev, report);
        d.weapon.id = WeaponId(wid as u32);
        d.weapon.image = j.textures.get(&jw.unique_name).cloned();
        derived.push(d);
    }
    // T-24 progenitor spec (09 §14; `overrides/progenitor.toml`, owner T29): every adversary weapon (09 E-9.70) and
    // every weapon with a row.
    if let Some(pf) = &ov.progenitor {
        for d in derived.iter_mut() {
            let row = pf.weapons.iter().find(|r| r.id == d.weapon.unique_name);
            if d.weapon.traits.is_adversary() || row.is_some() {
                d.weapon.progenitor = Some(
                    row.and_then(|r| r.spec.clone())
                        .unwrap_or_else(|| pf.default.clone()),
                );
            }
        }
    }
    let mcx = melee::MeleeCtx {
        tables: &combo_tables,
        rules: &rules.melee,
        stance_types: &stance_types,
        stance_tables: &stance_tables,
    };
    for (d, (i, _, _)) in derived.iter_mut().zip(&placed) {
        let jw = &j.weapons[*i];
        if matches!(jw.wiki.slot.as_deref(), Some("Melee" | "Archmelee")) {
            melee::add_melee(&mcx, jw, &mut d.weapon, &mut d.names, report);
        }
    }
    {
        let pairs: Vec<(&crate::JoinedWeapon, &wfd_model::Weapon)> = placed
            .iter()
            .zip(&derived)
            .map(|((i, _, _), d)| (&j.weapons[*i], &d.weapon))
            .collect();
        melee::check_kappa(&pairs, &rules.melee, report);
    }

    // ---- modular tables and refs ----
    let mut chamber_weapons: BTreeMap<(WeaponSlot, String), (WeaponId, UniqueName)> =
        BTreeMap::new();
    let mut strike_weapons: BTreeMap<String, UniqueName> = BTreeMap::new();
    for d in &derived {
        if d.file != "modular" {
            continue;
        }
        let w = &d.weapon;
        let en = names_of(&d.names, &w.unique_name);
        if w.slot == WeaponSlot::Melee {
            strike_weapons.insert(en.clone(), w.unique_name.clone());
        } else {
            let base = en.split(" (").next().unwrap_or(&en).to_owned();
            chamber_weapons.insert((w.slot, base), (w.id, w.unique_name.clone()));
        }
    }
    let (modular, part_names) = modular::derive_modular(
        &j.wiki.modular,
        &j.pe_part_names,
        &chamber_weapons,
        &strike_weapons,
        &j.textures,
        report,
    );
    for (k, v) in part_names {
        names.insert(k, v);
    }
    for (ci, c) in modular.chambers.iter().enumerate() {
        derived[c.weapon.0 as usize].weapon.modular = Some(ModularRef {
            kind: ModularKind::Kitgun,
            base: ci as u16,
        });
    }
    for (si, s) in modular.strikes.iter().enumerate() {
        if let Some(d) = derived
            .iter_mut()
            .find(|d| d.weapon.unique_name == s.unique_name)
        {
            d.weapon.modular = Some(ModularRef {
                kind: ModularKind::Zaw,
                base: si as u16,
            });
        }
    }

    // ---- CO (tier 2 on attacks) ----
    let mut weapon_vec: Vec<wfd_model::Weapon> = Vec::with_capacity(derived.len());
    let mut attack_names: co::AttackNames = Vec::with_capacity(derived.len());
    let mut weapon_files = Vec::with_capacity(derived.len());
    let mut english: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (k, d) in derived.into_iter().enumerate() {
        for (nk, nv) in d.names {
            names.insert(nk, nv);
        }
        let en = names
            .get(&name_key(&d.weapon.unique_name))
            .map(|s| s.to_string())
            .unwrap_or_default();
        english.entry(en).or_default().push(k);
        let mut an = d.attack_names;
        while an.len() < d.weapon.attacks.len() {
            let a = &d.weapon.attacks[an.len()];
            an.push(match a.synthesized {
                Some(wfd_model::Synthesized::LightWavesFrom { .. }) => {
                    wfd_model::LIGHT_WAVES.into()
                }
                Some(wfd_model::Synthesized::HeavyWavesFrom { .. }) => {
                    wfd_model::HEAVY_WAVES.into()
                }
                _ if a.roles.contains(wfd_model::AttackRoles::HEAVY) => "Heavy Attack".into(),
                _ => "".into(),
            });
        }
        attack_names.push(an);
        weapon_files.push(d.file);
        weapon_vec.push(d.weapon);
    }
    co::assign_co(
        &mut weapon_vec,
        &attack_names,
        &english,
        &spec.co_catalogue,
        &rules.co_default,
        &spec.co_defaults,
        &ov.co_names,
        &item_by_name,
        &out_of_scope,
        report,
    );
    // ---- Primary Compression (04 §3.1; pipeline.md §5.3) ----
    compression::assign_compression(
        &mut weapon_vec,
        &attack_names,
        &english,
        &ov.compression,
        report,
    );

    // ---- Incarnon families (T18b, `join::placed`; 09 §13) ----
    placed::place_families(
        j,
        &family_ids,
        &mut weapon_vec,
        &items_out,
        &item_by_un,
        report,
    );

    // ---- enemies ----
    let alias_of: BTreeMap<&str, &UniqueName> = ov
        .enemy_aliases
        .as_ref()
        .map(|f| {
            f.aliases
                .iter()
                .map(|a| (&*a.wiki, &a.unique_name))
                .collect()
        })
        .unwrap_or_default();
    let mut enemy_list: Vec<&crate::join::JoinedEnemy> = j.enemies.iter().collect();
    enemy_list
        .sort_by(|a, b| (&a.sub_module, &a.unique_name).cmp(&(&b.sub_module, &b.unique_name)));
    let dr_index: BTreeMap<String, u16> = rules
        .special_dr
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.to_string(), i as u16))
        .collect();
    let rows = cr
        .special_dr
        .as_ref()
        .map(|f| f.enemy.as_slice())
        .unwrap_or_default();
    let ecx = enemies::EnemyCtx {
        factions: factions_file,
        body: &rules.body_parts,
        scaling: &scaling_index,
        rows,
        dr_index: &dr_index,
        overrides: &ov.enemies,
    };
    let mut enemies_out = Vec::new();
    let mut enemy_files = Vec::new();
    let mut ids: BTreeMap<Box<str>, UniqueName> = BTreeMap::new();
    for (k, e) in enemy_list.iter().enumerate() {
        let mut rec = enemies::derive_enemy(e, &ecx, report);
        if let Some(u) = alias_of.get(&*e.id) {
            rec.unique_name = (*u).clone();
            rec.name = name_key(u);
        }
        rec.id = wfd_model::EnemyId(k as u32);
        let en = e.wiki.general.name.clone().unwrap_or_else(|| e.key.clone());
        names.insert(rec.name.clone(), en);
        ids.insert(e.id.clone(), rec.unique_name.clone());
        enemy_files.push(e.sub_module.clone());
        enemies_out.push(rec);
    }
    for id in enemies::unmatched_rows(rows, &ids) {
        report.unmatched.push(crate::report::Unmatched {
            source: crate::SourceKind::Wiki,
            id: format!("rules/special_dr.toml {id} (no module record; data gap, T03b-R3)").into(),
            reason: crate::report::UnmatchedReason::Unexplained,
        });
    }

    // ---- frames ----
    let mut frame_names_out = Vec::new();
    let frames = frames::derive_frames(
        &j.frames,
        cr.frames.as_ref(),
        &rules.helminth,
        &item_by_un,
        &j.textures,
        &mut frame_names_out,
        report,
    );
    names.extend(frame_names_out);

    // ---- stable keys ----
    let mut all: BTreeSet<UniqueName> = BTreeSet::new();
    all.extend(weapon_vec.iter().map(|w| w.unique_name.clone()));
    all.extend(items_out.iter().map(|w| w.unique_name.clone()));
    all.extend(sets.iter().map(|w| w.unique_name.clone()));
    all.extend(enemies_out.iter().map(|w| w.unique_name.clone()));
    all.extend(frames.iter().map(|w| w.unique_name.clone()));
    all.extend(
        modular
            .grips
            .iter()
            .chain(&modular.loaders)
            .chain(&modular.links)
            .map(|p| p.unique_name.clone()),
    );
    let kt = keys::assign_keys(&all, &prev.live, &prev.retired, prev.global);
    let km = kt.map();
    let key = |u: &UniqueName| km.get(u).copied().unwrap_or(StableKey(0));
    for w in &mut weapon_vec {
        w.key = key(&w.unique_name);
    }
    for i in &mut items_out {
        i.key = key(&i.unique_name);
    }
    for e in &mut enemies_out {
        e.key = key(&e.unique_name);
    }
    let mut frames = frames;
    for f in &mut frames {
        f.key = key(&f.unique_name);
    }
    let mut modular = modular;
    for p in modular
        .grips
        .iter_mut()
        .chain(modular.loaders.iter_mut())
        .chain(modular.links.iter_mut())
    {
        p.key = key(&p.unique_name);
    }
    for c in &mut modular.chambers {
        c.key = key(&c.unique_name);
    }
    for s in &mut modular.strikes {
        s.key = key(&s.unique_name);
    }

    let mut en = BTreeMap::new();
    en.insert("en".into(), names);
    let bundle = Bundle {
        manifest: Manifest {
            schema_version: wfd_model::BUNDLE_SCHEMA_VERSION,
            data_version: "".into(),
            game_baseline: "".into(),
            created_at: "".into(),
            sources: Vec::new(),
            curated_rev: "".into(),
            spec_rev: "".into(),
            licences: Vec::new(),
            coverage: Coverage::default(),
        },
        weapons: weapon_vec,
        items: items_out,
        sets,
        stances,
        modular,
        combo_tables,
        frames,
        enemies: enemies_out,
        rules,
        names: NameTable(en),
        stable_keys: kt.live,
        retired_keys: kt.retired,
    };
    Ok(Derived {
        bundle,
        weapon_files,
        enemy_files,
        new_keys: kt.new,
    })
}

fn names_of(names: &[(NameKey, Box<str>)], u: &UniqueName) -> String {
    names
        .iter()
        .find(|(k, _)| k.as_str() == u.as_str())
        .map(|(_, v)| v.to_string())
        .unwrap_or_default()
}
