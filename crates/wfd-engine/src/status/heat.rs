//! Heat (03 §10): one shared episode per target, the pool summed into one tick per second with one "+1" (E-3.7), the
//! armor-strip step counter k_h with its ramp up and down (E-3.8), Heat inherit (03 §10.3, D-028), the pool cap of
//! status-capped enemies (03 §10.2) and external Heat (T-43, 03 §6.3). The functions act on the run state's
//! [`HeatState`] (08 §6.2, T16's type); the simulator calls them in the phases of 03 §7.1 (joins and ignitions in P4b,
//! pulses in P2, the episode end in P3, strip steps in P1). Owner: T14.

use serde_json::{Value, json};
use wfd_model::{CompatFlags, StatusType};

use crate::StageCtx;
use crate::mc::state::{HeatProc, HeatState};
use crate::schedule::grid;
use crate::spec_constants::{HEAT_STRIP_BASE, HEAT_STRIP_STEPS, TIME_GRID_PER_S};
use crate::stage_registry::{R, as_u64, bad, only};
use crate::status::dot::{ProcSnapshot, dot_acc, tick_mult};
use crate::status::rules::{CAP_UNBOUNDED, heat_down_interval, heat_strip, heat_up_interval};

/// The Heat-inherit inputs of 03 §10.3 for one Heat proc: the build's `heat_inherit` v (T-26; 0 = unset) and
/// `heat_inherit_faction` F_inh (`StatusResolved.heat_inherit`, `.heat_inherit_faction`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InheritInputs {
    /// v of T-26 `heatInherit` (0 = unset).
    pub v: f64,
    /// F_inh of T-26 `heatInheritFaction` (default 0).
    pub f_inh: f64,
}

/// 03 §10.3: the tick-level factors of a Heat proc `p` joining an episode whose first proc is `first` (`None`: p
/// ignites the episode and is p₁). Game profile: with T-26 set, E^dot_HEA = v and F_tick = F_inh for every own proc;
/// otherwise a joining proc takes p₁'s E^dot_HEA and F_tick (S_p keeps its own Y, F once, G, b, c_k, Part_dot;
/// A_sd, A_sd,HEA, V_sd, M_OG and SD_p stay its own). Compat D-028: F_tick = F_i (faction squared) and E^dot = v or
/// own, ignoring p₁. A Heat proc of an extra hit follows the same rule (OQ-332).
pub fn inherit(
    ctx: &StageCtx,
    p: &mut ProcSnapshot,
    first: Option<&ProcSnapshot>,
    inputs: InheritInputs,
) {
    ctx.trace.touch_row("D-028");
    let set = inputs.v != 0.0;
    if ctx.compat.contains(CompatFlags::D028_HEAT_INHERIT) {
        if set {
            p.elem_dot = inputs.v;
        }
        return;
    }
    if set {
        p.elem_dot = inputs.v;
        p.f_tick = inputs.f_inh;
    } else if let Some(f) = first {
        p.elem_dot = f.elem_dot;
        p.f_tick = f.f_tick;
    }
}

/// 03 §6.3 (HEA bullet), §10.3: a Heat proc of an episode whose first source is the external Heat of T-43. Game
/// profile: E^dot_HEA = v of T-26 and F_tick = F_inh, each 0 when unset (the external source has no own E^dot or F in
/// the model). Compat D-028: as [`inherit`] (E^dot = v or own, F_tick = F_i; the first source is ignored).
pub fn inherit_external(ctx: &StageCtx, p: &mut ProcSnapshot, inputs: InheritInputs) {
    ctx.trace.touch_row("D-028");
    if ctx.compat.contains(CompatFlags::D028_HEAT_INHERIT) {
        if inputs.v != 0.0 {
            p.elem_dot = inputs.v;
        }
        return;
    }
    p.elem_dot = inputs.v;
    p.f_tick = inputs.f_inh;
}

/// What a Heat application did (03 E-3.7, §10.2, §6.4).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HeatJoin {
    /// The proc ignited a new episode (p₁; the pulse grid starts at its time).
    pub ignited: bool,
    /// The oldest proc left the pool because the pool exceeded cap_HEA (03 §10.2); the new proc is still delivered.
    pub pushed_out: Option<HeatProc>,
    /// The episode end t̂_exp after the application.
    pub t_exp: i64,
}

/// 03 E-3.7, E-3.8: applies a Heat proc `p` (snapshot already built, SD_q in `p.sd`, duration D̂_q in `p.dur_us`) at
/// grid time `t_us`. Ignition when no episode is live: `t_ign = t_p`, pool = {p}, `t_exp = t_p + D_HEA,p`, pending
/// down-steps cancelled and up-steps scheduled at `t_ign + j·ĥ_up`, j = 1 … 4 − k_h, with SD* = SD_p. Join while live:
/// the proc inherits (03 §10.3) from the pool's first member, joins the pool (the oldest leaves beyond `cap`, 03
/// §10.2), `t_exp ← t_p + max_{q∈pool} D_HEA,q`; joining procs do not reschedule up-steps.
///
/// `external`: the target holds external Heat (T-43, `McState.external[HEA] > 0`, 03 §6.3). While its episode
/// ([`external`]) is live, the external source is the first source (the proc inherits by [`inherit_external`]) and
/// keeps the episode live until the horizon end: t̂_exp is not changed by a join.
pub fn join(
    ctx: &StageCtx,
    h: &mut HeatState,
    mut p: HeatProc,
    t_us: i64,
    cap: u8,
    inputs: InheritInputs,
    external: bool,
) -> HeatJoin {
    let mut out = HeatJoin::default();
    if !h.live {
        inherit(ctx, &mut p.snap, None, inputs);
        h.live = true;
        h.t_ign = t_us;
        h.next_pulse = 1;
        h.pool.clear();
        h.pool.push(p);
        h.t_exp = t_us.saturating_add(p.dur_us);
        out.ignited = true;
        // E-3.8 at ignition: cancel the pending down-steps (no up-step is pending outside an episode), schedule the
        // up-steps from the current k_h.
        let k = h.strip.min(HEAT_STRIP_STEPS);
        let up = grid(heat_up_interval(p.sd));
        h.strip_steps.clear();
        for j in 1..=i64::from(HEAT_STRIP_STEPS - k) {
            h.strip_steps.push((t_us + j * up, 1));
        }
    } else {
        if external {
            inherit_external(ctx, &mut p.snap, inputs);
        } else {
            let first = h.pool.first().map(|q| q.snap);
            inherit(ctx, &mut p.snap, first.as_ref(), inputs);
        }
        h.pool.push(p);
        if cap != CAP_UNBOUNDED && h.pool.len() > usize::from(cap) {
            out.pushed_out = Some(h.pool.remove(0));
        }
        if !external {
            let longest = h.pool.iter().map(|q| q.dur_us).max().unwrap_or(0);
            h.t_exp = t_us.saturating_add(longest);
        }
    }
    out.t_exp = h.t_exp;
    out
}

/// The grid time of the next pulse of the live episode (E-3.7: `t̂_ign + m·10^6`, m = `next_pulse`), or `None`
/// when no episode is live or the next pulse lies after t̂_exp.
pub fn next_pulse_time(h: &HeatState) -> Option<i64> {
    if !h.live {
        return None;
    }
    let t = h
        .t_ign
        .checked_add(i64::from(h.next_pulse) * TIME_GRID_PER_S as i64)?;
    (t <= h.t_exp).then_some(t)
}

/// 03 E-3.14: the pulses of the live episode with `τ̂_m ≤ t̂_exp` not yet landed (m ≥ `next_pulse`), counted in closed
/// form; 0 when no episode is live. Not the count of a detonation of the external episode of T-43 (03 E-3.15:
/// [`external_detonation_pulses`]).
pub fn remaining_pulses(h: &HeatState) -> u32 {
    if !h.live {
        return 0;
    }
    let Some(span) = h.t_exp.checked_sub(h.t_ign).filter(|d| *d >= 0) else {
        return 0;
    };
    let last = u32::try_from(span / TIME_GRID_PER_S as i64).unwrap_or(u32::MAX);
    if last < h.next_pulse {
        0
    } else {
        (last - h.next_pulse).saturating_add(1)
    }
}

/// 03 E-3.15: N_rem of a DoT detonation at grid time `t_us` (P4d) of the episode of T-43 external Heat (03 §6.3):
/// the pulses of the pool's shared timer just reset at τ, `#{m ≥ 1 : τ̂ < t̂_ign + m·10^6 ≤ τ̂ + D̂_det}` =
/// `floor((τ̂ + D̂_det − t̂_ign)/10^6) − floor((τ̂ − t̂_ign)/10^6)`, with D̂_det the largest D̂_HEA of the own procs in
/// the pool (the external source has no duration input). The pulse at τ landed in P2; the count is not capped at
/// t̂_exp (the instance lands at τ). 0 for an empty pool or no live episode.
pub fn external_detonation_pulses(h: &HeatState, t_us: i64) -> u32 {
    if !h.live {
        return 0;
    }
    let Some(d_det) = h.pool.iter().map(|q| q.dur_us).max() else {
        return 0;
    };
    let unit = TIME_GRID_PER_S as i64;
    let rel = t_us.saturating_sub(h.t_ign);
    let hi = rel.saturating_add(d_det.max(0)).div_euclid(unit);
    let lo = rel.div_euclid(unit);
    u32::try_from(hi.saturating_sub(lo)).unwrap_or(0)
}

/// 03 E-3.7 / E-3.5: the weapon-side value of the pulse at grid time `t_us` (P2):
/// `(Σ_{q ∈ pool, applied before the pulse} S_q·X_q + a·X_{q₀})·M_tick(τ)`, q₀ the oldest such proc (a = 0 when q₀ is
/// an extra hit's proc). A proc applied at the pulse's own time (P4b) first contributes to the next pulse.
pub fn pulse_value(ctx: &StageCtx, h: &HeatState, t_us: i64, m_tick: f64) -> f64 {
    let mut sum = 0.0;
    let mut first: Option<&ProcSnapshot> = None;
    for q in h.pool.iter().filter(|q| grid(q.snap.t_proc) < t_us) {
        sum += q.snap.seed * tick_mult(ctx, &q.snap, StatusType::HEA);
        if first.is_none() {
            first = Some(&q.snap);
        }
    }
    let Some(p0) = first else {
        return 0.0;
    };
    let a = if p0.plus_one { dot_acc(ctx) } else { 0.0 };
    (sum + a * tick_mult(ctx, p0, StatusType::HEA)) * m_tick
}

/// The weighted M_OG of a pulse that lands on overguard (03 §9.4: each proc's term carries its own M_OG,q, the
/// accumulator M_OG,q₀): the pulse value on overguard before the enemy side.
pub fn pulse_value_on_overguard(ctx: &StageCtx, h: &HeatState, t_us: i64, m_tick: f64) -> f64 {
    let mut sum = 0.0;
    let mut first: Option<&ProcSnapshot> = None;
    for q in h.pool.iter().filter(|q| grid(q.snap.t_proc) < t_us) {
        sum += q.snap.seed * tick_mult(ctx, &q.snap, StatusType::HEA) * q.snap.m_og;
        if first.is_none() {
            first = Some(&q.snap);
        }
    }
    let Some(p0) = first else {
        return 0.0;
    };
    let a = if p0.plus_one { dot_acc(ctx) } else { 0.0 };
    (sum + a * tick_mult(ctx, p0, StatusType::HEA) * p0.m_og) * m_tick
}

/// Marks the pulse at `next_pulse_time` as landed (P2) and returns its value (03 E-3.7).
pub fn land_pulse(ctx: &StageCtx, h: &mut HeatState, m_tick: f64) -> Option<(i64, f64)> {
    let t = next_pulse_time(h)?;
    let v = pulse_value(ctx, h, t, m_tick);
    h.next_pulse = h.next_pulse.saturating_add(1);
    Some((t, v))
}

/// SD* of 03 E-3.8: SD_p of the pool's proc with the largest D_HEA (the first such proc on ties); 0 for an empty pool.
pub fn sd_star(h: &HeatState) -> f64 {
    let mut best: Option<&HeatProc> = None;
    for q in &h.pool {
        if best.is_none_or(|b| q.dur_us > b.dur_us) {
            best = Some(q);
        }
    }
    best.map_or(0.0, |q| q.sd)
}

/// 03 E-3.7 end, E-3.8 (P3 at t̂_exp, after its pulse): SD* is read from the pool before it is cleared, the episode
/// ends, pending up-steps are cancelled and the down-steps scheduled at `t̂_exp + j·ĥ_dn`, j = 1 … k_h. Also the end
/// of a DoT detonation of the episode (03 E-3.14) at its own time `t_us`.
pub fn end(h: &mut HeatState, t_us: i64) {
    let sd = sd_star(h);
    h.live = false;
    h.pool.clear();
    h.t_exp = t_us;
    let dn = grid(heat_down_interval(sd));
    h.strip_steps.clear();
    for j in 1..=i64::from(h.strip.min(HEAT_STRIP_STEPS)) {
        h.strip_steps.push((t_us + j * dn, -1));
    }
}

/// 03 E-3.8 (P1): applies every pending strip step due at or before `t_us` (k_h ± 1, within 0 … 4); returns whether
/// k_h changed.
pub fn step_strip(h: &mut HeatState, t_us: i64) -> bool {
    let mut changed = false;
    while let Some(&(t, d)) = h.strip_steps.first() {
        if t > t_us {
            break;
        }
        h.strip_steps.remove(0);
        let k = i16::from(h.strip) + i16::from(d);
        h.strip = k.clamp(0, i16::from(HEAT_STRIP_STEPS)) as u8;
        changed = true;
    }
    changed
}

/// The next pending strip step time (P1), if any.
pub fn next_strip_step(h: &HeatState) -> Option<i64> {
    h.strip_steps.first().map(|(t, _)| *t)
}

/// `c_heat` of E-15 (05 E-5.10) for the target's current state: `heat_strip(k_h)` with or without live Heat (03 §8,
/// normative; a Heat-immune target never ignites, so k_h stays 0). D-026 (compat): the inspiration's flat 50 % while a
/// Heat episode is live (JS L10815).
pub fn strip_value(ctx: &StageCtx, h: &HeatState) -> f64 {
    ctx.trace.touch_row("D-026");
    if ctx.compat.contains(CompatFlags::D026_HEAT_ARMOR_STRIP) {
        return if h.live { HEAT_STRIP_BASE } else { 0.0 };
    }
    heat_strip(h.strip)
}

/// D-027 (compat): the inspiration gives every Heat proc its own timer in DPS (JS L11139-11143), so a Heat proc is an
/// independent DoT instance with `floor(6(1 + SD) + ε)` ticks from t_p + 1 s and no shared episode; the game rule is the
/// episode of E-3.7.
pub fn own_timers(ctx: &StageCtx) -> bool {
    ctx.trace.touch_row("D-027");
    ctx.compat.contains(CompatFlags::D027_HEAT_STACKING)
}

/// External Heat of T-43 (03 §6.3): Heat is present for the whole window, k_h = 4 throughout, the pulse grid is
/// anchored at t = 0 and the episode never ends inside the window (own procs join it and stay in the pool, cap_HEA
/// still applying; [`join`] with `external`). Sets the state at the start of a run; `t_end_us` is the end of the
/// pass's horizon (view pass: t̂_win; layered pass: t̂_ttk_max), where the external source stops keeping the episode
/// live: t̂_exp = `t_end_us`, so its pulses are finite. A DoT detonation does not end this episode and its N_rem does
/// not read t̂_exp (03 E-3.15: [`external_detonation_pulses`]).
pub fn external(h: &mut HeatState, t_end_us: i64) {
    h.live = true;
    h.t_ign = 0;
    h.t_exp = t_end_us.max(0);
    h.next_pulse = 1;
    h.pool.clear();
    h.strip = HEAT_STRIP_STEPS;
    h.strip_steps.clear();
}

/// Stage adapter `heat_strip` (engine.md §14; 03 E-3.3, E-3.8): `{ k_h }` → `{ strip }`, the strip of the step
/// counter k_h (0 … 4). With `{ k_h, sd, dt }` the decay tail of E-3.8: an episode ends at t̂_exp with counter k_h and
/// SD* = `sd`, the down-steps land at t̂_exp + j·ĥ_dn (a step at time t applies to instances at t), and the result is
/// the counter and its strip at t̂_exp + `dt` → `{ k_h, strip }` ([`end`], [`step_strip`]). Registered by T14 (the
/// C-21 rule of `stage_registry.rs`).
pub fn stage_heat_strip(v: &Value) -> R<Value> {
    only(v, "heat_strip", &["k_h", "sd", "dt"])?;
    let k = as_u64(
        v.get("k_h").ok_or_else(|| bad("missing field \"k_h\""))?,
        "k_h",
    )?;
    let k = u8::try_from(k)
        .ok()
        .filter(|k| *k <= HEAT_STRIP_STEPS)
        .ok_or_else(|| bad("k_h: 0 … 4"))?;
    let num = |name: &str| -> R<Option<f64>> {
        v.get(name)
            .map(|x| {
                x.as_f64()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| bad(format!("{name}: a number")))
            })
            .transpose()
    };
    match (num("sd")?, num("dt")?) {
        (None, None) => Ok(json!({ "strip": heat_strip(k) })),
        (Some(sd), Some(dt)) if dt >= 0.0 => {
            let mut h = HeatState {
                live: true,
                strip: k,
                ..HeatState::default()
            };
            h.pool.push(HeatProc {
                seq: 0,
                snap: ProcSnapshot {
                    seed: 0.0,
                    elem_dot: 0.0,
                    f_tick: 0.0,
                    a_sd: 0.0,
                    a_sd_type: 0.0,
                    v_sd: 1.0,
                    m_og: 1.0,
                    t_proc: 0.0,
                    ticks: 0,
                    mbd: 0.0,
                    plus_one: true,
                },
                dur_us: 0,
                sd,
            });
            end(&mut h, 0);
            step_strip(&mut h, grid(dt));
            Ok(json!({ "k_h": h.strip, "strip": heat_strip(h.strip) }))
        }
        _ => Err(bad("sd and dt (≥ 0) go together")),
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // strip values are exact quarters
mod tests {
    use super::*;
    use crate::test_support::mini_rules;

    fn snap(seed: f64, t: f64) -> ProcSnapshot {
        ProcSnapshot {
            seed,
            elem_dot: 0.0,
            f_tick: 0.0,
            a_sd: 0.0,
            a_sd_type: 0.0,
            v_sd: 1.0,
            m_og: 1.0,
            t_proc: t,
            ticks: 6,
            mbd: 0.0,
            plus_one: true,
        }
    }

    fn proc(seq: u64, seed: f64, t: f64, sd: f64) -> HeatProc {
        HeatProc {
            seq,
            snap: snap(seed, t),
            dur_us: grid(6.0 * (1.0 + sd)),
            sd,
        }
    }

    /// Lands every pulse of the episode (P2) and ends it (P3) at t̂_exp; the pulses and their total.
    fn run(ctx: &StageCtx, h: &mut HeatState, procs: &[HeatProc], cap: u8) -> Vec<(i64, f64)> {
        let mut out = Vec::new();
        let mut pending: Vec<HeatProc> = procs.to_vec();
        loop {
            let next_pulse = next_pulse_time(h);
            let next_proc = pending.first().map(|p| grid(p.snap.t_proc));
            // P1 strip steps due before the next event (03 §7.1).
            let t_next = match (next_pulse, next_proc) {
                (Some(a), Some(b)) => a.min(b),
                (a, b) => a.or(b).unwrap_or(h.t_exp),
            };
            step_strip(h, t_next);
            match (next_pulse, next_proc) {
                (Some(tp), Some(tq)) if tp <= tq => out.push(land_pulse(ctx, h, 1.0).unwrap()),
                (_, Some(tq)) => {
                    let p = pending.remove(0);
                    join(ctx, h, p, tq, cap, InheritInputs::default(), false);
                }
                (Some(_), None) => out.push(land_pulse(ctx, h, 1.0).unwrap()),
                (None, None) => break,
            }
        }
        let t_exp = h.t_exp;
        step_strip(h, t_exp);
        end(h, t_exp);
        out
    }

    #[test]
    fn tv_03_17_heat_episode_pulses_and_ramp_down() {
        // TV-03-17: procs at 0 (S 100) and 2.5 (S 200), X 0.5: t_exp 8.5; pulses 1, 2: 50.5; 3 .. 8: 150.5; total
        // 1004; strip up 0.5 .. 2.0, down-steps at 10.0, 11.5, 13.0, 14.5 (1000 → 500 → 594.6036 → … → 1000).
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut h = HeatState::default();
        let pulses = run(
            &ctx,
            &mut h,
            &[proc(0, 100.0, 0.0, 0.0), proc(1, 200.0, 2.5, 0.0)],
            CAP_UNBOUNDED,
        );
        assert_eq!(pulses.len(), 8);
        assert!((pulses[0].1 - 50.5).abs() < 1e-12 && (pulses[1].1 - 50.5).abs() < 1e-12);
        for p in &pulses[2..] {
            assert!((p.1 - 150.5).abs() < 1e-12);
        }
        let total: f64 = pulses.iter().map(|p| p.1).sum();
        assert!((total - 1004.0).abs() < 1e-9);
        let downs: Vec<i64> = h.strip_steps.iter().map(|s| s.0).collect();
        assert_eq!(downs, [10_000_000, 11_500_000, 13_000_000, 14_500_000]);
        let armor = |k: u8| 1000.0 * (1.0 - heat_strip(k));
        let mut seen = Vec::new();
        for t in [10_000_000, 11_500_000, 13_000_000, 14_500_000] {
            step_strip(&mut h, t);
            seen.push(armor(h.strip));
        }
        let want = [594.6036, 707.1068, 840.8964, 1000.0];
        for (a, w) in seen.iter().zip(want) {
            assert!((a - w).abs() < 5e-5, "{a} vs {w}");
        }
    }

    #[test]
    fn tv_03_20_mixed_sd_pool() {
        // TV-03-20: A at 0 (SD 0, S 100), B at 1.5 (SD 1.0, D 12, S 200): t_exp 13.5; pulse 1 50.5, 2 .. 13 150.5;
        // total 1856.5; up-steps with SD* 0 at 0.5 .. 2.0; at 13.5 SD* = 1.0, h_dn 3.0: down at 16.5 … 25.5.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut h = HeatState::default();
        let a = proc(0, 100.0, 0.0, 0.0);
        join(
            &ctx,
            &mut h,
            a,
            0,
            CAP_UNBOUNDED,
            InheritInputs::default(),
            false,
        );
        let ups: Vec<i64> = h.strip_steps.iter().map(|s| s.0).collect();
        assert_eq!(ups, [500_000, 1_000_000, 1_500_000, 2_000_000]);
        let mut h = HeatState::default();
        let pulses = run(&ctx, &mut h, &[a, proc(1, 200.0, 1.5, 1.0)], CAP_UNBOUNDED);
        assert_eq!(h.t_exp, 13_500_000);
        assert_eq!(pulses.len(), 13);
        assert!((pulses[0].1 - 50.5).abs() < 1e-12);
        assert!(pulses[1..].iter().all(|p| (p.1 - 150.5).abs() < 1e-12));
        let total: f64 = pulses.iter().map(|p| p.1).sum();
        assert!((total - 1856.5).abs() < 1e-9);
        let downs: Vec<i64> = h.strip_steps.iter().map(|s| s.0).collect();
        assert_eq!(downs, [16_500_000, 19_500_000, 22_500_000, 25_500_000]);
    }

    #[test]
    fn tv_03_21_pool_cap_on_a_status_capped_enemy() {
        // TV-03-21: cap_HEA 4, procs at 0 … 0.8 with S 100 … 500: the 5th pushes the first out; t_exp 6.8; pulses
        // 1 … 6, each (200 + 300 + 400 + 500 + 1)·0.5 = 700.5; total 4203.0 (uncapped 750.5, 4503.0).
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let procs: Vec<HeatProc> = (0..5)
            .map(|i| proc(i, 100.0 * (i + 1) as f64, 0.2 * i as f64, 0.0))
            .collect();
        for (cap, per, total) in [(4u8, 700.5, 4203.0), (CAP_UNBOUNDED, 750.5, 4503.0)] {
            let mut h = HeatState::default();
            let pulses = run(&ctx, &mut h, &procs, cap);
            assert_eq!(pulses.len(), 6);
            assert!(
                pulses.iter().all(|p| (p.1 - per).abs() < 1e-9),
                "{pulses:?}"
            );
            let sum: f64 = pulses.iter().map(|p| p.1).sum();
            assert!((sum - total).abs() < 1e-9);
        }
    }

    #[test]
    fn tv_03_07_and_03_19_strip_ramp_and_reignition() {
        // TV-03-07: A0 500, SD 0, episode 0 … 6: armor 420.448208 at 0.5, 353.553391 at 1, 297.301779 at 1.5, 250 at
        // 2; down at 7.5, 9, 10.5, 12: 297.301779, 353.553391, 420.448208, 500.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let armor = |h: &HeatState, a0: f64| a0 * (1.0 - strip_value(&ctx, h));
        let mut h = HeatState::default();
        join(
            &ctx,
            &mut h,
            proc(0, 100.0, 0.0, 0.0),
            0,
            CAP_UNBOUNDED,
            InheritInputs::default(),
            false,
        );
        let mut seen = Vec::new();
        for t in [500_000, 1_000_000, 1_500_000, 2_000_000] {
            step_strip(&mut h, t);
            seen.push(armor(&h, 500.0));
        }
        end(&mut h, 6_000_000);
        for t in [7_500_000, 9_000_000, 10_500_000, 12_000_000] {
            step_strip(&mut h, t);
            seen.push(armor(&h, 500.0));
        }
        let want = [
            420.448208, 353.553391, 297.301779, 250.0, 297.301779, 353.553391, 420.448208, 500.0,
        ];
        for (a, w) in seen.iter().zip(want) {
            assert!((a - w).abs() < 5e-7, "{a} vs {w}");
        }
        // TV-03-19: A0 1000; proc at 0 alone; [6, 7.5) 500 with no Heat live; 594.603558 at 7.5; 707.106781 at 9; a
        // second proc at 9.5 (k_h = 2) cancels the pending down-steps and steps up at 10.0 and 10.5: 707.106781 at
        // 9.5, 594.603558 at 10, 500 at 10.5; the new episode ends at 15.5, down-steps 17.0, 18.5, 20.0, 21.5.
        let mut h = HeatState::default();
        join(
            &ctx,
            &mut h,
            proc(0, 100.0, 0.0, 0.0),
            0,
            CAP_UNBOUNDED,
            InheritInputs::default(),
            false,
        );
        step_strip(&mut h, 2_000_000);
        end(&mut h, 6_000_000);
        assert!(!h.live);
        assert!((armor(&h, 1000.0) - 500.0).abs() < 1e-9);
        step_strip(&mut h, 7_500_000);
        assert!((armor(&h, 1000.0) - 594.603558).abs() < 5e-7);
        step_strip(&mut h, 9_000_000);
        assert!((armor(&h, 1000.0) - 707.106781).abs() < 5e-7);
        step_strip(&mut h, 9_500_000);
        join(
            &ctx,
            &mut h,
            proc(1, 100.0, 9.5, 0.0),
            9_500_000,
            CAP_UNBOUNDED,
            InheritInputs::default(),
            false,
        );
        assert!((armor(&h, 1000.0) - 707.106781).abs() < 5e-7);
        let ups: Vec<i64> = h.strip_steps.iter().map(|s| s.0).collect();
        assert_eq!(ups, [10_000_000, 10_500_000]);
        step_strip(&mut h, 10_000_000);
        assert!((armor(&h, 1000.0) - 594.603558).abs() < 5e-7);
        step_strip(&mut h, 10_500_000);
        assert!((armor(&h, 1000.0) - 500.0).abs() < 1e-9);
        assert_eq!(h.t_exp, 15_500_000);
        end(&mut h, 15_500_000);
        let downs: Vec<i64> = h.strip_steps.iter().map(|s| s.0).collect();
        assert_eq!(downs, [17_000_000, 18_500_000, 20_000_000, 21_500_000]);
        // D-026 (compat): flat 50 % while live, 0 after the end.
        let compat = StageCtx::new(&rules, CompatFlags::D026_HEAT_ARMOR_STRIP);
        assert_eq!(strip_value(&compat, &h), 0.0);
        h.live = true;
        assert_eq!(strip_value(&compat, &h), 0.5);
    }

    #[test]
    fn tv_03_06_heat_inherit_and_tv_03_33_t26() {
        // TV-03-06: Panthera (Y 100, F 0.55, E 0.9) and Silva & Aegis Prime (Y 318, F 0, E 0), A_sd 0, k 0.
        let rules = mini_rules();
        let game = StageCtx::new(&rules, CompatFlags::empty());
        let compat = StageCtx::new(&rules, CompatFlags::D025_DOT_1_ACCUMULATOR);
        let panthera = ProcSnapshot {
            seed: 155.0,
            elem_dot: 0.9,
            f_tick: 0.55,
            ..snap(0.0, 0.0)
        };
        let silva = ProcSnapshot {
            seed: 318.0,
            ..snap(0.0, 0.0)
        };
        let pool = |ctx: &StageCtx, a: ProcSnapshot, b: ProcSnapshot| {
            let mut h = HeatState::default();
            let hp = |seq, s| HeatProc {
                seq,
                snap: s,
                dur_us: 6_000_000,
                sd: 0.0,
            };
            join(
                ctx,
                &mut h,
                hp(0, a),
                0,
                CAP_UNBOUNDED,
                InheritInputs::default(),
                false,
            );
            join(
                ctx,
                &mut h,
                hp(1, b),
                0,
                CAP_UNBOUNDED,
                InheritInputs::default(),
                false,
            );
            pulse_value(ctx, &h, 1_000_000, 1.0)
        };
        assert!((pool(&compat, panthera, silva) - 696.4925).abs() < 1e-9);
        assert!((pool(&game, panthera, silva) - 697.965).abs() < 1e-9);
        assert!((pool(&compat, silva, panthera) - 236.5).abs() < 1e-9);
        assert!((pool(&game, silva, panthera) - 237.0).abs() < 1e-9);
        // TV-03-33: v = 0.9, own E 0, Y 100, F 0.3, one proc S 130: F_inh 0 → 124.45, F_inh 0.3 → 161.785; compat
        // D-028 (F_tick = F_i = 0.3, a = 0) → 160.55.
        let own = ProcSnapshot {
            seed: 130.0,
            f_tick: 0.3,
            ..snap(0.0, 0.0)
        };
        let tick = |ctx: &StageCtx, f_inh: f64| {
            let mut p = own;
            inherit(ctx, &mut p, None, InheritInputs { v: 0.9, f_inh });
            crate::status::dot::dot_tick(ctx, &p, StatusType::HEA)
        };
        assert!((tick(&game, 0.0) - 124.45).abs() < 1e-9);
        assert!((tick(&game, 0.3) - 161.785).abs() < 1e-9);
        let d028 = StageCtx::new(
            &rules,
            CompatFlags::D028_HEAT_INHERIT | CompatFlags::D025_DOT_1_ACCUMULATOR,
        );
        assert!((tick(&d028, 0.0) - 160.55).abs() < 1e-9);
    }

    #[test]
    fn heat_strip_stage_adapter() {
        let out = stage_heat_strip(&json!({ "k_h": 4 })).unwrap();
        assert_eq!(out["strip"], json!(0.5));
        // TV-05-33 decay tail (SD 0, ĥ_dn 1.5 s): k_h 3 at t_exp + 1.5, 0 at t_exp + 6.
        let out = stage_heat_strip(&json!({ "k_h": 4, "sd": 0.0, "dt": 1.5 })).unwrap();
        assert_eq!(out["k_h"], json!(3));
        assert!((out["strip"].as_f64().unwrap() - heat_strip(3)).abs() < 1e-15);
        let out = stage_heat_strip(&json!({ "k_h": 4, "sd": 0.0, "dt": 6.0 })).unwrap();
        assert_eq!(out["k_h"], json!(0));
        assert!(stage_heat_strip(&json!({ "k_h": 4, "dt": 1.0 })).is_err());
        assert!(stage_heat_strip(&json!({ "k_h": 5 })).is_err());
        assert!(stage_heat_strip(&json!({ "k": 1 })).is_err());
    }
}
