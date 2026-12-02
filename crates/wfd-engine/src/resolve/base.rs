//! ST-1 base vector (00 E-1; 01 §4.2-§4.7: progenitor V_t, Incarnon flat split D-005, Strength m_str; melee strike
//! S_j and heavy H_j of 07 E-7.20, E-7.20b). Owner: T13.

use wfd_model::{Attack, DamageType, DamageVec, N_DT, StatKey};

use crate::StageCtx;
use crate::assemble::AssembledWeapon;
use crate::resolve::composition::{ConvResolved, ConvTo};
use crate::stats::StatVecF;

/// The base vector of one attack (E-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaseVector {
    /// B'_t = B0_t·m_str + V_t + X_t.
    pub b: DamageVec,
    /// B' = Σ_t B'_t.
    pub total: f64,
    /// B_ref = Σ_t (B0_t·m_str + V_t).
    pub b_ref: f64,
    /// X_t, the Incarnon flat part (not multiplied by H_j).
    pub x: DamageVec,
}

/// E-1: B'_t, B', B_ref of `atk` on the assembled weapon with the stat vector `sv`; m_str is the attack's own
/// ([`AssembledWeapon::m_str_of`], 01 E-1.1; contract review N-3). T13.
pub fn base_vector(ctx: &StageCtx, atk: &Attack, w: &AssembledWeapon, sv: &StatVecF) -> BaseVector {
    base_vector_converted(ctx, atk, w, sv, &[])
}

/// E-1 with the base conversions of 01 E-1.13 (Chromatic Blade and the generic `convert_base` hook: every
/// `convert_damage` of the attack with a fixed target type, `ConvTo::Type`; a `TargetWeakness` conversion acts after
/// the physical step and is ignored here), in the order of 01 §4.1 steps 1-6:
///
/// - E-1.0, E-1.1: `Bw_t = B0_t·m_str` (m_str of the attack, [`AssembledWeapon::m_str_of`]);
/// - E-1.13: `Bw_b += k·Σ_{a∈from} Bw_a`, `Bw_a −= k·Bw_a` (adds, never overwrites; D-009);
/// - E-1.2: `V_t = v·Σ_u B0_u` for t = e_v (the listed total, per attack, per pellet);
/// - E-1.3: `B_ref = Σ_t (Bw_t + V_t)`, `X_t = X·(Bw_t + V_t)/B_ref` (D-005; X = the `incarnon_flat` row, 0 when
///   B_ref = 0);
/// - E-1.4: `B'_t = Bw_t + V_t + X_t`, `B' = B_ref + X`.
pub fn base_vector_converted(
    ctx: &StageCtx,
    atk: &Attack,
    w: &AssembledWeapon,
    sv: &StatVecF,
    conv: &[ConvResolved],
) -> BaseVector {
    let _ = ctx;
    let m_str = w.m_str_of(atk);
    let mut bw: DamageVec = atk.base.map(|b| b * m_str);
    for c in conv {
        let ConvTo::Type(to) = c.to else { continue };
        let mut moved = 0.0;
        // E-1.13: a base conversion moves the physical types only (`from = all` is IPS).
        for t in DamageType::IPS.iter() {
            if c.from.has(*t) && *t != to {
                let m = c.fraction * bw[t.index()];
                bw[t.index()] -= m;
                moved += m;
            }
        }
        bw[to.index()] += moved;
    }
    let listed: f64 = atk.base.iter().sum();
    let mut bv = bw;
    if let Some(p) = w.progenitor {
        bv[p.element.index()] += p.v * listed;
    }
    let b_ref: f64 = bv.iter().sum();
    let x_total = sv.get(StatKey::IncarnonFlat);
    let mut x = [0.0; N_DT];
    if b_ref != 0.0 && x_total != 0.0 {
        for (xi, b) in x.iter_mut().zip(bv.iter()) {
            *xi = x_total * b / b_ref;
        }
    }
    let mut b = bv;
    for (bi, xi) in b.iter_mut().zip(x.iter()) {
        *bi += xi;
    }
    BaseVector {
        b,
        total: b_ref + if b_ref != 0.0 { x_total } else { 0.0 },
        b_ref,
        x,
    }
}
