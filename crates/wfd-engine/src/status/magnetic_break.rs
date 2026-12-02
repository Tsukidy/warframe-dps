//! Magnetic break (03 §13, E-3.10): the forced Electricity proc created when a damage instance depletes the
//! overguard or the shield in a layered pass (D-054), with `T_brk = (0.03·n·P_max/6)·(1 + E^dot_ELE)·(1 + F)²·
//! (1 + A_sd + A_sd,ELE)²` per tick, N_ELE = floor(6(1 + SD_p) + ε) ticks at t_b + m, no crit, no "+1", no V_sd or
//! M_tick, its own tick group. Owner: T14.

use wfd_model::{AttackIdx, StatusType};

use crate::StageCtx;
use crate::resolve::ResolvedAttack;
use crate::spec_constants::{DOT_BASE_TICKS, MAG_BREAK_FRACTION};
use crate::status::rules::{k_dot, sd_eff, tick_count};

/// The terms of the source of a break proc: the attack that applied the newest live Magnetic stack in the state the
/// breaking instance saw (03 E-3.10; Decision, UNVERIFIED, OQ-308).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BreakSource {
    /// The source attack (the break proc's `StackEntry.source`, 08 §6.2).
    pub attack: AttackIdx,
    /// F of the source attack.
    pub faction: f64,
    /// E^dot_ELE of the source (combined Electricity mods included, 03 §9.3).
    pub elem_dot_ele: f64,
    /// A_sd of the source.
    pub a_sd: f64,
    /// A_sd,ELE of the source.
    pub a_sd_ele: f64,
    /// SD_p of ELE for the source (SD + SD_ELE).
    pub sd_p: f64,
}

impl BreakSource {
    /// The source terms of a resolved attack (E^dot_ELE from `status.dot_k[ELE] = K_ELE·(1 + E^dot_ELE)`).
    pub fn of(ctx: &StageCtx, ra: &ResolvedAttack) -> Self {
        let i = StatusType::ELE.index();
        let k = k_dot(ctx, StatusType::ELE);
        BreakSource {
            attack: ra.attack,
            faction: ra.faction,
            elem_dot_ele: if k > 0.0 {
                ra.status.dot_k[i] / k - 1.0
            } else {
                0.0
            },
            a_sd: ra.status.a_sd,
            a_sd_ele: ra.status.a_sd_type[i],
            sd_p: sd_eff(ra.status.sd, ra.status.sd_type[i]),
        }
    }
}

/// One break proc (03 E-3.10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagBreak {
    /// T_brk, the weapon-side value of each tick.
    pub tick: f64,
    /// N_ELE, the number of ticks (at t_b + m, m = 0 … N − 1; m = 0 in P4c or right after the breaking group).
    pub ticks: u32,
}

/// 03 E-3.10: the break proc of a layer with scaled maximum `p_max` broken while `n_mag` ≥ 1 Magnetic stacks were
/// live (in the state the breaking instance saw: its own Magnetic proc excluded, TV-03-24); `None` for n = 0.
pub fn break_proc(src: &BreakSource, n_mag: u8, p_max: f64) -> Option<MagBreak> {
    if n_mag == 0 || p_max <= 0.0 {
        return None;
    }
    let sd2 = (1.0 + src.a_sd + src.a_sd_ele) * (1.0 + src.a_sd + src.a_sd_ele);
    let f2 = (1.0 + src.faction) * (1.0 + src.faction);
    let tick = MAG_BREAK_FRACTION * f64::from(n_mag) * p_max / DOT_BASE_TICKS
        * (1.0 + src.elem_dot_ele)
        * f2
        * sd2;
    Some(MagBreak {
        tick,
        ticks: tick_count(src.sd_p),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tv_03_11_break_proc_values() {
        // TV-03-11: P_max 1000, n 10, A_sd 0.9, F 0, E 0, SD 0: 180.5 per tick, 6 ticks, 1083; SD 1.0: 12 ticks, 2166;
        // E 0.9, F 0.3: 579.5855 per tick, 3477.513.
        let src = BreakSource {
            a_sd: 0.9,
            ..BreakSource::default()
        };
        let b = break_proc(&src, 10, 1000.0).unwrap();
        assert!((b.tick - 180.5).abs() < 1e-9 && b.ticks == 6);
        assert!((b.tick * f64::from(b.ticks) - 1083.0).abs() < 1e-9);
        let b = break_proc(&BreakSource { sd_p: 1.0, ..src }, 10, 1000.0).unwrap();
        assert_eq!(b.ticks, 12);
        assert!((b.tick * f64::from(b.ticks) - 2166.0).abs() < 1e-9);
        let b = break_proc(
            &BreakSource {
                elem_dot_ele: 0.9,
                faction: 0.3,
                ..src
            },
            10,
            1000.0,
        )
        .unwrap();
        assert!((b.tick - 579.5855).abs() < 5e-5);
        assert!((b.tick * 6.0 - 3477.513).abs() < 5e-4);
        assert!(break_proc(&src, 0, 1000.0).is_none());
    }

    #[test]
    fn tv_03_24_and_03_34_break_counts_and_sources() {
        // TV-03-24: n_MAG 4 before the shot (the pellet's own Magnetic proc excluded), SH max 1000: 20.0 per tick,
        // 6 ticks, 120.0 (n = 5 would give 25.0).
        let plain = BreakSource::default();
        let b = break_proc(&plain, 4, 1000.0).unwrap();
        assert!((b.tick - 20.0).abs() < 1e-12);
        assert!((b.tick * f64::from(b.ticks) - 120.0).abs() < 1e-9);
        assert!((break_proc(&plain, 5, 1000.0).unwrap().tick - 25.0).abs() < 1e-12);
        // TV-03-34: n 2, source B (newest: F 0.3, E 0.6, A_sd 0): 10 × 1.6 × 1.3² = 27.04, total 162.24; A as source
        // (A_sd 0.9) 36.1.
        let b_src = BreakSource {
            faction: 0.3,
            elem_dot_ele: 0.6,
            ..plain
        };
        let b = break_proc(&b_src, 2, 1000.0).unwrap();
        assert!((b.tick - 27.04).abs() < 1e-9);
        assert!((b.tick * 6.0 - 162.24).abs() < 1e-9);
        let a_src = BreakSource { a_sd: 0.9, ..plain };
        assert!((break_proc(&a_src, 2, 1000.0).unwrap().tick - 36.1).abs() < 1e-9);
    }
}
