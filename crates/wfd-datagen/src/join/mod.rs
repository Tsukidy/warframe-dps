//! Join (pipeline.md §5.1): the wire records of the three sources → one catalogue keyed by uniqueName. Owner: T18.
//!
//! Everything is joined on `uniqueName` (`DS:pe` §1.8): a wiki record's `InternalName` is the Public Export
//! `uniqueName`, and WFCD carries the same `uniqueName`; names are never join keys (the one exception is a warframe
//! whose wiki record lacks an `InternalName`, joined by name and reported, pipeline.md §5.3 "Frames"). The precedence
//! table [`PRECEDENCE`] is printed into `REPORT.md`. Records of one source without a partner in another are listed in
//! the report with a reason class ([`crate::report::UnmatchedReason`]); the match counts of testing.md §4 are
//! [`JoinStats`].
//!
//! The join keeps the wire records it joined ([`JoinedWeapon`], [`JoinedItem`], [`JoinedEnemy`], [`JoinedFrame`],
//! [`JoinedSet`]); derive (`crate::derive`) turns them into bundle records. A uniqueName that several wiki weapon
//! records share (the archgun "(Atmosphere)" variants, the kitgun chambers' primary and secondary records) is kept by
//! the one record whose name has no parenthesised suffix; the others, and a weapon without an `InternalName`, get the
//! synthetic `wfd:weapon/<slug of the wiki name>` (domain-model.md §2: things DE does not export use our namespace).

pub mod base;
pub mod placed;

use crate::derive::names::slugify;
use crate::pe::{PeArcane, PeUpgrade, PeWarframe, PeWeapon};
use crate::report::{Unmatched, UnmatchedReason};
use crate::wfcd::WfcdItem;
use crate::wiki::{WikiArcane, WikiEnemy, WikiMod, WikiModSet, WikiWarframe, WikiWeapon};
use crate::{DatagenError, PeRecords, Report, SourceKind, WfcdRecords, WikiRecords};
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::message::DataKey;
use wfd_model::{EffectDef, EffectStatus, EffectTier, UniqueName};

/// One row of the precedence table of pipeline.md §5.1: field group, first source, fallback, conflict handling.
pub type PrecedenceRow = (&'static str, &'static str, &'static str, &'static str);

/// The precedence table of pipeline.md §5.1 (printed into `REPORT.md`).
pub const PRECEDENCE: [PrecedenceRow; 13] = [
    (
        "identity, slot, trigger, mastery, polarities, drain, max rank, rarity, mod sets",
        "PE",
        "wiki",
        "report only",
    ),
    (
        "top-level weapon crit, status, fire rate, magazine, reload",
        "wiki (per attack)",
        "PE",
        "relative difference > 1e-4 reported; allow-list in data/validation/base.toml",
    ),
    (
        "attacks, forced procs, falloff, charge, burst, spool, Incarnon form attacks",
        "wiki",
        "—",
        "—",
    ),
    (
        "names",
        "wiki Name (spelling of the spec)",
        "WFCD",
        "a WFCD name that differs other than in letter case is reported (Decision, CONTRACTS.md T18)",
    ),
    ("descriptions, images, locales", "WFCD", "wiki", "—"),
    (
        "enemies (all fields)",
        "wiki",
        "—",
        "WFCD enemies never used (DS:wfcd §6)",
    ),
    (
        "warframes (identity, polarities, aura and exilus polarity, abilities)",
        "PE ExportWarframes (uniqueName, polarities)",
        "wiki Warframes/data",
        "polarity differences reported; aura slot count and Helminth host from curated rules",
    ),
    (
        "image path",
        "PE ExportManifest textureLocation",
        "WFCD imageName (name only)",
        "—",
    ),
    (
        "faction damage-type table",
        "spec 05 §5.1 (ingested)",
        "wiki DamageTypes/data",
        "a difference is an error unless listed in rules/factions.toml with a citation",
    ),
    (
        "mod compatibility, incompatible lists",
        "wiki Type + Mods/itemCompatibility/data + Incompatible",
        "PE compatName",
        "union of both directions (D-093)",
    ),
    ("riven trait base values", "PE upgradeEntries", "—", "—"),
    (
        "effects",
        "curated > tier 2 > tier 1",
        "—",
        "a curated entry replaces automatic effects of that item entirely",
    ),
    (
        "stances (combo tables)",
        "wiki Stances/data (evaluated in Lua)",
        "—",
        "07 E-7.0 corrections reported",
    ),
];

/// The joined catalogue, keyed by uniqueName (names are never join keys, `DS:pe` §1.8): weapons with their attacks,
/// items, enemies, frames, mod sets, and the wiki tables the join does not split. Derive, effects and validation work
/// on it; emit turns it into the bundle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Joined {
    /// Every wiki weapon that is not ignored, with its Public Export and WFCD partners, sorted by uniqueName.
    pub weapons: Vec<JoinedWeapon>,
    /// Mods (stances and auras included), arcanes and Archon shards, and the buffs, custom stats and Incarnon perks
    /// placed from their curated files ([`placed`], T18b), sorted by uniqueName.
    pub items: Vec<JoinedItem>,
    /// Mod sets (`Mods/data.Sets`, kept with `ignore_entry = true`, T05-R4) with their PE partners.
    pub sets: Vec<JoinedSet>,
    /// Incarnon families placed from `data/curated/incarnon/**` ([`placed::place_noncatalogue`], T18b), sorted by
    /// family slug; their perks are items of source [`JoinedItemSource::IncarnonPerk`].
    pub incarnon: Vec<JoinedIncarnon>,
    /// Enemies (wiki only), sorted by uniqueName.
    pub enemies: Vec<JoinedEnemy>,
    /// Warframes (`Warframes/data` × `ExportWarframes`), sorted by uniqueName.
    pub frames: Vec<JoinedFrame>,
    /// The wiki records (stances, modular parts, compatibility, damage types, default upgrades …).
    pub wiki: WikiRecords,
    /// PE `textureLocation` by uniqueName (pipeline.md §3.2 "Images").
    pub textures: BTreeMap<UniqueName, Box<str>>,
    /// PE abilities (`ExportAbilities`), for frame abilities.
    pub pe_abilities: Vec<crate::pe::PeAbility>,
    /// Modular-part uniqueNames of the Public Export by English name (`crate::derive::modular::pe_part_names`).
    pub pe_part_names: BTreeMap<String, Vec<UniqueName>>,
    /// Match counts (testing.md §4 join thresholds).
    pub stats: JoinStats,
    /// Conflicts and unmatched records found by the join (the build driver merges them into the run's report).
    pub report: Report,
}

/// One weapon of the [`Joined`] catalogue: identity (PE), attacks and melee fields (wiki), names (WFCD).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinedWeapon {
    /// PE uniqueName (or the synthetic `wfd:weapon/<slug>`, module doc).
    pub unique_name: UniqueName,
    /// English name (the wiki `Name`; a different WFCD name is a reported conflict).
    pub name: Box<str>,
    /// The wiki module (`Module:Weapons/data/primary`).
    pub module: Box<str>,
    /// The wiki key of the record.
    pub key: Box<str>,
    /// The wiki record.
    pub wiki: WikiWeapon,
    /// The Public Export record (`None` when unmatched).
    pub pe: Option<PeWeapon>,
    /// The WFCD record (`None` when unmatched).
    pub wfcd: Option<WfcdItem>,
}

/// What an item of the catalogue comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JoinedItemSource {
    /// `Mods/data.Mods` (stances and auras included).
    Mod,
    /// `Arcane/data.Arcanes`.
    Arcane,
    /// An Archon shard bonus (09 §9; synthetic `wfd:shard/<colour>/<bonus>`, domain-model.md §2).
    Shard,
    /// A buff (`data/curated/buff/<group>/<slug>.toml`, `wfd:buff/…`): no upstream record, placed from its curated file
    /// ([`placed`], T18b; domain-model.md §6 `ItemKind::Buff`).
    Buff,
    /// A custom stat of spec 00 §6.3 (`data/curated/custom/<slug>.toml`, `wfd:custom/…`; placed, T18b).
    CustomStat,
    /// An Incarnon evolution perk of a curated family file (`data/curated/incarnon/<slot>/<family>.toml`,
    /// `wfd:perk/<family>/<slug>`; placed, T18b; 09 §13).
    IncarnonPerk,
}

/// The record of an item placed from its curated file (sources `Buff`, `CustomStat`, `IncarnonPerk`; T18b): what
/// derive needs besides the effect fields, which the merge fills as for every other item.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedItem {
    /// The curated file (relative to `data/curated/`).
    pub file: Box<str>,
    /// The item kind with its kind fields. For a perk, `ItemKind::IncarnonPerk.family` is a placeholder that derive
    /// replaces with the `FamilyId` of [`PlacedItem::family`].
    pub kind: wfd_model::ItemKind,
    /// The Incarnon family slug of a perk.
    pub family: Option<Box<str>>,
    /// The maximum rank (`max_rank` of the file, 0 when absent).
    pub max_rank: u8,
    /// User parameters (`[[param]]`).
    pub params: Vec<wfd_model::ParamSpec>,
}

/// An Incarnon family file placed in the catalogue (09 §13, domain-model.md §16.10; T18b).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinedIncarnon {
    /// The curated file (relative to `data/curated/`).
    pub file: Box<str>,
    /// The family slug (`"furis"`).
    pub family: Box<str>,
    /// Variant column → weapon uniqueName.
    pub variants: BTreeMap<Box<str>, UniqueName>,
    /// Native Incarnon weapon (5 evolutions) instead of a Genesis (4), 09 E-9.60.
    pub native: bool,
    /// Citation keys of the family file.
    pub sources: Vec<Box<str>>,
    /// The perks: (uniqueName, tier 1..=5, index), in file order.
    pub perks: Vec<(UniqueName, u8, u8)>,
}

/// One item of the catalogue with its upstream records and the effect fields the effects stage (T19) fills.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinedItem {
    pub unique_name: UniqueName,
    /// English name: WFCD, else wiki.
    pub name: Box<str>,
    pub source: JoinedItemSource,
    pub wiki_mod: Option<WikiMod>,
    pub wiki_arcane: Option<WikiArcane>,
    pub pe_upgrade: Option<PeUpgrade>,
    pub pe_arcane: Option<PeArcane>,
    pub wfcd: Option<WfcdItem>,
    /// Shards: colour slug and bonus slug.
    pub shard: Option<(Box<str>, Box<str>)>,
    /// Effects (T19: tiers 1-3, pipeline.md §6.2); empty until then.
    pub effects: Vec<EffectDef>,
    /// Effect status (`unmodelled` until T19 attaches effects).
    pub status: EffectStatus,
    /// The tier that produced the effects.
    pub effect_tier: Option<EffectTier>,
    /// Number-only drift was auto-patched (pipeline.md §7).
    pub auto_patched: bool,
    /// Citation keys of the effects.
    pub sources: Vec<Box<str>>,
    /// The max-rank text the effects were checked against.
    pub upstream_text: Option<Box<str>>,
    /// The inspiration's name of the item (curated headers; link import only).
    pub inspiration_name: Option<Box<str>>,
    /// The curated record of a placed item (sources `Buff`, `CustomStat`, `IncarnonPerk`; T18b); `None` for catalogue
    /// items.
    pub placed: Option<PlacedItem>,
}

impl JoinedItem {
    fn new(unique_name: UniqueName, name: Box<str>, source: JoinedItemSource) -> JoinedItem {
        JoinedItem {
            unique_name,
            name,
            source,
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
}

/// A mod set: `Mods/data.Sets` × `ExportModSet`, with the bonus of its curated `set/<slug>.toml` file (T18b).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinedSet {
    pub unique_name: UniqueName,
    pub name: Box<str>,
    pub wiki: Option<WikiModSet>,
    pub pe: Option<crate::pe::PeModSet>,
    /// The curated set file (relative to `data/curated/`), when one exists.
    pub curated: Option<Box<str>>,
    /// The bonus effects (`per = set_piece`; ids assigned, item-level scope applied; empty unless the curated status
    /// is in the optimizer pool, I-6).
    pub bonus: Vec<EffectDef>,
    /// The effect status of the curated file after the merge (stale detection, R-2 cap); `None` without a file.
    pub status: Option<EffectStatus>,
    /// Members that never count (`set_noncounting`, 09 E-9.40: Mecha Empowered), by uniqueName.
    pub noncounting: Vec<UniqueName>,
    /// Sacrificial-style member scale (index = pieces − 1).
    pub member_scale: Option<Vec<f64>>,
    /// Citation keys of the curated file.
    pub sources: Vec<Box<str>>,
}

/// An enemy record (wiki `Module:Enemies/data/<sub-module>`), with its synthetic uniqueName
/// `wfd:enemy/<sub-module>/<slug of the wiki key>` (domain-model.md §2) and its 05 §4.1 id `<sub-module>:<key>`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinedEnemy {
    pub unique_name: UniqueName,
    /// 05 §4.1 `id`: `<sub-module>:<key>`.
    pub id: Box<str>,
    /// The sub-module (`grineer`, `themurmur` …).
    pub sub_module: Box<str>,
    pub key: Box<str>,
    pub wiki: WikiEnemy,
}

/// A warframe: `Module:Warframes/data` joined to `ExportWarframes` on uniqueName (by name when the wiki lacks one).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinedFrame {
    pub unique_name: UniqueName,
    pub name: Box<str>,
    pub key: Box<str>,
    pub wiki: WikiWarframe,
    pub pe: Option<PeWarframe>,
}

/// Match counts of the join (testing.md §4 "Join thresholds"): `(matched, total)`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JoinStats {
    /// WFCD weapons (Primary, Secondary, Melee, Arch-Gun, Arch-Melee, SentinelWeapons) with a PE record.
    pub wfcd_weapons_in_pe: (u32, u32),
    /// Wiki weapons (not ignored, with an `InternalName`) with a PE record.
    pub wiki_weapons_in_pe: (u32, u32),
    /// Wiki mods (not ignored, with an `InternalName`) with a PE record.
    pub wiki_mods_in_pe: (u32, u32),
    /// Wiki warframes with a PE record.
    pub wiki_frames_in_pe: (u32, u32),
}

/// The WFCD files whose records are weapons.
const WFCD_WEAPON_FILES: [&str; 6] = [
    "Primary.json",
    "Secondary.json",
    "Melee.json",
    "Arch-Gun.json",
    "Arch-Melee.json",
    "SentinelWeapons.json",
];

/// The Archon shard bonuses of 09 §9 (E-9.31): colour slug, bonus slug, English name. The uniqueName is
/// `wfd:shard/<colour>/<bonus>` (domain-model.md §2; T04-5, T10-3).
pub const SHARD_BONUSES: [(&str, &str, &str); 27] = [
    (
        "crimson",
        "melee_critical_damage",
        "Crimson Archon Shard: Melee Critical Damage",
    ),
    (
        "crimson",
        "primary_status_chance",
        "Crimson Archon Shard: Primary Status Chance",
    ),
    (
        "crimson",
        "secondary_critical_chance",
        "Crimson Archon Shard: Secondary Critical Chance",
    ),
    (
        "crimson",
        "ability_strength",
        "Crimson Archon Shard: Ability Strength",
    ),
    (
        "crimson",
        "ability_duration",
        "Crimson Archon Shard: Ability Duration",
    ),
    (
        "amber",
        "energy_on_spawn",
        "Amber Archon Shard: Energy on Spawn",
    ),
    (
        "amber",
        "health_orb_effectiveness",
        "Amber Archon Shard: Health Orb Effectiveness",
    ),
    (
        "amber",
        "energy_orb_effectiveness",
        "Amber Archon Shard: Energy Orb Effectiveness",
    ),
    (
        "amber",
        "casting_speed",
        "Amber Archon Shard: Casting Speed",
    ),
    (
        "amber",
        "parkour_velocity",
        "Amber Archon Shard: Parkour Velocity",
    ),
    ("azure", "health", "Azure Archon Shard: Health"),
    (
        "azure",
        "shield_capacity",
        "Azure Archon Shard: Shield Capacity",
    ),
    ("azure", "energy_max", "Azure Archon Shard: Energy Max"),
    ("azure", "armor", "Azure Archon Shard: Armor"),
    (
        "azure",
        "health_regeneration",
        "Azure Archon Shard: Health Regeneration",
    ),
    (
        "topaz",
        "blast_kill_health",
        "Topaz Archon Shard: Health per Blast Kill",
    ),
    (
        "topaz",
        "blast_kill_shield",
        "Topaz Archon Shard: Shield per Blast Kill",
    ),
    (
        "topaz",
        "heat_kill_secondary_critical_chance",
        "Topaz Archon Shard: Secondary Critical Chance per Heat Kill",
    ),
    (
        "topaz",
        "radiation_ability_damage",
        "Topaz Archon Shard: Ability Damage vs Radiation",
    ),
    (
        "violet",
        "electricity_ability_damage",
        "Violet Archon Shard: Ability Damage vs Electricity",
    ),
    (
        "violet",
        "primary_electricity",
        "Violet Archon Shard: Primary Electricity Damage",
    ),
    (
        "violet",
        "melee_critical_damage",
        "Violet Archon Shard: Melee Critical Damage",
    ),
    (
        "violet",
        "orb_conversion",
        "Violet Archon Shard: Health and Energy Pickup Conversion",
    ),
    (
        "emerald",
        "toxin_status_damage",
        "Emerald Archon Shard: Toxin Status Damage",
    ),
    (
        "emerald",
        "toxin_tick_health",
        "Emerald Archon Shard: Health per Toxin Tick",
    ),
    (
        "emerald",
        "corrosion_ability_damage",
        "Emerald Archon Shard: Ability Damage vs Corrosion",
    ),
    (
        "emerald",
        "corrosive_stack",
        "Emerald Archon Shard: Corrosion Max Stacks",
    ),
];

/// The sub-module of an enemy module title (`Module:Enemies/data/grineer` → `grineer`).
pub fn enemy_sub_module(title: &str) -> &str {
    title.rsplit('/').next().unwrap_or(title)
}

/// The synthetic uniqueName of an enemy (domain-model.md §2; the slug rule of [`slugify`], T10-2).
pub fn enemy_unique_name(sub_module: &str, key: &str) -> UniqueName {
    UniqueName::from(format!("wfd:enemy/{sub_module}/{}", slugify(key)).as_str())
}

/// Whether a wiki `Slot` is the slot of a Public Export `productCategory`.
fn slot_fits(slot: Option<&str>, pe: Option<&str>) -> bool {
    matches!(
        (slot, pe),
        (Some("Primary"), Some("LongGuns"))
            | (Some("Secondary"), Some("Pistols"))
            | (Some("Melee"), Some("Melee"))
            | (Some("Archgun"), Some("SpaceGuns"))
            | (Some("Archmelee"), Some("SpaceMelee"))
    )
}

/// The English name of an item: the wiki `Name` (the spelling of the game, the wiki and the spec: "Primed Bane of
/// Grineer", where WFCD title-cases "Primed Bane Of Grineer"), else the WFCD name. A WFCD name that differs other than
/// in letter case is a reported conflict. Decision (CONTRACTS.md "T18"; pipeline.md §5.1 lists WFCD first).
fn english_name(
    wiki: &str,
    wfcd: Option<&WfcdItem>,
    un: &UniqueName,
    report: &mut Report,
) -> Box<str> {
    let w = wfcd.map(|x| &*x.name).filter(|n| !n.is_empty());
    if wiki.is_empty() {
        return w.unwrap_or(un.as_str()).into();
    }
    if let Some(x) = w
        && !x.eq_ignore_ascii_case(wiki)
    {
        conflict(
            report,
            format!("{un}/name"),
            format!("wiki {wiki}"),
            format!("WFCD {x}"),
        );
    }
    wiki.into()
}

/// The comparison key of a description: markup (`<DT_CORROSIVE_COLOR>`, `<LOWER_IS_BETTER>`) dropped, letters and
/// digits only, lower case.
fn text_key(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag && c.is_alphanumeric() => out.extend(c.to_lowercase()),
            _ => {}
        }
    }
    out
}

/// T24-R20: for every InternalName that several `Module:Mods/data` records carry (a retired mod whose path the
/// current one took: Curative Undertow and Rousing Plunder on `/Lotus/Powersuits/Pirate/LiquifyAugmentCard`), the key
/// of the record whose `Description` matches the Public Export `levelStats` at the maximum rank (markup and spacing
/// ignored). An InternalName with one record, without a PE text, or with no matching record is not listed: the first
/// record in key order stays the item's, as before.
pub fn preferred_mod_records<'a>(
    mods: &'a BTreeMap<Box<str>, WikiMod>,
    pe_up: &BTreeMap<&str, &PeUpgrade>,
) -> BTreeMap<&'a str, &'a str> {
    let mut groups: BTreeMap<&str, Vec<(&str, &WikiMod)>> = BTreeMap::new();
    for (key, m) in mods {
        if let Some(i) = m.internal_name.as_deref().filter(|n| !n.is_empty()) {
            groups.entry(i).or_default().push((key, m));
        }
    }
    groups
        .into_iter()
        .filter(|(_, v)| v.len() > 1)
        .filter_map(|(i, v)| {
            let pe = pe_up.get(i)?.level_stats.last()?.stats.join("\n");
            let k = text_key(&pe);
            if k.is_empty() {
                return None;
            }
            v.iter()
                .find(|(_, m)| m.description.as_deref().is_some_and(|d| text_key(d) == k))
                .map(|(key, _)| (i, *key))
        })
        .collect()
}

fn has_suffix(name: &str) -> bool {
    name.trim_end().ends_with(')') && name.contains(" (")
}

fn conflict(report: &mut Report, path: String, chosen: String, other: String) {
    report.conflicts.push(
        DataKey::Conflict
            .message()
            .arg("path", path)
            .arg("chosen", chosen)
            .arg("other", other),
    );
}

fn unmatched(report: &mut Report, source: SourceKind, id: String, reason: UnmatchedReason) {
    report.unmatched.push(Unmatched {
        source,
        id: id.into(),
        reason,
    });
}

/// Joins the three sources by the precedence table of pipeline.md §5.1. Conflicts and unmatched records go into
/// [`Joined::report`], which the build driver merges into the run's report.
pub fn join(w: &WikiRecords, pe: &PeRecords, wfcd: &WfcdRecords) -> Result<Joined, DatagenError> {
    let mut j = Joined {
        wiki: w.clone(),
        textures: pe
            .textures
            .iter()
            .map(|(k, v)| (UniqueName::from(&**k), v.clone()))
            .collect(),
        pe_abilities: pe.abilities.clone(),
        pe_part_names: crate::derive::modular::pe_part_names(&pe.weapons),
        ..Joined::default()
    };
    let pe_weapons: BTreeMap<&str, &PeWeapon> =
        pe.weapons.iter().map(|p| (&*p.unique_name, p)).collect();
    let wfcd_by: BTreeMap<&str, &WfcdItem> =
        wfcd.items().map(|(_, i)| (&*i.unique_name, i)).collect();

    // ---- weapons ----
    // A usable uniqueName is a DE path (domain-model.md §2); any other `InternalName` (the wiki's Enkaus record has
    // `InternalName = "Enkaus"`) counts as missing: the record gets `wfd:weapon/<slug>` (T18-R8), reported.
    fn de_path(r: &WikiWeapon) -> Option<&str> {
        r.internal_name
            .as_deref()
            .filter(|n| n.starts_with("/Lotus/"))
    }
    let mut claims: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in w.weapons.iter().enumerate() {
        if let Some(n) = de_path(&e.record) {
            claims.entry(n).or_default().push(i);
        }
    }
    let mut used: BTreeSet<UniqueName> = BTreeSet::new();
    let (mut wiki_in_pe, mut wiki_named) = (0u32, 0u32);
    for (i, e) in w.weapons.iter().enumerate() {
        let r = &e.record;
        let internal = de_path(r);
        if let Some(n) = r.internal_name.as_deref().filter(|n| !n.is_empty())
            && internal.is_none()
        {
            j.report.warning(DataKey::CheckRuleInvariants.message().arg(
                "what",
                format!(
                    "{}:{}: InternalName `{n}` is not a DE path: synthetic uniqueName (domain-model.md §2, T18-R8)",
                    e.module, e.key
                ),
            ));
        }
        let keeps = internal.is_some_and(|n| {
            let c = &claims[n];
            if c.len() == 1 {
                return true;
            }
            let plain: Vec<usize> = c
                .iter()
                .copied()
                .filter(|k| !has_suffix(&w.weapons[*k].record.name))
                .collect();
            if !plain.is_empty() {
                return plain == [i];
            }
            // Every claimant has a suffix (the kitgun chambers' "(Primary)" and "(Secondary)" records): the one in
            // the slot of the Public Export record keeps the uniqueName.
            let pe_slot = pe_weapons
                .get(n)
                .and_then(|p| p.product_category.as_deref());
            let fits: Vec<usize> = c
                .iter()
                .copied()
                .filter(|k| slot_fits(w.weapons[*k].record.slot.as_deref(), pe_slot))
                .collect();
            fits == [i]
        });
        let pe_rec = internal.and_then(|n| pe_weapons.get(n).copied());
        if internal.is_some() {
            wiki_named += 1;
            if pe_rec.is_some() {
                wiki_in_pe += 1;
            }
        }
        let mut un = match internal {
            Some(n) if keeps => UniqueName::from(n),
            _ => UniqueName::from(format!("wfd:weapon/{}", slugify(&r.name)).as_str()),
        };
        if !used.insert(un.clone()) {
            // A synthetic name clash: the suffix comes from the record's slot, then its module key (stable data, not
            // the record's position in the wiki list, so a wiki insertion does not rename it).
            let base = slugify(&r.name);
            let module_tail = e.module.rsplit('/').next().unwrap_or("");
            let candidates = [
                format!(
                    "wfd:weapon/{base}_{}",
                    slugify(r.slot.as_deref().unwrap_or(""))
                ),
                format!(
                    "wfd:weapon/{base}_{}_{}",
                    slugify(module_tail),
                    slugify(&e.key)
                ),
            ];
            let free = candidates
                .iter()
                .map(|c| UniqueName::from(c.as_str()))
                .find(|c| !used.contains(c));
            un = match free {
                Some(c) => c,
                None => {
                    let mut k = 2u32;
                    loop {
                        let c = UniqueName::from(format!("{}_{k}", candidates[1]).as_str());
                        if !used.contains(&c) {
                            break c;
                        }
                        k += 1;
                    }
                }
            };
            j.report.warning(DataKey::CheckRuleInvariants.message().arg(
                "what",
                format!(
                    "{}:{}: synthetic uniqueName clash, named {un} (T18-R8)",
                    e.module, e.key
                ),
            ));
            used.insert(un.clone());
        }
        let wfcd_rec = internal
            .filter(|_| keeps)
            .and_then(|n| wfcd_by.get(n).copied());
        if let Some(x) = wfcd_rec
            && !x.name.is_empty()
            && !x.name.eq_ignore_ascii_case(&r.name)
        {
            conflict(
                &mut j.report,
                format!("{un}/name"),
                format!("wiki {}", r.name),
                format!("WFCD {}", x.name),
            );
        }
        if pe_rec.is_none() && internal.is_some() {
            unmatched(
                &mut j.report,
                SourceKind::Wiki,
                format!("{}:{}", e.module, e.key),
                weapon_reason(r, &e.module),
            );
        }
        j.weapons.push(JoinedWeapon {
            unique_name: un,
            name: r.name.clone(),
            module: e.module.clone(),
            key: e.key.clone(),
            wiki: r.clone(),
            pe: pe_rec.cloned(),
            wfcd: wfcd_rec.cloned(),
        });
    }
    j.stats.wiki_weapons_in_pe = (wiki_in_pe, wiki_named);
    let mut wfcd_in_pe = (0u32, 0u32);
    for f in WFCD_WEAPON_FILES {
        for it in wfcd.files.get(f).map(Vec::as_slice).unwrap_or_default() {
            wfcd_in_pe.1 += 1;
            if pe_weapons.contains_key(&*it.unique_name) {
                wfcd_in_pe.0 += 1;
            } else {
                unmatched(
                    &mut j.report,
                    SourceKind::Wfcd,
                    it.unique_name.to_string(),
                    UnmatchedReason::Unexplained,
                );
            }
        }
    }
    j.stats.wfcd_weapons_in_pe = wfcd_in_pe;

    // ---- mods, arcanes, shards ----
    let pe_up: BTreeMap<&str, &PeUpgrade> =
        pe.upgrades.iter().map(|u| (&*u.unique_name, u)).collect();
    let pe_arc: BTreeMap<&str, &PeArcane> =
        pe.arcanes.iter().map(|u| (&*u.unique_name, u)).collect();
    let mut item_names: BTreeSet<UniqueName> = BTreeSet::new();
    let (mut mods_in_pe, mut mods_named) = (0u32, 0u32);
    let preferred = preferred_mod_records(&w.mods, &pe_up);
    for (key, m) in &w.mods {
        let Some(internal) = m.internal_name.as_deref().filter(|n| !n.is_empty()) else {
            unmatched(
                &mut j.report,
                SourceKind::Wiki,
                format!("Module:Mods/data:{key}"),
                UnmatchedReason::Unexplained,
            );
            continue;
        };
        mods_named += 1;
        let un = UniqueName::from(internal);
        // T24-R20: of duplicate records of one InternalName, the one whose Description matches the Public Export
        // `levelStats` is the item's record (the current mod, not a retired one that kept the path).
        if let Some(chosen) = preferred.get(internal)
            && **chosen != **key
        {
            conflict(
                &mut j.report,
                un.to_string(),
                format!(
                    "the wiki record {chosen} (its Description matches the Public Export levelStats)"
                ),
                format!("the duplicate wiki record {key}"),
            );
            continue;
        }
        if !item_names.insert(un.clone()) {
            conflict(
                &mut j.report,
                un.to_string(),
                "the first wiki record".into(),
                format!("the duplicate wiki record {key}"),
            );
            continue;
        }
        let pe_rec = pe_up.get(internal).copied();
        if pe_rec.is_some() {
            mods_in_pe += 1;
        } else {
            unmatched(
                &mut j.report,
                SourceKind::Wiki,
                un.to_string(),
                mod_reason(m, is_default_upgrade(w, internal)),
            );
        }
        let wf = wfcd_by.get(internal).copied();
        let name = english_name(&m.name, wf, &un, &mut j.report);
        let mut it = JoinedItem::new(un, name, JoinedItemSource::Mod);
        if let Some(p) = pe_rec {
            if let (Some(a), Some(b)) = (m.base_drain, p.base_drain)
                && a != b
            {
                conflict(
                    &mut j.report,
                    format!("{}/base_drain", it.unique_name),
                    format!("PE {b}"),
                    format!("wiki {a}"),
                );
            }
            if let (Some(a), Some(b)) = (m.max_rank, p.fusion_limit)
                && a != b
            {
                conflict(
                    &mut j.report,
                    format!("{}/max_rank", it.unique_name),
                    format!("PE {b}"),
                    format!("wiki {a}"),
                );
            }
        }
        it.wiki_mod = Some(m.clone());
        it.pe_upgrade = pe_rec.cloned();
        it.wfcd = wf.cloned();
        j.items.push(it);
    }
    j.stats.wiki_mods_in_pe = (mods_in_pe, mods_named);
    for (key, a) in &w.arcanes {
        let Some(internal) = a.internal_name.as_deref().filter(|n| !n.is_empty()) else {
            unmatched(
                &mut j.report,
                SourceKind::Wiki,
                format!("Module:Arcane/data:{key}"),
                UnmatchedReason::Unexplained,
            );
            continue;
        };
        let un = UniqueName::from(internal);
        if !item_names.insert(un.clone()) {
            continue;
        }
        let pe_rec = pe_arc.get(internal).copied();
        if pe_rec.is_none() {
            let antique = a.kind.as_deref() == Some("Antique")
                || key.contains("Antique")
                || internal.contains("/Antiques/");
            unmatched(
                &mut j.report,
                SourceKind::Wiki,
                un.to_string(),
                if antique {
                    UnmatchedReason::AntiqueArcane
                } else {
                    UnmatchedReason::Unexplained
                },
            );
        }
        let wf = wfcd_by.get(internal).copied();
        let name = english_name(&a.name, wf, &un, &mut j.report);
        let mut it = JoinedItem::new(un, name, JoinedItemSource::Arcane);
        it.wiki_arcane = Some(a.clone());
        it.pe_arcane = pe_rec.cloned();
        it.wfcd = wf.cloned();
        j.items.push(it);
    }
    for (colour, bonus, name) in SHARD_BONUSES {
        let mut it = JoinedItem::new(
            UniqueName::from(format!("wfd:shard/{colour}/{bonus}").as_str()),
            name.into(),
            JoinedItemSource::Shard,
        );
        it.shard = Some((colour.into(), bonus.into()));
        j.items.push(it);
    }

    // ---- mod sets (T05-R4: every entry carries `_IgnoreEntry`; kept) ----
    let pe_sets: BTreeMap<&str, &crate::pe::PeModSet> =
        pe.mod_sets.iter().map(|s| (&*s.unique_name, s)).collect();
    for s in w.mod_sets.values() {
        let Some(internal) = s.internal_name.as_deref().filter(|n| !n.is_empty()) else {
            continue;
        };
        // Identity is PE's (pipeline.md §5.1 "mod sets"): when the wiki's `InternalName` is not the `modSet` of the
        // set's members, and every member with a Public Export record names one `ExportModSet` path, that path is the
        // set's uniqueName (T18b: the wiki's Gladiator Set carries the Augur Set's InternalName, so the two sets shared
        // one uniqueName and a `set/` file could not name Gladiator). Reported as a correction.
        let member_sets: BTreeSet<&str> = j
            .items
            .iter()
            .filter(|it| it.wiki_mod.as_ref().and_then(|m| m.set.as_deref()) == Some(&*s.name))
            .filter_map(|it| it.pe_upgrade.as_ref().and_then(|p| p.mod_set.as_deref()))
            .collect();
        let un = match member_sets.iter().next() {
            Some(m) if member_sets.len() == 1 && *m != internal && pe_sets.contains_key(m) => {
                j.report.corrections.push(
                    DataKey::Correction
                        .message()
                        .arg("what", format!("mod set {}", s.name))
                        .arg(
                            "detail",
                            format!(
                                "wiki InternalName {internal}; its members' Public Export modSet {m} is the uniqueName \
                                 (pipeline.md §5.1: identity PE first)"
                            ),
                        ),
                );
                *m
            }
            _ => internal,
        };
        j.sets.push(JoinedSet {
            unique_name: UniqueName::from(un),
            name: s.name.clone(),
            wiki: Some(s.clone()),
            pe: pe_sets.get(un).map(|p| (*p).clone()),
            ..JoinedSet::default()
        });
    }
    // A uniqueName still shared by two wiki set records is a references problem (no correction was made): a `set/`
    // file naming it would fill the first record only.
    let mut seen_sets: BTreeSet<&UniqueName> = BTreeSet::new();
    for s in &j.sets {
        if !seen_sets.insert(&s.unique_name) {
            j.report.warning(
                DataKey::CheckReferences
                    .message()
                    .arg("file", "Module:Mods/data Sets")
                    .arg(
                        "id",
                        format!(
                            "{}: the uniqueName of two wiki set records (the second is {})",
                            s.unique_name, s.name
                        ),
                    ),
            );
        }
    }

    // ---- enemies ----
    let mut enemy_names: BTreeSet<UniqueName> = BTreeSet::new();
    for e in &w.enemies {
        let sub = enemy_sub_module(&e.module);
        let mut un = enemy_unique_name(sub, &e.key);
        if !enemy_names.insert(un.clone()) {
            // Two keys of one sub-module with the same slug: the later key (module order) gets the smallest free
            // suffix `_2`, `_3` … of that slug, so other enemies do not shift it (reported).
            let alt = (2u32..)
                .map(|k| UniqueName::from(format!("{un}_{k}").as_str()))
                .find(|c| !enemy_names.contains(c))
                .expect("a free suffix exists");
            conflict(
                &mut j.report,
                format!("enemy {sub}:{}", e.key),
                alt.to_string(),
                format!("{un} (slug taken)"),
            );
            un = alt;
            enemy_names.insert(un.clone());
        }
        j.enemies.push(JoinedEnemy {
            unique_name: un,
            id: format!("{sub}:{}", e.key).into(),
            sub_module: sub.into(),
            key: e.key.clone(),
            wiki: e.record.clone(),
        });
    }

    // ---- frames ----
    let pe_frames: BTreeMap<&str, &PeWarframe> =
        pe.warframes.iter().map(|f| (&*f.unique_name, f)).collect();
    let mut pe_frames_by_name: BTreeMap<String, Vec<&PeWarframe>> = BTreeMap::new();
    for f in &pe.warframes {
        pe_frames_by_name
            .entry(f.name.to_ascii_lowercase())
            .or_default()
            .push(f);
    }
    let mut frames_in_pe = (0u32, 0u32);
    for (key, f) in &w.warframes {
        frames_in_pe.1 += 1;
        let by_un = f
            .internal_name
            .as_deref()
            .filter(|n| !n.is_empty())
            .and_then(|n| pe_frames.get(n).copied());
        let pe_rec = match by_un {
            Some(p) => Some(p),
            None => {
                let hit = pe_frames_by_name
                    .get(&f.name.to_ascii_lowercase())
                    .and_then(|v| (v.len() == 1).then(|| v[0]));
                if let Some(h) = hit {
                    conflict(
                        &mut j.report,
                        format!("frame {key}"),
                        format!("joined to {} by name", h.unique_name),
                        "the wiki record has no matching InternalName".into(),
                    );
                }
                hit
            }
        };
        if pe_rec.is_some() {
            frames_in_pe.0 += 1;
        } else {
            unmatched(
                &mut j.report,
                SourceKind::Wiki,
                format!("Module:Warframes/data:{key}"),
                UnmatchedReason::Unexplained,
            );
        }
        let un = pe_rec
            .map(|p| UniqueName::from(&*p.unique_name))
            .or_else(|| {
                f.internal_name
                    .as_deref()
                    .filter(|n| !n.is_empty())
                    .map(UniqueName::from)
            })
            .unwrap_or_else(|| UniqueName::from(format!("wfd:frame/{}", slugify(key)).as_str()));
        j.frames.push(JoinedFrame {
            unique_name: un,
            name: f.name.clone(),
            key: key.clone(),
            wiki: f.clone(),
            pe: pe_rec.cloned(),
        });
    }
    j.stats.wiki_frames_in_pe = frames_in_pe;
    j.weapons.sort_by(|a, b| a.unique_name.cmp(&b.unique_name));
    j.items.sort_by(|a, b| a.unique_name.cmp(&b.unique_name));
    j.sets.sort_by(|a, b| a.unique_name.cmp(&b.unique_name));
    j.enemies.sort_by(|a, b| a.unique_name.cmp(&b.unique_name));
    j.frames.sort_by(|a, b| a.unique_name.cmp(&b.unique_name));
    // Two wiki frame records that resolve to one uniqueName: the first (by sort order) is kept, the other reported.
    let mut dropped = Vec::new();
    j.frames.dedup_by(|a, b| {
        let dup = a.unique_name == b.unique_name;
        if dup {
            dropped.push((a.key.clone(), b.key.clone(), a.unique_name.clone()));
        }
        dup
    });
    for (gone, kept, un) in dropped {
        conflict(
            &mut j.report,
            un.to_string(),
            format!("Module:Warframes/data:{kept}"),
            format!("the duplicate record Module:Warframes/data:{gone}"),
        );
    }
    Ok(j)
}

/// The reason class of an unmatched wiki weapon (pipeline.md §5.1): beast and Railjack weapons, weapons the bundle
/// does not place (overview §1.3), else `Unexplained` (a join gap).
pub(crate) fn weapon_reason(r: &WikiWeapon, module: &str) -> UnmatchedReason {
    match r.slot.as_deref() {
        Some("Beast") => UnmatchedReason::BeastWeapon,
        Some("Railjack") => UnmatchedReason::Railjack,
        _ if crate::derive::weapons::placement_of(r, module).is_none() => {
            UnmatchedReason::OutOfScope
        }
        _ => UnmatchedReason::Unexplained,
    }
}

/// `true` when `un` is one of `Mods/data.DefaultUpgrades` (an innate upgrade; T05-R4 keeps them for the join).
pub(crate) fn is_default_upgrade(w: &WikiRecords, un: &str) -> bool {
    w.default_upgrades.contains_key(un)
        || w.default_upgrades
            .values()
            .any(|d| d.internal_name.as_deref() == Some(un))
}

fn mod_reason(m: &WikiMod, innate: bool) -> UnmatchedReason {
    match m.kind.as_deref() {
        _ if innate => UnmatchedReason::InnateUpgrade,
        Some(t) if t.starts_with("Railjack") || t == "Plexus" => UnmatchedReason::Railjack,
        Some("Antique") => UnmatchedReason::AntiqueArcane,
        Some("Beast" | "Claws") => UnmatchedReason::BeastWeapon,
        _ => UnmatchedReason::Unexplained,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T24-R20: of two `Module:Mods/data` records of one InternalName, the one whose Description matches the Public
    /// Export `levelStats` wins, whatever its key order (Rousing Plunder after Curative Undertow); without a match, or
    /// without a PE text, the first record stays (no entry).
    #[test]
    fn duplicate_wiki_mod_records_prefer_the_pe_text() {
        let wm = |name: &str, internal: &str, desc: &str| -> WikiMod {
            serde_json::from_value(serde_json::json!({
                "Name": name, "InternalName": internal, "Description": desc
            }))
            .unwrap()
        };
        let liquify = "/Lotus/Powersuits/Pirate/LiquifyAugmentCard";
        let riven = "/Lotus/Upgrades/Mods/Randomized/LotusRifleRandomModRare";
        let mods: BTreeMap<Box<str>, WikiMod> = [
            (
                "Curative Undertow",
                wm(
                    "Curative Undertow",
                    liquify,
                    "Undertow Augment: Allies can stand in the pool to regain 30% Health every 1.5s.",
                ),
            ),
            (
                "Rousing Plunder",
                wm(
                    "Rousing Plunder",
                    liquify,
                    "Plunder Augment: Plunder gains 50% max <DT_CORROSIVE_COLOR>Corrosive Damage and Armor.",
                ),
            ),
            ("Companion Weapon Riven Mod", wm("Companion Weapon Riven Mod", riven, "")),
            ("Rifle Riven Mod", wm("Rifle Riven Mod", riven, "")),
            ("Serration", wm("Serration", "/Lotus/Upgrades/Mods/Rifle/WeaponDamageAmountMod", "+165% Damage")),
        ]
        .into_iter()
        .map(|(k, m)| (k.into(), m))
        .collect();
        let pe: Vec<PeUpgrade> = [liquify, riven]
            .iter()
            .map(|u| {
                serde_json::from_value(serde_json::json!({
                    "uniqueName": u,
                    "levelStats": if *u == liquify {
                        serde_json::json!([{ "stats": ["Plunder Augment: Plunder gains 50% max \
                            <DT_CORROSIVE_COLOR>Corrosive Damage and Armor."] }])
                    } else {
                        serde_json::json!([])
                    }
                }))
                .unwrap()
            })
            .collect();
        let pe_up: BTreeMap<&str, &PeUpgrade> = pe.iter().map(|p| (&*p.unique_name, p)).collect();
        let got = preferred_mod_records(&mods, &pe_up);
        assert_eq!(got.get(liquify), Some(&"Rousing Plunder"));
        assert!(!got.contains_key(riven));
        assert_eq!(got.len(), 1);
        // Failing case: no record matches the PE text, so none is preferred (the first stays).
        let mut other = pe.clone();
        other[0].level_stats[0].stats = vec!["Something else".into()];
        let pe_up: BTreeMap<&str, &PeUpgrade> =
            other.iter().map(|p| (&*p.unique_name, p)).collect();
        assert!(preferred_mod_records(&mods, &pe_up).is_empty());
    }

    /// T24-R20 through [`join`]: two `Module:Mods/data` records of one InternalName, the one matching the Public
    /// Export text second in key order (Rousing Plunder after Curative Undertow). The joined item takes the matching
    /// record (name and wiki record), the other is skipped with a conflict line that names both; one item results.
    /// Failing case (the behaviour before T24-R20): when no record matches, the first in key order stays the item's.
    #[test]
    fn join_takes_the_duplicate_wiki_mod_record_that_matches_the_pe_text() {
        let liquify = "/Lotus/Powersuits/Pirate/LiquifyAugmentCard";
        let wm = |name: &str, desc: &str| -> WikiMod {
            serde_json::from_value(serde_json::json!({
                "Name": name, "InternalName": liquify, "Description": desc
            }))
            .unwrap()
        };
        let plunder = "Plunder Augment: Plunder gains 50% max <DT_CORROSIVE_COLOR>Corrosive Damage and Armor.";
        let mut w = WikiRecords::default();
        w.mods.insert(
            "Curative Undertow".into(),
            wm(
                "Curative Undertow",
                "Undertow Augment: Allies can stand in the pool to regain 30% Health every 1.5s.",
            ),
        );
        w.mods
            .insert("Rousing Plunder".into(), wm("Rousing Plunder", plunder));
        let pe_with = |text: &str| PeRecords {
            upgrades: vec![
                serde_json::from_value(serde_json::json!({
                    "uniqueName": liquify,
                    "levelStats": [{ "stats": [text] }]
                }))
                .unwrap(),
            ],
            ..Default::default()
        };
        let j = join(&w, &pe_with(plunder), &WfcdRecords::default()).unwrap();
        let items: Vec<&JoinedItem> = j
            .items
            .iter()
            .filter(|i| i.unique_name.as_str() == liquify)
            .collect();
        assert_eq!(items.len(), 1);
        assert_eq!(&*items[0].name, "Rousing Plunder");
        assert_eq!(
            items[0]
                .wiki_mod
                .as_ref()
                .and_then(|m| m.description.as_deref()),
            Some(plunder)
        );
        let lines: Vec<String> = j
            .report
            .conflicts
            .iter()
            .map(|m| format!("{m:?}"))
            .filter(|m| m.contains(liquify))
            .collect();
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].contains("the wiki record Rousing Plunder")
                && lines[0].contains("the duplicate wiki record Curative Undertow"),
            "{lines:?}"
        );
        // Failing case: no record matches the PE text, so the first record in key order stays the item's.
        let j = join(&w, &pe_with("Something else"), &WfcdRecords::default()).unwrap();
        let it = j
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == liquify)
            .unwrap();
        assert_eq!(&*it.name, "Curative Undertow");
    }

    #[test]
    fn enemy_names_and_shards() {
        assert_eq!(
            enemy_unique_name("grineer", "Heavy Gunner").as_str(),
            "wfd:enemy/grineer/heavy_gunner"
        );
        assert_eq!(
            enemy_sub_module("Module:Enemies/data/themurmur"),
            "themurmur"
        );
        assert!(has_suffix("Corvas (Atmosphere)") && !has_suffix("Corvas"));
        let mut seen = BTreeSet::new();
        for (c, b, _) in SHARD_BONUSES {
            assert!(seen.insert((c, b)), "{c}/{b} twice");
        }
        // The fixture's shard uniqueNames (data/fixtures/mini/items/shard.json) are among them.
        for (c, b) in [
            ("violet", "primary_electricity"),
            ("emerald", "corrosive_stack"),
            ("emerald", "toxin_status_damage"),
        ] {
            assert!(seen.contains(&(c, b)));
        }
    }
}
