//! Test support of the compile levels (unit tests only): the mini fixture bundle (T03, `data/fixtures/mini/`) read
//! through serde as `wfd-model`'s fixture test does, and scenarios compiled with an unscaled stand-in for the enemy
//! side (T07) and the weapon record as its own assembly (T13), which L0-L2 need only for the faction, flags,
//! immunities and the attack records.

use std::path::{Path, PathBuf};

use smallvec::SmallVec;
use wfd_model::{
    Build, Bundle, Caster, ComboType, ConditionMode, ConditionPolicy, DrClass, EnemyInstance,
    EvalSettings, EximusKind, FrameLoadout, Item, ItemId, Layer, NameTable, ParamKey, ParamValue,
    Profile, Scenario, Slot, SquadAuras, Toggles, Variant, Weapon, WeaponItem,
};

use crate::assemble::AssembledWeapon;
use crate::compile::scenario::{CompiledScenario, compile_with};
use crate::enemy::{ScaledEnemy, ScaledEnemyExt};
use crate::ev::ObjectiveSpec;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini")
}

macro_rules! read {
    ($t:ty, $p:expr) => {{
        let p: &Path = $p;
        let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str::<$t>(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }};
}

fn json_files(d: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(d)
        .map(|rd| {
            rd.map(|e| e.expect("dir entry").path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The mini bundle (base files only; T06 adds no extension file).
pub fn mini() -> Bundle {
    let d = dir();
    let mut weapons = Vec::new();
    for f in [
        "primary",
        "secondary",
        "melee",
        "archgun",
        "archmelee",
        "exalted",
        "companion",
        "modular",
    ] {
        weapons.extend(read!(Vec<Weapon>, &d.join(format!("weapons/{f}.json"))));
    }
    let mut items = Vec::new();
    for f in [
        "weapon_mod",
        "weapon_arcane",
        "frame_mod",
        "aura",
        "frame_arcane",
        "shard",
        "stance",
        "incarnon",
        "buff",
        "custom",
    ] {
        items.extend(read!(Vec<Item>, &d.join(format!("items/{f}.json"))));
    }
    let mut enemies = Vec::new();
    for p in json_files(&d.join("enemies")) {
        enemies.extend(read!(Vec<wfd_model::Enemy>, &p));
    }
    Bundle {
        manifest: read!(wfd_model::Manifest, &d.join("manifest.json")),
        weapons,
        items,
        sets: read!(Vec<wfd_model::SetDef>, &d.join("sets.json")),
        stances: read!(Vec<wfd_model::Stance>, &d.join("stances.json")),
        modular: read!(wfd_model::ModularTables, &d.join("modular.json")),
        combo_tables: read!(Vec<wfd_model::ComboTable>, &d.join("combo_tables.json")),
        frames: read!(Vec<wfd_model::Frame>, &d.join("frames.json")),
        enemies,
        rules: read!(wfd_model::Rules, &d.join("rules.json")),
        names: NameTable::default(),
        stable_keys: read!(
            Vec<(wfd_model::StableKey, wfd_model::UniqueName)>,
            &d.join("stable_keys.json")
        ),
        retired_keys: Vec::new(),
    }
}

/// The item whose uniqueName ends with `suffix`.
pub fn item<'b>(b: &'b Bundle, suffix: &str) -> &'b Item {
    b.items
        .iter()
        .find(|i| i.unique_name.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("no fixture item {suffix}"))
}

/// The id of the item whose uniqueName ends with `suffix`.
pub fn id(b: &Bundle, suffix: &str) -> ItemId {
    item(b, suffix).id
}

/// The weapon whose uniqueName ends with `suffix`.
pub fn weapon<'b>(b: &'b Bundle, suffix: &str) -> &'b Weapon {
    b.weapons
        .iter()
        .find(|w| w.unique_name.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("no fixture weapon {suffix}"))
}

/// An empty build of a weapon.
pub fn build(w: &Weapon) -> Build {
    Build {
        weapon: w.id,
        item: WeaponItem {
            rank: 30,
            catalyst: true,
            capacity_override: None,
            polarities: Default::default(),
        },
        variant: Variant::default(),
        r#gen: Default::default(),
        exilus: Slot::Empty,
        stance: None,
        stance_rank: None,
        combo: ComboType::Neutral,
        arcanes: [None, None],
        genesis_installed: false,
        incarnon: [None; 4],
        frame: FrameLoadout::default(),
        companion_set_mods: SmallVec::new(),
        companion_kind: Default::default(),
    }
}

/// A mod in a slot at a rank.
pub fn put(build: &mut Build, slot: usize, item: ItemId, rank: u8) {
    build.r#gen[slot] = Slot::Mod {
        item,
        rank,
        params: SmallVec::new(),
    };
}

/// A scenario against the enemy whose uniqueName ends with `enemy`, in mode `mode`.
pub fn scenario(b: &Bundle, enemy: &str, mode: ConditionMode) -> Scenario {
    let e = b
        .enemies
        .iter()
        .find(|e| e.unique_name.as_str().ends_with(enemy))
        .unwrap_or_else(|| panic!("no fixture enemy {enemy}"));
    Scenario {
        enemy: EnemyInstance {
            enemy: e.id,
            level: e.base_level,
            steel_path: false,
            eximus: false,
            party: 1,
            mission: None,
            context_overguard: false,
            eximus_kind: EximusKind::default(),
            armor_hydroid: false,
            squad_cp: SquadAuras::default(),
            squad_shield_disruption: SquadAuras::default(),
            shield_strips: Vec::new(),
            flat_strip_rate: 0.0,
            aura_guardian: false,
            aura_prosecutor: Vec::new(),
            shield_removed_externally: false,
            pt_shield_type: None,
        },
        toggles: Toggles::default(),
        buffs: SmallVec::new(),
        custom: SmallVec::new(),
        conditions: ConditionPolicy {
            mode,
            overrides: Default::default(),
        },
        eval: EvalSettings::default(),
        profile: Profile::Game,
    }
}

/// A buff of the scenario with a `value` parameter (none when `value` is `None`).
pub fn buff(s: &mut Scenario, item: ItemId, value: Option<f64>, caster: Caster) {
    let mut params = SmallVec::new();
    if let Some(v) = value {
        params.push((ParamKey::new("value"), ParamValue::Num(v)));
    }
    s.buffs.push(wfd_model::BuffInstance {
        item,
        params,
        caster,
    });
}

/// The enemy record unscaled: faction, flags and immunities as recorded, no parts (T-03 from the toggles).
pub fn stub_enemy(b: &Bundle, s: &Scenario) -> ScaledEnemy {
    let e = &b.enemies[s.enemy.enemy.idx()];
    ScaledEnemy {
        enemy: e.id,
        level: s.enemy.level,
        faction: e.faction,
        pools: [0.0, e.shield, e.health],
        armor0: e.armor,
        phi: [[1.0; wfd_model::N_DT]; Layer::N],
        caps: [crate::status::rules::CAP_UNBOUNDED; wfd_model::N_ST],
        caps_og: [crate::status::rules::CAP_UNBOUNDED; wfd_model::N_ST],
        immune: e.immune,
        shield_bypass: Default::default(),
        dr: [1.0; Layer::N],
        status_dr: 0.0,
        dr_class: DrClass::default(),
        dr_class_og: DrClass::default(),
        attenuation: None,
        special_dr: None,
        unique_dr: false,
        flags: e.flags,
        guardian_aura: false,
        parts: SmallVec::new(),
        is_object: false,
        shield_regen_possible: false,
        ext: ScaledEnemyExt::default(),
    }
}

/// The weapon record as its own assembly (no modular parts, no progenitor, m_str = 1).
pub fn stub_weapon(b: &Bundle, build: &Build) -> AssembledWeapon {
    let w = &b.weapons[build.weapon.idx()];
    AssembledWeapon {
        id: w.id,
        weapon: w.clone(),
        progenitor: None,
        m_str: w.attacks.iter().map(|_| 1.0).collect(),
    }
}

/// L0 with the stand-ins.
pub fn cs(b: &Bundle, build: &Build, s: &Scenario) -> CompiledScenario {
    compile_with(b, build, s, None, stub_weapon(b, build), stub_enemy(b, s)).expect("L0 compiles")
}

/// L0 with an objective.
pub fn cs_obj(b: &Bundle, build: &Build, s: &Scenario, o: &ObjectiveSpec) -> CompiledScenario {
    compile_with(
        b,
        build,
        s,
        Some(o),
        stub_weapon(b, build),
        stub_enemy(b, s),
    )
    .expect("L0 compiles")
}
