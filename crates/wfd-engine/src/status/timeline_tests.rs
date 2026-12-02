//! Event-order tests of 03 (§7 time model and processing order, §6 caps and replacement, §8.6 Frozen, §10 Heat, §11
//! Blast, §9.7 DoT detonation, §5.1 negative status duration) on the status functions of this module, driven by a
//! small test-only event loop that processes the phases of 03 §7.1 on the µs grid (P1 expiries, thaws and strip
//! steps; P2 tick groups, pulses, fuses; P3 Heat end; P4 shots with steps a-d). The enemy side is a neutral health
//! target (φ = 1, no armor, no shield): a damage instance is its weapon-side value × `viral_mult(n_VIR)` read when it
//! lands (03 §8.1, EC-03-11). These tests check the 03 §19 timeline vectors whose probes T17's registry will read
//! (CONTRACTS.md "T14": the `external` cases name them).

use wfd_model::{AttackIdx, CompatFlags, N_ST, StatusSet, StatusType};

use crate::StageCtx;
use crate::instance::ProcApply;
use crate::mc::events::Anchor;
use crate::mc::state::McState;
use crate::schedule::grid;
use crate::status::apply::{ApplyCtx, apply, detonate, dot_inst_tick, expire, thaw};
use crate::status::blast;
use crate::status::distinct::{count, stacks};
use crate::status::dot::{ProcSnapshot, group_tick, tick_time_us};
use crate::status::heat::{self, InheritInputs};
use crate::status::rules::{CAP_UNBOUNDED, cold_cd, duration, viral_mult};
use crate::test_support::mini_rules;

/// One shot of a test timeline: its fire time, its direct weapon-side damage, its procs (P4b order) and whether it
/// detonates DoTs (03 E-3.14).
#[derive(Clone)]
struct Shot {
    t: f64,
    direct: f64,
    procs: Vec<ProcApply>,
    detonate: bool,
}

/// What one damage instance of the timeline dealt.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hit {
    t_us: i64,
    what: What,
    damage: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum What {
    Direct { shot: usize, n: u8, cold_cd: f64 },
    Tick(StatusType),
    Pulse,
    BlastHit,
    Detonation(StatusType),
}

struct Sim<'r> {
    ctx: StageCtx<'r>,
    caps: [u8; N_ST],
    /// cap overrides by time (layered overguard): (until grid time, caps).
    caps_until: Option<(i64, [u8; N_ST])>,
    immune: StatusSet,
    no_freeze: bool,
    st: McState,
    seq: u64,
    hits: Vec<Hit>,
}

fn caps_of(ctx: &StageCtx) -> [u8; N_ST] {
    let mut c = [CAP_UNBOUNDED; N_ST];
    for s in StatusType::ALL {
        if let Some(x) = ctx.rules.status[s.index()].cap {
            c[s.index()] = x;
        }
    }
    c
}

impl<'r> Sim<'r> {
    fn new(ctx: StageCtx<'r>) -> Self {
        Sim {
            caps: caps_of(&ctx),
            ctx,
            caps_until: None,
            immune: StatusSet::empty(),
            no_freeze: false,
            st: McState::default(),
            seq: 0,
            hits: Vec::new(),
        }
    }

    fn caps_at(&self, t_us: i64) -> [u8; N_ST] {
        match self.caps_until {
            Some((until, c)) if t_us < until => c,
            _ => self.caps,
        }
    }

    fn actx(&self, t_us: i64) -> ApplyCtx<'r> {
        ApplyCtx {
            stage: self.ctx,
            caps: self.caps_at(t_us),
            immune: self.immune,
            no_freeze: self.no_freeze,
            ragdoll_immune: false,
            rag_before: self.st.ragdoll_until.is_some_and(|u| t_us < u),
            heat_inherit: InheritInputs::default(),
        }
    }

    /// The enemy-side factor of a neutral health target at the current state.
    fn enemy(&self) -> f64 {
        viral_mult(stacks(&self.st, StatusType::VIR))
    }

    /// The earliest pending time of the run state after `after` (exclusive), with the shots.
    fn next_time(&self, shots: &[Shot], next_shot: usize) -> Option<i64> {
        let st = &self.st;
        let mut t = shots.get(next_shot).map(|s| grid(s.t));
        let mut take = |x: i64| t = Some(t.map_or(x, |y: i64| y.min(x)));
        for v in &st.stacks {
            for e in v {
                if e.t_expire_us != i64::MAX {
                    take(e.t_expire_us);
                }
            }
        }
        for d in st.dots.iter().flatten() {
            if !d.cancelled && d.next_tick < d.snap.ticks {
                take(tick_time_us(
                    &self.ctx,
                    d.status,
                    grid(d.snap.t_proc),
                    d.next_tick,
                ));
            }
        }
        if let Some(p) = heat::next_pulse_time(&st.heat) {
            take(p);
        }
        if st.heat.live && st.heat.t_exp != i64::MAX {
            take(st.heat.t_exp);
        }
        if let Some(s) = heat::next_strip_step(&st.heat) {
            take(s);
        }
        for f in &st.blast_fuses {
            take(f.t_expire_us);
        }
        if let Some(f) = st.frozen_until {
            take(f);
        }
        t
    }

    fn run(&mut self, shots: &[Shot], until: f64) {
        let end = grid(until);
        let mut next_shot = 0;
        while let Some(t) = self.next_time(shots, next_shot) {
            if t > end {
                break;
            }
            self.p1(t);
            self.p2(t);
            // P3: Heat end after its pulse.
            if self.st.heat.live && self.st.heat.t_exp == t {
                heat::end(&mut self.st.heat, t);
            }
            while next_shot < shots.len() && grid(shots[next_shot].t) == t {
                self.p4(&shots[next_shot], next_shot, t);
                next_shot += 1;
            }
        }
    }

    fn p1(&mut self, t: i64) {
        for s in StatusType::ALL {
            let due: Vec<u64> = self.st.stacks[s.index()]
                .iter()
                .filter(|e| e.t_expire_us <= t)
                .map(|e| e.seq)
                .collect();
            for q in due {
                expire(&mut self.st, *s, q);
            }
        }
        if self.st.frozen_until == Some(t) {
            let cx = self.actx(t);
            thaw(&cx, &mut self.st, t, &mut self.seq, AttackIdx(0));
        }
        heat::step_strip(&mut self.st.heat, t);
    }

    fn p2(&mut self, t: i64) {
        // Tick groups (03 E-3.5): SLA, TOX one proc each; ELE and GAS the instances landing at this time; in the
        // creation order of the oldest proc.
        let mut due: Vec<(u64, u32)> = self
            .st
            .dots
            .iter()
            .enumerate()
            .filter_map(|(k, d)| {
                let d = d.as_ref()?;
                (!d.cancelled
                    && d.next_tick >= 1
                    && d.next_tick < d.snap.ticks
                    && tick_time_us(&self.ctx, d.status, grid(d.snap.t_proc), d.next_tick) == t)
                    .then_some((d.seq, k as u32))
            })
            .collect();
        // SLA/TOX ticks with m = 0 land in P2 too (δ = 1 s).
        for (k, d) in self.st.dots.iter().enumerate() {
            if let Some(d) = d
                && !d.cancelled
                && d.next_tick == 0
                && d.snap.ticks > 0
                && matches!(
                    d.status,
                    StatusType::SLA | StatusType::TOX | StatusType::HEA
                )
                && tick_time_us(&self.ctx, d.status, grid(d.snap.t_proc), 0) == t
            {
                due.push((d.seq, k as u32));
            }
        }
        due.sort_unstable();
        self.land_groups(&due, t, What::Tick);
        if heat::next_pulse_time(&self.st.heat) == Some(t) {
            let (_, v) = heat::land_pulse(&self.ctx, &mut self.st.heat, 1.0).expect("a pulse");
            let damage = v * self.enemy();
            self.hits.push(Hit {
                t_us: t,
                what: What::Pulse,
                damage,
            });
        }
        let fuses: Vec<u64> = self
            .st
            .blast_fuses
            .iter()
            .filter(|f| f.t_expire_us == t)
            .map(|f| f.seq)
            .collect();
        for q in fuses {
            if let Some(f) = blast::expire(&mut self.st.blast_fuses, q) {
                let v = blast::host_hit(&self.ctx, blast::stack_value(&f.snap), 1.0) * self.enemy();
                self.hits.push(Hit {
                    t_us: t,
                    what: What::BlastHit,
                    damage: v,
                });
            }
        }
    }

    /// Lands the tick groups of the listed instances (ELE and GAS grouped per status at this time).
    fn land_groups(&mut self, due: &[(u64, u32)], t: i64, what: fn(StatusType) -> What) {
        let mut done = vec![false; due.len()];
        for i in 0..due.len() {
            if done[i] {
                continue;
            }
            let d0 = self.st.dots[due[i].1 as usize].expect("live");
            let mut members: Vec<u32> = vec![due[i].1];
            if matches!(d0.status, StatusType::ELE | StatusType::GAS) && !d0.magnetic_break {
                for (j, x) in due.iter().enumerate().skip(i + 1) {
                    let d = self.st.dots[x.1 as usize].expect("live");
                    if d.status == d0.status && !d.magnetic_break {
                        members.push(x.1);
                        done[j] = true;
                    }
                }
            }
            let value = if d0.magnetic_break {
                dot_inst_tick(&self.ctx, &d0)
            } else {
                let snaps: Vec<ProcSnapshot> = members
                    .iter()
                    .map(|k| self.st.dots[*k as usize].expect("live").snap)
                    .collect();
                group_tick(&self.ctx, d0.status, &snaps, 1.0)
            };
            let damage = value * self.enemy();
            self.hits.push(Hit {
                t_us: t,
                what: what(d0.status),
                damage,
            });
            for k in members {
                let d = self.st.dots[k as usize].as_mut().expect("live");
                d.next_tick += 1;
                if d.next_tick >= d.snap.ticks {
                    self.st.dots[k as usize] = None;
                }
            }
        }
    }

    fn p4(&mut self, shot: &Shot, i: usize, t: i64) {
        // (a) the shot's damage against σ_S.
        let n = count(&self.st);
        let cd = cold_cd(
            stacks(&self.st, StatusType::COL),
            self.st.frozen_until.is_some(),
        );
        if shot.direct > 0.0 {
            let damage = shot.direct * self.enemy();
            self.hits.push(Hit {
                t_us: t,
                what: What::Direct {
                    shot: i,
                    n,
                    cold_cd: cd,
                },
                damage,
            });
        } else {
            self.hits.push(Hit {
                t_us: t,
                what: What::Direct {
                    shot: i,
                    n,
                    cold_cd: cd,
                },
                damage: 0.0,
            });
        }
        // (b) the shot's procs.
        let cx = self.actx(t);
        for p in &shot.procs {
            for a in apply(&cx, &mut self.st, p, t, &mut self.seq) {
                if let Some(h) = a.blast_now {
                    let v = blast::host_hit(&self.ctx, h, 1.0) * self.enemy();
                    self.hits.push(Hit {
                        t_us: t,
                        what: What::BlastHit,
                        damage: v,
                    });
                }
                for f in &a.blast.detonated {
                    let v =
                        blast::host_hit(&self.ctx, blast::stack_value(&f.snap), 1.0) * self.enemy();
                    self.hits.push(Hit {
                        t_us: t,
                        what: What::BlastHit,
                        damage: v,
                    });
                }
            }
        }
        // (c) zero-delay ticks (ELE, GAS m = 0) against the state after (b).
        let mut due: Vec<(u64, u32)> = self
            .st
            .dots
            .iter()
            .enumerate()
            .filter_map(|(k, d)| {
                let d = d.as_ref()?;
                (!d.cancelled
                    && d.next_tick == 0
                    && d.snap.ticks > 0
                    && matches!(d.status, StatusType::ELE | StatusType::GAS)
                    && tick_time_us(&self.ctx, d.status, grid(d.snap.t_proc), 0) == t)
                    .then_some((d.seq, k as u32))
            })
            .collect();
        due.sort_unstable();
        self.land_groups(&due, t, What::Tick);
        // (d) DoT detonation.
        if shot.detonate {
            for (s, v) in detonate(&self.ctx, &mut self.st, t, 1.0) {
                let damage = v * self.enemy();
                self.hits.push(Hit {
                    t_us: t,
                    what: What::Detonation(s),
                    damage,
                });
            }
        }
    }

    fn total(&self, f: impl Fn(&What) -> bool) -> f64 {
        self.hits
            .iter()
            .filter(|h| f(&h.what))
            .map(|h| h.damage)
            .sum()
    }

    fn ticks_of(&self, s: StatusType) -> usize {
        self.hits.iter().filter(|h| h.what == What::Tick(s)).count()
    }
}

/// A proc of `s` at time `t` whose weapon-side tick is `tick` with the "+1" included (seed = tick/K − 1).
fn proc_with_tick(ctx: &StageCtx, s: StatusType, t: f64, tick: f64, sd: f64) -> ProcApply {
    let k = crate::status::rules::k_dot(ctx, s);
    let seed = if k > 0.0 { tick / k - 1.0 } else { 0.0 };
    proc_seed_snap(ctx, s, t, seed, sd, true)
}

fn proc_seed_snap(
    ctx: &StageCtx,
    s: StatusType,
    t: f64,
    seed: f64,
    sd: f64,
    plus_one: bool,
) -> ProcApply {
    let snap = ProcSnapshot {
        seed,
        elem_dot: 0.0,
        f_tick: 0.0,
        a_sd: 0.0,
        a_sd_type: 0.0,
        v_sd: 1.0,
        m_og: 1.0,
        t_proc: t,
        ticks: crate::status::rules::tick_count(sd),
        mbd: 0.0,
        plus_one,
    };
    ProcApply {
        status: s,
        anchor: Anchor::default(),
        source: AttackIdx(0),
        stacks: 1,
        duration: duration(ctx, s, sd),
        snap: crate::status::dot::is_damaging(s).then_some(snap),
    }
}

fn shot(t: f64, direct: f64, procs: Vec<ProcApply>) -> Shot {
    Shot {
        t,
        direct,
        procs,
        detonate: false,
    }
}

fn direct_of(sim: &Sim, i: usize) -> Hit {
    *sim.hits
        .iter()
        .find(|h| matches!(h.what, What::Direct { shot, .. } if shot == i))
        .expect("the shot's direct hit")
}

#[test]
fn tv_03_14_event_order_and_viral_timing() {
    // TV-03-14: A at 0 (100, Slash tick 35), B at 2.0 (100, Viral then Electricity tick 50), C at 8.0 (100).
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let mut sim = Sim::new(ctx);
    let shots = vec![
        shot(
            0.0,
            100.0,
            vec![proc_with_tick(&ctx, StatusType::SLA, 0.0, 35.0, 0.0)],
        ),
        shot(
            2.0,
            100.0,
            vec![
                proc_with_tick(&ctx, StatusType::VIR, 2.0, 0.0, 0.0),
                proc_with_tick(&ctx, StatusType::ELE, 2.0, 50.0, 0.0),
            ],
        ),
        shot(8.0, 100.0, vec![]),
    ];
    sim.run(&shots, 20.0);
    let sla: Vec<f64> = sim
        .hits
        .iter()
        .filter(|h| h.what == What::Tick(StatusType::SLA))
        .map(|h| h.damage)
        .collect();
    assert_eq!(sla.len(), 6);
    assert!(
        (sla[1] - 35.0).abs() < 1e-9,
        "the tick at t = 2 lands in P2 before B's procs"
    );
    assert!((sim.total(|w| *w == What::Tick(StatusType::SLA)) - 350.0).abs() < 1e-9);
    assert!((sim.total(|w| *w == What::Tick(StatusType::ELE)) - 600.0).abs() < 1e-9);
    assert!(
        (direct_of(&sim, 1).damage - 100.0).abs() < 1e-12,
        "B's own Viral is not applied yet"
    );
    assert!(
        (direct_of(&sim, 2).damage - 100.0).abs() < 1e-12,
        "Viral removed in P1 at 8.0"
    );
    let total: f64 = sim.hits.iter().map(|h| h.damage).sum();
    assert!((total - 1250.0).abs() < 1e-9);
    let n = |i| match direct_of(&sim, i).what {
        What::Direct { n, .. } => n,
        _ => unreachable!(),
    };
    assert_eq!((n(0), n(1), n(2)), (0, 1, 0));
}

#[test]
fn tv_03_15_cap_replacement_on_a_capped_enemy() {
    // TV-03-15: cap_SLA 4, Slash procs at 0.0 … 0.4 with tick 10: the proc at 0.4 replaces the one at 0.0 before any
    // of its ticks: 240 (uncapped 300); n_SLA never exceeds 4.
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    for (cap, total) in [(4u8, 240.0), (CAP_UNBOUNDED, 300.0)] {
        let mut sim = Sim::new(ctx);
        sim.caps[StatusType::SLA.index()] = cap;
        let shots: Vec<Shot> = (0..5)
            .map(|i| {
                let t = 0.1 * f64::from(i);
                shot(
                    t,
                    0.0,
                    vec![proc_with_tick(&ctx, StatusType::SLA, t, 10.0, 0.0)],
                )
            })
            .collect();
        sim.run(&shots, 20.0);
        assert!((sim.total(|w| *w == What::Tick(StatusType::SLA)) - total).abs() < 1e-9);
    }
}

#[test]
fn tv_03_16_and_03_27_frozen() {
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    // TV-03-16: Cold procs at 0.0 … 0.9 (SD 0): cold_cd 0.50 at 0.85 and for the shot at 0.9; 1.0 in (0.9, 3.9); a
    // proc at 2.0 discarded; 3 stacks at 3.9 expiring at 9.9: 0.20 in [3.9, 9.9); 0 from 9.9.
    let cold = |sd: f64, extra: &[f64], no_freeze: bool, probes: &[(f64, f64)]| {
        let mut shots: Vec<Shot> = (0..10)
            .map(|i| {
                let t = 0.1 * f64::from(i);
                shot(
                    t,
                    0.0,
                    vec![proc_with_tick(&ctx, StatusType::COL, t, 0.0, sd)],
                )
            })
            .collect();
        for t in extra {
            shots.push(shot(
                *t,
                0.0,
                vec![proc_with_tick(&ctx, StatusType::COL, *t, 0.0, sd)],
            ));
        }
        for (t, _) in probes {
            shots.push(shot(*t, 0.0, vec![]));
        }
        shots.sort_by(|a, b| a.t.total_cmp(&b.t));
        let mut sim = Sim::new(ctx);
        sim.no_freeze = no_freeze;
        sim.run(&shots, 30.0);
        for (t, want) in probes {
            let got = sim
                .hits
                .iter()
                .filter(|h| h.t_us == grid(*t))
                .find_map(|h| match h.what {
                    What::Direct { cold_cd, .. } => Some(cold_cd),
                    _ => None,
                })
                .expect("a probe shot");
            assert!(
                (got - want).abs() < 1e-12,
                "cold_cd at {t}: {got} vs {want}"
            );
        }
        sim
    };
    let sim = cold(
        0.0,
        &[2.0],
        false,
        &[(0.85, 0.50), (2.0, 1.0), (3.0, 1.0), (5.0, 0.2), (9.9, 0.0)],
    );
    assert!(sim.st.stacks[StatusType::COL.index()].is_empty());
    // The shot at 0.9 itself sees 0.50 (its own proc freezes in P4b).
    // TV-03-27 (a): SD 0.5: Frozen at 0.9 for 4.5 s, ending at 5.4; thaw stacks D 9.0 expiring at 14.4; cold_cd 1.0 in
    // (0.9, 5.4), 0.20 in [5.4, 14.4), then 0; a proc at 3.0 discarded.
    let mut shots: Vec<Shot> = (0..10)
        .map(|i| {
            let t = 0.1 * f64::from(i);
            shot(
                t,
                0.0,
                vec![proc_with_tick(&ctx, StatusType::COL, t, 0.0, 0.5)],
            )
        })
        .collect();
    shots.push(shot(1.0, 0.0, vec![]));
    let mut sim = Sim::new(ctx);
    sim.run(&shots, 1.0);
    assert_eq!(sim.st.frozen_until, Some(grid(0.9 + 4.5)));
    assert_eq!(sim.st.frozen_until.map(|t| t - grid(0.9)), Some(4_500_000));
    assert_eq!(sim.st.frozen_thaw_us, 9_000_000);
    let _ = cold(
        0.5,
        &[3.0],
        false,
        &[(2.0, 1.0), (6.0, 0.2), (14.3, 0.2), (14.4, 0.0)],
    );
    // TV-03-27 (b): no_freeze, SD 0.5: 10 stacks, 0.50 in (0.9, 9.0); the stacks expire at 9.0 … 9.9: 0.50 in
    // [9.0, 9.1) (9 stacks), 0.45 in [9.1, 9.2).
    let _ = cold(0.5, &[], true, &[(5.0, 0.5), (9.05, 0.5), (9.15, 0.45)]);
}

#[test]
fn tv_03_28_cap_drop_when_overguard_breaks() {
    // TV-03-28 last row: layered pass, overguard breaks at 0.55; Cold procs at 0.0 … 0.9: procs 1-4 insert, 5 and 6
    // replace the oldest (n = 4), from proc 7 the cap is 10: n_COL = 8 at 0.9, no Frozen; a hit at 0.95 sees 0.45.
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let mut sim = Sim::new(ctx);
    let mut og = sim.caps;
    og[StatusType::COL.index()] = 4;
    sim.caps_until = Some((grid(0.55), og));
    let mut shots: Vec<Shot> = (0..10)
        .map(|i| {
            let t = 0.1 * f64::from(i);
            shot(
                t,
                0.0,
                vec![proc_with_tick(&ctx, StatusType::COL, t, 0.0, 0.0)],
            )
        })
        .collect();
    shots.push(shot(0.95, 0.0, vec![]));
    sim.run(&shots, 0.95);
    assert_eq!(stacks(&sim.st, StatusType::COL), 8);
    assert!(sim.st.frozen_until.is_none());
    match direct_of(&sim, 10).what {
        What::Direct { cold_cd, .. } => assert!((cold_cd - 0.45).abs() < 1e-12),
        _ => unreachable!(),
    }
}

#[test]
fn tv_03_18_ticks_at_the_expiry_and_the_grid() {
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    // (a) Slash at 0, SD 0, tick 10: 6 ticks (the last at the expiry 6.0), 60; a shot at 6.0 sees n_SLA = 0.
    let mut sim = Sim::new(ctx);
    sim.run(
        &[
            shot(
                0.0,
                0.0,
                vec![proc_with_tick(&ctx, StatusType::SLA, 0.0, 10.0, 0.0)],
            ),
            shot(6.0, 0.0, vec![]),
        ],
        20.0,
    );
    assert_eq!(sim.ticks_of(StatusType::SLA), 6);
    assert!((sim.total(|w| *w == What::Tick(StatusType::SLA)) - 60.0).abs() < 1e-9);
    assert!(matches!(direct_of(&sim, 1).what, What::Direct { n: 0, .. }));
    // (b) Toxin at 0.3, SD 1.0: 12 ticks, 120; the last at 12,300,000 µs = the expiry.
    let mut sim = Sim::new(ctx);
    sim.run(
        &[shot(
            0.3,
            0.0,
            vec![proc_with_tick(&ctx, StatusType::TOX, 0.3, 10.0, 1.0)],
        )],
        30.0,
    );
    assert_eq!(sim.ticks_of(StatusType::TOX), 12);
    assert!((sim.total(|w| *w == What::Tick(StatusType::TOX)) - 120.0).abs() < 1e-9);
    let last = sim
        .hits
        .iter()
        .rev()
        .find(|h| h.what == What::Tick(StatusType::TOX))
        .unwrap();
    assert_eq!(last.t_us, 12_300_000);
    // (c) A Viral proc at t = 0 of a 10/s schedule (f64 sum of 1/10): the 61st fire time is 5.999999999999995, grid
    // 6,000,000 = the expiry: n_VIR = 0, direct 100.
    let mut t = 0.0_f64;
    let mut shots = vec![shot(
        0.0,
        100.0,
        vec![proc_with_tick(&ctx, StatusType::VIR, 0.0, 0.0, 0.0)],
    )];
    for _ in 0..60 {
        t += 1.0 / 10.0;
        shots.push(shot(t, 100.0, vec![]));
    }
    assert!(t < 6.0 && grid(t) == 6_000_000);
    let mut sim = Sim::new(ctx);
    sim.run(&shots, 10.0);
    assert!((direct_of(&sim, 60).damage - 100.0).abs() < 1e-12);
    assert!((direct_of(&sim, 59).damage - 200.0).abs() < 1e-12);
}

#[test]
fn tv_03_22_gas_replacement_cancels_ticks() {
    // TV-03-22: eleven Gas procs at 0.0 … 1.0 (S 40, X 0.5): every tick 20.5; the 11th replaces the first at 1.0
    // after its tick 1 (P2 before the shot's P4b): 62 ticks, 1271.0 (66 and 1353.0 without cancellation).
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let mut sim = Sim::new(ctx);
    let shots: Vec<Shot> = (0..11)
        .map(|i| {
            let t = 0.1 * f64::from(i);
            shot(
                t,
                0.0,
                vec![proc_seed_snap(&ctx, StatusType::GAS, t, 40.0, 0.0, true)],
            )
        })
        .collect();
    sim.run(&shots, 20.0);
    assert_eq!(sim.ticks_of(StatusType::GAS), 62);
    assert!(
        sim.hits
            .iter()
            .filter(|h| h.what == What::Tick(StatusType::GAS))
            .all(|h| (h.damage - 20.5).abs() < 1e-12)
    );
    assert!((sim.total(|w| *w == What::Tick(StatusType::GAS)) - 1271.0).abs() < 1e-9);
}

#[test]
fn tv_03_25_negative_status_duration() {
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    // (a) SD −1.0: SLA nullified (no instance, not in n); BLA (H 100) gives its host hit 30 at once.
    let mut sim = Sim::new(ctx);
    sim.run(
        &[
            shot(
                0.0,
                0.0,
                vec![
                    proc_seed_snap(&ctx, StatusType::SLA, 0.0, 100.0, -1.0, true),
                    proc_seed_snap(&ctx, StatusType::BLA, 0.0, 100.0, -1.0, false),
                ],
            ),
            shot(0.5, 0.0, vec![]),
        ],
        5.0,
    );
    let blast: Vec<&Hit> = sim
        .hits
        .iter()
        .filter(|h| h.what == What::BlastHit)
        .collect();
    assert_eq!(blast.len(), 1);
    assert_eq!(blast[0].t_us, 0);
    assert!((blast[0].damage - 30.0).abs() < 1e-12);
    assert!(matches!(direct_of(&sim, 1).what, What::Direct { n: 0, .. }));
    // (b) SD −0.9: the Slash instance lives [0, 0.6) with 0 ticks; a shot at 0.5 counts SLA, one at 0.6 does not;
    // the Blast fuse is 0.15 s: its host hit 30 lands in P2 at 150,000 µs.
    let mut sim = Sim::new(ctx);
    sim.run(
        &[
            shot(
                0.0,
                0.0,
                vec![
                    proc_seed_snap(&ctx, StatusType::SLA, 0.0, 100.0, -0.9, true),
                    proc_seed_snap(&ctx, StatusType::BLA, 0.0, 100.0, -0.9, false),
                ],
            ),
            shot(0.5, 0.0, vec![]),
            shot(0.6, 0.0, vec![]),
        ],
        5.0,
    );
    assert_eq!(sim.ticks_of(StatusType::SLA), 0);
    assert!(matches!(direct_of(&sim, 1).what, What::Direct { n: 1, .. }));
    assert!(matches!(direct_of(&sim, 2).what, What::Direct { n: 0, .. }));
    let blast = sim.hits.iter().find(|h| h.what == What::BlastHit).unwrap();
    assert_eq!(blast.t_us, 150_000);
    assert!((blast.damage - 30.0).abs() < 1e-12);
}

#[test]
fn tv_03_35_harmony_dot_detonation() {
    // TV-03-35: Slash (S 100, X 0.35) and Heat (S 100, X 0.5) at 0; ticks and pulses at 1, 2 (35.35, 50.5); a Harmony
    // heavy at 2.5: Slash 4 × 35.35 = 141.4, Heat 4 × 50.5 = 202.0; totals 212.1 and 303.0; the episode ends at 2.5
    // with k_h = 4, down-steps at 4.0, 5.5, 7.0, 8.5.
    let rules = mini_rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let mut sim = Sim::new(ctx);
    let mut harmony = shot(2.5, 0.0, vec![]);
    harmony.detonate = true;
    sim.run(
        &[
            shot(
                0.0,
                0.0,
                vec![
                    proc_seed_snap(&ctx, StatusType::SLA, 0.0, 100.0, 0.0, true),
                    proc_seed_snap(&ctx, StatusType::HEA, 0.0, 100.0, 0.0, true),
                ],
            ),
            harmony,
        ],
        2.5,
    );
    let det = |s| sim.total(|w| *w == What::Detonation(s));
    assert!((det(StatusType::SLA) - 141.4).abs() < 1e-9);
    assert!((det(StatusType::HEA) - 202.0).abs() < 1e-9);
    let sla = sim.total(|w| {
        matches!(
            w,
            What::Tick(StatusType::SLA) | What::Detonation(StatusType::SLA)
        )
    });
    let hea = sim.total(|w| matches!(w, What::Pulse | What::Detonation(StatusType::HEA)));
    assert!((sla - 212.1).abs() < 1e-9 && (hea - 303.0).abs() < 1e-9);
    assert!(!sim.st.heat.live);
    assert_eq!(sim.st.heat.strip, 4);
    let downs: Vec<i64> = sim.st.heat.strip_steps.iter().map(|s| s.0).collect();
    assert_eq!(downs, [4_000_000, 5_500_000, 7_000_000, 8_500_000]);
}

#[test]
fn tv_03_17_heat_episode_and_the_d027_compat() {
    // TV-03-17: Heat at 0 (S 100) and 2.5 (S 200), X 0.5: pulses 50.5, 50.5, 150.5 × 6: 1004; compat D-027 (own
    // timers) with a = 0: 6 × 50 + 6 × 100 = 900.
    let rules = mini_rules();
    for (flags, total) in [
        (CompatFlags::empty(), 1004.0),
        (
            CompatFlags::D027_HEAT_STACKING | CompatFlags::D025_DOT_1_ACCUMULATOR,
            900.0,
        ),
    ] {
        let ctx = StageCtx::new(&rules, flags);
        let mut sim = Sim::new(ctx);
        sim.run(
            &[
                shot(
                    0.0,
                    0.0,
                    vec![proc_seed_snap(&ctx, StatusType::HEA, 0.0, 100.0, 0.0, true)],
                ),
                shot(
                    2.5,
                    0.0,
                    vec![proc_seed_snap(&ctx, StatusType::HEA, 2.5, 200.0, 0.0, true)],
                ),
            ],
            30.0,
        );
        let got = sim.total(|w| matches!(w, What::Pulse | What::Tick(StatusType::HEA)));
        assert!((got - total).abs() < 1e-9, "{flags:?}: {got}");
    }
}
