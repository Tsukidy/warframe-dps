//! Armor (00 E-15 / 05 E-5.10): effective armor with ability strips, Corrosive Projection, T-07, flat and point
//! strips, Heat and Corrosive strips; the armor damage reduction DR(A). Owner: T07.

use crate::spec_constants::{
    ARMOR_CAP, ARMOR_DR_AT_CAP, ARMOR_DR_HIGH_OFFSET, CORR_STRIP_FIRST, CORR_STRIP_FIRST_HYDROID,
    CORR_STRIP_PER_STACK,
};

/// The strips of E-15 other than Heat and Corrosive (05 E-5.10, E-5.11). The field set is the frozen one of T02a; the
/// target's strip rules (`armor_strip_immune`, the Hydroid Corrosive variant) are read from the scaled enemy by
/// [`crate::enemy::ScaledEnemy::effective_armor`] (CONTRACTS.md "T07").
///
/// `Default` is "no strip": every %-strip and the point strips 0, `flat` = 1 (f_flat without a flat strip). (The T02a
/// skeleton derived `Default`, which gave `flat` = 0, an enemy whose armor is fully stripped; CONTRACTS.md "T07".)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmorStrips {
    /// Σ ability strips·Str (`strip_ability`; dropped against `ability_debuff_immune = all` at lowering, 05 §13.1).
    pub ability: f64,
    /// Σ CP·aura_strength (Corrosive Projection, 05 §9.3; `strip_aura`).
    pub aura: f64,
    /// T-07 external armor strip (0-0.99).
    pub toggle: f64,
    /// Σ companion % strips (`strip_companion`, Sharpened Claws; additive in Σ_add, not gated by 05 §13.1).
    /// Addition, contract review M-4.
    pub companion: f64,
    /// f_flat = max(0, B_A − s_flat)/B_A (flat base-armor strips, 05 E-5.11: s_flat accumulates
    /// `strip_flat_per_hit` per qualifying hit of 05 §9.4; 1 without; 1 on a `flat_only` strip-immune target).
    pub flat: f64,
    /// P_pts, point strips (`strip_points`, Polarize 400·Str; 05 E-5.10).
    pub points: f64,
}

impl Default for ArmorStrips {
    fn default() -> Self {
        ArmorStrips {
            ability: 0.0,
            aura: 0.0,
            toggle: 0.0,
            companion: 0.0,
            flat: 1.0,
            points: 0.0,
        }
    }
}

impl ArmorStrips {
    /// Σ_add of E-5.10: ability strips, Corrosive Projection, T-07 and companion strips (one additive group).
    pub fn sum_add(&self) -> f64 {
        self.ability + self.aura + self.toggle + self.companion
    }
}

/// `corr_strip(n)` of 03 E-3.3 (`min(1, 0.26 + 0.06·(n − 1))`, 0 for n = 0) or, with `hydroid`, the Hydroid variant
/// of 05 E-5.12 (`min(1, 0.50 + 0.06·(n − 1))`). The stack count is the caller's: an immune target has none.
pub fn corr_strip(n_cor: u8, hydroid: bool) -> f64 {
    if n_cor == 0 {
        return 0.0;
    }
    let first = if hydroid {
        CORR_STRIP_FIRST_HYDROID
    } else {
        CORR_STRIP_FIRST
    };
    (first + CORR_STRIP_PER_STACK * f64::from(n_cor - 1)).min(1.0)
}

/// f_flat of 05 E-5.11: `max(0, B_A − s_flat)/B_A` for the base armor B_A of E-5.4 (0 when B_A = 0, where A0 = 0
/// anyway). The proportional form on the clamped A0 is 05's Decision (OQ-506).
pub fn flat_factor(base_armor: f64, s_flat: f64) -> f64 {
    if base_armor > 0.0 {
        (base_armor - s_flat).max(0.0) / base_armor
    } else {
        0.0
    }
}

/// E-15 / 05 E-5.10: `A_eff = max(0, A0·f_flat·max(0, 1 − Σ_add) − P_pts)·(1 − c_heat)·(1 − c_corr(n_COR))` with
/// Σ_add = ability + aura + toggle + companion, `heat_strip` = c_heat and `c_corr` = [`corr_strip`]`(n_cor, false)` of
/// 03 E-3.3: the bare formula of an ordinary target. The target's rules (A_eff = A0 on an `armor_strip_immune = all`
/// target, 05 §9.6; the Hydroid variant E-5.12) are [`crate::enemy::ScaledEnemy::effective_armor`]'s; its gates on
/// the strips (T-07 and point strips against `ability_debuff_immune = all`, flat-only immunity, the squad's Corrosive
/// Projections) are [`crate::enemy::ScaledEnemy::target_strips`]'s. T07.
pub fn effective_armor(a0: f64, strips: &ArmorStrips, heat_strip: f64, n_cor: u8) -> f64 {
    effective_armor_with(a0, strips, heat_strip, corr_strip(n_cor, false))
}

/// E-5.10 with the Corrosive strip given as the fraction `c_corr` (03 E-3.3 `corr_strip`, or 05 E-5.12 for a target
/// damaged by Hydroid): `max(0, A0·f_flat·max(0, 1 − Σ_add) − P_pts)·(1 − c_heat)·(1 − c_corr)`. Addition (T07).
pub fn effective_armor_with(a0: f64, strips: &ArmorStrips, heat_strip: f64, c_corr: f64) -> f64 {
    let a_tot = (a0 * strips.flat * (1.0 - strips.sum_add()).max(0.0) - strips.points).max(0.0);
    a_tot * (1.0 - heat_strip) * (1.0 - c_corr)
}

/// The armor damage reduction DR(A) of E-12 (05 E-5.9): `0.9·sqrt(A/2700)` for 0 ≤ A ≤ 2700 and `A/(A + 300)` above
/// (the branches meet at 0.9); `arm_t = 1 − DR(A_eff)`. A ≤ 0 gives 0. T07.
pub fn armor_dr(a: f64) -> f64 {
    if a <= 0.0 {
        0.0
    } else if a <= ARMOR_CAP {
        ARMOR_DR_AT_CAP * (a / ARMOR_CAP).sqrt()
    } else {
        a / (a + ARMOR_DR_HIGH_OFFSET)
    }
}

// Exact comparisons are the contract of these vectors (binary32 bit for bit, 05 §24; exact data values).
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1.0)
    }

    /// 00 §3.8 step 1: A0 1355 → DR 0.637574 (1 − DR = 0.362426); TV-05-03.
    #[test]
    fn enemy_armor_dr_of_the_worked_example() {
        assert!(close(armor_dr(1355.0), 0.6375735251718033));
        assert!(close(1.0 - armor_dr(1355.0), 0.3624264748281967));
        // E-5.9 branches meet at the cap; the high branch only beyond it (EC-05-28).
        assert!(close(armor_dr(2700.0), 0.9));
        assert!(close(armor_dr(3000.0), 3000.0 / 3300.0));
        assert_eq!(armor_dr(0.0), 0.0);
    }

    /// TV-05-02: A0 2700 with 10 and 1 Corrosive stacks.
    #[test]
    fn enemy_tv_05_02_corrosive_strip_at_the_cap() {
        let s = ArmorStrips::default();
        let a10 = effective_armor(2700.0, &s, 0.0, 10);
        assert!(close(a10, 540.0));
        assert!(close(armor_dr(a10), 0.4024922359499621));
        assert!(close(1.0 - armor_dr(a10), 0.5975077640500379));
        let a1 = effective_armor(2700.0, &s, 0.0, 1);
        assert!(close(a1, 1998.0));
        assert!(close(1.0 - armor_dr(a1), 0.22579072596616356));
        assert!(close(1.0 - armor_dr(2700.0), 0.1));
    }

    /// TV-05-10: strip combinations on A0 = 2700 (A_eff, DR, m_arm). The `armor_strip_immune = all` rows (2700, 0.9,
    /// 0.1) are a target rule: `enemy::scaling::tests::enemy_target_armor_rules`.
    #[test]
    fn enemy_tv_05_10_strip_combinations() {
        let none = ArmorStrips::default();
        let cp_terrify = ArmorStrips {
            ability: 0.60,
            aura: 0.18,
            ..none
        };
        let cp4 = ArmorStrips {
            aura: 4.0 * 0.18,
            ..none
        };
        let flat = ArmorStrips {
            flat: flat_factor(500.0, 30.0 * 6.0),
            ..none
        };
        // (strips, Hydroid, c_heat, n_COR, A_eff, DR, m_arm)
        let rows: [(ArmorStrips, bool, f64, u8, f64, f64, f64); 7] = [
            (
                cp_terrify,
                false,
                0.0,
                0,
                594.0,
                0.4221374183841087,
                0.5778625816158913,
            ),
            (
                cp_terrify,
                false,
                0.0,
                10,
                118.8,
                0.18878559267062728,
                0.8112144073293728,
            ),
            (
                cp_terrify,
                false,
                0.5,
                10,
                59.4,
                0.13349157276772194,
                0.8665084272322781,
            ),
            (
                cp4,
                false,
                0.5,
                10,
                75.6,
                0.15059880477613363,
                0.8494011952238664,
            ),
            (
                none,
                true,
                0.0,
                1,
                1350.0,
                0.6363961030678928,
                0.36360389693210715,
            ),
            (none, true, 0.0, 10, 0.0, 0.0, 1.0),
            (flat, false, 0.0, 0, 1728.0, 0.72, 0.28),
        ];
        for (i, (s, hydroid, heat, n, a, dr, m)) in rows.iter().enumerate() {
            let got = effective_armor_with(2700.0, s, *heat, corr_strip(*n, *hydroid));
            assert!(close(got, *a), "row {i}: A_eff {got} != {a}");
            assert!(close(armor_dr(got), *dr), "row {i}: DR {}", armor_dr(got));
            assert!(close(1.0 - armor_dr(got), *m), "row {i}: m_arm");
            if !hydroid {
                assert_eq!(effective_armor(2700.0, s, *heat, *n), got, "row {i}");
            }
        }
        assert!(close(flat_factor(500.0, 180.0), 0.64));
    }

    /// TV-05-27 (a) and (c): point strips after the additive group; flat strips on an unclamped enemy.
    #[test]
    fn enemy_tv_05_27_point_and_flat_strips() {
        let polarize = ArmorStrips {
            points: 400.0,
            ..ArmorStrips::default()
        };
        let a = effective_armor(2700.0, &polarize, 0.0, 0);
        assert!(close(a, 2300.0));
        assert!(close(1.0 - armor_dr(a), 0.16933761370819245));
        let with_terrify = ArmorStrips {
            ability: 0.60,
            ..polarize
        };
        let a = effective_armor(2700.0, &with_terrify, 0.0, 0);
        assert!(close(a, 680.0));
        assert!(close(1.0 - armor_dr(a), 0.5483364083745514));
        // (c) Lancer base armor 100, q = 99, A0 = 1355; 5 rank-5 Shattering Impact hits (s_flat = 30).
        let flat = ArmorStrips {
            flat: flat_factor(100.0, 30.0),
            ..ArmorStrips::default()
        };
        let a = effective_armor(1355.0, &flat, 0.0, 0);
        assert!(close(a, 948.4999999999999));
        assert!(close(1.0 - armor_dr(a), 0.46656771751233506));
    }

    /// TV-05-33: the Heat strip decay tail after the episode (03 E-3.8): A_eff follows heat_strip(k_h) without live
    /// Heat stacks.
    #[test]
    fn enemy_tv_05_33_heat_strip_tail() {
        let s = ArmorStrips::default();
        let expected = [
            (4.0, 1350.0, 0.36360389693210715),
            (3.0, 1605.4296052536733, 0.3060051285664267),
            (2.0, 1909.1883092036785, 0.24319322627165685),
            (1.0, 2270.420321185029, 0.1746963611157959),
            (0.0, 2700.0, 0.1),
        ];
        for (k_h, a, m) in expected {
            let heat = 1.0 - 0.5_f64.powf(k_h / 4.0);
            let got = effective_armor(2700.0, &s, heat, 0);
            assert!(close(got, a), "k_h {k_h}: {got}");
            assert!(close(1.0 - armor_dr(got), m), "k_h {k_h}");
        }
    }

    /// 03 E-3.3 and 05 E-5.12: corr_strip values (Hydroid c₁ = 0.50: n = 1 0.50, 9 0.98, 10 1.0).
    #[test]
    fn enemy_corrosive_strip_functions() {
        assert_eq!(corr_strip(0, false), 0.0);
        assert!(close(corr_strip(1, false), 0.26));
        assert!(close(corr_strip(10, false), 0.80));
        assert!(close(corr_strip(14, false), 1.0));
        assert!(close(corr_strip(1, true), 0.50));
        assert!(close(corr_strip(9, true), 0.98));
        assert!(close(corr_strip(10, true), 1.0));
    }
}
