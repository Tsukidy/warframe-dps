//! Every mechanic kind of domain-model.md §11.2 in both evaluators on a minimal scenario (work-breakdown.md T14
//! acceptance `cargo test -p wfd-engine --test mechanics`): the 00 §3.8 Braton Prime scenario of the mini fixture
//! (and the fixture Nikana Prime for the melee-only kinds), resolved through `wfd-data` and the engine's L0-L3; one
//! instance per kind with its expected outcome (EV: `ev_instance`, `ev_procs`, `ev_tier_factor`) and with a rolled
//! outcome (MC: `mc_before`, `mc_instance` with the keyed draws of 08 E-8.16), checking the derived instances, the
//! procs, the G factor and the counters each kind emits; and the L0 registration of the derived MC ids (T06 request 6).

// The G factors and multipliers compared here are exact products of exact data values (1, 11, 21).
#![allow(clippy::float_cmp)]

use std::path::{Path, PathBuf};

use smallvec::SmallVec;
use wfd_engine::compile::{CompiledBuild, CompiledScenario};
use wfd_engine::enemy::InstanceClass;
use wfd_engine::ev::kernel::{MAX_COND_VARS, ShotMarks};
use wfd_engine::instance::{Instance, InstanceKind, ProcOutcome, TierOutcome};
use wfd_engine::mc::rng::OrdinalTable;
use wfd_engine::mc::state::{McState, SingleState, StackEntry};
use wfd_engine::mechanics::{self, MechInst};
use wfd_engine::resolve::{HitPart, N_MECH, ResolvedAttack, crit_tiers};
use wfd_engine::schedule::{ShotFlags, ShotRec};
use wfd_engine::{
    Anchor, Engine, EvAcc, EvalCtx, HitWeaponSide, InstanceOutcome, McEvent, McEventKind, McRng,
    McSink, Phase, PointState, ProcMass, StageCtx, SubKey,
};
use wfd_model::{
    AttackIdx, CalcInput, CompatFlags, DamageType, Mechanic, N_DT, N_ST, StatusType, View,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Scn {
    gd: wfd_data::GameData,
    cs: CompiledScenario,
    cb: CompiledBuild,
    ras: Vec<ResolvedAttack>,
}

fn scenario(file: &str) -> Scn {
    let gd = wfd_data::GameData::from_json_dir(&root().join("data/fixtures/mini"))
        .expect("mini fixture");
    let text = std::fs::read_to_string(root().join(file)).expect("scenario file");
    let inp: CalcInput = serde_json::from_str(&text).expect("a CalcInput");
    let (r, _) = gd.resolve(&inp).expect("resolves");
    let e = Engine::new(gd.bundle());
    let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
    let cb = e.compile_build(&cs, &r.build).expect("L2");
    let ras = cb.attacks.iter().map(|a| e.resolve(&cs, &cb, *a)).collect();
    Scn { gd, cs, cb, ras }
}

fn braton() -> Scn {
    scenario("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json")
}

fn nikana() -> Scn {
    scenario("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json")
}

fn shot(attack: AttackIdx, t: f64, flags: ShotFlags) -> ShotRec {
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
        flags,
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

fn point() -> PointState {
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
        counters: [0.0; N_MECH],
        marks: ShotMarks::default(),
        pellet: 0,
    }
}

/// The weapon side of the attack's body hit at crit factor 1 with a stand-in Y = B'·(1 + A) (no CO).
fn weapon_side(ra: &ResolvedAttack) -> HitWeaponSide {
    let y = ra.base_total * (1.0 + ra.a);
    let w = ra.ratio_q.map(|q| q * y * (1.0 + ra.faction) * ra.g);
    HitWeaponSide {
        w,
        total: w.iter().sum(),
        faction: ra.faction,
        part: 1.0,
    }
}

fn outcome<'s>(
    ra: &ResolvedAttack,
    sh: &'s ShotRec,
    kind: InstanceKind,
    mc: Option<(u32, f64, [u8; N_ST])>,
) -> InstanceOutcome<'s> {
    let w = weapon_side(ra);
    let dist = crit_tiers(ra.crit.cc, ra.crit.p_vig, 0);
    let c = [0, 1, 2]
        .map(|i| wfd_engine::resolve::crit::crit_factor(dist.base + i, ra.crit.q.cdm, 1.0, 0.0));
    let (tier, procs) = match mc {
        Some((k, ck, p)) => (TierOutcome::Rolled { k, c: ck }, ProcOutcome::Rolled(p)),
        None => {
            let mut m = ProcMass::default();
            for s in StatusType::ALL {
                m.mass[s.index()] = ra.status.sc * ra.status.w[s.index()];
                m.presence[s.index()] = m.mass[s.index()].min(1.0);
            }
            (TierOutcome::Expected { dist, c }, ProcOutcome::Expected(m))
        }
    };
    InstanceOutcome {
        inst: Instance {
            kind,
            anchor: Anchor {
                a: u16::from(sh.attack.0),
                i: sh.index,
                j: 0,
            },
            attack: sh.attack,
            shot: sh,
        },
        part: HitPart {
            factor: 1.0,
            h: 1.0,
            tier_add: 0,
            weak_point: false,
            headshot: false,
            crit_disabled: false,
        },
        w,
        tier,
        procs,
        seed: ra.base_total * (1.0 + ra.a) * (1.0 + ra.faction) * ra.g,
        sc: ra.status.sc,
        class: InstanceClass {
            radial: kind == InstanceKind::Radial,
            melee: Some(ra.melee.is_some()),
            tick: false,
            ms_att: ra.ms,
        },
        v_sd: ra.status.dot_vuln,
    }
}

fn event(seq: u64) -> McEvent {
    McEvent {
        t: 0.0,
        t_us: 0,
        phase: Phase::Shot,
        sub_key: SubKey::shot(AttackIdx(0), 0, None),
        seq,
        kind: McEventKind::Shot {
            attack: AttackIdx(0),
            shot: 0,
        },
        anchor: Anchor::default(),
    }
}

fn inst(s: &Scn, json: serde_json::Value, magnitude: f64, slot: Option<u8>) -> MechInst {
    let m: Mechanic = serde_json::from_value(json).expect("a mechanic");
    let mut i = mechanics::bare_inst(
        m,
        magnitude,
        wfd_engine::stats::EffectRef {
            item: wfd_model::ItemId(0),
            effect: 0,
        },
        wfd_model::EffectKey::new("test/mechanic#e0"),
    );
    i.mech_slot = slot;
    mechanics::fill_ids(&s.cs, &mut i);
    i
}

fn cx<'a>(s: &'a Scn) -> EvalCtx<'a> {
    EvalCtx {
        stage: StageCtx::new(&s.gd.bundle().rules, CompatFlags::empty()),
        cs: &s.cs,
        coeffs: &[],
        conditions: &[],
    }
}

/// EV side of one instance: (acc, procs, tier factors k = 0, 1, 2).
fn run_ev(
    s: &Scn,
    ra: &ResolvedAttack,
    m: &MechInst,
    out: &InstanceOutcome,
    st: &PointState,
) -> (EvAcc, ProcMass, [f64; 3]) {
    let c = cx(s);
    let imp = mechanics::mechanic_impl(&m.mechanic);
    let mut acc = EvAcc::default();
    imp.ev_instance(&c, m, ra, st, out, View::Health, &mut acc);
    let mut pm = ProcMass::default();
    imp.ev_procs(&c, m, ra, st, out, &mut pm);
    let g = [0, 1, 2].map(|k| imp.ev_tier_factor(&c, m, ra, k));
    (acc, pm, g)
}

/// MC side of one instance on `st`.
fn run_mc(
    s: &Scn,
    ra: &ResolvedAttack,
    m: &MechInst,
    out: &InstanceOutcome,
    st: &mut McState,
    seq: u64,
) -> McSink {
    let c = cx(s);
    let imp = mechanics::mechanic_impl(&m.mechanic);
    let mut ord = OrdinalTable::new();
    let mut rng = McRng::new(7, 0, &mut ord);
    rng.set_anchor(out.inst.anchor).expect("anchor");
    imp.mc_before(&c, m, ra, st, out.inst.shot);
    let mut sink = McSink::new();
    imp.mc_instance(&c, m, ra, st, &event(seq), out, &mut rng, &mut sink);
    assert!(rng.check().is_ok());
    sink
}

fn procs_with(entries: &[(StatusType, u8)]) -> [u8; N_ST] {
    let mut p = [0u8; N_ST];
    for (s, n) in entries {
        p[s.index()] = *n;
    }
    p
}

#[test]
fn extra_hit_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    let m = inst(
        &s,
        serde_json::json!({ "extra_hit": { "element": "TOX", "part": "once", "status": "forced",
        "melee_factor": 2.0, "status_duration_add": 0.0, "triggers": ["pellet_hit"] } }),
        0.3,
        None,
    );
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    let out = outcome(&ra, &sh, InstanceKind::Direct, None);
    let (acc, pm, g) = run_ev(&s, &ra, &m, &out, &point());
    assert_eq!(acc.hits.len(), 1);
    let xh = acc.hits[0].w[DamageType::TOX.index()];
    assert!((xh - out.w.total * 0.3 * (1.0 + ra.faction)).abs() < 1e-9);
    assert!(acc.hits[0].crit_scaled);
    assert_eq!(acc.dots.len(), 1);
    assert!(!acc.dots[0].snap.plus_one);
    assert_eq!(pm.certain[StatusType::TOX.index()], 1);
    assert_eq!(g, [1.0; 3]);
    // MC: a rolled tier 1 scales H_w by c_1; one forced Toxin proc with seed XH and no "+1".
    let c1 = 4.4;
    let out = outcome(&ra, &sh, InstanceKind::Direct, Some((1, c1, [0; N_ST])));
    let sink = run_mc(&s, &ra, &m, &out, &mut McState::default(), 0);
    assert!((sink.hits[0].w[DamageType::TOX.index()] - xh * c1).abs() < 1e-9);
    assert_eq!(sink.procs.len(), 1);
    assert_eq!(sink.procs[0].status, StatusType::TOX);
    // No extra hit from an extra hit or a DoT-less instance kind other than weapon hits.
    let out = outcome(&ra, &sh, InstanceKind::ExtraHit, Some((0, 1.0, [0; N_ST])));
    assert!(
        run_mc(&s, &ra, &m, &out, &mut McState::default(), 0)
            .hits
            .is_empty()
    );
}

#[test]
fn proc_on_event_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    // Hunter Munitions (crit instance → Slash, exclusive group), chance 1: EV mass P(k ≥ 1) = CC 0.30; MC on k = 1.
    let hm = inst(
        &s,
        serde_json::json!({ "proc_on_event": { "on": "crit_instance", "on_status": null,
        "proc": { "status": "SLA" }, "count": 1, "chance_if": [], "exclusive_group": "forced_slash" } }),
        1.0,
        None,
    );
    let out = outcome(&ra, &sh, InstanceKind::Direct, None);
    let (acc, pm, _) = run_ev(&s, &ra, &hm, &out, &point());
    assert!((pm.mass[StatusType::SLA.index()] - 0.30).abs() < 1e-9);
    assert_eq!(acc.dots.len(), 1);
    assert!((acc.dots[0].weight - 0.30).abs() < 1e-9);
    let crit = outcome(&ra, &sh, InstanceKind::Direct, Some((1, 4.4, [0; N_ST])));
    let sink = run_mc(&s, &ra, &hm, &crit, &mut McState::default(), 0);
    assert_eq!(sink.procs.len(), 1);
    assert!((sink.procs[0].snap.unwrap().seed - crit.seed * 4.4).abs() < 1e-9);
    let plain = outcome(&ra, &sh, InstanceKind::Direct, Some((0, 1.0, [0; N_ST])));
    assert!(
        run_mc(&s, &ra, &hm, &plain, &mut McState::default(), 0)
            .procs
            .is_empty()
    );
    // Internal Bleeding (an Impact proc without a carried Slash → Slash), chance 1: MC on a carried IMP.
    let ib = inst(
        &s,
        serde_json::json!({ "proc_on_event": { "on": "proc", "on_status": "IMP", "proc": { "status": "SLA" },
        "count": 1, "chance_if": [{ "fire_rate_below": 2.5, "factor": 2.0 }], "exclusive_group": "forced_slash" } }),
        1.0,
        None,
    );
    let imp = outcome(
        &ra,
        &sh,
        InstanceKind::Direct,
        Some((0, 1.0, procs_with(&[(StatusType::IMP, 1)]))),
    );
    assert_eq!(
        run_mc(&s, &ra, &ib, &imp, &mut McState::default(), 0)
            .procs
            .len(),
        1
    );
    let both = outcome(
        &ra,
        &sh,
        InstanceKind::Direct,
        Some((
            0,
            1.0,
            procs_with(&[(StatusType::IMP, 1), (StatusType::SLA, 1)]),
        )),
    );
    assert!(
        run_mc(&s, &ra, &ib, &both, &mut McState::default(), 0)
            .procs
            .is_empty(),
        "S_r suppresses it"
    );
    let (_, pm, _) = run_ev(&s, &ra, &ib, &out, &point());
    assert!(pm.mass[StatusType::SLA.index()] > 0.0);
    // Secondary Encumber (any delivered status → a random one, per event), chance 1: the second instance of the same
    // event gets nothing.
    let enc = inst(
        &s,
        serde_json::json!({ "proc_on_event": { "on": "proc", "on_status": null,
        "proc": { "random": ["IMP", "PUN", "SLA", "HEA", "COL", "ELE", "TOX", "BLA", "COR", "MAG", "VIR", "GAS", "RAD"] },
        "count": 1, "chance_if": [], "limit": "per_event" } }),
        1.0,
        Some(0),
    );
    let mut st = McState::default();
    let one = outcome(
        &ra,
        &sh,
        InstanceKind::Direct,
        Some((0, 1.0, procs_with(&[(StatusType::COR, 1)]))),
    );
    assert_eq!(run_mc(&s, &ra, &enc, &one, &mut st, 9).procs.len(), 1);
    assert!(run_mc(&s, &ra, &enc, &one, &mut st, 9).procs.is_empty());
    assert_eq!(
        run_mc(&s, &ra, &enc, &one, &mut st, 10).procs.len(),
        1,
        "a new event"
    );
    let (_, pm, _) = run_ev(&s, &ra, &enc, &out, &point());
    let total: f64 = pm.mass.iter().sum();
    assert!(
        (total - 0.26).abs() < 1e-9,
        "π_any = 1 − Γ(0) = SC 0.26 for SC < 1: {total}"
    );
}

#[test]
fn convert_damage_does_nothing_per_instance() {
    let s = braton();
    let ra = s.ras[0];
    let m = inst(
        &s,
        serde_json::json!({ "convert_damage": { "from": "all", "to": "HEA", "fraction": 1.0 } }),
        1.0,
        None,
    );
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    let (acc, pm, g) = run_ev(
        &s,
        &ra,
        &m,
        &outcome(&ra, &sh, InstanceKind::Direct, None),
        &point(),
    );
    assert!(
        acc.hits.is_empty() && acc.dots.is_empty() && pm == ProcMass::default() && g == [1.0; 3]
    );
    let sink = run_mc(
        &s,
        &ra,
        &m,
        &outcome(&ra, &sh, InstanceKind::Direct, Some((1, 2.0, [0; N_ST]))),
        &mut McState::default(),
        0,
    );
    assert!(sink.hits.is_empty() && sink.procs.is_empty() && sink.g_mult == 1.0);
    assert!(
        mechanics::mechanic_impl(&m.mechanic)
            .mechanic_ids(&m)
            .is_empty()
    );
}

#[test]
fn repeat_hit_in_ev_and_mc() {
    let s = nikana();
    let ra = *s
        .ras
        .iter()
        .find(|r| r.melee.is_some())
        .expect("a melee attack");
    let m = inst(
        &s,
        serde_json::json!({ "repeat_hit": { "on": { "crit_tier_eq": 1 } } }),
        1.0,
        None,
    );
    let sh = shot(ra.attack, 0.0, ShotFlags::MELEE_HIT);
    let out = outcome(&ra, &sh, InstanceKind::Direct, None);
    let (acc, _, _) = run_ev(&s, &ra, &m, &out, &point());
    let p1 = out.p_tier(1);
    assert_eq!(acc.hits.len(), 1);
    assert_eq!(acc.hits[0].kind, InstanceKind::Duplicate);
    assert!((acc.hits[0].weight - p1).abs() < 1e-12);
    let k1 = outcome(&ra, &sh, InstanceKind::Direct, Some((1, 2.0, [0; N_ST])));
    let sink = run_mc(&s, &ra, &m, &k1, &mut McState::default(), 0);
    assert_eq!(sink.hits.len(), 1);
    assert_eq!(sink.hits[0].kind, InstanceKind::Duplicate);
    // No recursion: a copy triggers nothing; a ranged attack never triggers.
    let copy = outcome(&ra, &sh, InstanceKind::Duplicate, Some((1, 2.0, [0; N_ST])));
    assert!(
        run_mc(&s, &ra, &m, &copy, &mut McState::default(), 0)
            .hits
            .is_empty()
    );
    let b = braton();
    let rb = b.ras[0];
    let shb = shot(AttackIdx(0), 0.0, ShotFlags::default());
    assert!(
        run_mc(
            &b,
            &rb,
            &m,
            &outcome(&rb, &shb, InstanceKind::Direct, Some((1, 2.0, [0; N_ST]))),
            &mut McState::default(),
            0
        )
        .hits
        .is_empty()
    );
}

#[test]
fn flat_damage_on_proc_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    let m = inst(
        &s,
        serde_json::json!({ "flat_damage_on_proc": { "statuses": ["HEA", "COR"], "scaling": "none" } }),
        750.0,
        None,
    );
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    let sink = run_mc(
        &s,
        &ra,
        &m,
        &outcome(
            &ra,
            &sh,
            InstanceKind::Direct,
            Some((0, 1.0, procs_with(&[(StatusType::COR, 2)]))),
        ),
        &mut McState::default(),
        0,
    );
    assert_eq!(sink.hits.len(), 2);
    assert!((sink.hits[0].w[DamageType::COR.index()] - 750.0 * (1.0 + ra.faction)).abs() < 1e-9);
    let (acc, _, _) = run_ev(
        &s,
        &ra,
        &m,
        &outcome(&ra, &sh, InstanceKind::Direct, None),
        &point(),
    );
    assert_eq!(acc.hits.len(), 1, "the Braton applies COR, not HEA");
    assert!(
        (acc.hits[0].weight - ra.status.sc * ra.status.w[StatusType::COR.index()]).abs() < 1e-12
    );
}

#[test]
fn proc_after_ticks_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    let m = inst(
        &s,
        serde_json::json!({ "proc_after_ticks": { "combined": ["COR"], "stacks_at_least": 10,
        "adds": "component" } }),
        1.0,
        None,
    );
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    let mut st = McState::default();
    st.external[StatusType::COR.index()] = 10;
    let out = outcome(
        &ra,
        &sh,
        InstanceKind::Direct,
        Some((0, 1.0, procs_with(&[(StatusType::COR, 1)]))),
    );
    let sink = run_mc(&s, &ra, &m, &out, &mut st, 0);
    assert_eq!(sink.procs.len(), 1);
    assert!(matches!(
        sink.procs[0].status,
        StatusType::ELE | StatusType::TOX
    ));
    assert!((sink.procs[0].snap.unwrap().seed - out.seed * (1.0 + ra.faction)).abs() < 1e-9);
    // Below 10 stacks nothing.
    assert!(
        run_mc(&s, &ra, &m, &out, &mut McState::default(), 0)
            .procs
            .is_empty()
    );
    // EV with 10 certain Corrosive stacks: each component p·A_COR/2.
    let mut p = point();
    p.certain[StatusType::COR.index()] = 10;
    let ev = outcome(&ra, &sh, InstanceKind::Direct, None);
    let (_, pm, _) = run_ev(&s, &ra, &m, &ev, &p);
    let a = ra.status.sc * ra.status.w[StatusType::COR.index()];
    assert!((pm.mass[StatusType::ELE.index()] - a / 2.0).abs() < 1e-12);
}

#[test]
fn counter_bonus_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    // A hit counter with a reset after 2 big crits (Secondary Enervate's form): units are shots.
    let m = inst(
        &s,
        serde_json::json!({ "counter_bonus": { "stat": "cc_abs", "per_event": "hit", "max": 0,
        "unbounded": true, "reset_on": { "crit_tier_at_least": 2 }, "reset_after": 2, "applies_to": null,
        "hit_unit": "shot", "max_rank": null, "reset_after_rank": null } }),
        0.1,
        Some(3),
    );
    let mut st = McState::default();
    let mut tiers = [0u32, 2, 0, 2, 0].into_iter();
    let mut seen = Vec::new();
    for i in 0..5u32 {
        let mut sh = shot(AttackIdx(0), f64::from(i), ShotFlags::default());
        sh.index = i;
        let k = tiers.next().unwrap();
        let out = outcome(&ra, &sh, InstanceKind::Direct, Some((k, 1.0, [0; N_ST])));
        let c = cx(&s);
        mechanics::mechanic_impl(&m.mechanic).mc_before(&c, &m, &ra, &mut st, &sh);
        seen.push(st.counters[3]);
        let _ = run_mc(&s, &ra, &m, &out, &mut st, u64::from(i));
    }
    // h before each unit: 0, 1, 2, then the second big crit (shot 3) resets after it: shot 4 reads 0.
    assert_eq!(seen, [0.0, 1.0, 2.0, 3.0, 0.0]);
    let (acc, pm, g) = run_ev(
        &s,
        &ra,
        &m,
        &outcome(
            &ra,
            &shot(AttackIdx(0), 0.0, ShotFlags::default()),
            InstanceKind::Direct,
            None,
        ),
        &point(),
    );
    assert!(acc.hits.is_empty() && pm == ProcMass::default() && g == [1.0; 3]);
    let (cc, len) = mechanics::counter_bonus::enervate_mean(2.0, 0.10, 6);
    assert!((cc - 2.25).abs() < 1e-12 && (len - 6.0).abs() < 1e-12);
}

#[test]
fn random_multiplier_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    let m = inst(
        &s,
        serde_json::json!({ "random_multiplier": { "factor": 21.0, "on": { "crit_tier_eq": 0 } } }),
        0.5,
        None,
    );
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    let (_, _, g) = run_ev(
        &s,
        &ra,
        &m,
        &outcome(&ra, &sh, InstanceKind::Direct, None),
        &point(),
    );
    assert_eq!(g, [11.0, 1.0, 1.0]);
    let always = MechInst {
        magnitude: 1.0,
        ..m.clone()
    };
    let sink = run_mc(
        &s,
        &ra,
        &always,
        &outcome(&ra, &sh, InstanceKind::Direct, Some((0, 1.0, [0; N_ST]))),
        &mut McState::default(),
        0,
    );
    assert_eq!(sink.g_mult, 21.0);
    let sink = run_mc(
        &s,
        &ra,
        &always,
        &outcome(&ra, &sh, InstanceKind::Direct, Some((1, 4.4, [0; N_ST]))),
        &mut McState::default(),
        0,
    );
    assert_eq!(sink.g_mult, 1.0);
}

#[test]
fn spawn_attack_in_ev_and_mc() {
    let s = braton();
    let ra = s.ras[0];
    // Nightwatch Napalm's form: 150 Heat per tick, 6 ticks over 6 s, a 68 % Heat chance, 3 s Heat procs.
    let m = inst(
        &s,
        serde_json::json!({ "spawn_attack": { "template": { "base": { "HEA": 150.0 }, "sc": 0.68,
        "proc_duration": 3.0, "lingering": { "effect_duration": 6.0, "tick_rate": 1.0 } }, "fraction": 1.0,
        "on": "hit" } }),
        1.0,
        None,
    );
    let sh = shot(AttackIdx(0), 0.0, ShotFlags::default());
    let sink = run_mc(
        &s,
        &ra,
        &m,
        &outcome(&ra, &sh, InstanceKind::Direct, Some((0, 1.0, [0; N_ST]))),
        &mut McState::default(),
        0,
    );
    // R-T14-1 (carrier added by T16): tick 0 lands with the parent; ticks 1 … 5 are `Spawned` events at t + m/FR
    // (06 E-6.25), each of which emits that tick's hit without a new spawn draw.
    assert_eq!(sink.hits.len(), 1);
    let later: Vec<(f64, u16)> = sink
        .events
        .iter()
        .map(|e| match e.kind {
            McEventKind::Spawned { mech, tick } => {
                assert_eq!(mech, m.index);
                (e.t, tick)
            }
            k => panic!("unexpected event {k:?}"),
        })
        .collect();
    assert_eq!(
        later,
        [(1.0, 1), (2.0, 2), (3.0, 3), (4.0, 4), (5.0, 5)].to_vec()
    );
    let mut hits = sink.hits.to_vec();
    let mut procs = sink.procs.to_vec();
    for e in &sink.events {
        let c = cx(&s);
        let imp = mechanics::mechanic_impl(&m.mechanic);
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(7, 0, &mut ord);
        let out = outcome(&ra, &sh, InstanceKind::Direct, Some((0, 1.0, [0; N_ST])));
        rng.set_anchor(out.inst.anchor).expect("anchor");
        let mut tick = McSink::new();
        imp.mc_instance(
            &c,
            &m,
            &ra,
            &mut McState::default(),
            e,
            &out,
            &mut rng,
            &mut tick,
        );
        assert_eq!(tick.hits.len(), 1, "one hit per later tick");
        assert!(tick.events.is_empty(), "no new spawn on a tick");
        hits.extend(tick.hits.iter().cloned());
        procs.extend(tick.procs.iter().cloned());
    }
    assert_eq!(hits.len(), 6);
    assert!(
        hits.iter()
            .all(|h| (h.w[DamageType::HEA.index()] - 150.0).abs() < 1e-12)
    );
    assert!(procs.iter().all(|p| p.status == StatusType::HEA));
    let (acc, pm, _) = run_ev(
        &s,
        &ra,
        &m,
        &outcome(&ra, &sh, InstanceKind::Direct, None),
        &point(),
    );
    assert!((acc.hits[0].weight - 6.0).abs() < 1e-12);
    assert!((pm.mass[StatusType::HEA.index()] - 6.0 * 0.68).abs() < 1e-12);
}

#[test]
fn stack_present_statuses_in_ev_and_mc() {
    let s = nikana();
    let ra = *s
        .ras
        .iter()
        .find(|r| r.melee.is_some())
        .expect("a melee attack");
    let m = inst(
        &s,
        serde_json::json!({ "stack_present_statuses": { "statuses": ["KND", "LIF"], "ragdoll": true } }),
        6.0,
        None,
    );
    let sh = shot(ra.attack, 0.0, ShotFlags::MELEE_HIT);
    let mut st = McState::default();
    st.stacks[StatusType::VIR.index()].push(StackEntry {
        t_apply_us: 0,
        t_expire_us: 6_000_000,
        source: AttackIdx(0),
        seq: 0,
        dot: None,
    });
    let knd = outcome(
        &ra,
        &sh,
        InstanceKind::Direct,
        Some((0, 1.0, procs_with(&[(StatusType::KND, 1)]))),
    );
    let sink = run_mc(&s, &ra, &m, &knd, &mut st, 0);
    assert_eq!(sink.procs.len(), 1);
    assert_eq!(
        (sink.procs[0].status, sink.procs[0].stacks),
        (StatusType::VIR, 6)
    );
    // A LIF proc on a Lifted target ragdolls: it triggers too.
    st.single[2] = Some(SingleState {
        t_apply_us: 0,
        until_us: 5_000_000,
        seq: 1,
    });
    let lif = outcome(
        &ra,
        &sh,
        InstanceKind::Direct,
        Some((0, 1.0, procs_with(&[(StatusType::LIF, 1)]))),
    );
    assert!(!run_mc(&s, &ra, &m, &lif, &mut st, 0).procs.is_empty());
    // No status on the target: nothing.
    assert!(
        run_mc(&s, &ra, &m, &knd, &mut McState::default(), 0)
            .procs
            .is_empty()
    );
    // EV: P(trigger) × N × P(s present).
    let mut ev = outcome(&ra, &sh, InstanceKind::Direct, None);
    if let ProcOutcome::Expected(mut pm) = ev.procs {
        pm.presence[StatusType::KND.index()] = 0.5;
        ev.procs = ProcOutcome::Expected(pm);
    }
    let mut p = point();
    p.certain[StatusType::VIR.index()] = 1;
    let (_, pm, _) = run_ev(&s, &ra, &m, &ev, &p);
    assert!((pm.mass[StatusType::VIR.index()] - 6.0 * 0.5).abs() < 1e-12);
}

#[test]
fn derived_mc_ids_are_registered_at_l0() {
    // T06 request 6: compile/sources.rs step 6 registers every mechanic's id strings (08 E-8.16, E-8.17).
    let s = scenario(
        "crates/wfd-engine/tests/spec_vectors/scenarios/braton_prime_lancer_l100_sp_xata.json",
    );
    let insts = mechanics::instances(s.gd.bundle(), &s.cs, &s.cb.mechanics[0], &s.ras[0]);
    let xata = insts
        .iter()
        .find(|i| matches!(i.mechanic, Mechanic::ExtraHit(_)))
        .expect("the scenario's Xata's Whisper");
    let names: SmallVec<[Box<str>; 2]> =
        mechanics::mechanic_impl(&xata.mechanic).mechanic_ids(xata);
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("xh/") && n.ends_with("/sc_count"))
    );
    for (n, id) in names.iter().zip(&xata.ids) {
        assert_eq!(
            s.cs.mech_ids.get(n),
            Some(*id),
            "{n} is registered with its hash"
        );
    }
    let _ = N_DT;
}
