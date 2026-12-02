//! DoT ticks (00 E-13; 03 E-3.4, E-3.5, E-3.6): weapon-side terms snapshotted at proc creation (CD-05), the "+1"
//! accumulator (D-025), tick counts `floor(6·(1 + SD + SD_s) + ε)` (CD-06), ELE/GAS tick groups, the tick schedule on
//! the µs grid, and the DoT detonation of 03 E-3.14. Owner: T14.

use wfd_model::{CompatFlags, StatusType};

use crate::StageCtx;
use crate::resolve::ResolvedAttack;
use crate::spec_constants::{DOT_ACC, TIME_GRID_PER_S};
use crate::status::rules::{first_tick, k_dot, sd_eff, tick_count};

/// Weapon-side terms of one DoT proc, snapshotted at its creation (E-13, CD-05).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProcSnapshot {
    /// seed_p = Y·(1 + F)·G·b·c_k·Part_dot (not quantized).
    pub seed: f64,
    /// E^dot_s, the elemental DoT scaling of s (01 E-1.15).
    pub elem_dot: f64,
    /// F_tick,p (the inducing instance's F; Heat inherit overrides it, 03 §10.3).
    pub f_tick: f64,
    /// A_sd.
    pub a_sd: f64,
    /// A_sd,s.
    pub a_sd_type: f64,
    /// V_sd,p, the status-damage vulnerability live at creation.
    pub v_sd: f64,
    /// M_OG,p of the source attack (overguard only).
    pub m_og: f64,
    /// Proc time t_p (s).
    pub t_proc: f64,
    /// Number of ticks N_s (CD-06).
    pub ticks: u32,
    /// The proc takes the "+1" accumulator a = `dot_acc` (03 E-3.5; 1 in the game profile, D-025). `false` for the
    /// forced proc of an extra hit (00 E-14: seed S_p = XH, no "+1"; 04 E-4.14, Toxic Lash) and for Primary
    /// Debilitate's proc (03 §9.8); a tick group whose oldest proc p₀ has `false` uses a = 0 (03 E-3.5).
    pub plus_one: bool,
    /// MBD_p of Melee Afflictions (04 E-4.20): `B'·(1 + A)·(1 + F)·(1 + A_sd)·c_k·Part_dot` of the proc's source
    /// instance, the page's formula without the CO term, the G members and the beam count that the seed holds (04
    /// Decision, UNVERIFIED, OQ-441). A proc a mechanic adds (an extra hit's forced proc, a `proc_on_event` proc) takes
    /// the terms of the instance it belongs to; a Melee Afflictions stack carries its H_aff. 0 when the source has no
    /// weapon terms (the Magnetic break proc, a stage adapter's snapshot). Addition of T14 (CONTRACTS.md "T14").
    pub mbd: f64,
}

/// MBD_p / (c_k·Part_dot) of 04 E-4.20 for a source attack: `B'·(1 + A)·(1 + F)·(1 + A_sd)` (the base-damage bucket
/// A, the faction bucket F once, the generic status damage A_sd; no CO term, no G, no beam count: 04 Decision,
/// UNVERIFIED, OQ-441). A proc's [`ProcSnapshot::mbd`] is this times its c_k and Part_dot.
pub fn mbd_base(ra: &ResolvedAttack) -> f64 {
    ra.base_total * (1.0 + ra.a) * (1.0 + ra.faction) * (1.0 + ra.status.a_sd)
}

/// The "+1" accumulator `a` (03 E-3.5, `dot_acc`): 1 in the game profile, 0 under the compatibility flag D-025 (the
/// inspiration has none, JS L9154-9204).
pub fn dot_acc(ctx: &StageCtx) -> f64 {
    ctx.trace.touch_row("D-025");
    if ctx.compat.contains(CompatFlags::D025_DOT_1_ACCUMULATOR) {
        0.0
    } else {
        DOT_ACC
    }
}

/// 03 E-3.4: the seed `S_p = Y_i·(1 + F_i)·G_i·b_i·c_k,i·Part_dot,i` of a proc of instance i (Y per E-4.7 with the
/// attack's `co_dot_mode`, not quantized; b the merged beam count of a beam tick, else 1; c_k as rolled by i, the
/// stealth term included; Part_dot = Part, M_son included, D-095).
pub fn proc_seed(y: f64, faction: f64, g: f64, b: f64, c_k: f64, part_dot: f64) -> f64 {
    y * (1.0 + faction) * g * b * c_k * part_dot
}

/// 03 E-3.4: `X_p = K_s·(1 + E^dot_s)·(1 + F_tick,p)·(1 + A_sd + A_sd,s)·V_sd,p` of a proc of status `s` (no crit,
/// no body part: those are in the seed). D-301 (compat): literal Gas bonuses are status damage, so E^dot_GAS moves
/// into the status-damage bucket (`0.5·S·(1 + F)·(1 + A_sd + E_GAS)`, JS L1824-1830, L10462).
pub fn tick_mult(ctx: &StageCtx, snap: &ProcSnapshot, s: StatusType) -> f64 {
    let k = k_dot(ctx, s);
    let (e, a_sd) = if s == StatusType::GAS {
        ctx.trace.touch_row("D-301");
        if ctx.compat.contains(CompatFlags::D301_GAS_ELEMENTAL_BONUS) {
            (0.0, snap.a_sd + snap.a_sd_type + snap.elem_dot)
        } else {
            (snap.elem_dot, snap.a_sd + snap.a_sd_type)
        }
    } else {
        (snap.elem_dot, snap.a_sd + snap.a_sd_type)
    };
    k * (1.0 + e) * (1.0 + snap.f_tick) * (1.0 + a_sd) * snap.v_sd
}

/// E-13 for a single proc of status `s`: the weapon-side tick `(seed_p + a)·X_p` with a = `dot_acc` when
/// `snap.plus_one`, else 0 (03 E-3.5, 00 E-14), and
/// `X_p = K_s·(1 + E^dot_s)·(1 + F_tick,p)·(1 + A_sd + A_sd,s)·V_sd,p` (K_s from `ctx.rules`), before the
/// target-condition dips M_tick(τ) and the enemy side evaluated at tick time (M_OG,p is the enemy side's, on
/// overguard only: [`dot_tick_on_overguard`]). T14.
pub fn dot_tick(ctx: &StageCtx, snap: &ProcSnapshot, s: StatusType) -> f64 {
    let a = if snap.plus_one { dot_acc(ctx) } else { 0.0 };
    (snap.seed + a) * tick_mult(ctx, snap, s)
}

/// The same tick when it lands on overguard: × M_OG,p of the source attack (03 §9.4, 00 E-13 "OG: × Mag · V_OG ·
/// M_OG,p · R_OG"; the enemy side applies the rest). TV-03-38: 35.35 × 8 = 282.8.
pub fn dot_tick_on_overguard(ctx: &StageCtx, snap: &ProcSnapshot, s: StatusType) -> f64 {
    dot_tick(ctx, snap, s) * snap.m_og
}

/// 03 E-3.5: the weapon-side value of one tick group 𝒢 formed in one processing step,
/// `(Σ_{p∈𝒢} S_p·X_p + a·X_{p₀})·M_tick(τ)`, with `members[0]` the oldest proc p₀ (application order); a = 0 when p₀
/// takes no "+1" (an extra hit's or Primary Debilitate's proc). SLA and TOX groups hold one proc, ELE and GAS the
/// instances whose ticks land at the same grid time (Magnetic-break instances form their own group, 03 §13), HEA the
/// episode pool ([`crate::status::heat::pulse`]). An empty group is 0.
pub fn group_tick(ctx: &StageCtx, s: StatusType, members: &[ProcSnapshot], m_tick: f64) -> f64 {
    let Some(p0) = members.first() else {
        return 0.0;
    };
    let sum: f64 = members.iter().map(|p| p.seed * tick_mult(ctx, p, s)).sum();
    let a = if p0.plus_one { dot_acc(ctx) } else { 0.0 };
    (sum + a * tick_mult(ctx, p0, s)) * m_tick
}

/// 03 E-3.6: the grid time of tick m of a proc of `s` applied at grid time `t_proc_us`:
/// `t̂_m = t̂_p + (δ_s + m)·10^6` (SLA, TOX: δ = 1, P2; ELE, GAS: δ = 0, tick 0 in P4c of the proc's shot). Exact
/// integer arithmetic (03 §7).
pub fn tick_time_us(ctx: &StageCtx, s: StatusType, t_proc_us: i64, m: u32) -> i64 {
    let delta = (first_tick(ctx, s) * TIME_GRID_PER_S).round_ties_even() as i64;
    t_proc_us + delta + i64::from(m) * TIME_GRID_PER_S as i64
}

/// The DoT statuses whose procs create tick instances with their own timers (03 §4.1: SLA, TOX, ELE, GAS; HEA is the
/// episode pool, BLA a fuse).
pub fn is_tick_dot(s: StatusType) -> bool {
    matches!(
        s,
        StatusType::SLA | StatusType::TOX | StatusType::ELE | StatusType::GAS
    )
}

/// The statuses whose procs carry a [`ProcSnapshot`] (00 E-13: SLA, HEA, TOX, ELE, GAS DoTs and the BLA stack value).
pub fn is_damaging(s: StatusType) -> bool {
    is_tick_dot(s) || matches!(s, StatusType::HEA | StatusType::BLA)
}

/// The inducing-instance terms a proc snapshot reads that the resolved attack does not hold (03 E-3.4): the base
/// scalar Y of the instance (E-4.7 with the attack's `co_dot_mode`), its G (the static `ra.g` times the live G members
/// the evaluator applied: combo, sniper combo, Devouring Attrition's `g_mult` …), its merged beam count b, its crit
/// factor c_k (MC: rolled; EV: the expectation E[c] of the inducing hit, OQ-017) and its Part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InducingHit {
    /// Y of the instance (CO per `co_dot_mode`).
    pub y: f64,
    /// G of the instance.
    pub g: f64,
    /// b, the merged beam count (1 for non-beam instances).
    pub b: f64,
    /// c_k (MC) or E[c] (EV).
    pub c: f64,
    /// Part_dot = Part of the instance (02 E-2.10, M_son included).
    pub part: f64,
    /// The status-damage vulnerability live on the target when the proc is created, beyond the build's constant
    /// part (Burning Hate, Pageflight: Σ v_j of 03 §9.4); 0 without one.
    pub v_sd_live: f64,
    /// Proc time t_p (s).
    pub t: f64,
}

/// 03 E-3.4 / 00 E-13: the snapshot of a proc of `s` created by an instance of the resolved attack `ra`: the seed
/// with Y, F, G, b, c_k and Part_dot; E^dot_s from `ra.status.dot_k` (K_s·(1 + E^dot_s) for HEA, ELE, TOX, GAS; 0 for
/// SLA and BLA); F_tick = F; A_sd, A_sd,s; V_sd = `ra.status.dot_vuln` (1 + the build's Σ v_j) plus the live part;
/// M_OG of the attack; N_s from SD_p = SD + SD_s (+ an extra hit's `status_duration_add`). Heat inherit (03 §10.3)
/// overrides E^dot_HEA and F_tick when the proc joins an episode ([`crate::status::heat::inherit`]).
pub fn snapshot(
    ctx: &StageCtx,
    ra: &ResolvedAttack,
    s: StatusType,
    hit: &InducingHit,
    dur_add: f64,
) -> ProcSnapshot {
    let i = s.index();
    let k = k_dot(ctx, s);
    let elem_dot = match s {
        StatusType::HEA | StatusType::ELE | StatusType::TOX | StatusType::GAS if k > 0.0 => {
            ra.status.dot_k[i] / k - 1.0
        }
        _ => 0.0,
    };
    let sd_p = sd_eff(ra.status.sd, ra.status.sd_type[i]) + dur_add;
    ProcSnapshot {
        seed: proc_seed(hit.y, ra.faction, hit.g, hit.b, hit.c, hit.part),
        elem_dot,
        f_tick: ra.faction,
        a_sd: ra.status.a_sd,
        a_sd_type: ra.status.a_sd_type[i],
        v_sd: ra.status.dot_vuln + hit.v_sd_live,
        m_og: ra.m_og,
        t_proc: hit.t,
        ticks: tick_count(sd_p),
        mbd: mbd_base(ra) * hit.c * hit.part,
        plus_one: true,
    }
}

/// 03 E-3.14: the weapon-side value of the DoT detonation of one live instance (Harmony heavy attacks): its
/// `n_rem` ticks not yet landed in one damage instance, `N_rem·(S_p + a)·X_p·M_tick(τ)` (the "+1" counted once per
/// remaining tick; Decision, UNVERIFIED, OQ-325).
pub fn detonation_value(
    ctx: &StageCtx,
    snap: &ProcSnapshot,
    s: StatusType,
    n_rem: u32,
    m_tick: f64,
) -> f64 {
    f64::from(n_rem) * dot_tick(ctx, snap, s) * m_tick
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::mini_rules;
    use wfd_model::CompatFlags;

    pub(crate) fn snap(seed: f64, plus_one: bool) -> ProcSnapshot {
        ProcSnapshot {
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
            plus_one,
        }
    }

    #[test]
    fn plus_one_only_for_ordinary_procs() {
        // 03 §9.5 (W:Damage/Calculation line 635): a Slash stack with seed 40 ticks (40 + 1)·0.35 = 14.35.
        // 00 E-14 / 03 §9.8: the forced proc of an extra hit has no "+1": 40·0.35 = 14.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let ordinary = dot_tick(&ctx, &snap(40.0, true), StatusType::SLA);
        let extra_hit = dot_tick(&ctx, &snap(40.0, false), StatusType::SLA);
        assert!((ordinary - 14.35).abs() < 1e-12);
        assert!((extra_hit - 14.0).abs() < 1e-12);
        // The superseded structure (c_k outside the seed): the page's critical seed 80.0195389 gives 28.3568382.
        let crit = dot_tick(&ctx, &snap(80.019_538_9, true), StatusType::SLA);
        assert!((crit - 28.356_838_2).abs() < 5e-7);
    }

    #[test]
    fn tv_03_01_slash_tick_of_the_worked_example() {
        // 00 §3.8 step 6, 03 TV-03-01: Y = 92.75, F = 0.55: seed 143.7625, tick 78.533656 (a = 0: 77.991156); k = 1,
        // CDM 4.401074743270875 inside the seed: 343.787408.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let seed0 = proc_seed(92.75, 0.55, 1.0, 1.0, 1.0, 1.0);
        assert!((seed0 - 143.7625).abs() < 1e-12);
        let s = |seed: f64, plus_one: bool| ProcSnapshot {
            f_tick: 0.55,
            ..snap(seed, plus_one)
        };
        assert!((dot_tick(&ctx, &s(seed0, true), StatusType::SLA) - 78.533656).abs() < 5e-7);
        assert!((dot_tick(&ctx, &s(seed0, false), StatusType::SLA) - 77.991156).abs() < 5e-7);
        let c1 = 1.0 + (4.401_074_743_270_875 - 1.0);
        let seed1 = proc_seed(92.75, 0.55, 1.0, 1.0, c1, 1.0);
        assert!((seed1 - 632.709508).abs() < 5e-7);
        assert!((dot_tick(&ctx, &s(seed1, true), StatusType::SLA) - 343.787408).abs() < 5e-7);
    }

    #[test]
    fn tv_03_04_heat_pool_and_tv_03_05_gas_groups() {
        // TV-03-04: seeds 40 and 80.019541 (Q(2.0) in the seed), E^dot 0.6: (40 + 80.019541 + 1)·0.8 = 96.815633,
        // whichever proc is older; A alone 32.8.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let q = 2.000_488_519_668_579;
        let h = |seed: f64| ProcSnapshot {
            elem_dot: 0.6,
            ..snap(seed, true)
        };
        let a = h(40.0);
        let b = h(40.0 * q);
        assert!((group_tick(&ctx, StatusType::HEA, &[a, b], 1.0) - 96.815633).abs() < 5e-7);
        assert!((group_tick(&ctx, StatusType::HEA, &[b, a], 1.0) - 96.815633).abs() < 5e-7);
        assert!((group_tick(&ctx, StatusType::HEA, &[a], 1.0) - 32.8).abs() < 1e-12);
        // TV-03-05: nine Gas procs, six critical: (3·40 + 6·80.019541 + 1)·0.5 = 300.558622 in either order.
        let mut g: Vec<ProcSnapshot> = (0..3).map(|_| snap(40.0, true)).collect();
        g.extend((0..6).map(|_| snap(40.0 * q, true)));
        assert!((group_tick(&ctx, StatusType::GAS, &g, 1.0) - 300.558622).abs() < 5e-7);
        g.reverse();
        assert!((group_tick(&ctx, StatusType::GAS, &g, 1.0) - 300.558622).abs() < 5e-7);
        // An extra hit's proc as p₀ takes no "+1" (03 E-3.5).
        let mut xh = snap(40.0, false);
        xh.elem_dot = 0.6;
        assert!((group_tick(&ctx, StatusType::HEA, &[xh, a], 1.0) - 64.0).abs() < 1e-12);
    }

    #[test]
    fn tick_times_on_the_grid() {
        // 03 E-3.6: SLA, TOX at t_p + 1 + m; ELE, GAS at t_p + m (tick 0 in P4c); TV-03-18 (b): Toxin at 0.3 s with
        // SD 1.0, last tick (m = 11) at 12,300,000 µs = the expiry.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        assert_eq!(tick_time_us(&ctx, StatusType::SLA, 0, 0), 1_000_000);
        assert_eq!(tick_time_us(&ctx, StatusType::ELE, 2_000_000, 0), 2_000_000);
        assert_eq!(tick_time_us(&ctx, StatusType::TOX, 300_000, 11), 12_300_000);
        let d = crate::status::rules::duration(&ctx, StatusType::TOX, 1.0);
        assert_eq!(300_000 + crate::schedule::grid(d), 12_300_000);
    }

    #[test]
    fn compat_d025_and_d301_change_only_their_terms() {
        // TV-03-03 inspiration form: 0.5 × 748.8 × 1.3 × (1 + 0.9 + 3) = 2384.928 (D-301 and D-025 a = 0).
        let rules = mini_rules();
        let all = StageCtx::new(&rules, CompatFlags::all());
        let game = StageCtx::new(&rules, CompatFlags::empty());
        let g = ProcSnapshot {
            elem_dot: 3.0,
            f_tick: 0.3,
            a_sd: 0.9,
            ..snap(748.8, true)
        };
        assert!((dot_tick(&all, &g, StatusType::GAS) - 2384.928).abs() < 1e-9);
        assert!((dot_tick(&game, &g, StatusType::GAS) - 3704.012).abs() < 1e-9);
        // Only D-025: a = 0 (3699.072); only D-301 with a = 1.
        let d025 = StageCtx::new(&rules, CompatFlags::D025_DOT_1_ACCUMULATOR);
        assert!((dot_tick(&d025, &g, StatusType::GAS) - 3699.072).abs() < 1e-9);
        let d301 = StageCtx::new(&rules, CompatFlags::D301_GAS_ELEMENTAL_BONUS);
        assert!((dot_tick(&d301, &g, StatusType::GAS) - 749.8 * 0.5 * 1.3 * 4.9).abs() < 1e-9);
        // D-301 leaves the other statuses alone.
        let t = ProcSnapshot {
            elem_dot: 2.25,
            f_tick: 0.55,
            ..snap(62.0, true)
        };
        assert!((dot_tick(&d301, &t, StatusType::TOX) - 158.68125).abs() < 1e-9);
    }

    #[test]
    fn tv_03_35_detonation_values() {
        // TV-03-35: Slash S 100, X 0.35, N_rem 4: 4 × 35.35 = 141.4.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let v = detonation_value(&ctx, &snap(100.0, true), StatusType::SLA, 4, 1.0);
        assert!((v - 141.4).abs() < 1e-9);
    }
}
