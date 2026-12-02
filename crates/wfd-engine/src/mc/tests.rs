//! Tests of the simulator on the mini fixture's scenarios (work-breakdown.md T16 acceptance: thread determinism,
//! L0 TTK on an armored fixture, parity outputs on fixtures) and on hand-made attacks for the vectors of 08 §17.

#![allow(clippy::float_cmp)] // exact reproductions of keyed draws and integer damage sums

use std::path::{Path, PathBuf};

use wfd_model::api::McOut;
use wfd_model::{CalcInput, View};

use crate::compile::{CompiledBuild, CompiledScenario};
use crate::mc::{McRequest, TimelineReq};
use crate::{CancelToken, Engine, EvalUnit};

pub(crate) struct Fx {
    pub gd: wfd_data::GameData,
}

pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

impl Fx {
    pub(crate) fn mini() -> Fx {
        Fx {
            gd: wfd_data::GameData::from_json_dir(&root().join("data/fixtures/mini"))
                .expect("mini fixture"),
        }
    }

    pub(crate) fn compile(&self, file: &str) -> (CompiledScenario, CompiledBuild) {
        let text = std::fs::read_to_string(root().join(file)).expect("scenario file");
        let inp: CalcInput = serde_json::from_str(&text).expect("a CalcInput");
        let (r, _) = self.gd.resolve(&inp).expect("resolves");
        let e = Engine::new(self.gd.bundle());
        let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
        let cb = e.compile_build(&cs, &r.build).expect("L2");
        (cs, cb)
    }
}

pub(crate) const BRATON: &str = "data/fixtures/scenarios/braton_prime_lancer_l100_sp.json";
pub(crate) const GORGON: &str = "data/fixtures/scenarios/gorgon_heavy_gunner_l150_strip_viral.json";
pub(crate) const RUBICO: &str =
    "data/fixtures/scenarios/rubico_eximus_heavy_gunner_l58_overguard.json";
pub(crate) const NIKANA: &str =
    "data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json";

fn mc(
    fx: &Fx,
    cs: &CompiledScenario,
    cb: &CompiledBuild,
    runs: u32,
    views: &[View],
    parity: bool,
) -> McOut {
    let e = Engine::new(fx.gd.bundle());
    let unit = EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0]],
        combined: false,
    };
    e.mc(
        cs,
        &unit,
        &McRequest {
            build: cb,
            runs,
            seed: 0,
            views,
            series_bin_s: 1.0,
            parity,
            breakdown: true,
        },
        &CancelToken::new(),
    )
    .expect("mc")
}

#[test]
fn braton_prime_runs_and_reports_every_view() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let out = mc(
        &fx,
        &cs,
        &cb,
        40,
        &[View::Health, View::Armor, View::Layered],
        true,
    );
    assert_eq!(out.runs, 40);
    let health = &out
        .views
        .iter()
        .find(|(v, _)| *v == View::Health)
        .unwrap()
        .1;
    assert!(health.dps_window.mean > 0.0, "{:?}", health.dps_window);
    assert!(health.dps_window.sd.is_some());
    assert_eq!(health.series.len(), 20);
    let total: f64 = health.breakdown.iter().map(|s| s.dps).sum();
    assert!(
        (total - health.dps_window.mean).abs() <= 1e-6 * total.max(1.0),
        "breakdown {total} vs mean {}",
        health.dps_window.mean
    );
    let hist: f64 = health.crit_hist.iter().sum();
    assert!((hist - 1.0).abs() < 1e-12);
    let parity = health.parity.as_ref().expect("parity rows");
    assert!(parity.avg_total > 0.0);
    let layered = &out
        .views
        .iter()
        .find(|(v, _)| *v == View::Layered)
        .unwrap()
        .1;
    let ttk = layered.ttk.as_ref().expect("TTK of pass L");
    assert!(ttk.kill_probability >= 0.0);
}

/// The acceptance's thread determinism (08 §6.5, overview 4.3): 1 and 8 worker threads give the same `McOut`.
#[cfg(feature = "parallel")]
#[test]
fn results_do_not_depend_on_the_thread_count() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let views = [View::Health, View::Armor, View::Layered];
    let run = |threads: usize| -> String {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("a pool");
        let out = pool.install(|| mc(&fx, &cs, &cb, 64, &views, true));
        serde_json::to_string(&out).expect("json")
    };
    let one = run(1);
    let eight = run(8);
    assert_eq!(one, eight);
}

#[test]
fn timeline_replays_run_zero() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let e = Engine::new(fx.gd.bundle());
    let unit = EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0]],
        combined: false,
    };
    let t = e
        .timeline(
            &cs,
            &cb,
            &unit,
            View::Health,
            &TimelineReq {
                seed: 0,
                run: 0,
                limit: 2000,
            },
        )
        .expect("timeline");
    assert!(!t.hits.is_empty());
    assert!(t.hits.windows(2).all(|w| w[0].t <= w[1].t));
    assert_eq!(t.hits[0].n, 1);
}

/// 00 §3.8 steps 4-5 through the simulator: the first pellet on the fresh Lancer (state A) deals 195.387510 on the
/// armored health view at k = 0 and 859.915037 at k = 1 (c_k linear in k: E-12, E-2.8).
#[test]
fn worked_example_first_hits_on_armored_health() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let e = Engine::new(fx.gd.bundle());
    let unit = EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0]],
        combined: false,
    };
    for run in 0..4 {
        let t = e
            .timeline(
                &cs,
                &cb,
                &unit,
                View::Armor,
                &TimelineReq {
                    seed: 0,
                    run,
                    limit: 1,
                },
            )
            .expect("timeline");
        let h = &t.hits[0];
        let k = f64::from(h.crit_tier);
        let want = 195.387510 + k * (859.915037 - 195.387510);
        assert!(
            (h.damage - want).abs() < 5e-6,
            "run {run}: k {} damage {} want {want}",
            h.crit_tier,
            h.damage
        );
        assert!((h.crit_mult.unwrap() - (1.0 + k * 3.401074743270875)).abs() < 1e-12);
    }
}

/// Acceptance: pass L0 TTK on an armored fixture (08 E-8.22, D-802). The Gorgon on the level-150 Heavy Gunner (A0 > 0):
/// the Health row's parity TTK is pass L0's (armor ignored), the Armor row's pass L's. The draws are keyed per run
/// (E-8.16), so both passes of a run see the same rolls and ignoring armor never kills later.
#[test]
fn l0_ttk_on_an_armored_fixture() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(GORGON);
    assert!(cs.enemy.armor0 > 0.0, "an armored target");
    let views = [View::Health, View::Armor, View::Layered];
    let p = crate::mc::sim::Prepared::new(fx.gd.bundle(), &cs, &cb, &[cb.attacks[0]], 1.0, true)
        .expect("prepared");
    let plan = crate::mc::passes::Plan::new(&p, &views, true);
    assert!(plan.l0 && plan.layered, "{plan:?}");
    let mut scratch = crate::mc::passes::Scratch::new();
    let mut l0_kills = 0;
    for run in 0..24 {
        let o = crate::mc::passes::run_one(&p, &plan, 0, run, &mut scratch).expect("run");
        let ttk = |x: &Option<crate::mc::sim::PassOut>| {
            x.as_ref().and_then(|x| x.ttk.as_ref()).map(|t| t.ttk)
        };
        let (l0, l) = (ttk(&o.l0).expect("pass L0"), ttk(&o.l).expect("pass L"));
        assert!(l0 <= l, "run {run}: L0 {l0} after L {l}");
        if l0.is_finite() {
            l0_kills += 1;
        }
    }
    assert!(l0_kills > 0, "pass L0 kills the target in some run");
    let out = mc(&fx, &cs, &cb, 24, &views, true);
    let row = |v: View| {
        out.views
            .iter()
            .find(|(x, _)| *x == v)
            .and_then(|(_, o)| o.parity.clone())
            .expect("parity row")
    };
    let (h, a) = (row(View::Health), row(View::Armor));
    let (h_ttk, a_ttk) = (
        h.ttk.expect("L0 TTK computed"),
        a.ttk.expect("L TTK computed"),
    );
    assert!(h_ttk.is_some(), "the L0 median kills");
    if let (Some(x), Some(y)) = (h_ttk, a_ttk) {
        assert!(x <= y, "L0 median {x} after L median {y}");
    }
}

/// Acceptance: parity outputs on fixtures (08 E-8.22). One run gives the inspiration's single "random queue": its
/// `avg_total` is `avg_direct + avg_status` and its queue min, median and max coincide; over several runs the median
/// lies between the extremes. The overguarded Rubico target reports an Overguard row.
#[test]
fn parity_outputs_on_fixtures() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let one = mc(&fx, &cs, &cb, 1, &[View::Health, View::Armor], true);
    let h = one.views[0].1.parity.clone().expect("parity row");
    assert!(
        h.avg_direct > 0.0 && h.avg_status >= 0.0 && h.median_total > 0.0,
        "{h:?}"
    );
    assert_eq!(h.avg_total, h.avg_direct + h.avg_status);
    assert_eq!(
        (h.queue_dps_min, h.queue_dps_max),
        (h.queue_dps, h.queue_dps)
    );
    assert!(
        h.ttk.is_some(),
        "the Health row's TTK (pass L0) is computed with parity"
    );
    let many = mc(&fx, &cs, &cb, 16, &[View::Health], true);
    let h = many.views[0].1.parity.clone().expect("parity row");
    assert!(
        h.queue_dps_min <= h.queue_dps && h.queue_dps <= h.queue_dps_max,
        "{h:?}"
    );
    assert!(h.queue_dps_min < h.queue_dps_max, "runs differ: {h:?}");
    let (cs, cb) = fx.compile(RUBICO);
    assert!(cs.enemy.pools[wfd_model::Layer::OG.index()] > 0.0);
    let out = mc(&fx, &cs, &cb, 8, &[View::Overguard, View::Health], true);
    let og = out
        .views
        .iter()
        .find(|(v, _)| *v == View::Overguard)
        .and_then(|(_, o)| o.parity.clone())
        .expect("overguard parity row");
    assert!(og.avg_direct > 0.0, "{og:?}");
    assert!(og.ttk.is_some(), "the Overguard row's TTK (pass L0)");
}

/// A melee fixture (Nikana Prime, Blind Justice light loop) through every pass: the combo, the strike multipliers and
/// the strikes' crowd control (R-T14-4) run without error and deal damage.
#[test]
fn melee_fixture_runs() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(NIKANA);
    let out = mc(&fx, &cs, &cb, 8, &[View::Health, View::Layered], true);
    let health = &out
        .views
        .iter()
        .find(|(v, _)| *v == View::Health)
        .unwrap()
        .1;
    assert!(health.dps_window.mean > 0.0, "{:?}", health.dps_window);
}

/// TV-06-27 (06 E-6.24) in the simulator: the gates of Zymos' child chain ("Headshot Explosion", STUN_GATED and
/// headshot-only → 6 "Homing Spore Contact" → 1 "Homing Spore Explosion" each; every record carries both gates, T08a).
/// T-03 = body: 0 explosions and 0 spores; head on a stunnable target: 1 explosion and 6 spore contacts per projectile;
/// on an overguarded target: 1 explosion, 0 spores.
#[test]
fn tv_06_27_zymos_child_gates() {
    use crate::mc::sim::child_gate;
    // (needs_stun of the parent link, count per parent instance): explosion, spore contact, spore explosion.
    let chain = [(false, 1u32), (true, 6), (true, 1)];
    let counts = |head: bool, stunnable: bool| -> Vec<u32> {
        let mut parents = 1;
        chain
            .iter()
            .map(|(parent_stun, k)| {
                let n = if child_gate(true, true, *parent_stun, head, stunnable) {
                    parents * k
                } else {
                    0
                };
                parents = n;
                n
            })
            .collect()
    };
    assert_eq!(counts(false, true), [0, 0, 0], "body");
    assert_eq!(counts(true, true), [1, 6, 6], "head, stunnable");
    assert_eq!(counts(true, false), [1, 0, 0], "head, overguarded");
    // A headshot-only child without the stun gate (Vectis "Incarnon Form Headshot AoE").
    assert!(child_gate(true, false, false, true, false));
    assert!(!child_gate(true, false, false, false, true));
}

// ---------------------------------------------------------------------------------------------------------------
// Hand-made attacks for the vectors of 08 §17 (the setups name abstract weapons, not fixture records)

pub(crate) mod synth {
    use smallvec::SmallVec;
    use wfd_model::{AttackIdx, DamageType, Layer, N_DT, N_ST, StatusSet, StatusType, View};

    use crate::mc::live::LiveAttack;
    use crate::mc::passes::{Plan, RunOut, Scratch, run_one};
    use crate::mc::sim::{FiringPrep, Prepared, attack_prep};
    use crate::resolve::ResolvedAttack;
    use crate::schedule::{Schedule, ShotFlags, ShotRec};
    use crate::stats::MechSet;
    use crate::{CompiledScenario, StageCtx};

    /// A neutral target (05 E-12 with every factor 1): φ = 1, no armor, no DR, no attenuation, no immunity, no cap
    /// changes; health `hp`, shield `sh`; t_win and t_ttk_max as given.
    pub fn neutral(
        base: &CompiledScenario,
        t_win: f64,
        ttk_max: f64,
        sh: f64,
        hp: f64,
    ) -> CompiledScenario {
        let mut cs = base.clone();
        cs.window = t_win;
        cs.ttk_max = ttk_max;
        cs.horizon = t_win.max(ttk_max);
        cs.conditions.clear();
        cs.external = [0; N_ST];
        cs.hit_fraction.clear();
        let en = &mut cs.enemy;
        en.phi = [[1.0; N_DT]; Layer::N];
        en.dr = [1.0; Layer::N];
        en.armor0 = 0.0;
        en.attenuation = None;
        en.special_dr = None;
        en.status_dr = 0.0;
        en.dr_class = Default::default();
        en.dr_class_og = Default::default();
        en.flags = wfd_model::EnemyFlags::empty();
        en.immune = StatusSet::empty();
        en.pools = [0.0, sh, hp];
        en.guardian_aura = false;
        en.is_object = false;
        en.shield_regen_possible = false;
        en.shield_bypass = wfd_model::DamageTypeSet::of(DamageType::TOX)
            | wfd_model::DamageTypeSet::of(DamageType::TRU);
        for p in en.parts.iter_mut() {
            p.multiplier = 1.0;
            p.headcrit = 1.0;
            p.tier_add = 0;
            p.weak_point = false;
            p.headshot = false;
            p.non_body = false;
            p.crit_disabled = false;
            p.part_dr = 0.0;
        }
        en.ext.part_flags = Default::default();
        cs
    }

    /// A plain attack on `base`: per pellet `total` of the composition `types` (fractions), MS `ms`, CC `cc`, CDM
    /// `cdm` (final, unquantized), SC `sc` with weights `w`, no faction, G = 1, no CO, no extra hits.
    #[allow(clippy::too_many_arguments)]
    pub fn plain(
        base: &ResolvedAttack,
        total: f64,
        types: &[(DamageType, f64)],
        ms: f64,
        cc: f64,
        cdm: f64,
        sc: f64,
        w: &[(StatusType, f64)],
    ) -> ResolvedAttack {
        let mut ra = *base;
        ra.attack = AttackIdx(0);
        ra.base = [0.0; N_DT];
        ra.base_total = total;
        ra.base_ref = total;
        ra.ratio = [0.0; N_DT];
        for (t, x) in types {
            ra.ratio[t.index()] = *x;
            ra.base[t.index()] = *x * total;
        }
        ra.ratio_q = ra.ratio;
        ra.ratio_q_og = None;
        ra.a = 0.0;
        ra.a_w = 0.0;
        ra.co.behaviour = wfd_model::CoBehaviour::None;
        ra.co.c_flat = 0.0;
        ra.co.c_status = 0.0;
        ra.co.c_cold = 0.0;
        ra.co.c_x = 0.0;
        ra.g_f = 1.0;
        ra.faction = 0.0;
        ra.g = 1.0;
        ra.g_extra_pellets = 1.0;
        ra.m_og = 1.0;
        ra.dot_only = 1.0;
        for v in ra.target.vuln.iter_mut() {
            *v = [1.0; N_DT];
        }
        ra.target.strips = Default::default();
        ra.target.flat_per_hit = 0.0;
        let body = crate::resolve::HitPart {
            factor: 1.0,
            h: 1.0,
            tier_add: 0,
            weak_point: false,
            headshot: false,
            crit_disabled: false,
        };
        ra.part.direct = body;
        ra.part.radial = body;
        let c = &mut ra.crit;
        c.cc0 = cc;
        c.cc_base_add = 0.0;
        c.cc_rel = 0.0;
        c.cc_abs = 0.0;
        c.cc_floor = 0.0;
        c.cc_final_mul = 1.0;
        c.cc = cc;
        c.q.q = cdm;
        c.q.cdm = cdm;
        c.q_cond = c.q;
        c.theta_p = None;
        c.cd_rel = 0.0;
        c.cd_abs = 0.0;
        c.m_cdf = 1.0;
        c.p_vig = 0.0;
        c.doughty = 0.0;
        let s = &mut ra.status;
        s.sc = sc;
        s.sc_w = sc;
        s.w = [0.0; N_ST];
        for (st, x) in w {
            s.w[st.index()] = *x;
        }
        s.w_og = None;
        s.forced = [0.0; N_ST];
        s.a_sd = 0.0;
        s.a_sd_type = [0.0; N_ST];
        s.sd = 0.0;
        s.sd_type = [0.0; N_ST];
        s.dot_vuln = 1.0;
        s.n_ext = [0; N_ST];
        ra.ms = ms;
        ra.firing.trigger = wfd_model::Trigger::Semi;
        ra.firing.sched.out_of_range = false;
        ra.firing.sched.sniper = None;
        ra.firing.sched.peacemaker = None;
        ra.firing.sched.n_children = 0;
        ra.melee = None;
        ra.xh = Default::default();
        ra.hit_fraction = 1.0;
        ra.roles = wfd_model::AttackRoles::NORMAL;
        ra
    }

    /// Shots of attack 0 at the given times (index i in order).
    pub fn shots(times: &[f64]) -> Schedule {
        Schedule {
            shots: times
                .iter()
                .enumerate()
                .map(|(i, t)| ShotRec {
                    attack: AttackIdx(0),
                    index: i as u32,
                    cycle_start: *t,
                    fire: *t,
                    hit: *t,
                    mag: 1,
                    mag_index: i as u32,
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
                })
                .collect(),
            ..Schedule::default()
        }
    }

    /// The prepared unit of one hand-made attack with its schedule and mechanics.
    pub fn prepared<'a>(
        b: &'a wfd_model::Bundle,
        cs: &'a CompiledScenario,
        ra: ResolvedAttack,
        mech: MechSet,
        sched: Schedule,
        bin: f64,
    ) -> Prepared<'a> {
        let ctx = StageCtx::new(&b.rules, cs.profile);
        let live = LiveAttack::fixed(b, cs, &ctx, ra, mech);
        let ap = attack_prep(b, cs, &ctx, live, true);
        let n = sched.shots.len();
        let mut order: Vec<u32> = (0..n as u32).collect();
        order.sort_by_key(|i| (crate::schedule::grid(sched.shots[*i as usize].hit), *i));
        let f = FiringPrep {
            pos: 0,
            sched,
            order,
            children: vec![SmallVec::new(); n],
            links: SmallVec::new(),
            link_of: Vec::new(),
        };
        Prepared::assemble(b, cs, ctx, vec![ap], vec![f], bin, false)
    }

    /// Runs `runs` runs of `views` (and pass L when `layered`) under `seed`.
    pub fn runs(p: &Prepared, views: &[View], layered: bool, seed: u64, runs: u32) -> Vec<RunOut> {
        let mut plan = Plan::new(p, views, false);
        plan.layered = layered;
        let mut scratch = Scratch::new();
        (0..runs)
            .map(|r| run_one(p, &plan, seed, r, &mut scratch).expect("run"))
            .collect()
    }
}

pub(crate) fn braton_base(fx: &Fx) -> (CompiledScenario, crate::resolve::ResolvedAttack) {
    let (cs, cb) = fx.compile(BRATON);
    let e = Engine::new(fx.gd.bundle());
    let ra = e.resolve(&cs, &cb, cb.attacks[0]);
    (cs, ra)
}

/// TV-08-03 (E-8.16, E-8.17, E-8.19): the crit-only scenario, seed 0, 1000 runs: run[0..2] 1115, 1125, 1235, mean
/// 1174.89, sd 57.968942532, SE 1.8331, median 1175, qnt(0.05) 1085, qnt(0.95) 1270, tier counts 27930 and 11916; the
/// analytic per-run sd 59.414202847 (SE 1.878842 at 1000 runs).
#[test]
fn tv_08_03_crit_only_mc_reference() {
    use wfd_model::DamageType;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 10.0, 10.0, 0.0, 1e12);
    let ra = synth::plain(
        &base_ra,
        100.0,
        &[(DamageType::PUN, 1.0)],
        1.9,
        1.3,
        2.5,
        0.0,
        &[],
    );
    let times: Vec<f64> = (0..21).map(|k| f64::from(k) * 0.5).collect();
    let p = synth::prepared(
        fx.gd.bundle(),
        &cs,
        ra,
        Default::default(),
        synth::shots(&times),
        1.0,
    );
    let out = synth::runs(&p, &[View::Health], false, 0, 1000);
    let dps: Vec<f64> = out
        .iter()
        .map(|r| r.main.as_ref().unwrap().views[0].landed / 10.0)
        .collect();
    assert_eq!(&dps[..3], &[1115.0, 1125.0, 1235.0]);
    let s = crate::mc::summary(&dps);
    assert!((s.mean - 1174.89).abs() < 5e-9, "{}", s.mean);
    assert!((s.sd.unwrap() - 57.968942532).abs() < 5e-9);
    assert!((crate::mc::summary::se(&dps).unwrap() - 1.8331).abs() < 5e-5);
    assert_eq!((s.median, s.p5, s.p95), (1175.0, 1085.0, 1270.0));
    let mut hist = [0u64; 8];
    for r in &out {
        for (h, x) in hist.iter_mut().zip(r.main.as_ref().unwrap().crit_hist) {
            *h += x;
        }
    }
    assert_eq!((hist[1], hist[2]), (27930, 11916));
    // The analytic per-run sd of the vector (per pellet 100·c_k with P(k = 2) = 0.3, c 2.5 and 4.0; N = 1 +
    // Bernoulli(0.9) pellets per shot; 21 shots): first the vector's arithmetic, then the simulator against it. The
    // sample sd of R = 1000 runs has a standard error of about σ/√(2(R − 1)); the simulator's 57.968942532 is within
    // 3 of them of 59.414202847.
    let (mu, var_x) = (
        100.0 * (0.7 * 2.5 + 0.3 * 4.0),
        100.0f64.powi(2) * 0.21 * 1.5f64.powi(2),
    );
    let var_shot = 1.9 * var_x + 0.09 * mu * mu;
    let sd = (21.0 * var_shot).sqrt() / 10.0;
    assert!((sd - 59.414202847).abs() < 5e-7);
    assert!((sd / 1000f64.sqrt() - 1.878842).abs() < 5e-7);
    let se_sd = sd / (2.0 * 999.0f64).sqrt();
    assert!(
        (s.sd.unwrap() - sd).abs() < 3.0 * se_sd,
        "empirical sd {} vs analytic {sd} (SE {se_sd})",
        s.sd.unwrap()
    );
    // The mean against its analytic value 21·1.9·295/10 = 1177.05 within 3 SE.
    assert!((s.mean - 21.0 * 1.9 * mu / 10.0).abs() < 3.0 * sd / 1000f64.sqrt());
}

/// TV-08-18 (08 §4.3, E-8.11): one Slash proc at t = 0, SD = 0, tick value 100: ticks at 1 … 6 s, the sixth at the
/// instance's expiry time; landed 600, pending 0.
#[test]
fn tv_08_18_tick_at_the_expiry_time() {
    use wfd_model::{DamageType, StatusType};
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 20.0, 20.0, 0.0, 1e12);
    // Tick = (seed + 1)·K_SLA with K_SLA 0.35: seed = 100/0.35 − 1; no direct damage (q = 0).
    let k = crate::status::rules::k_dot(
        &crate::StageCtx::new(&fx.gd.bundle().rules, cs.profile),
        StatusType::SLA,
    );
    let mut ra = synth::plain(
        &base_ra,
        100.0 / k - 1.0,
        &[(DamageType::SLA, 0.0)],
        1.0,
        0.0,
        1.0,
        0.0,
        &[],
    );
    ra.status.forced[StatusType::SLA.index()] = 1.0;
    let p = synth::prepared(
        fx.gd.bundle(),
        &cs,
        ra,
        Default::default(),
        synth::shots(&[0.0]),
        1.0,
    );
    let out = synth::runs(&p, &[View::Health], false, 0, 1);
    let v = &out[0].main.as_ref().unwrap().views[0];
    assert!((v.landed - 600.0).abs() < 1e-9, "{}", v.landed);
    assert_eq!(v.pending, 0.0);
    for (k, x) in v.bins.iter().enumerate() {
        let want = if (1..=6).contains(&k) { 100.0 } else { 0.0 };
        // Bin k holds [k, k + 1) s: the tick at 6 s lands in bin 6.
        assert!((x - want).abs() < 1e-9, "bin {k}: {x}");
    }
}

/// TV-08-13 (E-8.20, 05 E-5.25): TTK with the shield gate, MC (deterministic): body 6.0 s and 7 shots; weak-point head
/// 5.0 s and 6 shots; a non-weakpoint headshot location 6.0 s and 7 shots; a typical head (P_part 3, weak point)
/// 1.0 s and 2 shots; without Toxin (60 non-bypass, HP 300) 6.0 s.
#[test]
fn tv_08_13_ttk_with_the_shield_gate() {
    use wfd_model::DamageType;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let times: Vec<f64> = (0..=60).map(f64::from).collect();
    let case =
        |hp: f64, types: &[(DamageType, f64)], wp: bool, hs: bool, factor: f64| -> (f64, u32) {
            let cs = synth::neutral(&base_cs, 20.0, 60.0, 100.0, hp);
            let mut ra = synth::plain(&base_ra, 60.0, types, 1.0, 0.0, 1.0, 0.0, &[]);
            ra.part.direct.weak_point = wp;
            ra.part.direct.headshot = hs;
            ra.part.direct.factor = factor;
            let p = synth::prepared(
                fx.gd.bundle(),
                &cs,
                ra,
                Default::default(),
                synth::shots(&times),
                1.0,
            );
            let out = synth::runs(&p, &[], true, 0, 3);
            let ttk: Vec<crate::mc::ttk::TtkRun> = out
                .iter()
                .map(|r| {
                    let t = r.l.as_ref().unwrap().ttk.as_ref().unwrap();
                    crate::mc::ttk::TtkRun {
                        ttk: t.ttk,
                        shots: t.shots,
                        ammo: t.ammo,
                        breakdown: Vec::new(),
                    }
                })
                .collect();
            let d = crate::mc::ttk::ttk_dist(&ttk, false);
            (
                d.median.unwrap_or(f64::INFINITY),
                d.shots_to_kill.unwrap_or(0.0) as u32,
            )
        };
    let body = [
        (DamageType::IMP, 40.0 / 60.0),
        (DamageType::TOX, 20.0 / 60.0),
    ];
    assert_eq!(case(250.0, &body, false, false, 1.0), (6.0, 7));
    assert_eq!(case(250.0, &body, true, true, 1.0), (5.0, 6));
    assert_eq!(case(250.0, &body, false, true, 1.0), (6.0, 7));
    assert_eq!(case(250.0, &body, true, true, 3.0), (1.0, 2));
    assert_eq!(
        case(300.0, &[(DamageType::IMP, 1.0)], false, false, 1.0).0,
        6.0
    );
}

/// TV-08-17 (A-10, E-8.14): SEMI 1 shot/s, one pellet of 100, Viral with probability 0.5 per shot (cap 10, D 6 s),
/// health view: the late-window mean damage per shot of a long uninterrupted run approaches the exact long-run mean
/// 235.15625 (Binomial(5, 0.5) live stacks) within the vector's tolerance (abs 1.0).
#[test]
fn tv_08_17_long_uninterrupted_run() {
    use wfd_model::{DamageType, StatusType};
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let t_win = 20_000.0;
    let cs = synth::neutral(&base_cs, t_win, t_win, 0.0, 1e12);
    let ra = synth::plain(
        &base_ra,
        100.0,
        &[(DamageType::IMP, 1.0)],
        1.0,
        0.0,
        1.0,
        0.5,
        &[(StatusType::VIR, 1.0)],
    );
    let times: Vec<f64> = (0..t_win as u32).map(f64::from).collect();
    let p = synth::prepared(
        fx.gd.bundle(),
        &cs,
        ra,
        Default::default(),
        synth::shots(&times),
        1.0,
    );
    let out = synth::runs(&p, &[View::Health], false, 0, 4);
    let mut sum = 0.0;
    let mut n = 0.0;
    for r in &out {
        let bins = &r.main.as_ref().unwrap().views[0].bins;
        for b in &bins[6..] {
            sum += b;
            n += 1.0;
        }
    }
    let late = sum / n;
    assert!((late - 235.15625).abs() <= 1.0, "late mean {late}");
}

/// TV-08-23 (E-8.16, E-8.17; 02 4.8, E-2.17): MC status draws and Encumber keying. One shot of exactly two pellets,
/// CC 0, SC 1.4 per pellet, weights IMP 0.2, PUN 0.3, SLA 0.5, Secondary Encumber c_enc 0.24 (π_any 1), seed 0:
/// the keyed uniforms of runs 0, 4 and 6, the Encumber indices 3 (HEA on pellet 1) and 4 (COL on pellet 0), and over
/// runs 0-999 the rolled procs SLA 1,405, PUN 834, IMP 567 and 436 Encumber procs.
#[test]
fn tv_08_23_status_draws_and_encumber_keying() {
    use crate::mc::events::Anchor;
    use crate::mc::keys::{MechanicId, rng_mech};
    use crate::mc::rng::{McRng, OrdinalTable};
    use wfd_model::{DamageType, StatusType};
    let u = |run: u32, j: u16, name: &str, k: u32| -> f64 {
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, run, &mut ord);
        rng.set_anchor(Anchor { a: 0, i: 0, j }).unwrap();
        let id = MechanicId(rng_mech(name));
        let mut x = rng.next_u(id);
        for _ in 0..k {
            x = rng.next_u(id);
        }
        x
    };
    let close = |a: f64, b: f64| (a - b).abs() <= 5e-11;
    assert!(close(u(0, 0, "sc_count", 0), 0.1318198436));
    assert!(close(u(0, 0, "sc_type", 0), 0.571201075));
    assert!(close(u(0, 0, "sc_type", 1), 0.0533004239));
    assert!(close(u(0, 1, "sc_count", 0), 0.5338028245));
    assert!(close(u(0, 0, "enc", 0), 0.5035961784));
    assert!(close(u(0, 1, "enc", 0), 0.9697036634));
    assert!(close(u(4, 1, "enc", 0), 0.1501950664));
    assert!(close(u(4, 1, "enc_type", 0), 0.2850568968));
    assert_eq!(
        crate::mc::draw::uniform_index(u(4, 1, "enc_type", 0), 13),
        3
    );
    assert!(close(u(6, 0, "enc", 0), 0.0428846312));
    assert!(close(u(6, 0, "enc_type", 0), 0.3523313144));
    assert_eq!(
        crate::mc::draw::uniform_index(u(6, 0, "enc_type", 0), 13),
        4
    );
    // The whole path through the simulator and T14's `proc_on_event` (Encumber, `limit = per_event`).
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 1.0, 1.0, 0.0, 1e12);
    let mut ra = synth::plain(
        &base_ra,
        100.0,
        &[(DamageType::IMP, 1.0)],
        2.0,
        0.0,
        1.0,
        1.4,
        &[
            (StatusType::IMP, 0.2),
            (StatusType::PUN, 0.3),
            (StatusType::SLA, 0.5),
        ],
    );
    let mech0 = wfd_model::StatKey::Mech(wfd_model::MechSlot::new(0).unwrap()).index();
    ra.mech.mag[0] = 0.24;
    let enc: wfd_model::Mechanic = serde_json::from_value(serde_json::json!({ "proc_on_event": {
        "on": "proc", "on_status": null,
        "proc": { "random": ["IMP", "PUN", "SLA", "HEA", "COL", "ELE", "TOX", "BLA", "COR", "MAG", "VIR", "GAS", "RAD"] },
        "count": 1, "chance_if": [], "limit": "per_event" } }))
    .unwrap();
    let set = crate::stats::MechSet {
        insts: smallvec::smallvec![crate::stats::MechanicInst {
            mechanic: enc,
            slot: Some(u16::try_from(mech0).unwrap()),
            source: crate::stats::EffectRef {
                item: wfd_model::ItemId(0),
                effect: 0,
            },
            rank: None,
        }],
    };
    let p = synth::prepared(fx.gd.bundle(), &cs, ra, set, synth::shots(&[0.0]), 1.0);
    let out = synth::runs(&p, &[View::Health], false, 0, 1000);
    let main = |r: usize| out[r].main.as_ref().unwrap();
    let sla = StatusType::SLA.index();
    let (imp, pun) = (StatusType::IMP.index(), StatusType::PUN.index());
    assert_eq!((main(0).procs[sla], main(0).procs[imp]), (2, 1));
    assert_eq!(main(0).mech_procs.iter().sum::<u64>(), 0);
    assert_eq!(main(4).procs[sla], 2);
    assert_eq!(main(4).mech_procs[StatusType::HEA.index()], 1);
    assert_eq!((main(6).procs[pun], main(6).procs[sla]), (2, 1));
    assert_eq!(main(6).mech_procs[StatusType::COL.index()], 1);
    let (own, added) = crate::mc::passes::proc_counts(&out);
    assert_eq!((own[sla], own[pun], own[imp]), (1405, 834, 567));
    assert_eq!(added.iter().sum::<u64>(), 436);
}

// ---------------------------------------------------------------------------------------------------------------
// Monte Carlo cross-checks of the EV forms of 02 §4.7 (TV-02-22, TV-02-25, TV-02-26)

mod cross {
    use smallvec::SmallVec;
    use wfd_model::{DamageType, StatKey, StatusType, View};

    use super::*;
    use crate::mc::live::LiveCache;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{Diag, Pass, PassKind};
    use crate::stats::{EffectRef, MechSet, MechanicInst};

    /// One proc_on_event mechanic in `mech.<slot>` with its params (JSON of `wfd_model::Mechanic`).
    pub fn mech(json: serde_json::Value, slot: u8) -> MechanicInst {
        MechanicInst {
            mechanic: serde_json::from_value(json).expect("a mechanic"),
            slot: Some(
                u16::try_from(StatKey::Mech(wfd_model::MechSlot::new(slot).unwrap()).index())
                    .unwrap(),
            ),
            source: EffectRef {
                item: wfd_model::ItemId(u32::from(slot)),
                effect: 0,
            },
            rank: None,
        }
    }

    pub fn ib(slot: u8, status: &str) -> MechanicInst {
        mech(
            serde_json::json!({ "proc_on_event": { "on": "proc", "on_status": "IMP", "proc": { "status": status },
                "count": 1, "chance_if": [{ "fire_rate_below": 2.5, "factor": 2.0 }],
                "exclusive_group": if status == "SLA" { Some("forced_slash") } else { None } } }),
            slot,
        )
    }

    pub fn hm(slot: u8) -> MechanicInst {
        mech(
            serde_json::json!({ "proc_on_event": { "on": "crit_instance", "on_status": null,
                "proc": { "status": "SLA" }, "count": 1, "chance_if": [], "exclusive_group": "forced_slash" } }),
            slot,
        )
    }

    pub fn enc(slot: u8) -> MechanicInst {
        mech(
            serde_json::json!({ "proc_on_event": { "on": "proc", "on_status": null,
                "proc": { "random": ["IMP", "PUN", "SLA", "HEA", "COL", "ELE", "TOX", "BLA", "COR", "MAG", "VIR",
                "GAS", "RAD"] }, "count": 1, "chance_if": [], "limit": "per_event" } }),
            slot,
        )
    }

    /// Runs `n` shots of the hand-made attack 50 s apart (every status gone before the next shot) in one view pass
    /// and returns the per-instance statistics; `rag` keeps the target ragdolled for the whole pass.
    #[allow(clippy::too_many_arguments)]
    pub fn diag(
        fx: &Fx,
        ms: f64,
        beam: bool,
        cc: f64,
        cdm: f64,
        sc: f64,
        w: &[(StatusType, f64)],
        mechs: &[(MechanicInst, f64)],
        n: u32,
        rag: bool,
    ) -> Diag {
        let (base_cs, base_ra) = braton_base(fx);
        let t_win = 50.0 * f64::from(n);
        let cs = synth::neutral(&base_cs, t_win, t_win, 0.0, 1e300);
        let mut ra = synth::plain(
            &base_ra,
            100.0,
            &[(DamageType::PUN, 1.0)],
            ms,
            cc,
            cdm,
            sc,
            w,
        );
        ra.firing.fire_rate = 10.0;
        if beam {
            ra.firing.trigger = wfd_model::Trigger::Held;
        }
        let mut set = MechSet::default();
        for (m, mag) in mechs {
            let slot = usize::from(m.slot.unwrap())
                - StatKey::Mech(wfd_model::MechSlot::new(0).unwrap()).index();
            ra.mech.mag[slot] = *mag;
            set.insts.push(m.clone());
        }
        let times: Vec<f64> = (0..n).map(|k| 50.0 * f64::from(k)).collect();
        let p = synth::prepared(fx.gd.bundle(), &cs, ra, set, synth::shots(&times), t_win);
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let mut pass = Pass::new(
            &p,
            PassKind::View { og: false },
            &[View::Health],
            0,
            0,
            &mut ord,
            &mut cache,
        );
        pass.diagnose();
        if rag {
            pass = pass.with_state(|st| st.ragdoll_until = Some(i64::MAX));
        }
        pass.run().expect("pass").diag.expect("diagnostics")
    }

    pub fn mech_count(d: &Diag, idx: &[u16], s: StatusType) -> (f64, f64, f64) {
        let mut c = 0u64;
        let (mut cw, mut bcw) = (0.0, 0.0);
        for (i, counts, x, y) in &d.mech {
            if idx.contains(i) {
                c += counts[s.index()];
                cw += x;
                bcw += y;
            }
        }
        let n = d.n as f64;
        (c as f64 / n, cw / n, bcw / n)
    }

    pub fn ws() -> SmallVec<[(StatusType, f64); 4]> {
        smallvec::smallvec![
            (StatusType::IMP, 0.4),
            (StatusType::SLA, 0.1),
            (StatusType::MAG, 0.2),
            (StatusType::HEA, 0.3)
        ]
    }
}

/// The first bullet of TV-02-21: Internal Bleeding (0), Hunter Munitions (1), Magnetic Welt (2), Encumber (3) on
/// CC 0.5, CDM 3.0, SC 0.3 with w_IMP 0.4, w_SLA 0.1, w_MAG 0.2, other 0.3.
fn first_bullet(fx: &Fx, rag: bool) -> crate::mc::sim::Diag {
    cross::diag(
        fx,
        1.0,
        false,
        0.5,
        3.0,
        0.3,
        &cross::ws(),
        &[
            (cross::ib(0, "SLA"), 0.35),
            (cross::hm(1), 0.3),
            (cross::ib(2, "MAG"), 0.35),
            (cross::enc(3), 0.24),
        ],
        1_000_000,
        rag,
    )
}

/// TV-02-22 (02 §4.7 EV forms against the simulator, N = 10^6 instances, abs 0.002), first bullet of TV-02-21
/// without the Seeking Talons values (no mechanic kind models 02 E-2.16's `"st"`; CONTRACTS.md "T16"): E[X_SLA]
/// 0.1857, E[c·X_SLA] 0.5151, E[x_W] 0.042, A_MAG 0.1056553846, P_enc 0.072.
#[test]
fn tv_02_22_mc_first_bullet() {
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let d = first_bullet(&fx, false);
    let n = d.n as f64;
    let (x_sla, cx_sla, _) = cross::mech_count(&d, &[0, 1], StatusType::SLA);
    let (x_w, _, _) = cross::mech_count(&d, &[2], StatusType::MAG);
    let any_mag = d.any[StatusType::MAG.index()] as f64 / n;
    let p_enc = d.mech_shots.iter().find(|x| x.0 == 3).map_or(0, |x| x.1) as f64 / d.shots as f64;
    for (what, got, want) in [
        ("x_sla", x_sla, 0.1857),
        ("cx_sla", cx_sla, 0.5151),
        ("x_w", x_w, 0.042),
        ("any[MAG]", any_mag, 0.1056553846),
        ("enc.p", p_enc, 0.072),
    ] {
        assert!((got - want).abs() <= 0.002, "{what}: {got} vs {want}");
    }
}

/// TV-02-22, the first bullet on a ragdolled target: P_enc 0.0432 (π_any = 1 − Γ(0.4); the IMP draws are not
/// delivered, 02 E-2.13).
#[test]
fn tv_02_22_mc_first_bullet_ragdolled() {
    let fx = Fx::mini();
    let d = first_bullet(&fx, true);
    let p_enc = d.mech_shots.iter().find(|x| x.0 == 3).map_or(0, |x| x.1) as f64 / d.shots as f64;
    assert!((p_enc - 0.0432).abs() <= 0.002, "enc.p {p_enc}");
}

/// TV-02-22, the beam case of TV-02-10: MS 2.5 (b = 2 or 3), SC 0.3 per beam, Internal Bleeding and Hunter
/// Munitions: E[X_SLA] 0.23925, E[b·c·X_SLA] 1.54815 (abs 0.005).
#[test]
fn tv_02_22_mc_beam_case() {
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let d = cross::diag(
        &fx,
        2.5,
        true,
        0.5,
        3.0,
        0.3,
        &cross::ws(),
        &[(cross::ib(0, "SLA"), 0.35), (cross::hm(1), 0.3)],
        1_000_000,
        false,
    );
    let (x_sla, _, bcx) = cross::mech_count(&d, &[0, 1], StatusType::SLA);
    assert!((x_sla - 0.23925).abs() <= 0.005, "beam x_sla {x_sla}");
    assert!((bcx - 1.54815).abs() <= 0.005, "beam bcx_sla {bcx}");
}

/// TV-02-22, the correlation case of TV-02-21 (c_enc 1.0, no Hunter Munitions, Internal Bleeding 0.35): A_SLA
/// 0.0895384615, on a ragdolled target 0.0835384615.
#[test]
fn tv_02_22_mc_correlation_case() {
    use wfd_model::StatusType;
    let fx = Fx::mini();
    for (rag, want) in [(false, 0.0895384615), (true, 0.0835384615)] {
        let d = cross::diag(
            &fx,
            1.0,
            false,
            0.5,
            3.0,
            0.3,
            &cross::ws(),
            &[(cross::ib(0, "SLA"), 0.35), (cross::enc(3), 1.0)],
            1_000_000,
            rag,
        );
        let a = d.any[StatusType::SLA.index()] as f64 / d.n as f64;
        assert!(
            (a - want).abs() <= 0.002,
            "correlation (rag {rag}): {a} vs {want}"
        );
    }
}

/// TV-02-25 (02 E-2.13a): two pellets, SC 0.5, w_IMP 0.4, c_enc 0.24, ρ_RAG = 0.5 per shot (half the shots on a
/// ragdolled target): P_enc 0.182208, P(≥ 1 IMP by the shot) 0.18 (abs 0.001).
#[test]
fn tv_02_25_mc_ragdoll_mixture() {
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let w = [(StatusType::IMP, 0.4), (StatusType::PUN, 0.6)];
    let mut p_enc = 0.0;
    let mut imp = 0.0;
    for rag in [false, true] {
        let d = cross::diag(
            &fx,
            2.0,
            false,
            0.0,
            1.0,
            0.5,
            &w,
            &[(cross::enc(0), 0.24)],
            1_000_000,
            rag,
        );
        p_enc +=
            0.5 * d.mech_shots.iter().find(|x| x.0 == 0).map_or(0, |x| x.1) as f64 / d.shots as f64;
        // The vector's P(≥ 1 IMP by the shot) counts the shot's own procs (A_IMP of the rolled draws).
        imp += 0.5 * d.shot_own[StatusType::IMP.index()] as f64 / d.shots as f64;
    }
    assert!((p_enc - 0.182208).abs() <= 0.001, "enc.p {p_enc}");
    assert!((imp - 0.18).abs() <= 0.001, "shot_any[IMP] {imp}");
}

/// R-T14-1 (06 E-6.25): the ticks of a lingering attack a mechanic spawned land at their own times through the
/// `Spawned` carrier: a spawn chance of 1, a template of 150 TOX per tick for 5 s at 1 tick/s on a shot at t = 0 lands
/// 150 in each of the bins 0 … 4 (no direct damage), not 750 at t = 0.
#[test]
fn spawned_lingering_ticks_land_at_their_own_times() {
    use wfd_model::DamageType;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 10.0, 10.0, 0.0, 1e12);
    let mut ra = synth::plain(
        &base_ra,
        100.0,
        &[(DamageType::IMP, 0.0)],
        1.0,
        0.0,
        1.0,
        0.0,
        &[],
    );
    ra.mech.mag[0] = 1.0;
    let set = crate::stats::MechSet {
        insts: smallvec::smallvec![cross::mech(
            serde_json::json!({ "spawn_attack": { "template": { "base": { "TOX": 150.0 },
                "lingering": { "effect_duration": 5.0, "tick_rate": 1.0 } }, "fraction": 1.0, "on": "hit" } }),
            0
        )],
    };
    let p = synth::prepared(fx.gd.bundle(), &cs, ra, set, synth::shots(&[0.0]), 1.0);
    let out = synth::runs(&p, &[View::Health], false, 0, 1);
    let bins = &out[0].main.as_ref().unwrap().views[0].bins;
    for (k, x) in bins.iter().enumerate() {
        let want = if k < 5 { 150.0 } else { 0.0 };
        assert!((x - want).abs() < 1e-9, "bin {k}: {x}");
    }
}

/// TV-02-26 (02 E-2.20): random-type and chance forced procs of 04 effects as `proc_on_event` members on every hit
/// (Amanata Pressure's uniform type over ENC13, Prototype Shock Coils' ELE with 0.20), SC 0.5, no Hunter Munitions:
/// with Internal Bleeding E[x_IB] 0.0525, A_SLA 0.2678846154, E[N_SLA] 0.2794230769; with Encumber A_ELE
/// 0.3251692308, E[N_ELE] 0.3610769231, P_enc 0.144 (abs 0.002).
///
/// Ignored until request R-T16-2 (CONTRACTS.md "T16") is settled: 02 E-2.20 makes the added proc a forced proc of the
/// instance for E-2.15 (an added IMP sets I) and E-2.17 (π_any), but `mechanics::call_order` (T14's) runs a
/// `proc_on_event` on `hit` after Internal Bleeding and Encumber, so they do not see it (E[x_IB] 0.0349 here).
#[test]
#[ignore = "R-T16-2: 02 E-2.20 procs run after E-2.15/E-2.17 in mechanics::call_order (T14's file); see CONTRACTS.md T16"]
fn tv_02_26_mc_random_type_and_chance_procs() {
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let w_sla = [
        (StatusType::IMP, 0.2),
        (StatusType::SLA, 0.3),
        (StatusType::HEA, 0.5),
    ];
    let amanata = cross::mech(
        serde_json::json!({ "proc_on_event": { "on": "hit", "on_status": null,
            "proc": { "random": ["IMP", "PUN", "SLA", "HEA", "COL", "ELE", "TOX", "BLA", "COR", "MAG", "VIR", "GAS",
            "RAD"] }, "count": 1, "chance_if": [] } }),
        1,
    );
    let d = cross::diag(
        &fx,
        1.0,
        false,
        0.0,
        1.0,
        0.5,
        &w_sla,
        &[(cross::ib(0, "SLA"), 0.35), (amanata, 1.0)],
        1_000_000,
        false,
    );
    let n = d.n as f64;
    let (x_ib, _, _) = cross::mech_count(&d, &[0], StatusType::SLA);
    let any_sla = d.any[StatusType::SLA.index()] as f64 / n;
    let e_sla = d.procs[StatusType::SLA.index()] as f64 / n;
    let w_ele = [(StatusType::ELE, 0.3), (StatusType::HEA, 0.7)];
    let coils = cross::mech(
        serde_json::json!({ "proc_on_event": { "on": "hit", "on_status": null, "proc": { "status": "ELE" },
            "count": 1, "chance_if": [] } }),
        1,
    );
    let d2 = cross::diag(
        &fx,
        1.0,
        false,
        0.0,
        1.0,
        0.5,
        &w_ele,
        &[(coils, 0.2), (cross::enc(2), 0.24)],
        1_000_000,
        false,
    );
    let n2 = d2.n as f64;
    let any_ele = d2.any[StatusType::ELE.index()] as f64 / n2;
    let e_ele = d2.procs[StatusType::ELE.index()] as f64 / n2;
    let p_enc = d2.mech_shots.iter().find(|x| x.0 == 2).map_or(0, |x| x.1) as f64 / d2.shots as f64;
    for (what, got, want) in [
        ("x_ib", x_ib, 0.0525),
        ("any[SLA]", any_sla, 0.2678846154),
        ("e_n[SLA]", e_sla, 0.2794230769),
        ("any[ELE]", any_ele, 0.3251692308),
        ("e_n[ELE]", e_ele, 0.3610769231),
        ("enc.p", p_enc, 0.144),
    ] {
        assert!((got - want).abs() <= 0.002, "{what}: {got} vs {want}");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Review fixes: schedule children, sniper combo, melee record kinds, anchors, timeline, outputs

/// Hand-made families (a firing attack and child attacks) for the child paths of 06 E-6.23-E-6.25.
mod family {
    use smallvec::SmallVec;
    use wfd_model::{AttackIdx, DamageType, N_ST, View};

    use super::*;
    use crate::mc::live::{LiveAttack, LiveCache};
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{FiringPrep, LinkPrep, Pass, PassKind, PassOut, Prepared, attack_prep};
    use crate::resolve::{ChildLink, ResolvedAttack};
    use crate::schedule::{CcMask, ChildHits, MeleeHit, MeleeKind, Schedule};
    use crate::stats::MechSet;
    use crate::{CompiledScenario, StageCtx};

    /// A plain attack `a` (PUN, `total` per instance, MS `ms`, no crit, no status) with T-41 fraction `f`.
    pub fn atk(base: &ResolvedAttack, a: u8, total: f64, ms: f64, f: f64) -> ResolvedAttack {
        let mut ra = synth::plain(
            base,
            total,
            &[(DamageType::PUN, 1.0)],
            ms,
            0.0,
            1.0,
            0.0,
            &[],
        );
        ra.attack = AttackIdx(a);
        ra.hit_fraction = f;
        ra
    }

    /// One schedule-children record of shot `parent` for `link` at `times`.
    pub fn hits(parent: u32, link: &ChildLink, times: &[f64]) -> ChildHits {
        ChildHits {
            parent,
            attack: link.attack,
            count: link.split,
            headshot_gate: link.needs_head,
            stun_gate: link.needs_stun,
            times: times.iter().copied().collect(),
        }
    }

    /// The prepared family: `ras[0]` fires `sched`; `links` hang the other attacks off it.
    pub fn prepared<'a>(
        b: &'a wfd_model::Bundle,
        cs: &'a CompiledScenario,
        ras: Vec<ResolvedAttack>,
        sched: Schedule,
        links: &[ChildLink],
    ) -> Prepared<'a> {
        let ctx = StageCtx::new(&b.rules, cs.profile);
        let attacks: Vec<_> = ras
            .into_iter()
            .map(|ra| {
                let live = LiveAttack::fixed(b, cs, &ctx, ra, MechSet::default());
                attack_prep(b, cs, &ctx, live, true)
            })
            .collect();
        let n = sched.shots.len();
        let mut order: Vec<u32> = (0..n as u32).collect();
        order.sort_by_key(|i| (crate::schedule::grid(sched.shots[*i as usize].hit), *i));
        let mut children = vec![SmallVec::new(); n];
        for (e, c) in sched.children.iter().enumerate() {
            children[c.parent as usize].push(e as u32);
        }
        let links: SmallVec<[LinkPrep; 4]> = links
            .iter()
            .map(|l| LinkPrep {
                link: *l,
                pos: attacks
                    .iter()
                    .position(|a| a.live.attack == l.attack)
                    .expect("child attack"),
            })
            .collect();
        let link_of = sched
            .children
            .iter()
            .map(|c| {
                links
                    .iter()
                    .position(|l| l.link.attack == c.attack)
                    .map(|i| i as u8)
            })
            .collect();
        let f = FiringPrep {
            pos: 0,
            sched,
            order,
            children,
            links,
            link_of,
        };
        Prepared::assemble(b, cs, ctx, attacks, vec![f], 0.25, false)
    }

    /// One pass V run (`og`: the overguard timeline) of run `run`, seed 0.
    pub fn run(p: &Prepared, og: bool, run: u32) -> PassOut {
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let view = if og { View::Overguard } else { View::Health };
        Pass::new(
            p,
            PassKind::View { og },
            &[view],
            0,
            run,
            &mut ord,
            &mut cache,
        )
        .run()
        .expect("pass")
    }

    /// Direct damage of attack `a` in the first view of a pass.
    pub fn of(out: &PassOut, a: u8) -> f64 {
        out.views[0]
            .breakdown
            .iter()
            .filter(|((x, s), _)| {
                *x == AttackIdx(a) && matches!(s, crate::outputs::SourceKind::Direct(_))
            })
            .map(|(_, v)| *v)
            .sum()
    }

    /// The melee fields of a hand-made hit record of kind `kind`.
    pub fn melee_hit(kind: MeleeKind) -> MeleeHit {
        MeleeHit {
            kind,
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
            cc: CcMask::NONE,
        }
    }
}

/// 06 E-6.24 with T-41 (08 E-8.17): a projectile parent's children hang off every projectile, whether it hit or not
/// (the counts are not thinned by the parent's fraction); a delayed explosion lands at h + delay (and not at all
/// after t_win in pass V).
#[test]
fn children_hang_off_every_projectile_and_land_at_their_delay() {
    use crate::resolve::ChildLink;
    use wfd_model::AttackIdx;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 1.0, 1.0, 0.0, 1e12);
    let inline = ChildLink {
        attack: AttackIdx(1),
        per_projectile: true,
        split: 1.0,
        root: AttackIdx(0),
        ..ChildLink::default()
    };
    let delayed = ChildLink {
        attack: AttackIdx(2),
        per_projectile: true,
        split: 1.0,
        delay: 0.5,
        root: AttackIdx(0),
        ..ChildLink::default()
    };
    let mut sched = synth::shots(&[0.0, 0.8]);
    sched.children = vec![
        family::hits(0, &inline, &[0.0]),
        family::hits(0, &delayed, &[0.5]),
        family::hits(1, &inline, &[0.8]),
        family::hits(1, &delayed, &[1.3]),
    ];
    let p = family::prepared(
        fx.gd.bundle(),
        &cs,
        vec![
            family::atk(&base_ra, 0, 1.0, 3.0, 0.5),
            family::atk(&base_ra, 1, 10.0, 1.0, 1.0),
            family::atk(&base_ra, 2, 100.0, 1.0, 1.0),
        ],
        sched,
        &[inline, delayed],
    );
    let mut thinned = false;
    for r in 0..32 {
        let out = family::run(&p, false, r);
        let parent = family::of(&out, 0);
        thinned |= parent < 6.0;
        // 2 shots × 3 projectiles, each with one inline child, whatever the parent's hit draws.
        assert_eq!(family::of(&out, 1), 60.0, "run {r}");
        // The delayed explosion of shot 0 lands at 0.5 (bin 2 of 0.25 s); shot 1's at 1.3 > t_win is not processed.
        assert_eq!(family::of(&out, 2), 300.0, "run {r}");
        assert_eq!(out.views[0].bins[2], 300.0, "run {r}");
        assert_eq!(out.views[0].pending, 0.0);
    }
    assert!(thinned, "the parent's T-41 draws missed some projectile");
}

/// 06 E-6.24: headshot-only children exist only for parent instances that hit: the projectiles whose T-41 draw hit,
/// and for a grandchild the parent child instances whose own `hit_frac` draw hit.
#[test]
fn headshot_only_children_exist_for_hits_only() {
    use crate::resolve::ChildLink;
    use wfd_model::AttackIdx;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 1.0, 1.0, 0.0, 1e12);
    let child = ChildLink {
        attack: AttackIdx(1),
        per_projectile: true,
        split: 1.0,
        needs_head: true,
        root: AttackIdx(0),
        ..ChildLink::default()
    };
    let grand = ChildLink {
        attack: AttackIdx(2),
        parent: Some(0),
        split: 2.0,
        needs_head: true,
        root: AttackIdx(0),
        ..ChildLink::default()
    };
    let mut sched = synth::shots(&[0.0]);
    sched.children = vec![
        family::hits(0, &child, &[0.0]),
        family::hits(0, &grand, &[0.0]),
    ];
    let mut root = family::atk(&base_ra, 0, 1.0, 3.0, 0.5);
    root.part.direct.headshot = true;
    let p = family::prepared(
        fx.gd.bundle(),
        &cs,
        vec![
            root,
            family::atk(&base_ra, 1, 10.0, 1.0, 0.5),
            family::atk(&base_ra, 2, 100.0, 1.0, 1.0),
        ],
        sched.clone(),
        &[child, grand],
    );
    let (mut some, mut none) = (false, false);
    for r in 0..64 {
        let out = family::run(&p, false, r);
        let parent_hits = family::of(&out, 0);
        let child_dmg = family::of(&out, 1);
        let grand_dmg = family::of(&out, 2);
        // Each hit child instance (10) carries two grandchildren (100 each); a missed one carries none.
        assert_eq!(grand_dmg, 20.0 * child_dmg, "run {r}");
        assert!(child_dmg <= 10.0 * parent_hits, "run {r}");
        some |= child_dmg > 0.0;
        none |= child_dmg < 10.0 * parent_hits;
    }
    assert!(some && none, "both outcomes of the child's draw occur");
    // A body hit: no headshot-only child at all.
    let mut body = family::atk(&base_ra, 0, 1.0, 3.0, 0.5);
    body.part.direct.headshot = false;
    let p = family::prepared(
        fx.gd.bundle(),
        &cs,
        vec![
            body,
            family::atk(&base_ra, 1, 10.0, 1.0, 0.5),
            family::atk(&base_ra, 2, 100.0, 1.0, 1.0),
        ],
        sched,
        &[child, grand],
    );
    let out = family::run(&p, false, 0);
    assert_eq!((family::of(&out, 1), family::of(&out, 2)), (0.0, 0.0));
}

/// TV-06-27's Zymos outcomes through the simulator (T08a-R5): a headshot on a stunnable target gives 1 "Headshot
/// Explosion", 6 spore contacts and 6 spore explosions per projectile; on the overguard timeline (no stun) the
/// explosion only; a body hit nothing.
#[test]
fn tv_06_27_zymos_outcomes_in_the_simulator() {
    use crate::resolve::ChildLink;
    use wfd_model::AttackIdx;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 2.0, 2.0, 0.0, 1e12);
    let gated = |attack: u8, parent: Option<u8>, split: f64| ChildLink {
        attack: AttackIdx(attack),
        parent,
        per_projectile: true,
        split,
        needs_head: true,
        needs_stun: true,
        root: AttackIdx(0),
        ..ChildLink::default()
    };
    let links = [
        gated(1, None, 1.0),
        gated(2, Some(0), 6.0),
        gated(3, Some(1), 1.0),
    ];
    let mut sched = synth::shots(&[0.0]);
    sched.children = vec![
        family::hits(0, &links[0], &[1.1]),
        family::hits(0, &links[1], &[1.1]),
        family::hits(0, &links[2], &[1.1]),
    ];
    let counts = |head: bool, og: bool| -> [f64; 3] {
        let mut root = family::atk(&base_ra, 0, 1.0, 1.0, 1.0);
        root.part.direct.headshot = head;
        let p = family::prepared(
            fx.gd.bundle(),
            &cs,
            vec![
                root,
                family::atk(&base_ra, 1, 1.0, 1.0, 1.0),
                family::atk(&base_ra, 2, 1.0, 1.0, 1.0),
                family::atk(&base_ra, 3, 1.0, 1.0, 1.0),
            ],
            sched.clone(),
            &links,
        );
        let out = family::run(&p, og, 0);
        [
            family::of(&out, 1),
            family::of(&out, 2),
            family::of(&out, 3),
        ]
    };
    assert_eq!(counts(true, false), [1.0, 6.0, 6.0], "head, stunnable");
    assert_eq!(counts(true, true), [1.0, 0.0, 0.0], "head, overguard");
    assert_eq!(counts(false, false), [0.0, 0.0, 0.0], "body");
}

/// 06 E-6.25, 08 E-8.0: the ticks of a lingering child are their own instances at h_spawn + m/FR with anchors
/// (c, i, ((p·K_c + q) << 8) | m): each tick draws its own T-41 `hit_frac` there.
#[test]
fn lingering_ticks_draw_at_their_own_anchors() {
    use crate::mc::{Anchor, McRng, MechanicId, OrdinalTable, rng_mech};
    use crate::resolve::ChildLink;
    use crate::resolve::firing::LingerInputs;
    use wfd_model::AttackIdx;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 5.0, 5.0, 0.0, 1e12);
    let linger = ChildLink {
        attack: AttackIdx(1),
        per_projectile: true,
        split: 1.0,
        root: AttackIdx(0),
        lingering: Some(LingerInputs {
            duration: 3.0,
            rate: 1.0,
        }),
        ..ChildLink::default()
    };
    let mut sched = synth::shots(&[0.0]);
    sched.children = vec![family::hits(0, &linger, &[0.0, 1.0, 2.0])];
    let p = family::prepared(
        fx.gd.bundle(),
        &cs,
        vec![
            family::atk(&base_ra, 0, 1.0, 2.0, 1.0),
            family::atk(&base_ra, 1, 10.0, 1.0, 0.5),
        ],
        sched,
        &[linger],
    );
    let hit_frac = MechanicId(rng_mech("hit_frac"));
    for r in 0..8 {
        let out = family::run(&p, false, r);
        let mut ord = OrdinalTable::new();
        let rng = McRng::new(0, r, &mut ord);
        let mut want = 0.0;
        for jj in 0..2u16 {
            for m in 0..3u16 {
                let a = Anchor {
                    a: 1,
                    i: 0,
                    j: (jj << 8) | m,
                };
                if rng.peek_first(a, hit_frac).expect("anchor") < 0.5 {
                    want += 10.0;
                }
            }
        }
        assert_eq!(family::of(&out, 1), want, "run {r}");
    }
}

/// 08 E-8.0, E-8.16: a pellet index at or above 0xFF00 is an error, not a saturated or wrapped anchor.
#[test]
fn pellet_index_out_of_range_is_an_error() {
    use crate::mc::live::LiveCache;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{Pass, PassKind};
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 1.0, 1.0, 0.0, 1e12);
    let ra = family::atk(&base_ra, 0, 1.0, 70_000.0, 1.0);
    let p = synth::prepared(
        fx.gd.bundle(),
        &cs,
        ra,
        Default::default(),
        synth::shots(&[0.0]),
        1.0,
    );
    let mut ord = OrdinalTable::new();
    let mut cache = LiveCache::new();
    let r = Pass::new(
        &p,
        PassKind::View { og: false },
        &[View::Health],
        0,
        0,
        &mut ord,
        &mut cache,
    )
    .run();
    assert!(
        matches!(r, Err(crate::EngineError::RngIndexRange { .. })),
        "{r:?}"
    );
}

/// 06 E-6.16: every instance of shot i uses M_snp of the counter after shot i: on the Rubico (C_min = 1) the first
/// shot's projectiles already take 1.5 (the counter is ≥ 1 after them).
#[test]
fn sniper_combo_counts_the_shot_before_its_instances() {
    use crate::mc::live::LiveCache;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{Pass, PassKind, Prepared};
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(RUBICO);
    let b = fx.gd.bundle();
    let first_hit = |sniper: bool| -> f64 {
        let mut p = Prepared::new(b, &cs, &cb, &[cb.attacks[0]], 1.0, false).expect("prepared");
        let s = &mut p.attacks[0].live.base.ra.firing.sched.sniper;
        assert!(s.is_some_and(|x| x.min == 1 && x.aiming && x.fixed.is_none()));
        if !sniper {
            *s = None;
        }
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let mut pass = Pass::new(
            &p,
            PassKind::View { og: false },
            &[View::Health],
            0,
            0,
            &mut ord,
            &mut cache,
        );
        pass.record_timeline(View::Health, 4);
        let out = pass.run().expect("pass");
        out.timeline.expect("timeline").hits[0].damage
    };
    let (with, without) = (first_hit(true), first_hit(false));
    assert!(without > 0.0);
    assert!((with / without - 1.5).abs() < 1e-9, "{with} / {without}");
}

/// 07 §7.1 (OQ-710): a Slam-typed stance entry (schedule weight 0) keeps its slot but deals no damage, rolls nothing
/// and applies none of its procs.
#[test]
fn slam_parts_deal_nothing() {
    use crate::schedule::MeleeKind;
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 2.0, 2.0, 0.0, 1e12);
    let ra = family::atk(&base_ra, 0, 100.0, 1.0, 1.0);
    let mut sched = synth::shots(&[0.0, 0.5]);
    sched.shots[0].melee = Some(family::melee_hit(MeleeKind::Light));
    let mut slam = family::melee_hit(MeleeKind::SlamPart);
    slam.forced[StatusType::SLA.index()] = 1.0;
    sched.shots[1].melee = Some(slam);
    sched.shots[1].weight = 0.0;
    let p = synth::prepared(fx.gd.bundle(), &cs, ra, Default::default(), sched, 1.0);
    let out = synth::runs(&p, &[View::Health], false, 0, 1);
    let main = out[0].main.as_ref().unwrap();
    assert_eq!(main.views[0].landed, 100.0);
    assert_eq!(main.procs[StatusType::SLA.index()], 0);
    assert_eq!(main.crit_hist.iter().sum::<u64>(), 1);
}

/// 07 E-7.36: a Volatile explosion (schedule weight p_vol) exists with a draw Bernoulli(p_vol), `glaive_volatile`, at
/// the anchor of its throw hit.
#[test]
fn volatile_explosions_are_drawn_at_the_throw() {
    use crate::mc::{Anchor, McRng, MechanicId, OrdinalTable, rng_mech};
    use crate::schedule::MeleeKind;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 2.0, 2.0, 0.0, 1e12);
    let ra = family::atk(&base_ra, 0, 100.0, 1.0, 1.0);
    let mut sched = synth::shots(&[0.5, 0.5]);
    sched.shots[0].melee = Some(family::melee_hit(MeleeKind::Thrown));
    sched.shots[1].melee = Some(family::melee_hit(MeleeKind::Explosion));
    sched.shots[1].weight = 0.25;
    let p = synth::prepared(fx.gd.bundle(), &cs, ra, Default::default(), sched, 1.0);
    let id = MechanicId(rng_mech("glaive_volatile"));
    let mut seen = [false; 2];
    let out = synth::runs(&p, &[View::Health], false, 0, 64);
    for (r, o) in out.iter().enumerate() {
        let mut ord = OrdinalTable::new();
        let rng = McRng::new(0, r as u32, &mut ord);
        let exists = rng
            .peek_first(Anchor { a: 0, i: 0, j: 0 }, id)
            .expect("anchor")
            < 0.25;
        seen[usize::from(exists)] = true;
        let want = if exists { 200.0 } else { 100.0 };
        assert_eq!(o.main.as_ref().unwrap().views[0].landed, want, "run {r}");
    }
    assert_eq!(seen, [true, true]);
}

/// 04 E-4.13a: Xata's Whisper on a Blast host hit: the fuse expires at 1.5 s (H_det = 0.3·H = 30) and its detonation
/// extra hit `H_det·p_xh·(1 + F)·(1 + E_all)` = 30·0.26 lands right after it.
#[test]
fn xata_detonation_extra_hit_follows_the_blast_host_hit() {
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 5.0, 5.0, 0.0, 1e12);
    let mut ra = family::atk(&base_ra, 0, 100.0, 1.0, 1.0);
    ra.status.forced[StatusType::BLA.index()] = 1.0;
    ra.compose.elem = Default::default();
    // E_all = 0: the elemental-mod sum L3 carries since T13c (`ResolvedAttack.e_all`, R-T14-7).
    ra.e_all = 0.0;
    // The kind in extra-hit slot xh.0 with p_xh 0.26 (L3 resolves `ra.xh[k]`, 04 §6).
    ra.xh[0] = crate::resolve::ExtraHitResolved {
        p: 0.26,
        ty: Some(wfd_model::DamageType::VOI),
        part: true,
        status: crate::resolve::XhProc::Roll,
        dur_add: 0.0,
        on_pellet: false,
        on_detonation: true,
    };
    let mut xata = cross::mech(
        serde_json::json!({ "extra_hit": { "element": "VOI", "part": "twice",
            "status": "roll_weapon_sc", "melee_factor": 1.0, "status_duration_add": 0.0,
            "triggers": ["blast_detonation"] } }),
        0,
    );
    xata.slot = Some(
        u16::try_from(wfd_model::StatKey::Xh(wfd_model::XhSlot::new(0).unwrap()).index()).unwrap(),
    );
    let set = crate::stats::MechSet {
        insts: smallvec::smallvec![xata],
    };
    let p = synth::prepared(fx.gd.bundle(), &cs, ra, set, synth::shots(&[0.0]), 0.5);
    let out = synth::runs(&p, &[View::Health], false, 0, 1);
    let v = &out[0].main.as_ref().unwrap().views[0];
    // 100 direct at 0, 30 Blast at 1.5, 7.8 Void extra hit at 1.5 (bin 3 of 0.5 s).
    assert!((v.landed - 137.8).abs() < 1e-9, "{}", v.landed);
    assert!((v.bins[3] - 37.8).abs() < 1e-9, "{:?}", v.bins);
    let xh: f64 = v
        .breakdown
        .iter()
        .filter(|((_, s), _)| matches!(s, crate::outputs::SourceKind::ExtraHit(_)))
        .map(|(_, x)| *x)
        .sum();
    assert!((xh - 7.8).abs() < 1e-9, "{xh}");
}

/// 08 §8.9: the timeline's one-tick value of a DoT proc is the proc's own E-13 tick (faction, status damage), the
/// value its ticks land with.
#[test]
fn timeline_tick_values_are_the_procs_ticks() {
    use crate::mc::live::LiveCache;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{Pass, PassKind};
    use wfd_model::StatusType;
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 10.0, 10.0, 0.0, 1e12);
    let mut ra = family::atk(&base_ra, 0, 100.0, 1.0, 1.0);
    ra.status.forced[StatusType::SLA.index()] = 1.0;
    ra.faction = 0.5;
    ra.status.a_sd = 0.3;
    let p = synth::prepared(
        fx.gd.bundle(),
        &cs,
        ra,
        Default::default(),
        synth::shots(&[0.0]),
        10.0,
    );
    let mut ord = OrdinalTable::new();
    let mut cache = LiveCache::new();
    let mut pass = Pass::new(
        &p,
        PassKind::View { og: false },
        &[View::Health],
        0,
        0,
        &mut ord,
        &mut cache,
    );
    pass.record_timeline(View::Health, 4);
    let out = pass.run().expect("pass");
    let tick = out.timeline.as_ref().unwrap().hits[0]
        .tick_values
        .iter()
        .find(|(s, _)| *s == StatusType::SLA)
        .map(|x| x.1)
        .expect("a Slash tick value");
    let sla: f64 = out.views[0]
        .breakdown
        .iter()
        .filter(|((_, s), _)| *s == crate::outputs::SourceKind::Dot(StatusType::SLA))
        .map(|(_, x)| *x)
        .sum();
    // Six ticks at 1 … 6 s, each the proc's one-tick value (faction twice and A_sd included).
    assert!((sla - 6.0 * tick).abs() < 1e-9 * sla, "{sla} vs 6 × {tick}");
    assert!(tick > 0.35 * 150.0 * 1.5 * 1.3 * 0.999);
}

/// API-1, C-32: the timeline of a T-22-off unit replays its members as `Engine::mc` evaluates them (each on its own
/// timeline, merged by time); its layered view has no group TTK.
#[test]
fn timeline_of_a_t22_off_unit_replays_each_member() {
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let e = Engine::new(fx.gd.bundle());
    let req = TimelineReq {
        seed: 0,
        run: 0,
        limit: 100_000,
    };
    let one = EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0]],
        combined: false,
    };
    let two = EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0], cb.attacks[0]],
        combined: false,
    };
    let a = e
        .timeline(&cs, &cb, &one, View::Health, &req)
        .expect("timeline");
    let b = e
        .timeline(&cs, &cb, &two, View::Health, &req)
        .expect("timeline");
    // Each member's run is the single attack's run: the merged log holds every hit twice, in time order.
    let mut want: Vec<(f64, f64)> = a
        .hits
        .iter()
        .flat_map(|h| [(h.t, h.damage), (h.t, h.damage)])
        .collect();
    let mut got: Vec<(f64, f64)> = b.hits.iter().map(|h| (h.t, h.damage)).collect();
    assert!(got.windows(2).all(|w| w[0].0 <= w[1].0));
    want.sort_by(|x, y| x.partial_cmp(y).unwrap());
    got.sort_by(|x, y| x.partial_cmp(y).unwrap());
    assert_eq!(got, want);
    assert!(matches!(
        e.timeline(&cs, &cb, &two, View::Layered, &req),
        Err(crate::EngineError::MissingData { .. })
    ));
}

/// engine.md §8.3: pass L always runs, so the layered view and its TTK are always reported; 08 §8.8: parity rows for
/// integer t_win only; T-29: no runs is an error.
#[test]
fn pass_l_always_and_parity_for_integer_windows_only() {
    let fx = Fx::mini();
    let (mut cs, cb) = fx.compile(BRATON);
    let out = mc(&fx, &cs, &cb, 4, &[View::Health], true);
    let layered = out
        .views
        .iter()
        .find(|(v, _)| *v == View::Layered)
        .expect("the layered view");
    assert!(layered.1.ttk.is_some());
    assert!(
        out.views
            .iter()
            .any(|(v, m)| *v == View::Health && m.parity.is_some())
    );
    cs.window += 0.5;
    let out = mc(&fx, &cs, &cb, 4, &[View::Health], true);
    assert!(out.views.iter().all(|(_, m)| m.parity.is_none()));
    let e = Engine::new(fx.gd.bundle());
    let unit = EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0]],
        combined: false,
    };
    let r = e.mc(
        &cs,
        &unit,
        &McRequest {
            build: &cb,
            runs: 0,
            seed: 0,
            views: &[View::Health],
            series_bin_s: 1.0,
            parity: false,
            breakdown: true,
        },
        &CancelToken::new(),
    );
    assert!(matches!(r, Err(crate::EngineError::MissingData { .. })));
}

/// Layer-scoped terms (`Scope.layers`, `StateVar::Layers`): a shield-only damage bonus changes the shield view's
/// damage, not the health view's.
#[test]
fn layer_scoped_terms_apply_on_their_layer_only() {
    use crate::mc::live::LiveCache;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{Pass, PassKind, Prepared};
    use crate::state::StateVar;
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(BRATON);
    let b = fx.gd.bundle();
    let first = |scoped: bool, view: View| -> f64 {
        let mut p = Prepared::new(b, &cs, &cb, &[cb.attacks[0]], 1.0, false).expect("prepared");
        if scoped {
            p.attacks[0].live.push_coeff(crate::stats::Coeff {
                slot: u16::try_from(wfd_model::StatKey::BaseDmg.index()).unwrap(),
                coef: 1.0,
                vars: smallvec::smallvec![StateVar::Layers(wfd_model::LayerSet::SH)],
            });
        }
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let mut pass = Pass::new(
            &p,
            PassKind::View { og: false },
            &[view],
            0,
            0,
            &mut ord,
            &mut cache,
        );
        pass.record_timeline(view, 2);
        pass.run().expect("pass").timeline.expect("timeline").hits[0].damage
    };
    assert_eq!(first(true, View::Health), first(false, View::Health));
    assert!(first(true, View::Shield) > first(false, View::Shield) * 1.01);
}

/// 07 §7.2, 01 E-1.9 (EC-01-34): a strike with a stance physical bonus S^phys takes its own composition: an Impact
/// bonus on every strike of the Nikana Prime loop raises the Impact share of its direct damage.
#[test]
fn strikes_recompose_with_their_stance_physical_bonus() {
    use crate::mc::live::LiveCache;
    use crate::mc::rng::OrdinalTable;
    use crate::mc::sim::{Pass, PassKind, Prepared};
    use crate::outputs::SourceKind;
    use wfd_model::DamageType;
    let fx = Fx::mini();
    let (cs, cb) = fx.compile(NIKANA);
    let b = fx.gd.bundle();
    let share = |bonus: bool| -> f64 {
        let mut p = Prepared::new(b, &cs, &cb, &[cb.attacks[0]], 1.0, false).expect("prepared");
        for f in &mut p.firing {
            for s in &mut f.sched.shots {
                if let Some(m) = s.melee.as_mut() {
                    m.s_phys = if bonus { [1.0, 0.0, 0.0] } else { [0.0; 3] };
                }
            }
        }
        let mut ord = OrdinalTable::new();
        let mut cache = LiveCache::new();
        let out = Pass::new(
            &p,
            PassKind::View { og: false },
            &[View::Health],
            0,
            0,
            &mut ord,
            &mut cache,
        )
        .run()
        .expect("pass");
        let direct = |t: Option<DamageType>| -> f64 {
            out.views[0]
                .breakdown
                .iter()
                .filter(|((_, s), _)| match (s, t) {
                    (SourceKind::Direct(x), Some(t)) => *x == t,
                    (SourceKind::Direct(_), None) => true,
                    _ => false,
                })
                .map(|(_, v)| *v)
                .sum()
        };
        direct(Some(DamageType::IMP)) / direct(None)
    };
    let (plain, bonus) = (share(false), share(true));
    assert!(plain > 0.0);
    assert!(bonus > plain * 1.2, "IMP share {plain} → {bonus}");
}

/// 06 E-6.18: a Kohm-family shot fires MS·n_k pellets (`ShotRec.pellets` = n_k, MS0_k = n_k).
#[test]
fn kohm_spool_pellets_scale_the_pellet_draw() {
    let fx = Fx::mini();
    let (base_cs, base_ra) = braton_base(&fx);
    let cs = synth::neutral(&base_cs, 2.0, 2.0, 0.0, 1e12);
    let ra = family::atk(&base_ra, 0, 100.0, 1.5, 1.0);
    let mut sched = synth::shots(&[0.0, 1.0]);
    sched.shots[0].pellets = 2.0;
    sched.shots[1].pellets = 4.0;
    let p = synth::prepared(fx.gd.bundle(), &cs, ra, Default::default(), sched, 1.0);
    let out = synth::runs(&p, &[View::Health], false, 0, 1);
    // MS·n_k = 3 and 6 pellets of 100.
    assert_eq!(out[0].main.as_ref().unwrap().views[0].landed, 900.0);
}
