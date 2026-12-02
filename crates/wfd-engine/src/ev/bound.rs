//! The `Bound` fidelity (engine.md §7.2, §7.9; optimizer.md §4-§5): an upper bound, in the [`Score`] order, of
//! `score(y, WindowExact)` for every completion y of a relaxed build point. Owner: T15c.
//!
//! **Why it is valid.** The optimizer's argument (optimizer.md §4) is that the scored metric is non-decreasing in every
//! `Inc` slot, so any upper bound B(upper) ≥ M(upper) of the relaxed point bounds every completion; the property tests
//! (`tests/properties.rs` `monotone`, `bound`) check both halves. The bound of each metric:
//!
//! - `dps_window`: the 8-interval envelope below (≥ `WindowExact` of the same point when the kernel is non-decreasing
//!   in every live count, the Heat state, the flat strip and the reloaded fraction: [`state_monotone`] checks it), or
//!   `WindowExact` itself for the units the envelope does not cover;
//! - `dps_burst`, `dps_sustained`, `hit_infight`, `hit_fresh`: the metric of the relaxed point (one steady evaluation
//!   or one kernel event: as cheap as an envelope);
//! - `ttk`, `ttk_noarmor`: E-8.21 on the relaxed point (engine.md §7.9: its damage path dominates every completion's,
//!   so its pools deplete no later; band, −T_EV and the band-2 removed fraction are then bounds).
//!
//! Every bound carries the tie fields at +∞ ([`Score::as_bound`]).
//!
//! **The window envelope** (engine.md §7.2 "8 intervals: exact shot count from the schedule × kernel at an
//! upper-envelope state + an upper bound of DoT ticks landing in the interval"). [0, t_win] is cut into
//! [`BOUND_INTERVALS`] equal intervals I_k = [a_k, b_k). Per event the proc law (c, η, π) is bounded by the
//! componentwise maximum of the kernel event at the fresh state and at a saturated state (every status at its cap,
//! Heat live at full strip). The envelope state of I_k counts, per status s, every event in (a_k − D_s, b_k] (a
//! superset of the procs live at any consumer in I_k, E-8.4) in the E-8.3 form; the Heat episode is live with
//! probability 1 − Π(1 − π) over the events in (a_k − D_HEA, b_k] and at full strip with the probability that any Heat
//! proc came before b_k (E-8.5, E-8.6 dominated); the flat strip is its value at b_k (E-8.9 step 5); the reloaded
//! fraction the largest of a reload before b_k. Each shot of I_k deals the kernel event at that state for its shot
//! record (one evaluation per distinct record of the kernel's inputs: marks, pellets, ramp, weight); each DoT
//! registration of a shot of I_j deals, per tick landing in I_k ≤ t_win, its weapon-side value (the two-time
//! corrections dropped, survival 1, the ELE/GAS "+1" as if alone: E-8.11 is no larger) times the tick's enemy factor
//! at the envelope state of I_k; each Heat pulse in I_k (at most ⌊|I_k|⌋ + 1 of them: one episode at a time, 1 s
//! apart, 03 E-3.7) the Heat value of every Heat proc before b_k plus the "+1" (E-8.8 is no larger), times the pulse's
//! enemy factor at full strip.
//!
//! **Covered units.** One firing root (ranged, not gauge-gated, no sniper combo), shot events only (zero-delay children
//! included), no split gate, switch or evaluator term (engine.md §7.4: under `all_max` and `none` nothing splits), no
//! class (b) condition walk or `counter_bonus` counter, no Lifted proc (the RAG branches of E-8.27 are not monotone),
//! no T-43 external Heat and no Heat procs of a CO attack (v^ign ≠ v^live), at most [`MAX_SIGNATURES`] distinct shot
//! records, and a kernel that cannot fall as the envelope state rises ([`state_monotone`]; engine.md §7.2 "provable
//! when the kernel is non-decreasing in every μ_s"): no reader of the crit tier other than an upward-closed one
//! (Puncture adds `punc_cc` per stack to CC, 03 E-3.3, so a tier-0 or tier-1 reader, a hit-outcome gate on no crit or
//! no proc, Prelude of Might's CDM0c while CC < θ_P (02 E-2.5) or a CDM below 1/h (c_k falls with k, 02 E-2.8) falls
//! as Puncture rises), no `distinct_below` predicate (every status raises n), and no negative term on a variable the
//! envelope raises. Every other unit takes `WindowExact` as its bound. engine.md §7.2 asks, with a `distinct_below`
//! predicate, for the status's μ bounded on both sides and the kernel evaluated at both ends; the exact walk is the
//! stricter answer (it is the score itself) and is what the bound uses (CONTRACTS.md "T15c", R-T15c-4).

use smallvec::SmallVec;
use wfd_model::api::Metric;
use wfd_model::{N_ST, StatusType, View};

use crate::StageCtx;
use crate::enemy::InstanceClass;
use crate::error::EngineError;
use crate::ev::group::{EventKind, UnitPrep};
use crate::ev::joint::{ArmModel, HeatDist};
use crate::ev::kernel::{
    ChildUnit, EvState, EventEv, event_unit, fresh_point, switch_uptimes, tick_side,
};
use crate::ev::opt_kernel::{BuildPoint, Fidelity, Kernel, Workspace};
use crate::ev::poisson::LiveCount;
use crate::ev::score::Score;
use crate::ev::steady::{durations_us, evaluator_term};
use crate::ev::window_exact::{CondWalk, WalkOpts, WindowReq, flat_hits, flat_terms, window_walk};
use crate::schedule::{ShotRec, grid};
use crate::spec_constants::{BOUND_INTERVALS, TIME_GRID_PER_S};
use crate::state::StateVar;
use crate::status::CAP_UNBOUNDED;

/// The most distinct shot records the envelope evaluates (else `WindowExact` is the bound).
pub const MAX_SIGNATURES: usize = 6;

/// [`Kernel::bound`]: the bound of every completion of `upper` (module doc).
pub fn bound(k: &Kernel, upper: &BuildPoint, ws: &mut Workspace) -> Result<Score, EngineError> {
    let o = k.objective();
    if o.metric != Metric::DpsWindow {
        return Ok(k.try_score(upper, Fidelity::WindowExact, ws)?.as_bound());
    }
    let mut value = 0.0;
    for ((_, w), tls) in o.units.iter().zip(&k.statics().units) {
        for tl in tls {
            let p = k.prepare(upper, tl, ws)?;
            value += w * window_bound(&p, o.view, ws);
        }
    }
    Ok(Score::new(0, value, f64::INFINITY, f64::INFINITY))
}

/// An upper bound of `dps_window` of one prepared timeline on `view`: the envelope, or `WindowExact` for a unit the
/// envelope does not cover (module doc).
pub fn window_bound(p: &UnitPrep, view: View, ws: &mut Workspace) -> f64 {
    match envelope(p, view) {
        Some(v) => v,
        None => {
            let req = WindowReq {
                view,
                t_win: p.cs.window,
                bin_s: p.cs.window.max(1.0),
                keep: false,
            };
            let opts = WalkOpts {
                sums_only: true,
                ..WalkOpts::default()
            };
            window_walk(p, &req, &opts, ws).dps_window
        }
    }
}

/// The kernel inputs of a shot record that can differ between shots of one schedule (marks, Kohm pellets, beam ramp,
/// weight, Peacemaker burst, strike multiplier) with its zero-delay children.
#[derive(Debug, Clone, PartialEq)]
struct Signature {
    flags: u16,
    pellets: u64,
    ramp: u64,
    weight: u64,
    pm: u32,
    strike: u64,
    /// (child position, expected instances bits).
    children: SmallVec<[(usize, u64); 2]>,
}

/// Whether every kernel event of the unit is non-decreasing in what the envelope raises: the live counts (and so the
/// presences, the distinct count n, Frozen and CC through Puncture's `punc_cc`, 03 E-3.3), the Heat state, the flat
/// strip and the reloaded fraction (engine.md §7.2: the envelope is provably ≥ `WindowExact` only then). False for a
/// unit with any of
///
/// - Prelude of Might's term (02 E-2.5: CDM0c while CC < θ_P; more Puncture can cross θ_P);
/// - a CDM below 1/h on a part (c_k = 1 + k(h·CDM − 1) falls with k, 02 E-2.8), the negative CD terms counted;
/// - a crit-tier reader that is not upward-closed (domain-model.md §10, `compile::monotone`): a hit-outcome gate whose
///   crit part is `none`, `exactly` or `at_least(0)` or whose proc part is `none` (a crit can add procs through
///   `proc_on_event`), or with a negative value; `random_multiplier` or `repeat_hit` on tiers other than `≥ k`,
///   k ≥ 1, or with a factor below 1 (Devouring Attrition, Melee Duplicate); `proc_on_event` on tier-1 crits;
/// - a `distinct_below` predicate (Spiteful Defilement: every status lowers P(n < k));
/// - a negative coefficient on a variable the envelope raises (stacks, presence, n, `n ≥ k`, Frozen, the reloaded
///   fraction).
pub fn state_monotone(p: &UnitPrep) -> bool {
    use wfd_model::{CritOutcome, Mechanic, ProcEvent, ProcOutcome, StatKey, TierCond};
    let tier_up = |t: &TierCond| matches!(t, TierCond::CritTierAtLeast(k) if *k >= 1);
    p.attacks.iter().all(|ua| {
        let c = &ua.ra.crit;
        if c.theta_p.is_some() {
            return false;
        }
        let neg = |k: StatKey| -> f64 {
            ua.coeffs
                .iter()
                .filter(|x| usize::from(x.slot) == k.index())
                .map(|x| x.coef.min(0.0))
                .sum()
        };
        let cdm = (c.q.q.min(c.q_cond.q) * (1.0 + c.cd_rel + neg(StatKey::CdRel))
            + c.cd_abs
            + neg(StatKey::CdAbs))
            * c.m_cdf;
        let h = ua.ra.part.direct.h.min(ua.ra.part.radial.h);
        if c.cc_set.is_none() && h * cdm < 1.0 {
            return false;
        }
        for co in &ua.coeffs {
            for v in &co.vars {
                let falls = match v {
                    StateVar::DistinctBelow(_) => true,
                    StateVar::Outcome { crit, status } => {
                        let crit_up = match crit {
                            CritOutcome::Any => true,
                            CritOutcome::AtLeast(k) => *k >= 1,
                            CritOutcome::None | CritOutcome::Exactly(_) => false,
                        };
                        !crit_up || *status == ProcOutcome::None || co.coef < 0.0
                    }
                    StateVar::Stacks(_)
                    | StateVar::Present(_)
                    | StateVar::Distinct
                    | StateVar::DistinctAtLeast(_)
                    | StateVar::Frozen
                    | StateVar::ReloadedFraction => co.coef < 0.0,
                    _ => false,
                };
                if falls {
                    return false;
                }
            }
        }
        ua.mechs.iter().all(|m| match &m.mechanic {
            Mechanic::RandomMultiplier(q) => tier_up(&q.on) && q.factor >= 1.0,
            Mechanic::RepeatHit(q) => tier_up(&q.on),
            Mechanic::ProcOnEvent(q) => !matches!(q.on, ProcEvent::Tier1Crit),
            _ => true,
        })
    })
}

/// The window envelope of the module doc, `None` for a unit it does not cover.
pub fn envelope(p: &UnitPrep, view: View) -> Option<f64> {
    let cs = p.cs;
    let en = &cs.enemy;
    let t_win = cs.window;
    let t_win_us = grid(t_win).max(0);
    if p.firing.len() != 1
        || crate::ev::window_exact::has_counters(p)
        || t_win <= 0.0
        || !state_monotone(p)
    {
        return None;
    }
    let fp = &p.firing[0];
    let root = p.attacks.get(fp.pos)?;
    let ra = &root.ra;
    let h = StatusType::HEA.index();
    if !root.member
        || ra.melee.is_some()
        || ra.firing.gauge_gated
        || ra.firing.sched.sniper.is_some()
        || ra.status.n_ext[h] > 0
    {
        return None;
    }
    for ua in &p.attacks {
        let g = &ua.ra.gates;
        if g.len > 0 || g.linearized || g.elem_approx {
            return None;
        }
        if ua
            .coeffs
            .iter()
            .any(|c| evaluator_term(c) || c.vars.iter().any(|v| matches!(v, StateVar::Switch(_))))
        {
            return None;
        }
        if ua.ra.status.w[h] > 0.0 && ua.ra.co.behaviour != wfd_model::CoBehaviour::None {
            return None;
        }
    }
    let cx = p.cx(fp.pos);
    if cx
        .conditions
        .iter()
        .enumerate()
        .take(crate::ev::kernel::MAX_COND_VARS)
        .any(|(pos, id)| CondWalk::of(&cx, pos, *id).is_some())
    {
        return None;
    }
    let events = p.events(t_win_us);
    if events.is_empty() {
        return Some(0.0);
    }
    // ---- the shots, their signatures and zero-delay children ----
    let mut sigs: Vec<Signature> = Vec::new();
    let mut sig_shot: Vec<ShotRec> = Vec::new();
    let mut shots: Vec<(i64, usize)> = Vec::with_capacity(events.len());
    for e in &events {
        let EventKind::Shot { firing: 0, shot } = e.kind else {
            return None;
        };
        let s = fp.sched.shots.get(shot)?;
        if s.attack != ra.attack {
            return None;
        }
        let children: SmallVec<[(usize, u64); 2]> = p
            .zero_delay_links(0, shot)
            .iter()
            .map(|l| {
                let times = p.child_times_at(0, shot, *l, e.t).max(1) as f64;
                (
                    fp.link_pos[*l],
                    (p.child_n(0, s, *l, view) * times).to_bits(),
                )
            })
            .collect();
        let sig = Signature {
            flags: s.flags.0,
            pellets: s.pellets.to_bits(),
            ramp: s.ramp.to_bits(),
            weight: s.weight.to_bits(),
            pm: s.peacemaker_burst,
            strike: s.strike_mult.to_bits(),
            children,
        };
        let k = match sigs.iter().position(|x| *x == sig) {
            Some(k) => k,
            None => {
                if sigs.len() >= MAX_SIGNATURES {
                    return None;
                }
                sigs.push(sig);
                sig_shot.push(*s);
                sigs.len() - 1
            }
        };
        shots.push((e.t, k));
    }
    let ctxs: Vec<crate::EvalCtx> = (0..p.attacks.len()).map(|q| p.cx(q)).collect();
    let units_of = |sig: &Signature| -> SmallVec<[ChildUnit; 2]> {
        sig.children
            .iter()
            .map(|(cp, n)| ChildUnit {
                cx: ctxs[*cp],
                ra: &p.attacks[*cp].ra,
                mechs: &p.attacks[*cp].mechs,
                n: f64::from_bits(*n),
            })
            .collect()
    };
    let caps = if view == View::Overguard {
        ra.status.caps_og
    } else {
        ra.status.caps
    };
    // ---- durations: the longest of the unit's attacks per status ----
    let mut dur = [0i64; N_ST];
    for (q, ua) in p.attacks.iter().enumerate() {
        for (m, d) in dur.iter_mut().zip(durations_us(&p.cx(q), &ua.ra)) {
            *m = (*m).max(d);
        }
    }
    // ---- the proc law per event: max of the fresh and the saturated state, over the signatures ----
    let mut sat = EvState::fresh_in(&cx, ra, view);
    for (s, cap_s) in caps.iter().enumerate() {
        let cap = if *cap_s == CAP_UNBOUNDED {
            64
        } else {
            u32::from(*cap_s)
        };
        sat.live[s] = LiveCount {
            certain: cap,
            mu: 0.0,
            z: 0.0,
            n_ext: ra.status.n_ext[s],
            cap: *cap_s,
        };
    }
    sat.heat = HeatDist {
        live: [0.0, 0.0, 0.0, 0.0, 1.0],
        dead: [0.0; 5],
    };
    let fresh = EvState::fresh_in(&cx, ra, view);
    let (mut c_max, mut eta_max, mut pi_max) = ([0.0f64; N_ST], [0.0f64; N_ST], [0.0f64; N_ST]);
    let mut flat_max = 0.0f64;
    // Per signature: its representative, the first signature whose events at the fresh and the saturated state are
    // equal to its own (a mark no effect reads, a first or last shot without a chamber mod), so the intervals
    // evaluate the kernel once per distinct event.
    let mut seen: Vec<(EventEv, EventEv)> = Vec::with_capacity(sigs.len());
    let mut rep: Vec<usize> = Vec::with_capacity(sigs.len());
    for (sig, shot) in sigs.iter().zip(&sig_shot) {
        let units = units_of(sig);
        let pair = (
            event_unit(&cx, &root.mechs, ra, shot, &fresh, view, &units),
            event_unit(&cx, &root.mechs, ra, shot, &sat, view, &units),
        );
        for ev in [&pair.0, &pair.1] {
            if ev.lif > 0.0 {
                return None;
            }
            for s in 0..N_ST {
                c_max[s] = c_max[s].max(ev.certain[s]);
                eta_max[s] = eta_max[s].max(ev.eta[s]);
                pi_max[s] = pi_max[s].max(ev.pi[s].clamp(0.0, 1.0));
            }
            flat_max = flat_max.max(flat_hits(ev));
        }
        let same = seen.iter().position(|x| *x == pair);
        rep.push(same.unwrap_or(seen.len()));
        if same.is_none() {
            seen.push(pair);
        }
    }
    // The representative's signature index of each distinct pair.
    let mut rep_sig: Vec<usize> = vec![usize::MAX; seen.len()];
    for (i, r) in rep.iter().enumerate() {
        if rep_sig[*r] == usize::MAX {
            rep_sig[*r] = i;
        }
    }
    let rep: Vec<usize> = rep.iter().map(|r| rep_sig[*r]).collect();
    // ---- intervals ----
    let n_int = BOUND_INTERVALS;
    let edge = |k: usize| -> i64 { (t_win_us as i128 * k as i128 / n_int as i128) as i64 };
    let interval_of = |t: i64| -> usize {
        let k = ((t.max(0) as i128 * n_int as i128) / t_win_us.max(1) as i128) as usize;
        k.min(n_int - 1)
    };
    let count_in = |lo_excl: i64, hi_incl: i64| -> usize {
        let a = shots.partition_point(|(t, _)| *t <= lo_excl);
        let b = shots.partition_point(|(t, _)| *t <= hi_incl);
        b.saturating_sub(a)
    };
    let ctx = StageCtx::new(&p.engine.bundle().rules, cs.profile);
    let (fph, rate) = flat_terms(cs, ra, view);
    let uptimes = switch_uptimes(&cx);
    let mut states: Vec<EvState> = Vec::with_capacity(n_int);
    let mut s_flat_k: Vec<f64> = Vec::with_capacity(n_int);
    for k in 0..n_int {
        let (a, b) = (edge(k), edge(k + 1).max(edge(k)));
        let b = if k + 1 == n_int { t_win_us } else { b };
        let mut pt = fresh_point();
        pt.og_present = view == View::Overguard;
        pt.n_ext = ra.status.n_ext;
        pt.t = a as f64 / TIME_GRID_PER_S;
        pt.switch_on = uptimes;
        let n_before = count_in(i64::MIN, b);
        pt.s_flat = fph * flat_max * n_before as f64 + rate * (b as f64 / TIME_GRID_PER_S);
        pt.marks.reloaded_fraction = fp
            .sched
            .reloads
            .iter()
            .filter(|r| r.attack == ra.attack && grid(r.end) <= b)
            .map(|r| r.reloaded_fraction)
            .fold(0.0, f64::max);
        let mut es = EvState::of(&pt, ra, view);
        for s in 0..N_ST {
            if eta_max[s] <= 0.0 && pi_max[s] <= 0.0 {
                continue;
            }
            let lo = if dur[s] >= i64::MAX / 4 {
                i64::MIN
            } else {
                a - dur[s] - 1
            };
            let n = count_in(lo, b) as f64;
            es.live[s] = LiveCount {
                certain: (n * c_max[s]).round().max(0.0) as u32,
                mu: n * (eta_max[s] - c_max[s]).max(0.0),
                z: (1.0 - pi_max[s]).powf(n),
                n_ext: ra.status.n_ext[s],
                cap: caps[s],
            };
        }
        if pi_max[h] > 0.0 {
            let lo = if dur[h] >= i64::MAX / 4 {
                i64::MIN
            } else {
                a - dur[h] - 1
            };
            let p_live = 1.0 - (1.0 - pi_max[h]).powf(count_in(lo, b) as f64);
            let p_ever = (1.0 - (1.0 - pi_max[h]).powf(n_before as f64)).max(p_live);
            es.heat = HeatDist {
                live: [0.0, 0.0, 0.0, 0.0, p_live],
                dead: [1.0 - p_ever, 0.0, 0.0, 0.0, p_ever - p_live],
            };
        }
        states.push(es);
        s_flat_k.push(pt.s_flat);
    }
    // ---- the kernel event per interval and signature ----
    let mut evs: Vec<Vec<Option<EventEv>>> = vec![vec![None; sigs.len()]; n_int];
    for (t, sg) in shots.iter_mut() {
        *sg = rep[*sg];
        let k = interval_of(*t);
        if evs[k][*sg].is_none() {
            let mut shot = sig_shot[*sg];
            shot.hit = states[k].point.t;
            shot.fire = shot.hit;
            let ev = event_unit(
                &cx,
                &root.mechs,
                ra,
                &shot,
                &states[k],
                view,
                &units_of(&sigs[*sg]),
            );
            if ev.lif > 0.0 {
                return None;
            }
            evs[k][*sg] = Some(ev);
        }
    }
    // ---- the enemy factor of a tick of (owner position, status) at interval k ----
    let mut factors: Vec<((usize, usize, usize), f64)> = Vec::new();
    let mut sides: Vec<(usize, StatusType, crate::ev::kernel::TickSide)> = Vec::new();
    let mut factor = |owner: usize, s: StatusType, k: usize, heat_full: bool| -> f64 {
        let key = (owner, s.index() + if heat_full { N_ST } else { 0 }, k);
        if let Some((_, f)) = factors.iter().find(|(x, _)| *x == key) {
            return *f;
        }
        let oa = &p.attacks[owner].ra;
        let class = InstanceClass {
            radial: oa.roles.contains(wfd_model::AttackRoles::RADIAL),
            melee: Some(false),
            tick: true,
            ms_att: 1.0,
        };
        let side = match sides.iter().find(|(o, st, _)| *o == owner && *st == s) {
            Some((_, _, side)) => *side,
            None => {
                let side = tick_side(&ctx, en, oa, s, class, view);
                sides.push((owner, s, side));
                side
            }
        };
        let arm = ArmModel::of(&ctx, oa, en, s_flat_k[k]);
        let mut es = states[k];
        if heat_full {
            es.heat = HeatDist {
                live: [0.0, 0.0, 0.0, 0.0, 1.0],
                dead: [0.0; 5],
            };
        }
        let f = side.factor_with(Some(&arm), &es);
        factors.push((key, f));
        f
    };
    // ---- direct damage, DoT ticks and Heat values ----
    let mut total = 0.0;
    let mut heat_before = vec![0.0f64; n_int];
    let mut x_bar = 0.0f64;
    for (t, sg) in &shots {
        let k = interval_of(*t);
        let Some(ev) = evs[k][*sg].as_ref() else {
            continue;
        };
        total += ev.damage() + ev.child.iter().sum::<f64>();
        for d in &ev.dots {
            let owner = match usize::from(d.owner).checked_sub(1) {
                None => fp.pos,
                Some(c) => match sigs[*sg].children.get(c) {
                    Some((cp, _)) => *cp,
                    None => continue,
                },
            };
            if !p.attacks[owner].member {
                continue;
            }
            let per_tick = d.base.max(0.0) + (d.own.eta * d.group_plus_one).max(0.0);
            if per_tick <= 0.0 {
                continue;
            }
            for m in 0..d.ticks {
                let u = t + grid(d.delta + f64::from(m));
                if u > t_win_us {
                    break;
                }
                total += per_tick * factor(owner, d.status, interval_of(u), false);
            }
        }
        if ev.heat_v > 0.0 {
            // Every Heat proc at or before the pulse's interval end (a pulse sees the procs before it).
            for (kk, hb) in heat_before.iter_mut().enumerate() {
                if *t <= edge(kk + 1) || kk + 1 == n_int {
                    *hb += ev.heat_v;
                }
            }
            let eta_h = ev.eta[h];
            if eta_h > 0.0 {
                x_bar = x_bar.max(ev.heat_xeta / eta_h);
            }
        }
    }
    if heat_before.iter().any(|v| *v > 0.0) {
        let a_plus = crate::status::dot::dot_acc(&ctx);
        for (k, hb) in heat_before.iter().enumerate() {
            if *hb <= 0.0 {
                continue;
            }
            let len = (edge(k + 1) - edge(k)) as f64 / TIME_GRID_PER_S;
            let pulses = len.floor() + 1.0;
            total += pulses * (hb + a_plus * x_bar) * factor(fp.pos, StatusType::HEA, k, true);
        }
    }
    Some(total / t_win)
}

// Exact comparisons are intended: the vectors' values are exact in binary and the kernel must agree with
// `Engine::ev` bit for bit.
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::Engine;
    use crate::EvalUnit;
    use crate::ev::kernel::tests::Fixture;
    use crate::ev::opt_kernel::ObjectiveSpec;

    fn objective(metric: Metric, view: View, f: &Fixture) -> ObjectiveSpec {
        ObjectiveSpec {
            metric,
            view,
            units: smallvec::smallvec![(
                EvalUnit {
                    attacks: smallvec::smallvec![f.cb.attacks[0]],
                    combined: false,
                },
                1.0
            )],
            window: f.cs.window,
        }
    }

    #[test]
    fn bound_is_at_least_window_exact_on_the_worked_example() {
        // engine.md §7.2: Bound ≥ WindowExact of the same point; the 00 §3.8 build is covered by the envelope.
        let f = Fixture::braton();
        let e = Engine::new(f.gd.bundle());
        let x = f.cb.point();
        let mut ws = Workspace::new();
        for view in [View::Armor, View::Health] {
            let o = objective(Metric::DpsWindow, view, &f);
            let k = e.kernel(&f.cs, &o);
            let p = k.prepare(&x, &k.statics().units[0][0], &mut ws).unwrap();
            let env = envelope(&p, view).expect("the envelope covers the worked example");
            let ex = k.score(&x, Fidelity::WindowExact, &mut ws).primary;
            eprintln!("{view:?}: bound {env} exact {ex} ratio {}", env / ex);
            assert!(env >= ex, "{view:?}: bound {env} < exact {ex}");
            // A useful bound: within a factor 2 of the exact value.
            assert!(env <= 2.0 * ex, "{view:?}: bound {env} vs exact {ex}");
            let b = k.bound(&x, &mut ws);
            assert_eq!(b.band, 0);
            assert_eq!(b.primary, env);
            assert!(b >= k.score(&x, Fidelity::WindowExact, &mut ws));
            assert!(ws.check().is_ok());
        }
    }

    #[test]
    fn bound_of_the_other_metrics_is_the_relaxed_score() {
        // Steady and hit metrics and TTK: the relaxed point's own score with the tie fields at +∞.
        let f = Fixture::braton();
        let e = Engine::new(f.gd.bundle());
        let x = f.cb.point();
        let mut ws = Workspace::new();
        for (m, v) in [
            (Metric::DpsBurst, View::Armor),
            (Metric::DpsSustained, View::Health),
            (Metric::HitFresh, View::Armor),
            (Metric::HitInfight, View::Armor),
            (Metric::Ttk, View::Layered),
            (Metric::TtkNoarmor, View::Layered),
        ] {
            let o = objective(m, v, &f);
            let k = e.kernel(&f.cs, &o);
            let s = k.score(&x, Fidelity::WindowExact, &mut ws);
            let b = k.bound(&x, &mut ws);
            assert_eq!(b, s.as_bound(), "{m:?}");
            assert!(b >= s);
        }
    }
}
