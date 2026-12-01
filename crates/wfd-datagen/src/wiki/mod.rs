//! Wiki Lua module sources and their typed wire records (pipeline.md §3.2, §4.1). Owner: T05.
//!
//! The typed wire structs (`wiki/*.rs`) use `#[serde(default)]` and `#[serde(alias)]` for the known typos (`Hitscan`,
//! `Ammocost`, `ForcedProc`, `EximusSHield`, `IsSlilent`; `DS:wiki` §11); entries with `_IgnoreEntry = true` are
//! skipped (listed in [`WikiRecords::ignored`]); unknown fields are kept in a `rest` map and counted in the
//! [`crate::Report`] ([`de::count_unknown`]). [`WikiRecords::from_modules`] reads the JSON of
//! [`crate::eval_wiki_modules`]; [`WikiRecords::parse`] runs both.

pub mod damage_types;
pub mod de;
pub mod enemies;
pub mod mods;
pub mod modular;
pub mod stances;
pub mod warframes;
pub mod weapons;

pub use damage_types::{Bypass, TypePercent, WikiDamageType, WikiDamageTypes, WikiHealthType};
pub use enemies::{EnemyGeneral, EnemyStats, WikiEnemy};
pub use mods::{WikiArcane, WikiDefaultUpgrade, WikiMod, WikiModSet};
pub use modular::{
    KitgunChamber, KitgunGrip, KitgunLoader, KitgunParts, WikiModular, ZawGrip, ZawLink, ZawParts,
    ZawStrike,
};
pub use stances::{WikiCombo, WikiComboAttack, WikiStance};
pub use warframes::WikiWarframe;
pub use weapons::{ShotType, WikiAttack, WikiFalloff, WikiWeapon};

use crate::{DatagenError, LuaLimits, Report};
use de::{count_unknown, from_value};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

/// The wiki modules the pipeline reads (pipeline.md §11; railjack weapons excluded). Not used: `Weapons/ppdata`,
/// `Enemies/data/pre-U36`, `Flaicher/dispoData`, `Maximization/data`, `Ability/data`.
pub const WIKI_MODULES: [&str; 29] = [
    "Module:Weapons/data/primary",
    "Module:Weapons/data/secondary",
    "Module:Weapons/data/melee",
    "Module:Weapons/data/archwing",
    "Module:Weapons/data/companion",
    "Module:Weapons/data/modular",
    "Module:Weapons/data/misc",
    "Module:Enemies/data/grineer",
    "Module:Enemies/data/corpus",
    "Module:Enemies/data/infestation",
    "Module:Enemies/data/orokin",
    "Module:Enemies/data/sentient",
    "Module:Enemies/data/stalker",
    "Module:Enemies/data/narmer",
    "Module:Enemies/data/themurmur",
    "Module:Enemies/data/techrot",
    "Module:Enemies/data/scaldra",
    "Module:Enemies/data/anarchs",
    "Module:Enemies/data/unaffiliated",
    "Module:DamageTypes/data",
    "Module:Stances/data",
    "Module:Modular/data",
    "Module:Modular/data/kitgun",
    "Module:Mods/data",
    "Module:Mods/itemCompatibility/data",
    "Module:Arcane/data",
    "Module:Warframes/data",
    "Module:Upgrades/data",
    "Module:Enum/data",
];

/// One wiki module as fetched: cached as `wiki/<Module_Name>@<revid>.lua` (pipeline.md §3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikiSource {
    /// The title (`Module:Weapons/data/primary`).
    pub title: Box<str>,
    /// The MediaWiki revision id (also `LicenceNotice.modules`).
    pub revid: u32,
    /// The Lua source.
    pub text: String,
}

/// The `Weapons/data` sub-modules (railjack excluded, pipeline.md §11).
pub const WEAPON_MODULES: [&str; 7] = [
    "Module:Weapons/data/primary",
    "Module:Weapons/data/secondary",
    "Module:Weapons/data/melee",
    "Module:Weapons/data/archwing",
    "Module:Weapons/data/companion",
    "Module:Weapons/data/modular",
    "Module:Weapons/data/misc",
];

/// The `Enemies/data` faction sub-modules (pipeline.md §11).
pub const ENEMY_MODULES: [&str; 12] = [
    "Module:Enemies/data/grineer",
    "Module:Enemies/data/corpus",
    "Module:Enemies/data/infestation",
    "Module:Enemies/data/orokin",
    "Module:Enemies/data/sentient",
    "Module:Enemies/data/stalker",
    "Module:Enemies/data/narmer",
    "Module:Enemies/data/themurmur",
    "Module:Enemies/data/techrot",
    "Module:Enemies/data/scaldra",
    "Module:Enemies/data/anarchs",
    "Module:Enemies/data/unaffiliated",
];

/// The MediaWiki API of wiki.warframe.com (pipeline.md §3.2).
pub const WIKI_API_URL: &str = "https://wiki.warframe.com/api.php";

/// The cache file name of a module revision (pipeline.md §3.3): `Module:Weapons/data/primary` at 123456 →
/// `Module_Weapons_data_primary@123456.lua`.
pub fn cache_file_name(title: &str, revid: u32) -> String {
    format!("{}@{revid}.lua", title.replace([':', '/'], "_"))
}

/// A record of a keyed module table with the module and key it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct WikiEntry<T> {
    /// The module title.
    pub module: Box<str>,
    /// The key of the record in the module's table (the wiki name).
    pub key: Box<str>,
    /// The record.
    pub record: T,
}

/// An entry skipped because of `_IgnoreEntry = true` (pipeline.md §4.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoredEntry {
    /// The module title.
    pub module: Box<str>,
    /// The table the entry is in (`Mods`, `Arcanes`, `Warframes`, …; empty for a module whose value is the table).
    pub table: Box<str>,
    /// The key.
    pub key: Box<str>,
}

/// The typed wire records of every wiki module (weapons and attacks, enemies, damage-type table, stances, modular
/// parts, mods, item compatibility, arcanes, warframes, enums). The name and module path are the contract the join
/// of T18 codes against; the fields are T05's (CONTRACTS.md T02c).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WikiRecords {
    /// The modules read, with their revision ids (`LicenceNotice.modules`, pipeline.md §10), in title order.
    pub modules: Vec<(Box<str>, u32)>,
    /// `Weapons/data/<slot>` records not ignored, in [`WEAPON_MODULES`] order, then key order.
    pub weapons: Vec<WikiEntry<WikiWeapon>>,
    /// `Modular/data/kitgun`: the 1,200 pre-expanded kitgun combos (`Chamber-Loader-Grip` → weapon record).
    pub kitgun_combos: BTreeMap<Box<str>, WikiWeapon>,
    /// `Enemies/data/<faction>` records, in [`ENEMY_MODULES`] order, then key order (a name may repeat across
    /// modules: `Death Scuttler`).
    pub enemies: Vec<WikiEntry<WikiEnemy>>,
    /// `DamageTypes/data`.
    pub damage_types: WikiDamageTypes,
    /// `Stances/data` by key (stances, and the weapon types' shared tables with `stanceless_stance`), without the
    /// `__Legend` display table.
    pub stances: BTreeMap<Box<str>, WikiStance>,
    /// `Modular/data`.
    pub modular: WikiModular,
    /// `Mods/data.Mods` not ignored, by key.
    pub mods: BTreeMap<Box<str>, WikiMod>,
    /// `Mods/data.Sets`, by key (all kept: see [`WikiModSet`]).
    pub mod_sets: BTreeMap<Box<str>, WikiModSet>,
    /// `Mods/data.DefaultUpgrades`, by key (all kept: see [`WikiDefaultUpgrade`]).
    pub default_upgrades: BTreeMap<Box<str>, WikiDefaultUpgrade>,
    /// `Mods/itemCompatibility/data`: name → internal compatibility path (`""` when none).
    pub item_compatibility: BTreeMap<Box<str>, Box<str>>,
    /// `Arcane/data.Arcanes` not ignored, by key.
    pub arcanes: BTreeMap<Box<str>, WikiArcane>,
    /// `Warframes/data.Warframes` not ignored, by key.
    pub warframes: BTreeMap<Box<str>, WikiWarframe>,
    /// `Warframes/data.Archwings`.
    pub archwings: BTreeMap<Box<str>, WikiWarframe>,
    /// `Warframes/data.Necramechs`.
    pub necramechs: BTreeMap<Box<str>, WikiWarframe>,
    /// `Warframes/data.Operators`.
    pub operators: BTreeMap<Box<str>, WikiWarframe>,
    /// `Upgrades/data`: `UpgradeTypes` name → id.
    pub upgrade_types: BTreeMap<Box<str>, i64>,
    /// `Enum/data`: enum name → member → value.
    pub enums: BTreeMap<Box<str>, BTreeMap<Box<str>, serde_json::Value>>,
    /// Entries skipped for `_IgnoreEntry = true`.
    pub ignored: Vec<IgnoredEntry>,
}

/// Record counts of a [`WikiRecords`] (the `full_cache` test compares them with `DS:wiki`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WikiCounts {
    /// Weapons read (ignored ones included).
    pub weapons: usize,
    /// Attacks of those weapons.
    pub attacks: usize,
    /// Enemy records.
    pub enemies: usize,
    /// Distinct enemy names.
    pub enemy_names: usize,
    /// Mods read (ignored ones included).
    pub mods: usize,
    /// Arcanes read (ignored ones included).
    pub arcanes: usize,
    /// `Stances/data` entries with a `WeaponType` (stances and shared weapon-type tables).
    pub stances: usize,
    /// Warframes read (ignored ones included).
    pub warframes: usize,
    /// Kitgun combos.
    pub kitgun_combos: usize,
}

impl WikiRecords {
    /// Evaluates the modules ([`crate::eval_wiki_modules`]) and reads them ([`Self::from_modules`]).
    pub fn parse(
        sources: &[super::WikiSource],
        limits: &LuaLimits,
        report: &mut Report,
    ) -> Result<Self, DatagenError> {
        let values = crate::eval_wiki_modules(sources, limits)?;
        let revids: BTreeMap<&str, u32> = sources.iter().map(|s| (&*s.title, s.revid)).collect();
        let mut r = Self::from_modules(&values, report)?;
        r.modules = values.keys().map(|t| (t.clone(), revids[&**t])).collect();
        Ok(r)
    }

    /// Reads the JSON of every module of [`WIKI_MODULES`] into the typed records; counts unknown fields in `report`.
    /// A missing module or a record that does not fit its wire struct is [`DatagenError::Parse`] naming the module
    /// and the record. `modules` is left empty (no revision ids here; [`Self::parse`] fills it).
    pub fn from_modules(
        values: &BTreeMap<Box<str>, serde_json::Value>,
        report: &mut Report,
    ) -> Result<Self, DatagenError> {
        let module = |title: &str| {
            values.get(title).ok_or_else(|| DatagenError::Parse {
                file: title.into(),
                detail: "module missing from the batch".into(),
            })
        };
        let mut r = WikiRecords::default();
        for title in WEAPON_MODULES {
            for (key, record) in keyed::<WikiWeapon>(title, "", module(title)?, &mut r.ignored)? {
                r.weapons.push(WikiEntry {
                    module: title.into(),
                    key,
                    record,
                });
            }
        }
        let kitgun = "Module:Modular/data/kitgun";
        r.kitgun_combos = keyed::<WikiWeapon>(kitgun, "", module(kitgun)?, &mut r.ignored)?
            .into_iter()
            .collect();
        for title in ENEMY_MODULES {
            for (key, record) in keyed::<WikiEnemy>(title, "", module(title)?, &mut r.ignored)? {
                r.enemies.push(WikiEntry {
                    module: title.into(),
                    key,
                    record,
                });
            }
        }
        let dt = "Module:DamageTypes/data";
        r.damage_types = from_value(dt, "module value", module(dt)?)?;
        let st = "Module:Stances/data";
        r.stances = keyed::<WikiStance>(
            st,
            "",
            &without_key(module(st)?, stances::LEGEND_KEY),
            &mut r.ignored,
        )?
        .into_iter()
        .collect();
        let md = "Module:Modular/data";
        r.modular = from_value(md, "module value", module(md)?)?;
        let mods = "Module:Mods/data";
        let mv = module(mods)?;
        r.mods = keyed::<WikiMod>(mods, "Mods", table(mods, mv, "Mods")?, &mut r.ignored)?
            .into_iter()
            .collect();
        r.mod_sets = keyed_all::<WikiModSet>(mods, "Sets", table(mods, mv, "Sets")?)?;
        r.default_upgrades = keyed_all::<WikiDefaultUpgrade>(
            mods,
            "DefaultUpgrades",
            table(mods, mv, "DefaultUpgrades")?,
        )?;
        let ic = "Module:Mods/itemCompatibility/data";
        r.item_compatibility = from_value(ic, "module value", module(ic)?)?;
        let ar = "Module:Arcane/data";
        r.arcanes = keyed::<WikiArcane>(
            ar,
            "Arcanes",
            table(ar, module(ar)?, "Arcanes")?,
            &mut r.ignored,
        )?
        .into_iter()
        .collect();
        let wf = "Module:Warframes/data";
        let wv = module(wf)?;
        let frames = |name: &str,
                      r: &mut WikiRecords|
         -> Result<BTreeMap<Box<str>, WikiWarframe>, DatagenError> {
            Ok(
                keyed::<WikiWarframe>(wf, name, table(wf, wv, name)?, &mut r.ignored)?
                    .into_iter()
                    .collect(),
            )
        };
        r.warframes = frames("Warframes", &mut r)?;
        r.archwings = frames("Archwings", &mut r)?;
        r.necramechs = frames("Necramechs", &mut r)?;
        r.operators = frames("Operators", &mut r)?;
        let up = "Module:Upgrades/data";
        r.upgrade_types = from_value(up, "module value", module(up)?)?;
        let en = "Module:Enum/data";
        r.enums = from_value(en, "module value", module(en)?)?;
        r.count_unknown_fields(report);
        Ok(r)
    }

    fn count_unknown_fields(&self, report: &mut Report) {
        count_unknown(report, self.weapons.iter().map(|e| &e.record));
        count_unknown(report, self.kitgun_combos.values());
        count_unknown(report, self.enemies.iter().map(|e| &e.record));
        count_unknown(report, [&self.damage_types]);
        count_unknown(report, self.stances.values());
        count_unknown(report, [&self.modular]);
        count_unknown(report, self.mods.values());
        count_unknown(report, self.mod_sets.values());
        count_unknown(report, self.default_upgrades.values());
        count_unknown(report, self.arcanes.values());
        for frames in [
            &self.warframes,
            &self.archwings,
            &self.necramechs,
            &self.operators,
        ] {
            count_unknown(report, frames.values());
        }
    }

    /// The record counts (ignored entries included where `DS:wiki` counts them).
    pub fn counts(&self) -> WikiCounts {
        let ignored = |module: &str, table: &str| {
            self.ignored
                .iter()
                .filter(|e| (module.is_empty() || &*e.module == module) && &*e.table == table)
                .count()
        };
        let ignored_weapons = self
            .ignored
            .iter()
            .filter(|e| WEAPON_MODULES.contains(&&*e.module))
            .count();
        let mut names: Vec<&str> = self.enemies.iter().map(|e| &*e.key).collect();
        names.sort_unstable();
        names.dedup();
        WikiCounts {
            weapons: self.weapons.len() + ignored_weapons,
            attacks: self.weapons.iter().map(|e| e.record.attacks.len()).sum(),
            enemies: self.enemies.len(),
            enemy_names: names.len(),
            mods: self.mods.len() + ignored("Module:Mods/data", "Mods"),
            arcanes: self.arcanes.len() + ignored("Module:Arcane/data", "Arcanes"),
            stances: self
                .stances
                .values()
                .filter(|s| s.weapon_type.is_some())
                .count(),
            warframes: self.warframes.len() + ignored("Module:Warframes/data", "Warframes"),
            kitgun_combos: self.kitgun_combos.len(),
        }
    }
}

/// `value[name]` of a module whose value is an object of tables.
fn table<'a>(
    title: &str,
    value: &'a serde_json::Value,
    name: &str,
) -> Result<&'a serde_json::Value, DatagenError> {
    value.get(name).ok_or_else(|| DatagenError::Parse {
        file: title.into(),
        detail: format!("table {name} missing"),
    })
}

/// The object `value` without `key`.
fn without_key(value: &serde_json::Value, key: &str) -> serde_json::Value {
    let mut v = value.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove(key);
    }
    v
}

/// The records of a keyed table (`{ Name = {…}, … }`, or `{}` when empty), skipping `_IgnoreEntry = true` into
/// `ignored`.
fn keyed<T: DeserializeOwned>(
    title: &str,
    table_name: &str,
    value: &serde_json::Value,
    ignored: &mut Vec<IgnoredEntry>,
) -> Result<Vec<(Box<str>, T)>, DatagenError> {
    let obj = value.as_object().ok_or_else(|| DatagenError::Parse {
        file: title.into(),
        detail: format!(
            "{} is not a keyed table",
            if table_name.is_empty() {
                "the module value"
            } else {
                table_name
            }
        ),
    })?;
    let mut out = Vec::with_capacity(obj.len());
    for (key, v) in obj {
        if v.get("_IgnoreEntry").and_then(serde_json::Value::as_bool) == Some(true) {
            ignored.push(IgnoredEntry {
                module: title.into(),
                table: table_name.into(),
                key: key.as_str().into(),
            });
            continue;
        }
        out.push((
            key.as_str().into(),
            from_value(title, &format!("{table_name}[{key:?}]"), v)?,
        ));
    }
    Ok(out)
}

/// The records of a keyed table, ignored entries included (`Sets`, `DefaultUpgrades`, whose every entry carries
/// `_IgnoreEntry = true`).
fn keyed_all<T: DeserializeOwned>(
    title: &str,
    table_name: &str,
    value: &serde_json::Value,
) -> Result<BTreeMap<Box<str>, T>, DatagenError> {
    let obj = value.as_object().ok_or_else(|| DatagenError::Parse {
        file: title.into(),
        detail: format!("{table_name} is not a keyed table"),
    })?;
    obj.iter()
        .map(|(key, v)| {
            Ok((
                key.as_str().into(),
                from_value(title, &format!("{table_name}[{key:?}]"), v)?,
            ))
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::tests::{code_spans, pipeline_md, table_cell};

    /// Every module of the pipeline.md §11 row, in its order, and nothing it lists as not used.
    #[test]
    fn modules_are_those_of_pipeline_md_section_11() {
        let cell = table_cell(&pipeline_md(), "wiki modules");
        let (used, _not_used) = cell
            .split_once("Not used:")
            .expect("`Not used:` in the §11 wiki row");
        let doc: Vec<String> = code_spans(used)
            .into_iter()
            .map(|t| format!("Module:{t}"))
            .collect();
        assert_eq!(doc, WIKI_MODULES);
    }

    /// The fixture modules of `tests/fixtures/upstream/wiki/` (one per module of [`WIKI_MODULES`]).
    pub(crate) fn fixture_sources() -> Vec<WikiSource> {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/upstream/wiki");
        WIKI_MODULES
            .iter()
            .enumerate()
            .map(|(i, title)| {
                let path = dir.join(format!("{}.lua", title.replace([':', '/'], "_")));
                WikiSource {
                    title: (*title).into(),
                    revid: 100 + i as u32,
                    text: std::fs::read_to_string(&path)
                        .unwrap_or_else(|e| panic!("{}: {e}", path.display())),
                }
            })
            .collect()
    }

    /// Every fixture module converts in the sandbox and parses into the wire structs: typos, `math.huge`, empty and
    /// sparse tables, `_IgnoreEntry`, code at load (`addSharedCombos`), unknown-field counting.
    #[test]
    fn every_fixture_module_converts_and_parses() {
        let sources = fixture_sources();
        let mut report = Report::default();
        let r = WikiRecords::parse(&sources, &LuaLimits::default(), &mut report).unwrap();
        assert_eq!(r.modules.len(), WIKI_MODULES.len());
        assert_eq!(r.modules[0], (Box::from("Module:Arcane/data"), 125));
        let weapon = |key: &str| &r.weapons.iter().find(|e| &*e.key == key).unwrap().record;

        let acceltra = weapon("Acceltra");
        assert_eq!(
            acceltra.internal_name.as_deref(),
            Some("/Lotus/Weapons/Tenno/LongGuns/SapientPrimary/SapientPrimaryWeapon")
        );
        assert_eq!(acceltra.attacks.len(), 2);
        assert_eq!(acceltra.attacks[1].attack_parent_index, Some(1));
        assert_eq!(acceltra.attacks[1].damage["Puncture"], 35.2);
        assert_eq!(
            acceltra.attacks[1].falloff.as_ref().unwrap().reduction,
            Some(0.5)
        );
        assert_eq!(acceltra.attacks[0].shot_type, Some(ShotType::Projectile));
        let lanka = weapon("Lanka");
        assert_eq!(
            (lanka.attacks[0].fire_rate, lanka.attacks[0].punch_through),
            (Some(f64::INFINITY), Some(f64::INFINITY))
        );
        assert!(lanka.polarities.is_empty());
        let coda = weapon("Coda Bassocyst");
        assert_eq!(
            (coda.attacks[0].shot_type.clone(), coda.attacks[0].ammo_cost),
            (Some(ShotType::HitScan), Some(2.0))
        );
        let laser = weapon("Burst Laser");
        assert_eq!(&*laser.attacks[0].forced_procs, [Box::from("Electricity")]);
        assert_eq!(
            (laser.attacks[0].is_silent, laser.ammo_max),
            (Some(true), Some(f64::INFINITY))
        );
        assert_eq!(weapon("Furis").attacks[1].incarnon_charges, Some(280.0));
        assert_eq!(weapon("Nikana Prime").heavy_attack, Some(990.0));
        assert_eq!(
            r.kitgun_combos["Catchmoon-Arcroid-Gibber"].magazine,
            Some(9.0)
        );

        let gunner = &r
            .enemies
            .iter()
            .find(|e| &*e.key == "Heavy Gunner")
            .unwrap()
            .record;
        assert_eq!(
            (gunner.stats.eximus_shield, gunner.stats.base_level),
            (Some(150.0), Some(8.0))
        );
        assert_eq!(&*gunner.stats.multis, [Box::from("Head: 3.0x")]);
        let queens = &r
            .enemies
            .iter()
            .find(|e| &*e.key == "Grineer Queens")
            .unwrap()
            .record;
        assert_eq!(queens.stats, EnemyStats::default());
        assert_eq!(r.enemies.len(), 13);
        assert_eq!(r.enemies[0].module.as_ref(), "Module:Enemies/data/grineer");

        assert_eq!(
            r.damage_types.health["Grineer"].positives[0],
            TypePercent("Corrosive".into(), 50.0)
        );
        assert_eq!(
            r.damage_types.health["Shield"].bypass[1],
            Bypass::Percent(TypePercent("True".into(), 50.0))
        );
        assert_eq!(
            &*r.damage_types.types["Corrosive"].components,
            [Box::from("Electricity"), Box::from("Toxin")]
        );

        // `addSharedCombos` ran: the stance has the weapon type's Heavy, marked FromWeapon; the legend is not a stance.
        let scourge = &r.stances["Argent Scourge"];
        assert!(scourge.combos["Heavy"].from_weapon && scourge.conclave_only);
        assert_eq!(scourge.combos.len(), 8);
        assert_eq!(
            scourge.combos["Forward"].attacks[0].procs,
            [Vec::<Box<str>>::new(), vec![], vec![]]
        );
        assert_eq!(&*scourge.combos["Forward"].attacks[0].types[2], "Slam");
        assert!(r.stances["Polearm"].stanceless_stance);
        assert!(!r.stances.contains_key(stances::LEGEND_KEY));

        let chamber = &r.modular.kitgun_secondary.chamber["Catchmoon"];
        assert_eq!(chamber.damage["Gibber"]["Heat"], 119.0);
        assert_eq!(
            r.modular.kitgun_secondary.loader["Arcroid"]
                .magazine
                .as_deref(),
            Some("Med")
        );
        assert_eq!(
            r.modular.zaw.strike["Plague Keewar"].multi["TwoHanded"]["Base"],
            0.85
        );

        assert_eq!(r.mods["Serration"].incompatible.len(), 4);
        assert!(
            r.mods["Galvanized Chamber"]
                .description
                .as_deref()
                .unwrap()
                .contains("Stacks up to 5x")
        );
        assert!(
            r.mod_sets["Vigilante Set"].ignore_entry,
            "sets are kept although every one is flagged"
        );
        assert_eq!(r.default_upgrades.len(), 1);
        assert_eq!(
            &*r.item_compatibility["Hek"],
            "/Lotus/Weapons/Tenno/Shotgun/QuadShotgunBase"
        );
        assert_eq!(r.arcanes["Primary Merciless"].max_rank, Some(5));
        assert_eq!(
            &*r.warframes["Jade"].aura_polarity,
            [Box::from("Aura"), Box::from("Vazarin")]
        );
        assert_eq!(&*r.warframes["Rhino"].aura_polarity, [Box::from("Madurai")]);
        assert_eq!(r.archwings.len() + r.operators.len(), 2);
        assert_eq!(r.upgrade_types["WEAPON_FIRE_ITERATIONS"], 2);
        assert_eq!(r.enums["ArtifactPolarity"]["AP_ANY"], 9);

        let mut ignored: Vec<&str> = r.ignored.iter().map(|e| &*e.key).collect();
        ignored.sort_unstable();
        assert_eq!(ignored, ["Cannonade", "Excalibur", "Mk I Railgun"]);
        let c = r.counts();
        assert_eq!(
            (c.weapons, c.attacks, c.mods, c.warframes, c.stances),
            (9, 11, 3, 3, 2)
        );
        // The one field the fixtures add is counted; every known field is typed or listed.
        let expected: BTreeMap<Box<str>, BTreeMap<Box<str>, u32>> = [(
            "wiki:Weapon".into(),
            [("NewUpstreamField".into(), 1)].into(),
        )]
        .into();
        assert_eq!(report.unknown_fields, expected);
    }

    #[test]
    fn a_missing_module_or_a_bad_record_names_it() {
        let mut sources = fixture_sources();
        sources.retain(|s| &*s.title != "Module:Enum/data");
        let err = WikiRecords::parse(&sources, &LuaLimits::default(), &mut Report::default())
            .unwrap_err();
        assert!(
            matches!(&err, DatagenError::Parse { file, .. } if &**file == "Module:Enum/data"),
            "{err}"
        );
        let mut sources = fixture_sources();
        let mods = sources
            .iter_mut()
            .find(|s| &*s.title == "Module:Arcane/data")
            .unwrap();
        mods.text = "return { Arcanes = { X = { Name = 'X', MaxRank = 'five' } } }".into();
        let err = WikiRecords::parse(&sources, &LuaLimits::default(), &mut Report::default())
            .unwrap_err();
        assert!(
            matches!(&err, DatagenError::Parse { file, detail } if &**file == "Module:Arcane/data" && detail.contains("Arcanes[\"X\"]")),
            "{err}"
        );
    }

    #[test]
    fn cache_names_follow_pipeline_md() {
        assert_eq!(
            cache_file_name("Module:Weapons/data/primary", 123456),
            "Module_Weapons_data_primary@123456.lua"
        );
        assert!(pipeline_md().contains("wiki/Module_Weapons_data_primary@123456.lua"));
    }
}
