//! Vector tests of the mechanic kinds and of the status stages on resolved attacks of the mini fixture (00 §3.8 steps
//! 6-7, 03 TV-03-01/-32/-36/-38/-40, 04 TV-04-09/-11/-26/-28/-38/-40, 05 TV-05-29/-33/-34/-35, 07 TV-07-18). The
//! `external` cases of the twins name these tests (CONTRACTS.md "T14").

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, CompatFlags, DamageType, Layer, Mechanic, N_DT, N_ST, StatusSet, StatusType, View,
};

use super::*;
use crate::compile::CompiledScenario;
use crate::enemy::{InstanceClass, TargetStateView, instance_on_layer_types};
use crate::ev::kernel::{MAX_COND_VARS, ShotMarks};
use crate::instance::{Instance, InstanceKind, InstanceOutcome, ProcOutcome, TierOutcome};
use crate::mc::events::{McEvent, McEventKind, Phase, SubKey};
use crate::mc::rng::OrdinalTable;
use crate::resolve::crit::crit_factor;
use crate::resolve::tests::{game_data, input, resolve_input};
use crate::resolve::{HitPart, crit_tiers};
use crate::schedule::{ShotFlags, ShotRec};
use crate::status::dot::{InducingHit, ProcSnapshot, dot_tick, group_tick, proc_seed, snapshot};
use crate::status::extra_hit::HitWeaponSide;
use crate::{EvalCtx, StageCtx};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

pub(crate) fn shot_rec(attack: AttackIdx, t: f64) -> ShotRec {
    ShotRec {
        attack,
        index: 0,
        cycle_start: t,
        fire: t,
        hit: t,
        mag: 1,
        mag_index: 0,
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

pub(crate) fn point() -> PointState {
    PointState {
        t: 0.0,
        mu: [0.0; N_ST],
        certain: [0; N_ST],
        z: [1.0; N_ST],
        n_ext: [0; N_ST],
        heat_present: 0.0,
        heat_strip: [1.0, 0.0, 0.0, 0.0, 0.0],
        combo: 0.0,
        sniper_combo: 1.0,
        cond_stacks: [0.0; MAX_COND_VARS],
        switch_on: [0.0; MAX_COND_VARS],
        rag: 0.0,
        s_flat: 0.0,
        og_present: false,
        hp_frac: 1.0,
        counters: [0.0; crate::resolve::N_MECH],
        marks: ShotMarks::default(),
        pellet: 0,
    }
}

fn body_part() -> HitPart {
    HitPart {
        factor: 1.0,
        h: 1.0,
        tier_add: 0,
        weak_point: false,
        headshot: false,
        crit_disabled: false,
    }
}

fn class(melee: bool) -> InstanceClass {
    InstanceClass {
        radial: false,
        melee: Some(melee),
        tick: false,
        ms_att: 1.0,
    }
}

pub(crate) fn hws(w: [f64; N_DT], faction: f64, part: f64) -> HitWeaponSide {
    HitWeaponSide {
        w,
        total: w.iter().sum(),
        faction,
        part,
    }
}

/// The expected outcome of one instance (EV): tiers of CC `cc`, CDM `cdm`, weapon side at c = 1.
#[allow(clippy::too_many_arguments)]
pub(crate) fn outcome_ev<'s>(
    shot: &'s ShotRec,
    kind: InstanceKind,
    w: HitWeaponSide,
    cc: f64,
    cdm: f64,
    seed: f64,
    sc: f64,
    melee: bool,
) -> InstanceOutcome<'s> {
    let dist = crit_tiers(cc, 0.0, 0);
    let c = [0, 1, 2].map(|i| crit_factor(dist.base + i, cdm, 1.0, 0.0));
    InstanceOutcome {
        inst: Instance {
            kind,
            anchor: Anchor {
                a: shot.attack.0.into(),
                i: shot.index,
                j: 0,
            },
            attack: shot.attack,
            shot,
        },
        part: body_part(),
        w,
        tier: TierOutcome::Expected { dist, c },
        procs: ProcOutcome::Expected(ProcMass::default()),
        seed,
        sc,
        class: class(melee),
        v_sd: 1.0,
    }
}

fn ev_ctx<'a>(rules: &'a wfd_model::Rules, cs: &'a CompiledScenario) -> EvalCtx<'a> {
    EvalCtx {
        stage: StageCtx::new(rules, CompatFlags::empty()),
        cs,
        coeffs: &[],
        conditions: &[],
    }
}

fn mc_event() -> McEvent {
    McEvent {
        t: 0.0,
        t_us: 0,
        phase: Phase::Shot,
        sub_key: SubKey::shot(AttackIdx(0), 0, None),
        seq: 0,
        kind: McEventKind::Shot {
            attack: AttackIdx(0),
            shot: 0,
        },
        anchor: Anchor::default(),
    }
}

/// The Braton scenario of 00 §3.8: the resolved attack, the compiled scenario and build, and the Lancer's health
/// layer at A0 1355 (armored health, state A).
struct Braton {
    gd: wfd_data::GameData,
    ra: crate::resolve::ResolvedAttack,
    cs: CompiledScenario,
    cb: crate::compile::CompiledBuild,
}

fn braton(file: &str) -> Braton {
    let gd = game_data();
    let inp = input(file);
    let ras = resolve_input(&gd, &inp);
    let (r, _) = gd.resolve(&inp).expect("the scenario resolves");
    let e = crate::Engine::new(gd.bundle());
    let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
    let cb = e.compile_build(&cs, &r.build).expect("L2");
    Braton {
        ra: ras[0],
        gd,
        cs,
        cb,
    }
}

/// Y of the attack at the CO sum `c` (01 E-11 through T13's resolved CO terms).
fn y_at(b: &Braton, c: f64) -> f64 {
    let ctx = StageCtx::new(&b.gd.bundle().rules, CompatFlags::empty());
    let base = crate::resolve::BaseVector {
        b: b.ra.base,
        total: b.ra.base_total,
        b_ref: b.ra.base_ref,
        x: [0.0; N_DT],
    };
    crate::resolve::scalar::base_scalar_resolved(
        &ctx,
        &base,
        crate::resolve::point::a_buckets(&b.ra),
        b.ra.g_f,
        &b.ra.co,
    )
    .at(c)
}

/// W_t at c = 1 on a body hit (q_t·Y·(1 + F)·G).
fn hit_w(b: &Braton, y: f64) -> [f64; N_DT] {
    b.ra.ratio_q.map(|q| q * y * (1.0 + b.ra.faction) * b.ra.g)
}

/// The armored-health enemy side of 05 E-5.24 for one instance (state A: no stacks, A0 of the target).
fn on_armored_health(b: &Braton, w: &[f64; N_DT]) -> f64 {
    let ctx = StageCtx::new(&b.gd.bundle().rules, CompatFlags::empty());
    let st = TargetStateView {
        armor_eff: b.cs.enemy.armor0,
        ..TargetStateView::default()
    };
    instance_on_layer_types(&ctx, w, Layer::HP, &st, &b.cs.enemy)
        .iter()
        .sum()
}

#[test]
fn tv_00_01_steps_6_and_7_slash_dot_and_xata() {
    // 00 §3.8 step 6 (TV-03-01's scenario case): seed 143.7625; tick 78.533656 (k = 0), 343.787408 (k = 1, c_k inside
    // the seed); 6 ticks.
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let ctx = StageCtx::new(rules, CompatFlags::empty());
    let y = y_at(&b, 0.0);
    assert!(close(y, 92.75, 1e-12));
    let c1 = crit_factor(1, b.ra.crit.q.cdm, 1.0, 0.0);
    let hit = |c: f64| InducingHit {
        y,
        g: b.ra.g,
        b: 1.0,
        c,
        part: 1.0,
        v_sd_live: 0.0,
        t: 0.0,
    };
    let s0 = snapshot(&ctx, &b.ra, StatusType::SLA, &hit(1.0), 0.0);
    assert!(close(s0.seed, 143.7625, 1e-12));
    assert_eq!(s0.ticks, 6);
    assert!((dot_tick(&ctx, &s0, StatusType::SLA) - 78.533656).abs() < 5e-7);
    let s1 = snapshot(&ctx, &b.ra, StatusType::SLA, &hit(c1), 0.0);
    assert!((dot_tick(&ctx, &s1, StatusType::SLA) - 343.787408).abs() < 5e-7);
    // The SLA tick is Cinematic: on armored health it lands unchanged (05 E-5.24).
    let mut w = [0.0; N_DT];
    w[DamageType::CIN.index()] = dot_tick(&ctx, &s0, StatusType::SLA);
    let st = TargetStateView {
        armor_eff: b.cs.enemy.armor0,
        class: InstanceClass {
            tick: true,
            ..class(false)
        },
        status_instance: true,
        ..TargetStateView::default()
    };
    let landed: f64 = instance_on_layer_types(&ctx, &w, Layer::HP, &st, &b.cs.enemy)
        .iter()
        .sum();
    assert!((landed - 78.533656).abs() < 5e-7, "{landed}");

    // Step 7: Xata's Whisper 0.26 on the same pellet: XH 162.945809 (k = 0), 717.136683 (k = 1); Void on armored
    // health 59.055875 and 259.909320.
    let x = braton(
        "crates/wfd-engine/tests/spec_vectors/scenarios/braton_prime_lancer_l100_sp_xata.json",
    );
    let insts = instances(x.gd.bundle(), &x.cs, &x.cb.mechanics[0], &x.ra);
    let xata = insts
        .iter()
        .find(|i| matches!(i.mechanic, Mechanic::ExtraHit(_)))
        .expect("the Xata's Whisper mechanic");
    assert!(close(xata.magnitude, 0.26, 1e-12));
    let rules = &x.gd.bundle().rules;
    let cx = ev_ctx(rules, &x.cs);
    let shot = shot_rec(AttackIdx(0), 0.0);
    let w1 = hit_w(&x, y_at(&x, 0.0));
    assert!(close(w1.iter().sum::<f64>(), 404.332031, 5e-7));
    let out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws(w1, x.ra.faction, 1.0),
        x.ra.crit.cc,
        x.ra.crit.q.cdm,
        143.7625,
        x.ra.status.sc,
        false,
    );
    let mut acc = EvAcc::default();
    mechanic_impl(&xata.mechanic).ev_instance(
        &cx,
        xata,
        &x.ra,
        &point(),
        &out,
        View::Armor,
        &mut acc,
    );
    assert_eq!(acc.hits.len(), 1);
    let h = acc.hits[0];
    assert!(h.crit_scaled && h.kind == InstanceKind::ExtraHit);
    let k0: f64 = h.w.iter().sum();
    assert!((k0 - 162.945809).abs() < 5e-7, "{k0}");
    assert!((k0 * c1 - 717.136683).abs() < 5e-7);
    assert!((on_armored_health(&x, &h.w) - 59.055875).abs() < 5e-7);
    let wk1 = h.w.map(|v| v * c1);
    assert!((on_armored_health(&x, &wk1) - 259.909320).abs() < 5e-7);
    // Its Void roll: SC 0.26 Void procs per parent (04 §6.3).
    let mut pm = ProcMass::default();
    mechanic_impl(&xata.mechanic).ev_procs(&cx, xata, &x.ra, &point(), &out, &mut pm);
    assert!(close(pm.mass[StatusType::VOI.index()], 0.26, 1e-12));
}

#[test]
fn tv_04_09_slash_dot_and_xata_with_co() {
    // TV-04-09: Galvanized CO 2 (adding, C 1.6): Y 148.75; Slash seed 230.5625, ticks 125.622656 (k = 0),
    // 551.029617 (k = 1); Xata 0.26: XH 261.328184, on armored health 94.712252.
    let b = braton(
        "crates/wfd-engine/tests/spec_vectors/scenarios/braton_prime_galvanized_co2_lancer_l100_sp.json",
    );
    let ctx = StageCtx::new(&b.gd.bundle().rules, CompatFlags::empty());
    let c = b.ra.co.c_flat + b.ra.co.c_status * f64::from(b.ra.co.count_manual);
    let y = y_at(&b, c);
    assert!(close(y, 148.75, 1e-12));
    let hit = |c: f64| InducingHit {
        y,
        g: b.ra.g,
        b: 1.0,
        c,
        part: 1.0,
        v_sd_live: 0.0,
        t: 0.0,
    };
    let s0 = snapshot(&ctx, &b.ra, StatusType::SLA, &hit(1.0), 0.0);
    assert!((s0.seed - 230.5625).abs() < 5e-7);
    assert!((dot_tick(&ctx, &s0, StatusType::SLA) - 125.622656).abs() < 5e-7);
    let c1 = crit_factor(1, b.ra.crit.q.cdm, 1.0, 0.0);
    let s1 = snapshot(&ctx, &b.ra, StatusType::SLA, &hit(c1), 0.0);
    assert!((dot_tick(&ctx, &s1, StatusType::SLA) - 551.029617).abs() < 5e-7);
    let x = braton(
        "crates/wfd-engine/tests/spec_vectors/scenarios/braton_prime_galvanized_co2_lancer_l100_sp_xata.json",
    );
    let insts = instances(x.gd.bundle(), &x.cs, &x.cb.mechanics[0], &x.ra);
    let xata = insts
        .iter()
        .find(|i| matches!(i.mechanic, Mechanic::ExtraHit(_)))
        .expect("Xata");
    let w1 = hit_w(&x, y_at(&x, c));
    let shot = shot_rec(AttackIdx(0), 0.0);
    let out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws(w1, x.ra.faction, 1.0),
        x.ra.crit.cc,
        x.ra.crit.q.cdm,
        0.0,
        x.ra.status.sc,
        false,
    );
    let rules = &x.gd.bundle().rules;
    let cx = ev_ctx(rules, &x.cs);
    let mut acc = EvAcc::default();
    mechanic_impl(&xata.mechanic).ev_instance(
        &cx,
        xata,
        &x.ra,
        &point(),
        &out,
        View::Armor,
        &mut acc,
    );
    let xh: f64 = acc.hits[0].w.iter().sum();
    assert!((xh - 261.328184).abs() < 5e-7, "{xh}");
    assert!((on_armored_health(&x, &acc.hits[0].w) - 94.712252).abs() < 5e-7);
}

/// A resolved attack of the Braton scenario reshaped for a synthetic vector: no faction, no extra-hit kinds; with
/// `melee` the melee terms of the fixture Nikana Prime's light loop (a melee attack for the melee-only rules).
fn synthetic(b: &Braton, melee: bool) -> crate::resolve::ResolvedAttack {
    let mut ra = b.ra;
    ra.faction = 0.0;
    ra.xh = Default::default();
    ra.melee = if melee { melee_terms() } else { None };
    ra
}

fn melee_terms() -> Option<crate::resolve::MeleeResolved> {
    let gd = game_data();
    let ras = resolve_input(
        &gd,
        &input("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json"),
    );
    let m = ras.iter().find_map(|r| r.melee);
    assert!(m.is_some(), "the Nikana scenario resolves a melee attack");
    m
}

fn lash_params() -> Mechanic {
    serde_json::from_value(serde_json::json!({ "extra_hit": {
        "element": "TOX", "part": "once", "status": "forced", "melee_factor": 2.0, "status_duration_add": 0.0,
        "triggers": ["pellet_hit"] } }))
    .expect("an extra_hit mechanic")
}

fn xata_params() -> Mechanic {
    serde_json::from_value(serde_json::json!({ "extra_hit": {
        "element": "VOI", "part": "twice", "status": "roll_weapon_sc", "melee_factor": 1.0,
        "status_duration_add": 0.0, "triggers": ["pellet_hit", "blast_detonation"] } }))
    .expect("an extra_hit mechanic")
}

fn inst_of(m: Mechanic, magnitude: f64) -> MechInst {
    bare_inst(
        m,
        magnitude,
        crate::stats::EffectRef {
            item: wfd_model::ItemId(0),
            effect: 0,
        },
        wfd_model::EffectKey::new("test#xh"),
    )
}

#[test]
fn tv_04_11_toxic_lash_and_xata_extra_hits() {
    // TV-04-11: Toxic Lash 0.30 on a gun hit of 100 with Infected Clip (E_TOX 0.9, F 0): XH 57.0, Toxin tick 54.15;
    // after a Burning Hate hit (V_sd 2.2) 119.13; with Saryn as the frame (SD 0.25) 7 ticks.
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let mut ra = synthetic(&b, false);
    ra.status.dot_k[StatusType::TOX.index()] = 0.5 * 1.9;
    ra.status.sd = 0.0;
    let lash = inst_of(lash_params(), 0.30);
    let shot = shot_rec(AttackIdx(0), 0.0);
    let mut w = [0.0; N_DT];
    w[DamageType::IMP.index()] = 190.0;
    let mut out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws(w, 0.0, 1.0),
        0.0,
        2.0,
        0.0,
        0.0,
        false,
    );
    let mut acc = EvAcc::default();
    mechanic_impl(&lash.mechanic).ev_instance(
        &cx,
        &lash,
        &ra,
        &point(),
        &out,
        View::Health,
        &mut acc,
    );
    assert!((acc.hits[0].w[DamageType::TOX.index()] - 57.0).abs() < 1e-9);
    let dot = acc.dots[0];
    assert_eq!(dot.status, StatusType::TOX);
    assert!(!dot.snap.plus_one);
    let ctx = cx.stage;
    assert!((dot_tick(&ctx, &dot.snap, StatusType::TOX) - 54.15).abs() < 1e-9);
    out.v_sd = 2.2;
    let mut acc = EvAcc::default();
    mechanic_impl(&lash.mechanic).ev_instance(
        &cx,
        &lash,
        &ra,
        &point(),
        &out,
        View::Health,
        &mut acc,
    );
    assert!((dot_tick(&ctx, &acc.dots[0].snap, StatusType::TOX) - 119.13).abs() < 1e-9);
    ra.status.sd = 0.25;
    let mut acc = EvAcc::default();
    mechanic_impl(&lash.mechanic).ev_instance(
        &cx,
        &lash,
        &ra,
        &point(),
        &out,
        View::Health,
        &mut acc,
    );
    assert_eq!(acc.dots[0].snap.ticks, 7);
    // One forced certain Toxin proc per parent (04 §6.3).
    let mut pm = ProcMass::default();
    mechanic_impl(&lash.mechanic).ev_procs(&cx, &lash, &ra, &point(), &out, &mut pm);
    assert_eq!(pm.certain[StatusType::TOX.index()], 1);
    assert!(close(pm.mass[StatusType::TOX.index()], 1.0, 1e-12));
    // Toxic Lash on melee (p 0.30 × 2 = 0.60), H_w 1000, F 0.3: XH 780.0; tick (E 0, A_sd 0) 780 × 0.5 × 1.3 = 507.0.
    let mut rm = synthetic(&b, true);
    rm.faction = 0.3;
    rm.status.dot_k[StatusType::TOX.index()] = 0.5;
    rm.status.sd = 0.0;
    let mut w = [0.0; N_DT];
    w[DamageType::SLA.index()] = 1000.0;
    let out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws(w, 0.3, 1.0),
        0.0,
        2.0,
        0.0,
        0.0,
        true,
    );
    let mut acc = EvAcc::default();
    mechanic_impl(&lash.mechanic).ev_instance(
        &cx,
        &lash,
        &rm,
        &point(),
        &out,
        View::Health,
        &mut acc,
    );
    assert!((acc.hits[0].w[DamageType::TOX.index()] - 780.0).abs() < 1e-9);
    assert!((dot_tick(&ctx, &acc.dots[0].snap, StatusType::TOX) - 507.0).abs() < 1e-9);
    // Xata's Whisper 0.26, parent 100 base, A 1.65, k = 1 with CDM 2.0, F 0.3: body H_w 689 → 232.882; head (Part 2)
    // H_w 1378 → 931.528. MC with the rolled tier k = 1, c = 2.
    let xata = inst_of(xata_params(), 0.26);
    let mut rx = synthetic(&b, false);
    rx.faction = 0.3;
    for (part, total, want) in [(1.0, 344.5, 232.882), (2.0, 689.0, 931.528)] {
        let mut w = [0.0; N_DT];
        w[DamageType::IMP.index()] = total;
        let mut out = outcome_ev(
            &shot,
            InstanceKind::Direct,
            hws(w, 0.3, part),
            0.0,
            2.0,
            0.0,
            0.0,
            false,
        );
        out.tier = TierOutcome::Rolled { k: 1, c: 2.0 };
        out.procs = ProcOutcome::Rolled([0; N_ST]);
        let mut st = McState::default();
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 0, &mut ord);
        let mut sink = McSink::new();
        mechanic_impl(&xata.mechanic).mc_instance(
            &cx,
            &xata,
            &rx,
            &mut st,
            &mc_event(),
            &out,
            &mut rng,
            &mut sink,
        );
        let xh: f64 = sink.hits[0].w.iter().sum();
        assert!((xh - want).abs() < 1e-9, "{xh} vs {want}");
        assert!(!sink.hits[0].crit_scaled);
    }
}

#[test]
fn tv_04_40_extra_hit_on_a_merged_beam_tick() {
    // TV-04-40: two beams merged per tick, 100 weapon-side each (H_w 200), Toxic Lash 0.30, F 0: one extra hit of
    // 60.0 and one forced Toxin proc per tick (MC: rolled tier 0).
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let ra = synthetic(&b, false);
    let lash = inst_of(lash_params(), 0.30);
    let shot = shot_rec(AttackIdx(0), 0.0);
    let mut w = [0.0; N_DT];
    w[DamageType::HEA.index()] = 200.0;
    let mut out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws(w, 0.0, 1.0),
        0.0,
        2.0,
        0.0,
        0.0,
        false,
    );
    out.tier = TierOutcome::Rolled { k: 0, c: 1.0 };
    out.procs = ProcOutcome::Rolled([0; N_ST]);
    let mut st = McState::default();
    let mut ord = OrdinalTable::new();
    let mut rng = McRng::new(0, 0, &mut ord);
    let mut sink = McSink::new();
    mechanic_impl(&lash.mechanic).mc_instance(
        &cx,
        &lash,
        &ra,
        &mut st,
        &mc_event(),
        &out,
        &mut rng,
        &mut sink,
    );
    assert_eq!(sink.hits.len(), 1);
    assert!((sink.hits[0].w[DamageType::TOX.index()] - 60.0).abs() < 1e-9);
    assert_eq!(sink.procs.len(), 1);
    assert_eq!(
        (sink.procs[0].status, sink.procs[0].stacks),
        (StatusType::TOX, 1)
    );
}

#[test]
fn tv_04_28_melee_duplicate_bug_path() {
    // TV-04-28 bug path: melee hit H_w 100 at k = 0, F 0, CC 0.6, CDM 2.0 (E[c] 1.6), rank 5 (p_dup 1.0), Toxic Lash
    // on melee p_xh 0.60: melee copies 0; extra hits per parent 1.6; the parent's extra hit 0.6 × 100 × 1.6 = 96.0; the
    // duplicated one 0.6 × (0.6 × 100 × 2.0) = 72.0; 168.0 per parent.
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let mut ra = synthetic(&b, true);
    ra.xh[0] = crate::resolve::ExtraHitResolved {
        p: 0.6,
        ty: Some(DamageType::TOX),
        part: false,
        status: crate::resolve::XhProc::Forced(StatusType::TOX),
        dur_add: 0.0,
        on_pellet: true,
        on_detonation: false,
    };
    let mut lash = inst_of(lash_params(), 0.30);
    lash.xh_slot = Some(0);
    let dup: Mechanic = serde_json::from_value(
        serde_json::json!({ "repeat_hit": { "on": { "crit_tier_eq": 1 } } }),
    )
    .expect("repeat_hit");
    let dup = inst_of(dup, 1.0);
    let shot = shot_rec(AttackIdx(0), 0.0);
    let mut w = [0.0; N_DT];
    w[DamageType::SLA.index()] = 100.0;
    let out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws(w, 0.0, 1.0),
        0.6,
        2.0,
        0.0,
        0.0,
        true,
    );
    let mut acc = EvAcc::default();
    for m in [&lash, &dup] {
        mechanic_impl(&m.mechanic).ev_instance(&cx, m, &ra, &point(), &out, View::Health, &mut acc);
    }
    assert!(
        acc.hits.iter().all(|h| h.kind != InstanceKind::Duplicate),
        "no melee copy"
    );
    let e_c = out.mean_c();
    assert!(close(e_c, 1.6, 1e-12));
    let parent = acc.hits[0];
    assert!(parent.crit_scaled);
    let parent_xh = parent.w.iter().sum::<f64>() * e_c;
    assert!((parent_xh - 96.0).abs() < 1e-9);
    let copy = acc.hits[1];
    assert!(!copy.crit_scaled && close(copy.weight, 0.6, 1e-12));
    let copy_xh = copy.w.iter().sum::<f64>() * copy.weight;
    assert!((copy_xh - 72.0).abs() < 1e-9);
    assert!((parent_xh + copy_xh - 168.0).abs() < 1e-9);
    let per_parent = 1.0 + acc.hits[1..].iter().map(|h| h.weight).sum::<f64>();
    assert!(close(per_parent, 1.6, 1e-12));
    // Without an extra-hit kind: instances per parent 1 + p_dup·P(k = 1) (CC 0.6 → 1.6; CC 2.5 → 1.0; rank 0 p 0.25
    // → 1.15; TV-04-28's T15a rows), the copy at crit factor 1 with its own crit (kind Duplicate).
    ra.xh = Default::default();
    for (cc, p, want) in [
        (0.6, 1.0, 1.6),
        (1.4, 1.0, 1.6),
        (2.5, 1.0, 1.0),
        (0.6, 0.25, 1.15),
    ] {
        let out = outcome_ev(
            &shot,
            InstanceKind::Direct,
            hws(w, 0.0, 1.0),
            cc,
            2.0,
            0.0,
            0.0,
            true,
        );
        let d = MechInst {
            magnitude: p,
            ..dup.clone()
        };
        let mut acc = EvAcc::default();
        mechanic_impl(&d.mechanic).ev_instance(
            &cx,
            &d,
            &ra,
            &point(),
            &out,
            View::Health,
            &mut acc,
        );
        let weight: f64 = acc.hits.iter().map(|h| h.weight).sum();
        assert!(
            close(1.0 + weight, want, 1e-12),
            "cc {cc}: {}",
            1.0 + weight
        );
        assert!(
            acc.hits
                .iter()
                .all(|h| h.kind == InstanceKind::Duplicate && h.crit_scaled)
        );
    }
}

#[test]
fn tv_04_38_devouring_attrition_tier_factor() {
    // TV-04-38: CC 0.3, CDM 2.0, k ≤ 1: E[c·DA] = 0.7 × (1 + 0.5 × 20) + 0.3 × 2.0 = 8.3 (without the perk 1.3).
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let da: Mechanic = serde_json::from_value(
        serde_json::json!({ "random_multiplier": { "factor": 21.0, "on": { "crit_tier_eq": 0 } } }),
    )
    .expect("random_multiplier");
    let da = inst_of(da, 0.5);
    let dist = crit_tiers(0.3, 0.0, 0);
    let e = |with: bool| -> f64 {
        (0u32..3)
            .map(|i| {
                let k = dist.base + i;
                let g = if with {
                    mechanic_impl(&da.mechanic).ev_tier_factor(&cx, &da, &b.ra, k)
                } else {
                    1.0
                };
                dist.p[i as usize] * crit_factor(k, 2.0, 1.0, 0.0) * g
            })
            .sum()
    };
    assert!(close(e(true), 8.3, 1e-12));
    assert!(close(e(false), 1.3, 1e-12));
    // MC: on a tier-0 instance a success multiplies G by 21 (sink.g_mult).
    let shot = shot_rec(AttackIdx(0), 0.0);
    let mut out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws([0.0; N_DT], 0.0, 1.0),
        0.3,
        2.0,
        0.0,
        0.0,
        false,
    );
    out.tier = TierOutcome::Rolled { k: 0, c: 1.0 };
    let always = MechInst {
        magnitude: 1.0,
        ..da.clone()
    };
    let mut st = McState::default();
    let mut ord = OrdinalTable::new();
    let mut rng = McRng::new(0, 0, &mut ord);
    let mut sink = McSink::new();
    mechanic_impl(&always.mechanic).mc_instance(
        &cx,
        &always,
        &b.ra,
        &mut st,
        &mc_event(),
        &out,
        &mut rng,
        &mut sink,
    );
    assert!(close(sink.g_mult, 21.0, 1e-12));
}

#[test]
fn tv_04_26_melee_afflictions() {
    // TV-04-26: single-source melee weapon, B' 100, A 1.65, F 0.30, A_sd 0, non-crit body procs; SLA and TOX present;
    // E_TOX 0.9 on the melee weapon; rank 5: MBD 344.5; H_aff (344.5 + 344.5) × 1.3 = 895.7; new Slash tick 895.7 ×
    // 0.35 × 1.3 = 407.5435; new Toxin tick 895.7 × 0.5 × 1.3 × 1.9 = 1106.1895; 6 new stacks of each.
    // The live procs are built by `status::dot::snapshot` from their inducing hit: once with Y = B'(1 + A) and G = 1
    // (seed = MBD), once with a CO term in Y (×1.2) and the combo multiplier M(c) = 3 in G (seed 1240.2 ≠ MBD): MBD_p
    // omits both (04 E-4.20 Decision, OQ-441), so H_aff and the new ticks are the same.
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let mut ra = synthetic(&b, true);
    ra.base_total = 100.0;
    ra.a = 1.65;
    ra.faction = 0.3;
    ra.status.a_sd = 0.0;
    ra.status.a_sd_type = [0.0; N_ST];
    ra.status.dot_k[StatusType::TOX.index()] = 0.5 * 1.9;
    ra.status.dot_k[StatusType::SLA.index()] = 0.35;
    let ctx = cx.stage;
    let mbd = 100.0 * 2.65 * 1.3;
    assert!(close(mbd, 344.5, 1e-12));
    assert!(close(crate::status::dot::mbd_base(&ra), 344.5, 1e-12));
    let acx = crate::status::apply::ApplyCtx {
        stage: ctx,
        caps: [crate::status::CAP_UNBOUNDED; N_ST],
        immune: StatusSet::empty(),
        no_freeze: false,
        ragdoll_immune: false,
        rag_before: false,
        heat_inherit: Default::default(),
    };
    for (y, g, seed) in [
        (265.0, 1.0, 344.5),
        (265.0 * 1.2, 3.0, 265.0 * 1.2 * 1.3 * 3.0),
    ] {
        let mut st = McState::default();
        let mut seq = 0;
        let hit = crate::status::dot::InducingHit {
            y,
            g,
            b: 1.0,
            c: 1.0,
            part: 1.0,
            v_sd_live: 0.0,
            t: 0.0,
        };
        for s in [StatusType::SLA, StatusType::TOX] {
            let snap = crate::status::dot::snapshot(&ctx, &ra, s, &hit, 0.0);
            assert!(close(snap.seed, seed, 1e-9) && close(snap.mbd, 344.5, 1e-12));
            let p = crate::instance::ProcApply {
                status: s,
                anchor: Anchor::default(),
                source: AttackIdx(0),
                stacks: 1,
                duration: 6.0,
                snap: Some(snap),
            };
            crate::status::apply::apply(&acx, &mut st, &p, 0, &mut seq);
        }
        assert!(close(
            crate::mechanics::stack_present_statuses::avg_seed(&st, StatusType::SLA).unwrap(),
            344.5,
            1e-12
        ));
        let aff: Mechanic = serde_json::from_value(serde_json::json!({ "stack_present_statuses": {
            "statuses": ["KND", "LIF"], "ragdoll": true } }))
        .expect("stack_present_statuses");
        let aff = inst_of(aff, 6.0);
        let mut shot = shot_rec(AttackIdx(0), 1.0);
        shot.flags = ShotFlags::MELEE_HIT;
        let mut procs = [0u8; N_ST];
        procs[StatusType::KND.index()] = 1;
        let mut out = outcome_ev(
            &shot,
            InstanceKind::Direct,
            hws([0.0; N_DT], 0.3, 1.0),
            0.0,
            2.0,
            0.0,
            0.0,
            true,
        );
        out.tier = TierOutcome::Rolled { k: 0, c: 1.0 };
        out.procs = ProcOutcome::Rolled(procs);
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 0, &mut ord);
        let mut sink = McSink::new();
        mechanic_impl(&aff.mechanic).mc_instance(
            &cx,
            &aff,
            &ra,
            &mut st,
            &mc_event(),
            &out,
            &mut rng,
            &mut sink,
        );
        assert_eq!(sink.procs.len(), 2);
        for p in &sink.procs {
            assert_eq!(p.stacks, 6);
            let snap = p.snap.expect("a DoT snapshot");
            assert!(close(snap.seed, 895.7, 1e-12), "G {g}: {}", snap.seed);
            let want = if p.status == StatusType::SLA {
                407.5435
            } else {
                1106.1895
            };
            assert!(
                (dot_tick(&ctx, &snap, p.status) - want).abs() < 1e-9,
                "{:?}",
                p.status
            );
        }
    }
}

#[test]
fn tv_03_40_primary_debilitate_seed() {
    // TV-03-40: inducing Y 100, F 0.3, k 0; ordinary Toxin proc S 130, tick 85.15, six ticks 510.9; Debilitate S 169
    // (130 × 1.3), no "+1", tick 109.85, six ticks 659.1 (faction three times).
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let ctx = cx.stage;
    let mut ra = synthetic(&b, false);
    ra.faction = 0.3;
    ra.status.a_sd = 0.0;
    ra.status.a_sd_type = [0.0; N_ST];
    ra.status.sd = 0.0;
    ra.status.sd_type = [0.0; N_ST];
    ra.status.dot_k[StatusType::TOX.index()] = 0.5;
    ra.status.dot_k[StatusType::ELE.index()] = 0.5;
    let seed = proc_seed(100.0, 0.3, 1.0, 1.0, 1.0, 1.0);
    let ordinary = ProcSnapshot {
        seed,
        elem_dot: 0.0,
        f_tick: 0.3,
        a_sd: 0.0,
        a_sd_type: 0.0,
        v_sd: 1.0,
        m_og: 1.0,
        t_proc: 0.0,
        ticks: 6,
        mbd: 0.0,
        plus_one: true,
    };
    assert!((dot_tick(&ctx, &ordinary, StatusType::TOX) - 85.15).abs() < 1e-9);
    assert!((6.0 * dot_tick(&ctx, &ordinary, StatusType::TOX) - 510.9).abs() < 1e-9);
    // The mechanic on a Corrosive proc with 10 live stacks (p_deb 1.0): one component proc with seed S·(1 + F).
    let deb: Mechanic = serde_json::from_value(serde_json::json!({ "proc_after_ticks": {
        "combined": ["COR"], "stacks_at_least": 10, "adds": "component" } }))
    .expect("proc_after_ticks");
    let deb = inst_of(deb, 1.0);
    let mut st = McState::default();
    st.external[StatusType::COR.index()] = 10;
    let shot = shot_rec(AttackIdx(0), 0.0);
    let mut procs = [0u8; N_ST];
    procs[StatusType::COR.index()] = 1;
    let mut out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws([0.0; N_DT], 0.3, 1.0),
        0.0,
        2.0,
        100.0 * 1.3,
        0.0,
        false,
    );
    out.tier = TierOutcome::Rolled { k: 0, c: 1.0 };
    out.procs = ProcOutcome::Rolled(procs);
    let mut ord = OrdinalTable::new();
    let mut rng = McRng::new(0, 0, &mut ord);
    let mut sink = McSink::new();
    mechanic_impl(&deb.mechanic).mc_instance(
        &cx,
        &deb,
        &ra,
        &mut st,
        &mc_event(),
        &out,
        &mut rng,
        &mut sink,
    );
    assert_eq!(sink.procs.len(), 1);
    let p = sink.procs[0];
    assert!(matches!(p.status, StatusType::ELE | StatusType::TOX));
    let snap = p.snap.expect("a DoT");
    assert!(close(snap.seed, 169.0, 1e-12) && !snap.plus_one);
    let tox = ProcSnapshot {
        plus_one: false,
        seed: 169.0,
        ..ordinary
    };
    assert!((dot_tick(&ctx, &tox, StatusType::TOX) - 109.85).abs() < 1e-9);
    assert!((6.0 * dot_tick(&ctx, &tox, StatusType::TOX) - 659.1).abs() < 1e-9);
    // k = 1 with CDM Q(2.0): S_i 260.063508, Debilitate 338.082560, tick 219.753664 (ordinary 169.691280).
    let q = 2.000_488_519_668_579;
    let s_i: f64 = 130.0 * q;
    assert!((s_i - 260.063508).abs() < 5e-7);
    let k1 = ProcSnapshot {
        seed: s_i * 1.3,
        plus_one: false,
        ..ordinary
    };
    assert!((dot_tick(&ctx, &k1, StatusType::TOX) - 219.753664).abs() < 5e-7);
    let o1 = ProcSnapshot {
        seed: s_i,
        ..ordinary
    };
    assert!((dot_tick(&ctx, &o1, StatusType::TOX) - 169.691280).abs() < 5e-7);
}

#[test]
fn tv_03_32_36_38_tick_dips_counts_and_overguard() {
    let rules = crate::test_support::mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let slash = |seed: f64| ProcSnapshot {
        seed,
        elem_dot: 0.0,
        f_tick: 0.0,
        a_sd: 0.0,
        a_sd_type: 0.0,
        v_sd: 1.0,
        m_og: 1.0,
        t_proc: 0.0,
        ticks: 6,
        mbd: 0.0,
        plus_one: true,
    };
    let g = |seed: f64, m_tick: f64| group_tick(&ctx, StatusType::SLA, &[slash(seed)], m_tick);
    // TV-03-32: Mecha (one aura 2.5): S 40 × 2.5 = 100, marked tick 88.375, after the mark 35.35; Vauban: S 125, while
    // incapacitated 55.125, after 44.1; applied before (S 100), during 44.1875.
    assert!((g(100.0, 2.5) - 88.375).abs() < 1e-12);
    assert!((g(100.0, 1.0) - 35.35).abs() < 1e-12);
    assert!((g(125.0, 1.25) - 55.125).abs() < 1e-12);
    assert!((g(125.0, 1.0) - 44.1).abs() < 1e-12);
    assert!((g(100.0, 1.25) - 44.1875).abs() < 1e-12);
    // TV-03-36: Ash's passive SD_SLA 0.5, A_sd,SLA 0.25, Y 100, F 0.3: 9 ticks of 74.50625 = 670.55625.
    let ash = ProcSnapshot {
        seed: 130.0,
        f_tick: 0.3,
        a_sd_type: 0.25,
        ticks: crate::status::rules::tick_count(0.5),
        ..slash(0.0)
    };
    assert_eq!(ash.ticks, 9);
    assert!(
        (f64::from(ash.ticks) * dot_tick(&ctx, &ash, StatusType::SLA) - 670.55625).abs() < 1e-9
    );
    // TV-03-38: Secondary Fortifier ×8: the same tick on overguard 282.8, on health 35.35.
    let og = ProcSnapshot {
        m_og: 8.0,
        ..slash(100.0)
    };
    assert!(
        (crate::status::dot::dot_tick_on_overguard(&ctx, &og, StatusType::SLA) - 282.8).abs()
            < 1e-9
    );
    assert!((dot_tick(&ctx, &og, StatusType::SLA) - 35.35).abs() < 1e-9);
}

#[test]
fn tv_07_18_reaper_prime_heavy_bleed() {
    // TV-07-18: B 200, Pressure Point 1.20, Smite Grineer F 0.30, H 6, M 5, non-crit: seed 200 × 6 × 2.2 × 1.3 × 5 =
    // 17,160; tick with the "+1" 7,808.255 (× 6 = 46,849.53); without it (compat, D-025) 7,807.8 (46,846.8).
    let rules = crate::test_support::mini_rules();
    let seed = proc_seed(200.0 * 6.0 * 2.2, 0.3, 5.0, 1.0, 1.0, 1.0);
    assert!(close(seed, 17_160.0, 1e-12));
    let snap = ProcSnapshot {
        seed,
        elem_dot: 0.0,
        f_tick: 0.3,
        a_sd: 0.0,
        a_sd_type: 0.0,
        v_sd: 1.0,
        m_og: 1.0,
        t_proc: 0.0,
        ticks: 6,
        mbd: 0.0,
        plus_one: true,
    };
    for (flags, tick, total) in [
        (CompatFlags::empty(), 7808.255, 46_849.53),
        (CompatFlags::D025_DOT_1_ACCUMULATOR, 7807.8, 46_846.8),
    ] {
        let ctx = StageCtx::new(&rules, flags);
        let t = dot_tick(&ctx, &snap, StatusType::SLA);
        assert!(
            (t - tick).abs() < 0.005 && (6.0 * t - total).abs() < 0.005,
            "{t}"
        );
    }
}

#[test]
fn tv_05_29_33_34_35_enemy_side_of_status_instances() {
    let rules = crate::test_support::mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    // TV-05-29 [tick]: X_att 40000 (IMP 30000, HEA 10000), C_att 100000, MS_att 1: Att 28571.428571428572 (IMP
    // 21428.57142857143, HEA 7142.857142857143).
    let att = crate::enemy::attenuate(40_000.0, 100_000.0, 1.0);
    assert!(close(att, 28571.428571428572, 1e-12));
    assert!(close(att * 30_000.0 / 40_000.0, 21428.57142857143, 1e-12));
    assert!(close(att * 10_000.0 / 40_000.0, 7142.857142857143, 1e-12));
    // TV-05-33: A0 2700, the episode ends with k_h 4: A_eff 1605.4296052536733 at t_exp + 1.5, 2700 at t_exp + 6.
    let mut h = crate::mc::state::HeatState {
        strip: 4,
        live: true,
        ..Default::default()
    };
    crate::status::heat::end(&mut h, 10_000_000);
    let armor = |h: &crate::mc::state::HeatState| {
        crate::enemy::effective_armor(
            2700.0,
            &crate::enemy::ArmorStrips::default(),
            crate::status::heat::strip_value(&ctx, h),
            0,
        )
    };
    crate::status::heat::step_strip(&mut h, 11_500_000);
    assert!(close(armor(&h), 1605.4296052536733, 1e-12));
    crate::status::heat::step_strip(&mut h, 16_000_000);
    assert!(close(armor(&h), 2700.0, 1e-12));
    // TV-05-34: an Eximus Heavy Gunner (OG) and a pure Cold weapon: overguard view cap 4, cold_cd 0.25; health view
    // cap 10. TV-05-35 (Councilor Vay Hek, boss): VIR 10, COL 4, BLA 4.
    use crate::status::rules::{CapInputs, cap, cold_cd};
    let col = |og: bool, boss: bool, s: StatusType| {
        cap(
            s,
            &CapInputs {
                base: Some(10),
                og_present: og,
                boss,
                ..CapInputs::default()
            },
        )
    };
    assert_eq!(col(true, false, StatusType::COL), 4);
    assert!((cold_cd(4, false) - 0.25).abs() < 1e-12);
    assert_eq!(col(false, false, StatusType::COL), 10);
    assert_eq!(
        (
            col(false, true, StatusType::VIR),
            col(false, true, StatusType::COL),
            col(false, true, StatusType::BLA)
        ),
        (10, 4, 4)
    );
}

#[test]
fn mechanic_ids_of_every_kind_are_distinct_strings() {
    // 08 E-8.16, E-8.17: the derived ids of the mechanics are registered at L0 and checked distinct.
    let mut table = crate::mc::MechIdTable::new();
    for name in crate::mc::keys::FIXED_MECHANIC_IDS {
        table.insert(name).expect("fixed ids are distinct");
    }
    let mut n = 0;
    for m in [lash_params(), xata_params()] {
        let inst = inst_of(m, 0.3);
        for s in mechanic_impl(&inst.mechanic).mechanic_ids(&inst) {
            table.insert(&s).expect("distinct");
            n += 1;
        }
    }
    assert!(n >= 2);
    let _: SmallVec<[u8; 1]> = SmallVec::new();
}

#[test]
fn tv_03_28_cap_for_on_resolved_caps() {
    // TV-03-28 through the production path: the caps the engine resolves (05 `scale_enemy` → `ScaledEnemy.caps` /
    // `caps_og`, L3 → `StatusResolved.caps` / `caps_og` with the `stack_cap` rows) and `status::rules::cap_for`, which
    // adds the attack-dependent Evensong rule and the D-305 compat branch (03 E-3.2).
    use crate::status::rules::{CAP_UNBOUNDED, CapInputs, cap, cap_for};
    use StatusType as S;
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let game = StageCtx::new(rules, CompatFlags::empty());
    let compat = StageCtx::new(rules, CompatFlags::D305_EVENSONG_PUNCTURE_CAP);
    let base = |s: S| rules.status[s.index()].cap;
    // The resolved caps of the fixture Lancer (no overguard, not status-capped) are the "normal" row of every status,
    // and its overguard caps equal them (OG_max = 0).
    for s in StatusType::ALL {
        let want = cap(
            *s,
            &CapInputs {
                base: base(*s),
                ..CapInputs::default()
            },
        );
        assert_eq!(b.ra.status.caps[s.index()], want, "{s:?}");
        assert_eq!(b.cs.enemy.caps[s.index()], want, "{s:?}");
        for og in [false, true] {
            assert_eq!(cap_for(&game, &b.ra, &b.cs.enemy, *s, og, false), want);
        }
    }
    assert_eq!(b.ra.status.caps[S::SLA.index()], CAP_UNBOUNDED);
    // Resolved caps of the other rows (what scale_enemy and L3 hold), with Evensong added by cap_for.
    let row = |enemy_cap: Option<u8>, og: bool, s: S| {
        let x = CapInputs {
            base: base(s),
            enemy: enemy_cap,
            og_present: og,
            ..CapInputs::default()
        };
        (
            cap(s, &x),
            cap(
                s,
                &CapInputs {
                    evensong: true,
                    ..x
                },
            ),
        )
    };
    for (enemy_cap, og) in [
        (None, false),
        (None, true),
        (Some(4), false),
        (Some(3), true),
    ] {
        for s in StatusType::ALL {
            let (resolved, with_evensong) = row(enemy_cap, og, *s);
            let mut ra = b.ra;
            let mut en = b.cs.enemy.clone();
            if og {
                ra.status.caps_og[s.index()] = resolved;
                en.caps_og[s.index()] = resolved;
            } else {
                ra.status.caps[s.index()] = resolved;
            }
            en.caps[s.index()] = enemy_cap.map_or(base(*s).unwrap_or(CAP_UNBOUNDED), |e| {
                base(*s).map_or(e, |b| b.min(e))
            });
            assert_eq!(cap_for(&game, &ra, &en, *s, og, false), resolved, "{s:?}");
            assert_eq!(
                cap_for(&game, &ra, &en, *s, og, true),
                with_evensong,
                "{s:?} Evensong, enemy cap {enemy_cap:?}, og {og}"
            );
        }
    }
    // The Evensong rows: normal 7, Eximus with OG 5, Acolyte (all 4) 5; D-305 (compat): live stacks capped at 5.
    let pun = S::PUN.index();
    let mut acolyte = b.cs.enemy.clone();
    acolyte.caps[pun] = 4;
    let mut ra4 = b.ra;
    ra4.status.caps[pun] = 4;
    assert_eq!(cap_for(&game, &b.ra, &b.cs.enemy, S::PUN, false, true), 7);
    assert_eq!(cap_for(&game, &b.ra, &b.cs.enemy, S::PUN, true, true), 5);
    assert_eq!(cap_for(&game, &ra4, &acolyte, S::PUN, false, true), 5);
    assert_eq!(cap_for(&compat, &b.ra, &b.cs.enemy, S::PUN, false, true), 5);
    assert_eq!(cap_for(&compat, &ra4, &acolyte, S::PUN, false, true), 4);
    assert_eq!(
        cap_for(&compat, &b.ra, &b.cs.enemy, S::PUN, false, false),
        5
    );
}

#[test]
fn archon_continuity_presence_is_the_union_of_e_2_18() {
    // 02 E-2.17a / E-2.18: Archon Continuity adds one COR proc to an instance that carries TOX; E[N_COR] += A_TOX and
    // A_COR ← A_{TOX, COR}. SC 0.5 (N ≤ 1), w_TOX 0.3, w_COR 0.2: A_TOX = 0.15, A_COR = 0.10, the exact union
    // 1 − Γ(1 − 0.5) = 0.25 (the rolled TOX and COR exclude each other); an independent union would give 0.235.
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let mut ra = synthetic(&b, false);
    ra.status.w = [0.0; N_ST];
    ra.status.w[StatusType::TOX.index()] = 0.3;
    ra.status.w[StatusType::COR.index()] = 0.2;
    ra.status.w[StatusType::IMP.index()] = 0.5;
    ra.status.forced = [0.0; N_ST];
    let m: Mechanic = serde_json::from_value(serde_json::json!({ "proc_on_event": { "on": "proc",
        "on_status": "TOX", "proc": { "status": "COR" }, "count": 1, "chance_if": [] } }))
    .expect("proc_on_event");
    let inst = inst_of(m, 1.0);
    let shot = shot_rec(AttackIdx(0), 1.0);
    let mut out = outcome_ev(
        &shot,
        InstanceKind::Direct,
        hws([0.0; N_DT], 0.0, 1.0),
        0.0,
        2.0,
        100.0,
        0.5,
        false,
    );
    let mut own = ProcMass::default();
    for (s, w) in [
        (StatusType::TOX, 0.3),
        (StatusType::COR, 0.2),
        (StatusType::IMP, 0.5),
    ] {
        own.mass[s.index()] = 0.5 * w;
        own.presence[s.index()] = 1.0 - gamma(0.5, 1.0 - w);
    }
    out.procs = ProcOutcome::Expected(own);
    let st = point();
    let mut procs = own;
    mechanic_impl(&inst.mechanic).ev_procs(&cx, &inst, &ra, &st, &out, &mut procs);
    let cor = StatusType::COR.index();
    assert!(
        close(procs.mass[cor], 0.10 + 0.15, 1e-12),
        "{}",
        procs.mass[cor]
    );
    assert!(
        close(procs.presence[cor], 0.25, 1e-12),
        "{}",
        procs.presence[cor]
    );
}

#[test]
fn a_duplicate_copy_draws_with_the_dup_ids() {
    // 08 E-8.16, E-8.17: "the derived prefixes \"xh/\", \"dup/\", \"xd/\" repeat the ids of their instance": a Melee
    // Duplicate copy (processed as the next instance at its parent's anchor) draws Hunter Munitions with "dup/hm" and
    // Internal Bleeding with "dup/ib", never sharing the parent's ordinals.
    use crate::mc::keys::rng_mech;
    let b = braton("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
    let rules = &b.gd.bundle().rules;
    let cx = ev_ctx(rules, &b.cs);
    let ra = synthetic(&b, true);
    let hm: Mechanic = serde_json::from_value(
        serde_json::json!({ "proc_on_event": { "on": "crit_instance",
        "on_status": null, "proc": { "status": "SLA" }, "count": 1, "chance_if": [] } }),
    )
    .expect("proc_on_event");
    let ib: Mechanic = serde_json::from_value(serde_json::json!({ "proc_on_event": { "on": "proc",
        "on_status": "IMP", "proc": { "status": "SLA" }, "count": 1, "chance_if": [] } }))
    .expect("proc_on_event");
    let mut shot = shot_rec(AttackIdx(0), 1.0);
    shot.flags = ShotFlags::MELEE_HIT;
    for (m, name) in [(hm, "hm"), (ib, "ib")] {
        let mut inst = inst_of(m, 0.5);
        let names = mechanic_impl(&inst.mechanic).mechanic_ids(&inst);
        assert_eq!(
            names.iter().map(|s| &**s).collect::<Vec<_>>(),
            [name, &format!("dup/{name}")]
        );
        inst.ids = names.iter().map(|s| MechanicId(rng_mech(s))).collect();
        let plain = MechanicId(rng_mech(name));
        let dup = MechanicId(rng_mech(&format!("dup/{name}")));
        let mut procs = [0u8; N_ST];
        procs[StatusType::IMP.index()] = 1;
        let outcome = |kind| {
            let mut o = outcome_ev(
                &shot,
                kind,
                hws([0.0; N_DT], 0.0, 1.0),
                0.0,
                2.0,
                100.0,
                1.0,
                true,
            );
            o.tier = TierOutcome::Rolled { k: 1, c: 2.0 };
            o.procs = ProcOutcome::Rolled(procs);
            o
        };
        let parent = outcome(InstanceKind::Direct);
        let copy = outcome(InstanceKind::Duplicate);
        assert_eq!(draw_id(&inst, &parent, 0, name), plain);
        assert_eq!(draw_id(&inst, &copy, 0, name), dup);
        // Drawing for the parent and then for the copy at the same anchor: the copy's draw is ordinal 0 of the "dup/"
        // id, and the parent's id keeps its own sequence.
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 0, &mut ord);
        rng.set_anchor(parent.inst.anchor).expect("anchor");
        let mut st = McState::default();
        for o in [&parent, &copy] {
            let mut sink = McSink::new();
            mechanic_impl(&inst.mechanic).mc_instance(
                &cx,
                &inst,
                &ra,
                &mut st,
                &mc_event(),
                o,
                &mut rng,
                &mut sink,
            );
        }
        let next_plain = rng.next_u(plain);
        let next_dup = rng.next_u(dup);
        let mut ord2 = OrdinalTable::new();
        let mut fresh = McRng::new(0, 0, &mut ord2);
        fresh.set_anchor(parent.inst.anchor).expect("anchor");
        let _ = fresh.next_u(plain);
        let _ = fresh.next_u(dup);
        assert_eq!(
            next_plain.to_bits(),
            fresh.next_u(plain).to_bits(),
            "{name}: ordinal 1 of the plain id"
        );
        assert_eq!(
            next_dup.to_bits(),
            fresh.next_u(dup).to_bits(),
            "{name}: ordinal 1 of the dup id"
        );
    }
}
