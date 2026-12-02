//! Reader fixtures of testing.md §2.3 (owner T15c; optimizer.md §4 property 4): random builds would rarely hit the
//! non-monotone readers, so each reader kind has a fixed fixture here. Each fixture
//!
//! 1. shows a counterexample to the declared class: on the scenario with the reader, a larger value of a slot the
//!    reader feeds lowers the EV score (`Kernel::score`, the optimizer's own scoring) somewhere on a scan of that slot;
//! 2. asserts that the scenario compiler marks the fed slots `Unknown` (`CompiledScenario.slot_class`, from the build's
//!    own picks, domain-model.md §10, `compile::monotone`);
//! 3. asserts that the same slots stay `Inc` in the branch without the reader.
//!
//! The fixtures: Devouring Attrition (×21 on tier-0 instances), Overwhelming Attrition (instances with no crit and no
//! proc), Melee Duplicate (`OnTier1Crit`: P(tier = 1) falls above 100 % CC), Secondary Enervate (reset after 6 hits
//! of tier ≥ 2), Prelude of Might (CDM0c while CC < θ_P, 02 E-2.5), a `distinct_below` predicate (Spiteful
//! Defilement), Primed Chamber and Charged Chamber (first shot of a magazine), Synth Charge (last shot of a
//! magazine), Plated Round (the reloaded fraction under `simulated`). The perks of weapons the fixture lacks
//! (Phenmor, Laetum) sit in a general slot, as `compile::monotone`'s own tests place them; the compiler applies an
//! item's effects wherever the build holds it.

use std::path::{Path, PathBuf};

use wfd_engine::ev::opt_kernel::{Fidelity, ObjectiveSpec, Workspace};
use wfd_engine::{BuildPoint, CompiledBuild, CompiledScenario, Engine, EvalUnit, Metric, StatVec};
use wfd_model::{Build, ConditionMode, Monotone, Scenario, Slot, StatKey, StatusType, View};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn game_data() -> wfd_data::GameData {
    wfd_data::GameData::from_json_dir(&root().join("data/fixtures/mini")).expect("mini fixture")
}

/// The build and scenario of a fixture scenario file, with the window given and the TTK horizon shortened (debug
/// builds).
fn load_window(gd: &wfd_data::GameData, file: &str, window: f64) -> (Build, Scenario) {
    let p = root().join("data/fixtures/scenarios").join(file);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let inp: wfd_model::CalcInput = serde_json::from_str(&text).expect("CalcInput");
    let (mut r, _) = gd.resolve(&inp).expect("the scenario resolves");
    r.scenario.eval.window_s = window;
    r.scenario.eval.ttk_horizon_s = 20.0;
    (r.build, r.scenario)
}

fn item_id(gd: &wfd_data::GameData, suffix: &str) -> (wfd_model::ItemId, u8) {
    let it = gd
        .bundle()
        .items
        .iter()
        .find(|i| i.unique_name.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("{suffix}"));
    (it.id, it.max_rank)
}

fn compile(gd: &wfd_data::GameData, b: &Build, s: &Scenario) -> (CompiledScenario, CompiledBuild) {
    let e = Engine::new(gd.bundle());
    let cs = e.compile_scenario(b, s, None).expect("L0");
    let cb = e.compile_build(&cs, b).expect("L2");
    (cs, cb)
}

/// Where a fixture puts its reader.
#[derive(Clone, Copy)]
enum Place {
    /// General slot 7 (replacing what is there).
    Gen,
    /// Arcane slot `k`.
    Arcane(usize),
}

fn with_item(b: &Build, place: Place, item: (wfd_model::ItemId, u8)) -> Build {
    let mut b = b.clone();
    match place {
        Place::Gen => {
            b.r#gen[7] = Slot::Mod {
                item: item.0,
                rank: item.1,
                params: smallvec::SmallVec::new(),
            }
        }
        Place::Arcane(k) => b.arcanes[k] = Some(item),
    }
    b
}

/// The scores of the objective attack's `metric` on `view` with `slot` raised by each step (on top of `base` adds),
/// in the step order.
#[allow(clippy::too_many_arguments)]
fn scan(
    gd: &wfd_data::GameData,
    cs: &CompiledScenario,
    cb: &CompiledBuild,
    metric: Metric,
    view: View,
    base: &[(StatKey, f64)],
    slot: StatKey,
    steps: &[f64],
) -> Vec<f64> {
    let e = Engine::new(gd.bundle());
    let o = ObjectiveSpec {
        metric,
        view,
        units: smallvec::smallvec![(
            EvalUnit {
                attacks: smallvec::smallvec![cb.attacks[0]],
                combined: false,
            },
            1.0
        )],
        window: cs.window,
    };
    let k = e.kernel(cs, &o);
    let mut ws = Workspace::new();
    steps
        .iter()
        .map(|d| {
            let mut sv: Vec<StatVec> = cb.sv.to_vec();
            for (s, v) in base {
                sv[0].0[s.index()] += wfd_engine::stats::to_fixed(*v);
            }
            sv[0].0[slot.index()] += wfd_engine::stats::to_fixed(*d);
            let x = BuildPoint {
                sv: &sv,
                ..cb.point()
            };
            let s = k.score(&x, Fidelity::WindowExact, &mut ws);
            assert!(ws.check().is_ok());
            s.primary
        })
        .collect()
}

/// The scan holds a step where the larger slot value scores lower (by more than a relative 1e-9).
fn decreases(v: &[f64]) -> bool {
    v.windows(2)
        .any(|w| w[1] < w[0] - 1e-9 * w[0].abs().max(1.0))
}

/// One reader fixture (module doc).
struct Fixture<'a> {
    scenario: &'a str,
    item: &'a str,
    place: Place,
    mode: Option<ConditionMode>,
    /// The window (s).
    window: f64,
    /// T-43 external statuses of the scenario.
    externals: &'a [(StatusType, u8)],
    /// The fed slots the compiler must downgrade.
    fed: &'a [StatKey],
    metric: Metric,
    view: View,
    /// Adds to the objective attack's stat vector before the scan.
    base: &'a [(StatKey, f64)],
    /// The scanned slot and its steps.
    slot: StatKey,
    steps: &'a [f64],
}

/// The fixture's scenario with its mode and external statuses, and its build without other readers: no mods, arcanes
/// or Incarnon perks of its own (the scenario's weapon and its Incarnon form installed), so the branch without the
/// reader has no reader at all. Returns (build without the reader, build with it, scenario).
fn fixture_inputs(gd: &wfd_data::GameData, f: &Fixture) -> (Build, Build, Scenario) {
    let (mut b0, mut s) = load_window(gd, f.scenario, f.window);
    if let Some(m) = f.mode {
        s.conditions.mode = m;
    }
    for (st, n) in f.externals {
        s.toggles.external_statuses.insert(*st, *n);
    }
    b0.r#gen = Default::default();
    b0.arcanes = [None, None];
    b0.incarnon = [None; 4];
    let b = with_item(&b0, f.place, item_id(gd, f.item));
    (b0, b, s)
}

/// Steps 2 and 3 of the module doc: the fed slots are `Unknown` with the reader and `Inc` in the branch without it
/// (the slot's place emptied).
fn assert_downgrade(gd: &wfd_data::GameData, f: &Fixture) {
    let (b0, b, s) = fixture_inputs(gd, f);
    let mut bare = b0;
    match f.place {
        Place::Gen => bare.r#gen[7] = Slot::Empty,
        Place::Arcane(k) => bare.arcanes[k] = None,
    }
    let (cs0, _) = compile(gd, &bare, &s);
    let (cs, _) = compile(gd, &b, &s);
    for k in f.fed {
        assert_eq!(
            cs.slot_class[k.index()],
            Monotone::Unknown,
            "{}: {k} fed by the reader is Unknown",
            f.item
        );
        assert_eq!(
            cs0.slot_class[k.index()],
            Monotone::Inc,
            "{}: {k} stays Inc without the reader",
            f.item
        );
    }
}

fn run(f: &Fixture) {
    let gd = game_data();
    assert_downgrade(&gd, f);
    let (_, b, s) = fixture_inputs(&gd, f);
    let (cs, cb) = compile(&gd, &b, &s);
    let v = scan(&gd, &cs, &cb, f.metric, f.view, f.base, f.slot, f.steps);
    assert!(
        decreases(&v),
        "{}: no counterexample on {:?} over {:?}: {v:?}",
        f.item,
        f.slot,
        f.steps
    );
}

const CC_STEPS: &[f64] = &[0.0, 0.5, 1.0, 2.0, 3.0, 5.0, 8.0, 12.0];

/// Devouring Attrition: ×21 with chance 0.5 on tier-0 instances: more CC, fewer tier-0 hits, a lower expected hit.
const DEVOURING_ATTRITION: Fixture<'static> = Fixture {
    scenario: "braton_prime_lancer_l100_sp.json",
    item: "phenmor/devouring_attrition",
    place: Place::Gen,
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[StatKey::CcRel, StatKey::CcAbs, StatKey::TierRaise],
    metric: Metric::HitFresh,
    view: View::Armor,
    base: &[],
    slot: StatKey::CcRel,
    steps: CC_STEPS,
};

/// Overwhelming Attrition: +400 % base damage per stack on hits with no crit and no proc (simulated): more SC, fewer
/// plain hits.
const OVERWHELMING_ATTRITION: Fixture<'static> = Fixture {
    scenario: "braton_prime_lancer_l100_sp.json",
    item: "laetum/overwhelming_attrition",
    place: Place::Gen,
    mode: Some(ConditionMode::Simulated),
    window: 10.0,
    externals: &[],
    fed: &[StatKey::ScRel, StatKey::StatusDur, StatKey::CcAbs],
    metric: Metric::DpsBurst,
    view: View::Armor,
    base: &[],
    slot: StatKey::ScRel,
    steps: &[0.0, 0.5, 1.0, 2.0, 4.0, 8.0],
};

/// Melee Duplicate: a copy of every tier-1 hit: past 100 % CC the tier-1 share falls and the copies with it.
const MELEE_DUPLICATE: Fixture<'static> = Fixture {
    scenario: "nikana_prime_blind_justice_light_loop.json",
    item: "Offensive/ReplayLightCritHits",
    place: Place::Arcane(0),
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[StatKey::CcRel, StatKey::TierRaise],
    metric: Metric::HitFresh,
    view: View::Armor,
    base: &[],
    slot: StatKey::CcRel,
    steps: CC_STEPS,
};

/// Secondary Enervate: +10 % CC per hit, reset after 6 hits of tier ≥ 2 (04 E-4.21). The compiler downgrades the CC
/// slots (its reset reads the crit tier).
const ENERVATE: Fixture<'static> = Fixture {
    scenario: "furis_incarnon_corrupted_heavy_gunner_l1000_sp.json",
    item: "Offensive/SecondaryCritOnHit",
    place: Place::Arcane(0),
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[StatKey::CcRel, StatKey::CcAbs, StatKey::TierRaise],
    metric: Metric::DpsWindow,
    view: View::Armor,
    base: &[],
    slot: StatKey::CcAbs,
    steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0],
};

/// Prelude of Might: CDM0c = 3.0 while the final CC is below θ_P = 0.40 (02 E-2.5): crossing θ_P drops the base crit
/// multiplier.
const PRELUDE_OF_MIGHT: Fixture<'static> = Fixture {
    scenario: "furis_incarnon_corrupted_heavy_gunner_l1000_sp.json",
    item: "furis/prelude_of_might",
    place: Place::Gen,
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[StatKey::CcRel, StatKey::CcAbs],
    metric: Metric::HitFresh,
    view: View::Armor,
    base: &[],
    slot: StatKey::CcAbs,
    steps: &[0.0, 0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4],
};

/// A `distinct_below` predicate (Spiteful Defilement): +1.0 CD while the target has fewer than 3 distinct statuses
/// (simulated). Two external statuses that change no health damage (T-43 Magnetic and Impact) leave room for one own
/// status: a little SC fills it within D_s, loses the bonus on every hit and adds a DoT worth less than it (with a high
/// CC, the bonus is most of the hit).
const DISTINCT_BELOW: Fixture<'static> = Fixture {
    scenario: "braton_prime_lancer_l100_sp.json",
    item: "phenmor/spiteful_defilement",
    place: Place::Gen,
    mode: Some(ConditionMode::Simulated),
    window: 10.0,
    externals: &[(StatusType::MAG, 1), (StatusType::IMP, 1)],
    fed: &[StatKey::ScAbs, StatKey::ScRel, StatKey::StatusDur],
    metric: Metric::DpsBurst,
    view: View::Health,
    base: &[(StatKey::CcRel, 10.0), (StatKey::ScRel, -1.0)],
    slot: StatKey::ScRel,
    steps: &[0.0, 0.01, 0.02, 0.05, 0.1],
};

/// The first-shot (Primed Chamber, Charged Chamber) and last-shot (Synth Charge) bonuses: with a reload shorter than a
/// shot interval, a larger magazine has fewer first (last) shots per second and a lower DPS.
const MAG_STEPS: &[f64] = &[0.0, 1.0, 2.0, 3.0, 4.0, 6.0];

/// Primed Chamber (first shot of a magazine).
const PRIMED_CHAMBER: Fixture<'static> = Fixture {
    scenario: "rubico_eximus_heavy_gunner_l58_overguard.json",
    item: "Rifle/EventSniperReloadDamageMod",
    place: Place::Gen,
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[
        StatKey::Magazine,
        StatKey::MagazineFlat,
        StatKey::AmmoEff,
        StatKey::FireRate,
        StatKey::ReloadSpeed,
        StatKey::ChargeRate,
    ],
    metric: Metric::DpsSustained,
    view: View::Health,
    base: &[(StatKey::ReloadSpeed, 20.0)],
    slot: StatKey::MagazineFlat,
    steps: MAG_STEPS,
};

/// Charged Chamber (first shot of a magazine).
const CHARGED_CHAMBER: Fixture<'static> = Fixture {
    scenario: "rubico_eximus_heavy_gunner_l58_overguard.json",
    item: "Rifle/SniperReloadDamageMod",
    place: Place::Gen,
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[
        StatKey::Magazine,
        StatKey::MagazineFlat,
        StatKey::ReloadSpeed,
    ],
    metric: Metric::DpsSustained,
    view: View::Health,
    base: &[(StatKey::ReloadSpeed, 20.0)],
    slot: StatKey::MagazineFlat,
    steps: MAG_STEPS,
};

/// Synth Charge (last shot of a magazine).
const SYNTH_CHARGE: Fixture<'static> = Fixture {
    scenario: "furis_incarnon_corrupted_heavy_gunner_l1000_sp.json",
    item: "Sets/Synth/PistolSynthChargeMod",
    place: Place::Gen,
    mode: None,
    window: 10.0,
    externals: &[],
    fed: &[
        StatKey::Magazine,
        StatKey::MagazineFlat,
        StatKey::ReloadSpeed,
    ],
    metric: Metric::DpsSustained,
    view: View::Armor,
    base: &[(StatKey::ReloadSpeed, 20.0), (StatKey::Magazine, -0.8)],
    slot: StatKey::MagazineFlat,
    steps: MAG_STEPS,
};

/// Plated Round: under simulated the reloaded fraction is a schedule mark (`compile::monotone`): over a 30 s window a
/// larger magazine reloads less often and the on-reload buff covers less of the window.
const PLATED_ROUND: Fixture<'static> = Fixture {
    scenario: "braton_prime_lancer_l100_sp.json",
    item: "Offensive/PrimaryDamagePerAmmoOnReload",
    place: Place::Arcane(0),
    mode: Some(ConditionMode::Simulated),
    window: 30.0,
    externals: &[],
    fed: &[
        StatKey::Magazine,
        StatKey::MagazineFlat,
        StatKey::ReloadSpeed,
    ],
    metric: Metric::DpsWindow,
    view: View::Armor,
    base: &[],
    slot: StatKey::MagazineFlat,
    steps: &[0.0, 4.0, 8.0, 12.0, 16.0, 20.0],
};

/// Every reader fixture of testing.md §2.3, in its order.
const READERS: &[&Fixture<'static>] = &[
    &DEVOURING_ATTRITION,
    &OVERWHELMING_ATTRITION,
    &MELEE_DUPLICATE,
    &ENERVATE,
    &PRELUDE_OF_MIGHT,
    &DISTINCT_BELOW,
    &PRIMED_CHAMBER,
    &CHARGED_CHAMBER,
    &SYNTH_CHARGE,
    &PLATED_ROUND,
];

#[test]
fn devouring_attrition_tier_zero_multiplier() {
    run(&DEVOURING_ATTRITION);
}

#[test]
fn overwhelming_attrition_plain_hits() {
    run(&OVERWHELMING_ATTRITION);
}

#[test]
fn melee_duplicate_tier_one() {
    run(&MELEE_DUPLICATE);
}

#[test]
fn secondary_enervate_downgrades_the_cc_slots() {
    // Steps 2 and 3 of the module doc (the downgrade with the reader, `Inc` without it).
    assert_downgrade(&game_data(), &ENERVATE);
}

#[test]
#[ignore = "no EV counterexample exists: under E-4.21's renewal the mean total CC (base + E[counter]) rises with the \
            base CC (a simulation of the reset chain and dense scans of CcAbs 0..3 and TierRaise on every metric), so \
            no larger CC lowers an EV score; the downgrade is conservative. Request R-T15c-2 (CONTRACTS.md \"T15c\")"]
fn secondary_enervate_counterexample() {
    run(&ENERVATE);
}

#[test]
fn prelude_of_might_cc_threshold() {
    run(&PRELUDE_OF_MIGHT);
}

#[test]
fn distinct_below_predicate() {
    run(&DISTINCT_BELOW);
}

#[test]
fn primed_chamber_first_shot() {
    run(&PRIMED_CHAMBER);
}

#[test]
fn charged_chamber_first_shot() {
    run(&CHARGED_CHAMBER);
}

#[test]
fn synth_charge_last_shot() {
    run(&SYNTH_CHARGE);
}

#[test]
fn plated_round_reloaded_fraction() {
    run(&PLATED_ROUND);
}

// ---------------------------------------------------------------------------------------------------------------
// Bound validity with the readers (testing.md §2.3 "Bound validity"; engine.md §7.2 "provable Bound ≥ WindowExact
// when the kernel is non-decreasing in every μ_s"): the window envelope of `ev::bound` raises the live counts, the Heat
// state, the flat strip and the reloaded fraction, so a reader whose value falls as they rise (a tier-0 or tier-1
// reader, Prelude's CC threshold, a `distinct_below` predicate: Puncture raises CC, every status raises n) must not be
// enveloped. Each fixture's scan, on the `dps_window` objective, in the fixture's mode and in the optimizer's default
// `all_max`.

/// `Kernel::bound(x) ≥ Kernel::score(x, WindowExact)` on `dps_window` at every point of the fixture's scan (its base
/// adds included), on armor (when the enemy has armor) and health, in the fixture's mode or in `mode`. Returns the
/// number of points the window envelope bounded (not the exact walk, `ev::bound::window_bound`).
fn bound_holds_on_the_scan(f: &Fixture, mode: Option<ConditionMode>) -> usize {
    let gd = game_data();
    let (_, b, mut s) = fixture_inputs(&gd, f);
    if let Some(m) = mode {
        s.conditions.mode = m;
    }
    let (cs, cb) = compile(&gd, &b, &s);
    let e = Engine::new(gd.bundle());
    let views: &[View] = if cs.enemy.armor0 > 0.0 {
        &[View::Armor, View::Health]
    } else {
        &[View::Health]
    };
    let mut enveloped = 0;
    for view in views {
        let o = ObjectiveSpec {
            metric: Metric::DpsWindow,
            view: *view,
            units: smallvec::smallvec![(
                EvalUnit {
                    attacks: smallvec::smallvec![cb.attacks[0]],
                    combined: false,
                },
                1.0
            )],
            window: cs.window,
        };
        let k = e.kernel(&cs, &o);
        let mut ws = Workspace::new();
        for d in f.steps {
            let mut sv: Vec<StatVec> = cb.sv.to_vec();
            for (st, v) in f.base {
                sv[0].0[st.index()] += wfd_engine::stats::to_fixed(*v);
            }
            sv[0].0[f.slot.index()] += wfd_engine::stats::to_fixed(*d);
            let x = BuildPoint {
                sv: &sv,
                ..cb.point()
            };
            let ex = k.score(&x, Fidelity::WindowExact, &mut ws);
            let bd = k.bound(&x, &mut ws);
            assert!(ws.check().is_ok());
            assert!(
                bd.primary >= ex.primary - 1e-9 * ex.primary.abs().max(1.0),
                "{} ({:?}) {view:?} {:?} +{d}: bound {} < WindowExact {}",
                f.item,
                s.conditions.mode,
                f.slot,
                bd.primary,
                ex.primary
            );
            if bd.primary.to_bits() != ex.primary.to_bits() {
                enveloped += 1;
            }
        }
    }
    enveloped
}

#[test]
fn bound_dominates_window_exact_with_every_reader() {
    for f in READERS {
        bound_holds_on_the_scan(f, None);
        if f.mode.is_some() {
            bound_holds_on_the_scan(f, Some(ConditionMode::AllMax));
        }
    }
}

#[test]
fn readers_whose_value_falls_with_the_state_are_not_enveloped() {
    // The readers of the review's probes (Devouring Attrition and Prelude of Might under `all_max`, Spiteful Defilement
    // under `simulated`): the bound is the exact walk at every point. Under `all_max` Spiteful Defilement's predicate,
    // Overwhelming Attrition's stacks and Plated Round's reloaded fraction are constants (no reader), and the Braton
    // keeps the envelope.
    for f in [&DEVOURING_ATTRITION, &PRELUDE_OF_MIGHT, &DISTINCT_BELOW] {
        assert_eq!(bound_holds_on_the_scan(f, None), 0, "{}", f.item);
    }
    for f in [&DISTINCT_BELOW, &OVERWHELMING_ATTRITION, &PLATED_ROUND] {
        assert!(
            bound_holds_on_the_scan(f, Some(ConditionMode::AllMax)) > 0,
            "{}",
            f.item
        );
    }
}
