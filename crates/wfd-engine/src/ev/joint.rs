//! Joint enumeration of crit, Puncture and Cold stacks, armor and attenuation (08 E-8.9 steps 3-6; 02 E-2.9): `E[c]`
//! over the joint support of Puncture stacks (0..cap) and Cold stacks (0..cap + Frozen) under independent capped
//! Poisson laws, `E[1 − DR(A_eff)]` over Corrosive stacks, Heat presence and the strip ramp. Owner: T15a.
//!
//! The crit factor is never `E[k]·E[CDM]` (TV-08-25(a)): [`CritModel::expect`] sums `P(n_P)·P(n_C)·Σ_k P(k | CC(n_P))·
//! c_k(n_P, n_C)` with any factor of the PUN or COL group the caller multiplies in (a CO indicator, Secondary Shiver's
//! n_COL,j, a Spiteful Defilement predicate), which is E-8.9 step 4 for the two groups the crit factor reads.

use smallvec::SmallVec;
use wfd_model::{EnemyFlags, StatusType};

use crate::StageCtx;
use crate::enemy::ScaledEnemy;
use crate::enemy::armor::{ArmorStrips, armor_dr, corr_strip, effective_armor_with};
use crate::ev::poisson::LiveCount;
use crate::resolve::crit::{TierDist, crit_chance, crit_factor, crit_tiers};
use crate::resolve::{HitPart, ResolvedAttack};
use crate::spec_constants::COLD_FREEZE_STACKS;
use crate::status::rules::{cold_cd, heat_strip, punc_cc};

/// Largest number of tiers [`TierMarginal`] holds (the 3 tiers of 02 E-2.7 shifted by the Puncture stacks across
/// integer CC values).
pub const MAX_TIERS: usize = 8;

/// The crit terms of one instance as functions of the PUN and COL counts it reads (02 E-2.4, E-2.5, E-2.7, E-2.8; 08
/// E-8.9 step 3): `c(n_P, n_C) = c_0 + k·(h·CDM(n_P, n_C) − 1)` with the tier law of CC(n_P).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CritModel {
    /// The crit-chance set-override (02 E-2.4: CC_set replaces every other term, Puncture included); `None` without.
    pub cc_set: Option<f64>,
    /// CC0.
    pub cc0: f64,
    /// CC0+.
    pub cc_base_add: f64,
    /// ΣCC_rel (the instance's hit-context terms included).
    pub cc_rel: f64,
    /// ΣCC_abs,static.
    pub cc_abs: f64,
    /// CC_min (0 = no floor source).
    pub cc_floor: f64,
    /// M_cc.
    pub cc_final_mul: f64,
    /// punc_cc per Puncture stack (03 E-3.3); 0 on radial instances (rad' = 0).
    pub punc_per: f64,
    /// CDM with the quantized base Q (02 E-2.5; static ΣCD_abs, no Cold, no Doughty).
    pub cdm: f64,
    /// CDM with the Prelude base Q_cond (= `cdm` without the perk).
    pub cdm_cond: f64,
    /// θ_P (strict): `Q_cond` while CC < θ_P.
    pub theta_p: Option<f64>,
    /// rad' of 02 E-2.5: Cold enters ΣCD_abs,i (non-radial instances).
    pub cold: bool,
    /// The target can freeze (`n_COL = 10` reads Frozen, cold_cd = 1.0; A-8). False in the `overguard` view and on
    /// `no_freeze` targets.
    pub freezable: bool,
    /// Doughty (02 E-2.5a), its own ΣCD_abs,i term.
    pub doughty: f64,
    /// M_cdf.
    pub m_cdf: f64,
    /// p_vig.
    pub p_vig: f64,
    /// π_p, Critical Promotion of the part.
    pub tier_add: u8,
    /// χ_i = 0: the tier is forced to 0 (02 E-2.6).
    pub disabled: bool,
    /// h, the head-crit factor of the part.
    pub h: f64,
    /// SDB of a melee stealth hit (c_0 = 1 + SDB), else 0.
    pub sdb: f64,
}

/// The deltas a build's dynamic terms add to the crit rows of one instance (expectations; 08 §5.10 linear uses).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CritDeltas {
    /// Δ ΣCC_rel.
    pub cc_rel: f64,
    /// Δ ΣCC_abs.
    pub cc_abs: f64,
    /// Δ ΣCD_rel.
    pub cd_rel: f64,
    /// Δ ΣCD_abs.
    pub cd_abs: f64,
}

impl CritModel {
    /// The model of an instance of `ra` hitting `part` (`radial`: rad' = 0) on a target that can (`freezable`) or
    /// cannot freeze, with the dynamic deltas of the instance.
    pub fn of(
        ctx: &StageCtx,
        ra: &ResolvedAttack,
        part: &HitPart,
        radial: bool,
        freezable: bool,
        deltas: CritDeltas,
    ) -> CritModel {
        let c = &ra.crit;
        let base = crit_chance(
            c.cc0,
            c.cc_base_add,
            c.cc_rel,
            c.cc_abs,
            c.cc_floor,
            c.cc_final_mul,
        );
        // L3 stores `cc` = CC_set when a set-override is active (E-2.4); a resolved CC that differs from the formula
        // is that override (a CC_set equal to the formula value is misread: R-T15a-10, an explicit field of T13's).
        let cc_set = if (c.cc - base).abs() > f64::EPSILON * base.abs().max(1.0) {
            Some(c.cc)
        } else {
            None
        };
        let cdm_of =
            |q: f64| (q * (1.0 + c.cd_rel + deltas.cd_rel) + c.cd_abs + deltas.cd_abs) * c.m_cdf;
        CritModel {
            cc_set,
            cc0: c.cc0,
            cc_base_add: c.cc_base_add,
            cc_rel: c.cc_rel + deltas.cc_rel,
            cc_abs: c.cc_abs + deltas.cc_abs,
            cc_floor: c.cc_floor,
            cc_final_mul: c.cc_final_mul,
            punc_per: if radial { 0.0 } else { punc_cc(ctx, 1) },
            cdm: cdm_of(c.q.q),
            cdm_cond: cdm_of(c.q_cond.q),
            theta_p: c.theta_p,
            cold: !radial,
            freezable,
            doughty: c.doughty,
            m_cdf: c.m_cdf,
            p_vig: c.p_vig,
            tier_add: part.tier_add,
            disabled: part.crit_disabled,
            h: part.h,
            sdb: 0.0,
        }
    }

    /// CC of the instance at `n_p` Puncture stacks (02 E-2.4).
    pub fn cc(&self, n_p: u32) -> f64 {
        if let Some(x) = self.cc_set {
            return x;
        }
        crit_chance(
            self.cc0,
            self.cc_base_add,
            self.cc_rel,
            self.cc_abs + self.punc_per * f64::from(n_p),
            self.cc_floor,
            self.cc_final_mul,
        )
    }

    /// CDM at CC and n_C (02 E-2.5): the Prelude base while CC < θ_P, plus Cold (non-radial) and Doughty in ΣCD_abs,i.
    pub fn cdm_at(&self, cc: f64, n_c: u32) -> f64 {
        let base = match self.theta_p {
            Some(th) if cc < th => self.cdm_cond,
            _ => self.cdm,
        };
        let cold = if self.cold && n_c > 0 {
            let frozen = self.freezable && n_c >= u32::from(COLD_FREEZE_STACKS);
            cold_cd(u8::try_from(n_c).unwrap_or(u8::MAX), frozen)
        } else {
            0.0
        };
        base + (cold + self.doughty) * self.m_cdf
    }

    /// The tier law at CC (02 E-2.7; [`TierDist::DISABLED`] for χ = 0).
    pub fn tiers(&self, cc: f64) -> TierDist {
        if self.disabled {
            TierDist::DISABLED
        } else {
            crit_tiers(cc, self.p_vig, self.tier_add)
        }
    }

    /// c_k (02 E-2.8).
    pub fn c_k(&self, k: u32, cdm: f64) -> f64 {
        if self.disabled {
            return 1.0 + self.sdb;
        }
        crit_factor(k, cdm, self.h, self.sdb)
    }

    /// `E[Σ_k P(k | n_P)·c_k(n_P, n_C)·g(k)·fp(n_P)·fc(n_C)]` over independent PUN and COL counts (08 E-8.9 steps 3-4;
    /// 02 E-2.9). `g` is the tier factor of 02 E-2.19 (`MechanicEv::ev_tier_factor`), `fp` and `fc` any factor of the
    /// PUN and COL groups the term also reads (1 for the plain E[c]).
    pub fn expect(
        &self,
        pun: &LiveCount,
        col: &LiveCount,
        g: &dyn Fn(u32) -> f64,
        fp: &dyn Fn(u32) -> f64,
        fc: &dyn Fn(u32) -> f64,
    ) -> f64 {
        let mut total = 0.0;
        pun.for_each(|n_p, pp| {
            let wp = pp * fp(n_p);
            if wp == 0.0 {
                return;
            }
            let cc = self.cc(n_p);
            let d = self.tiers(cc);
            let mut inner = 0.0;
            col.for_each(|n_c, pc| {
                let wc = pc * fc(n_c);
                if wc == 0.0 {
                    return;
                }
                let cdm = self.cdm_at(cc, n_c);
                let mut s = 0.0;
                for (i, p) in d.p.iter().enumerate() {
                    if *p != 0.0 {
                        let k = d.base + i as u32;
                        s += p * self.c_k(k, cdm) * g(k);
                    }
                }
                inner += wc * s;
            });
            total += wp * inner;
        });
        total
    }

    /// The tier law marginal over the PUN count with the crit mass per tier over PUN and COL (02 E-2.7, E-2.9):
    /// what `TierOutcome::Expected` carries.
    pub fn marginal(&self, pun: &LiveCount, col: &LiveCount) -> TierMarginal {
        let mut m = TierMarginal::default();
        let mut base_min = u32::MAX;
        pun.for_each(|n_p, pp| {
            if pp > 0.0 {
                base_min = base_min.min(self.tiers(self.cc(n_p)).base);
            }
        });
        if base_min == u32::MAX {
            base_min = self.tiers(self.cc(0)).base;
        }
        m.base = base_min;
        let mut cols: SmallVec<[(u32, f64); 12]> = SmallVec::new();
        col.for_each(|n_c, pc| cols.push((n_c, pc)));
        pun.for_each(|n_p, pp| {
            let cc = self.cc(n_p);
            let d = self.tiers(cc);
            for (i, p) in d.p.iter().enumerate() {
                if *p == 0.0 {
                    continue;
                }
                let k = d.base + i as u32;
                let slot = ((k - base_min) as usize).min(MAX_TIERS - 1);
                let ec: f64 = cols
                    .iter()
                    .map(|(n_c, pc)| pc * self.c_k(k, self.cdm_at(cc, *n_c)))
                    .sum();
                m.p[slot] += pp * p;
                m.c_mass[slot] += pp * p * ec;
            }
        });
        m
    }
}

/// The tier law of an instance marginal over its PUN count, with the crit mass per tier (02 E-2.7, E-2.9).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TierMarginal {
    /// The lowest tier.
    pub base: u32,
    /// P(k = base + i); the last bin holds every higher tier.
    pub p: [f64; MAX_TIERS],
    /// E[c·1{k = base + i}].
    pub c_mass: [f64; MAX_TIERS],
}

impl TierMarginal {
    /// E[c].
    pub fn mean_c(&self) -> f64 {
        self.c_mass.iter().sum()
    }

    /// E[k].
    pub fn mean_k(&self) -> f64 {
        (0..MAX_TIERS)
            .map(|i| self.p[i] * f64::from(self.base + i as u32))
            .sum()
    }

    /// P(k = `k`).
    pub fn p_tier(&self, k: u32) -> f64 {
        k.checked_sub(self.base)
            .and_then(|i| self.p.get(i as usize))
            .copied()
            .unwrap_or(0.0)
    }

    /// The three-tier form of `TierOutcome::Expected` (02 E-2.7 holds at most three adjacent tiers per CC; with
    /// Puncture moving CC across an integer the marginal can span more, and the tiers above base + 2 are folded into
    /// base + 2 with their crit mass: no expectation of c changes, Decision of T15a).
    pub fn three(&self) -> (TierDist, [f64; 3]) {
        let mut p = [0.0; 3];
        let mut mass = [0.0; 3];
        for i in 0..MAX_TIERS {
            let j = i.min(2);
            p[j] += self.p[i];
            mass[j] += self.c_mass[i];
        }
        let c = [0, 1, 2].map(|j| if p[j] > 0.0 { mass[j] / p[j] } else { 0.0 });
        let dist = TierDist {
            base: self.base,
            p,
            mean: self.mean_k(),
        };
        (dist, c)
    }
}

/// The armor group of 08 E-8.9 step 5 for one instance on the armor view: `A_eff(n_COR, k_h)` with the target's strip
/// rules (05 E-5.10, E-5.11, E-5.12, §9.6), the expected flat strip s_flat and the build's strips.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmModel {
    /// A0.
    pub a0: f64,
    /// The strips (Σ_add, P_pts, f_flat at s_flat).
    pub strips: ArmorStrips,
    /// `armor_strip_immune = all` (A_eff = A0).
    pub immune: bool,
    /// The Hydroid variant of corr_strip (05 E-5.12).
    pub hydroid: bool,
    /// The target is immune to Corrosive (c_corr = 0).
    pub cor_immune: bool,
}

impl ArmModel {
    /// The model of `ra` on `en` with the expected flat strip `s_flat` in a non-depleting view (05 §18: the "shields
    /// first" strips act on armor).
    pub fn of(ctx: &StageCtx, ra: &ResolvedAttack, en: &ScaledEnemy, s_flat: f64) -> ArmModel {
        let mut strips = en.target_strips(ctx, &ra.target.strips, 0.0, false);
        strips.flat = en.flat_factor(s_flat);
        ArmModel {
            a0: en.armor0,
            strips,
            immune: en.flags.contains(EnemyFlags::STRIP_IMMUNE),
            hydroid: en.ext.hydroid,
            cor_immune: en.immune.has(StatusType::COR),
        }
    }

    /// A_eff at (n_COR, k_h).
    pub fn armor(&self, n_cor: u32, k_h: usize) -> f64 {
        if self.immune {
            return self.a0;
        }
        let c = if self.cor_immune {
            0.0
        } else {
            corr_strip(u8::try_from(n_cor).unwrap_or(u8::MAX), self.hydroid)
        };
        effective_armor_with(
            self.a0,
            &self.strips,
            heat_strip(u8::try_from(k_h).unwrap_or(u8::MAX)),
            c,
        )
    }

    /// `1 − DR(A_eff)` at (n_COR, k_h).
    pub fn factor(&self, n_cor: u32, k_h: usize) -> f64 {
        1.0 - armor_dr(self.armor(n_cor, k_h))
    }
}

/// The Heat state of one consumer (08 E-8.5, E-8.6): the strip-counter law split into its live part (an episode is
/// live: Heat present) and its dead part (a ramp-down after an episode, or no episode).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeatDist {
    /// P(live, k_h = x).
    pub live: [f64; 5],
    /// P(dead, k_h = x).
    pub dead: [f64; 5],
}

impl Default for HeatDist {
    /// No Heat: dead at k_h = 0.
    fn default() -> Self {
        HeatDist {
            live: [0.0; 5],
            dead: [1.0, 0.0, 0.0, 0.0, 0.0],
        }
    }
}

impl HeatDist {
    /// P_H.
    pub fn presence(&self) -> f64 {
        self.live.iter().sum()
    }

    /// P(k_h = x) over both parts.
    pub fn strip(&self) -> [f64; 5] {
        let mut out = [0.0; 5];
        for (x, o) in out.iter_mut().enumerate() {
            *o = self.live[x] + self.dead[x];
        }
        out
    }

    /// The live/dead split from the marginals the frozen `PointState` carries (P_H and the law of k_h), taken as
    /// independent: `P(live, x) = P_H·P(x)`. Exact when one of them is degenerate (no Heat, or a live episode at 4).
    #[allow(clippy::needless_range_loop)]
    pub fn from_marginals(presence: f64, strip: &[f64; 5]) -> HeatDist {
        let mut h = HeatDist {
            live: [0.0; 5],
            dead: [0.0; 5],
        };
        for x in 0..5 {
            h.live[x] = presence * strip[x];
            h.dead[x] = (1.0 - presence) * strip[x];
        }
        h
    }

    /// `E[heat_strip(k_h)]`.
    pub fn e_strip(&self) -> f64 {
        let s = self.strip();
        (0..5).map(|x| s[x] * heat_strip(x as u8)).sum()
    }
}

/// `E[f(n_COR, k_h, live)]` over the ARM group of 08 E-8.9 step 5 (independent COR count and Heat state, A-2).
pub fn arm_expect(
    cor: &LiveCount,
    heat: &HeatDist,
    mut f: impl FnMut(u32, usize, bool) -> f64,
) -> f64 {
    let mut total = 0.0;
    cor.for_each(|n, pc| {
        for x in 0..5 {
            if heat.live[x] != 0.0 {
                total += pc * heat.live[x] * f(n, x, true);
            }
            if heat.dead[x] != 0.0 {
                total += pc * heat.dead[x] * f(n, x, false);
            }
        }
    });
    total
}

/// 08 E-8.9 step 4a: `E[c·f(n_D)]` for a crit factor that depends on a predicate on the distinct count n itself
/// (Spiteful Defilement "+1.0 ΣCD_abs while n < 3", 02 §4.3, D-067): `cm_on` while `pred(n)` holds, `cm_off`
/// otherwise. The groups the term also reads (PUN and COL through the crit factor, the debuff group `deb` through `f`)
/// are enumerated by presence (2³ cases, each group's law restricted to that case); the other countable groups enter
/// through the Poisson-binomial law of their presence indicators `rest`, and n = (present R groups) + r + `n_ext`.
/// Exact under A-2 (TV-08-25(b)).
#[allow(clippy::too_many_arguments)]
pub fn expect_with_distinct_pred(
    cm_on: &CritModel,
    cm_off: &CritModel,
    pun: &LiveCount,
    col: &LiveCount,
    deb: &LiveCount,
    f: &dyn Fn(u32) -> f64,
    rest: &[f64],
    n_ext: u32,
    pred: &dyn Fn(u32) -> bool,
) -> f64 {
    let law = crate::ev::poisson::poisson_binomial(rest);
    let one = |_: u32| 1.0;
    let mut total = 0.0;
    for case in 0u8..8 {
        let (p_on, c_on, d_on) = (case & 1 != 0, case & 2 != 0, case & 4 != 0);
        let in_case = |on: bool| move |n: u32| f64::from(u8::from((n >= 1) == on));
        let fp = in_case(p_on);
        let fc = in_case(c_on);
        let e_deb = deb.expect(|n| in_case(d_on)(n) * f(n));
        if e_deb == 0.0 {
            continue;
        }
        let e_on = cm_on.expect(pun, col, &one, &fp, &fc);
        let e_off = cm_off.expect(pun, col, &one, &fp, &fc);
        let bits = u32::from(p_on) + u32::from(c_on) + u32::from(d_on);
        for (r, pr) in law.iter().enumerate() {
            if *pr == 0.0 {
                continue;
            }
            let n = bits + r as u32 + n_ext;
            total += pr * e_deb * if pred(n) { e_on } else { e_off };
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    pub(crate) fn model(cdm: f64) -> CritModel {
        CritModel {
            cc_set: None,
            cc0: 0.30,
            cc_base_add: 0.0,
            cc_rel: 0.0,
            cc_abs: 0.0,
            cc_floor: 0.0,
            cc_final_mul: 1.0,
            punc_per: 0.05,
            cdm,
            cdm_cond: cdm,
            theta_p: None,
            cold: true,
            freezable: true,
            doughty: 0.0,
            m_cdf: 1.0,
            p_vig: 0.0,
            tier_add: 0,
            disabled: false,
            h: 1.0,
            sdb: 0.0,
        }
    }

    #[test]
    fn tv_08_25a_prelude_of_might() {
        // CC(n_P) = 0.30 + 0.05·n_PUN, n_PUN capped Poisson(3.0, cap 5); n_COL capped Poisson(1.5, cap 10) with cold_cd
        // in ΣCD_abs (Frozen 1.0 at 10); CDM0 2.0, +3.0 to the base while CC < 0.50, no quantization: E[c] 2.2666772997.
        let m = CritModel {
            cdm_cond: 5.0,
            theta_p: Some(0.5),
            ..model(2.0)
        };
        let pun = LiveCount::poisson(3.0, 5);
        let col = LiveCount::poisson(1.5, 10);
        let one = |_: u32| 1.0;
        let e = m.expect(&pun, &col, &one, &one, &one);
        assert!(close(e, 2.2666772997, 5e-11), "{e}");
        assert!(close(m.marginal(&pun, &col).mean_c(), e, 1e-12));
        let (d, c) = m.marginal(&pun, &col).three();
        let back: f64 = d.p.iter().zip(c).map(|(p, c)| p * c).sum();
        assert!(close(back, e, 1e-12));
    }

    #[test]
    fn tv_08_25b_spiteful_defilement() {
        // CDM0 2.0, +1.0 in ΣCD_abs while n < 3, n = presence count of VIR (capped Poisson 1.5, cap 10), SLA (presence
        // 1 − e^{−0.7}), PUN (capped Poisson 3.0, cap 5) and COL (capped Poisson 1.5, cap 10): E[c·Vir] 3.0838353460.
        let off = model(2.0);
        let on = model(3.0);
        let vir = LiveCount::poisson(1.5, 10);
        let f = |n: u32| crate::enemy::debuff_mult(n as u8);
        let e = expect_with_distinct_pred(
            &on,
            &off,
            &LiveCount::poisson(3.0, 5),
            &LiveCount::poisson(1.5, 10),
            &vir,
            &f,
            &[-(-0.7f64).exp_m1()],
            0,
            &|n| n < 3,
        );
        assert!(close(e, 3.083835346, 5e-11), "{e}");
    }

    #[test]
    fn tv_08_31_n_col_joint_with_cold_cd() {
        // E[n_COL,2 · cold_cd(N_pre)] with N_pre Poisson(1.2), K_2 of mean 0.6 with P(0) = 0.49: 0.2489660740.
        let pre = LiveCount::poisson(1.2, 10);
        let k = LiveCount {
            certain: 0,
            mu: 0.6,
            z: 0.49,
            n_ext: 0,
            cap: crate::status::CAP_UNBOUNDED,
        };
        assert!(close(k.lambda0(), 0.3343447296, 5e-11));
        let e = pre.expect(|a| {
            let cd = cold_cd(a as u8, a >= 10);
            cd * k.expect(|b| f64::from((a + b).min(10)))
        });
        assert!(close(e, 0.248966074, 5e-11), "{e}");
    }

    #[test]
    fn arm_state_of_the_worked_example() {
        // 00 §3.8 step 9: 10 COR at A0 1355: A_eff 271, DR 0.285132.
        let a = ArmModel {
            a0: 1355.0,
            strips: ArmorStrips::default(),
            immune: false,
            hydroid: false,
            cor_immune: false,
        };
        assert!(close(a.armor(10, 0), 271.0, 1e-12));
        assert!((armor_dr(a.armor(10, 0)) - 0.285132).abs() < 5e-7);
    }

    #[test]
    fn tv_08_21_corrosive_and_heat() {
        // P_kh of TV-08-07(a) with n_COR capped Poisson(0.8, cap 10), A0 1000: E[1 − DR] 0.5997781264, E[heat_strip]
        // 0.3504253373, E[c_corr] 0.1581342071.
        let p = [
            0.1353352832,
            0.0877948769,
            0.1447492810,
            0.2325441579,
            0.3995764009,
        ];
        let heat = HeatDist::from_marginals(0.0, &p);
        let cor = LiveCount::poisson(0.8, 10);
        let a = ArmModel {
            a0: 1000.0,
            strips: ArmorStrips::default(),
            immune: false,
            hydroid: false,
            cor_immune: false,
        };
        let e = arm_expect(&cor, &heat, |n, x, _| a.factor(n, x));
        assert!(close(e, 0.5997781264, 5e-10), "{e}");
        assert!(close(heat.e_strip(), 0.3504253373, 5e-10));
        assert!(close(
            cor.expect(|n| corr_strip(n as u8, false)),
            0.1581342071,
            5e-10
        ));
    }
}
