//! The status rules of 03 §4.1 from `Rules.status` (durations, caps, DoT coefficients K_s, tick offsets δ_s,
//! stacking kinds), with SD and SD_s applied (CD-06, 03 E-3.1), the cap resolution of 03 E-3.2 and the debuff
//! functions of 03 E-3.3. Pure functions over a [`StageCtx`]; the evaluators decide when they run. Owner: T14.

use wfd_model::{Attack, CompatFlags, ForcedRule, N_ST, StatusRule, StatusType};

use crate::StageCtx;
use crate::enemy::ScaledEnemy;
use crate::resolve::ResolvedAttack;
use crate::spec_constants::{
    ARITH_EPS, BOSS_COLD_BLAST_CAP, COLD_CD_FIRST, COLD_CD_FROZEN, COLD_CD_MAX_STACKS,
    COLD_CD_PER_STACK, DOT_BASE_TICKS, EVENSONG_PUNCTURE_CAP, EVENSONG_PUNCTURE_CAP_LOW,
    FROZEN_DURATION, HEAT_DOWN_INTERVAL, HEAT_STRIP_BASE, HEAT_STRIP_STEPS, HEAT_UP_INTERVAL,
    LIFTED_NON_MELEE, OG_COLD_CAP, PUNC_CC_PER_STACK, TAU_SC_PER_STACK, VIP_PUNCTURE_CAP,
};

/// The stored stack cap of a status without a cap: `cap_s = ∞` (03 §4.1 base cap ∞ of SLA, HEA (pool), ELE, TOX,
/// when neither the enemy (05 §4.4) nor E-3.2 lowers it). Every finite cap is far below it (the largest is COR's
/// `10 + β_COR`), so `cap == CAP_UNBOUNDED` is the only test for "uncapped" in `StatusResolved.caps`,
/// `ScaledEnemy.caps`, the EV capped sums (08 E-8.3) and MC insertion (03 §6.2).
pub const CAP_UNBOUNDED: u8 = u8::MAX;

/// The 03 §4.1 row of status `s` from the bundle's rules (`Rules.status`, indexed by `StatusType::index`).
pub fn rule<'r>(ctx: &StageCtx<'r>, s: StatusType) -> Option<&'r StatusRule> {
    ctx.rules.status.get(s.index())
}

/// SD_p = SD + SD_s of the proc's source (03 E-3.1, §5).
pub fn sd_eff(sd: f64, sd_type: f64) -> f64 {
    sd + sd_type
}

/// 03 §5.1: a proc of a status whose duration scales with SD is nullified when SD_p ≤ −1 (D_s ≤ 0): no stack, no DoT
/// instance, no debuff, not counted in n, not delivered (03 §6.4). Blast is the exception (its host hit lands at once,
/// [`crate::status::blast`]); MIC, KND and LIF do not scale with SD and are never nullified.
pub fn nullified(ctx: &StageCtx, s: StatusType, sd_p: f64) -> bool {
    rule(ctx, s).is_some_and(|r| r.sd_scales) && 1.0 + sd_p <= 0.0
}

/// 03 E-3.1: `D_s = D0_s·(1 + SD_p)` for every status whose duration scales with SD; `D0_s` for KND (LIF's duration is
/// [`lifted_duration`]); +∞ for MIC (permanent) and for a row without a duration. No rounding but the 1 µs grid
/// (03 §7); a result ≤ 0 means the proc is [`nullified`].
pub fn duration(ctx: &StageCtx, s: StatusType, sd_p: f64) -> f64 {
    let Some(r) = rule(ctx, s) else {
        return f64::INFINITY;
    };
    let Some(d0) = r.duration else {
        return f64::INFINITY;
    };
    if r.sd_scales { d0 * (1.0 + sd_p) } else { d0 }
}

/// 03 E-3.1 (CD-06): `N_s = floor(6·(1 + SD_p) + ε)` ticks of a SLA, TOX, ELE or GAS instance (also the Magnetic
/// break proc, 03 E-3.10, and a lone Heat proc's pulses); 0 when the product is not positive (03 §5.1: SD_p < −5/6
/// gives an instance that exists but deals no tick).
pub fn tick_count(sd_p: f64) -> u32 {
    let x = (DOT_BASE_TICKS * (1.0 + sd_p) + ARITH_EPS).floor();
    if x.is_finite() && x > 0.0 {
        x as u32
    } else {
        0
    }
}

/// The first-tick offset δ_s of a DoT status (03 §4.1: SLA, TOX, HEA 1 s; ELE, GAS 0 s) from the bundle; 0 for a
/// row without one.
pub fn first_tick(ctx: &StageCtx, s: StatusType) -> f64 {
    rule(ctx, s).and_then(|r| r.first_tick).unwrap_or(0.0)
}

/// The DoT coefficient K_s of 03 §4.1 / E-3.4 from the bundle (0.35 SLA; 0.5 HEA, TOX, ELE, GAS; 0.3 BLA); 0 for a
/// status without one.
pub fn k_dot(ctx: &StageCtx, s: StatusType) -> f64 {
    rule(ctx, s).and_then(|r| r.k_dot).unwrap_or(0.0)
}

/// Frozen duration `D_frz = 3·(1 + SD_p)` of the freezing proc (03 E-3.1, E-3.11); the bundle's COL parameter
/// `frozen_duration` replaces the spec base 3 when present.
pub fn frozen_duration(ctx: &StageCtx, sd_p: f64) -> f64 {
    let base = rule(ctx, StatusType::COL)
        .and_then(|r| r.params.get("frozen_duration").copied())
        .unwrap_or(FROZEN_DURATION);
    base * (1.0 + sd_p)
}

/// Heat strip up-step interval `h_up = 0.5·(1 + SD*)` (03 E-3.1, E-3.8).
pub fn heat_up_interval(sd_star: f64) -> f64 {
    HEAT_UP_INTERVAL * (1.0 + sd_star)
}

/// Heat strip down-step interval `h_dn = 1.5·(1 + SD*)` (03 E-3.1, E-3.8).
pub fn heat_down_interval(sd_star: f64) -> f64 {
    HEAT_DOWN_INTERVAL * (1.0 + sd_star)
}

/// Lifted duration (03 §8.9): `D_LIF = M(c)`, the combo multiplier of the inflicting melee hit before its own combo
/// consumption; 1 s for a non-melee source (`m_c = None`). Not scaled by SD (Decision, UNVERIFIED, OQ-309).
pub fn lifted_duration(m_c: Option<f64>) -> f64 {
    m_c.unwrap_or(LIFTED_NON_MELEE)
}

// ---------------------------------------------------------------------------------------------------------------
// Caps (03 E-3.2)

/// The inputs of 03 E-3.2 for one status at one application.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CapInputs {
    /// `cap_base[s]` of table 4.1; `None` = ∞.
    pub base: Option<u8>,
    /// `ecap_s` of the enemy (05 §4.4: per-type override, else the per-enemy global cap); `None` = ∞.
    pub enemy: Option<u8>,
    /// `og_present` of the view or pass (03 §6.1).
    pub og_present: bool,
    /// The enemy has the `vip` flag (05).
    pub vip: bool,
    /// The enemy has the `boss` flag and is not status-capped (05 §4.4: Cold 4 and Blast 4 only; CD-07).
    pub boss: bool,
    /// The proc's attack has the Evensong trait (02 §4.10, `ForcedRule::Evensong`).
    pub evensong: bool,
    /// β_COR of the shard holder's own weapons (Σ Emerald shards: 2, Tauforged 3; 0 for another player's weapon).
    pub beta_cor: u8,
}

/// 03 E-3.2 for status `s`: `cap0 = min(cap_base[s], ecap_s)`; Cold 4 while `og_present`; VIP Puncture 3 while
/// `og_present`; Evensong Puncture `5 if (ecap_PUN < 5 or og_present) else 7`; `cap_COR = cap0 + β_COR`; plus the
/// boss caps of 05 §4.4 (Cold 4, Blast 4; CD-07). [`CAP_UNBOUNDED`] is ∞. The engine's resolved caps
/// (`ScaledEnemy.caps`, `StatusResolved.caps`) hold every term but Evensong; [`cap_for`] adds it.
pub fn cap(s: StatusType, x: &CapInputs) -> u8 {
    let lo = |a: Option<u8>, b: Option<u8>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, None) => a,
        (None, b) => b,
    };
    let mut c0 = lo(x.base, x.enemy);
    if x.boss && matches!(s, StatusType::COL | StatusType::BLA) {
        c0 = lo(c0, Some(BOSS_COLD_BLAST_CAP));
    }
    if x.og_present && s == StatusType::COL {
        c0 = lo(c0, Some(OG_COLD_CAP));
    }
    if x.og_present && x.vip && s == StatusType::PUN {
        c0 = lo(c0, Some(VIP_PUNCTURE_CAP));
    }
    if s == StatusType::PUN && x.evensong {
        let ecap_low = x.enemy.is_some_and(|e| e < EVENSONG_PUNCTURE_CAP_LOW);
        c0 = Some(if ecap_low || x.og_present {
            EVENSONG_PUNCTURE_CAP_LOW
        } else {
            EVENSONG_PUNCTURE_CAP
        });
    }
    match c0 {
        None => CAP_UNBOUNDED,
        Some(c) if s == StatusType::COR => c.saturating_add(x.beta_cor).min(CAP_UNBOUNDED - 1),
        Some(c) => c,
    }
}

/// The attack carries the Evensong trait of 02 §4.10 (`ForcedRule::Evensong`), which 03 E-3.2 reads.
pub fn is_evensong(atk: &Attack) -> bool {
    atk.forced_cond
        .iter()
        .any(|r| r.rule == Some(ForcedRule::Evensong))
}

/// The cap of status `s` for a proc of the resolved attack `ra` on `en` in a view or pass with `og_present`
/// (03 E-3.2): the resolved caps (`StatusResolved.caps` / `caps_og`: the enemy's caps, the Cold and VIP overguard
/// caps, the boss caps and the build's `stack_cap` rows, β_COR included) with the attack-dependent Evensong rule
/// applied here (CONTRACTS.md T07: "the Evensong rule is attack-dependent and stays in the status stage"). D-305
/// (compat): the inspiration caps live Puncture stacks at 5 even with Evensong.
pub fn cap_for(
    ctx: &StageCtx,
    ra: &ResolvedAttack,
    en: &ScaledEnemy,
    s: StatusType,
    og_present: bool,
    evensong: bool,
) -> u8 {
    let caps: &[u8; N_ST] = if og_present {
        &ra.status.caps_og
    } else {
        &ra.status.caps
    };
    let c = caps[s.index()];
    if s != StatusType::PUN || !evensong {
        return c;
    }
    ctx.trace.touch_row("D-305");
    if ctx.compat.contains(CompatFlags::D305_EVENSONG_PUNCTURE_CAP) {
        // D-305: 7 procs per hit, live stacks capped at the ordinary 5 (JS L12851-12853, L10119-10127).
        return c.min(EVENSONG_PUNCTURE_CAP_LOW);
    }
    let ecap_low = en.caps[s.index()] < EVENSONG_PUNCTURE_CAP_LOW;
    if ecap_low || og_present {
        EVENSONG_PUNCTURE_CAP_LOW
    } else {
        EVENSONG_PUNCTURE_CAP
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Debuff functions (03 E-3.3)

/// `heat_strip(k_h) = 1 − 0.5^(k_h/4)`, k_h ∈ {0 … 4} (03 E-3.3, E-3.8): 0, 0.159104, 0.292893, 0.405396, 0.5. A
/// counter above 4 reads 4.
pub fn heat_strip(k_h: u8) -> f64 {
    let k = k_h.min(HEAT_STRIP_STEPS);
    1.0 - HEAT_STRIP_BASE.powf(f64::from(k) / f64::from(HEAT_STRIP_STEPS))
}

/// `cold_cd(n)` (03 E-3.3, E-3.11): 0 for n = 0; `0.10 + 0.05·(min(n, 9) − 1)` for n ≥ 1; 1.0 while Frozen. A
/// `no_freeze` target at 10 stacks reads `cold_cd(10) = 0.50` (the table stops at 9; Decision, UNVERIFIED, OQ-305).
pub fn cold_cd(n: u8, frozen: bool) -> f64 {
    if frozen {
        return COLD_CD_FROZEN;
    }
    if n == 0 {
        return 0.0;
    }
    COLD_CD_FIRST + COLD_CD_PER_STACK * f64::from(n.min(COLD_CD_MAX_STACKS) - 1)
}

/// `punc_cc(n) = 0.05·n` (03 E-3.3): flat crit chance on non-AoE weapon instances, n ≤ cap_PUN (7 with Evensong).
/// The per-stack value is the bundle's PUN parameter `punc_cc` (0.05).
pub fn punc_cc(ctx: &StageCtx, n: u8) -> f64 {
    let per = rule(ctx, StatusType::PUN)
        .and_then(|r| r.params.get("punc_cc").copied())
        .unwrap_or(PUNC_CC_PER_STACK);
    per * f64::from(n)
}

/// `tau_sc(n) = 1 + 0.10·n` (03 E-3.3), the Tau factor of M_sc,t (02 E-2.11); the per-stack value is the bundle's TAU
/// parameter `per_stack` (0.10).
pub fn tau_sc(ctx: &StageCtx, n: u8) -> f64 {
    let per = rule(ctx, StatusType::TAU)
        .and_then(|r| r.params.get("per_stack").copied())
        .unwrap_or(TAU_SC_PER_STACK);
    1.0 + per * f64::from(n)
}

/// `viral_mult(n)` = `mag_mult(n)` (03 E-3.3): 1 for n = 0, else `2 + 0.25·(n − 1)` (05 E-12 reads it; one
/// implementation, `enemy::layers::debuff_mult`).
pub fn viral_mult(n: u8) -> f64 {
    crate::enemy::debuff_mult(n)
}

/// `corr_strip(n)` (03 E-3.3, 05 E-5.12 with Hydroid's c₁ = 0.50): one implementation, `enemy::armor::corr_strip`.
pub fn corr_strip(n: u8, hydroid: bool) -> f64 {
    crate::enemy::armor::corr_strip(n, hydroid)
}

/// The live status chance of an instance (02 E-2.11 with the Tau stacks before the instance): SC = SC_set when the
/// attack's set-override is active, else `SC_w·M_sc,t` with `M_sc,t = tau_sc(n_TAU)·Π(1 + v)`; the resolved
/// `StatusResolved.sc` holds `SC_w·Π(1 + v)` at zero Tau stacks. `sc_set` is the active override (`None` without
/// one), which the evaluator knows from the attack's terms. A negative SC counts as 0 (SC_r of E-2.11).
pub fn live_sc(ctx: &StageCtx, ra: &ResolvedAttack, n_tau: u8, sc_set: Option<f64>) -> f64 {
    match sc_set {
        Some(x) if x > 0.0 => x,
        _ => (ra.status.sc * tau_sc(ctx, n_tau)).max(0.0),
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the durations and factors compared are exact binary fractions
mod tests {
    use super::*;
    use crate::test_support::mini_rules;

    fn ctx(rules: &wfd_model::Rules) -> StageCtx<'_> {
        StageCtx::new(rules, CompatFlags::empty())
    }

    #[test]
    fn tv_03_09_heat_strip_and_debuff_functions() {
        // 03 TV-03-09: heat_strip k = 0..4: 0, 0.159104, 0.292893, 0.405396, 0.5.
        let want = [0.0, 0.159104, 0.292893, 0.405396, 0.5];
        for (k, w) in want.iter().enumerate() {
            assert!((heat_strip(k as u8) - w).abs() < 5e-7, "k = {k}");
        }
        // corr_strip: n = 1 0.26, 2 0.32, 5 0.50, 10 0.80, 12 0.92, 13 0.98, 14 1.0; Hydroid n = 1 0.50, 9 0.98, 10 1.0.
        for (n, w) in [
            (1, 0.26),
            (2, 0.32),
            (5, 0.50),
            (10, 0.80),
            (12, 0.92),
            (13, 0.98),
            (14, 1.0),
        ] {
            assert!((corr_strip(n, false) - w).abs() < 1e-12, "n = {n}");
        }
        for (n, w) in [(1, 0.50), (9, 0.98), (10, 1.0)] {
            assert!((corr_strip(n, true) - w).abs() < 1e-12, "hydroid n = {n}");
        }
        // viral_mult = mag_mult: n = 0 1, 1 2.0, 4 2.75, 10 4.25.
        for (n, w) in [(0, 1.0), (1, 2.0), (4, 2.75), (10, 4.25)] {
            assert!((viral_mult(n) - w).abs() < 1e-12, "n = {n}");
        }
    }

    #[test]
    fn tv_03_08_cold_cd_table_and_frozen() {
        // 03 TV-03-08: cold_cd(n) for n = 1 .. 9: 0.10 … 0.50; Frozen 1.0; no_freeze 10 stacks 0.50 (E-3.11).
        let want = [0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50];
        for (i, w) in want.iter().enumerate() {
            assert!(
                (cold_cd(i as u8 + 1, false) - w).abs() < 1e-12,
                "n = {}",
                i + 1
            );
        }
        assert_eq!(cold_cd(0, false), 0.0);
        assert_eq!(cold_cd(4, true), 1.0);
        assert!((cold_cd(10, false) - 0.50).abs() < 1e-12);
    }

    #[test]
    fn tv_03_10_puncture_and_tau_functions() {
        // 03 E-3.3: punc_cc(5) = 0.25, punc_cc(7) = 0.35 (Evensong); tau_sc(5) = 1.5, tau_sc(10) = 2.0, so SC 2.10
        // gives 3.15 and 4.20 (TV-03-10).
        let rules = mini_rules();
        let c = ctx(&rules);
        assert!((punc_cc(&c, 5) - 0.25).abs() < 1e-12);
        assert!((punc_cc(&c, 7) - 0.35).abs() < 1e-12);
        assert!((2.1 * tau_sc(&c, 5) - 3.15).abs() < 1e-12);
        assert!((2.1 * tau_sc(&c, 10) - 4.2).abs() < 1e-12);
    }

    #[test]
    fn tv_03_13_durations_and_tick_counts() {
        // 03 TV-03-13: N, D_COR, D_BLA, h_up, h_dn, D_frz, D_VIR, D_PUN per SD.
        let rules = mini_rules();
        let c = ctx(&rules);
        type Row = (f64, u32, f64, f64, f64, f64, f64, f64, f64);
        let rows: [Row; 6] = [
            (-0.5, 3, 4.0, 0.75, 0.25, 0.75, 1.5, 3.0, 5.0),
            (0.0, 6, 8.0, 1.5, 0.5, 1.5, 3.0, 6.0, 10.0),
            (0.55, 9, 12.4, 2.325, 0.775, 2.325, 4.65, 9.3, 15.5),
            (1.0, 12, 16.0, 3.0, 1.0, 3.0, 6.0, 12.0, 20.0),
            (1.1, 12, 16.8, 3.15, 1.05, 3.15, 6.3, 12.6, 21.0),
            (-0.9, 0, 0.8, 0.15, 0.05, 0.15, 0.3, 0.6, 1.0),
        ];
        for (sd, n, cor, bla, up, dn, frz, vir, pun) in rows {
            assert_eq!(tick_count(sd), n, "SD = {sd}");
            let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
            assert!(
                close(duration(&c, StatusType::COR, sd), cor),
                "D_COR at {sd}"
            );
            assert!(
                close(duration(&c, StatusType::BLA, sd), bla),
                "D_BLA at {sd}"
            );
            assert!(close(heat_up_interval(sd), up), "h_up at {sd}");
            assert!(close(heat_down_interval(sd), dn), "h_dn at {sd}");
            assert!(close(frozen_duration(&c, sd), frz), "D_frz at {sd}");
            assert!(
                close(duration(&c, StatusType::VIR, sd), vir),
                "D_VIR at {sd}"
            );
            assert!(
                close(duration(&c, StatusType::PUN, sd), pun),
                "D_PUN at {sd}"
            );
            // On the grid (03 §7) the durations are exact µs.
            assert_eq!(
                crate::schedule::grid(duration(&c, StatusType::COR, sd)),
                (cor * 1e6).round() as i64
            );
        }
        // +0.60, +0.95, −0.55 summed left to right: f64 0.9999999999999998; 12 ticks only with ε; D_COR 16.0 on the
        // grid (f64 15.999999999999998).
        let sd = 0.60 + 0.95 + -0.55;
        assert!(sd < 1.0);
        assert!((DOT_BASE_TICKS * (1.0 + sd)).floor() < 12.0);
        assert_eq!(tick_count(sd), 12);
        assert_eq!(
            crate::schedule::grid(duration(&c, StatusType::COR, sd)),
            16_000_000
        );
        // SD = −1.0: nullified (no stack), Blast's host hit lands at once (03 §5.1); MIC, KND, LIF unaffected.
        assert!(nullified(&c, StatusType::SLA, -1.0));
        assert!(nullified(&c, StatusType::VIR, -1.0));
        assert!(nullified(&c, StatusType::PUN, -1.0));
        assert!(!nullified(&c, StatusType::KND, -1.0));
        assert!(!nullified(&c, StatusType::MIC, -1.0));
        assert!(!nullified(&c, StatusType::SLA, -0.9));
        assert_eq!(duration(&c, StatusType::MIC, 0.0), f64::INFINITY);
    }

    #[test]
    fn tv_03_28_cap_resolution() {
        // 03 TV-03-28: every row of the table (E-3.2).
        use StatusType as S;
        let normal = CapInputs::default();
        let capped4 = CapInputs {
            enemy: Some(4),
            ..normal
        };
        let base = |s: S| -> Option<u8> {
            match s {
                S::SLA | S::HEA | S::ELE | S::TOX => None,
                S::IMP | S::PUN => Some(5),
                _ => Some(10),
            }
        };
        let row = |s: S, x: CapInputs| cap(s, &CapInputs { base: base(s), ..x });
        assert_eq!(row(S::SLA, normal), CAP_UNBOUNDED);
        assert_eq!(row(S::COL, normal), 10);
        // Acolyte: all 4, IMP 3.
        assert_eq!(
            row(
                S::IMP,
                CapInputs {
                    enemy: Some(3),
                    ..normal
                }
            ),
            3
        );
        assert_eq!(row(S::SLA, capped4), 4);
        // Kuva Lich: all 4, IMP 6, RAD 4.
        assert_eq!(
            row(
                S::IMP,
                CapInputs {
                    enemy: Some(6),
                    ..normal
                }
            ),
            5
        );
        assert_eq!(row(S::RAD, capped4), 4);
        // Eximus with OG: layered OG > 0 and the overguard view 4; health, armor, shield views and after the break 10.
        let og = CapInputs {
            og_present: true,
            ..normal
        };
        assert_eq!(row(S::COL, og), 4);
        assert_eq!(row(S::COL, normal), 10);
        // VIP with OG, layered, OG > 0: PUN 3.
        assert_eq!(row(S::PUN, CapInputs { vip: true, ..og }), 3);
        // Evensong: normal 7, Eximus with OG 5, Acolyte (all 4) 5.
        let ev = |x: CapInputs| CapInputs {
            evensong: true,
            ..x
        };
        assert_eq!(row(S::PUN, ev(normal)), 7);
        assert_eq!(row(S::PUN, ev(og)), 5);
        assert_eq!(row(S::PUN, ev(capped4)), 5);
        // Emerald shards: capped 4 + 2 = 6, Tauforged + 3 = 7, two Emerald on a normal enemy 14, another player's
        // weapon 4.
        assert_eq!(
            row(
                S::COR,
                CapInputs {
                    beta_cor: 2,
                    ..capped4
                }
            ),
            6
        );
        assert_eq!(
            row(
                S::COR,
                CapInputs {
                    beta_cor: 3,
                    ..capped4
                }
            ),
            7
        );
        assert_eq!(
            row(
                S::COR,
                CapInputs {
                    beta_cor: 4,
                    ..normal
                }
            ),
            14
        );
        assert_eq!(row(S::COR, capped4), 4);
        // Boss (not status-capped): VIR 10, COL 4, BLA 4.
        let boss = CapInputs {
            boss: true,
            ..normal
        };
        assert_eq!(row(S::VIR, boss), 10);
        assert_eq!(row(S::COL, boss), 4);
        assert_eq!(row(S::BLA, boss), 4);
    }
}
