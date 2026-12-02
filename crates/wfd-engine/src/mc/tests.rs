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
    // Analytic per-run sd: per pellet 100·c_k with P(k = 2) = 0.3 (c 2.5, 4.0), N = 1 + Bernoulli(0.9).
    let (mu, var_x) = (
        100.0 * (0.7 * 2.5 + 0.3 * 4.0),
        100.0f64.powi(2) * 0.21 * 1.5f64.powi(2),
    );
    let var_shot = 1.9 * var_x + 0.09 * mu * mu;
    let sd = (21.0 * var_shot).sqrt() / 10.0;
    assert!((sd - 59.414202847).abs() < 5e-7);
    assert!((sd / 1000f64.sqrt() - 1.878842).abs() < 5e-7);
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
