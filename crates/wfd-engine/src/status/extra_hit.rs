//! Extra hits (00 E-14; 04 §6, E-4.13-E-4.14): Xata's Whisper, Toxic Lash and the other `extra_hit` mechanics, one per
//! pellet of a parent direct or radial instance, never from DoT ticks, none after a kill; and the detonation extra hit
//! of 04 E-4.13a. Owner: T14.

use wfd_model::{DamageType, DamageVec};

use crate::StageCtx;
use crate::resolve::{ExtraHitResolved, ResolvedAttack, XhProc};

/// The weapon side of the parent hit an extra hit reads (E-14).
///
/// Two forms carry it (contract review ENG-R4, pass 3): [`crate::instance::InstanceOutcome::w`] holds it at crit
/// factor 1 (c = 1: `w` and `total` without c_k), while [`extra_hit`] expects the crit-scaled form below (W_t(k) =
/// c_k·W_t at c = 1). A caller in MC multiplies by the rolled c_k first; the EV kernel passes the c = 1 form and
/// scales the result by the parent's conditional crit factors (`DerivedHit::crit_scaled`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitWeaponSide {
    /// W_t(k) per type (after quantization, crit and Part) in the crit-scaled form; at c = 1 in `InstanceOutcome`.
    pub w: DamageVec,
    /// H_w = Σ_t W_t(k).
    pub total: f64,
    /// F of the parent (the extra hit applies 1 + F again).
    pub faction: f64,
    /// Part of the parent hit (Xata applies it again).
    pub part: f64,
}

impl HitWeaponSide {
    /// The same weapon side with every damage term multiplied by `c` (the crit-scaled form of a rolled tier, c = c_k).
    pub fn scaled(&self, c: f64) -> Self {
        let mut w = self.w;
        for x in w.iter_mut() {
            *x *= c;
        }
        HitWeaponSide {
            w,
            total: self.total * c,
            ..*self
        }
    }
}

/// One extra hit (E-14).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtraHitOut {
    /// XH = H_w·p_xh·(1 + F)·(Xata ? Part : 1), weapon side.
    pub damage: f64,
    /// Its single damage type e_xh.
    pub ty: DamageType,
    /// How it procs: rolls the weapon's SC (Xata: VOI), one forced proc (Toxic Lash: TOX, no "+1"), or none.
    /// Replaces `forced: Option<StatusType>` (contract review ENG-23).
    pub status: XhProc,
}

impl ExtraHitOut {
    /// The damage as a per-type vector (the single type e_xh).
    pub fn per_type(&self) -> DamageVec {
        let mut w = [0.0; wfd_model::N_DT];
        w[self.ty.index()] = self.damage;
        w
    }
}

/// E-14 / 04 E-4.13: the extra hit of kind `xh` on the parent hit `parent` (crit-scaled form):
/// `XH = H_w·p_xh·(1 + F)·(Part if the kind multiplies by Part, else 1)`, one instance of type e_xh (Void for Xata's
/// Whisper, Toxin for Toxic Lash); its enemy side is E-12 with that single type. `xh.p` already holds the melee factor
/// (Toxic Lash ×2 on melee weapons). A kind without a type (an absent slot) deals 0 of IMP. T14.
pub fn extra_hit(ctx: &StageCtx, parent: &HitWeaponSide, xh: &ExtraHitResolved) -> ExtraHitOut {
    ctx.trace.touch_row("D-071");
    let part = if xh.part { parent.part } else { 1.0 };
    ExtraHitOut {
        damage: parent.total * xh.p * (1.0 + parent.faction) * part,
        ty: xh.ty.unwrap_or(DamageType::IMP),
        status: xh.status,
    }
}

/// E_all of 04 E-4.13a: Σ of the attack's elemental bonuses, combined into a secondary element or not (combination
/// keeps the sum, so it is Σ_t E_t of the composition).
///
/// Provisional, against the spec: 04 E-4.13a sums the elemental **mod** bonuses only (Decision: non-mod elemental
/// additions excluded, UNVERIFIED). The resolved attack holds one elemental sum per type (`ComposeInputs.elem`) with
/// the arcane, buff and custom-stat bonuses in it, so this total includes them and overstates Xata's detonation extra
/// hit when such sources are present. Request R-T14-7 (CONTRACTS.md "T14"): T13/T06 carry a mod-only elemental sum
/// in the resolved attack; this function then reads it.
pub fn elemental_bonus_total(ra: &ResolvedAttack) -> f64 {
    ra.compose.elem.iter().sum()
}

/// 04 E-4.13a: Xata's Whisper on a Blast detonation host hit, `XH_det = H_det·p_xh·(1 + F)·(1 + E_all)` (faction a
/// third time; the elemental bonus applies although Blast does not scale with it; `W:Xata's_Whisper` line 48; D-071).
/// MC only; EV omits it (04 §6.2).
pub fn detonation_extra_hit(
    h_det: f64,
    xh: &ExtraHitResolved,
    faction: f64,
    e_all: f64,
) -> ExtraHitOut {
    ExtraHitOut {
        damage: h_det * xh.p * (1.0 + faction) * (1.0 + e_all),
        ty: xh.ty.unwrap_or(DamageType::VOI),
        status: xh.status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::mini_rules;
    use wfd_model::{CompatFlags, N_DT, StatusType};

    fn parent(total: f64, faction: f64, part: f64) -> HitWeaponSide {
        let mut w = [0.0; N_DT];
        w[DamageType::IMP.index()] = total;
        HitWeaponSide {
            w,
            total,
            faction,
            part,
        }
    }

    fn xata(p: f64) -> ExtraHitResolved {
        ExtraHitResolved {
            p,
            ty: Some(DamageType::VOI),
            part: true,
            status: XhProc::Roll,
            dur_add: 0.0,
            on_pellet: true,
            on_detonation: true,
        }
    }

    fn lash(p: f64) -> ExtraHitResolved {
        ExtraHitResolved {
            p,
            ty: Some(DamageType::TOX),
            part: false,
            status: XhProc::Forced(StatusType::TOX),
            dur_add: 0.0,
            on_pellet: true,
            on_detonation: false,
        }
    }

    #[test]
    fn tv_00_01_step7_and_tv_04_11_extra_hits() {
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        // 00 §3.8 step 7: XH = 404.332031 × c_k × 0.26 × 1.55: 162.945809 (k = 0), 717.136683 (k = 1).
        let p = parent(404.332_031_25, 0.55, 1.0);
        assert!((extra_hit(&ctx, &p, &xata(0.26)).damage - 162.945809).abs() < 5e-7);
        let c1 = 1.0 + (4.401_074_743_270_875 - 1.0);
        let k1 = extra_hit(&ctx, &p.scaled(c1), &xata(0.26));
        assert!((k1.damage - 717.136683).abs() < 5e-7);
        assert_eq!(k1.ty, DamageType::VOI);
        // TV-04-11: Toxic Lash 0.30 on 100 base with Infected Clip (H_w 190, F 0): XH 57.0; on melee (p 0.60,
        // H_w 1000, F 0.3): 780.0; Xata 0.26, k = 1, CDM 2.0, F 0.3: body H_w 689 → 232.882; head (Part 2) H_w 1378
        // → 931.528.
        assert!((extra_hit(&ctx, &parent(190.0, 0.0, 1.0), &lash(0.3)).damage - 57.0).abs() < 1e-9);
        assert!(
            (extra_hit(&ctx, &parent(1000.0, 0.3, 1.0), &lash(0.6)).damage - 780.0).abs() < 1e-9
        );
        assert!(
            (extra_hit(&ctx, &parent(689.0, 0.3, 1.0), &xata(0.26)).damage - 232.882).abs() < 1e-9
        );
        assert!(
            (extra_hit(&ctx, &parent(1378.0, 0.3, 2.0), &xata(0.26)).damage - 931.528).abs() < 1e-9
        );
        // TV-04-40: one extra hit per merged beam tick: two beams of 100 (H_w 200), Toxic Lash 0.30: 60.0 (one
        // forced Toxin proc).
        let beam = extra_hit(&ctx, &parent(200.0, 0.0, 1.0), &lash(0.3));
        assert!((beam.damage - 60.0).abs() < 1e-9);
        assert_eq!(beam.status, XhProc::Forced(StatusType::TOX));
    }

    #[test]
    fn tv_04_19_xata_on_a_blast_detonation() {
        // TV-04-19: 100 base, Thermite 0.6, Rime 0.6, Stormbringer 0.9, F 0.55, p 0.26: hit 100 × 3.1 × 1.55 = 480.5;
        // Xata on it 193.6415; H_det 0.3 × 100 × 1.55² = 72.075; Xata on the detonation 0.26 × 72.075 × 1.55 × 3.1 =
        // 90.043298.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let hit: f64 = 100.0 * 3.1 * 1.55;
        assert!((hit - 480.5).abs() < 1e-9);
        let on_hit = extra_hit(&ctx, &parent(hit, 0.55, 1.0), &xata(0.26));
        assert!((on_hit.damage - 193.6415).abs() < 5e-7);
        let snap = crate::status::dot::ProcSnapshot {
            seed: 100.0 * 1.55,
            elem_dot: 0.0,
            f_tick: 0.55,
            a_sd: 0.0,
            a_sd_type: 0.0,
            v_sd: 1.0,
            m_og: 1.0,
            t_proc: 0.0,
            ticks: 0,
            mbd: 0.0,
            plus_one: false,
        };
        let h_det =
            crate::status::blast::host_hit(&ctx, crate::status::blast::stack_value(&snap), 1.0);
        assert!((h_det - 72.075).abs() < 1e-9);
        let det = detonation_extra_hit(h_det, &xata(0.26), 0.55, 0.6 + 0.6 + 0.9);
        assert!((det.damage - 90.043298).abs() < 5e-7);
    }
}
