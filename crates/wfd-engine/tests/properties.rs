//! Property tests of testing.md §2.3 (owner T15c; T06 wrote the compile-level properties `incremental` and
//! `permutation`, T13 adds `quantization`, T15c the rest; CONTRACTS.md T06).
//!
//! - Incremental: `compile_build(b) == compile_build(b − x) + compile_pick(x)` bit for bit in the `StatVec`
//!   (domain-model.md §18: fixed-point sums are exact deltas; optimizer.md §5).
//! - Permutation: permuting the non-element slots of a build gives a bit-identical compiled build (I-4). The
//!   `CalcReport` form of the property needs the evaluators (T17); at L2 every number of the report is a function of
//!   the compiled build, so the compile-level property is its precondition.
//!
//! Fixed seeds (testing.md §2.3: fixed in CI). The scenarios use the mini fixture with the weapon record as its own
//! assembly and an unscaled enemy, because the engine's assembly (T13) and enemy scaling (T07) are not part of L0-L2's
//! contribution arithmetic.

use std::path::{Path, PathBuf};

use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};
use smallvec::SmallVec;
use wfd_engine::assemble::AssembledWeapon;
use wfd_engine::compile::scenario::compile_with;
use wfd_engine::enemy::{ScaledEnemy, ScaledEnemyExt};
use wfd_engine::{CompiledBuild, CompiledScenario, Engine, StatVec};
use wfd_model::{
    Build, Bundle, ComboType, ConditionMode, ConditionPolicy, DrClass, EnemyInstance, EvalSettings,
    EximusKind, FrameLoadout, Item, Layer, NameTable, Pick, Profile, Scenario, Slot, SquadAuras,
    Toggles, Variant, Weapon, WeaponItem,
};

macro_rules! read {
    ($t:ty, $p:expr) => {{
        let p: &Path = $p;
        let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str::<$t>(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }};
}

fn mini() -> Bundle {
    let d: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini");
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
    let mut files: Vec<PathBuf> = std::fs::read_dir(d.join("enemies"))
        .expect("enemies")
        .map(|e| e.expect("entry").path())
        .collect();
    files.sort();
    for p in files {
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

fn scenario(b: &Bundle, mode: ConditionMode) -> Scenario {
    let e = &b.enemies[0];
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

fn empty_build(w: &Weapon) -> Build {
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

fn enemy(b: &Bundle, s: &Scenario) -> ScaledEnemy {
    let e = &b.enemies[s.enemy.enemy.idx()];
    ScaledEnemy {
        enemy: e.id,
        level: s.enemy.level,
        faction: e.faction,
        pools: [0.0, e.shield, e.health],
        armor0: e.armor,
        phi: [[1.0; wfd_model::N_DT]; Layer::N],
        caps: [u8::MAX; wfd_model::N_ST],
        caps_og: [u8::MAX; wfd_model::N_ST],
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

fn compile(b: &Bundle, build: &Build, mode: ConditionMode) -> CompiledScenario {
    let w = &b.weapons[build.weapon.idx()];
    let s = scenario(b, mode);
    let aw = AssembledWeapon {
        id: w.id,
        weapon: w.clone(),
        progenitor: None,
        m_str: w.attacks.iter().map(|_| 1.0).collect(),
    };
    compile_with(b, build, &s, None, aw, enemy(b, &s)).expect("L0")
}

/// The Braton Prime and the rifle mods of the fixture whose contributions are plain sums (no static terms, no `max`
/// rows, no set): the items the exact-delta claim of domain-model.md §18 is about.
fn rifle_pool(b: &Bundle) -> (Weapon, Vec<(wfd_model::ItemId, u8, bool)>) {
    let w = b
        .weapons
        .iter()
        .find(|w| w.unique_name.as_str().ends_with("Rifle/BratonPrime"))
        .expect("Braton Prime")
        .clone();
    let names = [
        "Rifle/WeaponDamageAmountMod",
        "Rifle/WeaponFireIterationsMod",
        "Rifle/WeaponCritChanceMod",
        "Rifle/WeaponCritDamageMod",
        "Rifle/WeaponToxinDamageMod",
        "Rifle/WeaponElectricityDamageMod",
        "Rifle/Expert/PrimedWeaponFactionDamageGrineer",
        "Rifle/WeaponFireRateMod",
        "Rifle/WeaponImpactDamageMod",
        "Rifle/WeaponStatusChanceSPMod",
        "Rifle/WeaponStunChanceMod",
        "Rifle/RifleStatusDamageDuoMod",
    ];
    let pool = names
        .iter()
        .map(|n| {
            let it = b
                .items
                .iter()
                .find(|i| i.unique_name.as_str().ends_with(n))
                .unwrap_or_else(|| panic!("{n}"));
            let element = it
                .effects
                .iter()
                .any(|e| matches!(e.target, wfd_model::Target::Element(_)));
            (it.id, it.max_rank, element)
        })
        .collect();
    (w, pool)
}

fn mode_of(i: u8) -> ConditionMode {
    match i % 3 {
        0 => ConditionMode::AllMax,
        1 => ConditionMode::None,
        _ => ConditionMode::Simulated,
    }
}

fn config() -> Config {
    Config {
        cases: 64,
        rng_seed: RngSeed::Fixed(0x7006),
        failure_persistence: None,
        ..Config::default()
    }
}

/// A build from a choice of pool members (distinct items) in slots with ranks.
fn make(w: &Weapon, pool: &[(wfd_model::ItemId, u8, bool)], picks: &[(usize, u8)]) -> Build {
    let mut b = empty_build(w);
    let mut used = Vec::new();
    for (slot, &(i, r)) in picks.iter().enumerate().take(8) {
        let (id, max, _) = pool[i % pool.len()];
        if used.contains(&id) {
            continue;
        }
        used.push(id);
        b.r#gen[slot] = Slot::Mod {
            item: id,
            rank: r % (max + 1),
            params: SmallVec::new(),
        };
    }
    b
}

fn coeff_bits(cb: &CompiledBuild) -> Vec<Vec<(u16, u64, String)>> {
    cb.coeffs
        .iter()
        .map(|cs| {
            let mut v: Vec<(u16, u64, String)> = cs
                .iter()
                .map(|c| (c.slot, c.coef.to_bits(), format!("{:?}", c.vars)))
                .collect();
            v.sort();
            v
        })
        .collect()
}

proptest! {
    #![proptest_config(config())]

    /// testing.md §2.3 "Incremental": `compile_build(b) == compile_build(b − x) + compile_pick(x)` bit for bit in the
    /// `StatVec`, for every build attack.
    #[test]
    fn incremental_compile_equals_full_compile(
        picks in proptest::collection::vec((0usize..12, 0u8..11), 1..8),
        which in 0usize..8,
        mode in 0u8..3,
    ) {
        let b = mini();
        let (w, pool) = rifle_pool(&b);
        let full = make(&w, &pool, &picks);
        let filled: Vec<usize> = (0..8).filter(|i| full.r#gen[*i] != Slot::Empty).collect();
        let slot = filled[which % filled.len()];
        let Slot::Mod { item, rank, params } = full.r#gen[slot].clone() else { unreachable!() };
        let mut without = full.clone();
        without.r#gen[slot] = Slot::Empty;
        // One scenario for both builds (the calculator allocation of the full build covers the smaller one).
        let cs = compile(&b, &full, mode_of(mode));
        let e = Engine::new(&b);
        let cb_full = e.compile_build(&cs, &full).expect("L2 full");
        let cb_less = e.compile_build(&cs, &without).expect("L2 without x");
        let x = e.compile_pick(&cs, &Pick::Mod { item, rank, params });
        for (k, c) in x.per_attack.iter().enumerate() {
            prop_assert!(c.statics.is_empty() && c.max_entries.is_empty());
            let mut sum: StatVec = cb_less.sv[k];
            sum.add(c);
            prop_assert_eq!(sum, cb_full.sv[k]);
            // And the exact inverse.
            let mut back = cb_full.sv[k];
            back.sub(c);
            prop_assert_eq!(back, cb_less.sv[k]);
        }
    }

    /// testing.md §2.3 "Permutation" at L2: moving the non-element mods of a build between slots (element mods keep
    /// their positions) gives a bit-identical compiled build: stat vectors, element outcomes, coefficients (as a
    /// multiset), mechanics and conditions (I-4).
    #[test]
    fn permutation_of_non_element_slots_is_bit_identical(
        picks in proptest::collection::vec((0usize..12, 0u8..11), 1..8),
        perm_seed in any::<u64>(),
        mode in 0u8..3,
    ) {
        let b = mini();
        let (w, pool) = rifle_pool(&b);
        let base = make(&w, &pool, &picks);
        let element = |s: &Slot| match s {
            Slot::Mod { item, .. } => pool.iter().any(|p| p.0 == *item && p.2),
            _ => false,
        };
        let free: Vec<usize> = (0..8).filter(|i| !element(&base.r#gen[*i])).collect();
        let mut order = free.clone();
        // A deterministic shuffle of the non-element positions.
        let mut s = perm_seed;
        for i in (1..order.len()).rev() {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = (s >> 33) as usize % (i + 1);
            order.swap(i, j);
        }
        let mut moved = base.clone();
        for (from, to) in free.iter().zip(order.iter()) {
            moved.r#gen[*to] = base.r#gen[*from].clone();
        }
        let cs = compile(&b, &base, mode_of(mode));
        let e = Engine::new(&b);
        let a = e.compile_build(&cs, &base).expect("L2");
        let m = e.compile_build(&cs, &moved).expect("L2 permuted");
        prop_assert_eq!(&a.sv, &m.sv);
        prop_assert_eq!(&a.elements, &m.elements);
        prop_assert_eq!(coeff_bits(&a), coeff_bits(&m));
        prop_assert_eq!(&a.conditions, &m.conditions);
        prop_assert_eq!(a.mechanics.iter().map(|x| x.insts.len()).collect::<Vec<_>>(),
                        m.mechanics.iter().map(|x| x.insts.len()).collect::<Vec<_>>());
    }
}
