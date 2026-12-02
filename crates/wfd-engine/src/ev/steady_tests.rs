//! Tests of the steady metrics (08 E-8.13, E-8.14, E-8.7; 06 E-6.16a) on the mini fixture's worked example (08 §13,
//! TV-08-11) and on synthetic attacks built from it (TV-08-17, TV-08-32). The `external` cases of the twins name these
//! tests (CONTRACTS.md "T15a").

use wfd_model::{DamageType, N_DT, N_ST, StatusType, View};

use super::*;
use crate::ev::kernel::tests::{Fixture, close, shot_at};
use crate::ev::opt_kernel::Workspace;
use crate::resolve::ResolvedAttack;

#[test]
fn tv_08_11_steady_metrics_of_the_worked_example() {
    // 08 §13 / TV-08-11: dps_burst armor 34,225.9046006, health 47,022.2953511; dps_sustained armor 23,299.197756,
    // health 32,010.416148; arrivals PUN 153, COR 122; Z_PUN burst 8.4351193e-05, sustained 0.0015718715; λ°_PUN burst
    // 9.2376803434; E[min(n_PUN, 5)] burst 4.9284356426, sustained 4.5900851421; E[c] burst 2.8584213224, sustained
    // 2.8008835553; E[1 − DR] burst 0.7148684509, sustained 0.7148652335; Slash DoT burst 2,143.3936924, sustained
    // 1,459.1841835; dmg_per_shot 2,232.9008743, dmg_per_mag 167,467.5655694.
    let f = Fixture::braton();
    let cx = f.cx();
    let mechs = f.mechs();
    let mut ws = Workspace::new();
    let armor = steady_ranged(&cx, &f.ra, &mechs, View::Armor, &mut ws).expect("steady");
    let health = steady_ranged(&cx, &f.ra, &mechs, View::Health, &mut ws).expect("steady");
    assert!(ws.warnings().is_empty(), "{:?}", ws.warnings());
    let tol = |x: f64, w: f64| (x - w).abs() <= 5e-7_f64.max(1e-9 * w.abs());
    let b = &armor.burst;
    let s = &armor.sustained;
    let pun = StatusType::PUN.index();
    let cor = StatusType::COR.index();
    let sla = StatusType::SLA.index();
    assert_eq!(b.arrivals[0].own[pun], 153);
    assert_eq!(b.arrivals[0].own[cor], 122);
    let lp = b.arrivals[0].state.live[pun];
    assert!(close(lp.z, 8.4351193e-05, 5e-8), "{}", lp.z);
    assert!(close(lp.lambda0(), 9.2376803434, 5e-11), "{}", lp.lambda0());
    assert!(close(lp.mean(), 4.9284356426, 5e-11), "{}", lp.mean());
    // 00 §3.8 step 8: the steady means seen by a shot (μ_COR 38.84, μ_PUN 9.24 at the printed precision) and
    // P(n_PUN = 5) 0.952557.
    let lc = b.arrivals[0].state.live[cor];
    assert!((lc.mu - 38.84).abs() < 5e-3, "{}", lc.mu);
    assert!((lp.mu - 9.24).abs() < 5e-3, "{}", lp.mu);
    assert!((lp.p_cap() - 0.952557).abs() < 5e-7, "{}", lp.p_cap());
    // E[1 − DR] at the arrival (08 E-8.9 step 5): 0.7148684509 (burst), 0.7148652335 (sustained).
    let e_arm = |a: &Arrival| {
        let arm = crate::ev::joint::ArmModel::of(&cx.stage, &f.ra, &f.cs.enemy, 0.0);
        crate::ev::joint::arm_expect(&a.state.live[cor], &a.state.heat, |n, x, _| {
            arm.factor(n, x)
        })
    };
    assert!(
        tol(e_arm(&b.arrivals[0]), 0.7148684509),
        "{}",
        e_arm(&b.arrivals[0])
    );
    assert!(
        tol(e_arm(&s.arrivals[0]), 0.7148652335),
        "{}",
        e_arm(&s.arrivals[0])
    );
    let ls = s.arrivals[0].state.live[pun];
    assert!(close(ls.z, 0.0015718715, 5e-8), "{}", ls.z);
    assert!(close(ls.mean(), 4.5900851421, 5e-11), "{}", ls.mean());
    let ec_b = b.events[0].instances[0].e_c;
    let ec_s = s.events[0].instances[0].e_c;
    assert!(tol(ec_b, 2.8584213224), "{ec_b}");
    assert!(tol(ec_s, 2.8008835553), "{ec_s}");
    assert!(tol(b.dps_dot[sla], 2143.3936924), "{}", b.dps_dot[sla]);
    assert!(tol(s.dps_dot[sla], 1459.1841835), "{}", s.dps_dot[sla]);
    assert!(tol(b.dps, 34225.9046006), "{}", b.dps);
    assert!(tol(health.burst.dps, 47022.2953511), "{}", health.burst.dps);
    assert!(tol(s.dps, 23299.197756), "{}", s.dps);
    assert!(
        tol(health.sustained.dps, 32010.416148),
        "{}",
        health.sustained.dps
    );
    let per_shot = b.dps / armor.cycle.efr;
    assert!(tol(per_shot, 2232.9008743), "{per_shot}");
    assert!(tol(per_shot * armor.cycle.shots_per_mag, 167467.5655694));
    assert!(b.converged && !b.heat_pending);
}

/// A one-pellet Viral attack of weapon damage 100 with status chance `sc`, CC 0, no CO, on the fixture's Lancer
/// (Viral φ 1), for the synthetic steady vectors of 08 §17.
fn viral_attack(f: &Fixture, sc: f64) -> ResolvedAttack {
    let mut ra = f.ra;
    let mut base = [0.0; N_DT];
    base[DamageType::VIR.index()] = 100.0;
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
    ra.co.behaviour = wfd_model::CoBehaviour::None;
    ra.co.c_status = 0.0;
    ra.crit.cc0 = 0.0;
    ra.crit.cc_base_add = 0.0;
    ra.crit.cc_rel = 0.0;
    ra.crit.cc_abs = 0.0;
    ra.crit.cc = 0.0;
    ra.ms = 1.0;
    ra.status.sc = sc;
    let mut w = [0.0; N_ST];
    w[StatusType::VIR.index()] = 1.0;
    ra.status.w = w;
    ra.status.w_og = None;
    ra.status.forced = [0.0; N_ST];
    ra.status.sd = 0.0;
    ra.status.sd_type = [0.0; N_ST];
    ra.mask = wfd_model::StatusSet::of(StatusType::VIR);
    ra
}

#[test]
fn tv_08_17_steady_arrival_of_a_slow_weapon() {
    // SEMI 1 shot/s, no reload, Viral with probability 0.5 per shot, D 6, cap 10, damage 100: K = 5 earlier events,
    // μ = 2.5, Z = 0.5^5, λ° = 2.3294115733; dps_burst = 100·E[Vir] = 235.1551592859.
    let f = Fixture::braton();
    let ra = viral_attack(&f, 0.5);
    let cx = f.cx();
    let per = Period::one(1.0, shot_at(ra.attack, 0, 0.0));
    let mut ws = Workspace::new();
    let v = steady_view(
        &cx,
        &SteadyIn {
            ra: &ra,
            mechs: &[],
            period: &per,
            rho: 1.0,
            view: View::Health,
        },
        &mut ws,
    );
    let vir = StatusType::VIR.index();
    assert_eq!(v.arrivals[0].own[vir], 5);
    let lc = v.arrivals[0].state.live[vir];
    assert!(close(lc.lambda0(), 2.3294115733, 5e-11), "{}", lc.lambda0());
    assert!(close(v.dps, 235.1551592859, 5e-11), "{}", v.dps);
}

#[test]
fn tv_08_32_duplex_steady_arrival() {
    // DUPLEX, FR_trig 2 (T_per 0.5), Viral with probability 0.25: press 22 earlier shots (λ° 5.4870168055, E[Vir]
    // 3.1129945300), release 23 (5.7391780712, 3.1720480535); dps_burst 1,257.0085166978.
    let f = Fixture::braton();
    let ra = viral_attack(&f, 0.25);
    let cx = f.cx();
    let mut press = shot_at(ra.attack, 0, 0.0);
    press.burst_pos = 0;
    let mut release = shot_at(ra.attack, 1, 0.0);
    release.burst_pos = 1;
    release.flags = crate::schedule::ShotFlags::RELEASE;
    let per = Period {
        t_per: 0.5,
        slots: smallvec::smallvec![
            Slot {
                offset: 0.0,
                shot: press
            },
            Slot {
                offset: 0.0,
                shot: release
            },
        ],
    };
    let mut ws = Workspace::new();
    let v = steady_view(
        &cx,
        &SteadyIn {
            ra: &ra,
            mechs: &[],
            period: &per,
            rho: 1.0,
            view: View::Health,
        },
        &mut ws,
    );
    let vir = StatusType::VIR.index();
    let k = |i: usize| -> u32 {
        (0..2)
            .map(|j| {
                let at = grid(0.0);
                per.count(j, at - grid(6.0), at, j < i)
            })
            .sum()
    };
    assert_eq!(k(0), 22);
    assert_eq!(k(1), 23);
    let l0 = v.arrivals[0].state.live[vir];
    let l1 = v.arrivals[1].state.live[vir];
    assert!(close(l0.lambda0(), 5.4870168055, 5e-11), "{}", l0.lambda0());
    assert!(close(l1.lambda0(), 5.7391780712, 5e-11), "{}", l1.lambda0());
    let e = |lc: &LiveCount| lc.expect(|n| crate::enemy::debuff_mult(n as u8));
    assert!(close(e(&l0), 3.11299453, 5e-11), "{}", e(&l0));
    assert!(close(e(&l1), 3.1720480535, 5e-11), "{}", e(&l1));
    assert!(close(v.dps, 1257.0085166978, 5e-11), "{}", v.dps);
}

#[test]
fn tv_08_08_steady_strip_counter() {
    // λ = 0.6, D = 6, h_up 0.5, h_dn 1.5.
    let h = steady_strip(0.6, 6.0, 0.5, 1.5);
    let dead = [
        0.0007465858,
        0.0010897190,
        0.0026802762,
        0.0065924156,
        0.0162147259,
    ];
    let live = [
        0.0002239757,
        0.0005508914,
        0.0013549743,
        0.0033326990,
        0.9672137371,
    ];
    for x in 0..5 {
        assert!(
            (h.dead[x] - dead[x]).abs() < 5e-11,
            "dead {x}: {}",
            h.dead[x]
        );
        assert!(
            (h.live[x] - live[x]).abs() < 5e-11,
            "live {x}: {}",
            h.live[x]
        );
    }
    assert!((h.e_strip() - 0.4971807621).abs() < 5e-11);
}

#[test]
fn tv_08_07_window_strip_counter() {
    // (a) Events at 0, 7.0, 7.5 with η = 1.0, 0.5, 0.5; consumer at 8.25.
    let ev: Vec<(i64, f64)> = [(0.0_f64, 1.0_f64), (7.0, 0.5), (7.5, 0.5)]
        .iter()
        .map(|(t, e)| (grid(*t), -(-*e).exp_m1()))
        .collect();
    let h = strip_counter(&ev, grid(8.25), grid(6.0), grid(0.5), grid(1.5));
    let want = [
        0.1353352832,
        0.0877948769,
        0.1447492810,
        0.2325441579,
        0.3995764009,
    ];
    for (x, w) in h.strip().iter().zip(want) {
        assert!((x - w).abs() < 5e-11, "{x} {w}");
    }
    assert!((h.presence() - 0.6321205588).abs() < 5e-10);
}

#[test]
fn tv_06_08_sniper_combo_pmf() {
    // Rubico: shots of TV-06-08 with one decay per reload gap; MS 1.9: E[c] 1.9, 3.8, 5.7, 7.6, 9.5, 10.4, 12.3;
    // E[M] 1.5, 1.995, 2.0, 2.0, 2.459270, 2.492075, 2.499912, 2.5 …; M̄ 1.5, 1.997368, 2.0, 2.0, 2.466176, 2.493802.
    let hits = [
        0.0, 0.374532, 0.749064, 1.123596, 1.498127, 4.272659, 4.647191, 5.021723, 5.396255,
        5.770787, 8.545318, 8.91985,
    ];
    let decays = [1.498127 + 2.0, 5.770787 + 2.0];
    let sh = sniper_pmf(&hits, &decays, 1.9, 1);
    for (s, w) in sh.iter().zip([1.9, 3.8, 5.7, 7.6, 9.5, 10.4, 12.3]) {
        assert!((s.mean_counter - w).abs() < 1e-9, "{} {w}", s.mean_counter);
    }
    for (s, w) in sh.iter().zip([
        1.5, 1.995, 2.0, 2.0, 2.45927, 2.492075, 2.499912, 2.5, 2.5, 2.5, 2.5, 2.5,
    ]) {
        assert!((s.mean_mult - w).abs() < 1e-6, "{} {w}", s.mean_mult);
    }
    for (s, w) in sh.iter().zip([1.5, 1.997368, 2.0, 2.0, 2.466176, 2.493802]) {
        assert!(
            (s.pellet_weighted - w).abs() < 1e-6,
            "{} {w}",
            s.pellet_weighted
        );
    }
    // (c) Lanka, C_min 2: 0.1 × 1 + 0.9 × 1.5 = 1.45.
    assert!((sniper_pmf(&hits[..1], &[], 1.9, 2)[0].mean_mult - 1.45).abs() < 1e-12);
}

#[test]
fn steady_condition_stacks_join_the_fixed_point() {
    // A class (b) single stack gained on each shot with chance 0.5, D 2 s (04 E-4.9 refresh form): E[active] =
    // 1 − e^{−λD} with λ = 0.5·EFR; a +1.0 ΣCC_rel per stack raises the steady crit factor (08 §5.10 linear use).
    let f = Fixture::braton();
    let mut cs = f.cs.clone();
    let stacks: wfd_model::StackModel =
        serde_json::from_value(serde_json::json!({ "max": 1, "duration": 2.0 }))
            .expect("stack model");
    cs.conditions = vec![crate::compile::CompiledCondition {
        source: crate::stats::EffectRef {
            item: wfd_model::ItemId(0),
            effect: 0,
        },
        key: wfd_model::EffectKey::new("test#cond"),
        class: wfd_model::ClassSet::B,
        kind: crate::compile::CondKind::Stacks(Box::new(crate::compile::StackCond {
            gain: wfd_model::Cond::Trigger {
                trigger: wfd_model::TriggerId::OnHit,
                chance: 0.5,
                hit_unit: wfd_model::HitUnit::Shot,
                bind_chance: None,
                chance_rank: None,
            },
            active: wfd_model::Cond::Always,
            stacks: Some(stacks),
        })),
    }];
    let coeffs = [crate::stats::Coeff {
        slot: wfd_model::StatKey::CcRel.index() as u16,
        coef: 1.0,
        vars: smallvec::smallvec![crate::state::StateVar::CondStacks(0)],
    }];
    let cx = crate::EvalCtx {
        stage: crate::StageCtx::new(&f.gd.bundle().rules, cs.profile),
        cs: &cs,
        coeffs: &coeffs,
        conditions: &[0],
    };
    let mut ws = Workspace::new();
    let with = steady_ranged(&cx, &f.ra, &[], View::Armor, &mut ws).expect("steady");
    let lambda = 0.5 * with.cycle.efr;
    let want = 1.0 - (-lambda * 2.0).exp();
    let got = with.burst.arrivals[0].state.point.cond_stacks[0];
    assert!(close(got, want, 1e-12), "{got} {want}");
    let base = steady_ranged(&f.cx(), &f.ra, &[], View::Armor, &mut ws).expect("steady");
    assert!(with.burst.dps > base.burst.dps);
    assert!(with.burst.converged);
}

#[test]
fn melee_light_loop_steady() {
    // 07 E-7.37 period of the fixture's Nikana Prime light loop through 08 E-8.14: positive, sustained = burst.
    let f = Fixture::load("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json");
    let cx = f.cx();
    let mut ws = Workspace::new();
    let out = steady_melee(&cx, f.gd.bundle(), &f.ra, &f.mechs(), View::Health, &mut ws);
    assert!(ws.check().is_ok());
    let out = out.expect("a melee period");
    assert!(
        out.burst.dps > 0.0 && out.burst.dps.is_finite(),
        "{}",
        out.burst.dps
    );
    assert!(close(out.sustained.dps, out.burst.dps, 1e-12));
    assert!(!out.burst.events.is_empty());
}
