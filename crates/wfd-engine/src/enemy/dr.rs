//! Special damage reduction (05 §15): attenuation (CD-09, 05 E-5.21), flat and DPS-dependent DR, adaptation, the T-28
//! switch; the enemy-panel notes. Owner: T07.
//!
//! T-28 (`Toggles.unique_dr`, 05 §15.5) is applied once, by [`crate::enemy::scale_enemy`]: with it off the scaled
//! enemy carries no attenuation, no `special_dr` entry (so no M_dps and no adaptation), innate factors of 1 and zero
//! class, status and part DR. The functions here therefore need no T-28 test of their own.

use wfd_model::{Adaptation, AdaptationKind, DamageType, DamageVec, Rules};

use crate::enemy::layers::AdaptationState;
use crate::enemy::scaling::ScaledEnemy;

/// Notes and result flags of the enemy side (05 §15.1 `attenuation_unknown`, §4.3 `no_head_part` and
/// `no_weak_point`, E-5.26 `shield_phase_skipped`, §13.1 `ability_dispel_5s`, §7.4 "squad scaling not modelled",
/// OQ-526 adversary records), set by [`crate::enemy::scale_enemy`] and reported by the outputs (T17: the enemy panel
/// `special_dr.note` and `CalcReport.warnings`, server-api.md §5.5). A bit set; addition (T07).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EnemyNotes(pub u16);

impl EnemyNotes {
    /// No note.
    pub const NONE: EnemyNotes = EnemyNotes(0);
    /// Attenuation with a known parameter is applied (05 §15.1; `enemy.special_dr.attenuation`).
    pub const ATTENUATION: EnemyNotes = EnemyNotes(1 << 0);
    /// The enemy has attenuation with an unknown parameter: not modelled, the result is flagged (05 §15.1, OQ-510).
    pub const ATTENUATION_UNKNOWN: EnemyNotes = EnemyNotes(1 << 1);
    /// A flat DR (innate, status, class or part DR) or the DPS-scaled DR of 05 §15.3 is applied
    /// (`enemy.special_dr.flat`).
    pub const FLAT_DR: EnemyNotes = EnemyNotes(1 << 2);
    /// Damage adaptation (05 §15.4) is active in the layered pass (`enemy.special_dr.adaptation`).
    pub const ADAPTATION: EnemyNotes = EnemyNotes(1 << 3);
    /// T-03 `head` found no head part: the body part is used (05 §4.3).
    pub const NO_HEAD_PART: EnemyNotes = EnemyNotes(1 << 4);
    /// T-03 `weak_point` found no non-head weak point: the body part is used (05 §4.3).
    pub const NO_WEAK_POINT: EnemyNotes = EnemyNotes(1 << 5);
    /// T-03 `part(<name>)` names no part of the enemy: an input error ([`crate::enemy::try_scale_enemy`] rejects
    /// it); [`crate::enemy::scale_enemy`] uses the body part (05 §4.3).
    pub const PART_UNKNOWN: EnemyNotes = EnemyNotes(1 << 6);
    /// The layered pass starts with SH = 0: the shield of a `shield_weapon_immune` enemy is removed externally
    /// (05 E-5.26 `shield_removed_externally`, the result flag `shield_phase_skipped`, TV-05-40).
    pub const SHIELD_PHASE_SKIPPED: EnemyNotes = EnemyNotes(1 << 7);
    /// The shield is immune to weapons (05 E-5.26): the `shield` view shows "immune" (or only `pt_shield_type`).
    pub const SHIELD_IMMUNE: EnemyNotes = EnemyNotes(1 << 8);
    /// `ability_debuff_immune = dispelled`: a pulse every 5 s dispels abilities (05 §13.1 `ability_dispel_5s`).
    pub const ABILITY_DISPEL: EnemyNotes = EnemyNotes(1 << 9);
    /// The enemy scales with squad size by an unknown amount (Acolytes, 05 §7.4, OQ-518).
    pub const SQUAD_SCALING_UNMODELLED: EnemyNotes = EnemyNotes(1 << 10);
    /// An adversary record (Kuva Lich, Sister of Parvos, Technocyte Coda): health per rank is a data gap (OQ-526).
    pub const ADVERSARY: EnemyNotes = EnemyNotes(1 << 11);

    /// `true` when every bit of `other` is set.
    pub fn contains(self, other: EnemyNotes) -> bool {
        self.0 & other.0 == other.0
    }
    /// Sets the bits of `other`.
    pub fn insert(&mut self, other: EnemyNotes) {
        self.0 |= other.0;
    }
    /// `true` without a note.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl std::ops::BitOr for EnemyNotes {
    type Output = EnemyNotes;
    fn bitor(self, rhs: EnemyNotes) -> EnemyNotes {
        EnemyNotes(self.0 | rhs.0)
    }
}

/// 05 E-5.21: `Att(X) = X·C_att/(X·MS_att + C_att)`, `Att(0) = 0`. `x` is X_att (the layer's summed enemy-side damage
/// of the instance), `c_att` = p_att·HP_max, `ms_att` the multishot term (MS_att of [`super::InstanceClass`]).
pub fn attenuate(x: f64, c_att: f64, ms_att: f64) -> f64 {
    if x <= 0.0 {
        0.0
    } else {
        x * c_att / (x * ms_att + c_att)
    }
}

/// M_dps(X_dps) of 05 E-5.22 for the enemy (Orphix): `SpecialDrDef::dps_multiplier` of its `special_dr` entry, 1 for
/// an enemy without one or with T-28 off. Every instance of the attack on the enemy is multiplied by it (crit on top);
/// it enters [`super::instance_on_layer`] through `TargetStateView.m_dps`.
pub fn dps_multiplier(rules: &Rules, en: &ScaledEnemy, x_dps: f64) -> f64 {
    en.special_dr
        .and_then(|i| rules.special_dr.get(usize::from(i)))
        .and_then(|d| d.dps_multiplier(x_dps))
        .unwrap_or(1.0)
}

/// X_dps of 05 E-5.22: `(Σ_t w_t·φ_t)·rate·ms_dps`, with `w0` the non-crit quantized weapon-side vector of one pellet
/// or of one merged beam tick, `beams` the merged beam count b of that tick (1 for a non-beam attack: W of a merged
/// tick already holds b, CD-10, so it is divided out), `phi` the faction modifiers, `rate` the modded fire rate (06)
/// or the melee hits per second of the 07 schedule, `ms_dps` the modded multishot (E-10; 1 for melee).
pub fn dps_input(w0: &DamageVec, phi: &DamageVec, beams: f64, rate: f64, ms_dps: f64) -> f64 {
    let s: f64 = w0.iter().zip(phi).map(|(w, f)| w * f).sum();
    s / beams * rate * ms_dps
}

/// The adaptation of the enemy (05 §15.4): its `special_dr` entry's `adaptation`, `None` without one or with T-28
/// off.
pub fn adaptation_of<'r>(rules: &'r Rules, en: &ScaledEnemy) -> Option<&'r Adaptation> {
    en.special_dr
        .and_then(|i| rules.special_dr.get(usize::from(i)))
        .and_then(|d| d.adaptation.as_ref())
}

/// The parameter `key` of an adaptation (05 §15.4 data: gates `g1` … `g4`, `extra_res`, the hit caps), 0 when absent.
fn param(ad: &Adaptation, key: &str) -> f64 {
    ad.params.get(key).copied().unwrap_or(0.0)
}

/// The gates of 05 E-5.23 (fractions of HP_max lost: 0.25, 0.45, 0.65, 0.80 in the data).
fn gates(ad: &Adaptation) -> [f64; 4] {
    [
        param(ad, "g1"),
        param(ad, "g2"),
        param(ad, "g3"),
        param(ad, "g4"),
    ]
}

/// `adapt_res[t]` of 05 E-5.23 for the adaptation state: on adapted type `a[j]`, Sentient `1 − (1 − ρ_j)·(1 − 0.40)`,
/// Shadow Stalker `ρ_j` (the data's `extra_res` is the permanent part, 0.40 for Sentients, absent for the Shadow
/// Stalker); after a reset ([`adaptation_reset`]) only the permanent part stays. Every other type 0. It enters φ'
/// (E-5.1) on SH and HP through `TargetStateView.adapt_res` (layered pass only; 0 in the views, 05 §15.4).
pub fn adapt_res(ad: &Adaptation, st: &AdaptationState) -> DamageVec {
    let mut out = [0.0; wfd_model::N_DT];
    let extra = param(ad, "extra_res");
    for j in 0..usize::from(st.n).min(4) {
        let Some(t) = st.adapted[j] else { continue };
        let rho = if st.removed & (1 << j) != 0 {
            0.0
        } else {
            ad.res.get(j).copied().unwrap_or(0.0)
        };
        out[t.index()] = 1.0 - (1.0 - rho) * (1.0 - extra);
    }
    out
}

/// The reset of 05 E-5.23: a VOI status proc on the target (a weapon's own Void procs, a Xata's Whisper Void proc,
/// T-15, or a source the user marks) removes the ρ parts of every adapted type; the Sentient 40 % parts stay, the
/// adapted list stays (a type adapts once, "among types not yet in a"), and later gates can adapt again.
pub fn adaptation_reset(st: &mut AdaptationState) {
    for j in 0..usize::from(st.n).min(4) {
        st.removed |= 1 << j;
    }
}

/// The per-instance cap of 05 E-5.23 (Sentients): the health one instance may remove, as a fraction of HP_max, for
/// the health fraction `hp_frac` = HP/HP_max before the instance: 0.25 while HP ≥ 0.75·HP_max, 0.20 while
/// 0.35 ≤ HP/HP_max < 0.75, 0.15 while 0.20 ≤ HP/HP_max < 0.35, none below 0.20 (band edges from the data,
/// UNVERIFIED, OQ-511). `None`: no cap (Shadow Stalker, or no band data).
pub fn adaptation_hit_cap(ad: &Adaptation, hp_frac: f64) -> Option<f64> {
    if ad.kind != AdaptationKind::Sentient {
        return None;
    }
    let bands = [
        ("band1_floor", "hit_cap_band1"),
        ("band2_floor", "hit_cap_band2"),
        ("band3_floor", "hit_cap_band3"),
    ];
    for (floor, cap) in bands {
        let (Some(f), Some(c)) = (ad.params.get(floor), ad.params.get(cap)) else {
            return None;
        };
        if hp_frac >= *f {
            return Some(*c);
        }
    }
    None
}

/// 05 E-5.23 after one routed instance: for each gate newly crossed (HP lost ≥ g·HP_max), append to the adapted
/// list the type with the largest `dmg_by_type` among the types not yet adapted and not TRU, FIN or CIN (ties: the
/// lowest `DamageType` index, a Decision of 05; a type with no damage is still eligible when every eligible type
/// has none, Decision T07); the instance that crosses a gate took its full damage. `hp_lost_frac` = 1 − HP/HP_max
/// after the instance.
pub fn adaptation_after_instance(ad: &Adaptation, st: &mut AdaptationState, hp_lost_frac: f64) {
    for (j, g) in gates(ad).into_iter().enumerate() {
        if g <= 0.0 || st.gates_crossed & (1 << j) != 0 || hp_lost_frac < g {
            continue;
        }
        st.gates_crossed |= 1 << j;
        if usize::from(st.n) >= st.adapted.len() {
            continue;
        }
        let taken = |t: DamageType| st.adapted[..usize::from(st.n)].contains(&Some(t));
        let mut best: Option<(DamageType, f64)> = None;
        for &t in DamageType::ALL {
            if matches!(t, DamageType::TRU | DamageType::FIN | DamageType::CIN) || taken(t) {
                continue;
            }
            let d = st.dmg_by_type[t.index()];
            if best.is_none_or(|(_, b)| d > b) {
                best = Some((t, d));
            }
        }
        if let Some((t, _)) = best {
            st.adapted[usize::from(st.n)] = Some(t);
            st.n += 1;
        }
    }
}

// Exact comparisons are the contract of these vectors (binary32 bit for bit, 05 §24; exact data values).
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1.0)
    }

    fn sentient() -> Adaptation {
        let p: BTreeMap<Box<str>, f64> = [
            ("g1", 0.25),
            ("g2", 0.45),
            ("g3", 0.65),
            ("g4", 0.80),
            ("extra_res", 0.40),
            ("hit_cap_band1", 0.25),
            ("band1_floor", 0.75),
            ("hit_cap_band2", 0.20),
            ("band2_floor", 0.35),
            ("hit_cap_band3", 0.15),
            ("band3_floor", 0.20),
        ]
        .into_iter()
        .map(|(k, v)| (Box::<str>::from(k), v))
        .collect();
        Adaptation {
            kind: AdaptationKind::Sentient,
            res: vec![0.90, 0.80, 0.75, 0.70],
            params: p,
        }
    }

    fn stalker() -> Adaptation {
        let p: BTreeMap<Box<str>, f64> = [("g1", 0.25), ("g2", 0.45), ("g3", 0.65), ("g4", 0.80)]
            .into_iter()
            .map(|(k, v)| (Box::<str>::from(k), v))
            .collect();
        Adaptation {
            kind: AdaptationKind::ShadowStalker,
            res: vec![0.95; 4],
            params: p,
        }
    }

    /// TV-05-15: the Hemocyte example of `W:Hemocyte` (a) and the E-5.3 health (b).
    #[test]
    fn enemy_tv_05_15_attenuation_hemocyte() {
        let att = attenuate(12000.0, 0.05 * 2_472_207.0, 2.0);
        assert!(close(att, 10048.917301530684));
        let att = attenuate(12000.0, 0.05 * 2_472_176.75, 2.0);
        assert!(close(att, 10048.897309417533));
        assert_eq!(attenuate(0.0, 100.0, 2.0), 0.0);
    }

    /// TV-05-16 and TV-05-36: M_dps from the Orphix points and the X_dps input for beams and melee.
    #[test]
    fn enemy_tv_05_16_and_36_dps_scaled_dr() {
        let def = wfd_model::SpecialDrDef {
            id: "orphix".into(),
            attenuation: None,
            dps_dr: Some(vec![
                [0.0, 0.0],
                [1000.0, 0.0],
                [2500.0, 0.18],
                [5000.0, 0.34],
                [10000.0, 0.57],
                [20000.0, 0.775],
            ]),
            adaptation: None,
            sources: Vec::new(),
        };
        let m = |x: f64| def.dps_multiplier(x).unwrap();
        for (x, want) in [
            (800.0, 1.0),
            (1000.0, 1.0),
            (2500.0, 0.82),
            (4000.0, 0.7),
            (5000.0, 0.66),
            (10000.0, 0.43),
            (12000.0, 0.3616666666666667),
            (100000.0, 0.061),
        ] {
            assert!((m(x) - want).abs() < 1e-12, "M_dps({x}) = {}", m(x));
        }
        // A non-crit instance of 500 from an attack with X_dps = 4000 deals 350; a yellow crit (CDM 2) 700.
        assert!((500.0 * m(4000.0) - 350.0).abs() < 1e-9);
        assert!((2.0 * 500.0 * m(4000.0) - 700.0).abs() < 1e-9);
        // TV-05-36: merged beam tick of b = 2 beams (W = 200 after φ), FR 12, ms 2 → 2400, M 0.825.
        let mut w = [0.0; wfd_model::N_DT];
        w[0] = 200.0;
        let phi = [1.0; wfd_model::N_DT];
        let x = dps_input(&w, &phi, 2.0, 12.0, 2.0);
        assert!(close(x, 2400.0));
        assert!((m(x) - 0.825).abs() < 1e-12);
        // Melee: 500 per hit, 2 hits/s → 1000, M 1.
        w[0] = 500.0;
        let x = dps_input(&w, &phi, 1.0, 2.0, 1.0);
        assert!(close(x, 1000.0));
        assert_eq!(m(x), 1.0);
    }

    /// TV-05-17: adaptation multipliers (Sentient Cold, reset, second adaptation; Shadow Stalker).
    #[test]
    fn enemy_tv_05_17_adaptation_multipliers() {
        let ad = sentient();
        let mut st = AdaptationState::default();
        st.dmg_by_type[DamageType::COL.index()] = 5000.0;
        adaptation_after_instance(&ad, &mut st, 0.29);
        assert_eq!(st.adapted[0], Some(DamageType::COL));
        let res = adapt_res(&ad, &st);
        assert!(close(1.5 * (1.0 - res[DamageType::COL.index()]), 0.09));
        adaptation_reset(&mut st);
        let res = adapt_res(&ad, &st);
        assert!(close(1.5 * (1.0 - res[DamageType::COL.index()]), 0.9));
        // Second adaptation to Radiation (gate 0.45): ρ_2 = 0.8 → 1.5·0.2·0.6 = 0.18.
        st.dmg_by_type[DamageType::RAD.index()] = 9000.0;
        adaptation_after_instance(&ad, &mut st, 0.46);
        assert_eq!(st.adapted[1], Some(DamageType::RAD));
        let res = adapt_res(&ad, &st);
        assert!(close(1.5 * (1.0 - res[DamageType::RAD.index()]), 0.18));
        // Shadow Stalker (neutral) after adapting to Slash: 1·(1 − 0.95) = 0.05.
        let ad = stalker();
        let mut st = AdaptationState::default();
        st.dmg_by_type[DamageType::SLA.index()] = 1.0;
        adaptation_after_instance(&ad, &mut st, 0.25);
        let res = adapt_res(&ad, &st);
        assert!(close(1.0 - res[DamageType::SLA.index()], 0.05));
        assert_eq!(adaptation_hit_cap(&ad, 1.0), None);
    }

    /// TV-05-31: the per-instance caps at the band edges; ties take the lowest type index; TRU/FIN/CIN never adapt.
    #[test]
    fn enemy_tv_05_31_adaptation_caps_and_ties() {
        let ad = sentient();
        for (frac, cap) in [
            (1.0, Some(0.25)),
            (0.76, Some(0.25)),
            (0.75, Some(0.25)),
            (0.7499, Some(0.20)),
            (0.35, Some(0.20)),
            (0.3499, Some(0.15)),
            (0.20, Some(0.15)),
            (0.1999, None),
        ] {
            assert_eq!(adaptation_hit_cap(&ad, frac), cap, "HP/HP_max {frac}");
        }
        let mut st = AdaptationState::default();
        st.dmg_by_type[DamageType::TRU.index()] = 1e9;
        st.dmg_by_type[DamageType::HEA.index()] = 10.0;
        st.dmg_by_type[DamageType::COL.index()] = 10.0;
        adaptation_after_instance(&ad, &mut st, 0.5);
        // Two gates crossed by one instance: HEA (tie with COL, lower index), then COL.
        assert_eq!(st.n, 2);
        assert_eq!(st.adapted[0], Some(DamageType::HEA));
        assert_eq!(st.adapted[1], Some(DamageType::COL));
        assert_eq!(st.gates_crossed, 0b11);
    }
}
