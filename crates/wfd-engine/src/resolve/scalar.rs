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

    /// The weapons of the committed bundle `data/generated/weapons/<file>.json` (the pipeline's output, T18).
    fn bundle_weapons(file: &str) -> Vec<wfd_model::Weapon> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../data/generated/weapons/{file}.json"));
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The attack of `w` that 04 §2.14 row 11, 14 or 148 resolved to (`Attack.co.row`).
    fn radial(w: &wfd_model::Weapon) -> &wfd_model::Attack {
        let mut it = w
            .attacks
            .iter()
            .filter(|a| matches!(a.co.row, Some(11 | 14 | 148)));
        let a = it
            .next()
            .unwrap_or_else(|| panic!("{}: no row 11/14/148 attack", w.unique_name));
        assert!(it.next().is_none(), "{}: two radial rows", w.unique_name);
        a
    }

    /// TV-04-50 (04 §2.14 "Incarnon radial rows" 11, 14, 148; E-4.3) on the pipeline's output: the radial attacks of
    /// the committed bundle carry the rows' spec (`adding`, `co_ref = self`, ρ_co = 1, `direct_target_only` and
    /// `flat_excluded`), and the vector's numbers come from that spec and the attack's data base through the stage
    /// functions (`base_vector` with the Incarnon flat X as the `incarnon_flat` row, then `base_scalar` on the data
    /// spec): B_ref = the radial's data base (600, 700, 70, 13), B' = B_ref + X, A = 1.65, C = 1.6, G_F = 1, so the
    /// directly hit target gets Y = B'·2.65 + B_ref·1.6. Any other target in the radius gets the `none` form B'·2.65;
    /// selecting `none` there is the multi-target evaluator's (`direct_target_only`, pending T17v), so this test checks
    /// only that form's arithmetic. The rejected readings of the vector (the §2.6 parent ratio, read from the bundle's
    /// parent link and bases, and the withdrawn listed ratios) give the vector's rejected numbers, which the bundle's
    /// ρ_co = 1 does not.
    #[test]
    fn tv_04_50_incarnon_radial_rows() {
        use crate::assemble::AssembledWeapon;
        use crate::resolve::base::base_vector;
        use crate::stats::StatVecF;
        use wfd_model::{N_STATS, StatKey};

        let rules = crate::test_support::mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut weapons = bundle_weapons("primary");
        weapons.extend(bundle_weapons("secondary"));
        let by_unique = |u: &str| {
            weapons
                .iter()
                .find(|w| w.unique_name.as_str() == u)
                .unwrap_or_else(|| panic!("{u} not in the bundle"))
        };

        // Every attack the three rows resolved to (Braton, Mk1-Braton, Braton Prime, Braton Vandal, Burston, Burston
        // Prime, Zylok, Zylok Prime) carries the row spec.
        let radials: Vec<&wfd_model::Attack> = weapons
            .iter()
            .flat_map(|w| w.attacks.iter())
            .filter(|a| matches!(a.co.row, Some(11 | 14 | 148)))
            .collect();
        assert_eq!(radials.len(), 8);
        for a in &radials {
            assert_eq!(a.co.behaviour, CoBehaviour::Adding, "{:?}", a.key);
            assert_eq!(
                (a.co.ratio, a.co.co_ref),
                (1.0, CoRef::SelfAttack),
                "{:?}",
                a.key
            );
            assert_eq!(
                a.co.flags,
                CoFlags::DIRECT_TARGET_ONLY | CoFlags::FLAT_EXCLUDED,
                "{:?}",
                a.key
            );
            assert_eq!(a.co.fixed_abs, None, "{:?}", a.key);
        }

        let a = ABuckets { a: 1.65, a_w: 0.0 };
        // Y of the bundle attack `atk` of `w` with the Incarnon flat X at C = 1.6, on the CO spec `co`.
        let y = |w: &wfd_model::Weapon, atk: &wfd_model::Attack, x: f64, co: &CoSpec| {
            let aw = AssembledWeapon {
                id: w.id,
                weapon: w.clone(),
                progenitor: None,
                m_str: w.attacks.iter().map(|_| 1.0).collect(),
            };
            let mut sv = StatVecF([0.0; N_STATS]);
            sv.0[StatKey::IncarnonFlat.index()] = x;
            let base = base_vector(&ctx, atk, &aw, &sv);
            (base.b_ref, base_scalar(&ctx, &base, a, 1.0, co).at(1.6))
        };
        const ZYLOK: &str = "/Lotus/Weapons/Tenno/Pistols/ConclaveLeverPistol/ConclaveLeverPistol";
        const ZYLOK_PRIME: &str = "/Lotus/Weapons/Tenno/Pistols/PrimeZylok/ZylokPrimePistol";
        const BRATON_PRIME: &str = "/Lotus/Weapons/Tenno/Rifle/BratonPrime";
        const BURSTON_PRIME: &str = "/Lotus/Weapons/Tenno/LongGuns/PrimeBurston/PrimeBurston";
        // (weapon, X, B_ref of the vector, direct, other target): Zylok, Zylok Prime, Zylok Prime with X = 30,
        // Braton Prime with X = 4, Burston Prime with X = 42.
        for (u, x, b_ref, direct, other) in [
            (ZYLOK, 0.0, 600.0, 2550.0, 1590.0),
            (ZYLOK_PRIME, 0.0, 700.0, 2975.0, 1855.0),
            (ZYLOK_PRIME, 30.0, 700.0, 3054.5, 1934.5),
            (BRATON_PRIME, 4.0, 70.0, 308.1, 196.1),
            (BURSTON_PRIME, 42.0, 13.0, 166.55, 145.75),
        ] {
            let w = by_unique(u);
            let atk = radial(w);
            let (got_ref, got) = y(w, atk, x, &atk.co);
            assert!(close(got_ref, b_ref), "{u}: B_ref {got_ref}");
            assert!(close(got, direct), "{u} + {x}: {got}");
            let none = CoSpec {
                behaviour: CoBehaviour::None,
                ..atk.co.clone()
            };
            let (_, got) = y(w, atk, x, &none);
            assert!(close(got, other), "{u} + {x} (other target): {got}");
        }

        // Rejected: the §2.6 parent ratio B(parent)/B(a) of the bundle's Zylok radials (400/600, 500/700) and the
        // withdrawn listed ratios.
        let parent_ratio = |u: &str| {
            let w = by_unique(u);
            let atk = radial(w);
            let p = atk
                .parent
                .unwrap_or_else(|| panic!("{u}: radial without parent link"));
            let total = |b: &wfd_model::DamageVec| b.iter().sum::<f64>();
            total(&w.attacks[p.idx()].base) / total(&atk.base)
        };
        assert!(close(parent_ratio(ZYLOK), 400.0 / 600.0));
        assert!(close(parent_ratio(ZYLOK_PRIME), 500.0 / 700.0));
        for (u, x, ratio, want) in [
            (ZYLOK, 0.0, parent_ratio(ZYLOK), 2230.0),
            (ZYLOK_PRIME, 0.0, parent_ratio(ZYLOK_PRIME), 2655.0),
            (ZYLOK_PRIME, 30.0, parent_ratio(ZYLOK_PRIME), 2734.5),
            (ZYLOK, 0.0, 0.9021, 2456.016),
            (ZYLOK_PRIME, 0.0, 0.9021, 2865.352),
            (ZYLOK_PRIME, 30.0, 0.9021, 2944.852),
            (BRATON_PRIME, 4.0, 0.9459, 302.0408),
            (BURSTON_PRIME, 42.0, 0.2364, 150.6671),
        ] {
            let w = by_unique(u);
            let atk = radial(w);
            let rejected = CoSpec {
                ratio,
                ..atk.co.clone()
            };
            let (_, got) = y(w, atk, x, &rejected);
            assert!((got - want).abs() < 5e-5, "{u} + {x} at {ratio}: {got}");
            let (_, bundle) = y(w, atk, x, &atk.co);
            assert!(
                (bundle - want).abs() > 1.0,
                "{u} + {x}: the bundle gives the rejected {want}"
            );
        }
    }
}
