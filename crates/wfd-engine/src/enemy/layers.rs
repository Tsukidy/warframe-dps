//! E-12's enemy side per layer (φ, Viral, Magnetic, V, armor and its floor of 1, non-armor DR R_ℓ, attenuation CD-09)
//! and ST-9 routing for the `layered` view (OG → SH → HP, Toxin routing and exceptions, overflow and the shield gate
//! CD-08; 05 E-5.14-E-5.25). Owner: T07.

use wfd_model::{
    CompatFlags, DamageType, DamageTypeSet, DamageVec, EnemyFlags, Layer, N_DT, N_ST, StatusType,
};

use crate::StageCtx;
use crate::enemy::armor::armor_dr;
use crate::enemy::dr::{adaptation_after_instance, adaptation_hit_cap, adaptation_of, attenuate};
use crate::enemy::scaling::ScaledEnemy;
use crate::spec_constants::{
    COMPAT_D039_SHIELD_DOT, GUARDIAN_AURA_DR, MIN_ARMORED_DAMAGE, SHIELD_GATE_S, TIME_GRID_PER_S,
    VIR_MAG_FIRST, VIR_MAG_PER_STACK,
};

/// The class of a damage instance for the enemy side (contract review ENG-9): the classes of 05 E-5.20, the
/// tick rules of E-5.24 and the multishot term of E-5.21. DoT ticks, Blast stack hits and extra hits take the weapon
/// class and radial flag of the instance that induced them (05 E-5.20 inheritance, OQ-535).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InstanceClass {
    /// Radial (classes `radial` and `radial_or_melee`).
    pub radial: bool,
    /// The weapon class of the inducing instance: `Some(true)` = an instance of a melee weapon (`radial_or_melee`),
    /// `Some(false)` = `non_melee` (a primary, secondary or arch-gun weapon, or a ranged instance of a glaive or
    /// gunblade), `None` = a special instance without an inducing weapon instance (a Magnetic break proc: no
    /// `dr_class`).
    pub melee: Option<bool>,
    /// A DoT tick (05 E-5.24: Cinematic SLA ticks use φ = 1 and arm = 1 on SH and HP; Toxin ticks are 0 while SH > 0
    /// on a `toxin_blocked = nullify` target).
    pub tick: bool,
    /// MS_att of 05 E-5.21: the modded multishot (E-10) for non-beam direct and radial instances; 1 for merged beam
    /// ticks, DoT ticks, extra hits and special instances.
    pub ms_att: f64,
}

/// The target state one instance sees (CD-04: just before the instance), as E-12 reads it. The field set is the
/// frozen one of T02a; the part flags and M_dps of E-5.24 are [`HitTerms`] (CONTRACTS.md "T07").
///
/// `Default` is a fresh target and a direct non-melee hit: no stacks, no armor, V = 1, no part DR, `ms_att` = 1.
/// Addition (T07).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetStateView {
    /// Live stacks n_s (external stacks included, 03 §6.3).
    pub stacks: [u8; N_ST],
    /// Effective armor A_eff at the instance (E-15).
    pub armor_eff: f64,
    /// Vulnerability V_ℓ,t (05 E-5.19, `vuln[ℓ][t]`), indexed by `Layer::index`.
    pub vuln: [DamageVec; Layer::N],
    /// The instance is a status instance (status DR applies, 05 E-5.20).
    pub status_instance: bool,
    /// Part DR of the part hit (05 E-5.20).
    pub part_dr: f64,
    /// The instance's class (05 E-5.20, E-5.21, E-5.24). Addition, contract review ENG-9.
    pub class: InstanceClass,
    /// `adapt_res[t]` of 05 E-5.23 (layered passes only; 0 in the views, 05 §15.4), entering φ' on SH and HP.
    /// Addition, contract review ENG-9.
    pub adapt_res: DamageVec,
    /// The live shield is up (SH > 0; layered passes) for the Toxin-nullify rule of 05 E-5.24 on the health layer;
    /// false in the views (the `armor` and `health` views assume the shield gone, 05 §18). On the shield layer the
    /// shield is up by definition. Addition, contract review ENG-9.
    pub shield_up: bool,
}

impl Default for TargetStateView {
    fn default() -> Self {
        TargetStateView {
            stacks: [0; N_ST],
            armor_eff: 0.0,
            vuln: [[1.0; N_DT]; Layer::N],
            status_instance: false,
            part_dr: 0.0,
            class: InstanceClass {
                radial: false,
                melee: Some(false),
                tick: false,
                ms_att: 1.0,
            },
            adapt_res: [0.0; N_DT],
            shield_up: false,
        }
    }
}

/// The terms of E-5.24 for one instance that [`TargetStateView`] does not carry: the part flags of 05 §4.3 and the
/// DPS-scaled DR M_dps of E-5.22 (an attack term). `Default` is an ordinary part without DPS-scaled DR, what
/// [`instance_on_layer`] and [`instance_on_layer_types`] use. Addition (T07).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitTerms {
    /// The part hit has `no_faction_mod` (05 E-5.1: φ' = 1 on SH and HP; every `non_body` part).
    pub no_faction_mod: bool,
    /// The part hit has `no_armor` (05 E-5.18: arm = 1, no minimum of 1; every `non_body` part); the `health` view
    /// (05 §18: arm = 1, no minimum of 1) sets it too ([`HitTerms::health_view`]).
    pub no_armor: bool,
    /// M_dps(X_dps) of the instance's attack (05 E-5.22, [`crate::enemy::dr::dps_multiplier`]); 1 without DPS-scaled
    /// DR.
    pub m_dps: f64,
}

impl Default for HitTerms {
    fn default() -> Self {
        HitTerms {
            no_faction_mod: false,
            no_armor: false,
            m_dps: 1.0,
        }
    }
}

impl HitTerms {
    /// The terms of an instance that hits `en.parts[part]` (0: the T-03 / T-32 part, 1: the body part of radial
    /// instances, 05 §4.3) of an attack with DPS multiplier `m_dps`.
    pub fn part(en: &ScaledEnemy, part: usize, m_dps: f64) -> Self {
        let f = en.ext.part_flags.get(part).copied().unwrap_or_default();
        HitTerms {
            no_faction_mod: f.no_faction_mod,
            no_armor: f.no_armor,
            m_dps,
        }
    }

    /// The same terms in the `health` view (05 §18: arm = 1 and no minimum of 1, "100 % armor stripped").
    pub fn health_view(self) -> Self {
        HitTerms {
            no_armor: true,
            ..self
        }
    }
}

/// `viral_mult(n)` and `mag_mult(n)` of 03 E-3.3: 1 for n = 0, else `2 + 0.25·(n − 1)`.
pub fn debuff_mult(n: u8) -> f64 {
    if n == 0 {
        1.0
    } else {
        VIR_MAG_FIRST + VIR_MAG_PER_STACK * f64::from(n - 1)
    }
}

/// Π over the classes of the instance of `(1 − dr[c])` (05 E-5.20): `radial_or_melee` once for a radial instance or
/// any instance of a melee weapon, `radial` for a radial instance, `non_melee` for a non-melee weapon's instance; a
/// special instance (`melee = None`) has no class.
fn class_factor(c: &InstanceClass, dr: &wfd_model::DrClass) -> f64 {
    let Some(melee) = c.melee else {
        return 1.0;
    };
    let mut f = 1.0;
    if c.radial || melee {
        f *= 1.0 - dr.radial_or_melee;
    }
    if c.radial {
        f *= 1.0 - dr.radial;
    }
    if !melee {
        f *= 1.0 - dr.non_melee;
    }
    f
}

/// Types armor reduces (05 E-5.18: not TRU, FIN, CIN).
fn armor_reduced(t: DamageType) -> bool {
    !matches!(t, DamageType::TRU | DamageType::FIN | DamageType::CIN)
}

/// E-12's enemy side of one instance on one layer: Σ_t D_t for the weapon-side vector `w`, after the floor of 1 and
/// R_ℓ, and attenuation where the enemy has it (never on OG), for an ordinary part without DPS-scaled DR
/// ([`HitTerms::default`]; [`instance_on_layer_with`] takes the part flags and M_dps). The weapon-side overguard
/// factor M_OG is a scalar the caller applies on the OG layer. Exactly the sum of [`instance_on_layer_types`]. T07.
pub fn instance_on_layer(
    ctx: &StageCtx,
    w: &DamageVec,
    layer: Layer,
    st: &TargetStateView,
    en: &ScaledEnemy,
) -> f64 {
    instance_on_layer_with(ctx, w, layer, st, &HitTerms::default(), en)
}

/// [`instance_on_layer`] with the part flags and M_dps of `hit`: exactly the sum of
/// [`instance_on_layer_types_with`]. Addition (T07).
pub fn instance_on_layer_with(
    ctx: &StageCtx,
    w: &DamageVec,
    layer: Layer,
    st: &TargetStateView,
    hit: &HitTerms,
    en: &ScaledEnemy,
) -> f64 {
    instance_on_layer_types_with(ctx, w, layer, st, hit, en)
        .iter()
        .sum()
}

/// [`instance_on_layer_types_with`] for an ordinary part without DPS-scaled DR ([`HitTerms::default`]). Addition,
/// contract review ENG-9. T07.
pub fn instance_on_layer_types(
    ctx: &StageCtx,
    w: &DamageVec,
    layer: Layer,
    st: &TargetStateView,
    en: &ScaledEnemy,
) -> DamageVec {
    instance_on_layer_types_with(ctx, w, layer, st, &HitTerms::default(), en)
}

/// 05 E-5.24 per type: D^ℓ_t of one instance on one layer (R_ℓ with the class DR of E-5.20 and the Guardian aura of
/// E-5.27, attenuation E-5.21 attributed to the types in proportion, M_dps E-5.22, the tick rules, `adapt_res`, the
/// part flags), for the per-type breakdown of 08 §8.2 and for `LayeredHit.hp_by_type`. Addition (T07).
///
/// - OG (E-5.17): `W_t·φ^OG_t·Mag·V_OG,t·R_OG` for every type, `R_OG = (1 − innate_dr[OG])·Π(1 − dr_class_og[c])`.
/// - SH (E-5.14, E-5.26): `W_t·φ'_t·Mag·V_SH,t·R_SH` for t ∉ B_SH; 0 for every type on a shield weapons cannot
///   damage (only `pt_shield_type` on a `displayed_type` shield).
/// - HP (E-5.18, E-5.13): `W_t·φ'_t·Vir·V_HP,t·arm_t`, `max(1, ·)` where armor reduced a positive value, then × R_HP.
/// - `φ'_t = φ_t·(1 − adapt_res[t])` (E-5.1), 1 on a `no_faction_mod` part; `R_ℓ = (1 − innate_dr[ℓ])·Π(1 −
///   dr_class[c])·(1 − status_dr)^status·(1 − part_dr)·(1 − 0.90)^aura` (E-5.20, E-5.27); T-28 off removed the
///   unique terms in [`crate::enemy::scale_enemy`] (part DR here).
/// - Then attenuation per layer (E-5.21) on X = the layer's sum, and M_dps (`hit.m_dps`, E-5.22).
/// - Ticks (E-5.24): Toxin ticks deal 0 on a `toxin_blocked = nullify` target while the shield is up: always on the
///   shield layer, on the health layer while `st.shield_up`; Slash ticks arrive as Cinematic (φ = 1, arm = 1). Object
///   targets: φ = 1, no armor, no Viral.
///
/// Register rows touched (engine.md §10, flag or not): D-038 a tick on a layer with innate DR, D-039 a tick on the
/// shield layer, D-040 a tick on armored health (D-503 is a scenario feature, touched by
/// [`crate::enemy::scale_enemy`]).
pub fn instance_on_layer_types_with(
    ctx: &StageCtx,
    w: &DamageVec,
    layer: Layer,
    st: &TargetStateView,
    hit: &HitTerms,
    en: &ScaledEnemy,
) -> DamageVec {
    let compat = ctx.compat;
    let li = layer.index();
    let tick = st.class.tick;
    let mut d = [0.0; N_DT];
    let n = |s: StatusType| st.stacks[s.index()];
    let vuln = &st.vuln[li];
    let innate = en.dr[li];
    // D-038: the inspiration applies the innate DR twice to most ticks (three times on the armor layer).
    if tick && innate < 1.0 {
        ctx.trace.touch_row("D-038");
    }
    let innate_pow = if tick && compat.contains(CompatFlags::D038_INNATE_DR_DOT) {
        2
    } else {
        1
    };
    let nullify = tick && en.flags.contains(EnemyFlags::TOXIN_NULLIFY);
    match layer {
        Layer::OG => {
            let mag = debuff_mult(n(StatusType::MAG));
            let r = innate.powi(innate_pow) * class_factor(&st.class, &en.dr_class_og);
            for t in DamageType::ALL {
                let i = t.index();
                d[i] = w[i] * en.phi[li][i] * mag * vuln[i] * r;
            }
            // E-5.17: no attenuation, adaptation or status DR on overguard.
            return d.map(|x| x * hit.m_dps);
        }
        Layer::SH => {
            if en.flags.contains(EnemyFlags::SHIELD_WEAPON_IMMUNE) {
                return d; // E-5.26
            }
            if tick {
                ctx.trace.touch_row("D-039");
            }
            let mag = debuff_mult(n(StatusType::MAG));
            let r = innate.powi(innate_pow) * body_dr(st, en);
            for t in DamageType::ALL {
                let i = t.index();
                if en.shield_bypass.has(*t) {
                    continue;
                }
                if en.flags.contains(EnemyFlags::SHIELD_DISPLAYED_TYPE)
                    && en.ext.pt_shield_type != Some(*t)
                {
                    continue; // E-5.26
                }
                if nullify && *t == DamageType::TOX {
                    continue; // E-5.15, E-5.24: the shield is up on its own layer
                }
                d[i] = w[i] * phi_eff(st, hit, en, li, i) * mag * vuln[i] * r;
                if tick && compat.contains(CompatFlags::D039_DOT_SHIELDS) {
                    d[i] *= COMPAT_D039_SHIELD_DOT; // D-039
                }
            }
        }
        Layer::HP => {
            let vir = if en.is_object {
                1.0
            } else {
                debuff_mult(n(StatusType::VIR))
            };
            let armored = st.armor_eff > 0.0 && !hit.no_armor && !en.is_object;
            let m_arm = if armored {
                1.0 - armor_dr(st.armor_eff)
            } else {
                1.0
            };
            if tick && armored {
                ctx.trace.touch_row("D-040");
            }
            let rest = body_dr(st, en);
            // D-503: the inspiration floors whenever base armor > 0, after the innate DR (row touched by
            // `scale_enemy`: an armored target with a part that has armor).
            let floor_base = en.armor0 > 0.0 && !hit.no_armor && !en.is_object;
            let d503 = compat.contains(CompatFlags::D503_MINIMUM_1_PER_TYPE);
            let nullified = nullify && st.shield_up;
            for t in DamageType::ALL {
                let i = t.index();
                if nullified && *t == DamageType::TOX {
                    continue; // E-5.24
                }
                let reduced = armor_reduced(*t);
                let arm_t = if armored && reduced { m_arm } else { 1.0 };
                let phi = phi_eff(st, hit, en, li, i);
                let mut x = w[i] * phi * vir * vuln[i] * arm_t;
                if tick && arm_t < 1.0 && compat.contains(CompatFlags::D040_ARMOR_LAYER_DOT_FACTION)
                {
                    x *= phi; // D-040: the type modifier twice on armored health
                }
                let pow = if arm_t < 1.0 && innate_pow > 1 {
                    innate_pow + 1 // D-038: cubed on the armor layer
                } else {
                    innate_pow
                };
                if d503 {
                    x *= innate.powi(pow);
                    if floor_base && reduced && x > 0.0 {
                        x = x.max(MIN_ARMORED_DAMAGE); // D-503
                    }
                    x *= rest;
                } else {
                    if arm_t < 1.0 && x > 0.0 {
                        x = x.max(MIN_ARMORED_DAMAGE); // E-5.13
                    }
                    x *= innate.powi(pow) * rest;
                }
                d[i] = x;
            }
        }
    }
    // E-5.21 attenuation on the layer's whole-instance sum.
    if let Some(att) = &en.attenuation
        && let Some(p) = att.p_att
        && att.layers.has(layer)
    {
        let x: f64 = d.iter().sum();
        if x > 0.0 {
            let f = attenuate(x, p * en.hp_max(), st.class.ms_att) / x;
            for v in &mut d {
                *v *= f;
            }
        }
    }
    d.map(|x| x * hit.m_dps)
}

/// φ'_t of 05 E-5.1 on SH or HP: the scaled φ (faction, type resistances, Prosecutor auras) times `1 − adapt_res[t]`,
/// clamped at 0; 1 on a `no_faction_mod` part.
fn phi_eff(st: &TargetStateView, hit: &HitTerms, en: &ScaledEnemy, li: usize, i: usize) -> f64 {
    if hit.no_faction_mod {
        1.0
    } else {
        (en.phi[li][i] * (1.0 - st.adapt_res[i])).max(0.0)
    }
}

/// The factors of R_ℓ (SH, HP) other than the innate one (05 E-5.20, E-5.27): class DR, status DR, part DR (removed
/// with T-28 off) and the Guardian aura.
fn body_dr(st: &TargetStateView, en: &ScaledEnemy) -> f64 {
    let mut r = class_factor(&st.class, &en.dr_class);
    if st.status_instance {
        r *= 1.0 - en.status_dr;
    }
    if en.unique_dr {
        r *= 1.0 - st.part_dr;
    }
    if en.guardian_aura {
        r *= 1.0 - GUARDIAN_AURA_DR;
    }
    r
}

/// One instance's damage per layer for routing (ST-9).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LayeredHit {
    /// Every type against OG (M_OG applied).
    pub og: f64,
    /// The types not in B_SH against SH.
    pub sh: f64,
    /// The types in B_SH against HP while SH > 0.
    pub hp_bypass: f64,
    /// Every type against HP (after SH is gone).
    pub hp: f64,
    /// D^HP_t per type (E-5.24 values; `hp` is their sum): routing forms h_t from them for `dmg_by_type` of the
    /// adaptation state (05 E-5.23, E-5.25). Addition to engine.md §6 (CONTRACTS.md T02a).
    pub hp_by_type: DamageVec,
    /// g(instance) of 05 E-5.25: 1 for a weak-point hit, a DoT tick, an extra hit or a special instance (never
    /// gated), 0 for a slam or heavy-slam radial instance, 0.05 for every other instance. Replaces the flags
    /// `weak_point` and `tick`, which could not mark extra hits, special instances or slam radials (contract review
    /// ENG-9).
    pub gate_factor: f64,
}

impl LayeredHit {
    /// The routed form of one instance from its E-5.24 per-type values on the three layers
    /// ([`instance_on_layer_types`]): `og` = M_OG·Σ D^OG, `sh` = Σ D^SH (bypass types are 0 there), `hp_bypass` =
    /// Σ_{t ∈ B_SH} D^HP_t, `hp` = Σ D^HP_t. Addition (T07).
    pub fn from_types(
        og: &DamageVec,
        sh: &DamageVec,
        hp: &DamageVec,
        bypass: DamageTypeSet,
        m_og: f64,
        gate_factor: f64,
    ) -> Self {
        LayeredHit {
            og: m_og * og.iter().sum::<f64>(),
            sh: sh.iter().sum(),
            hp_bypass: bypass.iter_types().map(|t| hp[t.index()]).sum(),
            hp: hp.iter().sum(),
            hp_by_type: *hp,
            gate_factor,
        }
    }
}

/// Remaining pools of the layered target with the state routing keeps (05 §10, E-5.23, E-5.25; 08 §6.2 "pools
/// (layered passes): OG, SH, HP, gate_until, adaptation state, health-threshold flags").
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pools {
    /// Overguard left.
    pub og: f64,
    /// Shields left.
    pub sh: f64,
    /// Health left.
    pub hp: f64,
    /// End of the active shield gate τ̂ + 0.1 s on the µs grid (08 E-8.0a; the gate test `τ < gate_until` of E-5.25
    /// is an integer comparison); `None` when no gate runs (−∞ at the start of the pass).
    pub gate_until: Option<i64>,
    /// Adaptation state of Sentients and the Shadow Stalker (05 E-5.23; layered passes only).
    pub adaptation: AdaptationState,
    /// Health-threshold flags: bit k is set while HP/HP_max is below the k-th `StateVar::HealthBelow` threshold of
    /// the scenario's state-variable table, in table order (04 §4.3 `target_health_below(f)`: live in the layered
    /// pass only; 08 §6.2). Updated after each routed instance.
    pub health_below: u32,
}

/// Adaptation state (05 E-5.23): adapted types, health damage by type, gates crossed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AdaptationState {
    /// Adapted types `a[1..4]`, in adaptation order (`adapted[..n]`).
    pub adapted: [Option<DamageType>; 4],
    /// Number of adapted types.
    pub n: u8,
    /// Gates g = 0.25, 0.45, 0.65, 0.80 of HP_max lost, crossed once each (bit j = gate j).
    pub gates_crossed: u8,
    /// Health damage taken by type after all modifiers (`dmg_by_type[t]`); kept on every enemy as the per-type
    /// share of the routed damage (05 §17 "Per-type shares").
    pub dmg_by_type: DamageVec,
    /// Bit j: the removable part ρ_j of `adapted[j]` was reset by a Void proc (05 E-5.23; the Sentient 40 % part
    /// stays). Addition (T07, [`crate::enemy::dr::adaptation_reset`]); a field added to a frozen struct, so it is in
    /// the breaking-change request T07-R3 (no literal construction exists: the state is built by `Default` inside
    /// `Pools`).
    pub removed: u8,
}

/// What one routed instance did (ST-9).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RouteOut {
    /// Damage dealt per layer, indexed by `Layer::index` (the pool removed; overkill on HP is not counted).
    pub dealt: [f64; Layer::N],
    /// Overflow discarded (the instance that breaks OG, CD-08; and the shield overflow under D-049).
    pub discarded: f64,
    /// The instance started the shield gate.
    pub gate_started: bool,
    /// The instance killed the target (HP ≤ 0).
    pub killed: bool,
    /// The instance broke the overguard (05 E-5.25 "emit OG broken": a Magnetic break proc, 03 §13; also when OG
    /// lands exactly on 0 with nothing discarded). Addition, contract review ENG-9.
    pub og_broken: bool,
    /// The instance broke the shield (05 E-5.25 "emit SH broken", Z ≥ SH: a Magnetic break proc, 03 §13). Addition,
    /// contract review ENG-9.
    pub sh_broken: bool,
}

/// τ̂ = round_half_even(τ·10^6) µs (08 E-8.0a).
fn grid(t: f64) -> i64 {
    (t * TIME_GRID_PER_S).round_ties_even() as i64
}

/// ST-9 (05 E-5.25, CD-08): routes one instance at time `t` through OG → SH → HP on the enemy `en` (HP_max for the
/// thresholds and the adaptation gates, its adaptation kind and the Sentient per-instance cap of 05 E-5.23 under
/// T-28), updating the health-threshold flags of `pools` for the thresholds `thresholds` (the `StateVar::HealthBelow`
/// fractions of the scenario, in table order). `gate` = true applies the shield gate g' of E-5.25 (MC); false is the
/// EV TTK path of 05 §17 and 08 E-8.21 (g = g' = 1, fractional overflow). `t` is converted to the µs grid once
/// (08 E-8.0a) for the shield-gate test and `gate_until`. The parameters `en`, `thresholds` and `gate` are additions
/// (contract review ENG-9). T07.
///
/// While OG > 0 the instance only removes overguard (every type; the breaking overflow is discarded, CD-08). Else
/// the bypass types reach health ungated; with SH > 0 the shield absorbs Z = `dmg.sh`, and a breaking instance sends
/// the fraction `1 − SH/Z` of its non-bypass health damage on at g(instance) and opens the 0.1 s gate; with SH = 0
/// the non-bypass part is gated by g' while the gate is open. A Sentient caps the health one instance removes by
/// band (E-5.23); `dmg_by_type` accumulates every routed h_t; gates crossed adapt (E-5.23).
///
/// Register rows touched (engine.md §10, flag or not): D-048 when the shield gate opens or gates an instance (MC,
/// `gate`), D-049 when a breaking instance overflows the shield (the overguard overflow is discarded in both
/// programs).
pub fn route_layered(
    ctx: &StageCtx,
    dmg: &LayeredHit,
    pools: &mut Pools,
    t: f64,
    en: &ScaledEnemy,
    thresholds: &[f64],
    gate: bool,
) -> RouteOut {
    let mut out = RouteOut::default();
    let tau = grid(t);
    if pools.og > 0.0 {
        let z = dmg.og;
        if z >= pools.og {
            out.dealt[Layer::OG.index()] = pools.og;
            out.discarded = z - pools.og;
            pools.og = 0.0;
            out.og_broken = true;
        } else {
            pools.og -= z;
            out.dealt[Layer::OG.index()] = z;
        }
        return out;
    }
    let non_bypass_factor = if pools.sh > 0.0 {
        let z = dmg.sh;
        if z < pools.sh {
            pools.sh -= z;
            out.dealt[Layer::SH.index()] = z;
            0.0
        } else {
            let a_sh = pools.sh / z;
            if z > pools.sh {
                ctx.trace.touch_row("D-049");
            }
            out.dealt[Layer::SH.index()] = pools.sh;
            pools.sh = 0.0;
            out.sh_broken = true;
            if gate {
                ctx.trace.touch_row("D-048");
                pools.gate_until = Some(tau + grid(SHIELD_GATE_S));
                out.gate_started = true;
            }
            if ctx.compat.contains(CompatFlags::D049_LAYER_OVERFLOW) {
                out.discarded = z - out.dealt[Layer::SH.index()]; // D-049
                0.0
            } else {
                let g = if gate { dmg.gate_factor } else { 1.0 };
                g * (1.0 - a_sh)
            }
        }
    } else if gate && pools.gate_until.is_some_and(|u| tau < u) {
        ctx.trace.touch_row("D-048");
        dmg.gate_factor
    } else {
        1.0
    };
    let bypass = en.shield_bypass;
    let mut h: DamageVec = std::array::from_fn(|i| {
        let f = if bypass.has(DamageType::ALL[i]) {
            1.0
        } else {
            non_bypass_factor
        };
        dmg.hp_by_type[i] * f
    });
    let mut h_rt = dmg.hp_bypass + non_bypass_factor * (dmg.hp - dmg.hp_bypass);
    let hp_max = en.hp_max();
    let adaptation = adaptation_of(ctx.rules, en);
    if let Some(ad) = adaptation
        && hp_max > 0.0
        && let Some(cap) = adaptation_hit_cap(ad, pools.hp / hp_max)
    {
        let limit = cap * hp_max;
        if h_rt > limit {
            let f = limit / h_rt;
            for v in &mut h {
                *v *= f;
            }
            h_rt = limit;
        }
    }
    out.dealt[Layer::HP.index()] = h_rt.min(pools.hp.max(0.0));
    pools.hp -= h_rt;
    for (acc, v) in pools.adaptation.dmg_by_type.iter_mut().zip(&h) {
        *acc += v;
    }
    if hp_max > 0.0 {
        let frac = pools.hp / hp_max;
        if let Some(ad) = adaptation {
            adaptation_after_instance(ad, &mut pools.adaptation, 1.0 - frac);
        }
        for (k, thr) in thresholds.iter().enumerate().take(32) {
            if frac < *thr {
                pools.health_below |= 1 << k;
            } else {
                pools.health_below &= !(1 << k);
            }
        }
    }
    out.killed = pools.hp <= 0.0;
    out
}

// Exact comparisons are the contract of these vectors (binary32 bit for bit, 05 §24; exact data values).
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::enemy::armor::{ArmorStrips, effective_armor};
    use crate::enemy::scaling::tests::{custom, enemy, rules, setup};
    use crate::enemy::scaling::{scale_enemy, try_scale_enemy};
    use wfd_model::{EximusKind, Rules, Toggles};

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1.0)
    }

    fn vec(pairs: &[(DamageType, f64)]) -> DamageVec {
        let mut v = [0.0; N_DT];
        for (t, x) in pairs {
            v[t.index()] = *x;
        }
        v
    }

    fn scaled(r: &Rules, e: &wfd_model::Enemy, s: &wfd_model::EnemyInstance) -> ScaledEnemy {
        try_scale_enemy(
            &StageCtx::new(r, CompatFlags::empty()),
            e,
            s,
            &Toggles::default(),
        )
        .unwrap()
    }

    fn at(armor: f64) -> TargetStateView {
        TargetStateView {
            armor_eff: armor,
            ..TargetStateView::default()
        }
    }

    /// 00 §3.8 step 5: Braton Prime on a fresh L 100 Steel Path Lancer (A0 1355): per-type values non-crit and at
    /// crit tier 1, Σ 195.387510 and 859.915037.
    #[test]
    fn enemy_worked_example_step_5() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let lancer = enemy("grineer", "lancer");
        let mut s = setup(&lancer, 100);
        s.steel_path = true;
        let en = scaled(&r, &lancer, &s);
        // W(0) = Y·q_t·(1 + F): Y = 92.75, q = 2/32, 11/32, 19/32, 58/32, F = 0.55.
        let y = 35.0 * 2.65 * 1.55;
        let w0 = vec(&[
            (DamageType::IMP, y * 2.0 / 32.0),
            (DamageType::PUN, y * 11.0 / 32.0),
            (DamageType::SLA, y * 19.0 / 32.0),
            (DamageType::COR, y * 58.0 / 32.0),
        ]);
        let st = at(en.armor0);
        let d = instance_on_layer_types(&ctx, &w0, Layer::HP, &st, &en);
        let want = [
            (DamageType::IMP, 4.884688),
            (DamageType::PUN, 17.910522),
            (DamageType::SLA, 30.936356),
            (DamageType::COR, 141.655945),
        ];
        for (t, v) in want {
            assert!((d[t.index()] - v).abs() < 5e-7, "{t:?}: {}", d[t.index()]);
        }
        let sum = instance_on_layer(&ctx, &w0, Layer::HP, &st, &en);
        assert!((sum - 195.387510).abs() < 5e-6, "Σ {sum}");
        let cdm = 4.401074743270875;
        let w1 = w0.map(|x| x * cdm);
        let crit = [
            (DamageType::IMP, 21.497876),
            (DamageType::PUN, 78.825545),
            (DamageType::SLA, 136.153214),
            (DamageType::COR, 623.438402),
        ];
        let d1 = instance_on_layer_types(&ctx, &w1, Layer::HP, &st, &en);
        for (t, v) in crit {
            assert!((d1[t.index()] - v).abs() < 5e-6, "{t:?}: {}", d1[t.index()]);
        }
        assert!((instance_on_layer(&ctx, &w1, Layer::HP, &st, &en) - 859.915037).abs() < 5e-6);
        // Step 9: 10 Corrosive stacks: A_eff 271, Σ 385.392284.
        let a = effective_armor(en.armor0, &ArmorStrips::default(), 0.0, 10);
        assert!(close(a, 271.0));
        assert!((instance_on_layer(&ctx, &w0, Layer::HP, &at(a), &en) - 385.392284).abs() < 5e-6);
        // Step 7: Xata's Whisper Void on armored health: 162.945809 → 59.055875.
        let xh = vec(&[(DamageType::VOI, 162.945809)]);
        assert!((instance_on_layer(&ctx, &xh, Layer::HP, &st, &en) - 59.055875).abs() < 5e-6);
    }

    /// TV-05-11: Kuva Grineer health (a) and overguard (b); Corpus shield with Toxin bypass (c).
    #[test]
    fn enemy_tv_05_11_faction_modifiers_and_overguard() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let kuva = enemy("grineer", "kuva_trokarian");
        let en = scaled(&r, &kuva, &setup(&kuva, 20));
        let w = vec(&[
            (DamageType::HEA, 100.0),
            (DamageType::COR, 100.0),
            (DamageType::IMP, 100.0),
        ]);
        assert_eq!(instance_on_layer(&ctx, &w, Layer::HP, &at(0.0), &en), 350.0);
        assert_eq!(instance_on_layer(&ctx, &w, Layer::OG, &at(0.0), &en), 300.0);
        let w = vec(&[
            (DamageType::VOI, 100.0),
            (DamageType::COR, 100.0),
            (DamageType::IMP, 100.0),
        ]);
        assert_eq!(instance_on_layer(&ctx, &w, Layer::OG, &at(0.0), &en), 350.0);
        let crew = enemy("corpus", "elite_crewman");
        let en = scaled(&r, &crew, &setup(&crew, 1));
        let w = vec(&[
            (DamageType::PUN, 800.0),
            (DamageType::IMP, 400.0),
            (DamageType::TOX, 200.0),
        ]);
        assert_eq!(
            instance_on_layer(&ctx, &w, Layer::SH, &at(0.0), &en),
            1600.0
        );
        let hp = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        let hit =
            LayeredHit::from_types(&[0.0; N_DT], &[0.0; N_DT], &hp, en.shield_bypass, 1.0, 0.05);
        assert_eq!(hit.hp_bypass, 200.0);
    }

    /// TV-05-12: the per-type minimum of 1, only after armor and never after other DR; none without armor or in the
    /// `health` view.
    #[test]
    fn enemy_tv_05_12_minimum_of_one() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = enemy("orokin", "corrupted_heavy_gunner");
        let en = scaled(&r, &e, &setup(&e, 8));
        let w = vec(&[
            (DamageType::IMP, 2.0),
            (DamageType::PUN, 5.0),
            (DamageType::SLA, 3.0),
        ]);
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &at(2700.0), &en);
        assert_eq!(
            (
                d[DamageType::IMP.index()],
                d[DamageType::PUN.index()],
                d[DamageType::SLA.index()]
            ),
            (1.0, 1.0, 1.0)
        );
        e.innate_dr = [0.0, 0.0, 0.5];
        let en_dr = scaled(&r, &e, &setup(&e, 8));
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &at(2700.0), &en_dr);
        assert_eq!(d[DamageType::IMP.index()], 0.5);
        assert_eq!(d.iter().sum::<f64>(), 1.5);
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        assert_eq!(d.iter().sum::<f64>(), 2.0 + 7.5 + 3.0);
        let health_view = HitTerms::default().health_view();
        assert_eq!(
            instance_on_layer_with(&ctx, &w, Layer::HP, &at(2700.0), &health_view, &en),
            12.5
        );
        // A type quantized to 0 gets no floor (EC-05-75).
        assert_eq!(
            instance_on_layer_types(&ctx, &w, Layer::HP, &at(2700.0), &en)[DamageType::HEA.index()],
            0.0
        );
    }

    /// TV-05-13: the full health chain (Viral 10, Molecular Prime, innate DR 0.2) and the vulnerability group.
    #[test]
    fn enemy_tv_05_13_full_health_chain() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = enemy("grineer", "lancer");
        e.innate_dr = [0.0, 0.0, 0.2];
        let en = scaled(&r, &e, &setup(&e, 1));
        let mut st = at(540.0);
        st.stacks[StatusType::VIR.index()] = 10;
        st.vuln = [[2.0; N_DT]; Layer::N];
        let w = vec(&[(DamageType::IMP, 100.0), (DamageType::SLA, 50.0)]);
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &st, &en);
        assert!(close(d[DamageType::IMP.index()], 761.8223991637983 * 0.8));
        assert!(close(d[DamageType::SLA.index()], 253.9407997212661 * 0.8));
        assert!(close(d.iter().sum::<f64>(), 812.6105591080516));
        let en = scaled(&r, &enemy("grineer", "lancer"), &setup(&e, 1));
        let mut st = at(0.0);
        st.vuln[Layer::HP.index()] = [2.0 * 1.75; N_DT];
        st.vuln[Layer::OG.index()] = [2.0; N_DT];
        let w = vec(&[(DamageType::IMP, 100.0)]);
        assert!(close(
            instance_on_layer(&ctx, &w, Layer::HP, &st, &en),
            525.0
        ));
        assert_eq!(instance_on_layer(&ctx, &w, Layer::OG, &st, &en), 200.0);
    }

    /// TV-05-23 (b): damage immunity (type_res = 1) gives 0 without a floor; TV-05-26 and TV-05-39: class and
    /// status DR, T-28 off.
    #[test]
    fn enemy_tv_05_23_26_39_resistance_and_class_dr() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut dj = custom(1000.0, 0.0, 200.0, 1);
        dj.scaling = 2;
        dj.damage_faction = Some(wfd_model::FactionId(3)); // infested
        let mut res = [0.0; N_DT];
        res[DamageType::TOX.index()] = 1.0;
        res[DamageType::VIR.index()] = 1.0;
        dj.resist = Some(res);
        dj.innate_dr = [0.0, 0.0, 0.2];
        let en = scaled(&r, &dj, &setup(&dj, 1));
        let w = vec(&[(DamageType::TOX, 100.0), (DamageType::HEA, 100.0)]);
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &at(200.0), &en);
        assert_eq!(d[DamageType::TOX.index()], 0.0);
        assert!(close(d[DamageType::HEA.index()], 90.60612308660187));
        // Juggernaut: innate 0.9, radial_or_melee 0.5; health damage after armor 1000.
        let mut jugg = custom(1000.0, 0.0, 0.0, 1);
        jugg.innate_dr = [0.0, 0.0, 0.9];
        jugg.dr_class.radial_or_melee = 0.5;
        jugg.damage_faction = Some(wfd_model::FactionId(5)); // murmur: neutral to IMP
        let en = scaled(&r, &jugg, &setup(&jugg, 1));
        let w = vec(&[(DamageType::IMP, 1000.0)]);
        let class = |radial, melee| InstanceClass {
            radial,
            melee,
            tick: false,
            ms_att: 1.0,
        };
        let hit = |c: InstanceClass, status: bool| TargetStateView {
            class: c,
            status_instance: status,
            ..at(0.0)
        };
        let v =
            |st: &TargetStateView, en: &ScaledEnemy| instance_on_layer(&ctx, &w, Layer::HP, st, en);
        assert!(close(v(&hit(class(false, Some(true)), false), &en), 50.0));
        assert!(close(v(&hit(class(true, Some(false)), false), &en), 50.0));
        assert!(close(v(&hit(class(false, Some(false)), false), &en), 100.0));
        let tick = |melee| TargetStateView {
            class: InstanceClass {
                tick: true,
                ..class(false, Some(melee))
            },
            status_instance: true,
            ..at(0.0)
        };
        assert!(close(v(&tick(true), &en), 50.0));
        assert!(close(v(&tick(false), &en), 100.0));
        // A special instance (Magnetic break proc) has no class DR.
        assert!(close(v(&hit(class(true, None), true), &en), 100.0));
        // Archon: innate 0.2, status_dr 0.5.
        let mut archon = custom(1000.0, 0.0, 0.0, 1);
        archon.damage_faction = Some(wfd_model::FactionId(5));
        archon.innate_dr = [0.0, 0.2, 0.2];
        archon.status_dr = 0.5;
        let en_a = scaled(&r, &archon, &setup(&archon, 1));
        assert!(close(
            v(&hit(class(false, Some(false)), false), &en_a),
            800.0
        ));
        assert!(close(v(&tick(false), &en_a), 400.0));
        // Entropic Eximus: a Toxin tick of 1000 from a rifle → 100, from a melee hit → 1000.
        let plain = custom(1000.0, 0.0, 0.0, 1);
        let mut s = setup(&plain, 1);
        s.eximus = true;
        s.eximus_kind = EximusKind::Entropic;
        let en_e = scaled(&r, &plain, &s);
        let wt = vec(&[(DamageType::TOX, 1000.0)]);
        let ve = |st: &TargetStateView| instance_on_layer(&ctx, &wt, Layer::HP, st, &en_e);
        assert!(close(ve(&tick(false)), 100.0));
        assert!(close(ve(&tick(true)), 1000.0));
        // T-28 off: every value above is 1000.
        let off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        for (e, s) in [(&jugg, setup(&jugg, 1)), (&archon, setup(&archon, 1))] {
            let en = scale_enemy(&ctx, e, &s, &off);
            for st in [
                hit(class(false, Some(true)), false),
                tick(false),
                tick(true),
            ] {
                assert!(close(v(&st, &en), 1000.0));
            }
        }
        let en = scale_enemy(&ctx, &plain, &s, &off);
        assert!(close(
            instance_on_layer(&ctx, &wt, Layer::HP, &tick(false), &en),
            1000.0
        ));
    }

    /// TV-05-15, TV-05-29, TV-05-39: attenuation on the layer sum, MS_att, T-28 off.
    #[test]
    fn enemy_tv_05_29_attenuation_multi_type() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = enemy("infestation", "hemocyte");
        e.health = 2_000_000.0;
        e.armor = 0.0;
        e.damage_faction = Some(wfd_model::FactionId(5)); // neutral to IMP and HEA
        let en = scaled(&r, &e, &setup(&e, 1));
        assert_eq!(en.hp_max(), 2_000_000.0);
        let w = vec(&[(DamageType::IMP, 30000.0), (DamageType::HEA, 10000.0)]);
        let mut st = at(0.0);
        st.class.ms_att = 2.0;
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &st, &en);
        assert!(close(d[DamageType::IMP.index()], 16666.666666666664));
        assert!(close(d[DamageType::HEA.index()], 5555.555555555556));
        st.class.ms_att = 1.0;
        let d = instance_on_layer_types(&ctx, &w, Layer::HP, &st, &en);
        assert!(close(d.iter().sum::<f64>(), 28571.428571428572));
        assert!(close(d[DamageType::IMP.index()], 21428.57142857143));
        assert_eq!(
            instance_on_layer(&ctx, &[0.0; N_DT], Layer::HP, &st, &en),
            0.0
        );
        // No attenuation on OG or on SH (layers {HP}).
        assert_eq!(instance_on_layer(&ctx, &w, Layer::OG, &st, &en), 40000.0);
        // TV-05-39: T-28 off.
        let off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        let en = scale_enemy(&ctx, &e, &setup(&e, 1), &off);
        assert_eq!(instance_on_layer(&ctx, &w, Layer::HP, &st, &en), 40000.0);
    }

    /// TV-05-25: Toxin-blocking shields (Treasurer `nullify`, Hound-type `absorb`).
    #[test]
    fn enemy_tv_05_25_toxin_blocking_shields() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut t = enemy("corpus", "elite_crewman");
        t.flags = EnemyFlags::TOXIN_NULLIFY;
        t.innate_dr = [0.0, 0.99, 0.98];
        let en = scaled(&r, &t, &setup(&t, 1));
        let w = vec(&[
            (DamageType::TOX, 200.0),
            (DamageType::TRU, 100.0),
            (DamageType::IMP, 300.0),
        ]);
        let sh = instance_on_layer_types(&ctx, &w, Layer::SH, &at(0.0), &en);
        assert!(close(sh.iter().sum::<f64>(), 6.0));
        let hp = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        let hit = LayeredHit::from_types(&[0.0; N_DT], &sh, &hp, en.shield_bypass, 1.0, 0.05);
        let mut pools = en.layered_pools(0.0, 0.0);
        let hp0 = pools.hp;
        route_layered(&ctx, &hit, &mut pools, 0.0, &en, &[], true);
        assert_eq!(pools.hp, hp0);
        let tox_tick = TargetStateView {
            class: InstanceClass {
                tick: true,
                ..InstanceClass::default()
            },
            status_instance: true,
            shield_up: true,
            ..at(0.0)
        };
        let wt = vec(&[(DamageType::TOX, 100.0)]);
        assert_eq!(instance_on_layer(&ctx, &wt, Layer::SH, &tox_tick, &en), 0.0);
        assert_eq!(instance_on_layer(&ctx, &wt, Layer::HP, &tox_tick, &en), 0.0);
        // The views (`shield_up` false): on the shield layer the shield is up by definition, so the tick still deals
        // 0; the `health` and `armor` views assume the shield gone (05 §18): 100·0.02 = 2.
        let view_tick = TargetStateView {
            shield_up: false,
            ..tox_tick
        };
        assert_eq!(
            instance_on_layer(&ctx, &wt, Layer::SH, &view_tick, &en),
            0.0
        );
        assert!(close(
            instance_on_layer(&ctx, &wt, Layer::HP, &view_tick, &en),
            2.0
        ));
        // A direct Toxin hit is absorbed by the shield like any other type: 100·0.01.
        assert!(close(
            instance_on_layer(&ctx, &wt, Layer::SH, &at(0.0), &en),
            1.0
        ));
        let mut a = enemy("corpus", "elite_crewman");
        a.flags = EnemyFlags::TOXIN_BLOCKED;
        a.damage_faction = Some(wfd_model::FactionId(5));
        let en = scaled(&r, &a, &setup(&a, 1));
        assert_eq!(instance_on_layer(&ctx, &w, Layer::SH, &at(0.0), &en), 500.0);
        let hp = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        let hit =
            LayeredHit::from_types(&[0.0; N_DT], &[0.0; N_DT], &hp, en.shield_bypass, 1.0, 0.05);
        assert_eq!(hit.hp_bypass, 100.0);
    }

    /// TV-05-40 and E-5.26: shields that weapons cannot damage; the Profit-Taker's displayed type.
    #[test]
    fn enemy_tv_05_40_shield_weapon_immune() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = enemy("corpus", "elite_crewman");
        e.flags = EnemyFlags::SHIELD_WEAPON_IMMUNE;
        let en = scaled(&r, &e, &setup(&e, 1));
        let w = vec(&[
            (DamageType::MAG, 100.0),
            (DamageType::IMP, 100.0),
            (DamageType::TOX, 50.0),
        ]);
        assert_eq!(instance_on_layer(&ctx, &w, Layer::SH, &at(0.0), &en), 0.0);
        e.flags = EnemyFlags::SHIELD_DISPLAYED_TYPE;
        let mut s = setup(&e, 1);
        assert_eq!(
            instance_on_layer(&ctx, &w, Layer::SH, &at(0.0), &scaled(&r, &e, &s)),
            0.0
        );
        s.pt_shield_type = Some(DamageType::MAG);
        assert_eq!(
            instance_on_layer(&ctx, &w, Layer::SH, &at(0.0), &scaled(&r, &e, &s)),
            150.0
        );
    }

    /// TV-05-42: a `non_body` part: φ' = 1 and no armor; TV-05-43: the Guardian aura on health only, kept with T-28
    /// off, never on a boss.
    #[test]
    fn enemy_tv_05_42_43_non_body_and_guardian_aura() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let lancer = enemy("grineer", "lancer");
        let en = scaled(&r, &lancer, &setup(&lancer, 1));
        let w = vec(&[(DamageType::IMP, 100.0), (DamageType::HEA, 100.0)]);
        let non_body = HitTerms {
            no_faction_mod: true,
            no_armor: true,
            ..HitTerms::default()
        };
        assert_eq!(
            instance_on_layer_with(&ctx, &w, Layer::HP, &at(1000.0), &non_body, &en),
            200.0
        );
        let w = vec(&[
            (DamageType::IMP, 100.0),
            (DamageType::HEA, 100.0),
            (DamageType::COR, 100.0),
            (DamageType::VOI, 100.0),
            (DamageType::TOX, 100.0),
        ]);
        assert_eq!(instance_on_layer(&ctx, &w, Layer::HP, &at(0.0), &en), 600.0);
        let mut s = setup(&lancer, 1);
        s.aura_guardian = true;
        let en_g = scaled(&r, &lancer, &s);
        assert!(close(
            instance_on_layer(&ctx, &w, Layer::HP, &at(0.0), &en_g),
            60.0
        ));
        assert_eq!(
            instance_on_layer(&ctx, &w, Layer::OG, &at(0.0), &en_g),
            550.0
        );
        let off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        let en_off = scale_enemy(&ctx, &lancer, &s, &off);
        assert!(close(
            instance_on_layer(&ctx, &w, Layer::HP, &at(0.0), &en_off),
            60.0
        ));
        let mut boss = lancer.clone();
        boss.flags = EnemyFlags::BOSS;
        assert_eq!(
            instance_on_layer(&ctx, &w, Layer::HP, &at(0.0), &scaled(&r, &boss, &s)),
            600.0
        );
    }

    /// TV-05-42: Symbilyst (Sentient φ_COL = φ_RAD = 1.5, innate_dr[HP] 0.15, A_eff 0): a body hit after the 02
    /// part factor 0.55 gives 140.25; `part(Shield)` (`non_body`: φ' = 1, no armor) gives 170.
    #[test]
    fn enemy_tv_05_42_symbilyst() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = custom(1000.0, 0.0, 0.0, 1);
        let mut phi = [1.0; N_DT];
        phi[DamageType::COL.index()] = 1.5;
        phi[DamageType::RAD.index()] = 1.5;
        phi[DamageType::COR.index()] = 0.5;
        e.type_mod_override = Some(phi);
        e.innate_dr = [0.0, 0.15, 0.15];
        let en = scaled(&r, &e, &setup(&e, 1));
        let body = vec(&[(DamageType::COL, 55.0), (DamageType::RAD, 55.0)]);
        assert!(close(
            instance_on_layer(&ctx, &body, Layer::HP, &at(0.0), &en),
            140.25
        ));
        let shield = vec(&[(DamageType::COL, 100.0), (DamageType::RAD, 100.0)]);
        let non_body = HitTerms {
            no_faction_mod: true,
            no_armor: true,
            ..HitTerms::default()
        };
        assert!(close(
            instance_on_layer_with(&ctx, &shield, Layer::HP, &at(0.0), &non_body, &en),
            170.0
        ));
    }

    /// TV-05-38: on an `ability_debuff_immune = all` target the ability strips are dropped at lowering (05 §13.1,
    /// contract review M-3: Terrify contributes nothing) and T-07 is gated here, so Terrify + one Corrosive
    /// Projection leave Σ_add = 0.18 (A_eff = 0.82·A); on a Lancer Σ_add = 0.78.
    #[test]
    fn enemy_tv_05_38_ability_debuff_immunity() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut eidolon = custom(1000.0, 0.0, 500.0, 1);
        eidolon.flags = EnemyFlags::ABILITY_DEBUFF_IMMUNE;
        let en = scaled(&r, &eidolon, &setup(&eidolon, 1));
        let lowered = ArmorStrips {
            aura: 0.18,
            toggle: 0.4,
            ..ArmorStrips::default()
        };
        let st = en.target_strips(&ctx, &lowered, 0.0, false);
        assert!(close(st.sum_add(), 0.18));
        assert!(close(effective_armor(500.0, &st, 0.0, 0), 0.82 * 500.0));
        let lancer = enemy("grineer", "lancer");
        let en = scaled(&r, &lancer, &setup(&lancer, 1));
        let own = ArmorStrips {
            ability: 0.60,
            aura: 0.18,
            ..ArmorStrips::default()
        };
        assert!(close(
            en.target_strips(&ctx, &own, 0.0, false).sum_add(),
            0.78
        ));
    }

    /// TV-05-14 and TV-05-37: shield break, fractional overflow, the gate, and an exact break.
    #[test]
    fn enemy_tv_05_14_37_shield_break_and_gate() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let crew = enemy("corpus", "elite_crewman");
        let en = scaled(&r, &crew, &setup(&crew, 1));
        let w = vec(&[
            (DamageType::IMP, 400.0),
            (DamageType::PUN, 800.0),
            (DamageType::TOX, 200.0),
        ]);
        let sh = instance_on_layer_types(&ctx, &w, Layer::SH, &at(0.0), &en);
        let hp = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        let route = |g: f64, gate: bool| {
            let hit = LayeredHit::from_types(&[0.0; N_DT], &sh, &hp, en.shield_bypass, 1.0, g);
            let mut p = Pools {
                sh: 1000.0,
                hp: 5000.0,
                ..Pools::default()
            };
            let out = route_layered(&ctx, &hit, &mut p, 1.0, &en, &[], gate);
            (p, out)
        };
        let (p, out) = route(0.05, true);
        assert!(close(p.hp, 4770.0), "{}", p.hp);
        assert_eq!(p.sh, 0.0);
        assert!(out.sh_broken && out.gate_started);
        assert_eq!(p.gate_until, Some(1_100_000));
        assert!(close(route(1.0, true).0.hp, 4200.0));
        // EV TTK: no gate.
        let (p, out) = route(0.05, false);
        assert!(close(p.hp, 4200.0));
        assert!(!out.gate_started);
        // A second body instance 0.05 s later (Σ D^HP 1000, no Toxin): −50; a Slash tick in the gate: full.
        let (mut p, _) = route(0.05, true);
        let second = LayeredHit {
            hp: 1000.0,
            hp_by_type: vec(&[(DamageType::IMP, 1000.0)]),
            gate_factor: 0.05,
            ..LayeredHit::default()
        };
        route_layered(&ctx, &second, &mut p, 1.05, &en, &[], true);
        assert!(close(p.hp, 4720.0));
        let tick = LayeredHit {
            gate_factor: 1.0,
            ..second
        };
        route_layered(&ctx, &tick, &mut p, 1.06, &en, &[], true);
        assert!(close(p.hp, 3720.0));
        // After the gate closes (τ ≥ 1.1 s) an ordinary hit lands in full.
        route_layered(&ctx, &second, &mut p, 1.1, &en, &[], true);
        assert!(close(p.hp, 2720.0));
        // TV-05-37: Z = SH exactly is a break with no overflow.
        let exact = vec(&[(DamageType::IMP, 400.0), (DamageType::PUN, 800.0)]);
        let sh = instance_on_layer_types(&ctx, &exact, Layer::SH, &at(0.0), &en);
        let hp = instance_on_layer_types(&ctx, &exact, Layer::HP, &at(0.0), &en);
        let hit = LayeredHit::from_types(&[0.0; N_DT], &sh, &hp, en.shield_bypass, 1.0, 0.05);
        let mut p = Pools {
            sh: 1600.0,
            hp: 5000.0,
            ..Pools::default()
        };
        let out = route_layered(&ctx, &hit, &mut p, 0.0, &en, &[], true);
        assert!(out.sh_broken && out.gate_started);
        assert_eq!((p.sh, p.hp), (0.0, 5000.0));
    }

    /// TV-05-24: an overguard break discards the overflow; ticks remove overguard (Toxin does not bypass it).
    #[test]
    fn enemy_tv_05_24_overguard_break() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let e = custom(5000.0, 0.0, 0.0, 1);
        let mut s = setup(&e, 1);
        s.eximus = true;
        let en = scaled(&r, &e, &s);
        let w = vec(&[
            (DamageType::IMP, 800.0),
            (DamageType::TOX, 400.0),
            (DamageType::VOI, 200.0),
        ]);
        let og = instance_on_layer_types(&ctx, &w, Layer::OG, &at(0.0), &en);
        let hp = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        let hit = LayeredHit::from_types(&og, &[0.0; N_DT], &hp, en.shield_bypass, 1.0, 0.05);
        assert_eq!(hit.og, 1500.0);
        let mut p = Pools {
            og: 1000.0,
            hp: 5000.0,
            ..Pools::default()
        };
        let out = route_layered(&ctx, &hit, &mut p, 0.0, &en, &[], true);
        assert!(out.og_broken);
        assert_eq!((p.og, p.hp, out.discarded), (0.0, 5000.0, 500.0));
        let mut p = Pools {
            og: 1000.0,
            hp: 5000.0,
            ..Pools::default()
        };
        for t in [DamageType::SLA, DamageType::TOX] {
            let og = instance_on_layer_types(&ctx, &vec(&[(t, 100.0)]), Layer::OG, &at(0.0), &en);
            let tick =
                LayeredHit::from_types(&og, &[0.0; N_DT], &[0.0; N_DT], en.shield_bypass, 1.0, 1.0);
            route_layered(&ctx, &tick, &mut p, 0.0, &en, &[], true);
        }
        assert_eq!((p.og, p.hp), (800.0, 5000.0));
    }

    /// TV-05-31: Sentient gate crossing and the per-instance cap in the layered pass (T-28 on).
    #[test]
    fn enemy_tv_05_31_sentient_layered() {
        let mut r = rules();
        r.special_dr.push(wfd_model::SpecialDrDef {
            id: "sentient_adaptation".into(),
            attenuation: None,
            dps_dr: None,
            adaptation: Some(wfd_model::Adaptation {
                kind: wfd_model::AdaptationKind::Sentient,
                res: vec![0.90, 0.80, 0.75, 0.70],
                params: [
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
                .collect(),
            }),
            sources: Vec::new(),
        });
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = custom(100_000.0, 0.0, 0.0, 1);
        e.damage_faction = Some(wfd_model::FactionId(5));
        e.special_dr = Some((r.special_dr.len() - 1) as u16);
        let en = scaled(&r, &e, &setup(&e, 1));
        assert!(
            en.ext
                .notes
                .contains(crate::enemy::dr::EnemyNotes::ADAPTATION)
        );
        let cold = vec(&[(DamageType::COL, 5000.0)]);
        let mut p = en.layered_pools(0.0, 0.0);
        p.hp = 76_000.0;
        let st = at(0.0);
        let hit = |p: &Pools| {
            let mut s = st;
            let ad = crate::enemy::dr::adaptation_of(&r, &en).unwrap();
            s.adapt_res = crate::enemy::dr::adapt_res(ad, &p.adaptation);
            let hp = instance_on_layer_types(&ctx, &cold, Layer::HP, &s, &en);
            LayeredHit::from_types(&[0.0; N_DT], &[0.0; N_DT], &hp, en.shield_bypass, 1.0, 1.0)
        };
        let h = hit(&p);
        route_layered(&ctx, &h, &mut p, 0.0, &en, &[0.5], true);
        assert_eq!(p.hp, 71_000.0);
        assert_eq!(p.adaptation.adapted[0], Some(DamageType::COL));
        let h = hit(&p);
        assert!(close(h.hp, 300.0));
        route_layered(&ctx, &h, &mut p, 0.1, &en, &[0.5], true);
        assert!(close(p.hp, 70_700.0));
        assert_eq!(p.health_below, 0);
        // At full health an instance of 40000 removes 25000.
        let mut p = en.layered_pools(0.0, 0.0);
        let big = LayeredHit {
            hp: 40000.0,
            hp_by_type: vec(&[(DamageType::IMP, 40000.0)]),
            gate_factor: 1.0,
            ..LayeredHit::default()
        };
        let out = route_layered(&ctx, &big, &mut p, 0.0, &en, &[0.8], true);
        assert_eq!(p.hp, 75_000.0);
        assert_eq!(out.dealt[Layer::HP.index()], 25_000.0);
        assert_eq!(p.adaptation.dmg_by_type[DamageType::IMP.index()], 25_000.0);
        assert_eq!(p.health_below, 1, "below 0.8 of HP_max");
        // T-28 off: no cap.
        let off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        let en = scale_enemy(&ctx, &e, &setup(&e, 1), &off);
        let mut p = en.layered_pools(0.0, 0.0);
        route_layered(&ctx, &big, &mut p, 0.0, &en, &[], true);
        assert_eq!(p.hp, 60_000.0);
    }

    /// A kill and the threshold bits.
    #[test]
    fn enemy_route_kill() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let e = custom(100.0, 0.0, 0.0, 1);
        let en = scaled(&r, &e, &setup(&e, 1));
        let mut p = en.layered_pools(0.0, 0.0);
        let hit = LayeredHit {
            hp: 100.0,
            hp_by_type: vec(&[(DamageType::IMP, 100.0)]),
            gate_factor: 1.0,
            ..LayeredHit::default()
        };
        let out = route_layered(&ctx, &hit, &mut p, 0.0, &en, &[0.5, 0.1], true);
        assert!(out.killed);
        assert_eq!(p.health_below, 0b11);
        // EC-05-39, 05 §17: a Toxin instance kills with the shield up and leaves the shield untouched.
        let crew = enemy("corpus", "elite_crewman");
        let en = scaled(&r, &crew, &setup(&crew, 1));
        let w = vec(&[(DamageType::TOX, 500.0)]);
        let sh = instance_on_layer_types(&ctx, &w, Layer::SH, &at(0.0), &en);
        let hp = instance_on_layer_types(&ctx, &w, Layer::HP, &at(0.0), &en);
        assert_eq!(sh.iter().sum::<f64>(), 0.0);
        let hit = LayeredHit::from_types(&[0.0; N_DT], &sh, &hp, en.shield_bypass, 1.0, 0.05);
        let mut p = Pools {
            sh: 300.0,
            hp: 400.0,
            ..Pools::default()
        };
        let out = route_layered(&ctx, &hit, &mut p, 0.0, &en, &[], true);
        assert!(out.killed && !out.sh_broken && !out.gate_started);
        assert_eq!(p.sh, 300.0);
        assert!(p.hp <= 0.0);
    }

    /// engine.md §10, 08 §11.4: the per-instance rows are recorded when their code path runs, flag or not: D-038 a
    /// tick on a layer with innate DR, D-039 a tick on the shield, D-040 a tick on armored health, D-048 the shield
    /// gate (MC), D-049 a breaking instance's shield overflow; a direct hit on unarmored health touches none.
    #[test]
    fn enemy_touched_rows_per_instance() {
        use crate::enemy::scaling::tests::Rows;
        let r = rules();
        let mut crew = enemy("corpus", "elite_crewman");
        crew.innate_dr = [0.0, 0.5, 0.5];
        let en = scaled(&r, &crew, &setup(&crew, 1));
        let w = vec(&[(DamageType::HEA, 100.0)]);
        for f in [CompatFlags::empty(), CompatFlags::INSPIRATION] {
            let rows = Rows::default();
            let ctx = StageCtx::traced(&r, f, &rows);
            instance_on_layer(&ctx, &w, Layer::HP, &at(0.0), &en);
            assert!(rows.sorted().is_empty());
            instance_on_layer(&ctx, &w, Layer::SH, &tick_on(0.0, true), &en);
            instance_on_layer(&ctx, &w, Layer::HP, &tick_on(500.0, false), &en);
            assert_eq!(rows.sorted(), vec!["D-038", "D-039", "D-040"]);
            let rows = Rows::default();
            let ctx = StageCtx::traced(&r, f, &rows);
            let hit = LayeredHit {
                sh: 1600.0,
                hp: 1600.0,
                hp_by_type: vec(&[(DamageType::IMP, 1600.0)]),
                gate_factor: 0.05,
                ..LayeredHit::default()
            };
            let mut p = Pools {
                sh: 1000.0,
                hp: 5000.0,
                ..Pools::default()
            };
            route_layered(&ctx, &hit, &mut p, 0.0, &en, &[], false);
            assert_eq!(rows.sorted(), vec!["D-049"], "EV TTK: no gate");
            let mut p = Pools {
                sh: 1000.0,
                hp: 5000.0,
                ..Pools::default()
            };
            route_layered(&ctx, &hit, &mut p, 0.0, &en, &[], true);
            assert_eq!(rows.sorted(), vec!["D-048", "D-049"]);
        }
    }

    // ---- compatibility flags of 05 read by the per-layer stage and routing ----

    /// The flags `instance_on_layer_types` and `route_layered` read.
    fn read() -> CompatFlags {
        CompatFlags::D038_INNATE_DR_DOT
            | CompatFlags::D039_DOT_SHIELDS
            | CompatFlags::D040_ARMOR_LAYER_DOT_FACTION
            | CompatFlags::D503_MINIMUM_1_PER_TYPE
            | CompatFlags::D049_LAYER_OVERFLOW
    }

    /// Every other flag leaves `instance_on_layer_types` unchanged for (w, layer, st).
    fn others_unchanged(
        r: &Rules,
        w: &DamageVec,
        layer: Layer,
        st: &TargetStateView,
        en: &ScaledEnemy,
    ) {
        let base =
            instance_on_layer_types(&StageCtx::new(r, CompatFlags::empty()), w, layer, st, en);
        for f in (CompatFlags::INSPIRATION - read()).iter() {
            assert_eq!(
                instance_on_layer_types(&StageCtx::new(r, f), w, layer, st, en),
                base,
                "{f:?} changed {layer:?}"
            );
        }
    }

    fn tick_on(armor: f64, shield_up: bool) -> TargetStateView {
        TargetStateView {
            class: InstanceClass {
                tick: true,
                ..TargetStateView::default().class
            },
            status_instance: true,
            shield_up,
            ..at(armor)
        }
    }

    /// D-038: innate DR squared on ticks, cubed on the armor layer.
    #[test]
    fn enemy_compat_d038_innate_dr_on_dot() {
        let r = rules();
        let mut e = enemy("grineer", "lancer");
        e.innate_dr = [0.0, 0.5, 0.5];
        e.damage_faction = Some(wfd_model::FactionId(5));
        let en = scaled(&r, &e, &setup(&e, 1));
        let f = CompatFlags::D038_INNATE_DR_DOT;
        let w = vec(&[(DamageType::TOX, 1000.0)]);
        let game = StageCtx::new(&r, CompatFlags::empty());
        let compat = StageCtx::new(&r, f);
        assert_eq!(
            instance_on_layer(&game, &w, Layer::HP, &tick_on(0.0, false), &en),
            500.0
        );
        assert_eq!(
            instance_on_layer(&compat, &w, Layer::HP, &tick_on(0.0, false), &en),
            250.0
        );
        let m = 1.0 - armor_dr(1000.0);
        let got = instance_on_layer(&compat, &w, Layer::HP, &tick_on(1000.0, false), &en);
        assert!(close(got, 1000.0 * m * 0.125));
        // A direct hit is unchanged.
        let direct = at(0.0);
        assert_eq!(
            instance_on_layer(&compat, &w, Layer::HP, &direct, &en),
            500.0
        );
        others_unchanged(&r, &w, Layer::HP, &tick_on(1000.0, false), &en);
    }

    /// D-039: ticks ×3 on the shield layer.
    #[test]
    fn enemy_compat_d039_dot_on_shields() {
        let r = rules();
        let mut e = enemy("corpus", "elite_crewman");
        e.damage_faction = Some(wfd_model::FactionId(5));
        let en = scaled(&r, &e, &setup(&e, 1));
        let w = vec(&[(DamageType::HEA, 100.0)]);
        let st = tick_on(0.0, true);
        let game = StageCtx::new(&r, CompatFlags::empty());
        let compat = StageCtx::new(&r, CompatFlags::D039_DOT_SHIELDS);
        assert_eq!(instance_on_layer(&game, &w, Layer::SH, &st, &en), 100.0);
        assert_eq!(instance_on_layer(&compat, &w, Layer::SH, &st, &en), 300.0);
        assert_eq!(
            instance_on_layer(&compat, &w, Layer::SH, &at(0.0), &en),
            100.0
        );
        others_unchanged(&r, &w, Layer::SH, &st, &en);
    }

    /// D-040: the type modifier twice on armored-health ticks.
    #[test]
    fn enemy_compat_d040_armor_layer_dot_faction() {
        let r = rules();
        let e = enemy("grineer", "lancer");
        let en = scaled(&r, &e, &setup(&e, 1));
        let w = vec(&[(DamageType::COR, 100.0)]);
        let st = tick_on(1000.0, false);
        let m = 1.0 - armor_dr(1000.0);
        let game = StageCtx::new(&r, CompatFlags::empty());
        let compat = StageCtx::new(&r, CompatFlags::D040_ARMOR_LAYER_DOT_FACTION);
        assert!(close(
            instance_on_layer(&game, &w, Layer::HP, &st, &en),
            150.0 * m
        ));
        assert!(close(
            instance_on_layer(&compat, &w, Layer::HP, &st, &en),
            225.0 * m
        ));
        // Unarmored health: once.
        assert_eq!(
            instance_on_layer(&compat, &w, Layer::HP, &tick_on(0.0, false), &en),
            150.0
        );
        others_unchanged(&r, &w, Layer::HP, &st, &en);
    }

    /// D-503: the inspiration floors whenever base armor > 0 (also with the armor fully stripped), after the innate
    /// DR.
    #[test]
    fn enemy_compat_d503_minimum_of_one() {
        let r = rules();
        let mut e = enemy("orokin", "corrupted_heavy_gunner");
        e.innate_dr = [0.0, 0.0, 0.5];
        let en = scaled(&r, &e, &setup(&e, 8));
        let w = vec(&[(DamageType::IMP, 0.5)]);
        let game = StageCtx::new(&r, CompatFlags::empty());
        let compat = StageCtx::new(&r, CompatFlags::D503_MINIMUM_1_PER_TYPE);
        // Armor fully stripped (A_eff = 0): no floor in the game, 1 in the inspiration.
        assert_eq!(instance_on_layer(&game, &w, Layer::HP, &at(0.0), &en), 0.25);
        assert_eq!(
            instance_on_layer(&compat, &w, Layer::HP, &at(0.0), &en),
            1.0
        );
        // With armor: the floor before (game) or after (compat) the innate DR.
        assert_eq!(
            instance_on_layer(&game, &w, Layer::HP, &at(2700.0), &en),
            0.5
        );
        assert_eq!(
            instance_on_layer(&compat, &w, Layer::HP, &at(2700.0), &en),
            1.0
        );
        others_unchanged(&r, &w, Layer::HP, &at(2700.0), &en);
    }

    /// D-049: the shield overflow of a breaking instance is discarded.
    #[test]
    fn enemy_compat_d049_layer_overflow() {
        let r = rules();
        let crew = enemy("corpus", "elite_crewman");
        let en = scaled(&r, &crew, &setup(&crew, 1));
        let hit = LayeredHit {
            sh: 1600.0,
            hp: 1600.0,
            hp_by_type: vec(&[(DamageType::IMP, 1600.0)]),
            gate_factor: 1.0,
            ..LayeredHit::default()
        };
        let run = |f: CompatFlags| {
            let mut p = Pools {
                sh: 1000.0,
                hp: 5000.0,
                ..Pools::default()
            };
            let out = route_layered(&StageCtx::new(&r, f), &hit, &mut p, 0.0, &en, &[], false);
            (p.hp, out.discarded)
        };
        assert_eq!(run(CompatFlags::empty()), (4400.0, 0.0));
        assert_eq!(run(CompatFlags::D049_LAYER_OVERFLOW), (5000.0, 600.0));
        for f in (CompatFlags::INSPIRATION - read()).iter() {
            assert_eq!(run(f), (4400.0, 0.0), "{f:?}");
        }
    }
}
