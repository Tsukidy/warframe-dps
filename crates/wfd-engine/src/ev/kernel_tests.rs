//! Tests of the EV kernel (08 E-8.9, E-8.10, E-8.2, E-8.27) on the mini fixture's worked example (00 §3.8) and on
//! synthetic attacks built from it (08 §17 vectors). The `external` cases of the twins name these tests (CONTRACTS.md
//! "T15a").

use wfd_model::{AttackIdx, DamageType, N_DT, N_ST, StatusType, View};

use super::*;
use crate::compile::{CompiledBuild, CompiledScenario};
use crate::resolve::tests::{game_data, input};
use crate::schedule::ShotFlags;
use crate::{Engine, EvalCtx, StageCtx};

pub(crate) fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

/// A ranged shot record at time `t`.
pub(crate) fn shot_at(attack: AttackIdx, index: u32, t: f64) -> ShotRec {
    ShotRec {
        attack,
        index,
        cycle_start: t,
        fire: t,
        hit: t,
        mag: 1,
        mag_index: index,
        ammo_before: 1.0,
        ammo_after: 0.0,
        cost: 1.0,
        flags: ShotFlags::default(),
        burst: 0,
        burst_pos: 0,
        spool_index: 0,
        rate: 1.0,
        pellets: 1.0,
        peacemaker_burst: 0,
        ramp: 1.0,
        strike_mult: 1.0,
        combo: 0.0,
        weight: 1.0,
        melee: None,
    }
}

/// A scenario of the mini fixture compiled to L2 with its first build attack resolved.
pub(crate) struct Fixture {
    pub gd: wfd_data::GameData,
    pub cs: CompiledScenario,
    pub cb: CompiledBuild,
    pub ra: ResolvedAttack,
}

impl Fixture {
    pub(crate) fn load(file: &str) -> Fixture {
        let gd = game_data();
        let inp = input(file);
        let (r, _) = gd.resolve(&inp).expect("the scenario resolves");
        let e = Engine::new(gd.bundle());
        let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
        let cb = e.compile_build(&cs, &r.build).expect("L2");
        let ra = e.resolve(&cs, &cb, cb.attacks[0]);
        Fixture { gd, cs, cb, ra }
    }

    pub(crate) fn braton() -> Fixture {
        Fixture::load("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json")
    }

    pub(crate) fn cx(&self) -> EvalCtx<'_> {
        EvalCtx {
            stage: StageCtx::new(&self.gd.bundle().rules, self.cs.profile),
            cs: &self.cs,
            coeffs: &self.cb.coeffs[0],
            conditions: &self.cb.conditions,
        }
    }

    pub(crate) fn mechs(&self) -> SmallVec<[MechInst; 4]> {
        crate::mechanics::instances(self.gd.bundle(), &self.cs, &self.cb.mechanics[0], &self.ra)
    }
}

/// The state with certain stacks `n` of the statuses listed (state B of 00 §3.8 step 9).
fn with_certain(ra: &ResolvedAttack, view: View, stacks: &[(StatusType, u8)]) -> EvState {
    let mut p = fresh_point();
    for (s, n) in stacks {
        p.certain[s.index()] = *n;
    }
    EvState::of(&p, ra, view)
}

#[test]
fn tv_00_01_steps_5_and_9_expected_damage_per_pellet() {
    // 00 §3.8 step 5 (state A, fresh target, armored health): E[c] 2.0203224, per pellet 394.7458, per shot × 1.9 =
    // 750.0170. Step 9 (state B, 10 COR and 5 PUN certain): A_eff 271, DR 0.285132, CC 0.55, k = 0 per type 9.634807,
    // 35.327626, 61.020445, 279.409406 (Σ 385.392284), E[c] 2.8705911, per pellet 1106.3037.
    let f = Fixture::braton();
    let cx = f.cx();
    let mechs = f.mechs();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let a = EvState::fresh(&f.ra, View::Armor);
    let ev = event(&cx, &mechs, &f.ra, &shot, &a, View::Armor);
    assert_eq!(ev.instances.len(), 2);
    assert!(
        close(ev.instances[0].e_c, 2.0203224, 5e-8),
        "{}",
        ev.instances[0].e_c
    );
    assert!(
        (ev.instances[0].direct - 394.7458).abs() < 5e-5,
        "{}",
        ev.instances[0].direct
    );
    assert!((ev.instances[1].w - 0.9).abs() < 1e-12);
    assert!((ev.direct - 750.0170).abs() < 5e-5, "{}", ev.direct);
    // State B.
    let b = with_certain(
        &f.ra,
        View::Armor,
        &[(StatusType::COR, 10), (StatusType::PUN, 5)],
    );
    let arm = ArmModel::of(&cx.stage, &f.ra, &f.cs.enemy, 0.0);
    assert!(close(arm.armor(10, 0), 271.0, 1e-12));
    assert!((crate::enemy::armor::armor_dr(arm.armor(10, 0)) - 0.285132).abs() < 5e-7);
    let part = f.ra.part.direct;
    let cm = CritModel::of(&cx.stage, &f.ra, &part, false, true, CritDeltas::default());
    assert!(close(cm.cc(5), 0.55, 1e-12));
    let spec = InstanceSpec {
        kind: InstanceKind::Direct,
        w: 1.0,
        pellet: 0,
        radial: false,
    };
    let ie = instance(
        &cx,
        &mechs,
        &f.ra,
        &shot,
        &spec,
        &b,
        &Siblings::default(),
        View::Armor,
        0.0,
    );
    assert!(close(ie.e_c, 2.8705911, 5e-8), "{}", ie.e_c);
    assert!((ie.direct - 1106.3037).abs() < 5e-5, "{}", ie.direct);
    // k = 0 per type: the direct damage over E[c].
    let k0: [f64; N_DT] = ie.per_type.map(|x| x / ie.e_c);
    let want = [
        (DamageType::IMP, 9.634807),
        (DamageType::PUN, 35.327626),
        (DamageType::SLA, 61.020445),
        (DamageType::COR, 279.409406),
    ];
    for (t, w) in want {
        assert!((k0[t.index()] - w).abs() < 5e-7, "{t:?}: {}", k0[t.index()]);
    }
    assert!((k0.iter().sum::<f64>() - 385.392284).abs() < 5e-7);
}

#[test]
fn tv_00_01_step_8_proc_rates() {
    // 00 §3.8 step 8: w = IMP 0.022222, PUN 0.122222, SLA 0.211111, COR 0.644444; 29.1232 pellets/s; procs per second
    // IMP 0.168267, PUN 0.925471, SLA 1.598540, COR 4.879754; per shot COR 0.318356, PUN 0.060378.
    let f = Fixture::braton();
    let cx = f.cx();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let ev = event(
        &cx,
        &f.mechs(),
        &f.ra,
        &shot,
        &EvState::fresh(&f.ra, View::Armor),
        View::Armor,
    );
    let w = f.ra.status.w;
    for (s, x) in [
        (StatusType::IMP, 0.022222),
        (StatusType::PUN, 0.122222),
        (StatusType::SLA, 0.211111),
        (StatusType::COR, 0.644444),
    ] {
        assert!((w[s.index()] - x).abs() < 5e-7, "{s:?}");
    }
    let pellets_per_s = f.ra.ms * f.ra.firing.efr;
    assert!(close(pellets_per_s, 29.1232, 1e-9), "{pellets_per_s}");
    for (s, x) in [
        (StatusType::IMP, 0.168267),
        (StatusType::PUN, 0.925471),
        (StatusType::SLA, 1.598540),
        (StatusType::COR, 4.879754),
    ] {
        let rate = ev.eta[s.index()] * f.ra.firing.efr;
        assert!((rate - x).abs() < 5e-7, "{s:?}: {rate}");
    }
    assert!((ev.eta[StatusType::COR.index()] - 0.318356).abs() < 5e-7);
    assert!((ev.eta[StatusType::PUN.index()] - 0.060378).abs() < 5e-7);
    // 08 §13 step 1: exact per-event presence π_PUN 0.059469, π_COR 0.293088 (E-8.2).
    assert!((ev.pi[StatusType::PUN.index()] - 0.059469).abs() < 5e-7);
    assert!((ev.pi[StatusType::COR.index()] - 0.293088).abs() < 5e-7);
}

#[test]
fn tv_00_01_step_10_state_a() {
    // 00 §3.8 step 10, state A, direct only: burst = 394.7458 × 29.1232 = 11,496.26; sustained × ρ = 7,986.83.
    let f = Fixture::braton();
    let cx = f.cx();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let ev = event(
        &cx,
        &f.mechs(),
        &f.ra,
        &shot,
        &EvState::fresh(&f.ra, View::Armor),
        View::Armor,
    );
    let burst = ev.direct * f.ra.firing.efr;
    let sustained = burst * f.ra.firing.duty;
    assert!((burst - 11496.26).abs() < 5e-3, "{burst}");
    assert!((sustained - 7986.83).abs() < 5e-3, "{sustained}");
}

#[test]
fn point_form_matches_the_event_pellets() {
    // The frozen `point` evaluates pellet j with the earlier pellets of the same attack as siblings.
    let f = Fixture::braton();
    let cx = f.cx();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let inst = crate::instance::Instance {
        kind: InstanceKind::Direct,
        anchor: Anchor::default(),
        attack: f.ra.attack,
        shot: &shot,
    };
    let mut st = fresh_point();
    st.n_ext = f.ra.status.n_ext;
    let p0 = point(&cx, &f.ra, &inst, &st, View::Armor);
    assert!((p0.direct - 394.7458).abs() < 5e-5);
    // The Slash DoT per proc at the fresh state: 6 ticks of (143.7625·E[c] + 1)·0.35·1.55, Cinematic on armored
    // health (00 §3.8 steps 5-6; the point form gives one tick at τ).
    let tick = (143.7625 * 2.0203224 + 1.0) * 0.35 * 1.55;
    assert!(
        close(p0.dot_per_proc[StatusType::SLA.index()], tick, 1e-7),
        "{}",
        p0.dot_per_proc[StatusType::SLA.index()]
    );
    st.pellet = 1;
    let p1 = point(&cx, &f.ra, &inst, &st, View::Armor);
    assert!((p1.direct - p0.direct).abs() < 1e-9, "no CO: pellets equal");
    let _ = N_ST;
}

/// A synthetic attack of base 100 of one neutral type (SLA on the fixture's Lancer: φ 1) with no crit, no CO, no
/// status, MS 1: the vectors of 08 §17 set the terms they need.
pub(crate) fn plain_attack(f: &Fixture) -> ResolvedAttack {
    let mut ra = f.ra;
    let mut base = [0.0; N_DT];
    base[DamageType::SLA.index()] = 100.0;
    ra.base = base;
    ra.base_total = 100.0;
    ra.base_ref = 100.0;
    ra.ratio = base.map(|x| x / 100.0);
    ra.ratio_q = ra.ratio;
    ra.ratio_q_og = None;
    ra.a = 0.0;
    ra.a_w = 0.0;
    ra.g_f = 1.0;
    ra.faction = 0.0;
    ra.g = 1.0;
    ra.g_extra_pellets = 1.0;
    ra.co.behaviour = wfd_model::CoBehaviour::None;
    ra.co.rho = 1.0;
    ra.co.b_co = 100.0;
    ra.co.c_status = 0.0;
    ra.co.c_flat = 0.0;
    ra.co.c_cold = 0.0;
    ra.co.kappa = 1.0;
    ra.co.c_x = 0.0;
    ra.co.count = wfd_model::CoCountMode::Expected;
    ra.crit.cc0 = 0.0;
    ra.crit.cc_base_add = 0.0;
    ra.crit.cc_rel = 0.0;
    ra.crit.cc_abs = 0.0;
    ra.crit.cc_floor = 0.0;
    ra.crit.cc_final_mul = 1.0;
    ra.crit.cc = 0.0;
    ra.crit.p_vig = 0.0;
    ra.crit.doughty = 0.0;
    ra.ms = 1.0;
    ra.status.sc = 0.0;
    ra.status.w = [0.0; N_ST];
    ra.status.w_og = None;
    ra.status.forced = [0.0; N_ST];
    ra.xh = Default::default();
    ra
}

fn adding_co(ra: &mut ResolvedAttack, b_co: f64) {
    ra.co.behaviour = wfd_model::CoBehaviour::Adding;
    ra.co.c_status = b_co;
}

fn poisson_state(ra: &ResolvedAttack, view: View, mus: &[(StatusType, f64)]) -> EvState {
    let mut p = fresh_point();
    for (s, mu) in mus {
        p.mu[s.index()] = *mu;
        p.z[s.index()] = (-mu).exp();
    }
    EvState::of(&p, ra, view)
}

#[test]
fn tv_08_09_co_count_with_a_correlated_factor() {
    // Adding CO (Y0 265, β 100, b_co 0.8), health view; μ_VIR 1.5, μ_SLA 0.7 (Poisson); 2 pellets each applying Toxin
    // with A 0.3: E[n_0] 1.2802845361, E[D_0] 736.3804759409; E[n_1] 1.5802845361, E[D_1] 783.3641292859; shot
    // 1519.7446052267; MS 1.5: 1128.0625405838.
    let f = Fixture::braton();
    let cx = f.cx();
    let mut ra = plain_attack(&f);
    ra.a = 1.65;
    adding_co(&mut ra, 0.8);
    ra.ms = 2.0;
    ra.status.sc = 0.3;
    ra.status.w[StatusType::TOX.index()] = 1.0;
    let st = poisson_state(
        &ra,
        View::Health,
        &[(StatusType::VIR, 1.5), (StatusType::SLA, 0.7)],
    );
    let shot = shot_at(ra.attack, 0, 0.0);
    let ev = event(&cx, &[], &ra, &shot, &st, View::Health);
    let i = &ev.instances;
    assert!(close(i[0].e_n, 1.2802845361, 5e-11), "{}", i[0].e_n);
    assert!(close(i[0].direct, 736.3804759409, 5e-11), "{}", i[0].direct);
    assert!(close(i[1].e_n, 1.5802845361, 5e-11), "{}", i[1].e_n);
    assert!(close(i[1].direct, 783.3641292859, 5e-11), "{}", i[1].direct);
    assert!(close(ev.direct, 1519.7446052267, 5e-11), "{}", ev.direct);
    ra.ms = 1.5;
    let ev = event(&cx, &[], &ra, &shot, &st, View::Health);
    assert!(close(ev.direct, 1128.0625405838, 5e-11), "{}", ev.direct);
}

fn melee_hit() -> crate::schedule::MeleeHit {
    crate::schedule::MeleeHit {
        kind: crate::schedule::MeleeKind::Light,
        input: 0,
        strike: 0,
        s_phys: [0.0; 3],
        forced: [0.0; N_ST],
        r_in: 1.0,
        heavy: 0,
        m: 1.0,
        m_dmg: 1.0,
        m_b: 1.0,
        gain: 0.0,
        gain_extra: 0.0,
        n_anim: 0,
        n_thr: 0,
        gunblade_pellets: false,
        cc: crate::schedule::CcMask::NONE,
    }
}

fn mech(json: serde_json::Value, magnitude: f64) -> MechInst {
    crate::mechanics::bare_inst(
        serde_json::from_value(json).expect("a mechanic"),
        magnitude,
        crate::stats::EffectRef {
            item: wfd_model::ItemId(0),
            effect: 0,
        },
        wfd_model::EffectKey::new("test#m"),
    )
}

#[test]
fn tv_08_28_melee_duplicate_in_ev() {
    // One melee hit, fresh target, health view, B' = B_ref = 100, Adding CO 0.5, CC 0.6, CDM 2.0, one forced Slash,
    // Melee Duplicate rank 5: parent 160; copy w 0.6 with n = 1, Y 150: 144; direct 304. With Toxic Lash (p_xh 0.60):
    // the parent's extra hit 96, the duplicated extra hit 72, no melee copy: 328.
    let f = Fixture::braton();
    let nik = Fixture::load("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json");
    let cx = f.cx();
    let mut ra = plain_attack(&f);
    adding_co(&mut ra, 0.5);
    ra.melee = nik.ra.melee;
    ra.crit.cc0 = 0.6;
    ra.crit.cc = 0.6;
    ra.crit.q.q = 2.0;
    ra.crit.q_cond.q = 2.0;
    ra.crit.cd_rel = 0.0;
    ra.crit.cd_abs = 0.0;
    ra.crit.m_cdf = 1.0;
    ra.crit.theta_p = None;
    ra.status.forced[StatusType::SLA.index()] = 1.0;
    let mut shot = shot_at(ra.attack, 0, 0.0);
    shot.melee = Some(melee_hit());
    let dup = mech(
        serde_json::json!({ "repeat_hit": { "on": { "crit_tier_eq": 1 } } }),
        1.0,
    );
    let st = EvState::fresh(&ra, View::Health);
    let ev = event(
        &cx,
        std::slice::from_ref(&dup),
        &ra,
        &shot,
        &st,
        View::Health,
    );
    assert!(close(ev.direct, 160.0, 1e-12), "{}", ev.direct);
    assert!(close(ev.duplicate, 144.0, 1e-12), "{}", ev.duplicate);
    assert!(close(ev.damage(), 304.0, 1e-12), "{}", ev.damage());
    // Toxic Lash on melee (p_xh 0.30 × 2.0).
    ra.xh[0] = crate::resolve::ExtraHitResolved {
        p: 0.6,
        ty: Some(DamageType::TOX),
        part: false,
        status: crate::resolve::XhProc::Forced(StatusType::TOX),
        dur_add: 0.0,
        on_pellet: true,
        on_detonation: false,
    };
    let mut lash = mech(
        serde_json::json!({ "extra_hit": {
            "element": "TOX", "part": "once", "status": "forced", "melee_factor": 2.0, "status_duration_add": 0.0,
            "triggers": ["pellet_hit"] } }),
        0.3,
    );
    lash.xh_slot = Some(0);
    let ev = event(&cx, &[lash, dup], &ra, &shot, &st, View::Health);
    assert!(close(ev.duplicate, 0.0, 1e-12), "no melee copy");
    assert!(close(ev.damage(), 328.0, 1e-12), "{}", ev.damage());
}

#[test]
fn tv_04_28_melee_duplicate_instances_per_parent() {
    // Instances per parent 1 + p_dup·P(k = 1), p_vig = 0: rank 5, CC 0.6 → 1.6; CC 1.4 → 1.6; CC 2.5 → 1.0; rank 0
    // (p_dup 0.25), CC 0.6 → 1.15.
    let f = Fixture::braton();
    let nik = Fixture::load("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json");
    let cx = f.cx();
    let mut ra = plain_attack(&f);
    ra.melee = nik.ra.melee;
    ra.crit.q.q = 2.0;
    ra.crit.q_cond.q = 2.0;
    ra.crit.cd_rel = 0.0;
    ra.crit.cd_abs = 0.0;
    ra.crit.m_cdf = 1.0;
    let mut shot = shot_at(ra.attack, 0, 0.0);
    shot.melee = Some(melee_hit());
    for (cc, p, want) in [
        (0.6, 1.0, 1.6),
        (1.4, 1.0, 1.6),
        (2.5, 1.0, 1.0),
        (0.6, 0.25, 1.15),
    ] {
        ra.crit.cc0 = cc;
        ra.crit.cc = cc;
        let dup = mech(
            serde_json::json!({ "repeat_hit": { "on": { "crit_tier_eq": 1 } } }),
            p,
        );
        let ev = event(
            &cx,
            std::slice::from_ref(&dup),
            &ra,
            &shot,
            &EvState::fresh(&ra, View::Health),
            View::Health,
        );
        let n: f64 = ev.instances.iter().map(|i| i.w).sum();
        assert!(close(n, want, 1e-12), "cc {cc} p {p}: {n}");
    }
}

#[test]
fn tv_08_30_ragdoll_mixing() {
    // Entries (0, 0.4), (2.5, 0.5), D_RAG 3: ρ at 1.0, 2.9, 3.0, 5.5 = 0.4, 0.7, 0.5, 0. The shot at 2.9 (ρ 0.7):
    // 3 pellets, SC 0.5, w IMP 0.4, SLA 0.6, Adding CO 0.5, B' = 100: E[n] 0, 0.36, 0.618; pellet 2 130.9; shot 348.9;
    // π_IMP 0.1464, η_IMP 0.18.
    let entries = [(0.0, 0.4), (2.5, 0.5)];
    for (t, want) in [(1.0, 0.4), (2.9, 0.7), (3.0, 0.5), (5.5, 0.0)] {
        assert!(close(ragdoll_rho(&entries, t), want, 1e-12), "t {t}");
    }
    let f = Fixture::braton();
    let cx = f.cx();
    let mut ra = plain_attack(&f);
    adding_co(&mut ra, 0.5);
    ra.ms = 3.0;
    ra.status.sc = 0.5;
    ra.status.w[StatusType::IMP.index()] = 0.4;
    ra.status.w[StatusType::SLA.index()] = 0.6;
    let mut st = EvState::fresh(&ra, View::Health);
    st.point.rag = ragdoll_rho(&entries, 2.9);
    let shot = shot_at(ra.attack, 0, 2.9);
    let ev = event(&cx, &[], &ra, &shot, &st, View::Health);
    let n: Vec<f64> = ev.instances.iter().map(|i| i.e_n).collect();
    assert!(
        close(n[0], 0.0, 1e-12) && close(n[1], 0.36, 1e-12) && close(n[2], 0.618, 1e-12),
        "{n:?}"
    );
    assert!(close(ev.instances[2].direct, 130.9, 1e-12));
    assert!(close(ev.direct, 348.9, 1e-12), "{}", ev.direct);
    assert!(
        close(ev.pi[StatusType::IMP.index()], 0.1464, 1e-12),
        "{}",
        ev.pi[StatusType::IMP.index()]
    );
    assert!(close(ev.eta[StatusType::IMP.index()], 0.18, 1e-12));
}

#[test]
fn tv_08_31_cold_count_with_earlier_pellets() {
    // Live Cold before the shot Poisson(1.2); pellets 0 and 1 each deliver one Cold proc with probability 0.3: for
    // pellet 2 K_2 has mean 0.6, P(K_2 = 0) 0.49, λ° 0.3343447296; E[n_COL,2] cap 10: 1.7999986475; cap 4 (overguard
    // view): 1.7600432783; P(n_COL,2 ≥ 1) = 0.8524148362.
    let f = Fixture::braton();
    let cx = f.cx();
    let mut ra = plain_attack(&f);
    ra.ms = 3.0;
    ra.status.sc = 0.3;
    ra.status.w[StatusType::COL.index()] = 1.0;
    ra.status.caps_og[StatusType::COL.index()] = 4;
    let shot = shot_at(ra.attack, 0, 0.0);
    for (view, want) in [
        (View::Health, 1.7999986475),
        (View::Overguard, 1.7600432783),
    ] {
        let st = poisson_state(&ra, view, &[(StatusType::COL, 1.2)]);
        let ev = event(&cx, &[], &ra, &shot, &st, view);
        let e = ev.instances[2].e_n_col;
        assert!(close(e, want, 5e-11), "{view:?}: {e}");
    }
    // The sibling Cold count of pellet 2 and the Shattering Frost presence.
    let mut pass = SiblingPass::default();
    let mut a = [0.0; N_ST];
    a[StatusType::COL.index()] = 0.3;
    for _ in 0..2 {
        pass.add(1.0, &a, &a, &[0.0; N_ST]);
    }
    let k = pass.siblings().k_col.live();
    assert!(close(k.lambda0(), 0.3343447296, 5e-11));
    let p_ge1 = 1.0 - (-1.2f64).exp() * k.p_zero();
    assert!(close(p_ge1, 0.8524148362, 5e-11));
}

#[test]
fn tv_06_27_child_counts_and_gates() {
    use crate::resolve::ChildLink;
    // Kuva Bramma (projectile arrow, E[p] = MS = 1.6): "Radial Attack" 1, "Cluster Bomb Contact" 3 per arrow (first
    // split), "Cluster Bomb Explosion" 1 per contact: 1.6, 4.8, 4.8 per shot.
    let link = |parent: Option<u8>, per_projectile: bool, split: f64| ChildLink {
        parent,
        per_projectile,
        split,
        ..ChildLink::default()
    };
    let bramma = [
        link(None, true, 1.0),
        link(None, true, 3.0),
        link(Some(1), false, 1.0),
    ];
    let per_shot: Vec<f64> = (0..3)
        .map(|k| child_instances(&bramma, k, 1.6, false, true))
        .collect();
    assert!(
        close(per_shot[0], 1.6, 1e-12)
            && close(per_shot[1], 4.8, 1e-12)
            && close(per_shot[2], 4.8, 1e-12)
    );
    // Zymos: "Headshot Explosion" (headshot-only, stun-gated) → 6 spore contacts → 1 explosion per contact. T-03 =
    // body: 0 explosions; head on a stunnable target: 1 explosion, 6 spore contacts per projectile; on an overguarded
    // target: 1 explosion, 0 spores.
    let gated = |parent: Option<u8>, split: f64| ChildLink {
        needs_head: true,
        needs_stun: true,
        ..link(parent, parent.is_none(), split)
    };
    let zymos = [gated(None, 1.0), gated(Some(0), 6.0), gated(Some(1), 1.0)];
    assert!(close(
        child_instances(&zymos, 0, 1.0, false, true),
        0.0,
        0.0
    ));
    assert!(close(
        child_instances(&zymos, 1, 1.0, false, true),
        0.0,
        0.0
    ));
    assert!(close(
        child_instances(&zymos, 0, 1.0, true, true),
        1.0,
        1e-12
    ));
    assert!(close(
        child_instances(&zymos, 1, 1.0, true, true),
        6.0,
        1e-12
    ));
    assert!(close(
        child_instances(&zymos, 0, 1.0, true, false),
        1.0,
        1e-12
    ));
    assert!(close(
        child_instances(&zymos, 1, 1.0, true, false),
        0.0,
        0.0
    ));
    assert!(close(
        child_instances(&zymos, 2, 1.0, true, false),
        0.0,
        0.0
    ));
}

#[test]
fn tv_00_01_step_10_state_b() {
    // 00 §3.8 step 10, state B (10 COR and 5 PUN taken as certain): direct burst 32,219.10; Slash DoT by Little's law
    // 1.598540 procs/s × 6 ticks × (143.7625 × 2.8705911 + 1) × 0.35 × 1.55 = 2,152.50; burst 34,371.60; sustained
    // × ρ 23,879.07.
    let f = Fixture::braton();
    let cx = f.cx();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let b = with_certain(
        &f.ra,
        View::Armor,
        &[(StatusType::COR, 10), (StatusType::PUN, 5)],
    );
    let ev = event(&cx, &f.mechs(), &f.ra, &shot, &b, View::Armor);
    let efr = f.ra.firing.efr;
    let direct = ev.direct * efr;
    assert!((direct - 32219.10).abs() < 5e-3, "{direct}");
    // Slash ticks are Cinematic: no armor, no Viral here (F = 1); no cap on the Lancer.
    let dot: f64 = ev
        .dots
        .iter()
        .filter(|d| d.status == StatusType::SLA)
        .map(|d| f64::from(d.ticks) * d.tick(1.0, &|_| 1.0))
        .sum::<f64>()
        * efr;
    assert!((dot - 2152.50).abs() < 5e-3, "{dot}");
    let burst = direct + dot;
    assert!((burst - 34371.60).abs() < 5e-3, "{burst}");
    assert!((burst * f.ra.firing.duty - 23879.07).abs() < 5e-3);
}

/// One instance of the Braton fixture's attack `ra` at the state `es` with the dynamic terms `coeffs`.
fn one_instance(
    f: &Fixture,
    ra: &ResolvedAttack,
    es: &EvState,
    view: View,
    coeffs: &[crate::stats::Coeff],
) -> InstanceEv {
    let cx = EvalCtx {
        stage: StageCtx::new(&f.gd.bundle().rules, f.cs.profile),
        cs: &f.cs,
        coeffs,
        conditions: &[],
    };
    let shot = shot_at(ra.attack, 0, 0.0);
    let spec = InstanceSpec {
        kind: InstanceKind::Direct,
        w: 1.0,
        pellet: 0,
        radial: false,
    };
    instance(
        &cx,
        &[],
        ra,
        &shot,
        &spec,
        es,
        &Siblings::default(),
        view,
        0.0,
    )
}

fn a_term(coef: f64, vars: &[StateVar]) -> crate::stats::Coeff {
    crate::stats::Coeff {
        slot: wfd_model::StatKey::BaseDmg.index() as u16,
        coef,
        vars: vars.iter().cloned().collect(),
    }
}

#[test]
fn hit_outcome_gates_weigh_the_kernel_rows() {
    // engine.md §7.1, domain-model.md §11.1 `OutcomeFilter` (R-2 construct, unit tests from the 04 rows: Laetum-style
    // "on a plain hit" and crit-tier gates): a gated +0.5 A applies only on the tiers of its crit filter, weighted by
    // the probability of its proc filter, inside the crit sum: D = D0 + P_S·(D_on − D0)·E[c·1{k ∈ F}]/E[c] at a state
    // whose Y does not read the tier (the fresh target, pellet 0).
    use wfd_model::{CritOutcome as C, ProcOutcome as P};
    let f = Fixture::braton();
    let es = EvState::fresh(&f.ra, View::Armor);
    let base = one_instance(&f, &f.ra, &es, View::Armor, &[]);
    let on = one_instance(&f, &f.ra, &es, View::Armor, &[a_term(0.5, &[])]);
    assert!(on.direct > base.direct);
    assert!(base.p_none > 0.0 && base.p_none < 1.0, "{}", base.p_none);
    let t = &base.tiers;
    let mass = |filt: C| -> f64 {
        (0..crate::ev::joint::MAX_TIERS)
            .filter(|i| tier_in(filt, t.base + *i as u32))
            .map(|i| t.c_mass[i])
            .sum::<f64>()
            / t.mean_c()
    };
    for crit in [
        C::Any,
        C::None,
        C::Exactly(1),
        C::Exactly(2),
        C::AtLeast(1),
        C::AtLeast(2),
    ] {
        for status in [P::Any, P::None, P::Some] {
            let g = one_instance(
                &f,
                &f.ra,
                &es,
                View::Armor,
                &[a_term(0.5, &[StateVar::Outcome { crit, status }])],
            );
            let p_s = match status {
                P::Any => 1.0,
                P::None => base.p_none,
                P::Some => 1.0 - base.p_none,
            };
            let want = base.direct + p_s * (on.direct - base.direct) * mass(crit);
            assert!(
                close(g.direct, want, 1e-12),
                "{crit:?} {status:?}: {} {want}",
                g.direct
            );
        }
    }
    // The plain-hit probability: P(k = 0)·P(no proc) (no mechanics: the own procs, independent of the tier).
    assert!(close(base.p_plain, t.p_tier(0) * base.p_none, 1e-12));
    assert!(close(base.p_tier1, t.p_tier(1), 1e-15));
}

#[test]
fn tv_08_25b_spiteful_defilement_through_the_kernel() {
    // 08 TV-08-25(b) on `instance` (E-8.9 step 4a wired into the kernel): CC(n_P) = 0.30 + 0.05·n_PUN, CDM0 2.0
    // without quantization, +1.0 ΣCD_abs while n < 3 (a kernel-row term with `DistinctBelow(3)`), n the presence count
    // of VIR (capped Poisson 1.5, cap 10), SLA (Poisson 0.7), PUN (capped Poisson 3.0, cap 5) and COL (capped Poisson
    // 1.5, cap 10, Frozen at 10), no CO: E[c·Vir] = 3.0838353460, so the direct damage is the unconditioned one ×
    // 3.0838353460 / (E[c]·E[Vir]) on the health view. Linearizing the predicate at P(n < 3) is +1.73 %.
    let f = Fixture::braton();
    let mut ra = f.ra;
    ra.crit.cc0 = 0.30;
    ra.crit.cc_base_add = 0.0;
    ra.crit.cc_rel = 0.0;
    ra.crit.cc_abs = 0.0;
    ra.crit.cc_floor = 0.0;
    ra.crit.cc_final_mul = 1.0;
    ra.crit.cc = 0.30;
    ra.crit.q.q = 2.0;
    ra.crit.q_cond.q = 2.0;
    ra.crit.theta_p = None;
    ra.crit.cd_rel = 0.0;
    ra.crit.cd_abs = 0.0;
    ra.crit.m_cdf = 1.0;
    ra.crit.p_vig = 0.0;
    ra.crit.doughty = 0.0;
    ra.part.direct.h = 1.0;
    ra.part.direct.tier_add = 0;
    ra.part.direct.crit_disabled = false;
    ra.co.behaviour = wfd_model::CoBehaviour::None;
    ra.status.n_ext = [0; N_ST];
    let mut es = EvState::fresh(&ra, View::Health);
    es.live[StatusType::PUN.index()] = LiveCount::poisson(3.0, 5);
    es.live[StatusType::COL.index()] = LiveCount::poisson(1.5, 10);
    es.live[StatusType::VIR.index()] = LiveCount::poisson(1.5, 10);
    es.live[StatusType::SLA.index()] = LiveCount::poisson(0.7, crate::status::CAP_UNBOUNDED);
    let ctx = StageCtx::new(&f.gd.bundle().rules, f.cs.profile);
    let cm = CritModel::of(
        &ctx,
        &ra,
        &ra.part.direct,
        false,
        true,
        CritDeltas::default(),
    );
    assert!(close(cm.punc_per, 0.05, 1e-15));
    let one = |_: u32| 1.0;
    let e_c = cm.expect(
        &es.live[StatusType::PUN.index()],
        &es.live[StatusType::COL.index()],
        &one,
        &one,
        &one,
    );
    let e_vir = es.live[StatusType::VIR.index()].expect(|n| crate::enemy::debuff_mult(n as u8));
    let d0 = one_instance(&f, &ra, &es, View::Health, &[]);
    let term = crate::stats::Coeff {
        slot: wfd_model::StatKey::CdAbs.index() as u16,
        coef: 1.0,
        vars: smallvec::smallvec![StateVar::DistinctBelow(3)],
    };
    let d1 = one_instance(&f, &ra, &es, View::Health, &[term]);
    let got = d1.direct / d0.direct * e_c * e_vir;
    assert!(close(got, 3.083835346, 1e-9), "{got}");
}

#[test]
fn point_with_calls_the_mechanics() {
    // engine.md §7.1: the point form with the attack's mechanics calls them with the instance's expected outcome; the
    // frozen form is the same without mechanics.
    let f = Fixture::braton();
    let cx = f.cx();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let inst = Instance {
        kind: InstanceKind::Direct,
        anchor: Anchor { a: 0, i: 0, j: 0 },
        attack: f.ra.attack,
        shot: &shot,
    };
    let st = fresh_point();
    let bare = point(&cx, &f.ra, &inst, &st, View::Armor);
    let none = point_with(&cx, &[], &f.ra, &inst, &st, View::Armor);
    assert_eq!(bare, none);
    let with = point_with(&cx, &f.mechs(), &f.ra, &inst, &st, View::Armor);
    let ev = event(
        &cx,
        &f.mechs(),
        &f.ra,
        &shot,
        &EvState::fresh(&f.ra, View::Armor),
        View::Armor,
    );
    assert!(close(with.direct, ev.instances[0].direct, 1e-12));
    assert!(close(with.extra, ev.instances[0].extra, 1e-12));
}

#[test]
fn zero_delay_children_join_the_event_after_the_pellets() {
    // 08 §4.2: a child instance at the same time as its parent's pellets belongs to the parent's shot and is processed
    // after all pellets; E-8.10 counts it among the instances j′ < j of later ones. A synthetic child (the attack itself,
    // 1.5 instances per shot): the pellets are unchanged, the children see every pellet as a sibling, their damage is
    // reported apart and their procs join the event's.
    let f = Fixture::braton();
    let cx = f.cx();
    let mechs = f.mechs();
    let shot = shot_at(f.ra.attack, 0, 0.0);
    let es = EvState::fresh(&f.ra, View::Armor);
    let plain = event(&cx, &mechs, &f.ra, &shot, &es, View::Armor);
    let child = ChildUnit {
        cx,
        ra: &f.ra,
        mechs: &mechs,
        n: 1.5,
    };
    let unit = event_unit(&cx, &mechs, &f.ra, &shot, &es, View::Armor, &[child]);
    assert!(close(unit.direct, plain.direct, 1e-15));
    assert_eq!(unit.instances.len(), plain.instances.len());
    assert_eq!(unit.child.len(), 1);
    // The first child instance has the whole shot's pellets as siblings: its CO count is the last pellet's or more.
    assert!(unit.child[0] > 0.0);
    let one = plain.instances[0].direct + plain.instances[0].extra;
    assert!(
        unit.child[0] > one && unit.child[0] < 2.0 * one * 1.5,
        "{} {one}",
        unit.child[0]
    );
    for s in StatusType::ALL {
        let i = s.index();
        assert!(unit.eta[i] >= plain.eta[i] - 1e-15);
        assert!(unit.pi[i] >= plain.pi[i] - 1e-15);
    }
    assert!(unit.dots.iter().any(|d| d.owner == 1) == plain.dots.iter().any(|d| d.owner == 0));
}

#[test]
fn t26_heat_inherit_outside_t43_sets_the_heat_value() {
    // 03 §10.3, TV-03-33 (T15c; the item T15b found missing): T-26 heatInherit v = 0.9 without T-43 external Heat. The
    // weapon's own E^dot_HEA = 0 and F = 0.3: every own Heat proc's tick multiplier takes E^dot = v and F_tick = F_inh,
    // so v_e of E-8.2 scales by (1 + 0.9)·(1 + F_inh)/(1 + 0.3): 1.9/1.3 with F_inh unset, 1.9 with F_inh = 0.3; the
    // compat flag D-028 keeps F_tick = F (1.9). Unset (v = 0) changes nothing.
    let f = Fixture::braton();
    let cx = f.cx();
    let mut ra = plain_attack(&f);
    ra.faction = 0.3;
    ra.status.sc = 1.0;
    ra.status.w[StatusType::HEA.index()] = 1.0;
    let k = crate::status::rules::k_dot(&cx.stage, StatusType::HEA);
    ra.status.dot_k[StatusType::HEA.index()] = k;
    let shot = shot_at(ra.attack, 0, 0.0);
    let es = EvState::fresh(&ra, View::Health);
    let v = |ra: &ResolvedAttack, cx: &EvalCtx| event(cx, &[], ra, &shot, &es, View::Health).heat_v;
    let v0 = v(&ra, &cx);
    assert!(v0 > 0.0);
    ra.status.heat_inherit = 0.9;
    assert!(
        close(v(&ra, &cx) / v0, 1.9 / 1.3, 1e-12),
        "{}",
        v(&ra, &cx) / v0
    );
    ra.status.heat_inherit_faction = 0.3;
    assert!(close(v(&ra, &cx) / v0, 1.9, 1e-12));
    let compat = EvalCtx {
        stage: StageCtx::new(
            &f.gd.bundle().rules,
            wfd_model::CompatFlags::D028_HEAT_INHERIT,
        ),
        ..cx
    };
    ra.status.heat_inherit_faction = 0.0;
    let v0c = {
        let mut r = ra;
        r.status.heat_inherit = 0.0;
        v(&r, &compat)
    };
    assert!(close(v(&ra, &compat) / v0c, 1.9, 1e-12));
    // Under T-43 the kernel leaves v to the walks (`external_heat_x`), which apply the same rule once.
    ra.status.n_ext[StatusType::HEA.index()] = 1;
    let mut r0 = ra;
    r0.status.heat_inherit = 0.0;
    assert!(close(v(&ra, &cx), v(&r0, &cx), 1e-15));
}
