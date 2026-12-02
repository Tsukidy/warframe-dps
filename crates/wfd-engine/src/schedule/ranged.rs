//! Ranged schedule generator (06 E-6.11): shots, reloads, bursts, DUPLEX, spool, Kohm, Peacemaker, beam ramp,
//! charge, gauge-gated uses (E-6.14a with T-42), volley groups (06 §6.8), children (E-6.23-E-6.25) and sniper decay
//! (E-6.16), with every time test on the grid of CD-14. Owner: T08a.
//!
//! One walker implements E-6.11 for both consumers: [`ranged_schedule`] records every shot, reload and child hit up
//! to the horizon, and [`steady_cycle`] walks magazines with an unbounded horizon until the state a magazine starts
//! from repeats (06 E-6.28), for the steady quantities of 06 §10 (EFR, N_mag, T_cyc, ρ and the means of 10.4).
//!
//! Compatibility profile (engine.md §10; one flag test per register row): D-075 and D-076 (charge weapons and bows:
//! the inspiration's rate 1/(CT + reload), only shot 0 pays the charge, the reload on top), D-078 (no beam ramp),
//! D-079 (no spool cadence; the Kohm pellet spool is kept, its inspiration form is unknown), D-601 (a spent Incarnon
//! form reloads with T_sw and keeps firing), D-602 (the 1/r lead also on no-delay weapons), D-608 (DUPLEX fired as
//! SEMI at the per-shot rate).

use smallvec::SmallVec;
use wfd_model::{AttackIdx, AttackRoles, CompatFlags, Trigger};

use crate::StageCtx;
use crate::error::EngineError;
use crate::resolve::ResolvedAttack;
use crate::resolve::firing::{
    FiringResolved, FirstMark, LingerInputs, MAX_CHILD_LINKS, MAX_TIMING_BUFFS, MAX_VOLLEY_MEMBERS,
    PeacemakerInputs, ReloadStyleInputs, ScheduleInputs, TimingSums, TimingTrigger, TimingValues,
};
use crate::schedule::segment::segments;
use crate::schedule::{
    ChildHits, CycleStats, MAX_SCHEDULE_EVENTS, ReloadRec, Schedule, ShotFlags, ShotRec, grid,
};
use crate::spec_constants::{
    ARITH_EPS, BEAM_RAMP_DECAY_DELAY, BEAM_RAMP_DECAY_TIME, KOHM_COST_DIVISOR, SECONDS_PER_MINUTE,
    SNIPER_COMBO_BASE, SNIPER_COMBO_MILESTONE, STEADY_MAX_MAGAZINES,
};

/// 06 E-6.11: the schedule of the firing attack `ra` (and its children) up to `horizon` = max(t_win, t_ttk_max).
/// Every input beyond the resolved timing values is in `ra.firing.sched` ([`crate::resolve::ScheduleInputs`]: timing
/// data and the 06 §5.9 buffs, reload style and lead, form, returning, volley, reload-triggered, spool, Kohm,
/// Peacemaker, sniper combo, flight time, child links); the roles and `ra.hit_fraction` complete them. A volley
/// group emits one shot record per member and pull (`VolleyInputs::attacks`, 06 E-6.14b). The caller has checked
/// `event_bound` (engine.md §15), so the generator never meets an unbounded schedule. T08a.
///
/// Records (06 §6.1): shots in time order, with the reload-triggered instances (06 §9.5) as shot records of their own
/// attack at each reload start (flag `last`, no cost); reloads with the reloaded fraction (Mag − max(0, a_left))/Mag;
/// child hits per parent shot and link, `count` = f(a) per parent instance and every hit time (delayed explosions and
/// lingering ticks, also past the horizon: the evaluators test them against t_win), for the shots of the firing
/// attack (or volley members) and for the reload-triggered instances ("their children follow 9.2-9.3"); sniper decay
/// times before each shot (none when the counter is not built, T-38 aiming off, or fixed by T-12); `cycle` from
/// [`steady_cycle`]. A shot of an out-of-range attack (06 §8.4) spends ammo and has no child (the reload-triggered
/// instances are projectiles, which have no range limit, so theirs are kept).
///
/// Attacks scheduled by another attack have an empty schedule (no records): a reload-triggered attack is scheduled
/// by its primary attack (`ScheduleInputs::on_reload`; [`reload_triggered_cycle`] gives its steady values from the
/// primary's), and a volley member other than the lead by the lead (06 E-6.14b "one schedule for the group"; its
/// `cycle` is the group's per-member rate). An evaluation unit holds the lead, and a member reported on its own
/// (CD-12) is the share of the lead's records whose `attack` is that member.
pub fn ranged_schedule(ctx: &StageCtx, ra: &ResolvedAttack, horizon: f64) -> Schedule {
    schedule_firing(ctx, ra.attack, ra.roles, &ra.firing, horizon)
}

/// [`ranged_schedule`] on the parts of a resolved attack it reads: the attack, its roles and its firing stats.
pub(crate) fn schedule_firing(
    ctx: &StageCtx,
    attack: AttackIdx,
    roles: AttackRoles,
    f: &FiringResolved,
    horizon: f64,
) -> Schedule {
    let mut out = Schedule::default();
    if roles.contains(AttackRoles::RELOAD_TRIGGERED) {
        return out;
    }
    if !scheduled_by_itself(attack, &f.sched) {
        out.cycle = steady_cycle(ctx, attack, roles, f).cycle;
        return out;
    }
    let h = grid(horizon);
    if f.gauge_gated {
        out.shots = gauge_shots(attack, f, h);
    } else {
        let mut sink = ScheduleSink::default();
        let mut walk = Walk::new(ctx, attack, roles, f);
        walk.run(h, &mut sink);
        out.shots = sink.shots;
        out.reloads = sink.reloads;
    }
    out.children = child_hits(&out.shots, &f.sched);
    out.sniper_decay = sniper_decays(&out.shots, attack, &f.sched);
    out.segments = SmallVec::from_vec(segments(&out.shots));
    out.cycle = steady_cycle(ctx, attack, roles, f).cycle;
    out
}

/// The steady quantities of one firing attack (06 §10): [`CycleStats`] and the steady means of 06 §10.4. Addition of
/// T08a (CONTRACTS.md "T08a").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteadyCycle {
    /// EFR (E-6.26), N_mag (E-6.27, the walked mean), ρ (E-6.29), T_mag and T_rel (E-6.28).
    pub cycle: CycleStats,
    /// The means of 06 §10.4 over the steady magazines.
    pub means: SteadyMeans,
}

/// The schedule-driven steady means of 06 §10.4 (`dps_sustained`; `dps_burst` uses 1 for the ramp and the pellets).
/// The sniper-combo mean η_snp needs the pellet distribution and is the EV evaluator's (E-6.16a). Addition of T08a.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteadyMeans {
    /// η_rmp: mean beam ramp level L over the ticks of the steady magazines (E-6.15; 1 without a ramp).
    pub ramp: f64,
    /// η_pel: mean of n_k / P_max over the shots of the steady magazines (E-6.18, Kohm family; 1 otherwise).
    pub pellets: f64,
    /// First shots per magazine / N_mag (η_1st = 1 + b_first·this, b_first from 04).
    pub first: f64,
    /// Last shots per magazine / N_mag (η_last = 1 + b_last·this).
    pub last: f64,
    /// Steady Peacemaker damage factor M_pm = 1 + step·max_bursts (E-6.19: 2.5); 1 without Peacemaker.
    pub peacemaker: f64,
}

/// 06 §10: EFR (E-6.26), N_mag (E-6.27), T_cyc, T_mag and T_rel (E-6.28), ρ (E-6.29) and the steady means of 06
/// §10.4 of the firing attack `attack` with roles `roles` and firing stats `f`. Magazine-fed attacks walk E-6.11 with
/// an unbounded horizon until the state a magazine starts from (ammo, magazine size, beam-ramp state, remaining time
/// of the 06 §5.9 timing buffs) equals that of an earlier magazine, or 10,000 magazines have been simulated, and
/// average over the repeating magazines (the walked steady magazine of spool and Kohm attacks, magazine 2 onward for
/// a beam ramp, the floor/ceil alternation of ammo debt). Infinite-ammo attacks, returning projectiles, Incarnon
/// forms (one activation; T-39 adds the two switches) and gauge-gated attacks (no steady metrics: all zero) use their
/// rows of E-6.26-E-6.29. Addition of T08a (CONTRACTS.md "T08a").
pub fn steady_cycle(
    ctx: &StageCtx,
    attack: AttackIdx,
    roles: AttackRoles,
    f: &FiringResolved,
) -> SteadyCycle {
    let s = &f.sched;
    let tv = s.timing.eval(&TimingSums::default(), s.form.is_some());
    let class = class_of(ctx.compat, f.trigger);
    let mut means = SteadyMeans {
        ramp: 1.0,
        pellets: 1.0,
        first: 0.0,
        last: 0.0,
        peacemaker: s
            .peacemaker
            .map_or(1.0, |p| 1.0 + p.step * f64::from(p.max_bursts)),
    };
    if f.gauge_gated || roles.contains(AttackRoles::RELOAD_TRIGGERED) {
        return SteadyCycle {
            cycle: CycleStats::default(),
            means,
        };
    }
    if let Some(t) = s.t_ret {
        return SteadyCycle {
            cycle: CycleStats {
                efr: 1.0 / t,
                shots_per_mag: 1.0,
                duty: 1.0,
                t_mag: t,
                t_rel: 0.0,
                t_loop: 0.0,
            },
            means,
        };
    }
    if s.cost_factor <= 0.0 {
        // Infinite-ammo state: no magazine end, ρ = 1 (E-6.29). The walk fires a MAG_BURST as bursts of the shots a
        // full magazine pays (Decision, CONTRACTS.md "T08a" R3), so BC is that count, not N_mag = ∞; with no magazine
        // end a bow has no nock reload (E-6.11 with c = 0), so its EFR is its class rate, the walk's cadence
        // (CONTRACTS.md "T08a" R6), except under D-075, whose walk spaces shots by CT + T_rel.
        means.first = if s.first_mark == FirstMark::EveryShot {
            1.0
        } else {
            0.0
        };
        let n_burst = f64::from(full_magazine_burst(
            tv.magazine,
            s.timing.cost0 * (1.0 - tv.ammo_eff),
        ));
        let nock =
            s.bow && class == Class::Charge && ctx.compat.contains(CompatFlags::D075_BOW_CYCLE);
        return SteadyCycle {
            cycle: CycleStats {
                efr: class_efr(class, s, f, &tv, n_burst, nock),
                shots_per_mag: f64::INFINITY,
                duty: 1.0,
                t_mag: f64::INFINITY,
                t_rel: 0.0,
                t_loop: 0.0,
            },
            means,
        };
    }
    let refill = ctx
        .compat
        .contains(CompatFlags::D601_INCARNON_FORM_MAGAZINE);
    if let (Some(form), false) = (s.form, refill) {
        // 06 E-6.14: one activation from a full form magazine.
        let mut sink = SteadySink::new(s);
        let mut walk = Walk::new(ctx, attack, roles, f);
        sink.starts.push(walk.start_state());
        walk.run(i64::MAX, &mut sink);
        let st = sink.cur;
        let n = f64::from(st.pulls);
        means.ramp = mean(st.ramp_sum, st.pulls);
        means.pellets = mean(st.pellet_sum, st.pulls);
        means.last = mean(f64::from(st.last), st.pulls);
        means.first = 0.0;
        let efr = class_efr(class, s, f, &tv, n, true);
        let t_form = n / efr;
        let (duty, t_rel) = if form.switch_counted {
            let sw = 2.0 * form.t_sw;
            (t_form / (t_form + sw), sw)
        } else {
            (1.0, 0.0)
        };
        return SteadyCycle {
            cycle: CycleStats {
                efr,
                shots_per_mag: n,
                duty,
                t_mag: t_form,
                t_rel,
                t_loop: 0.0,
            },
            means,
        };
    }
    let mut sink = SteadySink::new(s);
    let mut walk = Walk::new(ctx, attack, roles, f);
    sink.starts.push(walk.start_state());
    walk.run(i64::MAX, &mut sink);
    let (k, e) = sink.cycle.unwrap_or((0, sink.mags.len()));
    let cyc = &sink.mags[k..e];
    let mut tot = MagStats::default();
    for m in cyc {
        tot.pulls += m.pulls;
        tot.first += m.first;
        tot.last += m.last;
        tot.ramp_sum += m.ramp_sum;
        tot.pellet_sum += m.pellet_sum;
        tot.t_rel += m.t_rel;
        tot.end += m.end - m.start;
    }
    let n_mags = cyc.len().max(1) as f64;
    let n = f64::from(tot.pulls) / n_mags;
    let t_cyc = tot.end / n_mags;
    let t_rel = tot.t_rel / n_mags;
    means.ramp = mean(tot.ramp_sum, tot.pulls);
    means.pellets = mean(tot.pellet_sum, tot.pulls);
    means.first = mean(f64::from(tot.first), tot.pulls);
    means.last = mean(f64::from(tot.last), tot.pulls);
    let efr = class_efr(class, s, f, &tv, n, true);
    // E-6.29; bows carry the reload in EFR (ρ = 1).
    let duty = if s.bow { 1.0 } else { n / (efr * t_cyc) };
    SteadyCycle {
        cycle: CycleStats {
            efr,
            shots_per_mag: n,
            duty,
            t_mag: t_cyc - t_rel,
            t_rel,
            t_loop: 0.0,
        },
        means,
    }
}

/// 06 §9.5, E-6.26-E-6.29: the steady values of a reload-triggered attack from its primary attack's: one instance per
/// magazine cycle, EFR = 1/T_cyc(primary), N_mag = 1, ρ = 1. Addition of T08a.
pub fn reload_triggered_cycle(primary: &CycleStats) -> CycleStats {
    let t_cyc = primary.t_mag + primary.t_rel;
    CycleStats {
        efr: 1.0 / t_cyc,
        shots_per_mag: 1.0,
        duty: 1.0,
        t_mag: t_cyc,
        t_rel: 0.0,
        t_loop: 0.0,
    }
}

/// 06 E-6.16: M_snp(c) = 1 below C_min, else 1.5 + 0.5·m* with m* = max{ m ≥ 0 : C_min·3^m ≤ c } (integer
/// arithmetic). Addition of T08a.
pub fn sniper_combo_mult(count: u64, c_min: u32) -> f64 {
    let min = u64::from(c_min);
    if min == 0 || count < min {
        return 1.0;
    }
    let mut m = 0u32;
    let mut level = min;
    while let Some(next) = level.checked_mul(SNIPER_COMBO_MILESTONE) {
        if next > count {
            break;
        }
        level = next;
        m += 1;
    }
    SNIPER_COMBO_BASE + 0.5 * f64::from(m)
}

/// 06 E-6.19: the Peacemaker damage factor M_pm = 1 + step·min(b_pm, max_bursts) of burst b_pm (the shot's
/// `peacemaker_burst`). Addition of T08a.
pub fn peacemaker_mult(b_pm: u32, pm: &PeacemakerInputs) -> f64 {
    1.0 + pm.step * f64::from(b_pm.min(u32::from(pm.max_bursts)))
}

/// engine.md §15, 06 E-6.11: the event bound of a ranged attack (shots × (1 + child hit times) + reloads,
/// reload-triggered instances and sniper decays up to `horizon`), from the fastest timing any set of the attack's
/// 06 §5.9 buffs can reach, valid in the game and the compatibility profile. The within-magazine spacing must be
/// positive (an infinite rate with no charge, burst delay or other spacing is too long); a magazine burst or an
/// Incarnon form is also bounded by its magazine. An attack scheduled by another one (a reload-triggered attack, a
/// volley member other than the lead) holds no events.
pub(crate) fn ranged_event_bound(ra: &ResolvedAttack, horizon: f64) -> Result<u64, EngineError> {
    firing_event_bound(ra.attack, ra.roles, &ra.firing, horizon)
}

/// [`ranged_event_bound`] on the attack, its roles and its firing stats.
pub(crate) fn firing_event_bound(
    attack: AttackIdx,
    roles: AttackRoles,
    f: &FiringResolved,
    horizon: f64,
) -> Result<u64, EngineError> {
    let s = &f.sched;
    let too_long = |n: f64| EngineError::ScheduleTooLong { shots: saturate(n) };
    if roles.contains(AttackRoles::RELOAD_TRIGGERED) || !scheduled_by_itself(attack, s) {
        return Ok(0);
    }
    if horizon.is_nan() || horizon.is_infinite() {
        return Err(too_long(f64::INFINITY));
    }
    let h = horizon.max(0.0);
    let form = s.form.is_some();
    let mut add = TimingSums::default();
    for b in &s.timing_buffs[..usize::from(s.n_timing_buffs).min(MAX_TIMING_BUFFS)] {
        add = add.plus(&b.add.positive());
    }
    let tv = s.timing.eval(&add, form);
    let per_time = |unit: f64, per: f64| -> f64 {
        if unit > 0.0 {
            ((h / unit).floor() + 1.0) * per
        } else {
            f64::INFINITY
        }
    };
    // Magazine-limited bound: shots per magazine × magazines (each reload takes at least `t_rel_min`).
    let keep = (1.0 - tv.ammo_eff) * s.cost_factor;
    let c_min = if roles.contains(AttackRoles::WHOLE_MAGAZINE) {
        tv.magazine * s.cost_factor
    } else if let Some(v) = &s.volley {
        v.cost_per_pull * keep
    } else if s.kohm_max_pellets > 0 {
        keep
    } else {
        s.timing.cost0 * keep
    };
    let per_mag = if c_min > 0.0 && tv.magazine.is_finite() {
        (tv.magazine / c_min).floor() + 2.0
    } else {
        f64::INFINITY
    };
    let style = s.reload.style;
    let t_rel_min = style
        .reload_time(tv.magazine, false, tv.magazine, tv.reload_speed)
        .min(style.reload_time(tv.magazine, true, tv.magazine, tv.reload_speed));
    // An Incarnon form fires one magazine (the D-601 compat profile refills it after T_sw).
    let t_sw = s.form.map_or(0.0, |fi| fi.t_sw);
    let by_mag = if form && t_sw > 0.0 {
        per_mag * ((h / t_sw).floor() + 1.0)
    } else if form {
        per_mag
    } else if t_rel_min > 0.0 {
        per_mag * ((h / t_rel_min).floor() + 1.0)
    } else {
        f64::INFINITY
    };
    let pulls = if f.gauge_gated {
        let u = f.gauge_uses_per_min;
        if u > 0.0 {
            (h * u / SECONDS_PER_MINUTE).floor() + 1.0
        } else {
            1.0
        }
    } else if let Some(t) = s.t_ret {
        per_time(t, 1.0)
    } else {
        let by_time = match class_of(CompatFlags::empty(), f.trigger) {
            Class::Constant => per_time(inv(tv.fire_rate_trig), 1.0),
            Class::Duplex => per_time(inv(tv.fire_rate_trig), 2.0),
            Class::Burst => {
                let bc = f64::from(f.burst_count.max(1));
                per_time(inv(tv.fire_rate) + (bc - 1.0) * tv.burst_delay, bc)
            }
            Class::MagBurst => {
                // In an infinite-ammo state each burst is at most the shots a full magazine pays, and bursts are at
                // least 1/FR apart (no magazine end bounds them).
                let bursts = if s.cost_factor <= 0.0 {
                    let n = full_magazine_burst(tv.magazine, s.timing.cost0 * (1.0 - tv.ammo_eff));
                    per_time(inv(tv.fire_rate), f64::from(n))
                } else {
                    f64::INFINITY
                };
                per_time(tv.burst_delay, 1.0).min(by_mag).min(bursts)
            }
            // D-075 / D-076 space charge shots by CT + T_rel instead of CT + 1/FR: the smaller spacing bounds both.
            Class::Charge => {
                let compat_gap = if t_rel_min > 0.0 {
                    t_rel_min
                } else {
                    f64::INFINITY
                };
                per_time(tv.charge_time + inv(tv.fire_rate).min(compat_gap), 1.0)
            }
        };
        if form { by_time.min(by_mag) } else { by_time }
    };
    let members = s.volley.map_or(1.0, |v| f64::from(v.members.max(1)));
    // Child records and hit times per pull (06 E-6.24, E-6.25; grandchildren per instance of their parent link). The
    // links of the reload-triggered attacks count per pull too: there is at most one reload, hence one triggered
    // instance, per pull.
    let mut link_times = [0.0f64; MAX_CHILD_LINKS];
    let mut per_pull_children = 0.0;
    let n = usize::from(s.n_children).min(MAX_CHILD_LINKS);
    for (i, l) in s.children[..n].iter().enumerate() {
        if s.out_of_range && !is_triggered_root(l.root, s) {
            continue;
        }
        let base = l.parent.map_or(1.0, |p| {
            link_times.get(usize::from(p)).copied().unwrap_or(0.0)
        });
        let t = base
            * l.lingering
                .map_or(1.0, |li| f64::from(lingering_ticks(&li)));
        link_times[i] = t;
        per_pull_children += 1.0 + t;
    }
    let decays = match s.sniper {
        Some(sn) if sn.reset > 0.0 => (h + s.flight_time) / sn.reset + 1.0,
        _ => 0.0,
    };
    let total = pulls * (members + per_pull_children + 2.0) + decays;
    if total.is_nan() || total > MAX_SCHEDULE_EVENTS as f64 {
        return Err(too_long(total));
    }
    Ok(saturate(total))
}

/// `n` rounded up to an event count, saturating at `u64::MAX`.
fn saturate(n: f64) -> u64 {
    if n.is_nan() || n >= u64::MAX as f64 {
        u64::MAX
    } else {
        n.ceil().max(0.0) as u64
    }
}

/// 1/r with 1/∞ = 0 (06 E-6.11) and 1/0 = ∞.
fn inv(r: f64) -> f64 {
    if r.is_infinite() {
        0.0
    } else if r > 0.0 {
        1.0 / r
    } else {
        f64::INFINITY
    }
}

/// x / n, or 1 without samples.
fn mean(x: f64, n: u32) -> f64 {
    if n == 0 { 1.0 } else { x / f64::from(n) }
}

/// 06 E-6.8: `can_fire(a, c) = (c = 0) or (a > 1e-9 and ceil(a − 1e-9) ≥ c − 1e-9)`.
fn can_fire(a: f64, c: f64) -> bool {
    c <= 0.0 || (a > ARITH_EPS && (a - ARITH_EPS).ceil() >= c - ARITH_EPS)
}

/// The shots a magazine of `a` rounds pays at cost `c`, E-6.8 applied repeatedly (06 E-6.11 BC_cur of a MAG_BURST),
/// at least 1; 1 for an infinite magazine or a zero cost.
fn full_magazine_burst(a: f64, c: f64) -> u32 {
    if c <= 0.0 || !a.is_finite() {
        return 1;
    }
    let mut n = 0u32;
    let mut x = a;
    while can_fire(x, c) && n < u32::MAX {
        x -= c;
        n += 1;
    }
    n.max(1)
}

/// Whether `attack` holds its own schedule: every firing attack except a volley member other than the lead (06
/// E-6.14b, scheduled by the lead). Reload-triggered attacks are tested by their role.
fn scheduled_by_itself(attack: AttackIdx, s: &ScheduleInputs) -> bool {
    s.volley.is_none_or(|v| v.lead == attack)
}

/// Whether `root` is one of the reload-triggered attacks this schedule fires (06 §9.5).
fn is_triggered_root(root: AttackIdx, s: &ScheduleInputs) -> bool {
    s.on_reload.from_empty == Some(root) || s.on_reload.partial == Some(root)
}

/// 06 E-6.25: m = 0 .. ceil(D_e·FR_child) − 1 (the 1e-9 guard keeps a product such as 2.0000000000000004 at 2).
fn lingering_ticks(l: &LingerInputs) -> u32 {
    let n = (l.duration * l.rate - ARITH_EPS).ceil();
    if n > 0.0 {
        n.min(f64::from(u32::MAX)) as u32
    } else {
        0
    }
}

/// The trigger classes of 06 E-6.12 that time a cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// AUTO, SEMI (incl. Active), HELD, SPOOL: constant rate (the spool and Peacemaker rates on top).
    Constant,
    /// DUPLEX: press and release shot per sequence.
    Duplex,
    /// BURST (incl. Auto-Burst).
    Burst,
    /// MAG_BURST: one burst per magazine.
    MagBurst,
    /// CHARGE (incl. bows and Lanka).
    Charge,
}

fn class_of(compat: CompatFlags, trigger: Trigger) -> Class {
    match trigger {
        // D-608: the inspiration fires DUPLEX at the per-shot rate, as SEMI.
        Trigger::Duplex if !compat.contains(CompatFlags::D608_DUPLEX_CADENCE) => Class::Duplex,
        Trigger::Burst | Trigger::AutoBurst => Class::Burst,
        Trigger::MagBurst => Class::MagBurst,
        Trigger::Charge => Class::Charge,
        _ => Class::Constant,
    }
}

/// 06 E-6.26: EFR of the class (`n_mag` = the BC of a MAG_BURST: N_mag, or in an infinite-ammo state the shots a
/// full magazine pays). `nock`: a bow's cycle holds its nock reload, EFR = 1/(CT + T_rel) (false in an infinite-ammo
/// state, whose walk has no reload; CONTRACTS.md "T08a" R6).
fn class_efr(
    class: Class,
    s: &ScheduleInputs,
    f: &FiringResolved,
    tv: &TimingValues,
    n_mag: f64,
    nock: bool,
) -> f64 {
    if s.bow && nock {
        return 1.0 / (tv.charge_time + f.reload_time);
    }
    if s.peacemaker.is_some() {
        return tv.fire_rate;
    }
    match class {
        Class::Constant => tv.fire_rate_trig,
        Class::Duplex => 2.0 * tv.fire_rate_trig,
        Class::Burst => {
            let bc = f64::from(f.burst_count.max(1));
            bc / (inv(tv.fire_rate) + (bc - 1.0) * tv.burst_delay)
        }
        Class::MagBurst => n_mag / (inv(tv.fire_rate) + (n_mag - 1.0) * tv.burst_delay),
        Class::Charge => 1.0 / (tv.charge_time + inv(tv.fire_rate)),
    }
}

/// What a walk reports to its consumer.
trait Sink {
    /// One record of a pull (`member` = the volley member, 0 outside a volley).
    fn shot(&mut self, rec: ShotRec, member: u8);
    /// The last pull ended its magazine (06 E-6.13 `last`).
    fn mark_last(&mut self);
    /// A reload, with the reload-triggered instance fired at its start (06 §9.5); `next` is the state the next
    /// magazine starts from. Returns false to stop the walk.
    fn reload(&mut self, rec: ReloadRec, triggered: Option<ShotRec>, next: &StartState) -> bool;
}

/// The state a magazine starts from (06 E-6.28 repetition test).
#[derive(Debug, Clone, Copy, PartialEq)]
struct StartState {
    /// Ammo in the magazine.
    a: f64,
    /// Mag of the magazine.
    mag: f64,
    /// Beam ramp: level after the previous tick, its hitting interval (grid) and its hit time relative to the
    /// magazine start (grid); `None` = fresh target.
    ramp: Option<(f64, i64, i64)>,
    /// Remaining time (grid) of each active timing buff relative to the magazine start; `i64::MAX` = until the
    /// magazine ends.
    buffs: [Option<i64>; MAX_TIMING_BUFFS],
}

impl StartState {
    fn same(&self, o: &StartState) -> bool {
        let ramp = match (self.ramp, o.ramp) {
            (None, None) => true,
            (Some((l, len, t)), Some((l2, len2, t2))) => {
                (l - l2).abs() <= ARITH_EPS && len == len2 && t == t2
            }
            _ => false,
        };
        // 06 E-6.28: the post-reload ammo repeats within 1e-9.
        (self.a - o.a).abs() <= ARITH_EPS
            && (self.mag - o.mag).abs() <= ARITH_EPS
            && ramp
            && self.buffs == o.buffs
    }
}

/// The E-6.11 walker of one firing attack.
struct Walk<'a> {
    attack: AttackIdx,
    f: &'a FiringResolved,
    s: &'a ScheduleInputs,
    class: Class,
    form: bool,
    whole_mag: bool,
    /// HELD: `last` is never set (06 E-6.13).
    held: bool,
    ramp_on: bool,
    spool_on: bool,
    /// D-075 / D-076.
    compat_charge: bool,
    /// D-602.
    compat_lead: bool,
    /// D-601.
    form_refill: bool,
    regenerate: bool,
    static_tv: TimingValues,
    tau: f64,
    a: f64,
    mag: f64,
    k: u32,
    j: u32,
    bc_cur: u32,
    mag_no: u32,
    mag_index: u32,
    shot_no: u32,
    burst_no: u32,
    reload_no: u32,
    triggered_no: [u32; 2],
    after_reload: bool,
    fresh: bool,
    mag_start: f64,
    buff_start: [Option<f64>; MAX_TIMING_BUFFS],
    ramp_level: f64,
    /// (hit time of the previous tick, length of its hitting interval 1/r).
    ramp_prev: Option<(f64, f64)>,
}

impl<'a> Walk<'a> {
    fn new(ctx: &StageCtx, attack: AttackIdx, roles: AttackRoles, f: &'a FiringResolved) -> Self {
        let s = &f.sched;
        let compat = ctx.compat;
        let form = s.form.is_some();
        let class = class_of(compat, f.trigger);
        let held = f.trigger == Trigger::Held;
        let static_tv = s.timing.eval(&TimingSums::default(), form);
        let compat_charge = class == Class::Charge
            && compat.contains(if s.bow {
                CompatFlags::D075_BOW_CYCLE
            } else {
                CompatFlags::D076_CHARGE_WEAPONS
            });
        let tau0 = match s.form {
            Some(fi) if fi.switch_counted => fi.t_sw,
            _ => 0.0,
        };
        let mut w = Walk {
            attack,
            f,
            s,
            class,
            form,
            // An infinite-ammo state spends nothing, so its shot never ends the magazine.
            whole_mag: roles.contains(AttackRoles::WHOLE_MAGAZINE) && s.cost_factor > 0.0,
            held,
            ramp_on: held
                && f.ramp_time > 0.0
                && s.ramp_start < 1.0
                && !compat.contains(CompatFlags::D078_BEAM_DAMAGE_RAMP),
            spool_on: !compat.contains(CompatFlags::D079_SPOOL_UP),
            compat_charge,
            compat_lead: compat.contains(CompatFlags::D602_RELOAD_LEAD_NO_DELAY),
            form_refill: form && compat.contains(CompatFlags::D601_INCARNON_FORM_MAGAZINE),
            regenerate: matches!(s.reload.style, ReloadStyleInputs::Regenerate { .. }),
            static_tv,
            tau: tau0,
            a: 0.0,
            mag: 0.0,
            k: 0,
            j: 0,
            bc_cur: u32::from(f.burst_count.max(1)),
            mag_no: 1,
            mag_index: 0,
            shot_no: 0,
            burst_no: 0,
            reload_no: 0,
            triggered_no: [0; 2],
            after_reload: false,
            fresh: true,
            mag_start: tau0,
            buff_start: [None; MAX_TIMING_BUFFS],
            ramp_level: s.ramp_start,
            ramp_prev: None,
        };
        // 06 §5.9: Mag uses the buffs active at t = 0.
        w.mag = w.timing_at(tau0).magazine;
        w.a = w.mag;
        w
    }

    fn n_buffs(&self) -> usize {
        usize::from(self.s.n_timing_buffs).min(MAX_TIMING_BUFFS)
    }

    fn buff_active(&self, i: usize, t: i64) -> bool {
        let Some(st) = self.buff_start[i] else {
            return false;
        };
        let dur = self.s.timing_buffs[i].duration;
        grid(st) <= t && (dur.is_infinite() || t < grid(st + dur))
    }

    /// 06 §5.9: the timing stats with the buffs active at `t` (on from their trigger for their duration, [start,
    /// start + D) on the grid; a Decision, UNVERIFIED).
    fn timing_at(&self, t: f64) -> TimingValues {
        let n = self.n_buffs();
        if n == 0 {
            return self.static_tv;
        }
        let tg = grid(t);
        let mut add = TimingSums::default();
        for i in 0..n {
            if self.buff_active(i, tg) {
                add = add.plus(&self.s.timing_buffs[i].add);
            }
        }
        self.s.timing.eval(&add, self.form)
    }

    fn trigger(&mut self, trig: TimingTrigger, t: f64) {
        for i in 0..self.n_buffs() {
            if self.s.timing_buffs[i].trigger == trig {
                self.buff_start[i] = Some(t);
            }
        }
    }

    /// Buffs with an infinite duration last until their magazine ends: cleared at the reload start.
    fn end_magazine_buffs(&mut self, t: f64) {
        let tg = grid(t);
        for i in 0..self.n_buffs() {
            if self.s.timing_buffs[i].duration.is_infinite()
                && self.buff_start[i].is_some_and(|st| grid(st) < tg)
            {
                self.buff_start[i] = None;
            }
        }
    }

    /// The cost of a shot fired with timing `tv` at spool index `k` (06 E-6.7, E-6.18, E-6.14b, 6.4). A whole-magazine
    /// shot costs the magazine it starts from (c = a = Mag) times the expected cost factor of 06 §5.9: with an
    /// infinite-ammo uptime 0 < u < 1, Mag·(1 − u), so the magazine ends by E-6.8 after about 1/(1 − u) shots
    /// (Decision, UNVERIFIED; CONTRACTS.md "T08a" R3).
    fn cost(&self, tv: &TimingValues, k: u32) -> f64 {
        let cf = self.s.cost_factor;
        if self.s.t_ret.is_some() || cf <= 0.0 {
            return 0.0;
        }
        if self.whole_mag {
            return self.mag * cf;
        }
        let keep = (1.0 - tv.ammo_eff) * cf;
        if self.s.kohm_max_pellets > 0 {
            return (self.pellets(k) / KOHM_COST_DIVISOR).max(1.0) * keep;
        }
        if let Some(v) = &self.s.volley {
            return v.cost_per_pull * keep;
        }
        self.s.timing.cost0 * keep
    }

    /// 06 E-6.18: n_k = min(P_max, 1 + k); 1 outside the Kohm family.
    fn pellets(&self, k: u32) -> f64 {
        let p = self.s.kohm_max_pellets;
        if p == 0 {
            1.0
        } else {
            f64::from(k.saturating_add(1).min(u32::from(p)))
        }
    }

    /// 06 E-6.11: BC_cur of a magazine burst, the shots the magazine can pay now (E-6.8 repeatedly). In an
    /// infinite-ammo state the burst is the shots a full magazine pays at the unmodified cost (Decision).
    fn affordable(&self, c: f64, tv: &TimingValues) -> u32 {
        if c > 0.0 {
            full_magazine_burst(self.a, c)
        } else {
            full_magazine_burst(self.mag, self.s.timing.cost0 * (1.0 - tv.ammo_eff))
        }
    }

    /// The rate after a shot fired at `s` (06 E-6.11): FR_trig, the between-burst rate FR, the spool rate r_k
    /// (E-6.17), the Peacemaker rate (E-6.19).
    fn rate(&self, tv: &TimingValues, s: f64) -> f64 {
        let base = match self.class {
            Class::Constant | Class::Duplex => tv.fire_rate_trig,
            Class::Burst | Class::MagBurst | Class::Charge => tv.fire_rate,
        };
        if let (Some(sp), true) = (self.s.spool, self.spool_on) {
            return base * (sp.start + f64::from(self.k) * sp.step).min(1.0);
        }
        if let Some(pm) = self.s.peacemaker {
            let x = if pm.ramp_time > 0.0 {
                (s / pm.ramp_time).min(1.0)
            } else {
                1.0
            };
            return base * (pm.ramp_start + (1.0 - pm.ramp_start) * x);
        }
        base
    }

    /// 06 E-6.15: the ramp level of the tick hitting at `h`, whose hitting interval lasts 1/r.
    fn ramp(&mut self, h: f64, r: f64) -> f64 {
        if !self.ramp_on {
            return 1.0;
        }
        let s0 = self.s.ramp_start;
        let level = match self.ramp_prev {
            None => s0,
            Some((ph, len)) => {
                let rise = (1.0 - s0) / self.f.ramp_time;
                let hitting = (h - ph).min(len).max(0.0);
                let mut l = (self.ramp_level + rise * hitting).min(1.0);
                let idle = h - (ph + len);
                if idle > 0.0 {
                    let decay = (idle - BEAM_RAMP_DECAY_DELAY).max(0.0) / BEAM_RAMP_DECAY_TIME;
                    l = (l - (1.0 - s0) * decay).max(s0);
                }
                l
            }
        };
        self.ramp_level = level;
        self.ramp_prev = Some((h, inv(r)));
        level
    }

    /// 06 E-6.13 `first`: the HUD counter after the shot is Mag − 1 (or the attack's exception).
    fn is_first(&self) -> bool {
        match self.s.first_mark {
            FirstMark::Never => false,
            FirstMark::EveryShot => true,
            FirstMark::Hud => {
                self.mag.is_finite() && {
                    let hud = (self.a - ARITH_EPS).ceil().max(0.0);
                    (hud - (self.mag - 1.0)).abs() < 0.5
                }
            }
        }
    }

    /// The next cycle start τ' after a shot at `s` with rate `r` (06 E-6.11, E-6.12).
    fn next_cycle(&self, s: f64, r: f64, tv: &TimingValues) -> (f64, u32) {
        if matches!(self.class, Class::Burst | Class::MagBurst) && self.j + 1 < self.bc_cur {
            return (s + tv.burst_delay, self.j + 1);
        }
        if self.class == Class::Duplex && self.j == 0 {
            // The release shot, gap 0 (UNVERIFIED, D-608).
            return (s, 1);
        }
        if let Some(t) = self.s.t_ret {
            return (s + t, 0);
        }
        if self.compat_charge {
            // D-075 / D-076: the inspiration's per-shot rate 1/(CT + reload).
            return (s + tv.charge_time + self.f.reload_time, 0);
        }
        (s + inv(r), 0)
    }

    /// 06 E-6.10: δ_rel after the shot that ended the magazine.
    fn lead(&self, r: f64, tv: &TimingValues) -> f64 {
        if self.compat_charge {
            return tv.charge_time + self.f.reload_time;
        }
        let no_delay = self.s.reload.no_lead || self.mag <= 1.0 + ARITH_EPS;
        if no_delay && !self.compat_lead {
            return 0.0;
        }
        if let (Class::MagBurst, Some(d)) = (self.class, self.s.reload.burst_reload_delay) {
            return d;
        }
        if self.s.reload.timed_reload && !self.regenerate {
            return 0.0;
        }
        inv(r)
    }

    fn start_state(&self) -> StartState {
        let ms = self.mag_start;
        let ramp = self
            .ramp_prev
            .map(|(ph, len)| (self.ramp_level, grid(len), grid(ph - ms)));
        let mut buffs = [None; MAX_TIMING_BUFFS];
        let mg = grid(ms);
        for (i, slot) in buffs.iter_mut().enumerate().take(self.n_buffs()) {
            if !self.buff_active(i, mg) {
                continue;
            }
            let (Some(st), dur) = (self.buff_start[i], self.s.timing_buffs[i].duration) else {
                continue;
            };
            *slot = Some(if dur.is_infinite() {
                i64::MAX
            } else {
                grid(st + dur - ms)
            });
        }
        StartState {
            a: self.a,
            mag: self.mag,
            ramp,
            buffs,
        }
    }

    fn emit(&self, rec: ShotRec, sink: &mut impl Sink) {
        match &self.s.volley {
            Some(v) => {
                let n = usize::from(v.members).min(MAX_VOLLEY_MEMBERS);
                for (m, member) in v.attacks[..n].iter().enumerate() {
                    let mut r = rec;
                    r.attack = *member;
                    if m > 0 {
                        r.cost = 0.0;
                    }
                    sink.shot(r, u8::try_from(m).unwrap_or(u8::MAX));
                }
            }
            None => sink.shot(rec, 0),
        }
    }

    /// The reload-triggered instance fired at a reload start (06 §9.5): "Reload From Empty" when the reload is from
    /// empty, "Partial Reload" otherwise; it carries `last` (06 E-6.13, Synth Charge).
    fn triggered(&mut self, start: f64, from_empty: bool, a_left: f64) -> Option<ShotRec> {
        let (atk, slot) = if from_empty {
            (self.s.on_reload.from_empty, 0)
        } else {
            (self.s.on_reload.partial, 1)
        };
        let atk = atk?;
        let index = self.triggered_no[slot];
        self.triggered_no[slot] += 1;
        Some(ShotRec {
            attack: atk,
            index,
            cycle_start: start,
            fire: start,
            hit: start,
            mag: self.mag_no,
            mag_index: 0,
            ammo_before: a_left,
            ammo_after: a_left,
            cost: 0.0,
            flags: ShotFlags::LAST,
            burst: 0,
            burst_pos: 0,
            spool_index: 0,
            rate: 0.0,
            pellets: 1.0,
            peacemaker_burst: 0,
            ramp: 1.0,
            strike_mult: 1.0,
            combo: 0.0,
            weight: 1.0,
            melee: None,
        })
    }

    /// 06 E-6.11 up to the grid horizon `h` (`i64::MAX`: unbounded; the walk then ends at the end of an Incarnon form
    /// or when the sink stops it).
    fn run(&mut self, h: i64, sink: &mut impl Sink) {
        loop {
            // Backstop only: the callers check `event_bound` first (engine.md §15).
            if u64::from(self.shot_no) >= MAX_SCHEDULE_EVENTS {
                break;
            }
            // The charge time and the cost of a cycle use the buffs active at its start τ (06 §5.9).
            let tv_c = self.timing_at(self.tau);
            let c = self.cost(&tv_c, self.k);
            if self.class == Class::MagBurst && self.j == 0 {
                self.bc_cur = self.affordable(c, &tv_c);
            }
            let pays_charge = self.class == Class::Charge && !(self.compat_charge && !self.fresh);
            let s = if pays_charge {
                self.tau + tv_c.charge_time
            } else {
                self.tau
            };
            if grid(s) > h {
                break;
            }
            let a_before = self.a;
            self.a -= c;
            let mut flags = ShotFlags::default();
            if self.after_reload {
                flags = flags.union(ShotFlags::AFTER_RELOAD);
            }
            if self.class == Class::Duplex && self.j == 1 {
                flags = flags.union(ShotFlags::RELEASE);
            }
            if self.is_first() {
                flags = flags.union(ShotFlags::FIRST);
                self.trigger(TimingTrigger::FirstShot, s);
            }
            // The interval after the shot uses the buffs active at its fire time (06 §5.9).
            let tv_s = self.timing_at(s);
            let r = self.rate(&tv_s, s);
            let hit = s + self.s.flight_time;
            let ramp = self.ramp(hit, r);
            if self.j == 0 {
                self.burst_no += 1;
            }
            let peacemaker_burst = self
                .s
                .peacemaker
                .map_or(0, |pm| self.shot_no / u32::from(pm.burst.max(1)) + 1);
            let rec = ShotRec {
                attack: self.attack,
                index: self.shot_no,
                cycle_start: self.tau,
                fire: s,
                hit,
                mag: self.mag_no,
                mag_index: self.mag_index,
                ammo_before: a_before,
                ammo_after: self.a,
                cost: c,
                flags,
                burst: self.burst_no - 1,
                burst_pos: u16::try_from(self.j).unwrap_or(u16::MAX),
                spool_index: self.k,
                rate: r,
                pellets: self.pellets(self.k),
                peacemaker_burst,
                ramp,
                strike_mult: 1.0,
                combo: 0.0,
                weight: 1.0,
                melee: None,
            };
            self.emit(rec, sink);
            self.after_reload = false;
            self.fresh = false;
            self.shot_no += 1;
            self.mag_index += 1;
            self.k += 1;
            let (tau_n, j_n) = self.next_cycle(s, r, &tv_s);
            let tv_n = self.timing_at(tau_n);
            let c_n = self.cost(&tv_n, self.k);
            // A whole-magazine shot with c = Mag leaves a = 0, so E-6.8 ends its magazine after one shot.
            if can_fire(self.a, c_n) {
                self.tau = tau_n;
                self.j = j_n;
                continue;
            }
            // Magazine end: τ' is discarded (the lead never uses BD, E-6.10).
            if !self.held && !self.whole_mag {
                sink.mark_last();
                self.trigger(TimingTrigger::LastShot, s);
            }
            self.j = 0;
            if self.form && !self.form_refill {
                // 06 E-6.14: the form ends; no reload.
                break;
            }
            let start = s + self.lead(r, &tv_s);
            if grid(start) > h {
                break;
            }
            let a_left = self.a;
            let from_empty = a_left <= ARITH_EPS;
            // T_rel uses the buffs active at reload start, including those it triggers (06 §5.9).
            self.end_magazine_buffs(start);
            self.trigger(TimingTrigger::Reload, start);
            if from_empty {
                self.trigger(TimingTrigger::ReloadFromEmpty, start);
            }
            let tv_r = self.timing_at(start);
            let t_rel = match (self.form_refill, self.s.form) {
                (true, Some(fi)) => fi.t_sw,
                _ => self.s.reload.style.reload_time(
                    a_left,
                    from_empty,
                    tv_r.magazine,
                    tv_r.reload_speed,
                ),
            };
            let end = start + t_rel;
            // Mag uses the buffs active at reload end (06 §5.9).
            let refill = self.timing_at(end).magazine;
            self.reload_no += 1;
            let triggered = self.triggered(start, from_empty, a_left);
            let reloaded_fraction = if refill.is_finite() && refill > 0.0 {
                ((refill - a_left.max(0.0)) / refill).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let rec = ReloadRec {
                attack: self.attack,
                index: self.reload_no,
                start,
                end,
                from_empty,
                ammo_before: a_left,
                reloaded_fraction,
            };
            // Debt is carried on magazine and per-shell reloads; a battery regenerates to a full magazine (E-6.9).
            self.a = if self.regenerate {
                refill
            } else {
                refill + a_left.min(0.0)
            };
            self.mag = refill;
            self.k = 0;
            self.mag_no += 1;
            self.mag_index = 0;
            self.tau = end;
            self.after_reload = true;
            self.mag_start = end;
            let next = self.start_state();
            if !sink.reload(rec, triggered, &next) {
                break;
            }
        }
    }
}

/// The records of [`ranged_schedule`].
#[derive(Default)]
struct ScheduleSink {
    shots: Vec<ShotRec>,
    reloads: Vec<ReloadRec>,
    pull_start: usize,
}

impl Sink for ScheduleSink {
    fn shot(&mut self, rec: ShotRec, member: u8) {
        if member == 0 {
            self.pull_start = self.shots.len();
        }
        self.shots.push(rec);
    }

    fn mark_last(&mut self) {
        for r in &mut self.shots[self.pull_start..] {
            r.flags = r.flags.union(ShotFlags::LAST);
        }
    }

    fn reload(&mut self, rec: ReloadRec, triggered: Option<ShotRec>, _next: &StartState) -> bool {
        if let Some(t) = triggered {
            self.shots.push(t);
        }
        self.reloads.push(rec);
        true
    }
}

/// Per-magazine sums of the steady walk.
#[derive(Debug, Clone, Copy, Default)]
struct MagStats {
    /// First cycle start of the magazine (the previous reload end, or the walk start).
    start: f64,
    /// Reload end (in the totals: Σ(end − start)).
    end: f64,
    t_rel: f64,
    pulls: u32,
    first: u32,
    last: u32,
    ramp_sum: f64,
    pellet_sum: f64,
}

/// The magazines of [`steady_cycle`] and the E-6.28 repetition test.
struct SteadySink {
    mags: Vec<MagStats>,
    cur: MagStats,
    starts: Vec<StartState>,
    cycle: Option<(usize, usize)>,
    p_max: f64,
}

impl SteadySink {
    fn new(s: &ScheduleInputs) -> Self {
        SteadySink {
            mags: Vec::new(),
            cur: MagStats::default(),
            starts: Vec::new(),
            cycle: None,
            p_max: f64::from(s.kohm_max_pellets.max(1)),
        }
    }
}

impl Sink for SteadySink {
    fn shot(&mut self, rec: ShotRec, member: u8) {
        if member != 0 {
            return;
        }
        self.cur.pulls += 1;
        if rec.flags.contains(ShotFlags::FIRST) {
            self.cur.first += 1;
        }
        self.cur.ramp_sum += rec.ramp;
        self.cur.pellet_sum += rec.pellets / self.p_max;
    }

    fn mark_last(&mut self) {
        self.cur.last += 1;
    }

    fn reload(&mut self, rec: ReloadRec, _triggered: Option<ShotRec>, next: &StartState) -> bool {
        self.cur.end = rec.end;
        self.cur.t_rel = rec.end - rec.start;
        self.mags.push(self.cur);
        self.cur = MagStats {
            start: rec.end,
            ..MagStats::default()
        };
        if let Some(k) = self.starts.iter().position(|s| s.same(next)) {
            self.cycle = Some((k, self.mags.len()));
            return false;
        }
        self.starts.push(*next);
        self.mags.len() < STEADY_MAX_MAGAZINES as usize
    }
}

/// 06 E-6.14a: the uses of a gauge-gated attack, the first at s_0 (0, or CT for a charge attack) from the fresh full
/// gauge, further ones at s_0 + m·60/u (T-42 u > 0), each without magazine cost, while ŝ_m ≤ Ĥ.
fn gauge_shots(attack: AttackIdx, f: &FiringResolved, h: i64) -> Vec<ShotRec> {
    let tv = f.sched.timing.eval(&TimingSums::default(), false);
    let s0 = if f.trigger == Trigger::Charge {
        tv.charge_time
    } else {
        0.0
    };
    let u = f.gauge_uses_per_min;
    let mut out = Vec::new();
    let mut m = 0u32;
    loop {
        let s = if m == 0 {
            s0
        } else {
            s0 + f64::from(m) * SECONDS_PER_MINUTE / u
        };
        if grid(s) > h || u64::from(m) >= MAX_SCHEDULE_EVENTS {
            break;
        }
        out.push(ShotRec {
            attack,
            index: m,
            // The charge start s_m − CT of a charge attack, the fire time otherwise (06 §6.1).
            cycle_start: s - s0,
            fire: s,
            hit: s + f.sched.flight_time,
            mag: 1,
            mag_index: m,
            ammo_before: 0.0,
            ammo_after: 0.0,
            cost: 0.0,
            flags: ShotFlags::default(),
            burst: m,
            burst_pos: 0,
            spool_index: 0,
            rate: u / SECONDS_PER_MINUTE,
            pellets: 1.0,
            peacemaker_burst: 0,
            ramp: 1.0,
            strike_mult: 1.0,
            combo: 0.0,
            weight: 1.0,
            melee: None,
        });
        if u <= 0.0 {
            break;
        }
        m += 1;
    }
    out
}

/// 06 E-6.24, §9.3, E-6.25, §9.5: the child hits of every shot record (the firing attack's, its volley members' and
/// the reload-triggered instances'): one record per parent shot and link of that record's attack (`ChildLink::root`),
/// `count` = f(a) per parent instance, hit times h_parent + delay, or the lingering ticks h_spawn + m/FR_child; a
/// grandchild takes every time of its parent link. The gates are the links' (inherited through the chain). An
/// out-of-range firing attack (06 §8.4) has no child; the reload-triggered instances, projectiles, keep theirs.
fn child_hits(shots: &[ShotRec], s: &ScheduleInputs) -> Vec<ChildHits> {
    let n = usize::from(s.n_children).min(MAX_CHILD_LINKS);
    if n == 0 {
        return Vec::new();
    }
    let links = &s.children[..n];
    let mut out = Vec::with_capacity(shots.len() * n);
    let mut link_times: SmallVec<[SmallVec<[f64; 4]>; MAX_CHILD_LINKS]> = SmallVec::new();
    for (pi, rec) in shots.iter().enumerate() {
        if s.out_of_range && !is_triggered_root(rec.attack, s) {
            continue;
        }
        link_times.clear();
        for link in links {
            let base: SmallVec<[f64; 4]> = match link.parent {
                None if link.root == rec.attack => SmallVec::from_slice(&[rec.hit]),
                None => SmallVec::new(),
                Some(p) => link_times.get(usize::from(p)).cloned().unwrap_or_default(),
            };
            let mut times: SmallVec<[f64; 4]> = SmallVec::new();
            for t in base {
                let t0 = t + link.delay;
                match &link.lingering {
                    Some(l) => {
                        for m in 0..lingering_ticks(l) {
                            times.push(t0 + f64::from(m) / l.rate);
                        }
                    }
                    None => times.push(t0),
                }
            }
            if !times.is_empty() {
                out.push(ChildHits {
                    parent: u32::try_from(pi).unwrap_or(u32::MAX),
                    attack: link.attack,
                    count: link.split,
                    headshot_gate: link.needs_head,
                    stun_gate: link.needs_stun,
                    times: times.clone(),
                });
            }
            link_times.push(times);
        }
    }
    out
}

/// 06 E-6.16: the times of the −1 decays of the sniper-combo counter, h_prev + m·D_snp for every m ≥ 1 with
/// ĥ_prev + m·D̂_snp ≤ ĥ_i before each shot i (grid, E-6.11). None when the counter is not built (T-38 aiming off) or
/// fixed (T-12).
fn sniper_decays(shots: &[ShotRec], attack: AttackIdx, s: &ScheduleInputs) -> Vec<f64> {
    let Some(sn) = s.sniper else {
        return Vec::new();
    };
    let d = grid(sn.reset);
    if !sn.aiming || sn.fixed.is_some() || d <= 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut prev: Option<f64> = None;
    for rec in shots.iter().filter(|r| r.attack == attack) {
        if let Some(p) = prev {
            let gap = grid(rec.hit) - grid(p);
            for m in 1..=(gap / d).max(0) {
                out.push(p + m as f64 * sn.reset);
            }
        }
        prev = Some(rec.hit);
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Stage adapter `schedule` (06 §16; R-T09-1)

/// The input fields of stage `schedule` ([`stage_schedule`]); any other field is `StageError::BadInput`.
const SCHEDULE_KEYS: &[&str] = &[
    "trigger",
    "class",
    "fr0",
    "fr0_single",
    "ct0",
    "bd0",
    "bc",
    "semi_cap",
    "lock_fire_rate",
    "mag",
    "mag0",
    "c",
    "sum_fr",
    "fr_sources",
    "sum_mag",
    "mag_flat",
    "rs",
    "ae",
    "r0",
    "reload",
    "t_start",
    "t_shell",
    "reload_delay",
    "reload_delay_empty",
    "reload_rate",
    "attack_reload",
    "no_reload",
    "burst_reload_delay",
    "ramp_start",
    "ramp_time",
    "spool_start",
    "spool_step",
    "spool_shots",
    "kohm_max_pellets",
    "peacemaker",
    "sniper_min",
    "sniper_decay",
    "sniper_override",
    "ms",
    "ms0",
    "form_mag",
    "munitions_grit",
    "returning",
    "t_ret",
    "whole_magazine",
    "volley",
    "members",
    "gauge",
    "uses_per_min",
    "children",
    "lingering",
    "timing_buffs",
    "conditions",
    "shot_speed",
    "distance",
    "sum_ps",
    "t_win",
];

/// Stage `schedule` (06 §16, the TV-06 vectors; R-T09-1, ruling "2026-12-01 · Manager · Rulings on wave 1";
/// CONTRACTS.md "Wave-1 follow-up fixes (engine)"). It fills [`FiringResolved`] and its [`ScheduleInputs`] from the
/// 06 symbols of one attack the way [`crate::resolve::firing::firing_stats`] fills them from the data (06 §5), then
/// runs the generator of [`ranged_schedule`] (06 E-6.11) and [`steady_cycle`] (06 §10) in the case's compatibility profile (`$ctx`).
///
/// Input (every field but `trigger` optional; `inf` accepted for numbers):
/// - firing data: `trigger` (a `Trigger` name: `auto`, `semi`, `burst`, `mag_burst`, `charge`, `held`, `duplex`,
///   `active`, `auto_burst`, `auto_spool`; a spool cadence makes it SPOOL, E-6.17), `class = "bow"` (06 §4.3), `fr0`
///   (FR0; absent = ∞: no rate limit, for bows whose nock bounds the cycle, returning throws and gauge uses), `ct0`,
///   `bd0`, `bc`, `semi_cap` (FR_cap override, E-6.3), `lock_fire_rate` (the Cannonade lock of E-6.1);
/// - magazine and cost: `mag` (alias `mag0`: Mag0; absent = no magazine, an infinite weapon of 06 §11.3), `c` (cost0,
///   default 1; `c = 0` is an infinite-ammo state, E-6.7), `form_mag` (Mag_inc: an Incarnon form attack, E-6.14),
///   `munitions_grit` with `ms` and `ms0` (E-6.7: the form cost cost0·MS/MS0), `no_reload` (Epitaph, 06 §6.4),
///   `whole_magazine` (06 §6.4), `returning` with `t_ret` (06 §6.4, T_ret after its reload-speed scaling), `volley`
///   with `members` (06 E-6.14b; `c` = the cost per pull), `gauge` with `uses_per_min` (E-6.14a, T-42);
/// - bucket sums: `sum_fr` and `fr_sources` (`[{ v, w }]`: ΣFR = Σ w·v, the bow weighting of E-6.1), `sum_mag`,
///   `mag_flat` (Mag+), `rs`, `ae`;
/// - reload (E-6.9, E-6.10): `r0` (magazine style; default 0 for a case that states no reload), `reload =
///   "per_shell"` with `t_start`, `t_shell`, the battery fields `reload_delay`, `reload_delay_empty`, `reload_rate`
///   (`reload_delay = 0` without a rate: δ_rel = 0 by data), `attack_reload` (attack-level `Reload`),
///   `burst_reload_delay` (MAG_BURST lead);
/// - variants: `ramp_start`, `ramp_time` (HELD, E-6.15), `spool_start` (or `fr0_single`: s_sp = FR0(single)/FR0,
///   E-6.18), `spool_step` (or the fallback from `spool_shots`, E-6.17), `kohm_max_pellets` (E-6.18), `peacemaker = {
///   ramp_start, ramp_time, burst, step, max_bursts }` (E-6.19), `sniper_min`, `sniper_decay` (D_snp) and
///   `sniper_override` (T-12) of E-6.16, `children = [{ name, delay }]` and `lingering = { duration, fire_rate }`
///   (child links of the firing attack, E-6.23-E-6.25), `timing_buffs = [{ on, duration, fr, charge_rate, sum_mag,
///   mag_flat, rs, ae }]` (`on`: `reload`, `reload_from_empty`, `first_shot`, `last_shot`; 06 §5.9) under
///   `conditions` (`simulated`, the default: buffs of the walk; `all_max`: in the static sums; `none`: off),
///   `shot_speed`, `distance`, `sum_ps` (flight time, E-6.22);
/// - `t_win`: the window. The schedule is generated to 2·t_win, so `shots[i]` can name shots after the window
///   (TV-06-15, -35); counts and sums are over ŝ ≤ t̂_win (E-6.11 grid).
///
/// Output: `fr`, `fr_trig`, `ct`, `bd`, `mag` (06 §5 at the static sums), `efr`, `t_mag`, `t_rel`, `rho`, `t_cyc` (=
/// T_mag + T_rel), `sustained_shots_per_s` (N_mag / T_cyc), `eta_rmp`, `eta_pel`, `sustained_pellets_per_s`
/// (η_pel·P_max·N_mag / T_cyc), `interval_full` (1/FR_trig) from the steady walk (06 §10; omitted when the rate is
/// unbounded), `recharge_delay` (δ_rech' of the first reload, battery), `flight_time`; with `t_win` the schedule:
/// `shots[i]` (fire times of the firing attack; a volley's pulls), `shots_us[i]` and `gap_us[i]` (grid values and
/// their differences), `count`, `last_shot`, `rockets` (every volley member's records in the window), `reloads[i] = {
/// start, end }`, `reload_starts[i]`, `ammo_after[i]`, `first[i]`, `last[i]` (E-6.13), `costs[i]`, `pellets[i]`,
/// `ramp[i]`, `c` (the cost charged for shot 0), `mag_shots`, `mag_left`, `mag_spent`, `mag_pellets`, `pellet_mean`
/// (magazine 1), `ramp_mean_mag1`, `ramp_sum` (window), `m_pm[i]` (E-6.19), `sniper_counter[i]` and `m_snp[i]`
/// (E-6.16 at MS 1; the pmf means of E-6.16a are the EV evaluator's), `child_count[i]` (instances of child link i in
/// the window), `linger_ticks`, `linger_ticks_in_window`, `linger_ticks_pending` (E-6.25, shots in the window). A case
/// whose schedule is unbounded (engine.md §15) is `StageError::Rejected`.
pub fn stage_schedule(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::resolve::firing::{
        ChildLink, FormInputs, ReloadInputs, ReloadTriggered, SniperInputs, SpoolInputs,
        TimingBase, TimingBuff, VolleyInputs, flight_time,
    };
    use crate::spec_constants::{
        BEAM_RAMP_START_DEFAULT, BEAM_RAMP_TIME_DEFAULT, SEMI_CAP_DEFAULT,
    };
    use crate::stage_registry::{
        R, StageError, as_num, as_u64, bad, bool_or, ctx_parts, num, num_or, num_out, only,
        str_field,
    };
    use serde_json::{Map, Value, json};
    use wfd_model::ShotType;

    fn opt(v: &Value, k: &str) -> R<Option<f64>> {
        match v.get(k) {
            None | Some(Value::Null) => Ok(None),
            Some(x) => as_num(x, k).map(Some),
        }
    }
    fn small<T: TryFrom<u64>>(v: &Value, k: &str) -> R<Option<T>> {
        match v.get(k) {
            None | Some(Value::Null) => Ok(None),
            Some(x) => T::try_from(as_u64(x, k)?)
                .map(Some)
                .map_err(|_| bad(format!("{k}: out of range"))),
        }
    }
    fn list<'v>(v: &'v Value, k: &str) -> R<&'v [Value]> {
        match v.get(k) {
            None | Some(Value::Null) => Ok(&[]),
            Some(Value::Array(a)) => Ok(a),
            Some(_) => Err(bad(format!("{k}: expected a list"))),
        }
    }
    fn nums(xs: impl IntoIterator<Item = f64>) -> Value {
        Value::Array(xs.into_iter().map(num_out).collect())
    }

    only(v, "schedule", SCHEDULE_KEYS)?;
    let (rules, compat) = ctx_parts(v)?;
    let ctx = StageCtx::new(&rules, compat);
    let raw: Trigger = serde_json::from_value(Value::String(str_field(v, "trigger")?.to_owned()))
        .map_err(|e| bad(format!("trigger: {e}")))?;
    let bow_class = match v.get("class") {
        None | Some(Value::Null) => false,
        Some(Value::String(s)) if s == "bow" => true,
        Some(x) => return Err(bad(format!("class: only \"bow\" (06 §4.3), not {x}"))),
    };

    // Ammo class, as `AmmoClass` of firing.rs (06 §4.3, E-6.6, E-6.7, §6.4, §11.3, E-6.14).
    let form_mag = opt(v, "form_mag")?;
    let form = form_mag.is_some();
    let bow = bow_class && !form;
    let no_reload_list = !form && bool_or(v, "no_reload", false)?;
    let mag_in = match (opt(v, "mag")?, opt(v, "mag0")?) {
        (Some(_), Some(_)) => return Err(bad("`mag` and `mag0` are one field (Mag0)")),
        (a, b) => a.or(b),
    };
    let infinite_weapon = !form && !bow && !no_reload_list && mag_in.is_none();
    let (mag0, mag_fixed) = match (form_mag, mag_in) {
        (Some(m), _) => (m, true),
        _ if infinite_weapon => (f64::INFINITY, true),
        _ if bow || no_reload_list => (1.0, true),
        (None, m) => (m.unwrap_or(f64::INFINITY), false),
    };
    let returning = bool_or(v, "returning", false)?;
    let gauge = bool_or(v, "gauge", false)?;
    let whole_mag = bool_or(v, "whole_magazine", false)?;

    // Cost (E-6.7): `c = 0` is an infinite-ammo state (cost factor 0); forms take none (E-6.14). Munitions Grit: the
    // Incarnon form costs cost0·MS/MS0 per shot, the normal form keeps cost0 (E-6.7, EC-06-52).
    let c_in = num_or(v, "c", 1.0)?;
    let infinite_state = c_in == 0.0 && !form;
    let mut cost0 = if infinite_state { 1.0 } else { c_in };
    if form && bool_or(v, "munitions_grit", false)? {
        cost0 *= num_or(v, "ms", 1.0)? / num_or(v, "ms0", 1.0)?;
    }
    let cost_factor = if infinite_weapon || no_reload_list || infinite_state {
        0.0
    } else {
        1.0
    };

    // Bucket sums (E-6.1: ΣFR = Σ w_src·v_src) and the 06 §5.9 timing buffs.
    let mut fire = num_or(v, "sum_fr", 0.0)?;
    for s in list(v, "fr_sources")? {
        only(s, "fr_sources[]", &["v", "w"])?;
        fire += num(s, "v")? * num_or(s, "w", 1.0)?;
    }
    let mut sums = TimingSums {
        fire,
        charge: 0.0,
        magazine: num_or(v, "sum_mag", 0.0)?,
        magazine_flat: num_or(v, "mag_flat", 0.0)?,
        reload: num_or(v, "rs", 0.0)?,
        ammo_eff: num_or(v, "ae", 0.0)?,
    };
    let mode = match v.get("conditions") {
        None | Some(Value::Null) => "simulated",
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err(bad("conditions: simulated, all_max or none")),
    };
    let mut timing_buffs = [TimingBuff::default(); MAX_TIMING_BUFFS];
    let mut n_timing_buffs = 0usize;
    for b in list(v, "timing_buffs")? {
        only(
            b,
            "timing_buffs[]",
            &[
                "on",
                "duration",
                "fr",
                "charge_rate",
                "sum_mag",
                "mag_flat",
                "rs",
                "ae",
            ],
        )?;
        let trigger = match str_field(b, "on")? {
            "reload" => TimingTrigger::Reload,
            "reload_from_empty" => TimingTrigger::ReloadFromEmpty,
            "first_shot" => TimingTrigger::FirstShot,
            "last_shot" => TimingTrigger::LastShot,
            o => return Err(bad(format!("timing_buffs[].on: unknown event {o:?}"))),
        };
        let add = TimingSums {
            fire: num_or(b, "fr", 0.0)?,
            charge: num_or(b, "charge_rate", 0.0)?,
            magazine: num_or(b, "sum_mag", 0.0)?,
            magazine_flat: num_or(b, "mag_flat", 0.0)?,
            reload: num_or(b, "rs", 0.0)?,
            ammo_eff: num_or(b, "ae", 0.0)?,
        };
        match mode {
            "simulated" => {
                let slot = timing_buffs
                    .get_mut(n_timing_buffs)
                    .ok_or_else(|| bad("timing_buffs: more than MAX_TIMING_BUFFS"))?;
                *slot = TimingBuff {
                    trigger,
                    duration: num(b, "duration")?,
                    add,
                };
                n_timing_buffs += 1;
            }
            "all_max" => sums = sums.plus(&add),
            "none" => {}
            o => return Err(bad(format!("conditions: unknown mode {o:?}"))),
        }
    }

    // Trigger class and spool (06 §4.2, E-6.17, E-6.18; forms neither spool nor take a spooling trigger).
    let fr0 = opt(v, "fr0")?.unwrap_or(f64::INFINITY);
    let kohm_max_pellets: u8 = small(v, "kohm_max_pellets")?.unwrap_or(0);
    let spool_start = match (opt(v, "spool_start")?, opt(v, "fr0_single")?) {
        (Some(_), Some(_)) => return Err(bad("`spool_start` or `fr0_single`, not both")),
        (Some(s), None) => Some(s),
        (None, Some(x)) => Some(x / fr0),
        (None, None) => None,
    };
    let spool_shots: Option<u16> = small(v, "spool_shots")?;
    let spool = match spool_start {
        Some(start) if !form => {
            let step = match (opt(v, "spool_step")?, spool_shots) {
                (Some(d), _) => d,
                (None, Some(n)) if n > 1 => (1.0 - start) / (f64::from(n) - 1.0),
                _ => return Err(bad("a spool needs `spool_step` or `spool_shots` > 1")),
            };
            Some(SpoolInputs { start, step })
        }
        _ => None,
    };
    if kohm_max_pellets > 0 && spool.is_none() {
        return Err(bad("`kohm_max_pellets` needs the spool cadence (E-6.18)"));
    }
    let trigger = match raw {
        Trigger::Active => Trigger::Semi,
        Trigger::AutoBurst => Trigger::Burst,
        Trigger::AutoSpool if spool.is_none() => Trigger::Auto,
        _ if spool.is_some() => Trigger::AutoSpool,
        t => t,
    };
    let semi_cap = match trigger {
        Trigger::Semi | Trigger::Duplex => num_or(v, "semi_cap", SEMI_CAP_DEFAULT)?,
        _ => f64::INFINITY,
    };
    let burst_count: u16 = small(v, "bc")?.unwrap_or(1).max(1);
    let timing = TimingBase {
        fr0,
        fire_mult: 1.0,
        semi_cap,
        fire_locked: bool_or(v, "lock_fire_rate", false)?,
        ct0: num_or(v, "ct0", 0.0)?,
        charge_fixed: false,
        bd0: num_or(v, "bd0", 0.0)?,
        mag0,
        mag_fixed,
        cost0,
        sums,
    };

    // Reload (E-6.9, E-6.10).
    let r0 = num_or(v, "r0", 0.0)?;
    let reload_delay = opt(v, "reload_delay")?;
    let reload_rate = opt(v, "reload_rate")?;
    let style = if form || infinite_weapon || no_reload_list || returning || gauge {
        ReloadStyleInputs::None
    } else if let Some(r) = opt(v, "attack_reload")? {
        ReloadStyleInputs::Magazine { r0: r }
    } else if let Some(rate) = reload_rate {
        // `ReloadDelayEmpty` falls back to `ReloadDelay` and back (06 E-6.9).
        let d = reload_delay.unwrap_or(0.0);
        let de = num_or(v, "reload_delay_empty", 0.0)?;
        ReloadStyleInputs::Regenerate {
            delay: if d > 0.0 { d } else { de },
            delay_empty: if de > 0.0 { de } else { d },
            rate,
            rs_scales_delay: true,
        }
    } else {
        match v.get("reload").and_then(Value::as_str) {
            None | Some("magazine") => ReloadStyleInputs::Magazine { r0 },
            Some("per_shell") => ReloadStyleInputs::ByRound {
                t_se: num_or(v, "t_start", 0.0)?,
                t_sh: num(v, "t_shell")?,
            },
            Some(o) => return Err(bad(format!("reload: magazine or per_shell, not {o:?}"))),
        }
    };
    let reload = ReloadInputs {
        style,
        no_lead: bow || (reload_rate.is_none() && reload_delay == Some(0.0)),
        burst_reload_delay: if trigger == Trigger::MagBurst {
            opt(v, "burst_reload_delay")?
        } else {
            None
        },
        timed_reload: false,
    };
    let form_in = form.then(|| FormInputs {
        mag: mag0,
        // T_sw: the normal form's reload from empty (E-6.9).
        t_sw: ReloadStyleInputs::Magazine { r0 }.reload_time(
            0.0,
            true,
            mag_in.unwrap_or(f64::INFINITY),
            sums.reload,
        ),
        switch_counted: false,
    });
    let t_ret = if returning {
        Some(num(v, "t_ret")?)
    } else {
        None
    };
    let volley = if bool_or(v, "volley", false)? {
        let n: u8 = small(v, "members")?.ok_or_else(|| bad("a volley needs `members`"))?;
        if n == 0 || usize::from(n) > MAX_VOLLEY_MEMBERS {
            return Err(bad("members: 1 ..= MAX_VOLLEY_MEMBERS"));
        }
        let mut attacks = [AttackIdx::default(); MAX_VOLLEY_MEMBERS];
        for (i, a) in attacks.iter_mut().enumerate().take(usize::from(n)) {
            *a = AttackIdx(i as u8);
        }
        Some(VolleyInputs {
            lead: AttackIdx(0),
            members: n,
            attacks,
            cost_per_pull: c_in,
        })
    } else {
        None
    };
    let held = trigger == Trigger::Held;
    let (ramp_start, ramp_time) = if held {
        (
            num_or(v, "ramp_start", BEAM_RAMP_START_DEFAULT)?,
            num_or(v, "ramp_time", BEAM_RAMP_TIME_DEFAULT)?,
        )
    } else {
        (1.0, 0.0)
    };
    let peacemaker = match v.get("peacemaker") {
        None | Some(Value::Null) => None,
        Some(p) => {
            only(
                p,
                "peacemaker",
                &["ramp_start", "ramp_time", "burst", "step", "max_bursts"],
            )?;
            Some(PeacemakerInputs {
                ramp_start: num(p, "ramp_start")?,
                ramp_time: num(p, "ramp_time")?,
                burst: small(p, "burst")?.ok_or_else(|| bad("peacemaker.burst"))?,
                step: num(p, "step")?,
                max_bursts: small(p, "max_bursts")?.ok_or_else(|| bad("peacemaker.max_bursts"))?,
            })
        }
    };
    let sniper = match small::<u32>(v, "sniper_min")? {
        Some(min) => Some(SniperInputs {
            min,
            reset: num(v, "sniper_decay")?,
            fixed: opt(v, "sniper_override")?,
            aiming: true,
        }),
        None => None,
    };
    let flight = match opt(v, "shot_speed")? {
        Some(speed) => flight_time(
            ShotType::Projectile,
            Some(speed),
            num_or(v, "sum_ps", 0.0)?,
            num_or(v, "distance", 0.0)?,
        ),
        None => 0.0,
    };

    // Child links of the firing attack (E-6.23-E-6.25): attacks after the firing attack (or the volley members).
    let n_members = volley.map_or(1usize, |g| usize::from(g.members));
    let mut children = [ChildLink::default(); MAX_CHILD_LINKS];
    let mut n_children = 0usize;
    let mut linger_link = None;
    let mut add_link = |delay: f64, lingering: Option<LingerInputs>| -> R<usize> {
        let i = n_children;
        let slot = children
            .get_mut(i)
            .ok_or_else(|| bad("more than MAX_CHILD_LINKS child links"))?;
        *slot = ChildLink {
            attack: AttackIdx(u8::try_from(n_members + i).map_err(|_| bad("too many attacks"))?),
            parent: None,
            member: 0,
            root: AttackIdx(0),
            per_projectile: true,
            split: 1.0,
            needs_head: false,
            needs_stun: false,
            delay,
            lingering,
        };
        n_children += 1;
        Ok(i)
    };
    for c in list(v, "children")? {
        only(c, "children[]", &["name", "delay"])?;
        add_link(num_or(c, "delay", 0.0)?, None)?;
    }
    if let Some(l) = v.get("lingering").filter(|l| !l.is_null()) {
        only(l, "lingering", &["duration", "fire_rate"])?;
        let rate = num_or(l, "fire_rate", 0.0)?;
        linger_link = Some(add_link(
            0.0,
            Some(LingerInputs {
                duration: num(l, "duration")?,
                // FR_child: 1 when it is 0 or absent (E-6.25).
                rate: if rate > 0.0 { rate } else { 1.0 },
            }),
        )?);
    }

    let sched = ScheduleInputs {
        timing,
        timing_buffs,
        n_timing_buffs: n_timing_buffs as u8,
        cost_factor,
        reload,
        form: form_in,
        t_ret,
        volley,
        on_reload: ReloadTriggered::default(),
        ramp_start,
        spool,
        kohm_max_pellets,
        peacemaker,
        sniper,
        flight_time: flight,
        out_of_range: false,
        children,
        n_children: n_children as u8,
        first_mark: if no_reload_list {
            FirstMark::EveryShot
        } else if form {
            FirstMark::Never
        } else {
            FirstMark::Hud
        },
        bow,
    };
    let tv = timing.eval(&TimingSums::default(), form);
    // The static per-shot cost, as `firing_stats` sets it (E-6.7, E-6.18, E-6.14b, 06 §6.4).
    let keep = (1.0 - tv.ammo_eff) * cost_factor;
    let ammo_cost = if returning || gauge {
        0.0
    } else if whole_mag {
        tv.magazine * cost_factor
    } else if kohm_max_pellets > 0 {
        (f64::from(kohm_max_pellets) / KOHM_COST_DIVISOR).max(1.0) * keep
    } else if let Some(g) = &volley {
        g.cost_per_pull * keep
    } else {
        cost0 * keep
    };
    let mut roles = if form {
        AttackRoles::INCARNON_FORM
    } else {
        AttackRoles::NORMAL
    };
    for (on, role) in [
        (whole_mag, AttackRoles::WHOLE_MAGAZINE),
        (returning, AttackRoles::RETURNING),
        (gauge, AttackRoles::GAUGE_GATED),
    ] {
        if on {
            roles |= role;
        }
    }
    let mut f = FiringResolved {
        trigger,
        fire_rate: tv.fire_rate,
        fire_rate_trig: tv.fire_rate_trig,
        efr: 0.0,
        charge_time: tv.charge_time,
        burst_count,
        burst_delay: tv.burst_delay,
        magazine: tv.magazine,
        ammo_cost,
        ammo_eff: tv.ammo_eff,
        reload_time: style.reload_time(0.0, true, tv.magazine, tv.reload_speed),
        t_mag: 0.0,
        duty: 0.0,
        ramp_time,
        spool_shots: spool_shots.map_or(0, u32::from),
        gauge_gated: gauge,
        gauge_uses_per_min: num_or(v, "uses_per_min", 0.0)?,
        sched,
    };
    let attack = AttackIdx(0);

    let mut out = Map::new();
    macro_rules! put {
        ($k:expr, $x:expr $(,)?) => {
            out.insert($k.to_owned(), $x)
        };
    }
    put!("fr", num_out(tv.fire_rate));
    put!("fr_trig", num_out(tv.fire_rate_trig));
    put!("ct", num_out(tv.charge_time));
    put!("bd", num_out(tv.burst_delay));
    put!("mag", num_out(tv.magazine));
    if f.sched.flight_time > 0.0 || v.get("shot_speed").is_some() {
        put!("flight_time", num_out(f.sched.flight_time));
    }
    // The steady walk and the schedule need a bounded schedule (engine.md §15; an unbounded rate is rejected).
    let bounded = firing_event_bound(attack, roles, &f, 1.0).is_ok();
    if bounded {
        let st = steady_cycle(&ctx, attack, roles, &f);
        f.efr = st.cycle.efr;
        f.t_mag = st.cycle.t_mag;
        f.duty = st.cycle.duty;
        let t_cyc = st.cycle.t_mag + st.cycle.t_rel;
        put!("efr", num_out(st.cycle.efr));
        put!("t_mag", num_out(st.cycle.t_mag));
        put!("t_rel", num_out(st.cycle.t_rel));
        put!("rho", num_out(st.cycle.duty));
        put!("t_cyc", num_out(t_cyc));
        put!(
            "sustained_shots_per_s",
            num_out(st.cycle.shots_per_mag / t_cyc),
        );
        put!("eta_rmp", num_out(st.means.ramp));
        put!("eta_pel", num_out(st.means.pellets));
        put!(
            "sustained_pellets_per_s",
            num_out(
                st.means.pellets * f64::from(kohm_max_pellets.max(1)) * st.cycle.shots_per_mag
                    / t_cyc,
            ),
        );
        put!("interval_full", num_out(inv(tv.fire_rate_trig)));
    }
    let Some(t_win) = opt(v, "t_win")? else {
        return Ok(Value::Object(out));
    };
    let horizon = 2.0 * t_win;
    firing_event_bound(attack, roles, &f, horizon)
        .map_err(|e| StageError::Rejected(format!("{e:?}").into_boxed_str()))?;
    let s = schedule_firing(&ctx, attack, roles, &f, horizon);
    let win = grid(t_win);
    let in_win = |t: f64| grid(t) <= win;
    let lead: Vec<&ShotRec> = s.shots.iter().filter(|r| r.attack == attack).collect();
    let counted: Vec<&ShotRec> = lead.iter().copied().filter(|r| in_win(r.fire)).collect();
    put!("shots", nums(lead.iter().map(|r| r.fire)));
    put!(
        "shots_us",
        Value::Array(lead.iter().map(|r| json!(grid(r.fire))).collect()),
    );
    let mut prev = 0i64;
    let mut gaps = Vec::with_capacity(lead.len());
    for r in &lead {
        gaps.push(json!(grid(r.fire) - prev));
        prev = grid(r.fire);
    }
    put!("gap_us", Value::Array(gaps));
    put!("count", json!(counted.len()));
    if let Some(r) = counted.last() {
        put!("last_shot", num_out(r.fire));
    }
    if volley.is_some() {
        put!(
            "rockets",
            json!(s.shots.iter().filter(|r| in_win(r.fire)).count()),
        );
    }
    put!(
        "reloads",
        Value::Array(
            s.reloads
                .iter()
                .map(|r| json!({ "start": num_out(r.start), "end": num_out(r.end) }))
                .collect(),
        ),
    );
    put!("reload_starts", nums(s.reloads.iter().map(|r| r.start)));
    if let ReloadStyleInputs::Regenerate { .. } = style {
        let from_empty = s.reloads.first().is_none_or(|r| r.from_empty);
        // δ_rech' alone: a reload that regenerates nothing (a_left = Mag).
        put!(
            "recharge_delay",
            num_out(style.reload_time(tv.magazine, from_empty, tv.magazine, tv.reload_speed)),
        );
    }
    put!("ammo_after", nums(lead.iter().map(|r| r.ammo_after)));
    put!(
        "first",
        Value::Array(
            lead.iter()
                .map(|r| json!(r.flags.contains(ShotFlags::FIRST)))
                .collect(),
        ),
    );
    put!(
        "last",
        Value::Array(
            lead.iter()
                .map(|r| json!(r.flags.contains(ShotFlags::LAST)))
                .collect(),
        ),
    );
    put!("costs", nums(lead.iter().map(|r| r.cost)));
    put!("pellets", nums(lead.iter().map(|r| r.pellets)));
    put!("ramp", nums(lead.iter().map(|r| r.ramp)));
    if let Some(r) = lead.first() {
        put!("c", num_out(r.cost));
    }
    let mag1: Vec<&ShotRec> = lead.iter().copied().filter(|r| r.mag == 1).collect();
    if let (Some(a), Some(b)) = (mag1.first(), mag1.last()) {
        let pellets: f64 = mag1.iter().map(|r| r.pellets).sum();
        let n = mag1.len() as f64;
        put!("mag_shots", json!(mag1.len()));
        put!("mag_left", num_out(b.ammo_after));
        put!("mag_spent", num_out(a.ammo_before - b.ammo_after));
        put!("mag_pellets", num_out(pellets));
        put!("pellet_mean", num_out(pellets / n));
        put!(
            "ramp_mean_mag1",
            num_out(mag1.iter().map(|r| r.ramp).sum::<f64>() / n),
        );
    }
    put!("ramp_sum", num_out(counted.iter().map(|r| r.ramp).sum()));
    if let Some(pm) = &f.sched.peacemaker {
        put!(
            "m_pm",
            nums(lead.iter().map(|r| peacemaker_mult(r.peacemaker_burst, pm))),
        );
    }
    // E-6.16 at MS 1 (one hit per shot): −1 per decay time ≤ ĥ_i, then +1.
    if let Some(sn) = &f.sched.sniper
        && (num_or(v, "ms", 1.0)? - 1.0).abs() <= ARITH_EPS
    {
        let mut c: u64 = 0;
        let mut d = 0usize;
        let mut counter = Vec::with_capacity(lead.len());
        for r in &lead {
            while d < s.sniper_decay.len() && grid(s.sniper_decay[d]) <= grid(r.hit) {
                c = c.saturating_sub(1);
                d += 1;
            }
            c += 1;
            counter.push(c);
        }
        put!(
            "m_snp",
            nums(
                counter
                    .iter()
                    .map(|&n| sn.fixed.unwrap_or_else(|| sniper_combo_mult(n, sn.min))),
            ),
        );
        put!(
            "sniper_counter",
            Value::Array(counter.iter().map(|&n| json!(n)).collect()),
        );
    }
    if n_children > 0 {
        let link_hits = |i: usize| {
            let a = f.sched.children[i].attack;
            s.children.iter().filter(move |h| h.attack == a)
        };
        put!(
            "child_count",
            nums((0..n_children).map(|i| {
                link_hits(i)
                    .map(|h| h.count * h.times.iter().filter(|t| in_win(**t)).count() as f64)
                    .sum::<f64>()
            })),
        );
        if let Some(i) = linger_link {
            let mut spawned = 0usize;
            let mut landed = 0usize;
            for h in link_hits(i).filter(|h| in_win(s.shots[h.parent as usize].fire)) {
                spawned += h.times.len();
                landed += h.times.iter().filter(|t| in_win(**t)).count();
            }
            put!("linger_ticks", json!(spawned));
            put!("linger_ticks_in_window", json!(landed));
            put!("linger_ticks_pending", json!(spawned - landed));
        }
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use wfd_model::{
        AttackGroup, Battery, Burst, CompatFlags, KohmSpec, PeacemakerSpec, ReloadSpec, ShotType,
        Spool, StatKey, Trigger, Weapon, WeaponTraits,
    };

    use super::*;
    use crate::resolve::firing::testkit::*;
    use crate::resolve::firing::{TimingBuff, TimingTrigger};

    fn sched_with(flags: CompatFlags, f: &FiringResolved, roles: AttackRoles, h: f64) -> Schedule {
        schedule_firing(&ctx(flags), AttackIdx(0), roles, f, h)
    }

    fn sched(f: &FiringResolved, h: f64) -> Schedule {
        sched_with(CompatFlags::empty(), f, AttackRoles::NORMAL, h)
    }

    fn sched_at(w: &Weapon, i: usize, f: &FiringResolved, h: f64) -> Schedule {
        schedule_firing(
            &ctx(CompatFlags::empty()),
            AttackIdx(i as u8),
            w.attacks[i].roles,
            f,
            h,
        )
    }

    fn steady(f: &FiringResolved) -> SteadyCycle {
        steady_with(CompatFlags::empty(), f, AttackRoles::NORMAL)
    }

    fn steady_with(flags: CompatFlags, f: &FiringResolved, roles: AttackRoles) -> SteadyCycle {
        steady_cycle(&ctx(flags), AttackIdx(0), roles, f)
    }

    fn fires(s: &Schedule) -> Vec<f64> {
        s.shots.iter().map(|r| r.fire).collect()
    }

    fn times(got: &[f64], want: &[f64]) {
        assert!(got.len() >= want.len(), "{got:?} shorter than {want:?}");
        for (g, w) in got.iter().zip(want) {
            close(*g, *w);
        }
    }

    fn reloads(s: &Schedule, want: &[(f64, f64)]) {
        assert_eq!(s.reloads.len(), want.len(), "{:?}", s.reloads);
        first_reloads(s, want);
    }

    /// The first reloads of `s` (the vector lists a prefix).
    fn first_reloads(s: &Schedule, want: &[(f64, f64)]) {
        assert!(s.reloads.len() >= want.len(), "{:?}", s.reloads);
        for (r, (a, b)) in s.reloads.iter().zip(want) {
            close(r.start, *a);
            close(r.end, *b);
        }
    }

    /// Braton-based synthetic weapon.
    fn rifle(trigger: Trigger, rate: f64, mag: f64, reload: f64) -> Weapon {
        let mut w = fixture(RIFLE);
        w.attacks[0].fire.trigger = trigger;
        w.attacks[0].fire.rate = rate;
        w.magazine.as_mut().unwrap().size = mag;
        w.reload = ReloadSpec::Standard { time: reload };
        w
    }

    fn battery(w: &mut Weapon, delay: f64, delay_empty: f64, rate: f64) {
        w.magazine.as_mut().unwrap().battery = Some(Battery {
            delay,
            delay_empty,
            rate,
            rs_scales_delay: true,
        });
        w.reload = ReloadSpec::Regenerate;
    }

    #[test]
    fn tv_06_01_auto_braton_prime_speed_trigger() {
        let f = firing(&fixture(RIFLE), 0, &sv(&[(StatKey::FireRate, 0.60)]));
        let s = sched(&f, 20.0);
        close(s.shots[74].fire, 4.827766);
        assert!(s.shots[74].flags.contains(ShotFlags::LAST));
        assert!(s.shots[0].flags.contains(ShotFlags::FIRST));
        assert!(!s.shots[1].flags.contains(ShotFlags::FIRST));
        reloads(
            &s,
            &[
                (4.893006, 7.043006),
                (11.936013, 14.086013),
                (18.979019, 21.129019),
            ],
        );
        close(s.shots[75].fire, 7.043006);
        assert!(s.shots[75].flags.contains(ShotFlags::AFTER_RELOAD));
        assert_eq!(s.shots[75].mag, 2);
        assert_eq!(s.shots[75].mag_index, 0);
        assert_eq!(s.shots.len(), 225);
        close(s.shots.last().unwrap().fire, 18.913779);
        assert!(s.reloads.iter().all(|r| r.from_empty));
        close(s.reloads[0].reloaded_fraction, 1.0);
        close(s.cycle.efr, 15.328);
        close(s.cycle.t_mag, 4.893006);
        close(s.cycle.duty, 0.694733);
        close(s.cycle.shots_per_mag, 75.0);
        // About 3 segments per magazine (first, middle run, last).
        assert_eq!(s.segments.len(), 9);
    }

    fn burston(mag: f64) -> Weapon {
        let mut w = rifle(Trigger::Burst, 5.0, mag, 2.0);
        w.attacks[0].fire.burst = Some(Burst {
            count: 3,
            delay: 0.061,
        });
        w
    }

    #[test]
    fn tv_06_02_burst_and_partial_burst() {
        // (a) Mag 45: FR 8, BD 0.038125, EFR 14.906832 (unmodded 9.316770).
        let f = firing(&burston(45.0), 0, &sv(&[(StatKey::FireRate, 0.60)]));
        close(f.fire_rate, 8.0);
        close(f.burst_delay, 0.038125);
        close(f.efr, 14.906832);
        close(firing(&burston(45.0), 0, &sv(&[])).efr, 9.316770);
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[0.0, 0.038125, 0.07625, 0.20125, 0.239375, 0.2775, 0.4025],
        );
        assert_eq!(s.shots[4].burst, 1);
        assert_eq!(s.shots[4].burst_pos, 1);
        reloads(
            &s,
            &[
                (3.01875, 5.01875),
                (8.0375, 10.0375),
                (13.05625, 15.05625),
                (18.075, 20.075),
            ],
        );
        assert_eq!(s.shots.len(), 180);
        close(s.cycle.t_mag, 3.01875);
        close(s.cycle.duty, 0.601494);
        // (b) Magazine Warp ΣMag 0.30: Mag 59 = 19 bursts + 2 shots; the lead after the partial burst is 1/FR.
        let f = firing(
            &burston(45.0),
            0,
            &sv(&[(StatKey::FireRate, 0.60), (StatKey::Magazine, 0.30)]),
        );
        close(f.magazine, 59.0);
        let s = sched(&f, 20.0);
        times(
            &fires(&s)[54..59],
            &[3.6225, 3.660625, 3.69875, 3.82375, 3.861875],
        );
        assert!(s.shots[58].flags.contains(ShotFlags::LAST));
        assert_eq!(s.shots[58].burst_pos, 1);
        reloads(
            &s,
            &[
                (3.986875, 5.986875),
                (9.97375, 11.97375),
                (15.960625, 17.960625),
            ],
        );
        assert_eq!(s.shots.len(), 208);
        close(s.cycle.t_mag, 3.986875);
        close(s.cycle.duty, 0.661099);
    }

    fn opticor() -> Weapon {
        let mut w = rifle(Trigger::Charge, 1.0, 5.0, 2.0);
        w.attacks[0].fire.charge_time = Some(2.0);
        w
    }

    #[test]
    fn tv_06_03_charge_and_compat_d076() {
        let f = firing(&opticor(), 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[2.0, 5.0, 8.0, 11.0, 14.0, 19.0]);
        assert_eq!(s.shots.len(), 6);
        reloads(&s, &[(15.0, 17.0)]);
        close(s.shots[5].cycle_start, 17.0);
        let f = firing(&opticor(), 0, &sv(&[(StatKey::FireRate, 0.60)]));
        close(f.charge_time, 1.25);
        close(f.fire_rate, 1.6);
        close(f.efr, 0.533333);
        close(f.duty, 0.824176);
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[1.25, 3.125, 5.0, 6.875, 8.75, 12.625, 14.5, 16.375, 18.25],
        );
        assert_eq!(s.shots.len(), 9);
        close(s.reloads[0].start, 9.375);
        close(s.reloads[0].end, 11.375);
        // Compat (D-076): 1/(CT + reload) per shot, only shot 0 pays the charge, reloads on top.
        let d076 = CompatFlags::D076_CHARGE_WEAPONS;
        let f0 = firing(&opticor(), 0, &sv(&[]));
        let s = sched_with(d076, &f0, AttackRoles::NORMAL, 20.0);
        times(&fires(&s), &[2.0, 6.0, 10.0, 14.0, 18.0]);
        assert_eq!(s.shots.len(), 5);
        let s = sched_with(d076, &f, AttackRoles::NORMAL, 20.0);
        times(&fires(&s), &[1.25, 4.5, 7.75, 11.0, 14.25, 19.5]);
        assert_eq!(s.shots.len(), 6);
    }

    #[test]
    fn tv_06_04_bow_cycle_and_compat_d075() {
        let w = fixture(BOW);
        let f = firing(&w, 1, &sv(&[(StatKey::FireRate, 1.2)]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.227273, 1.104545, 1.981818]);
        assert_eq!(s.shots.len(), 23);
        // No reload lead on a bow: the reload starts at the shot.
        close(s.reloads[0].start, 0.227273);
        close(s.reloads[0].end, 0.877273);
        close(s.cycle.efr, 1.139896);
        close(s.cycle.duty, 1.0);
        let s = sched_with(CompatFlags::D075_BOW_CYCLE, &f, AttackRoles::NORMAL, 20.0);
        times(&fires(&s), &[0.227273, 1.754545, 3.281818, 4.809091]);
        assert_eq!(s.shots.len(), 13);
    }

    #[test]
    fn tv_06_05_vectis_no_lead_debt_and_first_flags() {
        let w = rifle(Trigger::Semi, 1.5, 1.0, 1.0);
        // (a) AE 0: cycle = R0, the shot at exactly 20.0 included, `first` on every shot, ρ = 1/(1.5 × 1.0).
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.0, 1.0, 2.0, 3.0]);
        assert_eq!(s.shots.len(), 21);
        assert!(s.shots.iter().all(|r| r.flags.contains(ShotFlags::FIRST)));
        close(s.cycle.duty, 0.666667);
        let s = sched_with(
            CompatFlags::D602_RELOAD_LEAD_NO_DELAY,
            &f,
            AttackRoles::NORMAL,
            20.0,
        );
        times(&fires(&s), &[0.0, 1.666667, 3.333333, 5.0]);
        assert_eq!(s.shots.len(), 13);
        // (b) AE 0.25 (c = 0.75): 4 shots per 3 magazines (`W:Ammo` L210-215).
        let f = firing(&w, 0, &sv(&[(StatKey::AmmoEff, 0.25)]));
        let s = sched(&f, 20.0);
        let want = [
            (0.0, 0.25, false, false),
            (0.666667, -0.5, true, true),
            (1.666667, -0.25, true, true),
            (2.666667, 0.0, true, true),
            (3.666667, 0.25, false, false),
            (4.333333, -0.5, true, true),
        ];
        for (r, (t, a, first, last)) in s.shots.iter().zip(want) {
            close(r.fire, t);
            close(r.ammo_after, a);
            assert_eq!(r.flags.contains(ShotFlags::FIRST), first, "{r:?}");
            assert_eq!(r.flags.contains(ShotFlags::LAST), last, "{r:?}");
        }
        let starts: Vec<f64> = s.reloads.iter().map(|r| r.start).collect();
        times(
            &starts,
            &[0.666667, 1.666667, 2.666667, 4.333333, 5.333333, 6.333333],
        );
        // a_left −0.5, −0.25, 0: the HUD counter is 0 at every reload, so every one is from empty.
        assert!(s.reloads.iter().all(|r| r.from_empty));
        assert_eq!(s.shots.len(), 23);
        // Steady: the post-reload ammo repeats after three magazines (E-6.28).
        let st = steady(&f);
        close(st.cycle.shots_per_mag, 4.0 / 3.0);
        close(st.cycle.t_mag + st.cycle.t_rel, 11.0 / 9.0);
    }

    #[test]
    fn tv_06_06_spool_gorgon() {
        let f = firing(&fixture(SPOOL), 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[
                0.0, 0.4, 0.660867, 0.854412, 1.008255, 1.135912, 1.245, 1.340236, 1.424741,
                1.504741,
            ],
        );
        close(s.shots[8].fire - s.shots[0].fire, 1.424741);
        close(s.reloads[0].start, 7.984741);
        close(s.reloads[0].end, 12.184741);
        assert_eq!(s.shots.len(), 178);
        // Spool reset at reload.
        assert_eq!(s.shots[90].spool_index, 0);
        close(s.shots[91].fire - s.shots[90].fire, 0.4);
        close(s.cycle.efr, 12.5);
        close(s.cycle.duty, 0.590903);
        let st = steady_with(CompatFlags::D079_SPOOL_UP, &f, AttackRoles::NORMAL);
        close(st.cycle.duty, 0.631579);
    }

    #[test]
    fn tv_06_07_beam_ramp_amprex() {
        let f = firing(&fixture(BEAM), 0, &sv(&[]));
        let s = sched(&f, 20.0);
        let ramp: Vec<f64> = s.shots.iter().map(|r| r.ramp).collect();
        times(
            &ramp,
            &[
                0.2, 0.311111, 0.422222, 0.533333, 0.644444, 0.755556, 0.866667, 0.977778, 1.0, 1.0,
            ],
        );
        reloads(&s, &[(16.666667, 19.266667)]);
        times(
            &ramp[200..],
            &[
                0.28, 0.391111, 0.502222, 0.613333, 0.724444, 0.835556, 0.946667, 1.0, 1.0,
            ],
        );
        let mag1: f64 = ramp[..200].iter().sum::<f64>() / 200.0;
        close(mag1, 0.983556);
        assert_eq!(s.shots.len(), 209);
        close(ramp.iter().sum::<f64>(), 203.004444);
        // HELD: no `last` flag (E-6.13).
        assert!(s.shots.iter().all(|r| !r.flags.contains(ShotFlags::LAST)));
        let st = steady(&f);
        close(st.means.ramp, 0.986467);
        close(st.cycle.duty, 0.865052);
        close(st.cycle.shots_per_mag, 200.0);
        // Compat D-078: no ramp.
        let s = sched_with(
            CompatFlags::D078_BEAM_DAMAGE_RAMP,
            &f,
            AttackRoles::NORMAL,
            20.0,
        );
        assert!(s.shots.iter().all(|r| (r.ramp - 1.0).abs() < 1e-12));
    }

    /// The MS = 1 counter of 06 E-6.16 over a schedule: decays first, then +1 per shot.
    fn counter(s: &Schedule) -> Vec<u64> {
        let mut c: u64 = 0;
        let mut d = 0usize;
        let mut out = Vec::new();
        for r in &s.shots {
            while d < s.sniper_decay.len() && grid(s.sniper_decay[d]) <= grid(r.hit) {
                c = c.saturating_sub(1);
                d += 1;
            }
            c += 1;
            out.push(c);
        }
        out
    }

    #[test]
    fn tv_06_08_sniper_combo_rubico() {
        let f = firing(&fixture(SNIPER), 0, &sv(&[]));
        let sn = f.sched.sniper.unwrap();
        assert_eq!(sn.min, 1);
        close(sn.reset, 2.0);
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[
                0.0, 0.374532, 0.749064, 1.123596, 1.498127, 4.272659, 4.647191, 5.021723,
                5.396255, 5.770787, 8.545318, 8.919850,
            ],
        );
        assert_eq!(s.shots.len(), 25);
        let c = counter(&s);
        assert_eq!(&c[..12], &[1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 9, 10]);
        let m: Vec<f64> = c[..12].iter().map(|&n| sniper_combo_mult(n, 1)).collect();
        assert_eq!(
            m,
            [1.5, 1.5, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.5, 2.5, 2.5]
        );
        // One decay per reload gap 2.774532 ≥ 2 (TV-06-44: 2,774,532 µs ≥ 2,000,000).
        close(s.sniper_decay[0], 1.498127 + 2.0);
        assert_eq!(grid(4.272659 - 1.498127 + 1e-7), 2_774_532);
        // (c) Lanka C_min 2: a count of 1 gives 1, of 2 gives 1.5 (E[M_snp] = 0.1 × 1 + 0.9 × 1.5 = 1.45).
        close(
            0.1 * sniper_combo_mult(1, 2) + 0.9 * sniper_combo_mult(2, 2),
            1.45,
        );
        close(sniper_combo_mult(26, 3), 2.0);
        close(sniper_combo_mult(27, 3), 2.5);
        close(sniper_combo_mult(u64::MAX, 1), 1.5 + 0.5 * 40.0);
    }

    #[test]
    fn tv_06_29_sniper_decay_over_a_long_reload() {
        // RS −0.4: T_rel 4.0; idle before shot 6 is 4.374532 ≥ 2·D_snp: two decays.
        let f = firing(&fixture(SNIPER), 0, &sv(&[(StatKey::ReloadSpeed, -0.4)]));
        close(f.reload_time, 4.0);
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[
                0.0, 0.374532, 0.749064, 1.123596, 1.498127, 5.872659, 6.247191,
            ],
        );
        assert_eq!(&counter(&s)[..8], &[1, 2, 3, 4, 5, 4, 5, 6]);
        let m: Vec<f64> = counter(&s)[..7]
            .iter()
            .map(|&n| sniper_combo_mult(n, 1))
            .collect();
        assert_eq!(m, [1.5, 1.5, 2.0, 2.0, 2.0, 2.0, 2.0]);
        // T-12 fixes M_snp: the counter is not walked; T-38 aiming off: not built.
        let mut fixed = f;
        fixed.sched.sniper.as_mut().unwrap().fixed = Some(3.0);
        assert!(sched(&fixed, 20.0).sniper_decay.is_empty());
        let mut off = f;
        off.sched.sniper.as_mut().unwrap().aiming = false;
        assert!(sched(&off, 20.0).sniper_decay.is_empty());
    }

    fn kohm(p_max: u8, rate: f64, start: f64, step: f64, shots: u16, mag: f64, r0: f64) -> Weapon {
        let mut w = rifle(Trigger::AutoSpool, rate, mag, r0);
        w.attacks[0].fire.kohm = Some(KohmSpec {
            max_pellets: p_max,
            start_frac: start,
        });
        w.attacks[0].fire.spool = Some(Spool {
            shots: Some(shots),
            start_frac: start,
            step: Some(step),
        });
        w
    }

    #[test]
    fn tv_06_09_30_45_kohm_family() {
        // Kohmak: 25 shots, 0.666667 left (HUD 1); pellets 1, 2, 3, 4, 5, 5; reload not from empty.
        let f = firing(&kohm(5, 5.0, 0.2, 0.32, 4, 40.0, 2.0), 0, &sv(&[]));
        let s = sched(&f, 20.0);
        let mag1: Vec<&ShotRec> = s.shots.iter().filter(|r| r.mag == 1).collect();
        assert_eq!(mag1.len(), 25);
        close(mag1[24].ammo_after, 0.666667);
        let pel: Vec<f64> = s.shots[..6].iter().map(|r| r.pellets).collect();
        assert_eq!(pel, [1.0, 2.0, 3.0, 4.0, 5.0, 5.0]);
        times(
            &fires(&s),
            &[0.0, 1.0, 1.384615, 1.622711, 1.822711, 2.022711],
        );
        reloads(&s, &[(6.022711, 8.022711), (14.045422, 16.045422)]);
        assert!(!s.reloads[0].from_empty);
        // TV-06-45: steady walked magazine = magazine 1, η_pel 0.92, T_cyc 8.022711, ρ 0.623231.
        let st = steady(&f);
        close(st.cycle.shots_per_mag, 25.0);
        close(st.means.pellets, 0.92);
        close(st.cycle.t_mag + st.cycle.t_rel, 8.022711);
        close(st.cycle.duty, 0.623231);
        close(
            st.means.pellets * 5.0 * st.cycle.shots_per_mag / (st.cycle.t_mag + st.cycle.t_rel),
            14.334307,
        );
        close(f.ammo_cost, 5.0 / 3.0);
        // Kohm (TV-06-09, -30): 66 shots, 243 rounds spent; first 13 shot times, pellets and costs.
        // s_sp = FR0(single)/FR0(full) = 0.7333/3.67 (displayed 0.199809), Δ_sp by the fallback (displayed 0.200048).
        let mut kw = kohm(12, 3.67, 0.7333 / 3.67, 0.0, 5, 245.0, 2.0);
        kw.attacks[0].fire.spool.as_mut().unwrap().step = None;
        let f = firing(&kw, 0, &sv(&[]));
        close(f.sched.spool.unwrap().start, 0.199809);
        close(f.sched.spool.unwrap().step, 0.200048);
        let s = sched(&f, 60.0);
        let mag1: Vec<&ShotRec> = s.shots.iter().filter(|r| r.mag == 1).collect();
        assert_eq!(mag1.len(), 66);
        close(245.0 - mag1[65].ammo_after, 243.0);
        times(
            &fires(&s),
            &[
                0.0, 1.363698, 2.045141, 2.499346, 2.839966, 3.112445, 3.384925, 3.657404,
                3.929884, 4.202363, 4.474843, 4.747322, 5.019802,
            ],
        );
        let pel: Vec<f64> = s.shots[..13].iter().map(|r| r.pellets).collect();
        assert_eq!(
            pel,
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 12.0
            ]
        );
        let cost: Vec<f64> = s.shots[..13].iter().map(|r| r.cost).collect();
        times(
            &cost,
            &[
                1.0, 1.0, 1.0, 1.333333, 1.666667, 2.0, 2.333333, 2.666667, 3.0, 3.333333,
                3.666667, 4.0, 4.0,
            ],
        );
        close(f.ammo_cost, 4.0);
        close(f.efr, 3.67);
        let st = steady(&f);
        close(st.cycle.shots_per_mag, 66.0);
        close(st.means.pellets, 0.916667);
    }

    #[test]
    fn tv_06_10_39_battery() {
        let mut w = rifle(Trigger::Auto, 12.0, 50.0, 0.0);
        w.attacks[0].ammo_cost = 0.5;
        battery(&mut w, 1.0, 1.0, 40.0);
        let f = firing(&w, 0, &sv(&[(StatKey::ReloadSpeed, 0.30)]));
        close(f.reload_time, 2.019231);
        let s = sched(&f, 20.0);
        close(s.reloads[0].start, 8.333333);
        close(s.reloads[0].end, 10.352564);
        assert_eq!(s.shots.len(), 200);
        close(s.cycle.duty, 0.804954);
        w.magazine.as_mut().unwrap().size = 80.0;
        let f = firing(&w, 0, &sv(&[]));
        close(f.reload_time, 3.0);
        close(f.duty, 0.816327);
        // TV-06-39 Dex Pixia: delay 0.25 (data), 50/s: T_rel 1.45, ρ 0.876507 (page 0.3 s: 0.872791).
        let mut d = rifle(Trigger::Auto, 5.83, 60.0, 0.0);
        battery(&mut d, 0.25, 0.0, 50.0);
        let f = firing(&d, 0, &sv(&[]));
        close(f.reload_time, 1.45);
        let s = sched(&f, 20.0);
        reloads(&s, &[(10.291595, 11.741595)]);
        assert_eq!(s.shots.len(), 109);
        close(s.cycle.duty, 0.876507);
        battery(&mut d, 0.3, 0.0, 50.0);
        close(firing(&d, 0, &sv(&[])).duty, 0.872791);
    }

    #[test]
    fn tv_06_12_window_boundary_and_slow_fire() {
        let f = firing(&rifle(Trigger::Semi, 0.3, 5.0, 1.0), 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[0.0, 3.333333, 6.666667, 10.0, 13.333333, 17.666667],
        );
        assert_eq!(s.shots.len(), 6);
        reloads(&s, &[(16.666667, 17.666667)]);
        assert_eq!(sched(&f, 1.0).shots.len(), 1);
    }

    #[test]
    fn tv_06_14_peacemaker() {
        let mut w = fixture(EXALTED);
        w.attacks[0].fire.rate = 14.8;
        w.attacks[0].fire.peacemaker = Some(PeacemakerSpec {
            ramp_start: 0.25,
            ramp_time: 3.5,
            burst: 2,
            step: 0.075,
            max_bursts: 20,
        });
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[0.0, 0.27027, 0.489706, 0.680071, 0.850813, 1.007104],
        );
        assert_eq!(s.shots.iter().filter(|r| r.fire < 3.5).count(), 32);
        close(s.shots[32].fire, 3.523650);
        assert_eq!(s.shots.len(), 276);
        assert!(s.reloads.is_empty());
        let pm = f.sched.peacemaker.unwrap();
        let m: Vec<f64> = s.shots[..4]
            .iter()
            .map(|r| peacemaker_mult(r.peacemaker_burst, &pm))
            .collect();
        times(&m, &[1.075, 1.075, 1.15, 1.15]);
        close(
            peacemaker_mult(s.shots[37].peacemaker_burst, &pm),
            1.0 + 0.075 * 19.0,
        );
        assert!(
            s.shots[38..]
                .iter()
                .all(|r| (peacemaker_mult(r.peacemaker_burst, &pm) - 2.5).abs() < 1e-12)
        );
        let st = steady(&f);
        close(st.means.peacemaker, 2.5);
        close(st.cycle.efr, 14.8);
        close(st.cycle.duty, 1.0);
    }

    #[test]
    fn tv_06_15_incarnon_form() {
        // Lex Incarnon Form FR0 0.67, Mag_inc 20, SEMI: shots k/0.67; 14 in 20 s; the form ends after 20 shots.
        let mut w = fixture(RIFLE);
        let mut form = w.attacks[0].clone();
        form.key.idx = 1;
        form.key.slug = "incarnon_form".into();
        form.roles = AttackRoles::INCARNON_FORM;
        form.magazine_override = Some(20.0);
        form.fire.trigger = Trigger::Semi;
        form.fire.rate = 0.67;
        w.attacks.push(form);
        let f = firing(&w, 1, &sv(&[]));
        assert_eq!(sched_at(&w, 1, &f, 20.0).shots.len(), 14);
        let s = sched_at(&w, 1, &f, 60.0);
        assert_eq!(s.shots.len(), 20);
        close(s.shots[19].fire, 28.358209);
        assert!(s.reloads.is_empty());
        assert!(s.shots.iter().all(|r| !r.flags.contains(ShotFlags::FIRST)));
        // T-39: the schedule starts at τ = T_sw; ρ = T_form / (T_form + 2·T_sw).
        let mut t39 = f;
        t39.sched.form.as_mut().unwrap().switch_counted = true;
        let s = sched_at(&w, 1, &t39, 60.0);
        close(s.shots[0].fire, 2.15);
        let st = steady_cycle(
            &ctx(CompatFlags::empty()),
            AttackIdx(1),
            w.attacks[1].roles,
            &t39,
        );
        let t_form = 20.0 / 0.67;
        close(st.cycle.duty, t_form / (t_form + 2.0 * 2.15));
        // Compat D-601: the spent form reloads with T_sw and keeps firing.
        let s = schedule_firing(
            &ctx(CompatFlags::D601_INCARNON_FORM_MAGAZINE),
            AttackIdx(1),
            w.attacks[1].roles,
            &f,
            60.0,
        );
        assert!(s.shots.len() > 20);
        close(s.reloads[0].end - s.reloads[0].start, 2.15);
        // Furis Incarnon Form (HELD FR0 12, Mag_inc 280, AmmoCost 1): last tick at 23.25 s.
        let fw = fixture(PISTOL_FORM);
        let f = firing(&fw, 1, &sv(&[]));
        let s = sched_at(&fw, 1, &f, 60.0);
        assert_eq!(s.shots.len(), 280);
        close(s.shots[279].fire, 23.25);
    }

    #[test]
    fn tv_06_17_mag_burst() {
        // Pandero "Alt-Fire": one burst of 8, the BurstReloadDelay lead, then the next burst.
        let mut w = rifle(Trigger::MagBurst, 4.17, 8.0, 1.0);
        w.attacks[0].fire.burst = Some(Burst {
            count: 1,
            delay: 0.1,
        });
        w.attacks[0].fire.burst_reload_delay = Some(0.24);
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 1.94]);
        close(s.reloads[0].start, 0.94);
        close(s.reloads[0].end, 1.94);
        close(s.reloads[1].start, 2.88);
        close(s.reloads[1].end, 3.88);
        assert_eq!(s.shots.len(), 87);
        close(s.cycle.efr, 8.512376);
        close(s.cycle.t_mag + s.cycle.t_rel, 1.94);
        close(s.cycle.duty, 0.484437);
        // Tenet Detron "Burst Shot" (no BurstReloadDelay): lead 1/FR.
        let mut d = rifle(Trigger::MagBurst, 2.0, 6.0, 1.05);
        d.attacks[0].fire.burst = Some(Burst {
            count: 1,
            delay: 0.12,
        });
        let s = sched(&firing(&d, 0, &sv(&[])), 20.0);
        close(s.shots[5].fire, 0.6);
        close(s.reloads[0].start, 1.1);
        close(s.reloads[0].end, 2.15);
        close(s.reloads[1].start, 3.25);
        close(s.reloads[1].end, 4.3);
        assert_eq!(s.shots.len(), 60);
    }

    #[test]
    fn mag_burst_in_an_infinite_ammo_state() {
        // Pandero "Alt-Fire" with an infinite-ammo source on from t = 0 (Arcane Pistoleer under `all_max`): the walk
        // fires bursts of the 8 shots a full magazine pays (CONTRACTS.md "T08a" R3), and the steady EFR uses that BC:
        // 8 / (1/4.17 + 7 × 0.1) = 8.512376, finite (N_mag = ∞ would give ∞/∞).
        let mut w = rifle(Trigger::MagBurst, 4.17, 8.0, 1.0);
        w.attacks[0].fire.burst = Some(Burst {
            count: 1,
            delay: 0.1,
        });
        w.attacks[0].fire.burst_reload_delay = Some(0.24);
        let inf = sv(&[(StatKey::InfiniteAmmo, 1.0)]);
        let f = firing(&w, 0, &inf);
        close(f.efr, 8.512376);
        assert!(f.t_mag.is_infinite());
        close(f.duty, 1.0);
        let s = sched(&f, 2.0);
        assert!(s.reloads.is_empty());
        times(
            &fires(&s),
            &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.7 + 1.0 / 4.17],
        );
        assert_eq!((s.shots[7].burst_pos, s.shots[8].burst_pos), (7, 0));
        close(s.cycle.efr, 8.512376);
        // Instant bursts (BD 0): EFR 8·FR, and the event bound stays finite (bursts are at least 1/FR apart).
        w.attacks[0].fire.burst = Some(Burst {
            count: 1,
            delay: 0.0,
        });
        let f = firing(&w, 0, &inf);
        close(f.efr, 8.0 * 4.17);
        let s = sched(&f, 20.0);
        assert_eq!(s.shots.len(), 84 * 8);
        let bound = firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &f, 20.0).unwrap();
        assert!(bound >= s.shots.len() as u64, "{bound}");
    }

    #[test]
    fn bow_nock_cycle_marked_infinite_and_infinite_ammo_state() {
        // An exalted bow marked infinite keeps its nock (06 §11.3 "Mag 1 nock cycle kept", E-6.26): CT 0.5 + T_rel
        // 0.65, every shot ends its Mag-1 magazine (`first` and `last`), as an ordinary bow (TV-06-04).
        let mut w = fixture(BOW);
        w.traits |= WeaponTraits::INFINITE_AMMO;
        w.magazine.as_mut().unwrap().size = 0.0;
        let f = firing(&w, 1, &sv(&[]));
        let s = sched_at(&w, 1, &f, 5.0);
        times(&fires(&s), &[0.5, 1.65, 2.8, 3.95]);
        first_reloads(&s, &[(0.5, 1.15), (1.65, 2.3)]);
        assert!(
            s.shots
                .iter()
                .all(|r| r.flags.contains(ShotFlags::FIRST.union(ShotFlags::LAST)))
        );
        close(s.cycle.efr, 1.0 / 1.15);
        close(s.cycle.duty, 1.0);
        // An ordinary bow in an infinite-ammo state (c = 0): no magazine end, so no nock (E-6.11); the steady EFR is
        // the walk's cadence 1/(CT + 1/FR) (CONTRACTS.md "T08a" R6), under D-075 the compat walk's 1/(CT + T_rel).
        let b = fixture(BOW);
        let f = firing(&b, 1, &sv(&[(StatKey::InfiniteAmmo, 1.0)]));
        let s = sched_at(&b, 1, &f, 5.0);
        times(&fires(&s), &[0.5, 2.0, 3.5, 5.0]);
        assert!(s.reloads.is_empty());
        close(f.efr, 1.0 / 1.5);
        close(s.cycle.efr, 1.0 / (s.shots[1].fire - s.shots[0].fire));
        let compat = CompatFlags::D075_BOW_CYCLE;
        let s = schedule_firing(&ctx(compat), AttackIdx(1), b.attacks[1].roles, &f, 5.0);
        times(&fires(&s), &[0.5, 1.65, 2.8, 3.95]);
        close(s.cycle.efr, 1.0 / 1.15);
    }

    #[test]
    fn tv_06_18_instant_burst() {
        let mut w = rifle(Trigger::Burst, 1.83, 90.0, 4.0);
        w.attacks[0].fire.burst = Some(Burst {
            count: 2,
            delay: 0.0,
        });
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 30.0);
        times(&fires(&s), &[0.0, 0.0, 0.546448, 0.546448, 1.092896]);
        let ammo: Vec<f64> = s.shots[..3].iter().map(|r| r.ammo_after).collect();
        assert_eq!(ammo, [89.0, 88.0, 87.0]);
        close(s.shots[89].fire, 24.043716);
        assert!(s.shots[89].flags.contains(ShotFlags::LAST));
        close(s.reloads[0].start, 24.590164);
        close(s.reloads[0].end, 28.590164);
        assert_eq!(sched(&f, 20.0).shots.len(), 74);
    }

    #[test]
    fn tv_06_19_per_shell_reload_strun() {
        let mut w = rifle(Trigger::Semi, 2.5, 6.0, 0.0);
        w.reload = ReloadSpec::PerShell {
            start_end: 0.75,
            per_shell: 0.5,
        };
        let f = firing(
            &w,
            0,
            &sv(&[(StatKey::Magazine, 0.6), (StatKey::ReloadSpeed, 0.30)]),
        );
        close(f.magazine, 10.0);
        close(f.reload_time, 4.423077);
        let s = sched(&f, 20.0);
        times(
            &fires(&s)[..10],
            &[0.0, 0.4, 0.8, 1.2, 1.6, 2.0, 2.4, 2.8, 3.2, 3.6],
        );
        reloads(&s, &[(4.0, 8.423077), (12.423077, 16.846154)]);
        assert_eq!(s.shots.len(), 28);
    }

    #[test]
    fn tv_06_20_battery_non_empty_and_debt() {
        // (b) Synthetic cost 2, RS 0.30: 10 shots, a_left 1, not from empty.
        let mut w = rifle(Trigger::Auto, 12.0, 21.0, 0.0);
        battery(&mut w, 0.2, 2.0, 42.0);
        w.attacks[0].ammo_cost = 2.0;
        let f = firing(&w, 0, &sv(&[(StatKey::ReloadSpeed, 0.30)]));
        let s = sched(&f, 20.0);
        assert_eq!(s.shots.iter().filter(|r| r.mag == 1).count(), 10);
        close(s.reloads[0].ammo_before, 1.0);
        assert!(!s.reloads[0].from_empty);
        close(s.reloads[0].reloaded_fraction, 20.0 / 21.0);
        close(s.reloads[0].start, 0.833333);
        close(s.reloads[0].end, 1.509524);
        close(s.reloads[1].start, 2.342857);
        close(s.reloads[1].end, 3.019048);
        assert_eq!(s.shots.len(), 135);
        // (c) AE 0.35 (c 0.65), RS 0: 33 shots, a_left −0.45, T_rel 2.510714, every magazine identical.
        w.attacks[0].ammo_cost = 1.0;
        let f = firing(&w, 0, &sv(&[(StatKey::AmmoEff, 0.35)]));
        let s = sched(&f, 20.0);
        assert_eq!(s.shots.iter().filter(|r| r.mag == 1).count(), 33);
        close(s.reloads[0].ammo_before, -0.45);
        assert!(s.reloads[0].from_empty);
        first_reloads(
            &s,
            &[
                (2.75, 5.260714),
                (8.010714, 10.521429),
                (13.271429, 15.782143),
            ],
        );
        assert_eq!(s.shots.len(), 132);
        close(s.shots[33].ammo_before, 21.0);
    }

    #[test]
    fn tv_06_21_whole_magazine_attacks() {
        // (a) Tenet Tetra "Grenade Impact": SEMI FR0 1.33, cost = the magazine, attack Reload 1.8.
        let mut w = rifle(Trigger::Semi, 1.33, 80.0, 1.0);
        w.attacks[0].roles = AttackRoles::ALT | AttackRoles::WHOLE_MAGAZINE;
        w.attacks[0].reload_override = Some(1.8);
        let f = firing(&w, 0, &sv(&[]));
        let roles = w.attacks[0].roles;
        let s = sched_with(CompatFlags::empty(), &f, roles, 20.0);
        times(
            &fires(&s),
            &[
                0.0, 2.55188, 5.103759, 7.655639, 10.207519, 12.759398, 15.311278, 17.863158,
            ],
        );
        assert_eq!(s.shots.len(), 8);
        close(s.shots[0].cost, 80.0);
        close(s.reloads[0].start, 0.75188);
        close(s.reloads[0].end, 2.55188);
        assert!(s.shots.iter().all(|r| !r.flags.contains(ShotFlags::LAST)));
        let st = steady_with(CompatFlags::empty(), &f, roles);
        close(st.cycle.t_mag + st.cycle.t_rel, 2.55188);
        close(st.cycle.shots_per_mag, 1.0);
        // An infinite-ammo uptime u = 0.5 (06 §5.9 expected cost c·(1 − u)): c = Mag·(1 − u) = 40, so the magazine
        // ends by E-6.8 after two shots (Decision, CONTRACTS.md "T08a" R3).
        let f = firing(&w, 0, &sv(&[(StatKey::InfiniteAmmo, 0.5)]));
        close(f.ammo_cost, 40.0);
        let s = sched_with(CompatFlags::empty(), &f, roles, 20.0);
        times(&fires(&s), &[0.0, 1.0 / 1.33, 2.0 / 1.33 + 1.8]);
        first_reloads(&s, &[(2.0 / 1.33, 2.0 / 1.33 + 1.8)]);
        assert!(s.reloads[0].from_empty);
        assert!(s.shots.iter().all(|r| !r.flags.contains(ShotFlags::LAST)));
        close(
            steady_with(CompatFlags::empty(), &f, roles)
                .cycle
                .shots_per_mag,
            2.0,
        );
        // (b) Tenet Plinx "Alt-Fire": CHARGE CT0 0.8, FR0 1, Mag 10, T_rel 2.5.
        let mut p = rifle(Trigger::Charge, 1.0, 10.0, 1.0);
        p.attacks[0].fire.charge_time = Some(0.8);
        p.attacks[0].roles = AttackRoles::ALT | AttackRoles::WHOLE_MAGAZINE;
        p.attacks[0].reload_override = Some(2.5);
        let f = firing(&p, 0, &sv(&[]));
        let s = sched_with(CompatFlags::empty(), &f, p.attacks[0].roles, 20.0);
        times(&fires(&s), &[0.8, 5.1, 9.4, 13.7, 18.0]);
        assert_eq!(s.shots.len(), 5);
        close(s.reloads[0].start, 1.8);
        close(s.reloads[0].end, 4.3);
        let st = steady_with(CompatFlags::empty(), &f, p.attacks[0].roles);
        close(st.cycle.t_mag + st.cycle.t_rel, 4.3);
    }

    #[test]
    fn tv_06_22_lanka() {
        let mut w = rifle(Trigger::Charge, f64::INFINITY, 10.0, 2.0);
        w.attacks[0].fire.charge_time = Some(1.0);
        w.attacks[0].sniper_combo = Some(wfd_model::SniperComboSpec {
            min: Some(2.0),
            reset: 6.0,
        });
        let f = firing(&w, 0, &sv(&[]));
        assert!(f.fire_rate.is_infinite());
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 13.0, 14.0, 15.0, 16.0, 17.0,
                18.0, 19.0, 20.0,
            ],
        );
        assert_eq!(s.shots.len(), 18);
        reloads(&s, &[(10.0, 12.0)]);
        close(s.cycle.efr, 1.0);
        close(s.cycle.t_mag + s.cycle.t_rel, 12.0);
        close(s.cycle.duty, 0.833333);
        // The longest idle gap (3 s) is below D_snp = 6 s: no decay.
        assert!(s.sniper_decay.is_empty());
    }

    #[test]
    fn tv_06_23_epitaph() {
        let mut w = rifle(Trigger::Charge, 1.5, 1.0, 1.0);
        w.reload = ReloadSpec::None;
        w.attacks[0].fire.charge_time = Some(0.36);
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.36, 1.386667, 2.413333]);
        assert_eq!(s.shots.len(), 20);
        close(s.shots[19].fire, 19.866667);
        assert!(s.reloads.is_empty());
        assert!(
            s.shots
                .iter()
                .all(|r| r.flags.contains(ShotFlags::FIRST) && !r.flags.contains(ShotFlags::LAST))
        );
        close(s.cycle.efr, 0.974026);
        close(s.cycle.duty, 1.0);
        let st = steady(&f);
        close(st.means.first, 1.0);
        w.attacks[0].fire.trigger = Trigger::Semi;
        w.attacks[0].fire.charge_time = None;
        assert_eq!(sched(&firing(&w, 0, &sv(&[])), 20.0).shots.len(), 31);
    }

    #[test]
    fn tv_06_24_infinite_ammo_from_the_fresh_state() {
        let w = rifle(Trigger::Semi, 1.08, 6.0, 1.0);
        let f = firing(&w, 0, &sv(&[(StatKey::InfiniteAmmo, 1.0)]));
        let s = sched(&f, 20.0);
        assert_eq!(s.shots.len(), 22);
        close(s.shots[21].fire, 19.444444);
        assert!(s.reloads.is_empty());
        // The HUD counter stays 6: no shot is `first` (E-6.13).
        assert!(
            s.shots
                .iter()
                .all(|r| r.flags.0 == 0 && (r.ammo_after - 6.0).abs() < 1e-12)
        );
    }

    #[test]
    fn tv_06_25_child_delay_at_the_window_edge() {
        let w = fixture(BOW_CHILDREN);
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        assert_eq!(s.shots.len(), 11);
        close(s.shots[10].fire, 19.2);
        let blast: Vec<&ChildHits> = s
            .children
            .iter()
            .filter(|c| c.attack == AttackIdx(1))
            .collect();
        assert_eq!(blast.len(), 11);
        assert!(
            blast
                .iter()
                .all(|c| c.times.len() == 1 && (c.count - 1.0).abs() < 1e-12)
        );
        let bubble: Vec<f64> = s
            .children
            .iter()
            .filter(|c| c.attack == AttackIdx(2))
            .flat_map(|c| c.times.iter().copied())
            .collect();
        close(*bubble.last().unwrap(), 20.5);
        assert_eq!(
            bubble.iter().filter(|t| grid(**t) <= grid(20.0)).count(),
            10
        );
        // Out of range (06 §8.4): shots and ammo, no children.
        let mut oor = f;
        oor.sched.out_of_range = true;
        let s = sched(&oor, 20.0);
        assert_eq!(s.shots.len(), 11);
        assert!(s.children.is_empty());
    }

    #[test]
    fn tv_06_26_lingering_effects() {
        let land = |s: &Schedule| {
            let all: Vec<f64> = s
                .children
                .iter()
                .flat_map(|c| c.times.iter().copied())
                .collect();
            (
                all.len(),
                all.iter().filter(|t| grid(**t) <= grid(20.0)).count(),
            )
        };
        // (a) Torid "Poison Cloud" D_e 10, FireRate 1: 200 ticks spawned by 20 shots, 165 land ≤ 20.
        let w = fixture(LAUNCHER_CLOUD);
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(
            &fires(&s),
            &[0.0, 0.666667, 1.333333, 2.0, 2.666667, 5.033333, 5.7],
        );
        assert_eq!(s.shots.len(), 20);
        assert_eq!(land(&s), (200, 165));
        times(&s.children[0].times, &[0.0, 1.0, 2.0, 3.0]);
        // (b) Napalm-like blaze (6 ticks, 1/s) on a Mag-3 launcher with R0 2.1: 82 land ≤ 20, 8 pending.
        let mut n = fixture(LAUNCHER_CLOUD);
        n.magazine.as_mut().unwrap().size = 3.0;
        n.reload = ReloadSpec::Standard { time: 2.1 };
        let l = n.attacks[1].lingering.as_mut().unwrap();
        l.effect_duration = 6.0;
        l.tick_rate = 1.0;
        let s = sched(&firing(&n, 0, &sv(&[])), 20.0);
        times(&fires(&s), &[0.0, 0.666667, 1.333333, 4.1, 4.766667]);
        assert_eq!(s.shots.len(), 15);
        assert_eq!(land(&s), (90, 82));
        // (c) Tysis "Corrosive DoT" (FireRate 0, D_e 2): 2 ticks at h and h + 1.
        let mut t = fixture(LAUNCHER_CLOUD);
        let l = t.attacks[1].lingering.as_mut().unwrap();
        l.effect_duration = 2.0;
        l.tick_rate = 0.0;
        let s = sched(&firing(&t, 0, &sv(&[])), 20.0);
        times(&s.children[1].times, &[0.666667, 1.666667]);
        assert_eq!(s.children[1].times.len(), 2);
    }

    #[test]
    fn tv_06_27_child_records_per_shot() {
        // Kuva Bramma chain: radial 1, contact 3 (split), explosion 1 per contact; times hang off the parent link.
        let mut w = fixture(BOW_CHILDREN);
        let mut contact = w.attacks[1].clone();
        contact.key.idx = 3;
        contact.parent = Some(AttackIdx(0));
        contact.multishot = 3.0;
        contact.shot = ShotType::Projectile;
        contact.explosion_delay = Some(0.5);
        let mut explosion = w.attacks[1].clone();
        explosion.key.idx = 4;
        explosion.parent = Some(AttackIdx(3));
        explosion.multishot = 3.0;
        explosion.explosion_delay = Some(0.25);
        w.attacks.push(contact);
        w.attacks.push(explosion);
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 2.0);
        assert_eq!(s.shots.len(), 1);
        let rec = |a: u8| {
            s.children
                .iter()
                .find(|c| c.attack == AttackIdx(a))
                .unwrap()
        };
        close(rec(3).count, 3.0);
        close(rec(4).count, 1.0);
        close(rec(3).times[0], 1.2 + 0.5);
        close(rec(4).times[0], 1.2 + 0.5 + 0.25);
        assert!(s.children.iter().all(|c| c.parent == 0));
        assert!(s.children.iter().all(|c| !c.headshot_gate && !c.stun_gate));
    }

    #[test]
    fn tv_06_27_zymos_child_hits_carry_both_gates() {
        // Zymos per projectile: "Headshot Explosion" 1 at h + 1.1, 6 "Homing Spore Contact", 6 "Homing Spore
        // Explosion" (1 per contact). Every record carries the headshot gate and the stun gate (inherited through the
        // chain), so a consumer reading ChildHits alone gets 0 / 0 on a body hit and 1 / 0 on an overguarded target
        // (the gates are applied by the evaluators, T15a and T16).
        let mut w = fixture(BOW_CHILDREN);
        w.attacks.truncate(1);
        let child = fixture(BOW_CHILDREN).attacks[1].clone();
        let mut hx = child.clone();
        hx.key.idx = 1;
        hx.roles = AttackRoles::RADIAL
            | AttackRoles::CHILD
            | AttackRoles::HEADSHOT_ONLY
            | AttackRoles::STUN_GATED;
        hx.explosion_delay = Some(1.1);
        let mut contact = child.clone();
        contact.key.idx = 2;
        contact.shot = ShotType::Projectile;
        contact.parent = Some(AttackIdx(1));
        contact.multishot = 6.0;
        let mut spore = child;
        spore.key.idx = 3;
        spore.parent = Some(AttackIdx(2));
        spore.multishot = 6.0;
        w.attacks.extend([hx, contact, spore]);
        let s = sched(&firing(&w, 0, &sv(&[])), 2.0);
        assert_eq!(s.shots.len(), 1);
        let got: Vec<(AttackIdx, f64, bool, bool)> = s
            .children
            .iter()
            .map(|c| (c.attack, c.count, c.headshot_gate, c.stun_gate))
            .collect();
        assert_eq!(
            got,
            [
                (AttackIdx(1), 1.0, true, true),
                (AttackIdx(2), 6.0, true, true),
                (AttackIdx(3), 1.0, true, true)
            ]
        );
        assert!(
            s.children
                .iter()
                .all(|c| (c.times[0] - (1.2 + 1.1)).abs() < 1e-9)
        );
    }

    #[test]
    fn tv_06_28_beam_ramp_across_a_short_reload() {
        let mut w = fixture(BEAM);
        w.magazine.as_mut().unwrap().size = 20.0;
        for (r0, want) in [(0.5, vec![1.0, 1.0]), (1.3, vec![0.8, 0.911111])] {
            w.reload = ReloadSpec::Standard { time: r0 };
            let s = sched(&firing(&w, 0, &sv(&[])), 10.0);
            times(
                &s.shots[..8].iter().map(|r| r.ramp).collect::<Vec<_>>(),
                &[
                    0.2, 0.311111, 0.422222, 0.533333, 0.644444, 0.755556, 0.866667, 0.977778,
                ],
            );
            close(s.reloads[0].start, 3.333333);
            close(s.reloads[0].end, 3.333333 + r0);
            times(&[s.shots[40].ramp, s.shots[41].ramp], &want);
        }
    }

    fn tigris(mag: f64, r0: f64) -> Weapon {
        rifle(Trigger::Duplex, 2.0, mag, r0)
    }

    #[test]
    fn tv_06_31_duplex_both_readings() {
        let f = firing(&tigris(2.0, 1.8), 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.0, 0.0, 2.3, 2.3]);
        assert!(s.shots[1].flags.contains(ShotFlags::RELEASE));
        assert_eq!(s.shots[1].burst_pos, 1);
        assert_eq!(s.shots[1].burst, 0);
        first_reloads(&s, &[(0.5, 2.3)]);
        assert_eq!(s.shots.len(), 18);
        close(s.cycle.efr, 4.0);
        close(s.cycle.t_mag + s.cycle.t_rel, 2.3);
        close(s.cycle.duty, 0.217391);
        close(s.cycle.duty * s.cycle.efr, 0.869565);
        // Compat (D-608): per-shot FR as SEMI.
        let d608 = CompatFlags::D608_DUPLEX_CADENCE;
        let s = sched_with(d608, &f, AttackRoles::NORMAL, 20.0);
        times(&fires(&s), &[0.0, 0.5, 2.8, 3.3]);
        close(s.reloads[0].start, 1.0);
        close(s.reloads[0].end, 2.8);
        assert_eq!(s.shots.len(), 15);
        let st = steady_with(d608, &f, AttackRoles::NORMAL);
        close(st.cycle.efr, 2.0);
        close(st.cycle.duty, 0.357143);
        close(st.cycle.duty * st.cycle.efr, 0.714286);
        // Odd magazine: the press shot alone ends it; lead 1/FR_trig; T_cyc = ceil(3/2)/2 + 1.0 = 2.0.
        let f = firing(&tigris(3.0, 1.0), 0, &sv(&[]));
        let s = sched(&f, 3.0);
        times(&fires(&s), &[0.0, 0.0, 0.5, 2.0, 2.0, 2.5]);
        first_reloads(&s, &[(1.0, 2.0)]);
        close(s.cycle.t_mag + s.cycle.t_rel, 2.0);
    }

    #[test]
    fn tv_06_34_spring_loaded_chamber_three_modes() {
        let w = fixture(RIFLE);
        // none
        let f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        reloads(&s, &[(7.82881, 9.97881), (17.80762, 19.95762)]);
        assert_eq!(s.shots.len(), 151);
        // all_max: FR 16.765 throughout.
        let s = sched(&firing(&w, 0, &sv(&[(StatKey::FireRate, 0.75)])), 20.0);
        reloads(
            &s,
            &[
                (4.473606, 6.623606),
                (11.097211, 13.247211),
                (17.720817, 19.870817),
            ],
        );
        assert_eq!(s.shots.len(), 228);
        // simulated: on from each reload start for 9 s.
        let mut sim = f;
        sim.sched.timing_buffs[0] = TimingBuff {
            trigger: TimingTrigger::Reload,
            duration: 9.0,
            add: TimingSums {
                fire: 0.75,
                ..TimingSums::default()
            },
        };
        sim.sched.n_timing_buffs = 1;
        let s = sched(&sim, 20.0);
        close(s.shots[74].fire, 7.724426);
        close(s.shots[149].fire, 14.392768);
        reloads(&s, &[(7.82881, 9.97881), (14.452416, 16.602416)]);
        assert_eq!(s.shots.len(), 207);
        close(s.shots[100].rate, 16.765);
        // The steady magazine is magazine 2 (buffed from its reload start).
        let st = steady(&sim);
        close(st.cycle.t_mag, 74.0 / 16.765 + 1.0 / 16.765 - 0.0);
        assert!(firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &sim, 20.0).unwrap() >= 207);
    }

    #[test]
    fn tv_06_35_onos_form_charge_attack() {
        let mut w = fixture(PISTOL_FORM);
        w.attacks[1].magazine_override = Some(350.0);
        let mut charge = w.attacks[1].clone();
        charge.key.idx = 2;
        charge.magazine_override = None;
        charge.ammo_cost = 50.0;
        charge.fire.trigger = Trigger::Charge;
        charge.fire.rate = 0.25;
        charge.fire.held = None;
        w.attacks.push(charge);
        let f = firing(&w, 2, &sv(&[]));
        let s = sched_at(&w, 2, &f, 20.0);
        times(&fires(&s), &[0.0, 4.0, 8.0, 12.0, 16.0, 20.0]);
        assert_eq!(s.shots.len(), 6);
        let s = sched_at(&w, 2, &f, 60.0);
        assert_eq!(s.shots.len(), 7);
        close(s.shots[6].fire, 24.0);
    }

    #[test]
    fn tv_06_36_bow_incarnon_form() {
        let mut w = fixture(BOW);
        let mut form = w.attacks[1].clone();
        form.key.idx = 2;
        form.roles = AttackRoles::INCARNON_FORM;
        form.magazine_override = Some(20.0);
        form.fire.charge_time = Some(0.8);
        w.attacks.push(form);
        let f = firing(&w, 2, &sv(&[]));
        assert!(!f.sched.bow);
        let s = sched_at(&w, 2, &f, 60.0);
        times(&fires(&s), &[0.8, 2.6, 4.4]);
        assert_eq!(s.shots.len(), 20);
        close(s.shots[19].fire, 35.0);
        assert!(s.reloads.is_empty());
        assert_eq!(sched_at(&w, 2, &f, 20.0).shots.len(), 11);
    }

    #[test]
    fn tv_06_37_speargun_throw() {
        let mut w = fixture(RIFLE);
        w.attacks[0].roles =
            AttackRoles::ALT | AttackRoles::RETURNING | AttackRoles::SPEARGUN_THROW;
        w.attacks[0].reload_override = Some(2.0);
        let f = firing(&w, 0, &sv(&[]));
        let s = sched_with(CompatFlags::empty(), &f, w.attacks[0].roles, 20.0);
        times(&fires(&s), &[0.0, 2.0, 4.0, 6.0]);
        assert_eq!(s.shots.len(), 11);
        assert!(s.reloads.is_empty());
        assert!(s.shots.iter().all(|r| r.cost == 0.0));
    }

    #[test]
    fn tv_06_38_munitions_grit_expected_form_cost() {
        // Braton Prime "Incarnon Form": Mag_inc 200, FR0 5.67, c = cost0·MS/MS0 = 1.2 (set at L3): 166 shots, 0.8
        // left, the last at 29.100529; 114 in 20 s. The normal form keeps c = 1 (75 shots per magazine).
        let mut w = fixture(RIFLE);
        let mut form = w.attacks[0].clone();
        form.key.idx = 1;
        form.roles = AttackRoles::INCARNON_FORM;
        form.magazine_override = Some(200.0);
        form.fire.rate = 5.67;
        w.attacks.push(form);
        let mut f = firing(&w, 1, &sv(&[]));
        f.sched.timing.cost0 = 1.2;
        let s = sched_at(&w, 1, &f, 60.0);
        assert_eq!(s.shots.len(), 166);
        close(s.shots[165].ammo_after, 0.8);
        close(s.shots[165].fire, 29.100529);
        assert_eq!(sched_at(&w, 1, &f, 20.0).shots.len(), 114);
        let n = sched(&firing(&w, 0, &sv(&[])), 20.0);
        assert_eq!(n.shots.iter().filter(|r| r.mag == 1).count(), 75);
    }

    #[test]
    fn tv_06_40_cestra_spool_override() {
        let mut w = rifle(Trigger::AutoSpool, 8.33, 60.0, 2.0);
        w.attacks[0].fire.spool = Some(Spool {
            shots: Some(6),
            start_frac: 0.6,
            step: Some(0.08),
        });
        let s = sched(&firing(&w, 0, &sv(&[])), 20.0);
        times(
            &fires(&s),
            &[
                0.0, 0.20008, 0.376621, 0.534579, 0.677493, 0.80798, 0.928028, 1.048076,
            ],
        );
        reloads(&s, &[(7.410621, 9.410621), (16.821243, 18.821243)]);
        assert_eq!(s.shots.len(), 129);
    }

    fn arbucep() -> Weapon {
        let mut w = rifle(Trigger::Semi, 1.5, 36.0, 0.0);
        battery(&mut w, 1.0, 1.0, 50.0);
        let child = fixture(BOW_CHILDREN).attacks[1].clone();
        w.attacks[0].shot = ShotType::Projectile;
        for i in 1..6u8 {
            let mut m = w.attacks[0].clone();
            m.key.idx = i;
            w.attacks.push(m);
        }
        for i in 0..6u8 {
            let mut c = child.clone();
            c.key.idx = 6 + i;
            c.parent = Some(AttackIdx(i));
            w.attacks.push(c);
        }
        w.groups.clear();
        w.groups.push(AttackGroup {
            members: (0..6u8).map(AttackIdx).collect(),
            combinable: false,
            summed: true,
            volley: true,
        });
        w
    }

    #[test]
    fn tv_06_41_arbucep_volley() {
        let w = arbucep();
        let f = firing(&w, 0, &sv(&[]));
        close(f.reload_time, 1.72);
        let s = sched(&f, 20.0);
        let volleys: Vec<f64> = s
            .shots
            .iter()
            .filter(|r| r.attack == AttackIdx(0))
            .map(|r| r.fire)
            .collect();
        times(
            &volleys,
            &[0.0, 0.666667, 1.333333, 2.0, 2.666667, 3.333333, 5.72],
        );
        first_reloads(&s, &[(4.0, 5.72)]);
        assert_eq!(volleys.len(), 23);
        assert_eq!(s.shots.len(), 138);
        // One record per member and pull, anchored (member, i): the members share the pull index.
        assert!(
            s.shots[..6]
                .iter()
                .enumerate()
                .all(|(m, r)| r.attack == AttackIdx(m as u8) && r.index == 0)
        );
        close(s.shots[0].cost, 6.0);
        close(s.shots[1].cost, 0.0);
        assert!(
            s.shots[30..36]
                .iter()
                .all(|r| r.flags.contains(ShotFlags::LAST))
        );
        assert_eq!(s.children.len(), 138);
        for c in &s.children {
            let parent = s.shots[c.parent as usize].attack;
            assert_eq!(c.attack, AttackIdx(parent.0 + 6));
        }
        close(s.cycle.shots_per_mag, 6.0);
        close(s.cycle.efr, 1.5);
        // Only the lead is scheduled (06 E-6.14b "one schedule for the group"): a member's own schedule is empty and
        // holds no events, its cycle is the group's per-member rate; its own report is its share of the lead's.
        let f1 = firing(&w, 1, &sv(&[]));
        let s1 = sched_at(&w, 1, &f1, 20.0);
        assert!(s1.shots.is_empty() && s1.reloads.is_empty() && s1.children.is_empty());
        close(s1.cycle.efr, 1.5);
        close(s1.cycle.shots_per_mag, 6.0);
        assert_eq!(
            firing_event_bound(AttackIdx(1), w.attacks[1].roles, &f1, 20.0).unwrap(),
            0
        );
        assert_eq!(
            s.shots.iter().filter(|r| r.attack == AttackIdx(1)).count(),
            23
        );
    }

    #[test]
    fn tv_06_42_kuva_hek_alt_fire_cost_four() {
        let mut w = rifle(Trigger::Semi, 1.17, 4.0, 1.9);
        w.attacks[0].ammo_cost = 4.0;
        let s = sched(&firing(&w, 0, &sv(&[])), 20.0);
        times(&fires(&s), &[0.0, 2.754701, 5.509402]);
        assert_eq!(s.shots.len(), 8);
        w.magazine.as_mut().unwrap().size = 8.0;
        let s = sched(&firing(&w, 0, &sv(&[])), 20.0);
        times(&fires(&s), &[0.0, 0.854701, 3.609402, 4.464103]);
        first_reloads(&s, &[(1.709402, 3.609402)]);
        assert_eq!(s.shots.len(), 12);
    }

    #[test]
    fn tv_06_43_gauge_gated_attack() {
        let mut w = fixture(BOW_CHILDREN);
        w.attacks[0].roles = AttackRoles::ALT | AttackRoles::GAUGE_GATED;
        w.attacks[0].fire.trigger = Trigger::Semi;
        w.attacks[0].fire.charge_time = None;
        w.attacks.truncate(2);
        let mut f = firing(&w, 0, &sv(&[]));
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.0]);
        assert_eq!(s.shots.len(), 1);
        assert_eq!(s.children.len(), 1);
        assert!(s.reloads.is_empty());
        assert_eq!(s.cycle, CycleStats::default());
        f.gauge_uses_per_min = 6.0;
        let s = sched(&f, 20.0);
        times(&fires(&s), &[0.0, 10.0, 20.0]);
        assert_eq!(s.shots.len(), 3);
        // A charge-class gauge attack (Higasa "Charged Shot"): uses at CT + m·60/u, each cycle start its charge start.
        let mut c = w.clone();
        c.attacks[0].fire.trigger = Trigger::Charge;
        c.attacks[0].fire.charge_time = Some(1.2);
        let mut fc = firing(&c, 0, &sv(&[]));
        fc.gauge_uses_per_min = 6.0;
        let sc = sched(&fc, 20.0);
        times(&fires(&sc), &[1.2, 11.2]);
        let starts: Vec<f64> = sc.shots.iter().map(|r| r.cycle_start).collect();
        times(&starts, &[0.0, 10.0]);
        assert!(firing_event_bound(AttackIdx(0), AttackRoles::GAUGE_GATED, &f, 20.0).unwrap() >= 3);
    }

    #[test]
    fn tv_06_44_time_grid() {
        let f = firing(&rifle(Trigger::Auto, 10.0, 1000.0, 1.0), 0, &sv(&[]));
        let s = sched(&f, 6.0);
        assert_eq!(s.shots.len(), 61);
        assert_eq!(s.shots[60].fire.to_bits(), 5.999999999999995f64.to_bits());
        assert_eq!(grid(s.shots[60].fire), 6_000_000);
        assert_eq!(grid(1.0 / 2.67 + 2.4), 2_774_532);
    }

    #[test]
    fn reload_triggered_instances() {
        // Catabolyst-like: one instance at each reload start, from empty under continuous fire; `last` set; the
        // attack's own schedule is empty and its steady values come from the primary's (06 §9.5). "Reload From Empty"
        // carries the role RELOAD_FROM_EMPTY; each grenade has a radial child (attacks 3 and 4), which the primary's
        // schedule emits ("their children follow 9.2-9.3").
        let mut w = rifle(Trigger::Semi, 2.0, 4.0, 1.0);
        for (i, roles) in [
            (
                1u8,
                AttackRoles::RELOAD_TRIGGERED | AttackRoles::RELOAD_FROM_EMPTY,
            ),
            (2, AttackRoles::RELOAD_TRIGGERED),
        ] {
            let mut a = w.attacks[0].clone();
            a.key.idx = i;
            a.roles = roles;
            a.shot = ShotType::Projectile;
            w.attacks.push(a);
        }
        for (i, parent, delay) in [(3u8, 1u8, 0.0), (4, 2, 0.5)] {
            let mut c = w.attacks[0].clone();
            c.key.idx = i;
            c.roles = AttackRoles::RADIAL | AttackRoles::CHILD;
            c.shot = ShotType::Aoe;
            c.parent = Some(AttackIdx(parent));
            c.explosion_delay = Some(delay);
            w.attacks.push(c);
        }
        let f = firing(&w, 0, &sv(&[]));
        assert_eq!(f.sched.on_reload.from_empty, Some(AttackIdx(1)));
        assert_eq!(f.sched.on_reload.partial, Some(AttackIdx(2)));
        let s = sched(&f, 10.0);
        let trig: Vec<(usize, &ShotRec)> = s
            .shots
            .iter()
            .enumerate()
            .filter(|(_, r)| r.attack == AttackIdx(1))
            .collect();
        assert_eq!(trig.len(), s.reloads.len());
        for ((_, t), r) in trig.iter().zip(&s.reloads) {
            close(t.fire, r.start);
            assert!(t.flags.contains(ShotFlags::LAST));
        }
        assert_eq!(trig[1].1.index, 1);
        assert!(s.shots.windows(2).all(|p| p[0].fire <= p[1].fire));
        // One explosion per grenade, at the grenade's hit time; the primary (no link of its own) has none.
        assert_eq!(s.children.len(), trig.len());
        for ((pi, t), c) in trig.iter().zip(&s.children) {
            assert_eq!(c.parent as usize, *pi);
            assert_eq!(c.attack, AttackIdx(3));
            close(c.count, 1.0);
            assert_eq!(c.times.len(), 1);
            close(c.times[0], t.hit);
        }
        let events = s.shots.len()
            + s.reloads.len()
            + s.children.iter().map(|c| 1 + c.times.len()).sum::<usize>();
        assert!(
            firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &f, 10.0).unwrap()
                >= events as u64
        );
        // An out-of-range primary (06 §8.4) keeps the grenades' children: projectiles have no range limit.
        let mut oor = f;
        oor.sched.out_of_range = true;
        assert_eq!(sched(&oor, 10.0).children.len(), trig.len());
        // Partial reloads (cost 3 from Mag 4: one round left) fire the partial attack and its delayed child.
        w.attacks[0].ammo_cost = 3.0;
        let s = sched(&firing(&w, 0, &sv(&[])), 10.0);
        assert!(s.shots.iter().any(|r| r.attack == AttackIdx(2)));
        assert!(!s.shots.iter().any(|r| r.attack == AttackIdx(1)));
        assert!(!s.children.is_empty());
        for c in &s.children {
            let parent = &s.shots[c.parent as usize];
            assert_eq!((parent.attack, c.attack), (AttackIdx(2), AttackIdx(4)));
            close(c.times[0], parent.hit + 0.5);
        }
        let rt = firing(&w, 1, &sv(&[]));
        let own = sched_with(
            CompatFlags::empty(),
            &rt,
            AttackRoles::RELOAD_TRIGGERED,
            10.0,
        );
        assert!(own.shots.is_empty());
        let c = reload_triggered_cycle(&steady(&f).cycle);
        close(c.efr, 1.0 / (2.0 + 1.0));
        close(c.duty, 1.0);
        assert_eq!(
            firing_event_bound(AttackIdx(1), AttackRoles::RELOAD_TRIGGERED, &rt, 10.0).unwrap(),
            0
        );
    }

    #[test]
    fn timed_reload_and_ammo_efficiency_first_flags() {
        // T-40 removes the 1/r lead on a non-battery weapon, not on a battery (E-6.10).
        let mut f = firing(&fixture(RIFLE), 0, &sv(&[]));
        f.sched.reload.timed_reload = true;
        let s = sched(&f, 20.0);
        close(s.reloads[0].start, 74.0 / 9.58);
        let mut b = rifle(Trigger::Auto, 12.0, 50.0, 0.0);
        battery(&mut b, 1.0, 1.0, 40.0);
        let mut f = firing(&b, 0, &sv(&[]));
        f.sched.reload.timed_reload = true;
        close(sched(&f, 20.0).reloads[0].start, 50.0 / 12.0);
        // HUD rule with AE 0.5 on Mag 6: the counter reads 5 = Mag − 1 after shots 2 and 3 (E-6.13).
        let w = rifle(Trigger::Semi, 2.0, 6.0, 1.0);
        let s = sched(&firing(&w, 0, &sv(&[(StatKey::AmmoEff, 0.5)])), 3.0);
        let first: Vec<bool> = s.shots[..4]
            .iter()
            .map(|r| r.flags.contains(ShotFlags::FIRST))
            .collect();
        assert_eq!(first, [false, true, true, false]);
        let st = steady(&firing(&w, 0, &sv(&[(StatKey::AmmoEff, 0.5)])));
        close(st.means.first, 2.0 / 12.0);
        close(st.means.last, 1.0 / 12.0);
    }

    /// E-6.28 closed forms (no AE debt, constant rate, integer N): T_cyc per class.
    #[test]
    fn steady_walk_matches_the_closed_forms() {
        let cases: [(Trigger, f64, f64, f64, f64, u16, f64); 5] = [
            // (trigger, FR, Mag, R0, CT, BC, BD)
            (Trigger::Auto, 11.0, 37.0, 1.9, 0.0, 1, 0.0),
            (Trigger::Semi, 4.0, 9.0, 1.2, 0.0, 1, 0.0),
            (Trigger::Duplex, 3.0, 7.0, 1.5, 0.0, 1, 0.0),
            (Trigger::Charge, 2.0, 6.0, 2.2, 0.7, 1, 0.0),
            (Trigger::Burst, 6.0, 20.0, 2.0, 0.0, 3, 0.05),
        ];
        for (trigger, fr, mag, r0, ct, bc, bd) in cases {
            let mut w = rifle(trigger, fr, mag, r0);
            if ct > 0.0 {
                w.attacks[0].fire.charge_time = Some(ct);
            }
            if bc > 1 {
                w.attacks[0].fire.burst = Some(Burst {
                    count: bc,
                    delay: bd,
                });
            }
            let st = steady(&firing(&w, 0, &sv(&[])));
            let n = mag;
            let t_cyc = match trigger {
                Trigger::Auto | Trigger::Semi => n / fr + r0,
                Trigger::Duplex => (n / 2.0).ceil() / fr + r0,
                Trigger::Charge => n * (ct + 1.0 / fr) + r0,
                _ => {
                    let bcf = f64::from(bc);
                    let p = (bcf - 1.0) * bd + 1.0 / fr;
                    let full = (n / bcf).floor();
                    let rem = n - bcf * full;
                    let tail = if rem > 0.0 {
                        (rem - 1.0) * bd + 1.0 / fr
                    } else {
                        0.0
                    };
                    full * p + tail + r0
                }
            };
            close(st.cycle.t_mag + st.cycle.t_rel, t_cyc);
            close(st.cycle.t_rel, r0);
            close(st.cycle.shots_per_mag, n);
        }
    }

    #[test]
    fn event_bound_covers_the_schedule_and_rejects_unbounded_rates() {
        for (w, i, h) in [
            (fixture(RIFLE), 0, 60.0),
            (fixture(BEAM), 0, 60.0),
            (fixture(SPOOL), 0, 60.0),
            (fixture(LAUNCHER_CLOUD), 0, 60.0),
            (fixture(BOW_CHILDREN), 0, 60.0),
            (fixture(SNIPER), 0, 60.0),
            (burston(45.0), 0, 60.0),
            (arbucep(), 0, 60.0),
            (fixture(PISTOL_FORM), 1, 60.0),
        ] {
            let f = firing(&w, i, &sv(&[(StatKey::FireRate, 0.6)]));
            let s = sched_at(&w, i, &f, h);
            let events = s.shots.len()
                + s.reloads.len()
                + s.sniper_decay.len()
                + s.children.iter().map(|c| 1 + c.times.len()).sum::<usize>();
            let bound = firing_event_bound(AttackIdx(i as u8), w.attacks[i].roles, &f, h).unwrap();
            assert!(bound >= events as u64, "{bound} < {events}");
        }
        // The compatibility profile's charge spacing CT + T_rel (D-076) stays inside the bound.
        let mut c = rifle(Trigger::Charge, 0.2, 20.0, 0.5);
        c.attacks[0].fire.charge_time = Some(0.5);
        let f = firing(&c, 0, &sv(&[]));
        let s = sched_with(
            CompatFlags::D076_CHARGE_WEAPONS,
            &f,
            AttackRoles::NORMAL,
            60.0,
        );
        assert!(
            firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &f, 60.0).unwrap()
                >= (s.shots.len() + s.reloads.len()) as u64
        );
        // An infinite rate with no charge or burst spacing is too long; so are an infinite horizon and 10^7 events.
        let inf = firing(&rifle(Trigger::Auto, f64::INFINITY, 30.0, 1.0), 0, &sv(&[]));
        assert!(matches!(
            firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &inf, 20.0),
            Err(EngineError::ScheduleTooLong { .. })
        ));
        let ok = firing(&fixture(RIFLE), 0, &sv(&[]));
        assert!(firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &ok, f64::INFINITY).is_err());
        assert!(matches!(
            firing_event_bound(AttackIdx(0), AttackRoles::NORMAL, &ok, 1e7),
            Err(EngineError::ScheduleTooLong { shots }) if shots > MAX_SCHEDULE_EVENTS
        ));
        // Lanka's infinite rate is spaced by its charge: bounded.
        let mut l = rifle(Trigger::Charge, f64::INFINITY, 10.0, 2.0);
        l.attacks[0].fire.charge_time = Some(1.0);
        assert!(
            firing_event_bound(
                AttackIdx(0),
                AttackRoles::NORMAL,
                &firing(&l, 0, &sv(&[])),
                60.0
            )
            .is_ok()
        );
        // An infinite-rate Incarnon form is bounded by its form magazine.
        let mut fw = fixture(PISTOL_FORM);
        fw.attacks[1].fire.rate = f64::INFINITY;
        fw.attacks[1].fire.trigger = Trigger::Auto;
        let f = firing(&fw, 1, &sv(&[]));
        assert!(firing_event_bound(AttackIdx(1), fw.attacks[1].roles, &f, 60.0).is_ok());
        assert_eq!(sched_at(&fw, 1, &f, 60.0).shots.len(), 280);
    }

    /// The `schedule` stage adapter (R-T09-1) fills `FiringResolved` from the 06 symbols as `firing_stats` fills it
    /// from the data: on the fixture rifle (TV-06-01 inputs) and the fixture beam (TV-06-07) both give the same
    /// schedule and steady values, bit for bit.
    #[test]
    fn stage_schedule_translates_like_firing_stats() {
        let rules = serde_json::to_value(crate::test_support::mini_rules()).unwrap();
        let run = |mut input: serde_json::Value| {
            input["$ctx"] = serde_json::json!({ "rules": rules, "compat": [] });
            stage_schedule(&input).unwrap()
        };
        let bits = |v: &serde_json::Value| -> Vec<u64> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_f64().unwrap().to_bits())
                .collect()
        };
        let cases = [
            (
                serde_json::json!({ "trigger": "auto", "fr0": 9.58, "sum_fr": 0.6, "mag": 75, "r0": 2.15, "t_win": 20 }),
                firing(&fixture(RIFLE), 0, &sv(&[(StatKey::FireRate, 0.60)])),
            ),
            (
                serde_json::json!({ "trigger": "held", "fr0": 12, "mag": 100, "c": 0.5, "r0": 2.6, "t_win": 20 }),
                firing(&fixture(BEAM), 0, &sv(&[])),
            ),
        ];
        for (input, f) in cases {
            let out = run(input);
            let s = sched(&f, 40.0);
            assert_eq!(
                bits(&out["shots"]),
                fires(&s).iter().map(|t| t.to_bits()).collect::<Vec<_>>()
            );
            assert_eq!(
                bits(&out["ramp"]),
                s.shots.iter().map(|r| r.ramp.to_bits()).collect::<Vec<_>>()
            );
            for (k, x) in [
                ("efr", f.efr),
                ("t_mag", f.t_mag),
                ("rho", f.duty),
                ("mag", f.magazine),
            ] {
                assert_eq!(out[k].as_f64().map(f64::to_bits), Some(x.to_bits()), "{k}");
            }
        }
    }

    #[test]
    fn segments_of_a_rifle_schedule() {
        let f = firing(&fixture(RIFLE), 0, &sv(&[]));
        let s = sched(&f, 7.9);
        // Magazine 1: the first shot (FIRST), 73 evenly spaced shots, the last shot (LAST).
        assert_eq!(s.segments[0].len, 1);
        assert_eq!(s.segments[1].first, 1);
        assert_eq!(s.segments[1].len, 73);
        close(s.segments[1].spacing, 1.0 / 9.58);
        close(s.segments[1].start, 1.0 / 9.58);
        assert_eq!(s.segments[2].len, 1);
        let total: u32 = s.segments.iter().map(|g| g.len).sum();
        assert_eq!(total as usize, s.shots.len());
        assert!(segments(&[]).is_empty());
    }
}
