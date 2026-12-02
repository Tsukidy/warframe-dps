//! End-to-end tests of L3 (`Engine::resolve`) on the mini fixture: the CalcInput files of `data/fixtures/scenarios/`
//! resolved by `wfd-data`, compiled (L0-L2) and resolved. The 00 §3.8 worked example, steps 2-4 (T13 acceptance).

// Exact comparisons are intended: q_t·32 are integers and Σq a sum of k/32 (exact in binary).
#![allow(clippy::float_cmp)]

use std::path::{Path, PathBuf};

use wfd_model::{AttackIdx, CalcInput, CompatFlags, DamageType, Profile};

use crate::Engine;
use crate::resolve::ResolvedAttack;
use crate::resolve::scalar::base_scalar;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The mini fixture through `wfd-data` (base files and extension pairs).
pub(crate) fn game_data() -> wfd_data::GameData {
    wfd_data::GameData::from_json_dir(&root().join("data/fixtures/mini"))
        .expect("mini fixture loads")
}

/// The CalcInput of a fixture scenario file (relative to the workspace root).
pub(crate) fn input(file: &str) -> CalcInput {
    let p = root().join(file);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Every build attack of a CalcInput resolved with `Engine::resolve`.
pub(crate) fn resolve_input(gd: &wfd_data::GameData, inp: &CalcInput) -> Vec<ResolvedAttack> {
    let (r, _) = gd.resolve(inp).expect("the scenario resolves");
    let e = Engine::new(gd.bundle());
    let cs = e
        .compile_scenario(&r.build, &r.scenario, None)
        .expect("L0 compiles");
    let cb = e.compile_build(&cs, &r.build).expect("L2 compiles");
    cb.attacks.iter().map(|a| e.resolve(&cs, &cb, *a)).collect()
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

/// W_t(0) of 00 E-12 at k = 0 on a body hit without CO, G and Part terms: `q_t·Y·(1 + F)`.
fn hit_w(ra: &ResolvedAttack, y: f64) -> [f64; wfd_model::N_DT] {
    ra.ratio_q.map(|q| q * y * (1.0 + ra.faction))
}

/// 00 §3.8 steps 2-4 (Braton Prime with Serration, Split Chamber, Point Strike, Vital Sense, Infected Clip slot 5,
/// Stormbringer slot 6, Primed Bane of Grineer, Speed Trigger; Lancer level 100, Steel Path, body hits).
#[test]
fn resolve_00_3_8_steps_2_to_4() {
    let gd = game_data();
    let ras = resolve_input(
        &gd,
        &input("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json"),
    );
    let ra = ras[0];
    assert_eq!(ra.attack, AttackIdx(0));
    // Step 2: CC 0.30, CDM 4.401074743270875 (code 256, Q f32), MS 1.90, SC 0.26, FR 15.328.
    assert!(close(ra.crit.cc, 0.30, 1e-12), "cc {}", ra.crit.cc);
    assert_eq!(ra.crit.q.code, 256);
    assert_eq!(ra.crit.q.q.to_bits(), 2.000488519668579_f64.to_bits());
    assert!(
        close(ra.crit.q.cdm, 4.401074743270875, 1e-12),
        "cdm {}",
        ra.crit.q.cdm
    );
    assert!(close(ra.ms, 1.90, 1e-12), "ms {}", ra.ms);
    assert!(close(ra.status.sc, 0.26, 1e-12));
    assert!(
        close(ra.firing.fire_rate, 15.328, 1e-12),
        "fr {}",
        ra.firing.fire_rate
    );
    // Step 3: r and q.
    let r = |t: DamageType| ra.ratio[t.index()];
    let q32 = |t: DamageType| ra.ratio_q[t.index()] * 32.0;
    assert!(close(r(DamageType::IMP), 0.05, 1e-12));
    assert!(close(r(DamageType::PUN), 0.35, 1e-12));
    assert!(close(r(DamageType::SLA), 0.60, 1e-12));
    assert!(close(r(DamageType::COR), 1.80, 1e-12));
    assert_eq!(
        [
            DamageType::IMP,
            DamageType::PUN,
            DamageType::SLA,
            DamageType::COR
        ]
        .map(q32),
        [2.0, 11.0, 19.0, 58.0]
    );
    assert_eq!(ra.ratio_q.iter().sum::<f64>(), 2.8125);
    // Step 4: Y = 35 × 2.65 = 92.75; × 1.55 → W(0) = 8.985156, 49.418359, 85.358984, 260.569531; Σ 404.332031.
    let ctx = crate::StageCtx::new(&gd.bundle().rules, CompatFlags::empty());
    let base = crate::resolve::BaseVector {
        b: ra.base,
        total: ra.base_total,
        b_ref: ra.base_ref,
        x: [0.0; wfd_model::N_DT],
    };
    let cs_weapon = gd
        .bundle()
        .weapons
        .iter()
        .find(|w| w.attacks.len() == 1 && w.attacks[0].base == ra.base)
        .expect("the Braton record");
    let atk = &cs_weapon.attacks[0];
    let y = base_scalar(
        &ctx,
        &base,
        crate::resolve::point::a_buckets(&ra),
        ra.g_f,
        &atk.co,
    );
    assert!(close(y.at(0.0), 92.75, 1e-12), "Y {}", y.at(0.0));
    let w = hit_w(&ra, y.at(0.0));
    assert!(close(w[DamageType::IMP.index()], 8.985156, 5e-7));
    assert!(close(w[DamageType::PUN.index()], 49.418359, 5e-7));
    assert!(close(w[DamageType::SLA.index()], 85.358984, 5e-7));
    assert!(close(w[DamageType::COR.index()], 260.569531, 5e-7));
    assert!(close(w.iter().sum::<f64>(), 404.332031, 5e-7));
    // Step 8: the proc weights w = q/Σq.
    let ws = |s: wfd_model::StatusType| ra.status.w[s.index()];
    assert!(close(ws(wfd_model::StatusType::COR), 58.0 / 90.0, 1e-12));
    assert!(close(ws(wfd_model::StatusType::IMP), 2.0 / 90.0, 1e-12));
}

/// TV-01-01 compatibility profile on the same scenario: Σq on the 1/16 grid is 2.875 (D-001).
#[test]
fn resolve_tv_01_01_compat_quantization() {
    let gd = game_data();
    let mut inp = input("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    inp.scenario.profile = Profile::Compat(CompatFlags::all());
    let ra = resolve_input(&gd, &inp)[0];
    assert_eq!(ra.ratio_q.iter().sum::<f64>(), 2.875);
}

/// T06 request 3 (CONTRACTS.md T13): a `combo(n)` condition lowers to a coefficient on `StateVar::ComboAtLeast(n)` in
/// every T-02 mode (07 §6, the combo model; it was `UnsupportedMechanic`).
#[test]
fn resolve_combo_at_least_is_a_state_variable() {
    use crate::compile::testkit::{build, cs, mini, put, scenario, weapon};
    use crate::state::StateVar;
    use wfd_model::{Cond, ConditionMode, StatKey, TriggerId};
    let mut b = mini();
    let w = weapon(&b, "Rifle/BratonPrime").clone();
    let enemy = b.enemies[0].unique_name.as_str().to_owned();
    let it = b
        .items
        .iter_mut()
        .find(|i| {
            i.unique_name
                .as_str()
                .ends_with("Rifle/WeaponDamageAmountMod")
        })
        .expect("serration");
    it.effects[0].when = Cond::Trigger {
        trigger: TriggerId::Combo(4),
        chance: 1.0,
        hit_unit: Default::default(),
        bind_chance: None,
        chance_rank: None,
    };
    let sid = it.id;
    let mut bd = build(&w);
    put(&mut bd, 0, sid, 10);
    for mode in [
        ConditionMode::AllMax,
        ConditionMode::Simulated,
        ConditionMode::None,
    ] {
        let c = cs(&b, &bd, &scenario(&b, &enemy, mode));
        let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("combo(n) compiles");
        let slot = StatKey::BaseDmg.index() as u16;
        assert!(
            cb.coeffs[0]
                .iter()
                .any(|x| x.slot == slot && x.vars.as_slice() == [StateVar::ComboAtLeast(4)]),
            "{mode:?}: {:?}",
            cb.coeffs[0]
        );
    }
}

/// T08b-5: the 02 provider of π_i answers SC·w_SLA + φ_SLA + the stance's forced Slash for a melee attack, and 0 on a
/// Slash-immune target.
#[test]
fn resolve_slash_provider_answers_sc_w_sla() {
    use crate::schedule::melee::SlashProcs;
    let gd = game_data();
    let inp = input("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json");
    let (r, _) = gd.resolve(&inp).expect("the scenario resolves");
    let e = Engine::new(gd.bundle());
    let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
    let cb = e.compile_build(&cs, &r.build).expect("L2");
    let ra = e.resolve(&cs, &cb, cb.attacks[0]);
    let pi = crate::resolve::slash::ResolvedSlash::new(gd.bundle(), &cs, &cb.point());
    let s = wfd_model::StatusType::SLA.index();
    let expect = ra.status.sc * ra.status.w[s] + ra.status.forced[s];
    // At M_b = 0 the combo-scaled terms (coefficients on `StateVar::ComboTier`) vanish and π is the static value; the
    // stance's forced Slash adds one-for-one; the combo terms raise π with M_b (Blood Rush style `x·(M − 1)` terms).
    let at = |m_b: f64| pi.slash_procs(ra.attack, crate::schedule::MeleeKind::Light, 1.0, m_b);
    assert!(
        close(at(0.0), expect + 1.0, 1e-12),
        "{} vs {}",
        at(0.0),
        expect + 1.0
    );
    assert!(at(12.0) >= at(1.0) && at(1.0) >= at(0.0));
    assert!(
        ra.melee.is_some(),
        "a melee attack resolves its melee stats"
    );
}

/// The scenario file of a twin case (`tests/spec_vectors/scenarios/…`).
fn twin_input(file: &str) -> CalcInput {
    input(&format!("crates/wfd-engine/tests/spec_vectors/{file}"))
}

/// Y of 04 E-4.3 at C for a resolved attack, from its resolved CO terms (`base_scalar_resolved`: T-04 and T-02 applied).
fn y_at(gd: &wfd_data::GameData, ra: &ResolvedAttack, c: f64) -> f64 {
    let ctx = crate::StageCtx::new(&gd.bundle().rules, CompatFlags::empty());
    let base = crate::resolve::BaseVector {
        b: ra.base,
        total: ra.base_total,
        b_ref: ra.base_ref,
        x: [0.0; wfd_model::N_DT],
    };
    crate::resolve::scalar::base_scalar_resolved(
        &ctx,
        &base,
        crate::resolve::point::a_buckets(ra),
        ra.g_f,
        &ra.co,
    )
    .at(c)
}

/// TV-01-35 (a): Braton Prime with Stormbringer in slot 0: q = 2, 11, 19, 29 (/32), W(0) Σ 66.71875 (Y = 35).
#[test]
fn resolve_tv_01_35_stormbringer_slot_0() {
    let gd = game_data();
    let ra = resolve_input(
        &gd,
        &twin_input("scenarios/braton_prime_stormbringer_s0_lancer_l100_sp.json"),
    )[0];
    let q32 = |t: DamageType| ra.ratio_q[t.index()] * 32.0;
    assert_eq!(
        [
            DamageType::IMP,
            DamageType::PUN,
            DamageType::SLA,
            DamageType::ELE
        ]
        .map(q32),
        [2.0, 11.0, 19.0, 29.0]
    );
    let y = y_at(&gd, &ra, 0.0);
    assert!(close(hit_w(&ra, y).iter().sum::<f64>(), 66.71875, 1e-12));
}

/// TV-04-09 weapon side: Galvanized Aptitude 2 stacks with T-05 `manual(2)` (C = 1.6): adding Y = 148.75, W per type
/// 14.410156, 79.255859, 136.896484, 417.894531 (H_w 648.457031, k = 1 2853.907862); T-04 on (multiplying) Y = 241.15,
/// H_w 1051.263281.
#[test]
fn resolve_tv_04_09_co_adding_and_multiplying() {
    let gd = game_data();
    let ra = resolve_input(
        &gd,
        &twin_input("scenarios/braton_prime_galvanized_co2_lancer_l100_sp.json"),
    )[0];
    assert_eq!(ra.co.behaviour, wfd_model::CoBehaviour::Adding);
    assert_eq!(ra.co.count, wfd_model::CoCountMode::Manual);
    let c = ra.co.c_flat + ra.co.c_status * f64::from(ra.co.count_manual);
    assert!(close(c, 1.6, 1e-12), "C {c}");
    let y = y_at(&gd, &ra, c);
    assert!(close(y, 148.75, 1e-12), "Y {y}");
    let w = hit_w(&ra, y);
    for (t, e) in [
        (DamageType::IMP, 14.410156),
        (DamageType::PUN, 79.255859),
        (DamageType::SLA, 136.896484),
        (DamageType::COR, 417.894531),
    ] {
        assert!(close(w[t.index()], e, 5e-7), "{t:?} {}", w[t.index()]);
    }
    let total: f64 = w.iter().sum();
    assert!(close(total, 648.457031, 5e-7));
    assert!(close(total * ra.crit.q.cdm, 2853.907862, 5e-7));
    let rm = resolve_input(
        &gd,
        &twin_input("scenarios/braton_prime_galvanized_co2_multiplying_lancer_l100_sp.json"),
    )[0];
    assert_eq!(rm.co.behaviour, wfd_model::CoBehaviour::Multiplying);
    let ym = y_at(&gd, &rm, c);
    assert!(close(ym, 241.15, 1e-12), "Y {ym}");
    assert!(close(hit_w(&rm, ym).iter().sum::<f64>(), 1051.263281, 5e-7));
}

/// A base vector without progenitor or flat from a per-type map.
fn bv(types: &[(DamageType, f64)]) -> crate::resolve::BaseVector {
    let mut b = [0.0; wfd_model::N_DT];
    for (t, x) in types {
        b[t.index()] = *x;
    }
    let total: f64 = b.iter().sum();
    crate::resolve::BaseVector {
        b,
        total,
        b_ref: total,
        x: [0.0; wfd_model::N_DT],
    }
}

fn rules() -> wfd_model::Rules {
    crate::test_support::mini_rules()
}

/// TV-07-08 (01 E-1.9 per stance strike, 07 E-7.20): Nikana Prime IMP 9.9, PUN 9.9, SLA 178.2, A = 1.65,
/// P_SLA = 0.90. Guiding Light 1 (S = 3, S^phys_SLA = 1.0): r 0.05, 0.05, 3.42, q 2, 2, 109 (/32), Y 1574.1, W 98.38125,
/// 98.38125, 5361.778125 (Σ 5558.540625); Guiding Light 3 (S = 2, no physical bonus): r 0.05, 0.05, 1.71, q 2, 2, 55,
/// Y 1049.4, Σ 1934.83125.
#[test]
fn resolve_tv_07_08_stance_strike_composition() {
    use crate::resolve::{ComposeInputs, compose};
    let rules = rules();
    let ctx = crate::StageCtx::new(&rules, CompatFlags::empty());
    let base = bv(&[
        (DamageType::IMP, 9.9),
        (DamageType::PUN, 9.9),
        (DamageType::SLA, 178.2),
    ]);
    let mut sv = crate::stats::StatVec::ZERO.to_f64();
    sv.0[wfd_model::StatKey::Phys(wfd_model::Ips::SLA).index()] = 0.9;
    let c = ComposeInputs::new(
        &base,
        &sv,
        &crate::ElemOutcome::default(),
        &[],
        Default::default(),
    );
    let co = wfd_model::CoSpec::default();
    let y = base_scalar(
        &ctx,
        &base,
        crate::resolve::ABuckets { a: 1.65, a_w: 0.0 },
        1.0,
        &co,
    );
    for (s, sphys, r_sla, q, ye, sum) in [
        (3.0, 1.0, 3.42, [2.0, 2.0, 109.0], 1574.1, 5558.540625),
        (2.0, 0.0, 1.71, [2.0, 2.0, 55.0], 1049.4, 1934.83125),
    ] {
        let comp = compose(
            &ctx,
            &c,
            [0.0, 0.0, sphys],
            false,
            wfd_model::StatusSet::empty(),
        );
        assert!(close(comp.ratio[DamageType::IMP.index()], 0.05, 1e-12));
        assert!(close(comp.ratio[DamageType::SLA.index()], r_sla, 1e-12));
        assert_eq!(DamageType::IPS.map(|t| comp.ratio_q[t.index()] * 32.0), q);
        // 07 E-7.20: S_j scales B' (and Y0) of the strike.
        let ys = s * y.at(0.0);
        assert!(close(ys, ye, 1e-12));
        let w: f64 = comp.ratio_q.iter().map(|q| q * ys).sum();
        assert!(close(w, sum, 1e-12), "{w}");
        // W per type: 98.38125, 98.38125, 5361.778125 (GL1); 65.5875, 65.5875, 1803.65625 (GL3).
        let wt = |t: DamageType| comp.ratio_q[t.index()] * ys;
        let want = if s == 3.0 {
            [98.38125, 98.38125, 5361.778125]
        } else {
            [65.5875, 65.5875, 1803.65625]
        };
        for (t, x) in DamageType::IPS.iter().zip(want) {
            assert!(close(wt(*t), x, 1e-12), "{t:?} {}", wt(*t));
        }
    }
}

/// TV-07-29 (04 E-4.6): B_ref = 100, A = 1.65, adding CO with C = 1.60: a 200 % strike with r_in 0.36 has
/// Y = 100·2·2.65 + 0.36·2·100·1.60 = 645.2 (r_in 1: 850.0); a stanceless heavy strike H = 2.5 with column 0.40:
/// 822.5. The strike multiplier scales both terms of ScalarY, r_in the CO term only.
#[test]
fn resolve_tv_07_29_stance_co_ratio() {
    let rules = rules();
    let ctx = crate::StageCtx::new(&rules, CompatFlags::empty());
    let base = bv(&[(DamageType::SLA, 100.0)]);
    let y = base_scalar(
        &ctx,
        &base,
        crate::resolve::ABuckets { a: 1.65, a_w: 0.0 },
        1.0,
        &wfd_model::CoSpec::default(),
    );
    let strike = |s: f64, r_in: f64, c: f64| s * y.y_const + r_in * s * y.y_per_c * c;
    assert!(close(strike(2.0, 0.36, 1.6), 645.2, 1e-12));
    assert!(close(strike(2.0, 1.0, 1.6), 850.0, 1e-12));
    assert!(close(strike(2.5, 0.40, 1.6), 822.5, 1e-12));
}

/// TV-07-30: Vastilok `Ranged Attack` IMP 8.97, PUN 10.35, SLA 49.68, Multishot 9; Bullet Dance Neutral input 1
/// (125 % Ranged, physical ×1.25): q 5, 6, 29 (/32), per pellet Σ 107.8125, per shot 970.3125; without the physical
/// bonus q 4, 5, 23, 776.25 per shot.
#[test]
fn resolve_tv_07_30_gunblade_stance_physical() {
    use crate::resolve::{ComposeInputs, compose};
    let rules = rules();
    let ctx = crate::StageCtx::new(&rules, CompatFlags::empty());
    let base = bv(&[
        (DamageType::IMP, 8.97),
        (DamageType::PUN, 10.35),
        (DamageType::SLA, 49.68),
    ]);
    let sv = crate::stats::StatVec::ZERO.to_f64();
    let c = ComposeInputs::new(
        &base,
        &sv,
        &crate::ElemOutcome::default(),
        &[],
        Default::default(),
    );
    let y = base_scalar(
        &ctx,
        &base,
        crate::resolve::ABuckets::default(),
        1.0,
        &wfd_model::CoSpec::default(),
    );
    for (sphys, q, shot) in [
        (0.25, [5.0, 6.0, 29.0], 970.3125),
        (0.0, [4.0, 5.0, 23.0], 776.25),
    ] {
        let comp = compose(&ctx, &c, [sphys; 3], false, wfd_model::StatusSet::empty());
        assert_eq!(DamageType::IPS.map(|t| comp.ratio_q[t.index()] * 32.0), q);
        if sphys > 0.0 {
            // r = 0.1625, 0.1875, 0.9 (Σ q 1.25); B' = 69 × 1.25 = 86.25 per pellet.
            for (t, r) in [
                (DamageType::IMP, 0.1625),
                (DamageType::PUN, 0.1875),
                (DamageType::SLA, 0.9),
            ] {
                assert!(close(comp.ratio[t.index()], r, 1e-12), "{t:?}");
            }
            assert_eq!(comp.ratio_q.iter().sum::<f64>(), 1.25);
            assert!(close(1.25 * base.total, 86.25, 1e-12));
            let w: Vec<f64> = DamageType::IPS
                .iter()
                .map(|t| comp.ratio_q[t.index()] * 1.25 * y.at(0.0))
                .collect();
            assert_eq!(w, vec![13.4765625, 16.171875, 78.1640625]);
        }
        let per_pellet: f64 = comp.ratio_q.iter().map(|q| q * 1.25 * y.at(0.0)).sum();
        assert!(close(per_pellet * 9.0, shot, 1e-12), "{per_pellet}");
    }
}
