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
        &SteadyIn::new(&ra, &[], &per, 1.0, View::Health),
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
        &SteadyIn::new(&ra, &[], &per, 1.0, View::Health),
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

/// A class (b) condition gained on `trigger` per shot with chance 1, single stack, D 2 s.
fn shot_condition(trigger: wfd_model::TriggerId) -> crate::compile::CompiledCondition {
    let stacks: wfd_model::StackModel =
        serde_json::from_value(serde_json::json!({ "max": 1, "duration": 2.0 }))
            .expect("stack model");
    crate::compile::CompiledCondition {
        source: crate::stats::EffectRef {
            item: wfd_model::ItemId(0),
            effect: 0,
        },
        key: wfd_model::EffectKey::new("test#cond"),
        class: wfd_model::ClassSet::B,
        kind: crate::compile::CondKind::Stacks(Box::new(crate::compile::StackCond {
            gain: wfd_model::Cond::Trigger {
                trigger,
                chance: 1.0,
                hit_unit: wfd_model::HitUnit::Shot,
                bind_chance: None,
                chance_rank: None,
            },
            active: wfd_model::Cond::Always,
            stacks: Some(stacks),
        })),
    }
}

/// The `mult.<n>` slot of the chamber G group (01 §4.8; domain-model.md §14) with its static factor 1 + x.
fn g_slot(f: &Fixture) -> (u16, f64) {
    let rules = &f.gd.bundle().rules;
    for (n, g) in f.cs.mult_slots.groups.iter().enumerate() {
        if rules.mult_groups.get(g.idx()).is_some_and(|d| {
            d.stage == wfd_model::MultStage::G && d.id.as_ref().contains("chamber")
        }) {
            let key = wfd_model::StatKey::Mult(
                wfd_model::MultSlot::new(u8::try_from(n).expect("slot")).expect("slot"),
            );
            let x = f.cb.sv[0].to_f64().get(key);
            return (key.index() as u16, x);
        }
    }
    panic!("no chamber group in the mini rules");
}

#[test]
fn primed_chamber_first_shot_term_in_steady() {
    // Primed Chamber compiles to a FirstShot coefficient on the chamber group's `mult.<n>` slot (compile tests): a G
    // member re-resolved by the evaluator (08 §5.10, `StatVec::to_f64` doc). 06 §10.4: η_1st = 1 + b·first/N_mag in
    // both steady metrics, so the steady direct damage scales by exactly that factor (G multiplies every instance).
    let f = Fixture::braton();
    let (slot, x) = g_slot(&f);
    let b = 1.0;
    let mut cb = f.cb.clone();
    cb.coeffs[0].push(crate::stats::Coeff {
        slot,
        coef: b,
        vars: smallvec::smallvec![crate::state::StateVar::FirstShot],
    });
    let e = crate::Engine::new(f.gd.bundle());
    let attack = f.ra.attack;
    let run = |cb: &crate::compile::CompiledBuild| {
        let x_pt = cb.point();
        let cx = crate::EvalCtx {
            stage: crate::StageCtx::new(&f.gd.bundle().rules, f.cs.profile),
            cs: &f.cs,
            coeffs: &cb.coeffs[0],
            conditions: &cb.conditions,
        };
        let src = AttackSource {
            engine: &e,
            cs: &f.cs,
            x: &x_pt,
            attack,
        };
        let mut ws = Workspace::new();
        let out = steady_build(&cx, src, View::Armor, &mut ws).expect("steady");
        assert!(ws.check().is_ok());
        out
    };
    let base = run(&f.cb);
    let with = run(&cb);
    let means = crate::schedule::ranged::steady_cycle(
        &crate::StageCtx::new(&f.gd.bundle().rules, f.cs.profile),
        attack,
        f.ra.roles,
        &f.ra.firing,
    )
    .means;
    assert!(means.first > 0.0 && means.first < 1.0, "{}", means.first);
    let want = 1.0 + b * means.first / x;
    for (w, b0) in [
        (&with.burst, &base.burst),
        (&with.sustained, &base.sustained),
    ] {
        assert!(
            close(w.dps_direct / b0.dps_direct, want, 1e-12),
            "{} {want}",
            w.dps_direct / b0.dps_direct
        );
        assert!(w.dps > b0.dps);
    }
    // Without the source the term is the evaluator's and stays out (stage adapters, pure tests).
    let cx = crate::EvalCtx {
        stage: crate::StageCtx::new(&f.gd.bundle().rules, f.cs.profile),
        cs: &f.cs,
        coeffs: &cb.coeffs[0],
        conditions: &cb.conditions,
    };
    let mut ws = Workspace::new();
    let bare = steady_ranged(&cx, &f.ra, &f.mechs(), View::Armor, &mut ws).expect("steady");
    assert!(close(bare.burst.dps_direct, base.burst.dps_direct, 1e-12));
}

#[test]
fn stack_gated_multishot_in_the_fixed_point() {
    // 08 E-8.13 lists "Primary Frostbite multishot from Cold procs" among the fixed-point components: here +1.0 ΣMS per
    // stack of a single-stack condition gained on every shot (D 2 s): E[stacks] = 1 − e^{−EFR·2} and the steady shot
    // fires MS·(1 + ΣMS + E[stacks])/(1 + ΣMS) pellets (02 E-2.1 re-resolved at the expectation, a linear use).
    let f = Fixture::braton();
    let mut cs = f.cs.clone();
    cs.conditions = vec![shot_condition(wfd_model::TriggerId::OnFire)];
    let mut cb = f.cb.clone();
    cb.conditions = smallvec::smallvec![0];
    cb.coeffs[0].push(crate::stats::Coeff {
        slot: wfd_model::StatKey::Multishot.index() as u16,
        coef: 1.0,
        vars: smallvec::smallvec![crate::state::StateVar::CondStacks(0)],
    });
    let e = crate::Engine::new(f.gd.bundle());
    let x_pt = cb.point();
    let cx = crate::EvalCtx {
        stage: crate::StageCtx::new(&f.gd.bundle().rules, cs.profile),
        cs: &cs,
        coeffs: &cb.coeffs[0],
        conditions: &cb.conditions,
    };
    let src = AttackSource {
        engine: &e,
        cs: &cs,
        x: &x_pt,
        attack: f.ra.attack,
    };
    let mut ws = Workspace::new();
    let out = steady_build(&cx, src, View::Armor, &mut ws).expect("steady");
    assert!(ws.check().is_ok() && out.burst.converged);
    let p = 1.0 - libm::exp(-out.cycle.efr * 2.0);
    let got = out.burst.arrivals[0].state.point.cond_stacks[0];
    assert!(close(got, p, 1e-12), "{got} {p}");
    let ms_sum = f.cb.sv[0].to_f64().get(wfd_model::StatKey::Multishot);
    let want = f.ra.ms * (1.0 + ms_sum + p) / (1.0 + ms_sum);
    let pellets: f64 = out.burst.events[0].instances.iter().map(|i| i.w).sum();
    assert!(
        close(pellets, want * f.ra.hit_fraction, 1e-6),
        "{pellets} {want}"
    );
}

#[test]
fn kohm_pellets_and_peacemaker_and_sniper_means() {
    // 06 §10.4: Kohm n = P_max (burst) and η_pel·P_max (sustained) with the listed procs per shot unchanged (02
    // E-6.18 division); Peacemaker M_pm = 1 + step·max_bursts in G; the sniper combo at η_snp in G.
    let f = Fixture::braton();
    let cx = f.cx();
    let mut ra = f.ra;
    ra.firing.sched.kohm_max_pellets = 12;
    let per = Period::one(1.0, shot_at(ra.attack, 0, 0.0));
    let mut ws = Workspace::new();
    let run = |means: ShotMeans, ra: &ResolvedAttack, ws: &mut Workspace| {
        steady_view(
            &cx,
            &SteadyIn {
                means,
                ..SteadyIn::new(ra, &[], &per, 1.0, View::Health)
            },
            ws,
        )
    };
    let full = run(
        ShotMeans {
            kohm_pellets: Some(12.0),
            ..ShotMeans::NONE
        },
        &ra,
        &mut ws,
    );
    let half = run(
        ShotMeans {
            kohm_pellets: Some(6.0),
            ..ShotMeans::NONE
        },
        &ra,
        &mut ws,
    );
    let n = |v: &SteadyView| v.events[0].instances.iter().map(|i| i.w).sum::<f64>();
    assert!(close(n(&full), 12.0 * ra.ms * ra.hit_fraction, 1e-9));
    assert!(close(n(&half), 6.0 * ra.ms * ra.hit_fraction, 1e-9));
    for s in [StatusType::SLA, StatusType::IMP, StatusType::PUN] {
        let i = s.index();
        assert!(
            close(full.events[0].eta[i], half.events[0].eta[i], 1e-9),
            "{s:?}"
        );
    }
    // Peacemaker and the sniper combo are members of G: the direct damage at the same state scales by them.
    let mut ra2 = f.ra;
    ra2.firing.sched.peacemaker = Some(crate::resolve::firing::PeacemakerInputs {
        ramp_start: 0.25,
        ramp_time: 3.5,
        burst: 2,
        step: 0.075,
        max_bursts: 20,
    });
    let plain = run(ShotMeans::NONE, &f.ra, &mut ws);
    let pm = run(
        ShotMeans {
            peacemaker_burst: 20,
            ..ShotMeans::NONE
        },
        &ra2,
        &mut ws,
    );
    assert!(close(pm.dps_direct / plain.dps_direct, 2.5, 1e-12));
    let snp = run(
        ShotMeans {
            sniper: 1.5,
            ..ShotMeans::NONE
        },
        &f.ra,
        &mut ws,
    );
    assert!(close(snp.dps_direct / plain.dps_direct, 1.5, 1e-12));
    // η_snp of 06 E-6.16a on the attack's schedule: a fixed T-12 multiplier is itself, not aiming is 1.
    let mut ra3 = f.ra;
    ra3.firing.sched.sniper = Some(crate::resolve::firing::SniperInputs {
        min: 3,
        reset: 2.0,
        fixed: Some(2.0),
        aiming: true,
    });
    assert!(close(sniper_mean(&cx, &ra3), 2.0, 1e-15));
    if let Some(s) = ra3.firing.sched.sniper.as_mut() {
        s.fixed = None;
        s.aiming = false;
    }
    assert!(close(sniper_mean(&cx, &ra3), 1.0, 1e-15));
    if let Some(s) = ra3.firing.sched.sniper.as_mut() {
        s.aiming = true;
    }
    let m = sniper_mean(&cx, &ra3);
    assert!(m > 1.0 && m.is_finite(), "{m}");
}

#[test]
fn on_plain_hit_stacks_in_the_fixed_point() {
    // 04 E-4.9 / 08 E-8.15 `on_plain_hit` per shot: rate = shots/s · Π over the shot's instances of P(k = 0)·P(no
    // delivered proc | k = 0); a single stack of D 2 s: E[active] = 1 − e^{−λ·2} (Laetum Overwhelming Attrition, D-410).
    let f = Fixture::braton();
    let mut cs = f.cs.clone();
    cs.conditions = vec![shot_condition(wfd_model::TriggerId::OnPlainHit)];
    let coeffs = [crate::stats::Coeff {
        slot: wfd_model::StatKey::BaseDmg.index() as u16,
        coef: 0.5,
        vars: smallvec::smallvec![crate::state::StateVar::CondStacks(0)],
    }];
    let cx = crate::EvalCtx {
        stage: crate::StageCtx::new(&f.gd.bundle().rules, cs.profile),
        cs: &cs,
        coeffs: &coeffs,
        conditions: &[0],
    };
    let mut ws = Workspace::new();
    let out = steady_ranged(&cx, &f.ra, &f.mechs(), View::Armor, &mut ws).expect("steady");
    let plain = out.burst.events[0].shot.plain;
    assert!(plain > 0.0 && plain < 1.0, "{plain}");
    let want = 1.0 - libm::exp(-out.cycle.efr * plain * 2.0);
    let got = out.burst.arrivals[0].state.point.cond_stacks[0];
    assert!(close(got, want, 1e-12), "{got} {want}");
    // The per-instance form: each instance's P(k = 0)·P(no proc) is at most its P(k = 0).
    for i in &out.burst.events[0].instances {
        assert!(i.p_plain <= 1.0 - i.p_crit + 1e-15);
    }
}

#[test]
fn two_time_conditional_takes_out_the_seed_shot_siblings() {
    // 08 E-8.9 step 4b: W_g(t) of instance j holds the earlier instances of its shot (E-8.10); the conditional live
    // count leaves their procs out: certain part and mean come off, their P(no proc) divides Z.
    let c = LiveCount {
        certain: 1,
        mu: 0.9,
        z: 0.3,
        n_ext: 0,
        cap: 10,
    };
    let sib = ProcCount {
        certain: 0.0,
        eta: 0.4,
        z: 0.6,
    };
    let o = without_siblings(c, sib);
    assert_eq!(o.certain, 1);
    assert!(close(o.mu, 0.5, 1e-15));
    assert!(close(o.z, 0.5, 1e-15));
    // A certain sibling proc: its count comes off, the rest's Z is kept.
    let sib = ProcCount {
        certain: 1.0,
        eta: 1.4,
        z: 0.0,
    };
    let o = without_siblings(c, sib);
    assert_eq!(o.certain, 0);
    assert!(close(o.mu, 0.5, 1e-15));
    assert!(close(o.z, 0.3, 1e-15));
    // Heat (E-8.6 with π_f = 0 for the events of W_HEA(t_e)): a one-shot period with Heat on every shot; at the tick
    // u = t_e + 1 the conditional state sees only the seed's own event (its earlier siblings' presence removed).
    let f = Fixture::braton();
    let cx = f.cx();
    let per = Period::one(0.5, shot_at(f.ra.attack, 0, 0.0));
    let inp = SteadyIn::new(&f.ra, &[], &per, 1.0, View::Armor);
    let d_us = durations_us(&cx, &f.ra);
    let mut x = EventCounts::ZERO;
    x.pi[StatusType::HEA.index()] = 0.5;
    let xs = [x];
    let u = grid(1.0);
    let skip = HeatSkip {
        t0: 0,
        i0: 0,
        sib_z: 1.0,
    };
    let cond = heat_at(&cx, &inp, &xs, u, None, &d_us, Some(skip));
    let full = heat_at(&cx, &inp, &xs, u, None, &d_us, None);
    // The seed's event and the one at 0.5 s remain: P_H = 1 − 0.5² = 0.75 (the earlier ones within D are gone).
    assert!(close(cond.presence(), 0.75, 1e-12), "{}", cond.presence());
    assert!(full.presence() > cond.presence());
    // With a sibling presence of 0.5 inside the seed's event (z 0.5) its π drops to 0: only the 0.5 s event is left.
    let cond2 = heat_at(
        &cx,
        &inp,
        &xs,
        u,
        None,
        &d_us,
        Some(HeatSkip { sib_z: 0.5, ..skip }),
    );
    assert!(close(cond2.presence(), 0.5, 1e-12), "{}", cond2.presence());
}

#[test]
fn ragdoll_entries_feed_the_arrival_state() {
    // 08 E-8.27 at the arrival (E-8.13): ρ = 1 − Π (1 − r_f) over the earlier events within D_RAG = 3 s; one shot per
    // second with r = 0.2: 2 earlier shots inside (t − 3, t) on the grid → 1 − 0.8² … the open window holds k·1 s for
    // k = 1, 2: ρ = 0.36.
    let per = Period::one(1.0, shot_at(wfd_model::AttackIdx(0), 0, 0.0));
    let d_us = [grid(6.0); N_ST];
    let w = Windows::new(&per, &d_us);
    let mut x = EventCounts::ZERO;
    x.rag_in = 0.2;
    assert!(close(w.rag(&[x], 0), 1.0 - 0.8 * 0.8, 1e-15));
}

#[test]
fn permanent_statuses_are_presence_only() {
    // A status without a duration (03 E-3.1: MIC) from the infinite past of A-10: present for sure, at its cap.
    let per = Period::one(1.0, shot_at(wfd_model::AttackIdx(0), 0, 0.0));
    let mut x = EventCounts::ZERO;
    let mic = StatusType::MIC.index();
    x.pi[mic] = 0.1;
    x.eta[mic] = 0.1;
    let lc = live_at(&per, &[x], mic, i64::MAX, 0, Some(0), None, 0, 5);
    assert_eq!((lc.certain, lc.mu, lc.z), (5, 0.0, 0.0));
    let lc = live_at(
        &per,
        &[x],
        mic,
        i64::MAX,
        0,
        Some(0),
        None,
        0,
        crate::status::CAP_UNBOUNDED,
    );
    assert_eq!((lc.certain, lc.z), (1, 0.0));
    // Conditional on no proc before the seed (E-8.9 step 4b): the occurrences in [t_seed, at) only.
    let lc = live_at(
        &per,
        &[x],
        mic,
        i64::MAX,
        grid(2.5),
        None,
        Some((grid(0.0), 0)),
        0,
        5,
    );
    assert!(close(lc.mu, 0.3, 1e-12), "{}", lc.mu);
}

#[test]
fn tv_07_28_dps_burst_of_a_heavy_plan_period() {
    // 07 TV-07-28 through 08 E-8.14 on T15a's melee path (`Period::of_melee`, `steady_view`): TV-07-05 inputs, ΣAS
    // 2.0, `back_to_back`: the period of 07 E-7.37 is 3.125 s with heavies 37 (h = 1) and 38 (h = 2), both M_h = 7;
    // with TV-07-03's expected damage per heavy at M = 7 (Y 6,237, CC 1.36, CDM 4.7511601210: 6,237 × 7 ×
    // 6.1015777645 = 266,388.7836) dps_burst = 2 × 266,388.7836 / 3.125 = 170,488.8215. The attack is the Nikana
    // fixture's with TV-07-03's Y and crit, one true-damage type and no procs (the vector holds no status).
    use crate::compile::melee::test_fixture::{mini_bundle, weapon_by_slug};
    use crate::compile::melee::{MeleePlan, resolve_combo_tables};
    use crate::schedule::melee::{MeleeInputs, steady_inputs};
    let b = mini_bundle();
    let w = weapon_by_slug(&b, "PrimeNikana");
    let t = resolve_combo_tables(&b, w, Some(wfd_model::StanceId(0)));
    let m = crate::resolve::melee::MeleeResolved {
        attack_speed: 0.8 * 3.0,
        wind_up: 0.75,
        wind_up_tk: 0.75,
        swing: 1.95,
        combo_dur: 2.5,
        initial_combo: 140.0,
        heavy_eff: 0.5,
        ic_regen: 40.0,
        k_tier: 20.0,
        m_cap: 12.0,
        m_bcap: 12.0,
        p_gain: 1.0,
        p_acc: 0.0,
        p_rc: 0.0,
        tennokai_chance: 0.0,
        tennokai_window: 2.0,
        tennokai_every: 0,
        power_spike: 0.0,
        combo_gain_ext: 0.0,
        heavy_eff_slam: 0.0,
        stealth_sdb: None,
        m_ab: None,
        finisher: None,
        as_bonus: 0.0,
        wind_up_speed: 1.0,
        p_vol: 0.0,
        distance: 0.0,
        proj_speed: 1.0,
    };
    let plan = MeleePlan {
        policy: wfd_model::HeavyPolicy::BackToBack,
        m_start: Some(12.0),
        ..MeleePlan::new(
            crate::compile::melee::PlanKind::HeavyLoop,
            wfd_model::ComboType::Neutral,
            12.0,
        )
    };
    let st = steady_inputs(
        MeleeInputs {
            attack: wfd_model::AttackIdx(3),
            m,
            slash: 0.0,
            slash_sd: 0.0,
        },
        &plan,
        &t,
    )
    .expect("steady");
    let mut per = Period::of_melee(&st).expect("period");
    assert!(close(per.t_per, 3.125, 1e-9), "{}", per.t_per);
    assert_eq!(per.slots.len(), 2);
    let f = Fixture::load("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json");
    let mut ra = f.ra;
    let h = per.slots[0].shot.strike_mult;
    for s in per.slots.iter_mut() {
        assert_eq!(s.shot.melee.map(|m| m.m_dmg), Some(7.0));
        assert!(close(s.shot.strike_mult, h, 1e-15));
        // No status and the attack's composition (the vector holds neither).
        if let Some(mh) = s.shot.melee.as_mut() {
            mh.forced = [0.0; N_ST];
            mh.s_phys = [0.0; 3];
        }
    }
    // Y = H·B' = 6,237 with A = 0, no CO, G = 1, F = 0, one true-damage type.
    let b_total = 6237.0 / h;
    ra.base = [0.0; N_DT];
    ra.base[DamageType::TRU.index()] = b_total;
    ra.base_total = b_total;
    ra.base_ref = b_total;
    ra.ratio_q = [0.0; N_DT];
    ra.ratio_q[DamageType::TRU.index()] = 1.0;
    ra.ratio_q_og = None;
    ra.a = 0.0;
    ra.a_w = 0.0;
    ra.g = 1.0;
    ra.g_f = 1.0;
    ra.g_extra_pellets = 1.0;
    ra.faction = 0.0;
    ra.co.behaviour = wfd_model::CoBehaviour::None;
    ra.part.direct.factor = 1.0;
    ra.part.direct.h = 1.0;
    ra.part.direct.tier_add = 0;
    ra.part.direct.crit_disabled = false;
    ra.crit.cc0 = 1.36;
    ra.crit.cc = 1.36;
    ra.crit.cc_base_add = 0.0;
    ra.crit.cc_rel = 0.0;
    ra.crit.cc_abs = 0.0;
    ra.crit.cc_floor = 0.0;
    ra.crit.cc_final_mul = 1.0;
    ra.crit.q.q = 4.7511601210;
    ra.crit.q_cond.q = 4.7511601210;
    ra.crit.theta_p = None;
    ra.crit.cd_rel = 0.0;
    ra.crit.cd_abs = 0.0;
    ra.crit.m_cdf = 1.0;
    ra.crit.p_vig = 0.0;
    ra.crit.doughty = 0.0;
    ra.status.sc = 0.0;
    ra.status.w = [0.0; N_ST];
    ra.status.forced = [0.0; N_ST];
    ra.hit_fraction = 1.0;
    let cx = crate::EvalCtx {
        coeffs: &[],
        conditions: &[],
        ..f.cx()
    };
    let mut ws = Workspace::new();
    let cycle = crate::schedule::CycleStats {
        efr: 2.0 / per.t_per,
        duty: 1.0,
        t_loop: per.t_per,
        ..crate::schedule::CycleStats::default()
    };
    let out = steady_of(&cx, &ra, &[], &per, cycle, View::Health, &mut ws);
    assert!(ws.check().is_ok());
    // The enemy side of a true-damage hit on the fixture's health view (1 on an unmodified type).
    let u = out.burst.events[0].direct / (6237.0 * 7.0 * 6.1015777645);
    assert!(close(u, 1.0, 1e-9), "{u}");
    assert!(
        (out.burst.dps - 170_488.821_5).abs() < 5e-5,
        "{}",
        out.burst.dps
    );
    assert!(close(out.sustained.dps, out.burst.dps, 1e-15));
}
