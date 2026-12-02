//! ST-4 base scalar Y (00 E-11; 04 §2: CO behaviours, ρ_co, B_ref, G_F; melee projectiles 04 §3.4, E-4.5; the
//! `cond_flat_excluded` form of 04 E-4.3). C depends on the target state, so the scalar is kept affine in C (08 E-8.9
//! step 2). Owner: T13.

use wfd_model::{CoBehaviour, CoFlags, CoRef, CoSpec, CompatFlags, MprojMode};

use crate::StageCtx;
use crate::resolve::CoResolved;
use crate::resolve::base::BaseVector;

/// The base-damage buckets of 01 E-1.11 (contract review ENG-6): A, or on a melee-projectile attack the melee bucket
/// A_m, and the universal weapon-damage bucket A_w (04 §3.4; `mproj_mode` selects the form).
///
/// `a` includes the exalted Strength terms of 01 E-1.1 models 2 and 3 (`Weapon.exalted`: `MultInA` adds m_r·Str − 1,
/// `Peacemaker` adds p_r·Str, at the rank r of T-31 and the build's Strength), which T13 adds when it fills the
/// buckets; model 1 is `AssembledWeapon.m_str` on the base instead (contract review N-3).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ABuckets {
    /// A (`base_dmg`); A_m on `two_bucket` and `single_bucket` attacks.
    pub a: f64,
    /// A_w (`base_dmg_universal`) on melee-projectile attacks; 0 otherwise.
    pub a_w: f64,
}

/// E-11 as an affine function of C (08 E-8.9 step 2): `Y(C) = max(0, y_const + y_per_c·C + y_per_cx·C_x)`, where
/// C_x ⊆ C is the flat-excluded part of a `cond_flat_excluded` attack (`CoResolved.c_x`, 0 elsewhere).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScalarY {
    /// Y0 = B'·max(0, 1 + A), or its melee-projectile form (01 E-1.11; two_bucket: B'·max(0, 1 + A_m)·max(0, 1 + A_w)).
    pub y0: f64,
    /// The part without C (`Y0·G_F`).
    pub y_const: f64,
    /// The coefficient β of C (08 E-8.9 step 2 table): `B_co` (adding, before r_in and κ_ms per pellet),
    /// `B_co·max(0, 1 + A_w)` (adding, two_bucket, 04 E-4.5), `Y0·ρ_co·G_F` (multiplying), 0 (none).
    pub y_per_c: f64,
    /// The coefficient of C_x: `(B_ref − B')·max(0, 1 + A)·G_F` for the multiplying behaviour (04 E-4.3 row 36,
    /// OQ-442: `[B'·max(0, 1 + A)·(1 + C − C_x) + B_ref·max(0, 1 + A)·C_x]·G_F`), 0 for the others; C_x itself is 0
    /// on every attack without flat-excluded entries. Addition, contract review ENG-6.
    pub y_per_cx: f64,
    /// The CO behaviour applied.
    pub behaviour: CoBehaviour,
}

impl ScalarY {
    /// Y at a given C with no flat-excluded part (E-11 with the final clamp `Y ← max(0, Y)`): `at_split(c, 0)`.
    /// T13.
    pub fn at(&self, c: f64) -> f64 {
        self.at_split(c, 0.0)
    }

    /// Y at a given C whose flat-excluded part is `c_x` (04 E-4.3, with the final clamp). Addition, contract review
    /// ENG-6. T13.
    pub fn at_split(&self, c: f64, c_x: f64) -> f64 {
        (self.y_const + self.y_per_c * c + self.y_per_cx * c_x).max(0.0)
    }
}

/// E-11 / 04 E-4.3, E-4.5: the base scalar from the base vector, the A buckets, G_F and the attack's CO spec (its
/// `mproj` mode and flags). The `a: ABuckets` parameter replaces `a: f64` (contract review ENG-6). T13.
///
/// `co` is the attack's data spec: an evaluator that has a [`crate::resolve::ResolvedAttack`] passes its
/// `CoResolved` to [`base_scalar_resolved`] instead, which carries the scenario's overrides (T-04: `adding` →
/// `multiplying` with ρ_co = 1; T-02 `none`).
pub fn base_scalar(
    ctx: &StageCtx,
    base: &BaseVector,
    a: ABuckets,
    g_f: f64,
    co: &CoSpec,
) -> ScalarY {
    // 04 §2.6: B_co = B_co^abs on `fixed` rows, else ρ_co·B_ref (Incarnon flat excluded).
    let b_co = match (co.co_ref, co.fixed_abs) {
        (CoRef::Fixed, Some(abs)) => abs,
        _ => co.ratio * base.b_ref,
    };
    scalar_of(
        ctx,
        base,
        a,
        g_f,
        CoTerms {
            behaviour: co.behaviour,
            rho: co.ratio,
            b_co,
            flags: co.flags,
            mproj: co.mproj,
        },
    )
}

/// [`base_scalar`] on the resolved CO terms of L3 (`ResolvedAttack.co`): the behaviour, ρ_co and B_co after T-02 and
/// T-04 (00 §6.1 T-04: an `adding` attack uses `multiplying` with ρ_co = 1), the flags and the bucket mode. The form
/// the evaluators use (contract review ENG-6). Addition (CONTRACTS.md T13, review fixes). T13.
pub fn base_scalar_resolved(
    ctx: &StageCtx,
    base: &BaseVector,
    a: ABuckets,
    g_f: f64,
    co: &CoResolved,
) -> ScalarY {
    scalar_of(
        ctx,
        base,
        a,
        g_f,
        CoTerms {
            behaviour: co.behaviour,
            rho: co.rho,
            b_co: co.b_co,
            flags: co.flags,
            mproj: co.mproj,
        },
    )
}

/// The CO terms E-11 reads.
struct CoTerms {
    behaviour: CoBehaviour,
    rho: f64,
    b_co: f64,
    flags: CoFlags,
    mproj: MprojMode,
}

fn scalar_of(ctx: &StageCtx, base: &BaseVector, a: ABuckets, g_f: f64, co: CoTerms) -> ScalarY {
    let fa = a_factor(co.mproj, a);
    let y0 = base.total * fa;
    let y_const = y0 * g_f;
    let (y_per_c, y_per_cx) = match co.behaviour {
        CoBehaviour::None => (0.0, 0.0),
        CoBehaviour::Multiplying => {
            // 04 E-4.3 row 36 (`cond_flat_excluded`, OQ-442): the C_x entries multiply B_ref instead of B'.
            let cx = if co.flags.contains(CoFlags::FLAT_EXCLUDED) {
                (base.b_ref - base.total) * fa * g_f
            } else {
                0.0
            };
            (y0 * co.rho * g_f, cx)
        }
        CoBehaviour::Adding => {
            let b_co = co.b_co;
            // 04 E-4.5: on a two_bucket attack the adding term sits inside the melee bucket, × max(0, 1 + A_w).
            let mut beta = match co.mproj {
                MprojMode::TwoBucket => b_co * (1.0 + a.a_w).max(0.0),
                _ => b_co,
            };
            if ctx.compat.contains(CompatFlags::D058_ADDING_CO_OMISSIONS) {
                // D-058: the inspiration multiplies its CO term by the map multipliers (JS L9389-9401).
                beta *= g_f;
            }
            if (g_f - 1.0).abs() > 0.0 {
                ctx.trace.touch_row("D-058");
            }
            (beta, 0.0)
        }
    };
    ScalarY {
        y0,
        y_const,
        y_per_c,
        y_per_cx,
        behaviour: co.behaviour,
    }
}

/// The base-bucket factor of 01 E-1.11 / 04 §3.4 by `mproj_mode`, each factor clamped at 0 (EC-01-09):
/// `standard` `max(0, 1 + A)`, `two_bucket` `max(0, 1 + A_m)·max(0, 1 + A_w)`, `single_bucket`
/// `max(0, 1 + A_m + A_w)`, `universal_only` `max(0, 1 + A_w)`.
pub fn a_factor(mode: MprojMode, a: ABuckets) -> f64 {
    match mode {
        MprojMode::Standard => (1.0 + a.a).max(0.0),
        MprojMode::TwoBucket => (1.0 + a.a).max(0.0) * (1.0 + a.a_w).max(0.0),
        MprojMode::SingleBucket => (1.0 + a.a + a.a_w).max(0.0),
        MprojMode::UniversalOnly => (1.0 + a.a_w).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1.0)
    }

    /// TV-04-50 (04 §2.14 "Incarnon radial rows" 11, 14, 148; E-4.3): `adding`, `co_ref = self`, ρ_co = 1, flags
    /// `direct_target_only` and `flat_excluded` (the row's spec as the pipeline writes it). B' = B_ref + X, A = 1.65,
    /// C = 1.6, G_F = 1: the directly hit target gets Y = B'·2.65 + B_ref·1.6 (B_co = ρ_co·B_ref, the flat excluded);
    /// any other target in the radius gets the `none` form B'·2.65 (selecting `none` there is the multi-target
    /// evaluator's, still pending). The rejected readings of the vector (the §2.6 parent ratio on the Zylok lines and
    /// the withdrawn listed ratios) come out of the same function with their ρ_co.
    #[test]
    fn tv_04_50_incarnon_radial_rows() {
        let rules = crate::test_support::mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let row = CoSpec {
            behaviour: CoBehaviour::Adding,
            ratio: 1.0,
            co_ref: CoRef::SelfAttack,
            flags: CoFlags::DIRECT_TARGET_ONLY | CoFlags::FLAT_EXCLUDED,
            ..CoSpec::default()
        };
        let none = CoSpec {
            behaviour: CoBehaviour::None,
            ..row.clone()
        };
        let a = ABuckets { a: 1.65, a_w: 0.0 };
        let y = |b_ref: f64, x: f64, spec: &CoSpec| {
            let hea = wfd_model::DamageType::HEA.index();
            let (mut b, mut xv) = ([0.0; wfd_model::N_DT], [0.0; wfd_model::N_DT]);
            b[hea] = b_ref + x;
            xv[hea] = x;
            let base = BaseVector {
                b,
                total: b_ref + x,
                b_ref,
                x: xv,
            };
            base_scalar(&ctx, &base, a, 1.0, spec).at(1.6)
        };
        // (B_ref, X, direct, other target): Zylok, Zylok Prime, Zylok Prime with X = 30, Braton Prime with X = 4,
        // Burston Prime with X = 42.
        for (b_ref, x, direct, other) in [
            (600.0, 0.0, 2550.0, 1590.0),
            (700.0, 0.0, 2975.0, 1855.0),
            (700.0, 30.0, 3054.5, 1934.5),
            (70.0, 4.0, 308.1, 196.1),
            (13.0, 42.0, 166.55, 145.75),
        ] {
            assert!(
                close(y(b_ref, x, &row), direct),
                "{b_ref} + {x}: {}",
                y(b_ref, x, &row)
            );
            assert!(
                close(y(b_ref, x, &none), other),
                "{b_ref} + {x}: {}",
                y(b_ref, x, &none)
            );
        }
        // Rejected: the §2.6 parent ratio (Zylok 400/600, Zylok Prime 500/700) and the withdrawn listed ratios.
        let with = |ratio: f64| CoSpec {
            ratio,
            ..row.clone()
        };
        for (b_ref, x, ratio, want) in [
            (600.0, 0.0, 400.0 / 600.0, 2230.0),
            (700.0, 0.0, 500.0 / 700.0, 2655.0),
            (700.0, 30.0, 500.0 / 700.0, 2734.5),
            (600.0, 0.0, 0.9021, 2456.016),
            (700.0, 0.0, 0.9021, 2865.352),
            (700.0, 30.0, 0.9021, 2944.852),
            (70.0, 4.0, 0.9459, 302.0408),
            (13.0, 42.0, 0.2364, 150.6671),
        ] {
            let got = y(b_ref, x, &with(ratio));
            assert!((got - want).abs() < 5e-5, "{b_ref} + {x} at {ratio}: {got}");
        }
    }
}
