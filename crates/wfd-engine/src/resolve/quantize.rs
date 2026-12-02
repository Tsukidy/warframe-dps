//! ST-3 quantization (00 E-3, CD-02; D-001 compat): `q_t = sign(r_t)·floor(|r_t|·32 + 0.5)/32` per final type, in f64
//! (exact in binary). Owner: T13.

use wfd_model::{CompatFlags, DamageVec};

use crate::StageCtx;
use crate::spec_constants::{COMPAT_D001_QUANT_GRID, QUANT_GRID};

/// E-3 / 01 E-1.10: the quantized ratios q_t, `q_t = 0` for `r_t = 0`, else `sign(r_t)·floor(|r_t|·32 + 0.5)/32`
/// (ties away from zero, EC-01-10; the sign kept, EC-01-08). Compatibility profile: D-001 takes the inspiration's
/// 1/16 grid with `Math.round` (`setQuantize`, JS L9787-9791: `floor(x + 0.5)`, ties toward +∞) and D-103 clamps
/// every per-type value at 0 before the rounding (JS L9415). T13.
pub fn quantize(ctx: &StageCtx, ratio: &DamageVec) -> DamageVec {
    let mut q = *ratio;
    let d001 = ctx.compat.contains(CompatFlags::D001_QUANTIZATION_GRID);
    let d103 = ctx
        .compat
        .contains(CompatFlags::D103_NEGATIVE_PER_TYPE_VALUES);
    // D-001 (the grid) is exercised by every quantization; D-103 by a negative per-type value (engine.md §10: a row
    // is touched whether or not its flag is set).
    if q.iter().any(|x| *x != 0.0) {
        ctx.trace.touch_row("D-001");
    }
    if q.iter().any(|x| *x < 0.0) {
        ctx.trace.touch_row("D-103");
    }
    for x in q.iter_mut() {
        let r = if d103 { x.max(0.0) } else { *x };
        *x = if r == 0.0 {
            0.0
        } else if d001 {
            // D-001: JS `Math.round(r·16)/16`.
            (r * COMPAT_D001_QUANT_GRID + 0.5).floor() / COMPAT_D001_QUANT_GRID
        } else {
            // E-1.10 in f64, ties away from zero.
            r.signum() * (r.abs() * QUANT_GRID + 0.5).floor() / QUANT_GRID
        };
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_model::{CompatFlags, DamageType, N_DT};

    #[test]
    fn e_3_rounds_half_up_on_the_32_grid_with_sign() {
        let rules = crate::test_support::mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut r = [0.0; N_DT];
        r[DamageType::IMP.index()] = 0.3; // floor(9.6 + 0.5) / 32 = 10/32
        r[DamageType::PUN.index()] = -0.3;
        r[DamageType::COR.index()] = 1.8125; // on the grid: unchanged (00 §3.8 q_COR)
        let q = quantize(&ctx, &r);
        assert!((q[DamageType::IMP.index()] - 0.3125).abs() < 1e-15);
        assert!((q[DamageType::PUN.index()] + 0.3125).abs() < 1e-15);
        assert!((q[DamageType::COR.index()] - 1.8125).abs() < 1e-15);
    }
}
