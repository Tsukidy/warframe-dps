//! Items (pipeline.md §5.3 "Compatibility"; domain-model.md §6): the kind of every mod and arcane (09 E-9.3, E-9.3a),
//! its compatibility rule (09 E-9.4-E-9.7, the X-EXALT table of 09 §3.2), exclusions (D-093, 09 E-9.9), polarity,
//! drain, rank, rarity, set; Archon shards (09 §9); the buffs, custom stats and Incarnon perks placed from their curated
//! files (T18b, `join::placed`). Effects are the effects stage's (T19).

use super::names;
use crate::Report;
use crate::join::{JoinedItem, JoinedItemSource};
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::curated::CategoriesFile;
use wfd_model::message::DataKey;
use wfd_model::{
    ArcaneClass, CategorySet, CompatRule, ExaltedLift, Item, ItemId, ItemKind, ModSlotType,
    NameKey, Rarity, SetId, ShardColor, StableKey, TagId, Trigger, UniqueName, WeaponId,
};

/// X-EXALT of 09 §3.2 (hand-authored in the spec; `W:Exalted_Weapon` L253-276, L156, L299): mods whose
/// `POWER_WEAPON` incompatibility is lifted on every exalted weapon, with the requirement tags that still exclude
/// them (`exalt_req`).
const X_EXALT_ALL: [(&str, &[&str]); 15] = [
    ("Amalgam Serration", &[]),
    ("Argon Scope", &["NO_AIM"]),
    ("Galvanized Scope", &["NO_AIM"]),
    ("Bladed Rounds", &["NO_AIM"]),
    ("Catalyzer Link", &["NO_AIM"]),
    ("Amalgam Barrel Diffusion", &[]),
    ("Hydraulic Crosshairs", &["NO_AIM"]),
    ("Sharpened Bullets", &["NO_AIM"]),
    ("Amalgam Organ Shatter", &[]),
    ("Blood Rush", &[]),
    ("Body Count", &[]),
    ("Gladiator Rush", &[]),
    ("Maiming Strike", &["NO_SLIDE"]),
    ("Weeping Wounds", &[]),
    ("Energizing Shot", &[]),
];
/// X-EXALT `exalt_req` of mods without a `POWER_WEAPON` tag (09 §3.2: Embedded Catalyzer, Pressurized Magazine,
/// Targeting Subsystem).
const X_EXALT_REQ_ONLY: [(&str, &str); 3] = [
    ("Embedded Catalyzer", "NO_AIM"),
    ("Pressurized Magazine", "NO_AIM"),
    ("Targeting Subsystem", "NO_AIM"),
];
/// X-EXALT `lift(W)` for one weapon: Harkonar Scope on Neutralizer (09 §3.2, `W:Exalted_Weapon` L299).
const X_EXALT_ONLY: [(&str, &str); 1] = [("Harkonar Scope", "Neutralizer")];
/// 09 E-9.7: weapons exempt from Synth Charge's magazine requirement.
const MAGAZINE_EXEMPT: [&str; 1] = ["Kulstar"];

/// The PE `type` of a mod (09 E-9.3); `None` for `---` and absent.
fn pe_slot_type(t: &str) -> Option<ModSlotType> {
    Some(match t {
        "PRIMARY" => ModSlotType::Primary,
        "SECONDARY" => ModSlotType::Secondary,
        "MELEE" => ModSlotType::Melee,
        "ARCH-GUN" => ModSlotType::ArchGun,
        "ARCH-MELEE" => ModSlotType::ArchMelee,
        "WARFRAME" => ModSlotType::Warframe,
        "AURA" => ModSlotType::Aura,
        "STANCE" => ModSlotType::Stance,
        "SENTINEL" | "KAVAT" | "KUBROW" | "HELMINTH CHARGER" => ModSlotType::Companion,
        _ => return None,
    })
}

/// The slot of a chain-table slot name.
fn chain_slot(slot: &str) -> Option<ModSlotType> {
    Some(match slot {
        "Primary" => ModSlotType::Primary,
        "Secondary" => ModSlotType::Secondary,
        "Melee" => ModSlotType::Melee,
        "Archgun" | "Archgun (Atmosphere)" => ModSlotType::ArchGun,
        "Archmelee" => ModSlotType::ArchMelee,
        _ => return None,
    })
}

/// What items need of the weapons: English name or Family → weapon ids and their wiki slot.
pub struct WeaponIndex {
    pub by_name: BTreeMap<String, Vec<WeaponId>>,
    pub by_family: BTreeMap<String, Vec<WeaponId>>,
    pub slot_of: BTreeMap<WeaponId, ModSlotType>,
    pub unique_of: BTreeMap<WeaponId, UniqueName>,
}

/// The shared inputs of item derivation.
pub struct ItemCtx<'a> {
    pub cats: &'a CategoriesFile,
    pub cat_bits: BTreeMap<String, u8>,
    pub tags: &'a BTreeMap<String, TagId>,
    pub weapons: &'a WeaponIndex,
    /// Frame English name → uniqueName (ability augments).
    pub frames: &'a BTreeMap<String, UniqueName>,
    /// Set wiki name / uniqueName → set id.
    pub sets: &'a BTreeMap<String, SetId>,
    pub textures: &'a BTreeMap<UniqueName, Box<str>>,
}

/// The tag names an item references (for the tag registry).
pub fn item_tag_names(it: &JoinedItem, cats: &CategoriesFile) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(m) = &it.wiki_mod {
        for t in m.compatibility_tags.iter().chain(&m.incompatibility_tags) {
            let t = t.trim();
            if !t.is_empty() {
                out.push(
                    cats.stance_tag_rename
                        .get(t)
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| t.to_owned()),
                );
            }
        }
    }
    out
}

/// The derived kind of an item before ids exist (stances get their `StanceId` from the caller).
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Item(ItemKind),
    Stance,
}

/// 09 E-9.3, E-9.3a: the kind and slot type of an item; `None` = outside the tool's scope (Parazon, Archwing,
/// Necramech, K-Drive, Railjack, operator and amp items, companion mods outside a set).
pub fn kind_of(
    it: &JoinedItem,
    cx: &ItemCtx<'_>,
    in_set: bool,
) -> Option<(Kind, Option<ModSlotType>)> {
    match it.source {
        // Placed from their curated file (T18b, `join::placed`): the kind fields come from the file; no slot (buffs
        // and custom stats live in the scenario, perks in the weapon's Incarnon line).
        JoinedItemSource::Buff | JoinedItemSource::CustomStat | JoinedItemSource::IncarnonPerk => {
            Some((Kind::Item(it.placed.as_ref()?.kind.clone()), None))
        }
        JoinedItemSource::Shard => {
            let (c, _) = it.shard.as_ref()?;
            let color = match &**c {
                "crimson" => ShardColor::Crimson,
                "amber" => ShardColor::Amber,
                "azure" => ShardColor::Azure,
                "topaz" => ShardColor::Topaz,
                "violet" => ShardColor::Violet,
                _ => ShardColor::Emerald,
            };
            Some((
                Kind::Item(ItemKind::Shard {
                    color,
                    tauforged_factor: 1.5,
                }),
                None,
            ))
        }
        JoinedItemSource::Arcane => {
            let t = it.wiki_arcane.as_ref()?.kind.as_deref()?;
            let k = match t {
                "Warframe" => ItemKind::FrameArcane,
                "Primary" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Primary,
                },
                "Secondary" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Secondary,
                },
                "Melee" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Melee,
                },
                "Kitgun" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Kitgun,
                },
                "Zaw" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Zaw,
                },
                "Bow" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Bow,
                },
                "Shotgun" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Shotgun,
                },
                "Sniper" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Sniper,
                },
                "Pistol" => ItemKind::WeaponArcane {
                    class: ArcaneClass::Pistol,
                },
                "Archgun" | "Arch-Gun" => ItemKind::WeaponArcane {
                    class: ArcaneClass::ArchGun,
                },
                _ => return None,
            };
            Some((Kind::Item(k), None))
        }
        JoinedItemSource::Mod => {
            let m = it.wiki_mod.as_ref()?;
            let pe = it.pe_upgrade.as_ref();
            let exilus = pe.and_then(|p| p.is_utility).unwrap_or(m.is_exilus);
            // A stance mod is a melee tree (`…/MeleeTrees/…MeleeTree`); the exalted stances (Exalted Blade, Hysteria …)
            // are not in the Public Export and their wiki `Type` names the weapon (07 E-7.0b, 09 `stance_fixed`).
            let tree = it.unique_name.as_str().ends_with("MeleeTree")
                || it.unique_name.as_str().contains("/MeleeTrees/");
            let slot = if tree {
                Some(ModSlotType::Stance)
            } else {
                pe.and_then(|p| p.kind.as_deref())
                    .and_then(pe_slot_type)
                    .or_else(|| wiki_slot_type(m.kind.as_deref().unwrap_or(""), cx))
            };
            let k = match slot? {
                ModSlotType::Stance => Kind::Stance,
                ModSlotType::Warframe => Kind::Item(ItemKind::FrameMod { exilus }),
                ModSlotType::Aura => Kind::Item(ItemKind::Aura),
                ModSlotType::Companion if !in_set => return None,
                _ => Kind::Item(ItemKind::WeaponMod {
                    exilus,
                    augment_of: None,
                }),
            };
            Some((k, slot))
        }
    }
}

/// E-9.3a: the slot of a mod `Type` (the tree that holds `norm_type(Type)`, or the slot of the weapon it names).
fn wiki_slot_type(t: &str, cx: &ItemCtx<'_>) -> Option<ModSlotType> {
    match t {
        "Warframe" => return Some(ModSlotType::Warframe),
        "Aura" => return Some(ModSlotType::Aura),
        "Stance" => return Some(ModSlotType::Stance),
        "Archgun" => return Some(ModSlotType::ArchGun),
        "Archmelee" => return Some(ModSlotType::ArchMelee),
        _ => {}
    }
    let norm = cx.cats.type_alias.get(t).map(|s| &**s).unwrap_or(t);
    if let Some(r) = cx
        .cats
        .chain
        .iter()
        .find(|r| r.chain.iter().any(|c| &**c == norm))
    {
        return chain_slot(&r.slot);
    }
    let ids = cx
        .weapons
        .by_name
        .get(t)
        .or_else(|| cx.weapons.by_family.get(t))?;
    ids.first().and_then(|w| cx.weapons.slot_of.get(w).copied())
}

/// Builds the item record (id, key, set and exclusions are set by the caller).
pub fn derive_item(
    it: &JoinedItem,
    kind: ItemKind,
    slot: Option<ModSlotType>,
    cx: &ItemCtx<'_>,
    report: &mut Report,
) -> Item {
    let m = it.wiki_mod.as_ref();
    let pe = it.pe_upgrade.as_ref();
    let mut kind = kind;
    let mut compat = CompatRule {
        slot_type: slot,
        ..CompatRule::default()
    };
    if let Some(m) = m {
        let t = m.kind.as_deref().unwrap_or("");
        let norm = cx
            .cats
            .type_alias
            .get(t)
            .map(|s| s.to_string())
            .unwrap_or_else(|| t.to_owned());
        if let Some(b) = cx.cat_bits.get(&norm) {
            compat.categories = CategorySet::bit(*b);
        } else if !matches!(t, "Warframe" | "Aura" | "") {
            let ids: BTreeSet<WeaponId> = cx
                .weapons
                .by_name
                .get(t)
                .into_iter()
                .chain(cx.weapons.by_family.get(t))
                .flatten()
                .copied()
                .collect();
            compat.weapons = ids.iter().copied().collect();
            if compat.weapons.is_empty()
                && slot.is_some_and(|s| {
                    !matches!(
                        s,
                        ModSlotType::Warframe | ModSlotType::Aura | ModSlotType::Stance
                    )
                })
            {
                report.warning(
                    DataKey::CheckReferences
                        .message()
                        .arg("file", "Module:Mods/data")
                        .arg(
                            "id",
                            format!(
                                "{} Type `{t}` names no category and no weapon (09 E-9.4)",
                                it.unique_name
                            ),
                        ),
                );
            }
        }
        let tag = |t: &str| {
            let t = cx.cats.stance_tag_rename.get(t).map(|s| &**s).unwrap_or(t);
            cx.tags.get(t).copied()
        };
        compat.tags = m
            .compatibility_tags
            .iter()
            .filter_map(|t| tag(t.trim()))
            .collect();
        compat.forbid_tags = m
            .incompatibility_tags
            .iter()
            .filter_map(|t| tag(t.trim()))
            .collect();
        if m.compatibility_tags.iter().any(|t| &**t == "SEMI_AUTO") {
            compat.trigger = Some(Trigger::Semi);
        }
        let name = &*m.name;
        if let Some((_, req)) = X_EXALT_ALL.iter().find(|(n, _)| *n == name) {
            compat.exalted_lift = ExaltedLift::AllExalted;
            compat.exalt_req = req
                .iter()
                .filter_map(|t| cx.tags.get(*t).copied())
                .collect();
            if !m
                .incompatibility_tags
                .iter()
                .any(|t| &**t == "POWER_WEAPON")
            {
                report.warning(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!(
                        "X-EXALT row {name}: the mod no longer carries POWER_WEAPON (09 §3.2 check)"
                    ),
                ));
            }
        }
        if let Some((_, req)) = X_EXALT_REQ_ONLY.iter().find(|(n, _)| *n == name) {
            compat.exalt_req = cx.tags.get(*req).copied().into_iter().collect();
        }
        if let Some((_, w)) = X_EXALT_ONLY.iter().find(|(n, _)| *n == name) {
            compat.exalted_lift =
                ExaltedLift::Only(cx.weapons.by_name.get(*w).cloned().unwrap_or_default());
        }
        let re = regex::Regex::new(r"Requires Magazine (\d+)").expect("static regex");
        if let Some(c) = m.description.as_deref().and_then(|d| re.captures(d)) {
            compat.min_base_magazine = c[1].parse().ok();
            compat.magazine_exempt = MAGAZINE_EXEMPT
                .iter()
                .filter_map(|n| cx.weapons.by_name.get(*n))
                .flatten()
                .copied()
                .collect();
        }
        if let ItemKind::WeaponMod { augment_of, .. } = &mut kind
            && (m.is_weapon_augment || m.is_ability_augment)
        {
            *augment_of = if m.is_weapon_augment {
                cx.weapons
                    .by_name
                    .get(t)
                    .or_else(|| cx.weapons.by_family.get(t))
                    .and_then(|v| v.first())
                    .and_then(|w| cx.weapons.unique_of.get(w).cloned())
            } else {
                cx.frames.get(t).cloned()
            };
        }
    }
    let polarity = pe
        .and_then(|p| p.polarity.as_deref())
        .and_then(names::pe_polarity)
        .or_else(|| {
            m.and_then(|m| m.polarity.as_deref())
                .and_then(names::polarity)
        });
    let rarity = pe
        .and_then(|p| p.rarity.as_deref())
        .or_else(|| m.and_then(|m| m.rarity.as_deref()))
        .or_else(|| it.pe_arcane.as_ref().and_then(|a| a.rarity.as_deref()))
        .or_else(|| it.wiki_arcane.as_ref().and_then(|a| a.rarity.as_deref()))
        .map(names::rarity)
        .unwrap_or(Rarity::Common);
    let max_rank = pe
        .and_then(|p| p.fusion_limit)
        .or_else(|| m.and_then(|m| m.max_rank))
        .or_else(|| it.wiki_arcane.as_ref().and_then(|a| a.max_rank))
        .or_else(|| {
            it.pe_arcane
                .as_ref()
                .map(|a| a.level_stats.len().saturating_sub(1) as u32)
        })
        .or_else(|| it.placed.as_ref().map(|p| u32::from(p.max_rank)))
        .unwrap_or(0);
    let base_drain = pe
        .and_then(|p| p.base_drain)
        .or_else(|| m.and_then(|m| m.base_drain))
        .unwrap_or(0);
    let upstream_text = it.upstream_text.clone().or_else(|| {
        m.and_then(|m| m.description.clone())
            .or_else(|| it.wiki_arcane.as_ref().and_then(|a| a.description.clone()))
    });
    Item {
        id: ItemId(0),
        key: StableKey(0),
        unique_name: it.unique_name.clone(),
        name: NameKey::new(it.unique_name.as_str()),
        kind,
        compat,
        incompat: Default::default(),
        polarity,
        base_drain: base_drain.clamp(i8::MIN as i32, i8::MAX as i32) as i8,
        max_rank: max_rank.min(255) as u8,
        rarity,
        set: None,
        params: it
            .placed
            .as_ref()
            .map(|p| p.params.clone())
            .unwrap_or_default(),
        effects: it.effects.clone(),
        status: it.status,
        effect_tier: it.effect_tier,
        auto_patched: it.auto_patched,
        sources: it.sources.clone(),
        upstream_text,
        inspiration_name: it.inspiration_name.clone(),
        image: cx.textures.get(&it.unique_name).cloned(),
    }
}
