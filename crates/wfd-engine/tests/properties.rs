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

/// The rules table of the mini fixture (quantization reads no rule; the stage context needs one).
fn mini_rules() -> wfd_model::Rules {
    let d: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini");
    read!(wfd_model::Rules, &d.join("rules.json"))
}

proptest! {
    #![proptest_config(config())]

    /// testing.md §2.3 "Quantization" (T13): 00 E-3 / 01 E-1.10 puts every q_t on the 1/32 grid within half a step
    /// of r_t, keeps its sign (0 stays 0), rounds exact ties away from zero, is idempotent and monotone in r_t, and a
    /// uniform scale of the base (an Incarnon flat under the proportional split, a stance multiplier S_j) leaves q
    /// unchanged because r_t is a ratio (TV-01-14, TV-01-26).
    #[test]
    // Exact comparisons are intended: q_t lies on the 1/32 grid, which f64 holds exactly.
    #[allow(clippy::float_cmp)]
    fn quantization_is_the_1_32_grid(
        r in proptest::collection::vec(-4.0f64..8.0, wfd_model::N_DT),
        tie in -64i32..256,
        scale in 0.5f64..4.0,
        b in proptest::collection::vec(0.0f64..200.0, 3),
    ) {
        let rules = mini_rules();
        let ctx = wfd_engine::StageCtx::new(&rules, wfd_model::CompatFlags::empty());
        let mut rv = [0.0; wfd_model::N_DT];
        rv.copy_from_slice(&r);
        rv[0] = 0.0;
        let q = wfd_engine::quantize(&ctx, &rv);
        for (x, y) in rv.iter().zip(q.iter()) {
            prop_assert!((x - y).abs() <= 0.5 / 32.0 + 1e-15, "{x} → {y}");
            prop_assert_eq!((y * 32.0).fract(), 0.0);
            prop_assert!(x.signum() == y.signum() || *y == 0.0);
        }
        prop_assert_eq!(q[0], 0.0);
        // idempotent
        prop_assert_eq!(wfd_engine::quantize(&ctx, &q), q);
        // monotone per type
        let mut up = rv;
        for x in up.iter_mut() { *x += 1.0 / 64.0; }
        let qu = wfd_engine::quantize(&ctx, &up);
        for (a, b) in q.iter().zip(qu.iter()) { prop_assert!(b >= a); }
        // exact ties k + 0.5 (on the 1/32 grid) round away from zero
        let t = (f64::from(tie) + 0.5) / 32.0;
        let mut tv = [0.0; wfd_model::N_DT];
        tv[1] = t;
        tv[2] = -t;
        let qt = wfd_engine::quantize(&ctx, &tv);
        let away = (f64::from(tie).abs() + if tie >= 0 { 1.0 } else { 0.0 }) / 32.0;
        prop_assert_eq!(qt[1].abs(), away);
        prop_assert_eq!(qt[2], -qt[1]);
        // a uniform base scale leaves the composition ratios and so q unchanged (E-1.9 shares are ratios)
        let mut base = [0.0; wfd_model::N_DT];
        base[0] = b[0]; base[1] = b[1]; base[2] = b[2] + 1.0;
        let total: f64 = base.iter().sum();
        let bv = |k: f64| wfd_engine::BaseVector {
            b: base.map(|x| x * k),
            total: total * k,
            b_ref: total * k,
            x: [0.0; wfd_model::N_DT],
        };
        let sv = wfd_engine::StatVec::ZERO.to_f64();
        let el = wfd_engine::ElemOutcome::default();
        let tw = wfd_engine::TargetWeakness::default();
        let r1 = wfd_engine::ratios(&ctx, &bv(1.0), &sv, [0.0; 3], &el, &[], &tw);
        let r2 = wfd_engine::ratios(&ctx, &bv(scale), &sv, [0.0; 3], &el, &[], &tw);
        let q1 = wfd_engine::quantize(&ctx, &r1);
        let q2 = wfd_engine::quantize(&ctx, &r2);
        // The shares B'_t·k / (B'·k) equal B'_t / B' up to the f64 rounding of the products (a few ulps), so q is
        // identical except where r·32 sits within that rounding of a tie k + 0.5.
        for (x, y) in r1.iter().zip(r2.iter()) { prop_assert!((x - y).abs() <= 1e-12 * x.abs().max(1.0), "{x} vs {y}"); }
        for ((a, b), x) in q1.iter().zip(q2.iter()).zip(r1.iter()) {
            let near_tie = ((x.abs() * 32.0).fract() - 0.5).abs() < 1e-9;
            if !near_tie { prop_assert_eq!(a, b, "r {}", x); }
        }
        // A power-of-two scale is exact in binary: the same ratios and the same q, bit for bit.
        let r4 = wfd_engine::ratios(&ctx, &bv(4.0), &sv, [0.0; 3], &el, &[], &tw);
        prop_assert_eq!(r4, r1);
        prop_assert_eq!(wfd_engine::quantize(&ctx, &r4), q1);
        prop_assert!((q1.iter().sum::<f64>() - 1.0).abs() <= 3.0 / 64.0);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Evaluation properties (T15c): monotone, bound, fast_error (testing.md §2.3; optimizer.md §4)

use wfd_engine::ev::opt_kernel::{Fidelity, Kernel, ObjectiveSpec, Workspace};
use wfd_engine::ev::window_fast::FastPlan;
use wfd_engine::{BuildPoint, EvalUnit, Metric, Score};
use wfd_model::{Monotone, StatKey, StatusType, View};

/// A scenario fixture of `data/fixtures/scenarios/` compiled to L2 on the mini fixture with the window and the TTK
/// horizon given (shorter than the defaults: the walks run in debug builds).
struct EvCase {
    gd: wfd_data::GameData,
    cs: CompiledScenario,
    cb: CompiledBuild,
}

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn mini_game_data() -> wfd_data::GameData {
    wfd_data::GameData::from_json_dir(&fixture_root().join("data/fixtures/mini"))
        .expect("mini fixture")
}

/// The resolved build and scenario of a scenario file with the window and TTK horizon given.
fn resolved(gd: &wfd_data::GameData, file: &str, window: f64, ttk: f64) -> (Build, Scenario) {
    let inp: wfd_model::CalcInput = read!(wfd_model::CalcInput, &fixture_root().join(file));
    let (mut r, _) = gd.resolve(&inp).expect("the scenario resolves");
    r.scenario.eval.window_s = window;
    r.scenario.eval.ttk_horizon_s = ttk;
    (r.build, r.scenario)
}

fn compiled_case(gd: wfd_data::GameData, b: &Build, s: &Scenario) -> EvCase {
    let e = Engine::new(gd.bundle());
    let cs = e.compile_scenario(b, s, None).expect("L0");
    let cb = e.compile_build(&cs, b).expect("L2");
    EvCase { gd, cs, cb }
}

fn ev_case(file: &str, window: f64, ttk: f64) -> EvCase {
    let gd = mini_game_data();
    let (b, s) = resolved(&gd, file, window, ttk);
    compiled_case(gd, &b, &s)
}

/// The scenarios of the fixture with one ranged or melee objective attack each: a rifle (Braton Prime, the 00 §3.8
/// example), a shotgun (Kohm, spool and pellet spool), a status rifle (Gorgon on stripped, Viral-primed Heavy Gunner), a
/// pistol (Furis Incarnon at level 1000), a sniper (Rubico on an overguarded Eximus), a beam (Amprex), a melee
/// weapon (Nikana Prime) and a launcher-like Toxin shotgun (Kuva Karak).
const SCENARIOS: &[&str] = &[
    "data/fixtures/scenarios/braton_prime_lancer_l100_sp.json",
    "data/fixtures/scenarios/kohm_lancer_l100_sp.json",
    "data/fixtures/scenarios/gorgon_heavy_gunner_l150_strip_viral.json",
    "data/fixtures/scenarios/furis_incarnon_corrupted_heavy_gunner_l1000_sp.json",
    "data/fixtures/scenarios/rubico_eximus_heavy_gunner_l58_overguard.json",
    "data/fixtures/scenarios/amprex_elite_crewman_l200_sp.json",
    "data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json",
    "data/fixtures/scenarios/kuva_karak_toxin_kuva_trokarian_l100.json",
];

/// The case of index `which`: the eight [`SCENARIOS`], then (index 8) [`band2_case`].
fn case_of(which: usize, window: f64, ttk: f64) -> EvCase {
    match which % (SCENARIOS.len() + 1) {
        i if i < SCENARIOS.len() => ev_case(SCENARIOS[i], window, ttk),
        _ => band2_case(window, ttk),
    }
}

/// A target no build kills (E-8.26 band 2, "never"): the 00 §3.8 Braton against the Lancer given an overguard of 10⁶
/// that takes every type and a shield of 2000 that takes none and lets no type through (φ_SH = 0, no bypass types):
/// the overguard depletes at a rate that grows with the build, then a positive pool with zero rate is left (E-8.21: T_EV
/// = +∞). The band-2 primary, the removed fraction of OG + SH + HP, then differs between builds.
fn band2_case(window: f64, ttk: f64) -> EvCase {
    let mut case = ev_case(SCENARIOS[0], window, ttk);
    let en = &mut case.cs.enemy;
    en.pools[Layer::OG.index()] = 1.0e6;
    en.pools[Layer::SH.index()] = 2000.0;
    en.phi[Layer::OG.index()] = [1.0; wfd_model::N_DT];
    en.phi[Layer::SH.index()] = [0.0; wfd_model::N_DT];
    en.dr[Layer::OG.index()] = 1.0;
    en.shield_bypass = wfd_model::DamageTypeSet::empty();
    case
}

/// A reader of `tests/monotone_readers.rs` (testing.md §2.3) in a fixture scenario: random builds rarely draw one, so
/// the evaluation properties draw them explicitly.
struct ReaderSpec {
    scenario: &'static str,
    /// The item's unique-name suffix.
    item: &'static str,
    /// In arcane slot 0, else in general slot 7.
    arcane: bool,
    /// The reader's own mode (its reader is dynamic only there; the properties also draw `all_max`).
    mode: ConditionMode,
    /// T-43 external statuses.
    externals: &'static [(StatusType, u8)],
}

const READERS: &[ReaderSpec] = &[
    ReaderSpec {
        scenario: SCENARIOS[0],
        item: "phenmor/devouring_attrition",
        arcane: false,
        mode: ConditionMode::AllMax,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[0],
        item: "laetum/overwhelming_attrition",
        arcane: false,
        mode: ConditionMode::Simulated,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[6],
        item: "Offensive/ReplayLightCritHits",
        arcane: true,
        mode: ConditionMode::AllMax,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[3],
        item: "Offensive/SecondaryCritOnHit",
        arcane: true,
        mode: ConditionMode::AllMax,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[3],
        item: "furis/prelude_of_might",
        arcane: false,
        mode: ConditionMode::AllMax,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[0],
        item: "phenmor/spiteful_defilement",
        arcane: false,
        mode: ConditionMode::Simulated,
        externals: &[(StatusType::MAG, 1), (StatusType::IMP, 1)],
    },
    ReaderSpec {
        scenario: SCENARIOS[4],
        item: "Rifle/EventSniperReloadDamageMod",
        arcane: false,
        mode: ConditionMode::AllMax,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[3],
        item: "Sets/Synth/PistolSynthChargeMod",
        arcane: false,
        mode: ConditionMode::AllMax,
        externals: &[],
    },
    ReaderSpec {
        scenario: SCENARIOS[0],
        item: "Offensive/PrimaryDamagePerAmmoOnReload",
        arcane: true,
        mode: ConditionMode::Simulated,
        externals: &[],
    },
];

/// The reader's case: the scenario's build without its own mods, arcanes and Incarnon perks (as in
/// `tests/monotone_readers.rs`) holding the reader, in `mode` (`None`: the reader's own).
fn reader_case(r: &ReaderSpec, mode: Option<ConditionMode>, window: f64, ttk: f64) -> EvCase {
    let gd = mini_game_data();
    let (mut b, mut s) = resolved(&gd, r.scenario, window, ttk);
    s.conditions.mode = mode.unwrap_or(r.mode);
    for (st, n) in r.externals {
        s.toggles.external_statuses.insert(*st, *n);
    }
    b.r#gen = Default::default();
    b.arcanes = [None, None];
    b.incarnon = [None; 4];
    let it = gd
        .bundle()
        .items
        .iter()
        .find(|i| i.unique_name.as_str().ends_with(r.item))
        .unwrap_or_else(|| panic!("{}", r.item));
    let pick = (it.id, it.max_rank);
    if r.arcane {
        b.arcanes[0] = Some(pick);
    } else {
        b.r#gen[7] = Slot::Mod {
            item: pick.0,
            rank: pick.1,
            params: SmallVec::new(),
        };
    }
    compiled_case(gd, &b, &s)
}

/// The `Inc` slots the random builds move (domain-model.md §10 registry: each `Inc` with its formula's justification).
const INC_SLOTS: &[StatKey] = &[
    StatKey::BaseDmg,
    StatKey::Faction,
    StatKey::CcRel,
    StatKey::CdRel,
    StatKey::ScRel,
    StatKey::Multishot,
    StatKey::StatusDur,
    StatKey::FireRate,
];

fn objective(metric: Metric, view: View, cb: &CompiledBuild, window: f64) -> ObjectiveSpec {
    ObjectiveSpec {
        metric,
        view,
        units: smallvec::smallvec![(
            EvalUnit {
                attacks: smallvec::smallvec![cb.attacks[0]],
                combined: false,
            },
            1.0
        )],
        window,
    }
}

/// The build's stat vectors with `adds` (slot, value) added to the objective attack's (k = 0), each slot only when the
/// scenario classes it `Inc`.
fn moved(case: &EvCase, adds: &[(StatKey, f64)]) -> Vec<StatVec> {
    let mut sv = case.cb.sv.to_vec();
    for (k, v) in adds {
        if case.cs.slot_class[k.index()] == Monotone::Inc {
            sv[0].0[k.index()] += wfd_engine::stats::to_fixed(*v);
        }
    }
    sv
}

fn point<'p>(case: &'p EvCase, sv: &'p [StatVec]) -> BuildPoint<'p> {
    BuildPoint {
        sv,
        ..case.cb.point()
    }
}

/// `a ≥ b` in the [`Score`] order up to a relative 1e-9 of the primary (floating sums in different orders).
fn at_least(a: Score, b: Score) -> bool {
    if a.band != b.band {
        return a.band < b.band;
    }
    a.primary >= b.primary - 1e-9 * b.primary.abs().max(1.0)
}

/// The metrics and fidelities the monotonicity property checks: dps_window at WindowExact and WindowFast, the steady
/// metrics (Steady), the hit metrics, and both TTK metrics on the layered view.
const METRICS: &[(Metric, Fidelity)] = &[
    (Metric::DpsWindow, Fidelity::WindowExact),
    (Metric::DpsWindow, Fidelity::WindowFast),
    (Metric::DpsBurst, Fidelity::Steady),
    (Metric::DpsSustained, Fidelity::Steady),
    (Metric::HitFresh, Fidelity::Steady),
    (Metric::HitInfight, Fidelity::Steady),
    (Metric::Ttk, Fidelity::WindowExact),
    (Metric::TtkNoarmor, Fidelity::WindowExact),
];

/// Every metric of 08 §10 the kernel scores (the bound property: `Kernel::bound` has no fidelity).
const BOUND_METRICS: &[Metric] = &[
    Metric::DpsWindow,
    Metric::DpsBurst,
    Metric::DpsSustained,
    Metric::HitFresh,
    Metric::HitInfight,
    Metric::Ttk,
    Metric::TtkNoarmor,
];

fn ev_config(cases: u32) -> Config {
    Config {
        cases,
        rng_seed: RngSeed::Fixed(0x715C),
        failure_persistence: None,
        ..Config::default()
    }
}

fn view_of(m: Metric, case: &EvCase) -> View {
    if matches!(m, Metric::Ttk | Metric::TtkNoarmor) {
        View::Layered
    } else if case.cs.enemy.armor0 > 0.0 {
        View::Armor
    } else {
        View::Health
    }
}

/// `Kernel::bound(upper) ≥ Kernel::score(y, WindowExact)` for the completion `y` = base adds and the relaxed point
/// `upper` = base + relax adds (`Inc` slots only), on `metric`.
fn check_bound(
    case: &EvCase,
    base: &[(usize, f64)],
    relax: &[(usize, f64)],
    metric: Metric,
) -> Result<(), TestCaseError> {
    let adds: Vec<(StatKey, f64)> = base
        .iter()
        .map(|(i, v)| (INC_SLOTS[*i % INC_SLOTS.len()], *v))
        .collect();
    let y = moved(case, &adds);
    let mut more = adds.clone();
    more.extend(
        relax
            .iter()
            .map(|(i, v)| (INC_SLOTS[*i % INC_SLOTS.len()], *v)),
    );
    let upper = moved(case, &more);
    let o = objective(metric, view_of(metric, case), &case.cb, case.cs.window);
    let e = Engine::new(case.gd.bundle());
    let k = e.kernel(&case.cs, &o);
    let mut ws = Workspace::new();
    let b = k.bound(&point(case, &upper), &mut ws);
    let s = k.score(&point(case, &y), Fidelity::WindowExact, &mut ws);
    prop_assert!(ws.check().is_ok());
    prop_assert!(b >= s, "{metric:?}: bound {b:?} < score {s:?}");
    // The bound of the point itself (relax = 0) dominates its own exact score (engine.md §7.2 "Bound ≥ WindowExact").
    let s_up = k.score(&point(case, &upper), Fidelity::WindowExact, &mut ws);
    prop_assert!(ws.check().is_ok());
    prop_assert!(
        at_least(b, s_up),
        "{metric:?}: bound {b:?} < own score {s_up:?}"
    );
    Ok(())
}

/// The relative `WindowFast` error of a build of `case` (0 when `WindowExact` is 0 and `WindowFast` too) and whether
/// `WindowFast` covers the unit (else it walks `WindowExact` and the scores are equal).
fn fast_error(case: &EvCase, adds: &[(StatKey, f64)], ws: &mut Workspace) -> (f64, bool) {
    let sv = moved(case, adds);
    let view = view_of(Metric::DpsWindow, case);
    let o = objective(Metric::DpsWindow, view, &case.cb, case.cs.window);
    let e = Engine::new(case.gd.bundle());
    let k = e.kernel(&case.cs, &o);
    let x = point(case, &sv);
    let ex = k.score(&x, Fidelity::WindowExact, ws).primary;
    let fa = k.score(&x, Fidelity::WindowFast, ws).primary;
    let p = k
        .prepare(&x, &k.statics().units[0][0], ws)
        .expect("prepared");
    let covered = FastPlan::new(&p, case.cs.window).is_some();
    assert!(ws.check().is_ok());
    if !covered {
        assert_eq!(
            fa.to_bits(),
            ex.to_bits(),
            "not covered: WindowFast is WindowExact"
        );
    }
    let err = if ex > 0.0 {
        (fa - ex).abs() / ex
    } else {
        fa.abs()
    };
    (err, covered)
}

/// The scenarios WindowFast covers (one ranged root with more than 64 shots in 20 s): rifle, shotgun (the Kohm's 66
/// shots), status rifle, pistol, beam, Toxin shotgun. The Rubico (sniper combo) and the Nikana (melee) walk
/// `WindowExact` ([`fast_error`] asserts it).
const FAST_COVERED: &[usize] = &[0, 1, 2, 3, 5, 7];

proptest! {
    #![proptest_config(ev_config(32))]

    /// testing.md §2.3 "Monotonicity": increasing an `Inc` slot of the compiled scenario never lowers the `Steady`,
    /// `WindowFast` or `WindowExact` score of any metric (optimizer.md §4 property 1), on random builds (random
    /// increases of the `Inc` slots of the fixture's builds) of every scenario, the band-2 target included.
    #[test]
    fn monotone_scores_in_inc_slots(
        which in 0usize..9,
        base in proptest::collection::vec((0usize..8, 0.0f64..1.5), 0..4),
        slot in 0usize..8,
        up in 0.05f64..1.0,
        metric in 0usize..8,
    ) {
        let case = case_of(which, 8.0, 12.0);
        let k_slot = INC_SLOTS[slot % INC_SLOTS.len()];
        prop_assume!(case.cs.slot_class[k_slot.index()] == Monotone::Inc);
        let adds: Vec<(StatKey, f64)> = base.iter().map(|(i, v)| (INC_SLOTS[*i % INC_SLOTS.len()], *v)).collect();
        let lo = moved(&case, &adds);
        let mut more = adds.clone();
        more.push((k_slot, up));
        let hi = moved(&case, &more);
        let (m, fid) = METRICS[metric % METRICS.len()];
        let o = objective(m, view_of(m, &case), &case.cb, case.cs.window);
        let e = Engine::new(case.gd.bundle());
        let k: Kernel = e.kernel(&case.cs, &o);
        let mut ws = Workspace::new();
        let s_lo = k.score(&point(&case, &lo), fid, &mut ws);
        let s_hi = k.score(&point(&case, &hi), fid, &mut ws);
        prop_assert!(ws.check().is_ok());
        prop_assert!(at_least(s_hi, s_lo), "{m:?} {fid:?} {k_slot:?} +{up}: {s_hi:?} < {s_lo:?}");
    }

    /// testing.md §2.3 "Bound validity": for a random completion y and a relaxed point whose `Inc` slots are ≥ y's
    /// (the branch-and-bound node `S + TOP`, optimizer.md §5.2), `Kernel::bound(relaxed) ≥ score(y, WindowExact)` in
    /// the `Score` order, for every metric (TTK and `ttk_noarmor` across bands: the band-2 target is case 8).
    #[test]
    fn bound_dominates_every_completion(
        which in 0usize..9,
        base in proptest::collection::vec((0usize..8, 0.0f64..1.5), 0..4),
        relax in proptest::collection::vec((0usize..8, 0.0f64..1.0), 0..4),
        metric in 0usize..7,
    ) {
        let case = case_of(which, 8.0, 12.0);
        check_bound(&case, &base, &relax, BOUND_METRICS[metric % BOUND_METRICS.len()])?;
    }

}

proptest! {
    #![proptest_config(ev_config(128))]

    /// "Bound validity" with the readers of testing.md §2.3 (`tests/monotone_readers.rs`), in each reader's own mode,
    /// `all_max` and `simulated`: the window envelope must not be taken where a reader falls as the state rises
    /// (engine.md §7.2; `ev::bound::state_monotone`), and the relaxed score bounds where the reader's slots are
    /// `Unknown` (equal in the completion). Half the cases draw `dps_window` (the only metric with an envelope of its
    /// own), the other half every metric.
    #[test]
    fn bound_dominates_every_completion_with_readers(
        reader in 0usize..9,
        mode in 0usize..3,
        base in proptest::collection::vec((0usize..8, 0.0f64..1.5), 0..4),
        relax in proptest::collection::vec((0usize..8, 0.0f64..1.0), 0..4),
        metric in 0usize..14,
    ) {
        let r = &READERS[reader % READERS.len()];
        let mode = [None, Some(ConditionMode::AllMax), Some(ConditionMode::Simulated)][mode % 3];
        let case = reader_case(r, mode, 8.0, 12.0);
        let m = BOUND_METRICS.get(metric).copied().unwrap_or(Metric::DpsWindow);
        check_bound(&case, &base, &relax, m)?;
    }
}

proptest! {
    #![proptest_config(ev_config(160))]

    /// testing.md §2.3 "Fast error": |WindowFast − WindowExact| / WindowExact ≤ ε = 0.5 % per weapon class on random
    /// builds (engine.md §7.2), at the default 20 s window where the plans have more than 64 shots: the six covered
    /// classes, about 27 builds each (the 10,000 per class of engine.md §7.2 are `fast_error_corpus_10000_per_class`,
    /// run with `--ignored` in release).
    #[test]
    fn fast_error_within_the_budget(
        which in 0usize..6,
        base in proptest::collection::vec((0usize..8, 0.0f64..1.5), 0..5),
    ) {
        let s = FAST_COVERED[which % FAST_COVERED.len()];
        let case = ev_case(SCENARIOS[s], 20.0, 20.0);
        let adds: Vec<(StatKey, f64)> = base.iter().map(|(i, v)| (INC_SLOTS[*i % INC_SLOTS.len()], *v)).collect();
        let mut ws = Workspace::new();
        let (err, covered) = fast_error(&case, &adds, &mut ws);
        prop_assert!(covered, "{}: WindowFast covers the class", SCENARIOS[s]);
        prop_assert!(err <= wfd_engine::spec_constants::FAST_ERROR_EPS, "{}: {err}", SCENARIOS[s]);
    }
}

#[test]
fn fast_error_uncovered_classes_walk_window_exact() {
    // The classes WindowFast does not cover (sniper combo, melee) take WindowExact: zero error by construction, asserted
    // bit for bit (engine.md §7.2 "classes over budget fall back to WindowExact").
    for s in [4, 6] {
        let case = ev_case(SCENARIOS[s], 20.0, 20.0);
        let mut ws = Workspace::new();
        let (err, covered) = fast_error(&case, &[], &mut ws);
        assert!(!covered, "{}", SCENARIOS[s]);
        assert_eq!(err.to_bits(), 0.0f64.to_bits(), "{}: {err}", SCENARIOS[s]);
    }
}

#[test]
fn bound_band2_case_is_never_killed_and_the_build_moves_its_primary() {
    // The bound property draws case 8 for TTK band 2 (E-8.26): every build is band 2 there, and the removed fraction
    // (the band-2 primary) grows with the build.
    let case = band2_case(8.0, 12.0);
    let e = Engine::new(case.gd.bundle());
    for m in [Metric::Ttk, Metric::TtkNoarmor] {
        let o = objective(m, View::Layered, &case.cb, case.cs.window);
        let k = e.kernel(&case.cs, &o);
        let mut ws = Workspace::new();
        let lo = k.score(
            &point(&case, &moved(&case, &[])),
            Fidelity::WindowExact,
            &mut ws,
        );
        let hi = k.score(
            &point(&case, &moved(&case, &[(StatKey::BaseDmg, 1.0)])),
            Fidelity::WindowExact,
            &mut ws,
        );
        assert!(ws.check().is_ok());
        assert_eq!((lo.band, hi.band), (2, 2), "{m:?}: {lo:?} {hi:?}");
        assert!(
            lo.primary > 0.0 && hi.primary > lo.primary,
            "{m:?}: {lo:?} {hi:?}"
        );
    }
}

/// A SplitMix64 step (a fixed, dependency-free generator for the corpus below).
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
#[ignore = "long: engine.md §7.2's corpus of 10,000 random builds per covered weapon class (60,000 pairs of 20 s \
            walks); run with `cargo test --release -p wfd-engine --test properties -- --ignored fast_error_corpus`"]
fn fast_error_corpus_10000_per_class() {
    // engine.md §7.2 "tested ≤ ε = 0.5 % relative to WindowExact … on 10,000 random builds per weapon class": random
    // increases of up to five `Inc` slots (each 0 … 1.5) of the class's fixture build, fixed seed; the worst error per
    // class is printed.
    let n: usize = std::env::var("WFD_FAST_CORPUS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10_000);
    let mut worst_all = 0.0f64;
    for s in FAST_COVERED {
        let case = ev_case(SCENARIOS[*s], 20.0, 20.0);
        let mut rng = 0x715C_u64 ^ (*s as u64);
        let mut ws = Workspace::new();
        let mut worst = 0.0f64;
        for _ in 0..n {
            let k = (splitmix(&mut rng) % 6) as usize;
            let adds: Vec<(StatKey, f64)> = (0..k)
                .map(|_| {
                    let slot = INC_SLOTS[(splitmix(&mut rng) % INC_SLOTS.len() as u64) as usize];
                    let v = (splitmix(&mut rng) >> 11) as f64 / (1u64 << 53) as f64 * 1.5;
                    (slot, v)
                })
                .collect();
            let (err, covered) = fast_error(&case, &adds, &mut ws);
            assert!(covered);
            worst = worst.max(err);
        }
        eprintln!(
            "{}: {n} builds, worst relative error {worst:.3e}",
            SCENARIOS[*s]
        );
        worst_all = worst_all.max(worst);
    }
    assert!(
        worst_all <= wfd_engine::spec_constants::FAST_ERROR_EPS,
        "{worst_all}"
    );
}
