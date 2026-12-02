//! Enemy scaling (05 §6-§8): level curves and the smoothstep blend in f32 (NP-2, `f1 + (f2 − f1)·s`), Steel Path,
//! Eximus, party scaling and overguard; the scaled pools, A0 (05 E-5.10), type modifiers φ_t per layer, caps and
//! immunities (05 §4.4), the T-03 part (05 §4.3), innate and class DR, attenuation data. Owner: T07.
//!
//! Game numbers come from the bundle (I-1): the curves from `Rules.scaling`, the E-5.4 and E-5.5 factors from
//! `Rules.game_constants` (keys `"E-5.4.*"`, `"E-5.5.*"`, contract review DC-19), the faction table from
//! `Rules.factions`, the special DR from `Rules.special_dr`; the constants written in 05's equations are in
//! [`crate::spec_constants`].

use smallvec::SmallVec;
use wfd_model::message::DocKey;
use wfd_model::{
    Attenuation, CompatFlags, DamageType, DamageTypeSet, DamageVec, DrClass, Enemy, EnemyFlags,
    EnemyId, EnemyInstance, EximusKind, FactionId, Layer, MissionModifier, N_DT, N_ST,
    ScalingCurve, StatusSet, StatusType, Toggles,
};

use crate::StageCtx;
use crate::enemy::armor::{ArmorStrips, corr_strip, effective_armor_with, flat_factor};
use crate::enemy::dr::EnemyNotes;
use crate::enemy::layers::Pools;
use crate::enemy::parts::{faction_default_parts, scaled_part, select_part};
use crate::error::EngineError;
use crate::spec_constants::{
    ARMOR_CAP, ARMOR_MIN, BOLSTERED_OG_OF_HP, BOSS_COLD_BLAST_CAP, COACTION_DRIFT_AURA_STR,
    COMPAT_D043_CURVES, COMPAT_D043_NO_BLEND_TO, COMPAT_D043_STEP_ARMOR, COMPAT_D043_STEP_HS,
    COMPAT_D043_TOP, COMPAT_D044_CURVES, COMPAT_D045_ROUND_TO, COMPAT_FIVE, COMPAT_TRANS, CP_STRIP,
    CompatTerm, ENTROPIC_BASE_ARMOR, ENTROPIC_NON_MELEE_DR, EXIMUS_OG_BASE, GUARDIAN_RADIAL_DR,
    MAX_ENEMY_LEVEL, MAX_PARTY, MAX_PARTY_ICEBIND, OG_COLD_CAP, OG_VOID_FACTOR,
    PROSECUTOR_RES_COMBINED, PROSECUTOR_RES_OWN, PROSECUTOR_RES_PRIMARY, SHIELD_DISRUPTION_CAP,
    SHIELD_DISRUPTION_STRIP, SMOOTHSTEP_3, VIP_PUNCTURE_CAP,
};
use crate::status::CAP_UNBOUNDED;

/// An enemy scaled for one scenario (`CompiledScenario.enemy`).
#[derive(Debug, Clone, PartialEq)]
pub struct ScaledEnemy {
    /// The enemy record.
    pub enemy: EnemyId,
    /// Its level.
    pub level: u16,
    /// Its faction (`Enemy.faction`: the bane relations of 01 and the 05 §4.3 F head defaults); the damage-type table
    /// of its `damage_faction` (05 §5.2) is already in `phi`.
    pub faction: FactionId,
    /// Scaled pools OG, SH, HP, indexed by `Layer::index` (0 = layer absent). SH is SH_max' of 05 E-5.16 with the
    /// T-23 strips (the squad's Shield Disruption auras and the external ability shield strips) applied; Polarize's
    /// shield points and the E-5.26 start rule are the layered pass's ([`ScaledEnemy::layered_pools`]).
    pub pools: [f64; Layer::N],
    /// A0 = clamp(floor(A_raw), 200, 2700), 0 without armor (05 E-5.10).
    pub armor0: f64,
    /// Type modifiers φ_t per layer (OG row: 1 except the VOI factor of E-12), indexed by `Layer::index`. The SH and
    /// HP rows are φ'_t of 05 E-5.1 without adaptation: φ_t(damage_faction) (or the record's `type_mod_override`)
    /// times Π(1 − ρ^res) over `type_res` and the T-23 Prosecutor auras (E-5.27), clamped at 0; 1 on object
    /// targets. `adapt_res` and the `no_faction_mod` parts are applied per instance.
    pub phi: [DamageVec; Layer::N],
    /// Status caps after the enemy's caps (03 E-3.2, 05 §4.4) with `og_present` false; [`crate::status::CAP_UNBOUNDED`]
    /// = no cap (03 §4.1 base cap ∞ with no enemy cap).
    pub caps: [u8; N_ST],
    /// The caps with `og_present` true (03 E-3.2: Cold 4, VIP Puncture 3, Evensong Puncture 5), for the `overguard`
    /// view's timeline and the layered passes while OG > 0 (08 §4.5); equal to `caps` without overguard. Addition,
    /// contract review ENG-10. The attack-dependent Evensong rule is the status stage's (T14).
    pub caps_og: [u8; N_ST],
    /// Status immunities.
    pub immune: StatusSet,
    /// The shield bypass set B_SH (05 E-5.15).
    pub shield_bypass: DamageTypeSet,
    /// The innate DR factor `1 − innate_dr[ℓ]` per layer (05 E-5.20), indexed by `Layer::index`; 1 with T-28 off
    /// (05 §15.5). The class and status factors depend on the instance (`TargetStateView.class`): `dr_class`,
    /// `dr_class_og`, `status_dr`.
    pub dr: [f64; Layer::N],
    /// `status_dr` (05 E-5.20: status instances on SH and HP; Archons 0.5); 0 with T-28 off. Addition, contract review
    /// ENG-9.
    pub status_dr: f64,
    /// Class-conditional DR on SH and HP (05 E-5.20 `dr_class[c]`, with the Entropic Eximus row of 05 §4.5 and the
    /// Guardian Eximus row on itself); zero with T-28 off. Addition, contract review ENG-9.
    pub dr_class: DrClass,
    /// Class-conditional DR on OG (05 E-5.20 `dr_class_og[c]`); zero with T-28 off. Addition, contract review ENG-9.
    pub dr_class_og: DrClass,
    /// Attenuation data (05 §15.1), `None` without, with an unknown parameter (`EnemyNotes::ATTENUATION_UNKNOWN`) or
    /// with T-28 off.
    pub attenuation: Option<Attenuation>,
    /// The enemy's `Rules.special_dr` entry (05 §15: DPS-scaled DR `dps_dr` of E-5.22, adaptation of E-5.23 with its
    /// kind), read through `StageCtx.rules`; `None` without one or with T-28 off (05 §15.5). Addition, contract review
    /// ENG-9.
    pub special_dr: Option<u16>,
    /// T-28 unique DR on (00 §6.1, 05 §15.5); with T-28 off `dr`, `status_dr`, `dr_class`, `dr_class_og`, part DR,
    /// attenuation, M_dps and adaptation are removed here, and the Guardian aura stays. Addition, contract review ENG-9.
    pub unique_dr: bool,
    /// The flags of 05 §4.1 the stages read: `TOXIN_BLOCKED` and `TOXIN_NULLIFY` (05 E-5.24, routing), the shield-
    /// immunity flags (E-5.26), `CC_IMMUNE` (03 E-3.13, 06 E-6.24 stun-gated children), `VIP` (03 E-3.2),
    /// `STRIP_IMMUNE` and `STRIP_IMMUNE_FLAT` (05 §9.6), `ABILITY_DEBUFF_IMMUNE` (05 §13.1; also set for an Entropic
    /// Eximus, whose orb is taken as active), `GUARDIAN_AURA_IMMUNE` (E-5.27). Addition, contract review ENG-9.
    pub flags: EnemyFlags,
    /// The target is inside a Guardian Eximus aura that affects it (T-23 `aura_guardian`, 05 E-5.27: R_ℓ × 0.1 on SH
    /// and HP, kept with T-28 off; never on `GUARDIAN_AURA_IMMUNE` or `boss` records). Addition, contract review ENG-9.
    pub guardian_aura: bool,
    /// The T-03 hit part (or the T-32 weak spot's part) at index 0 and the body part (radial instances) at index 1,
    /// as chosen by `scale_enemy` from the toggles.
    pub parts: SmallVec<[ScaledPart; 2]>,
    /// Damage-object target (`is_object`: no crits, 02 E-2.6).
    pub is_object: bool,
    /// The precondition of the 05 §10.5 result flag "shield regeneration possible": the layered pass starts with a
    /// shield (SH_max' > 0, not removed externally, E-5.26) and the record's `shield_regen` is `normal` (neither
    /// `SHIELD_NO_REGEN` nor `SHIELD_NO_REGEN_AFTER_BREAK`). Shields never regenerate in either evaluator (05 §10.5
    /// Decision); MC TTK (T16) raises the result flag only when this holds and its gap condition (SH < SH_max, no
    /// live Magnetic stack, more than 3 s between two instances that reach the target) is met.
    pub shield_regen_possible: bool,
    /// T07's additions, in one field so that the frozen field set of T02a grows by one (CONTRACTS.md "T07", request
    /// T07-R3: a literal construction adds `ext: ScaledEnemyExt::default()` or uses `..ScaledEnemy::default()`).
    pub ext: ScaledEnemyExt,
}

/// The scenario's and the record's enemy-side terms that the frozen [`ScaledEnemy`] fields do not carry (05 E-5.4,
/// E-5.10-E-5.12, E-5.26, §4.3, §15; T-23). Filled by [`scale_enemy`]; `Default` is an ordinary target without any of
/// them. Addition (T07).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaledEnemyExt {
    /// B_A of 05 E-5.4 (base armor after the Eximus override and the Icebind factor), the denominator of f_flat
    /// (E-5.11, [`ScaledEnemy::flat_factor`]).
    pub base_armor: f64,
    /// Σ_CP 0.18·aura_str of the squad's Corrosive Projections (T-23 `squad_cp`, 05 E-5.10), added to the build's
    /// own by [`ScaledEnemy::target_strips`].
    pub squad_cp: f64,
    /// T-23 `armor_hydroid` (05 E-5.12): the Corrosive strip of [`ScaledEnemy::effective_armor`] is the Hydroid
    /// variant.
    pub hydroid: bool,
    /// r_flat of 05 E-5.11 (T-23 flat base-armor strip rate, base-armor points per second from t = 0).
    pub flat_strip_rate: f64,
    /// The layered pass starts with SH = 0 (05 E-5.26: `shield_removed_externally` on a `shield_weapon_immune`
    /// enemy).
    pub shield_removed: bool,
    /// T-23 `pt_shield_type` (05 E-5.26): the one type that damages a `displayed_type` shield.
    pub pt_shield_type: Option<DamageType>,
    /// Σ 0.18·aura_str of the squad's Shield Disruptions (T-23 `squad_shield_disruption`, 05 E-5.16) before the cap,
    /// already applied to `pools[SH]`; [`ScaledEnemy::layered_pools_with_aura`] joins the build's own auras under the
    /// shared cap. Addition, CONTRACTS.md "T19" (T07-R4).
    pub squad_sd: f64,
    /// Notes and result flags (05 §4.3, §13.1, §15, E-5.26).
    pub notes: EnemyNotes,
    /// The flags of `ScaledEnemy.parts[i]` that [`ScaledPart`] does not carry (05 §4.3), index for index.
    pub part_flags: [PartFlags; 2],
}

impl Default for ScaledEnemyExt {
    fn default() -> Self {
        ScaledEnemyExt {
            base_armor: 0.0,
            squad_cp: 0.0,
            hydroid: false,
            flat_strip_rate: 0.0,
            shield_removed: false,
            pt_shield_type: None,
            squad_sd: 0.0,
            notes: EnemyNotes::NONE,
            part_flags: [PartFlags::default(); 2],
        }
    }
}

/// The flags of a body part beyond [`ScaledPart`] (05 §4.3, E-5.24; 02 E-2.10, E-2.13): `non_body` parts have
/// `no_armor` and `no_faction_mod` and not `status_ok`. `Default` is an ordinary part (armor and faction modifiers
/// apply, procs and ΣWP allowed). Addition (T07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartFlags {
    /// `no_armor` (05 E-5.18: arm = 1, no minimum of 1).
    pub no_armor: bool,
    /// `no_faction_mod` (05 E-5.1: φ' = 1 on SH and HP).
    pub no_faction_mod: bool,
    /// `status_ok` (02 E-2.13: false = no procs).
    pub status_ok: bool,
    /// `wp_bonus_ok` (02 E-2.10: ΣWP applies on the part).
    pub wp_bonus_ok: bool,
}

impl Default for PartFlags {
    fn default() -> Self {
        PartFlags {
            no_armor: false,
            no_faction_mod: false,
            status_ok: true,
            wp_bonus_ok: true,
        }
    }
}

impl Default for ScaledEnemy {
    /// An empty target for literal constructions with `..ScaledEnemy::default()`: no pools, no armor, φ = 1 on every
    /// layer except the overguard Void factor, no cap, no immunity, the bypass set {TOX, TRU} of E-5.15, no DR, T-28
    /// on, no parts, no addition. Addition (T07).
    fn default() -> Self {
        let mut phi = [[1.0; N_DT]; Layer::N];
        phi[Layer::OG.index()][DamageType::VOI.index()] = OG_VOID_FACTOR;
        ScaledEnemy {
            enemy: EnemyId::default(),
            level: 1,
            faction: FactionId::default(),
            pools: [0.0; Layer::N],
            armor0: 0.0,
            phi,
            caps: [CAP_UNBOUNDED; N_ST],
            caps_og: [CAP_UNBOUNDED; N_ST],
            immune: StatusSet::empty(),
            shield_bypass: DamageTypeSet::TOX | DamageTypeSet::TRU,
            dr: [1.0; Layer::N],
            status_dr: 0.0,
            dr_class: DrClass::default(),
            dr_class_og: DrClass::default(),
            attenuation: None,
            special_dr: None,
            unique_dr: true,
            flags: EnemyFlags::empty(),
            guardian_aura: false,
            parts: SmallVec::new(),
            is_object: false,
            shield_regen_possible: false,
            ext: ScaledEnemyExt::default(),
        }
    }
}

/// One body part of the scaled enemy (05 §4.3; 02 E-2.8, E-2.10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaledPart {
    /// P_p (damage multiplier of the part).
    pub multiplier: f64,
    /// h (head-crit factor).
    pub headcrit: f64,
    /// π_p (Critical Promotion).
    pub tier_add: u8,
    /// Weak point.
    pub weak_point: bool,
    /// Headshot flag.
    pub headshot: bool,
    /// `non_body` part (neither headshot nor bodyshot).
    pub non_body: bool,
    /// `crit_disabled` part.
    pub crit_disabled: bool,
    /// Part DR (05 E-5.20); 0 with T-28 off (05 §15.5).
    pub part_dr: f64,
}

impl ScaledEnemy {
    /// HP_max (the scaled health of E-5.3; attenuation and the health thresholds read it).
    pub fn hp_max(&self) -> f64 {
        self.pools[Layer::HP.index()]
    }

    /// The layered pass starts with a shield: SH_max' > 0 (after the T-23 strips of E-5.16) and the shield is not
    /// removed externally (E-5.26). The condition under which the "shields first" casts of 05 §9.3 act on the shield.
    pub fn shield_at_start(&self) -> bool {
        !self.ext.shield_removed && self.pools[Layer::SH.index()] > 0.0
    }

    /// The scenario's and the target's part of the E-5.10 strips merged into the build's `own` strips
    /// (`TargetTerms.strips`: ability, aura, companion, points, and T-07 in `toggle`): the squad's Corrosive
    /// Projections join `aura`; T-07 is 0 against `ability_debuff_immune = all` (05 §13.1) and, in the
    /// compatibility profile with D-051, because A0 already carries it; a `flat_only` strip-immune target keeps
    /// `flat` = 1 (05 §9.6).
    ///
    /// "Shields first" (05 §9.3): `own.points` (P_pts, Polarize 400·Str, the only point strip) and
    /// `shields_first_ability` (the Σ a_j·Str_j of the ability strips that act shields first, Pillage 0.25·Str; not
    /// part of `own.ability`) act on the shield in the layered pass (`layered`) when it starts with one
    /// ([`ScaledEnemy::shield_at_start`]): they then add nothing to Σ_add or P_pts and enter
    /// [`ScaledEnemy::layered_pools`] instead. In the `armor` and `health` views (`layered` false; 05 §18 assumes
    /// shields and overguard gone) and on a target without shields they act on armor: `shields_first_ability` joins
    /// `ability`. Point strips and ability strips of `ability_source` items are already dropped at lowering against
    /// `ability_debuff_immune = all` (05 §13.1, contract review M-3). The target's armor rules (`armor_strip_immune`,
    /// Hydroid) are [`ScaledEnemy::effective_armor`]'s.
    pub fn target_strips(
        &self,
        ctx: &StageCtx,
        own: &ArmorStrips,
        shields_first_ability: f64,
        layered: bool,
    ) -> ArmorStrips {
        let mut s = *own;
        s.aura += self.ext.squad_cp;
        if s.toggle > 0.0 && self.armor0 > 0.0 {
            ctx.trace.touch_row("D-051"); // engine.md §10: T-07 on an armored target
        }
        if self.flags.contains(EnemyFlags::ABILITY_DEBUFF_IMMUNE)
            || ctx
                .compat
                .contains(CompatFlags::D051_ARMOR_STRIP_OPTION_CORROSIVE)
        // D-051
        {
            s.toggle = 0.0;
        }
        if self.flags.contains(EnemyFlags::STRIP_IMMUNE_FLAT) {
            s.flat = 1.0;
        }
        if layered && self.shield_at_start() {
            s.points = 0.0;
        } else {
            s.ability += shields_first_ability;
        }
        s
    }

    /// A_eff of 05 E-5.10 on this target for the strips `strips` (from [`ScaledEnemy::target_strips`]), the Heat strip
    /// `heat_strip` and `n_cor` Corrosive stacks: A0 on an `armor_strip_immune = all` target (05 §9.6: Corrosive procs
    /// still count as statuses but strip nothing), else [`crate::enemy::armor::effective_armor_with`] on A0 with the
    /// Corrosive strip of 03 E-3.3, or of 05 E-5.12 when the target was damaged by Hydroid. Addition (T07).
    pub fn effective_armor(&self, strips: &ArmorStrips, heat_strip: f64, n_cor: u8) -> f64 {
        if self.flags.contains(EnemyFlags::STRIP_IMMUNE) {
            return self.armor0; // 05 §9.6
        }
        effective_armor_with(
            self.armor0,
            strips,
            heat_strip,
            corr_strip(n_cor, self.ext.hydroid),
        )
    }

    /// f_flat of 05 E-5.11 for s_flat base-armor points removed (1 on a `flat_only` strip-immune target, 05 §9.6).
    pub fn flat_factor(&self, s_flat: f64) -> f64 {
        if self.flags.contains(EnemyFlags::STRIP_IMMUNE_FLAT) || s_flat <= 0.0 {
            1.0
        } else {
            flat_factor(self.ext.base_armor, s_flat)
        }
    }

    /// The pools at the start of a layered pass (05 E-5.25 state, 08 §6.2): OG_max; SH_max' (E-5.16, with the T-23
    /// strips) × (1 − `shield_ability`) less `shield_points`, at least 0, or 0 when the shield is removed externally
    /// (E-5.26); HP_max; no gate, an unadapted target, no health threshold crossed. `shield_ability` and
    /// `shield_points` are the build's "shields first" casts of 05 §9.3 (Pillage as an ability shield strip s·Str,
    /// Polarize 400·Str; the arguments of [`ScaledEnemy::target_strips`]); the ability term is 0 on a
    /// `shield_strip_immune` target (E-5.16). Both are dropped at lowering against `ability_debuff_immune = all`.
    /// `own_aura` is the build's Σ 0.18·aura_str of Shield Disruption (`TargetTerms.shield_aura`), joined with the
    /// squad's (T-23) under the cap 0.80 (05 E-5.16); 0 gives [`ScaledEnemy::layered_pools`]. Addition, CONTRACTS.md
    /// "T19" (T07-R4).
    pub fn layered_pools_with_aura(
        &self,
        shield_ability: f64,
        shield_points: f64,
        own_aura: f64,
    ) -> Pools {
        if own_aura <= 0.0 || self.flags.contains(EnemyFlags::SHIELD_STRIP_IMMUNE) {
            return self.layered_pools(shield_ability, shield_points);
        }
        // E-5.16: SH_max·(1 − min(0.80, Σ_squad + Σ_own)); `pools[SH]` holds the squad's factor (≥ 0.20).
        let squad = 1.0 - self.ext.squad_sd.min(SHIELD_DISRUPTION_CAP);
        let both = 1.0 - (self.ext.squad_sd + own_aura).min(SHIELD_DISRUPTION_CAP);
        let mut e = self.clone();
        e.pools[Layer::SH.index()] *= both / squad;
        e.layered_pools(shield_ability, shield_points)
    }

    /// The pools at the start of a layered pass without the build's own Shield Disruption (see
    /// [`ScaledEnemy::layered_pools_with_aura`]; 05 E-5.25, E-5.16).
    pub fn layered_pools(&self, shield_ability: f64, shield_points: f64) -> Pools {
        let sh = if self.ext.shield_removed {
            0.0
        } else {
            let s = if self.flags.contains(EnemyFlags::SHIELD_STRIP_IMMUNE) {
                0.0
            } else {
                shield_ability.clamp(0.0, 1.0)
            };
            (self.pools[Layer::SH.index()] * (1.0 - s) - shield_points).max(0.0)
        };
        Pools {
            og: self.pools[Layer::OG.index()],
            sh,
            hp: self.hp_max(),
            ..Pools::default()
        }
    }
}

/// 05 §6-§8 with the validation of the scenario (05 §6.5, E-5.4, §4.1, §4.3, §7.3, E-5.27): the checked form of
/// [`scale_enemy`], the entry point of `compile_scenario` (CONTRACTS.md "T07", request T07-R5). Errors
/// (`EngineError::InvalidBuild`): a level outside `L0 ..= 9999`, a squad size outside 1..4 (1..6 with `icebind`),
/// squad aura counts outside `0 ..= party − 1` (`SquadAuras.count`: auras worn by squadmates) or more Coaction Drift
/// wearers than auras, a shield strip outside 0..1, a negative flat strip rate (`doc.value_range`); `eximus` on a
/// record that cannot be Eximus (`eximus.off`, 05 §7.3 "the Eximus toggle is disabled for records that are not
/// capable") or an Eximus kind the record's non-empty `eximus.kinds` does not list (05 §4.1 "Eximus kind": a record
/// without kind data accepts every kind), a Prosecutor aura element outside {HEA, COL, ELE, TOX} (E-5.27), a T-03
/// `part(<name>)` the enemy does not have (`doc.key_unknown` with what = `eximus_kind`, `aura_prosecutor`, `part`).
/// `EngineError::MissingData`: a scaling class, faction, special-DR entry, status row or `Rules.game_constants` key
/// the bundle lacks. Addition (T07; the precondition pattern of `Engine::try_schedule`).
pub fn try_scale_enemy(
    ctx: &StageCtx,
    e: &Enemy,
    setup: &EnemyInstance,
    toggles: &Toggles,
) -> Result<ScaledEnemy, EngineError> {
    let rules = ctx.rules;
    let missing = |what: String| EngineError::MissingData { what: what.into() };
    if rules.scaling.get(usize::from(e.scaling)).is_none() {
        return Err(missing(format!("Rules.scaling[{}]", e.scaling)));
    }
    for f in [Some(e.faction), e.damage_faction].into_iter().flatten() {
        if e.type_mod_override.is_none() && rules.factions.get(f.idx()).is_none() {
            return Err(missing(format!("Rules.factions[{}]", f.0)));
        }
    }
    if let Some(i) = e.special_dr
        && rules.special_dr.get(usize::from(i)).is_none()
    {
        return Err(missing(format!("Rules.special_dr[{i}]")));
    }
    for key in GAME_CONSTANT_KEYS {
        if !rules.game_constants.contains_key(*key) {
            return Err(missing(format!("Rules.game_constants[{key}]")));
        }
    }
    if rules.status.len() < N_ST {
        return Err(missing(format!("Rules.status[{}]", rules.status.len())));
    }
    let range = |field: &str, min: f64, max: f64| {
        DocKey::ValueRange
            .message()
            .arg("field", field)
            .arg("min", min)
            .arg("max", max)
    };
    let mut issues = Vec::new();
    if setup.level < e.base_level || setup.level > MAX_ENEMY_LEVEL {
        issues.push(range(
            "enemy.level",
            f64::from(e.base_level),
            f64::from(MAX_ENEMY_LEVEL),
        ));
    }
    let max_party = if setup.mission == Some(MissionModifier::Icebind) {
        MAX_PARTY_ICEBIND
    } else {
        MAX_PARTY
    };
    if setup.party == 0 || setup.party > max_party {
        issues.push(range("enemy.party", 1.0, f64::from(max_party)));
    }
    let max_auras = setup.party.saturating_sub(1);
    for (field, a) in [
        ("enemy.squad_cp", setup.squad_cp),
        (
            "enemy.squad_shield_disruption",
            setup.squad_shield_disruption,
        ),
    ] {
        // `SquadAuras.count`: "auras worn by squadmates (0 ..= party − 1)"; `coaction_drift` ≤ `count`.
        if a.count > max_auras || a.coaction_drift > a.count {
            issues.push(range(field, 0.0, f64::from(max_auras)));
        }
    }
    let unknown = |what: &str, key: &str| {
        DocKey::KeyUnknown
            .message()
            .arg("what", what)
            .arg("key", key)
    };
    if setup.eximus
        && (e.eximus.off
            || (!e.eximus.kinds.is_empty() && !e.eximus.kinds.contains(&setup.eximus_kind)))
    {
        issues.push(unknown("eximus_kind", eximus_kind_name(setup.eximus_kind)));
    }
    for el in &setup.aura_prosecutor {
        if !matches!(
            el,
            DamageType::HEA | DamageType::COL | DamageType::ELE | DamageType::TOX
        ) {
            issues.push(unknown("aura_prosecutor", el.name()));
        }
    }
    if setup.shield_strips.iter().any(|s| !(0.0..=1.0).contains(s)) {
        issues.push(range("enemy.shield_strips", 0.0, 1.0));
    }
    if setup.flat_strip_rate.is_nan() || setup.flat_strip_rate < 0.0 {
        issues.push(range("enemy.flat_strip_rate", 0.0, f64::MAX));
    }
    if let wfd_model::HitLocation::Part(name) = &toggles.hit_location {
        let found = if e.parts.is_empty() {
            let slug = faction_slug(ctx, e.faction);
            faction_default_parts(rules, slug)
                .iter()
                .any(|p| &p.name == name)
        } else {
            e.parts.iter().any(|p| &p.name == name)
        };
        if !found {
            issues.push(unknown("part", name.as_str()));
        }
    }
    if !issues.is_empty() {
        return Err(EngineError::InvalidBuild(issues));
    }
    Ok(scale_enemy(ctx, e, setup, toggles))
}

/// The `Rules.game_constants` keys [`scale_enemy`] reads (05 E-5.4, E-5.5; contract review DC-19).
pub const GAME_CONSTANT_KEYS: &[&str] = &[
    "E-5.4.steel_path_mult",
    "E-5.4.archon_empowered_base",
    "E-5.4.archon_empowered_per_player",
    "E-5.4.icebind_base",
    "E-5.4.icebind_per_player",
    "E-5.5.k_exi_d0",
    "E-5.5.k_exi_k0",
    "E-5.5.k_exi_d1",
    "E-5.5.k_exi_k1",
    "E-5.5.k_exi_d2",
    "E-5.5.k_exi_k2",
    "E-5.5.k_exi_d3",
    "E-5.5.k_exi_k3",
    "E-5.5.k_exi_d4",
    "E-5.5.k_exi_k4",
    "E-5.5.c_exi_defended",
    "E-5.5.c_exi_undefended",
    "E-5.5.health_offset",
    "E-5.5.base_floor_mult",
];

/// The `eximus_kind` name of the scenario document (`generic`, `entropic`, `guardian`).
fn eximus_kind_name(k: EximusKind) -> &'static str {
    match k {
        EximusKind::Generic => "generic",
        EximusKind::Entropic => "entropic",
        EximusKind::Guardian => "guardian",
    }
}

/// A `Rules.game_constants` value; [`try_scale_enemy`] checks that every key of [`GAME_CONSTANT_KEYS`] exists.
fn gc(ctx: &StageCtx, key: &str) -> f64 {
    match ctx.rules.game_constants.get(key) {
        Some(v) => *v,
        None => panic!(
            "Rules.game_constants lacks {key:?} (scale_enemy precondition; try_scale_enemy reports it as MissingData)"
        ),
    }
}

/// The slug of a faction (`""` when the bundle has no such faction).
fn faction_slug<'r>(ctx: &StageCtx<'r>, f: FactionId) -> &'r str {
    ctx.rules.factions.get(f.idx()).map_or("", |x| &*x.slug)
}

/// k_exi(d) of 05 E-5.5: piecewise linear through the points (d_i, k_i), i = 0 … 4, of `Rules.game_constants`
/// (`E-5.5.k_exi_d<i>`, `E-5.5.k_exi_k<i>`), k_0 below d_0 and k_4 above d_4 (continuous at every boundary).
pub fn eximus_step(ctx: &StageCtx, d: f64) -> f64 {
    const D: [&str; 5] = [
        "E-5.5.k_exi_d0",
        "E-5.5.k_exi_d1",
        "E-5.5.k_exi_d2",
        "E-5.5.k_exi_d3",
        "E-5.5.k_exi_d4",
    ];
    const K: [&str; 5] = [
        "E-5.5.k_exi_k0",
        "E-5.5.k_exi_k1",
        "E-5.5.k_exi_k2",
        "E-5.5.k_exi_k3",
        "E-5.5.k_exi_k4",
    ];
    let pts: [(f64, f64); 5] = std::array::from_fn(|i| (gc(ctx, D[i]), gc(ctx, K[i])));
    if d <= pts[0].0 {
        return pts[0].1;
    }
    for w in pts.windows(2) {
        let ((d0, k0), (d1, k1)) = (w[0], w[1]);
        if d <= d1 {
            return k0 + (d - d0) * ((k1 - k0) / (d1 - d0));
        }
    }
    pts[4].1
}

/// NP-2: the smoothstep blend of two scaling curves in f32, evaluated as `f1 + (f2 − f1)·s` (05 §6.3), never as
/// `f1·(1 − s) + f2·s` and without substituting an endpoint (`W:Enemy_Level_Scaling` L103). T07.
pub fn np2_blend(f1: f32, f2: f32, s: f32) -> f32 {
    f1 + (f2 - f1) * s
}

/// Λ of 05 E-5.2 for the level difference `q` (binary32 in the written order, 05 §6.3): `pw_i = f32(pow(f64(f32(q)),
/// f64(f32(E_i))))`, `f_i = f32(1 + f32(f32(C_i)·pw_i))`, `t = clamp(f32(f32(f32(q) − f32(Lo))/f32(Hi − Lo)), 0, 1)`,
/// `s = f32(f32(t·t)·f32(3 − f32(2·t)))`, Λ = [`np2_blend`]`(f1, f2, s)`. `pow` is `libm::pow` (one f64 evaluation,
/// identical on every platform, I-5; 05 OQ-504). Addition (T07).
pub fn level_multiplier(curve: &ScalingCurve, q: u32) -> f32 {
    let qf = q as f32;
    let f = |c: f64, e: f64| -> f32 {
        let pw = libm::pow(f64::from(qf), f64::from(e as f32)) as f32;
        1.0 + (c as f32) * pw
    };
    let f1 = f(curve.c1, curve.e1);
    let f2 = f(curve.c2, curve.e2);
    let (lo, hi) = (curve.lo as f32, curve.hi as f32);
    let t = ((qf - lo) / (hi - lo)).clamp(0.0, 1.0);
    let s = (t * t) * (SMOOTHSTEP_3 - 2.0 * t);
    np2_blend(f1, f2, s)
}

/// 05 E-5.3: `value(B, Λ) = f32(f32(B)·Λ)`.
fn scaled_value(b: f64, lambda: f32) -> f64 {
    f64::from((b as f32) * lambda)
}

/// The level difference of a curve: `L − 1` for a curve with `q_from_level_one` (overguard, 05 §8), else `L − L0`.
fn q_of(curve: &ScalingCurve, level: u16, base_level: u16) -> u32 {
    let from = if curve.q_from_level_one {
        1
    } else {
        base_level
    };
    u32::from(level.saturating_sub(from))
}

/// One level-curve term of the inspiration in its written form and order (compatibility profile, D-043, D-044, D-045;
/// min.pretty.js@7bb6 L7632-7694, L8047-8099), in f64 with `libm::pow` and `libm::sqrt`.
fn compat_term(t: CompatTerm, d: f64) -> f64 {
    let sqrt5 = libm::sqrt(COMPAT_FIVE);
    match t {
        CompatTerm::Pow { c, e } => 1.0 + c * libm::pow(d, e),
        CompatTerm::PowSqrt5 { k, e } => 1.0 + (k * libm::pow(d, e) * sqrt5) / COMPAT_FIVE,
        CompatTerm::SqrtSqrt5 { k } => 1.0 + (k * libm::sqrt(d) * sqrt5) / COMPAT_FIVE,
        CompatTerm::Sqrt5Pow { k, e } => 1.0 + ((k * sqrt5) / COMPAT_FIVE) * libm::pow(d, e),
    }
}

/// The coefficient and exponent of a term as one curve `1 + C·Δ^E` (for the binary32 arithmetic of E-5.2 when D-044
/// is set without D-045): `k·√5/5` for the written `√5/5` forms, E = 0.5 for `Math.sqrt`.
fn term_coefficients(t: CompatTerm) -> (f64, f64) {
    let sqrt5 = libm::sqrt(COMPAT_FIVE);
    match t {
        CompatTerm::Pow { c, e } => (c, e),
        CompatTerm::PowSqrt5 { k, e } | CompatTerm::Sqrt5Pow { k, e } => {
            ((k * sqrt5) / COMPAT_FIVE, e)
        }
        CompatTerm::SqrtSqrt5 { k } => ((k * sqrt5) / COMPAT_FIVE, 0.5),
    }
}

/// The inspiration's `trans(lo, hi, L, L0)`: 0 for Δ < lo, 1 for Δ > hi, else `3·t^2 − 2·t^3` with t = (Δ − lo)/(hi −
/// lo), written as `3 * Math.pow(t, 2) - 2 * Math.pow(t, 3)` (min.pretty.js@7bb6 L7619-7624; D-045).
fn compat_trans(lo: f64, hi: f64, q: f64) -> f64 {
    if q < lo {
        return 0.0;
    }
    if q > hi {
        return 1.0;
    }
    let t = (q - lo) / (hi - lo);
    let [(a, p), (b, r)] = COMPAT_TRANS;
    a * libm::pow(t, p) - b * libm::pow(t, r)
}

/// `Math.round` of JavaScript: the nearest integer, ties toward +∞ (`x − floor(x)` is exact for every finite x).
fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 { f + 1.0 } else { f }
}

/// How one pool's level multiplier is formed: the curve's two terms and its transition band (game E-5.2, or the
/// inspiration's terms of D-043, D-044).
#[derive(Clone, Copy)]
struct CurveCoeffs {
    f: [CompatTerm; 2],
    lo: f64,
    hi: f64,
}

impl CurveCoeffs {
    fn of(c: &ScalingCurve) -> Self {
        CurveCoeffs {
            f: [
                CompatTerm::Pow { c: c.c1, e: c.e1 },
                CompatTerm::Pow { c: c.c2, e: c.e2 },
            ],
            lo: c.lo,
            hi: c.hi,
        }
    }
    fn with(self, f: [CompatTerm; 2]) -> Self {
        CurveCoeffs { f, ..self }
    }
    /// The curve for the binary32 arithmetic of E-5.2.
    fn curve(self) -> ScalingCurve {
        let (c1, e1) = term_coefficients(self.f[0]);
        let (c2, e2) = term_coefficients(self.f[1]);
        ScalingCurve {
            c1,
            e1,
            c2,
            e2,
            lo: self.lo,
            hi: self.hi,
            q_from_level_one: false,
        }
    }
}

/// One pool: `value(B, Λ(q))` with the game arithmetic (E-5.2, E-5.3) or, under D-045, the inspiration's f64
/// `f1·(1 − s) + f2·s` and `Math.round(Math.round(B·Λ·100)/100)` (00 §5.2 D-045; min.pretty.js@7bb6 L8100-8127).
fn pool_value(ctx: &StageCtx, b: f64, k: CurveCoeffs, q: u32) -> f64 {
    if ctx.compat.contains(CompatFlags::D045_SCALING_ARITHMETIC) {
        // D-045
        js_round(
            js_round(b * compat_lambda(k, f64::from(q)) * COMPAT_D045_ROUND_TO)
                / COMPAT_D045_ROUND_TO,
        )
    } else {
        scaled_value(b, level_multiplier(&k.curve(), q))
    }
}

/// The inspiration's blend `f1·(1 − s) + f2·s` in f64 (D-045; `G`, `I`, `R` of min.pretty.js@7bb6 L8100-8102).
fn compat_lambda(k: CurveCoeffs, q: f64) -> f64 {
    let f1 = compat_term(k.f[0], q);
    let f2 = compat_term(k.f[1], q);
    let s = compat_trans(k.lo, k.hi, q);
    f1 * (1.0 - s) + f2 * s
}

/// The inspiration's Eximus multiplier (D-043, min.pretty.js@7bb6 L7645-7694): `step(L)·f1(Δ)` up to L 50, the step
/// times the 70-80 blend for 50 < L ≤ 100 and `top·f2(Δ)` beyond, in f64.
fn compat_eximus_lambda(
    curve: [CompatTerm; 2],
    steps: &[(f64, f64, f64, f64)],
    top: f64,
    lo_hi: (f64, f64),
    level: f64,
    q: f64,
) -> f64 {
    let f = compat_term(curve[0], q);
    let n = compat_term(curve[1], q);
    for &(upper, a, b, from) in steps {
        if level <= upper {
            let step = a + b * (level - from);
            return if level <= COMPAT_D043_NO_BLEND_TO {
                step * f
            } else {
                let s = compat_trans(lo_hi.0, lo_hi.1, q);
                step * (f * (1.0 - s) + n * s)
            };
        }
    }
    top * n
}

/// 05 §6-§8: the enemy scaled for the scenario's enemy setup, with the toggles it needs (contract review ENG-9): T-28
/// (`unique_dr`, 05 §15.5) removes the unique DR, T-03 chooses the parts (05 §4.3; the T-32 weak spot is a
/// `Spot`-stage factor of 02 E-2.10 on that part, T13), T-07 enters A0 only in the compatibility profile (D-051).
/// The `toggles` parameter is an addition. Precondition: the checks of [`try_scale_enemy`] hold. Out of range inputs
/// are clamped (a level below L0 counts as L0, a squad of 0 as 1), but a bundle gap (a scaling class, a status row or
/// a `Rules.game_constants` key) panics with a message that names [`try_scale_enemy`], the checked entry point
/// `compile_scenario` calls (CONTRACTS.md "T07", request T07-R5). T07.
///
/// Order (05 E-5.4, the wiki gadget's): Eximus overrides, Steel Path flat bonuses, the Archimedea bonus, the Eximus
/// base increase (E-5.5), Steel Path ×2.5, the Empowered / Archon Hunt and Icebind factors, the squad factor
/// P_party (E-5.6; under D-514 the health pool after E-5.3 instead); one binary32 rounding of B in E-5.3; armor floored and clamped (E-5.8); overguard E-5.7 with
/// `bolstered_belligerents`; the T-23 shield strips (E-5.16).
pub fn scale_enemy(
    ctx: &StageCtx,
    e: &Enemy,
    setup: &EnemyInstance,
    toggles: &Toggles,
) -> ScaledEnemy {
    let rules = ctx.rules;
    let compat = ctx.compat;
    let Some(class) = rules.scaling.get(usize::from(e.scaling)) else {
        panic!(
            "Rules.scaling lacks class {} (scale_enemy precondition; try_scale_enemy reports it as MissingData)",
            e.scaling
        )
    };
    let level = setup.level.max(e.base_level);
    let l0 = e.base_level;
    let eximus = setup.eximus;
    let kind = eximus.then_some(setup.eximus_kind);
    let entropic = kind == Some(EximusKind::Entropic);
    let n = setup.party.max(1);
    let n_f = f64::from(n);
    let sp = setup.steel_path;
    let mission = setup.mission;
    let compat_exi = eximus && compat.contains(CompatFlags::D043_EXIMUS_SCALING); // D-043
    let mut notes = EnemyNotes::NONE;

    // ---- E-5.4 base values ----
    let over = |o: Option<f64>, base: f64| match o {
        Some(v) if eximus && !compat_exi && v > 0.0 => v,
        _ => base,
    };
    let mut bh = over(e.eximus.health, e.health);
    let mut bs = over(e.eximus.shield, e.shield);
    let mut ba = if entropic {
        ENTROPIC_BASE_ARMOR
    } else {
        over(e.eximus.armor, e.armor)
    };
    if sp {
        bh += e.sp_health_bonus;
        bs += e.sp_shield_bonus;
    }
    if mission == Some(MissionModifier::Empowered) {
        bh += e.archimedea_health_bonus;
    }
    if eximus && !compat_exi {
        // E-5.5
        let d = f64::from(level - l0);
        let k = eximus_step(ctx, d);
        let c = if bs > 0.0 || ba > 0.0 {
            gc(ctx, "E-5.5.c_exi_defended")
        } else {
            gc(ctx, "E-5.5.c_exi_undefended")
        };
        let floor = gc(ctx, "E-5.5.base_floor_mult");
        bh = (floor * bh).max(c * (bh + gc(ctx, "E-5.5.health_offset")) * k);
        bs *= floor.max(k);
    }
    if sp {
        let m = gc(ctx, "E-5.4.steel_path_mult");
        bh *= m;
        bs *= m;
    }
    if matches!(
        mission,
        Some(MissionModifier::Empowered) | Some(MissionModifier::ArchonHunt)
    ) {
        let m = gc(ctx, "E-5.4.archon_empowered_base")
            + gc(ctx, "E-5.4.archon_empowered_per_player") * n_f;
        bh *= m;
        bs *= m;
    }
    if mission == Some(MissionModifier::Icebind) {
        let m = gc(ctx, "E-5.4.icebind_base") + gc(ctx, "E-5.4.icebind_per_player") * n_f;
        bh *= m;
        bs *= m;
        ba *= m;
    }
    let p_party = party_factor(e, n);
    // D-514: the inspiration multiplies its rounded health pool by the party factor instead (below, after E-5.3).
    let compat_party = compat.contains(CompatFlags::D514_SQUAD_SIZE_FACTOR_ROUNDING);
    if !compat_party {
        bh *= p_party; // E-5.6
    }
    if e.flags.contains(EnemyFlags::SQUAD_SCALING_UNMODELLED) {
        notes.insert(EnemyNotes::SQUAD_SCALING_UNMODELLED);
    }

    // ---- E-5.2, E-5.3 pools; D-044 curves; D-043 Eximus ----
    let mut kh = CurveCoeffs::of(&class.health);
    let mut ks = CurveCoeffs::of(&class.shield);
    let ka = CurveCoeffs::of(&class.armor);
    if compat.contains(CompatFlags::D044_FACTION_SCALING_CURVES) {
        // D-044
        let slug = faction_slug(ctx, e.faction);
        let row = COMPAT_D044_CURVES
            .iter()
            .find(|r| r.factions.contains(&slug))
            .or_else(|| COMPAT_D044_CURVES.iter().find(|r| r.factions.is_empty()));
        if let Some(r) = row {
            kh = kh.with(r.health);
            ks = ks.with(r.shield);
        }
    }
    let q = u32::from(level - l0);
    // D-051: the inspiration applies the option to the base armor before the clamps, off Steel Path
    // (`currEnemy.armor.val = d − d·n`, min.pretty.js@7bb6 L7713-7715); its Eximus armor reads that value too (L8120).
    let ba_opt = if compat.contains(CompatFlags::D051_ARMOR_STRIP_OPTION_CORROSIVE) && !sp {
        ba - ba * toggles.armor_strip
    } else {
        ba
    };
    let (hp_max, sh_max, a_raw_or_rounded) = if compat_exi {
        // D-043: default curves × the step factor on the absolute level, in f64, rounded to integers
        // (`Math.round(B·enemyEximus…(L))`, min.pretty.js@7bb6 L8103-8127).
        let lv = f64::from(level);
        let qf = f64::from(q);
        let lohi = (ka.lo, ka.hi);
        let lam = |i: usize, steps: &[(f64, f64, f64, f64)], top: f64| {
            compat_eximus_lambda(COMPAT_D043_CURVES[i], steps, top, lohi, lv, qf)
        };
        (
            js_round(bh * lam(0, &COMPAT_D043_STEP_HS, COMPAT_D043_TOP[0])),
            js_round(bs * lam(1, &COMPAT_D043_STEP_HS, COMPAT_D043_TOP[0])),
            js_round(ba_opt * lam(2, &COMPAT_D043_STEP_ARMOR, COMPAT_D043_TOP[1])),
        )
    } else {
        let a = pool_value(ctx, ba_opt, ka, q);
        let a = if compat.contains(CompatFlags::D045_SCALING_ARITHMETIC) {
            a // D-045: rounded, not floored
        } else {
            a.floor()
        };
        (pool_value(ctx, bh, kh, q), pool_value(ctx, bs, ks, q), a)
    };

    // D-514: P_party multiplies the health pool after E-5.3, after the integer rounding of D-045 (of D-043 on the
    // Eximus path) where that flag is on (`Math.round(Math.round(B·Λ·100)/100)·P`, min.pretty.js@7bb6 L8112-8114).
    let hp_max = if compat_party {
        hp_max * p_party
    } else {
        hp_max
    };

    // ---- E-5.8 initial armor ----
    let armor0 = if ba > 0.0 {
        if compat.contains(CompatFlags::D051_ARMOR_STRIP_OPTION_CORROSIVE) {
            // D-051: the inspiration's clamps reapply the option (min.pretty.js@7bb6 L8122-8123).
            let d = toggles.armor_strip;
            if a_raw_or_rounded > ARMOR_CAP {
                ARMOR_CAP * (1.0 - d)
            } else if a_raw_or_rounded > 0.0 && a_raw_or_rounded <= ARMOR_MIN {
                ARMOR_MIN * (1.0 - d)
            } else {
                a_raw_or_rounded
            }
        } else {
            a_raw_or_rounded.clamp(ARMOR_MIN, ARMOR_CAP)
        }
    } else {
        0.0
    };

    // ---- E-5.7 overguard ----
    let b_og = if eximus {
        if e.eximus.og {
            match e.eximus.overguard {
                Some(v) if v > 0.0 => v,
                _ => EXIMUS_OG_BASE,
            }
        } else {
            0.0
        }
    } else if e.overguard_context.is_none() || setup.context_overguard {
        e.overguard
    } else {
        0.0
    };
    let og_curve = &class.overguard;
    let mut og_max = if compat.contains(CompatFlags::D042_OVERGUARD_SCALING) {
        // D-042: f1 below Δ = lo, f2 from it, no smoothstep, Δ = L − L0 (min.pretty.js@7bb6 L7632-7644).
        let dq = u32::from(level - l0);
        let k = CurveCoeffs::of(og_curve);
        let term = if f64::from(dq) < og_curve.lo {
            k.f[0]
        } else {
            k.f[1]
        };
        if compat.contains(CompatFlags::D045_SCALING_ARITHMETIC) {
            // D-045: `n·f` or `r·f` in f64, unrounded.
            compat_term(term, f64::from(dq)) * b_og
        } else {
            scaled_value(b_og, level_multiplier(&k.with([term, term]).curve(), dq))
        }
    } else {
        pool_value(
            ctx,
            b_og,
            CurveCoeffs::of(og_curve),
            q_of(og_curve, level, l0),
        )
    };
    if mission == Some(MissionModifier::BolsteredBelligerents) {
        og_max = e.bolstered_og_factor.unwrap_or(1.0) * BOLSTERED_OG_OF_HP * hp_max;
    }

    // ---- E-5.16 T-23 shield strips (fight start) ----
    let shield_strip_immune = e.flags.contains(EnemyFlags::SHIELD_STRIP_IMMUNE);
    let mut flags = e.flags;
    if entropic {
        flags.insert(EnemyFlags::ABILITY_DEBUFF_IMMUNE); // 05 §4.5, §13.1 (orb active)
    }
    let ability_immune = flags.contains(EnemyFlags::ABILITY_DEBUFF_IMMUNE);
    let mut sh = sh_max;
    if !shield_strip_immune {
        let sd = &setup.squad_shield_disruption;
        let sum = aura_sum(sd.count, sd.coaction_drift, SHIELD_DISRUPTION_STRIP);
        sh *= 1.0 - sum.min(SHIELD_DISRUPTION_CAP);
        if !ability_immune {
            for s in &setup.shield_strips {
                sh *= 1.0 - s;
            }
        }
    }

    // ---- φ per layer (E-5.1, E-5.17, E-5.27) ----
    let is_object = flags.contains(EnemyFlags::IS_OBJECT);
    let mut phi_og = [1.0; N_DT];
    phi_og[DamageType::VOI.index()] = OG_VOID_FACTOR;
    let phi_body = if is_object {
        [1.0; N_DT]
    } else {
        let df = e.damage_faction.unwrap_or(e.faction);
        let mut p = e.type_mod_override.unwrap_or_else(|| {
            rules
                .factions
                .get(df.idx())
                .map_or([1.0; N_DT], |f| f.type_mods)
        });
        if let Some(res) = &e.resist {
            for (x, r) in p.iter_mut().zip(res) {
                *x *= 1.0 - r;
            }
        }
        for el in &setup.aura_prosecutor {
            for t in DamageType::ALL {
                if let Some(r) = prosecutor_res(*el, *t) {
                    p[t.index()] *= 1.0 - r;
                }
            }
        }
        p.map(|x| x.max(0.0))
    };
    let mut phi = [[1.0; N_DT]; Layer::N];
    phi[Layer::OG.index()] = phi_og;
    phi[Layer::SH.index()] = phi_body;
    phi[Layer::HP.index()] = phi_body;

    // ---- caps (03 E-3.2, 05 §4.4) ----
    let mut caps = [CAP_UNBOUNDED; N_ST];
    for s in StatusType::ALL {
        let i = s.index();
        let base = rules.status[i].cap.unwrap_or(CAP_UNBOUNDED);
        let mut c = e.caps[i].map_or(base, |ec| base.min(ec));
        if flags.contains(EnemyFlags::BOSS) && matches!(s, StatusType::COL | StatusType::BLA) {
            c = c.min(BOSS_COLD_BLAST_CAP);
        }
        caps[i] = c;
    }
    let mut caps_og = caps;
    if og_max > 0.0 {
        let col = StatusType::COL.index();
        caps_og[col] = caps_og[col].min(OG_COLD_CAP);
        if flags.contains(EnemyFlags::VIP) {
            let pun = StatusType::PUN.index();
            caps_og[pun] = caps_og[pun].min(VIP_PUNCTURE_CAP);
        }
    }

    // ---- E-5.15 bypass set ----
    let shield_bypass = if flags.contains(EnemyFlags::TOXIN_NULLIFY) {
        DamageTypeSet::empty()
    } else if flags.contains(EnemyFlags::TOXIN_BLOCKED) {
        DamageTypeSet::TRU
    } else {
        DamageTypeSet::TOX | DamageTypeSet::TRU
    };

    // ---- E-5.20 DR, 05 §15, T-28 ----
    let unique = toggles.unique_dr;
    let mut dr = [1.0; Layer::N];
    let mut status_dr = 0.0;
    let mut dr_class = DrClass::default();
    let mut dr_class_og = DrClass::default();
    let mut attenuation = None;
    let mut special_dr = None;
    if unique {
        for l in Layer::ALL {
            dr[l.index()] = 1.0 - e.innate_dr[l.index()];
        }
        status_dr = e.status_dr;
        dr_class = e.dr_class.clone();
        dr_class_og = e.dr_class_og.clone();
        match kind {
            Some(EximusKind::Entropic) => {
                dr_class.non_melee = stack_dr(dr_class.non_melee, ENTROPIC_NON_MELEE_DR);
            }
            Some(EximusKind::Guardian) => {
                dr_class.radial = stack_dr(dr_class.radial, GUARDIAN_RADIAL_DR);
                dr_class_og.radial = stack_dr(dr_class_og.radial, GUARDIAN_RADIAL_DR);
            }
            _ => {}
        }
        special_dr = e.special_dr;
        if let Some(def) = e
            .special_dr
            .and_then(|i| rules.special_dr.get(usize::from(i)))
        {
            if let Some(att) = &def.attenuation {
                if att.p_att.is_some() {
                    attenuation = Some(att.clone());
                    notes.insert(EnemyNotes::ATTENUATION);
                } else {
                    notes.insert(EnemyNotes::ATTENUATION_UNKNOWN);
                }
            }
            if def.dps_dr.is_some() {
                notes.insert(EnemyNotes::FLAT_DR);
            }
            if def.adaptation.is_some() {
                notes.insert(EnemyNotes::ADAPTATION);
            }
        }
    }
    let guardian_aura = setup.aura_guardian
        && !flags.contains(EnemyFlags::BOSS)
        && !flags.contains(EnemyFlags::GUARDIAN_AURA_IMMUNE)
        && kind != Some(EximusKind::Guardian);

    // ---- parts (05 §4.3) ----
    let default_parts;
    let part_list: &[wfd_model::BodyPart] = if e.parts.is_empty() {
        default_parts = faction_default_parts(rules, faction_slug(ctx, e.faction));
        &default_parts
    } else {
        &e.parts
    };
    let (hit, part_note) = select_part(part_list, &toggles.hit_location);
    notes.insert(part_note);
    let body = crate::enemy::parts::body_part(part_list);
    let mut parts: SmallVec<[ScaledPart; 2]> = SmallVec::new();
    let mut part_flags = [PartFlags::default(); 2];
    for (k, idx) in [hit, body].into_iter().enumerate() {
        parts.push(match idx {
            Some(i) => scaled_part(&part_list[i], unique),
            None => NO_PART,
        });
        if let Some(i) = idx {
            part_flags[k] = crate::enemy::parts::part_flags(&part_list[i]);
        }
    }
    if unique
        && (dr.iter().any(|f| *f < 1.0)
            || status_dr > 0.0
            || dr_class != DrClass::default()
            || dr_class_og != DrClass::default()
            || parts.iter().any(|p| p.part_dr > 0.0))
    {
        notes.insert(EnemyNotes::FLAT_DR);
    }

    // ---- E-5.26, §13.1, OQ-526 notes ----
    let shield_weapon_immune =
        flags.intersects(EnemyFlags::SHIELD_WEAPON_IMMUNE | EnemyFlags::SHIELD_DISPLAYED_TYPE);
    if shield_weapon_immune && sh > 0.0 {
        notes.insert(EnemyNotes::SHIELD_IMMUNE);
    }
    let shield_removed = shield_weapon_immune && setup.shield_removed_externally && sh > 0.0;
    if shield_removed {
        notes.insert(EnemyNotes::SHIELD_PHASE_SKIPPED);
    }
    if flags.contains(EnemyFlags::ABILITY_DEBUFF_DISPELLED) {
        notes.insert(EnemyNotes::ABILITY_DISPEL);
    }
    if flags.contains(EnemyFlags::ADVERSARY) {
        notes.insert(EnemyNotes::ADVERSARY);
    }

    let mut pools = [0.0; Layer::N];
    pools[Layer::OG.index()] = og_max;
    pools[Layer::SH.index()] = sh;
    pools[Layer::HP.index()] = hp_max;
    let shield_regen_possible = sh > 0.0
        && !shield_removed
        && !flags.intersects(EnemyFlags::SHIELD_NO_REGEN | EnemyFlags::SHIELD_NO_REGEN_AFTER_BREAK);
    let out = ScaledEnemy {
        enemy: setup.enemy,
        level,
        faction: e.faction,
        pools,
        armor0,
        phi,
        caps,
        caps_og,
        immune: e.immune,
        shield_bypass,
        dr,
        status_dr,
        dr_class,
        dr_class_og,
        attenuation,
        special_dr,
        unique_dr: unique,
        flags,
        guardian_aura,
        parts,
        is_object,
        shield_regen_possible,
        ext: ScaledEnemyExt {
            base_armor: ba,
            squad_cp: aura_sum(
                setup.squad_cp.count,
                setup.squad_cp.coaction_drift,
                CP_STRIP,
            ),
            hydroid: setup.armor_hydroid,
            flat_strip_rate: setup.flat_strip_rate,
            shield_removed,
            pt_shield_type: setup.pt_shield_type,
            squad_sd: aura_sum(
                setup.squad_shield_disruption.count,
                setup.squad_shield_disruption.coaction_drift,
                SHIELD_DISRUPTION_STRIP,
            ),
            notes,
            part_flags,
        },
    };
    touch_rows(ctx, e, setup, toggles, &out);
    out
}

/// Records the rows of the 00 §5 register whose code path [`scale_enemy`] takes for this scenario (engine.md §10
/// `touched_rows`, 08 §11.4: by feature presence, flag or not; the 05 §22 triggers): D-042 overguard (OG_max > 0),
/// D-043 an Eximus, D-044 and D-045 a level above L0, D-046 a faction table with a modifier ≠ 1, D-047 unique DR in
/// the record's data (with T-28 on or off), D-050 `toxin_blocked`, D-051 T-07 on an armored enemy, D-052 type
/// resistances, D-055 Steel Path flat bonuses, D-502 innate DR in the record's data, D-503 an armored target (A0 > 0)
/// with a hit or body part that has armor (the `armor` view floors on it), D-506 strip immunity on an armored enemy,
/// D-507 a mission modifier, D-508 shield-weapon or ability-debuff immunity, D-514 a squad factor P_party ≠ 1. D-501 and D-510 need the inspiration's
/// per-enemy lists and are not detected (T07-R2, ruled option (b): inert; an oracle-only table is T36's option (a));
/// the per-instance rows D-038, D-039, D-040 are
/// [`crate::enemy::instance_on_layer_types_with`]'s, D-048 and D-049 [`crate::enemy::route_layered`]'s.
#[allow(clippy::float_cmp)] // φ = 1 is an exact data value (05 §5.1)
fn touch_rows(
    ctx: &StageCtx,
    e: &Enemy,
    setup: &EnemyInstance,
    toggles: &Toggles,
    en: &ScaledEnemy,
) {
    let flags = en.flags;
    let q = en.level.saturating_sub(e.base_level);
    let ba = en.ext.base_armor;
    let touch = |cond: bool, row: &'static str| {
        if cond {
            ctx.trace.touch_row(row);
        }
    };
    let innate = e.innate_dr.iter().any(|x| *x > 0.0);
    let unique = innate
        || e.status_dr > 0.0
        || e.dr_class != DrClass::default()
        || e.dr_class_og != DrClass::default()
        || e.parts.iter().any(|p| p.part_dr > 0.0)
        || e.special_dr.is_some()
        || (setup.eximus && !setup.eximus_kind.is_generic());
    let faction_mods = {
        let df = e.damage_faction.unwrap_or(e.faction);
        let table = e
            .type_mod_override
            .or_else(|| ctx.rules.factions.get(df.idx()).map(|f| f.type_mods));
        !flags.contains(EnemyFlags::IS_OBJECT) && table.is_some_and(|t| t.iter().any(|x| *x != 1.0))
    };
    touch(en.pools[Layer::OG.index()] > 0.0, "D-042");
    touch(setup.eximus, "D-043");
    touch(q > 0, "D-044");
    touch(q > 0, "D-045");
    touch(faction_mods, "D-046");
    touch(unique, "D-047");
    touch(
        flags.intersects(EnemyFlags::TOXIN_BLOCKED | EnemyFlags::TOXIN_NULLIFY),
        "D-050",
    );
    touch(toggles.armor_strip > 0.0 && ba > 0.0, "D-051");
    touch(
        e.resist.is_some_and(|r| r.iter().any(|x| *x != 0.0)),
        "D-052",
    );
    touch(
        setup.steel_path && (e.sp_health_bonus > 0.0 || e.sp_shield_bonus > 0.0),
        "D-055",
    );
    touch(innate, "D-502");
    touch(
        en.armor0 > 0.0 && !en.is_object && en.ext.part_flags.iter().any(|f| !f.no_armor),
        "D-503",
    );
    touch(
        ba > 0.0 && flags.intersects(EnemyFlags::STRIP_IMMUNE | EnemyFlags::STRIP_IMMUNE_FLAT),
        "D-506",
    );
    touch(setup.mission.is_some(), "D-507");
    let party = party_factor(e, setup.party.max(1)) != 1.0;
    touch(party, "D-514");
    touch(
        flags.intersects(
            EnemyFlags::SHIELD_WEAPON_IMMUNE
                | EnemyFlags::SHIELD_DISPLAYED_TYPE
                | EnemyFlags::ABILITY_DEBUFF_IMMUNE,
        ),
        "D-508",
    );
}

/// A part of no effect (P = 1, h = 1), for a record whose part list is empty and has no faction default.
const NO_PART: ScaledPart = ScaledPart {
    multiplier: 1.0,
    headcrit: 1.0,
    tier_add: 0,
    weak_point: false,
    headshot: false,
    non_body: false,
    crit_disabled: false,
    part_dr: 0.0,
};

/// P_party of 05 E-5.6: `party_scaling[min(n, len) − 1]` (P_5 = P_6 = P_4 for the four-entry tables), 1 without.
pub fn party_factor(e: &Enemy, n: u8) -> f64 {
    match &e.party_scaling {
        Some(t) if !t.is_empty() => t[usize::from(n.max(1)).min(t.len()) - 1],
        _ => 1.0,
    }
}

/// Σ v·aura_str over `count` squad auras of which `cd` are worn with Coaction Drift (aura_str 1.15, else 1; 05
/// E-5.10, E-5.16).
fn aura_sum(count: u8, cd: u8, v: f64) -> f64 {
    let cd = cd.min(count);
    v * f64::from(count - cd) + v * COACTION_DRIFT_AURA_STR * f64::from(cd)
}

/// Two damage reductions on one class: `1 − (1 − a)·(1 − b)` (05 E-5.20 stacks DR multiplicatively).
fn stack_dr(a: f64, b: f64) -> f64 {
    1.0 - (1.0 - a) * (1.0 - b)
}

/// ρ^res_t of one Prosecutor aura of element `el` (05 E-5.27): 1 on the physical and primary-element types other
/// than `el`, 0.85 on the combined elements, −1 on `el`, none on VOI, TAU, TRU, FIN, CIN.
fn prosecutor_res(el: DamageType, t: DamageType) -> Option<f64> {
    use DamageType::*;
    if t == el {
        return Some(PROSECUTOR_RES_OWN);
    }
    match t {
        IMP | PUN | SLA | HEA | COL | ELE | TOX => Some(PROSECUTOR_RES_PRIMARY),
        BLA | COR | GAS | MAG | RAD | VIR => Some(PROSECUTOR_RES_COMBINED),
        _ => None,
    }
}

// Exact comparisons are the contract of these vectors (binary32 bit for bit, 05 §24; exact data values).
#[cfg(test)]
#[allow(clippy::float_cmp)]
pub(crate) mod tests {
    use super::*;
    use wfd_model::{Rules, SquadAuras};

    pub(crate) fn rules() -> Rules {
        serde_json::from_str(include_str!("../../../../data/fixtures/mini/rules.json")).unwrap()
    }

    fn enemies(file: &str) -> Vec<Enemy> {
        let s = match file {
            "grineer" => include_str!("../../../../data/fixtures/mini/enemies/grineer.json"),
            "corpus" => include_str!("../../../../data/fixtures/mini/enemies/corpus.json"),
            "orokin" => include_str!("../../../../data/fixtures/mini/enemies/orokin.json"),
            "infestation" => {
                include_str!("../../../../data/fixtures/mini/enemies/infestation.json")
            }
            _ => unreachable!(),
        };
        serde_json::from_str(s).unwrap()
    }

    /// A fixture enemy by the last segment of its unique name.
    pub(crate) fn enemy(file: &str, slug: &str) -> Enemy {
        enemies(file)
            .into_iter()
            .find(|e| e.unique_name.as_str().ends_with(&format!("/{slug}")))
            .unwrap()
    }

    pub(crate) fn setup(e: &Enemy, level: u16) -> EnemyInstance {
        EnemyInstance {
            enemy: e.id,
            level,
            steel_path: false,
            eximus: false,
            party: 1,
            mission: None,
            context_overguard: false,
            eximus_kind: EximusKind::Generic,
            armor_hydroid: false,
            squad_cp: SquadAuras::default(),
            squad_shield_disruption: SquadAuras::default(),
            shield_strips: Vec::new(),
            flat_strip_rate: 0.0,
            aura_guardian: false,
            aura_prosecutor: Vec::new(),
            shield_removed_externally: true,
            pt_shield_type: None,
        }
    }

    /// A record built on the fixture Lancer (Grineer, health 100, armor 100, L0 1) with other base values.
    pub(crate) fn custom(health: f64, shield: f64, armor: f64, l0: u16) -> Enemy {
        let mut e = enemy("grineer", "lancer");
        e.health = health;
        e.shield = shield;
        e.armor = armor;
        e.base_level = l0;
        e.eximus.health = None;
        e.damage_faction = None;
        e
    }

    fn scale(rules: &Rules, e: &Enemy, s: &EnemyInstance) -> ScaledEnemy {
        let ctx = StageCtx::new(rules, CompatFlags::empty());
        try_scale_enemy(&ctx, e, s, &Toggles::default()).unwrap()
    }

    fn hp(en: &ScaledEnemy) -> f64 {
        en.pools[Layer::HP.index()]
    }
    fn sh(en: &ScaledEnemy) -> f64 {
        en.pools[Layer::SH.index()]
    }
    fn og(en: &ScaledEnemy) -> f64 {
        en.pools[Layer::OG.index()]
    }

    fn class(rules: &Rules, name: &str) -> ScalingClass {
        rules
            .scaling
            .iter()
            .find(|c| &*c.name == name)
            .unwrap()
            .clone()
    }

    use wfd_model::ScalingClass;

    /// 00 §3.8 step 1 and TV-05-03: Lancer L 100 Steel Path: HP 73,621.375, A0 1355, DR 0.637574 (bit-exact f32).
    #[test]
    fn enemy_worked_example_step_1_lancer() {
        let r = rules();
        let e = enemy("grineer", "lancer");
        let mut s = setup(&e, 100);
        s.steel_path = true;
        let en = scale(&r, &e, &s);
        let g = class(&r, "grineer");
        assert_eq!(
            f64::from(level_multiplier(&g.health, 99)),
            294.4855041503906
        );
        assert_eq!(hp(&en), 73621.375);
        assert_eq!(
            f64::from(level_multiplier(&g.armor, 99)),
            13.554122924804688
        );
        assert_eq!(en.armor0, 1355.0);
        assert!((crate::enemy::armor_dr(en.armor0) - 0.637574).abs() < 5e-7);
        assert_eq!(sh(&en), 0.0);
        assert_eq!(og(&en), 0.0);
    }

    /// TV-05-01, TV-05-02: Corrupted Heavy Gunner L 1000 SP: Λ_H 1212.544921875, HP 2121953.5 (normal path
    /// 848781.4375); armor A_raw 35851.98828125 → A0 2700.
    #[test]
    fn enemy_tv_05_01_and_02_corrupted_heavy_gunner() {
        let r = rules();
        let e = enemy("orokin", "corrupted_heavy_gunner");
        let o = class(&r, "orokin");
        assert_eq!(f64::from(level_multiplier(&o.health, 992)), 1212.544921875);
        assert_eq!(f64::from(level_multiplier(&o.armor, 992)), 71.7039794921875);
        assert_eq!(
            scaled_value(500.0, level_multiplier(&o.armor, 992)),
            35851.98828125
        );
        let mut s = setup(&e, 1000);
        s.steel_path = true;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 2121953.5);
        assert_eq!(en.armor0, 2700.0);
        s.steel_path = false;
        assert_eq!(hp(&scale(&r, &e, &s)), 848781.4375);
    }

    /// TV-05-04: smoothstep inside the transition (q = 72 and 75).
    #[test]
    fn enemy_tv_05_04_smoothstep() {
        let r = rules();
        let e = custom(100.0, 0.0, 0.0, 1);
        let g = class(&r, "grineer");
        assert_eq!(f64::from(level_multiplier(&g.health, 72)), 141.666015625);
        assert_eq!(hp(&scale(&r, &e, &setup(&e, 73))), 14166.6015625);
        assert_eq!(
            f64::from(level_multiplier(&g.health, 75)),
            191.98114013671875
        );
        assert_eq!(hp(&scale(&r, &e, &setup(&e, 76))), 19198.11328125);
    }

    /// TV-05-05: Eximus Heavy Gunner L 58: HP 82304.5390625 (non-Eximus 18289.8984375), A0 2700, OG 118709.6015625.
    #[test]
    fn enemy_tv_05_05_eximus_heavy_gunner() {
        let r = rules();
        let e = enemy("grineer", "heavy_gunner");
        let mut s = setup(&e, 58);
        assert_eq!(hp(&scale(&r, &e, &s)), 18289.8984375);
        s.eximus = true;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 82304.5390625);
        assert_eq!(en.armor0, 2700.0);
        assert_eq!(og(&en), 118709.6015625);
        // q = L − L0 instead (the gadget's reading, OQ-009): 105505.953125.
        let mut c = class(&r, "grineer").overguard;
        c.q_from_level_one = false;
        assert_eq!(scaled_value(12.0, level_multiplier(&c, 50)), 105505.953125);
    }

    /// TV-05-06: the overguard smoothstep, q_OG = 44 … 50.
    #[test]
    fn enemy_tv_05_06_overguard_smoothstep() {
        let r = rules();
        let c = class(&r, "grineer").overguard;
        for (q, lam, og) in [
            (44, 5623.14404296875, 67477.7265625),
            (45, 6151.9375, 73823.25),
            (46, 6866.88232421875, 82402.5859375),
            (47, 7670.92431640625, 92051.09375),
        ] {
            assert_eq!(f64::from(level_multiplier(&c, q)), lam, "q {q}");
            assert_eq!(scaled_value(12.0, level_multiplier(&c, q)), og, "q {q}");
        }
        assert_eq!(scaled_value(12.0, level_multiplier(&c, 50)), 105505.953125);
        // Through scale_enemy: an Eximus at L = q + 1.
        let e = enemy("grineer", "heavy_gunner");
        let mut s = setup(&e, 46);
        s.eximus = true;
        assert_eq!(og(&scale(&r, &e, &s)), 73823.25);
    }

    /// TV-05-07: binary32 at extreme levels.
    #[test]
    fn enemy_tv_05_07_extreme_levels() {
        let r = rules();
        let e = enemy("orokin", "corrupted_heavy_gunner");
        let mut s = setup(&e, 1000);
        s.steel_path = true;
        s.eximus = true;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 7275269.5);
        assert_eq!(og(&en), 1562112.0);
        let c = class(&r, "orokin").overguard;
        assert_eq!(f64::from(level_multiplier(&c, 999)), 130176.0);
        assert_eq!(scaled_value(12.0, level_multiplier(&c, 992)), 1552896.0);
        assert_eq!(f64::from(level_multiplier(&c, 9998)), 1048576.0);
        assert_eq!(scaled_value(12.0, level_multiplier(&c, 9998)), 12582912.0);
    }

    /// TV-05-08: Elite Crewman L 200 SP: HP 68092.4140625, SH 42272.640625.
    #[test]
    fn enemy_tv_05_08_shielded_corpus() {
        let r = rules();
        let e = enemy("corpus", "elite_crewman");
        let mut s = setup(&e, 200);
        s.steel_path = true;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 68092.4140625);
        assert_eq!(sh(&en), 42272.640625);
        assert_eq!(en.armor0, 0.0);
    }

    /// TV-05-09: the Steel Path flat bonus before ×2.5 (Juggernaut, Infested C2 16.0998).
    #[test]
    fn enemy_tv_05_09_steel_path_flat_bonus() {
        let r = rules();
        let mut e = custom(900.0, 0.0, 200.0, 15);
        e.scaling = 2; // infested
        e.sp_health_bonus = 1800.0;
        let mut s = setup(&e, 115);
        s.steel_path = true;
        let en = scale(&r, &e, &s);
        assert_eq!(
            f64::from(level_multiplier(&class(&r, "infested").health, 100)),
            444.42535400390625
        );
        assert_eq!(hp(&en), 2999871.25);
        assert_eq!(en.armor0, 2700.0);
    }

    /// TV-05-18: squad scaling (Demolisher family) and the mission factors on health.
    #[test]
    fn enemy_tv_05_18_squad_scaling() {
        let r = rules();
        let mut demo = custom(1000.0, 0.0, 0.0, 1);
        demo.party_scaling = Some(vec![1.0, 1.5, 2.0, 3.0]);
        for (n, want) in [(1, 1000.0), (2, 1500.0), (3, 2000.0), (4, 3000.0)] {
            let mut s = setup(&demo, 1);
            s.party = n;
            assert_eq!(hp(&scale(&r, &demo, &s)), want, "n {n}");
        }
        let regular = custom(1000.0, 0.0, 0.0, 1);
        let mut s = setup(&regular, 1);
        s.party = 4;
        assert_eq!(hp(&scale(&r, &regular, &s)), 1000.0);
        s.mission = Some(MissionModifier::ArchonHunt);
        assert_eq!(hp(&scale(&r, &regular, &s)), 4000.0);
        let mut s = setup(&demo, 1);
        s.mission = Some(MissionModifier::Icebind);
        s.party = 6;
        assert_eq!(hp(&scale(&r, &demo, &s)), 27000.0);
    }

    /// TV-05-19: Eximus with shields (Elite Crewman L 50 and L 11) and without shield or armor (Charger L 30).
    #[test]
    fn enemy_tv_05_19_eximus_shield_and_bare() {
        let r = rules();
        let e = enemy("corpus", "elite_crewman");
        let mut s = setup(&e, 50);
        s.eximus = true;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 64448.43359375);
        assert_eq!(sh(&en), 13014.9404296875);
        s.eximus = false;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 6429.7431640625);
        assert_eq!(sh(&en), 2980.520751953125);
        // L 11 (d = 10): B_H = 252.5, B_S = 165; q = 10.
        let mut s = setup(&e, 11);
        s.eximus = true;
        let en = scale(&r, &e, &s);
        let lh = level_multiplier(&class(&r, "corpus").health, 10);
        let ls = level_multiplier(&class(&r, "corpus").shield, 10);
        assert_eq!(hp(&en), scaled_value(252.5, lh));
        assert_eq!(sh(&en), scaled_value(165.0, ls));
        // Charger (Infested, health 80, L0 1) at L 30, Eximus: B_H = 643.125, HP 18872.068359375.
        let mut charger = custom(80.0, 0.0, 0.0, 1);
        charger.scaling = 2;
        charger.eximus.health = None;
        let mut s = setup(&charger, 30);
        s.eximus = true;
        assert_eq!(hp(&scale(&r, &charger, &s)), 18872.068359375);
        s.eximus = false;
        assert_eq!(hp(&scale(&r, &charger, &s)), 2347.5458984375);
    }

    /// TV-05-20: Commandeered Ash Prime (Anarchs: Orokin health class, shield 0.02/1.75/2.0/0.75) with SP flat
    /// health and shield bonuses.
    #[test]
    fn enemy_tv_05_20_commandeered_prime() {
        let r = rules();
        let mut e = custom(15000.0, 1750.0, 50.0, 1);
        e.scaling = 3; // orokin (health Orokin, shield 2.0 as the module's Anarchs key)
        e.sp_health_bonus = 10000.0;
        e.sp_shield_bonus = 10000.0;
        e.flags = EnemyFlags::BOSS | EnemyFlags::STRIP_IMMUNE_FLAT;
        let mut s = setup(&e, 170);
        s.steel_path = true;
        let en = scale(&r, &e, &s);
        assert_eq!(hp(&en), 22589928.0);
        assert_eq!(sh(&en), 2783114.75);
        assert_eq!(en.armor0, 987.0);
        assert_eq!(en.flat_factor(500.0), 1.0);
    }

    /// TV-05-21: the armor floor of 200 and absent armor.
    #[test]
    fn enemy_tv_05_21_armor_floor() {
        let r = rules();
        let flayer = custom(100.0, 0.0, 10.0, 1);
        for (lvl, a0) in [(1, 200.0), (100, 200.0), (174, 200.0), (175, 201.0)] {
            assert_eq!(
                scale(&r, &flayer, &setup(&flayer, lvl)).armor0,
                a0,
                "L {lvl}"
            );
        }
        let g = class(&r, "grineer");
        assert_eq!(
            scaled_value(10.0, level_multiplier(&g.armor, 173)),
            200.80711364746094
        );
        assert_eq!(
            scaled_value(10.0, level_multiplier(&g.armor, 174)),
            201.63372802734375
        );
        let crewman = enemy("corpus", "elite_crewman");
        assert_eq!(scale(&r, &crewman, &setup(&crewman, 500)).armor0, 0.0);
        let lancer = enemy("grineer", "lancer");
        assert_eq!(scale(&r, &lancer, &setup(&lancer, 1)).armor0, 200.0);
    }

    /// TV-05-27 (b): four Shield Disruptions with Coaction Drift (Σ 0.828 → cap 0.80) and one ability shield strip;
    /// `shield_strip_immune` targets keep their shield.
    #[test]
    fn enemy_tv_05_27_shield_strips() {
        let r = rules();
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b;
        // Four Shield Disruptions worn with Coaction Drift need five players (The Icebind): base shield 1250 × (3 + 5)
        // = SH_max 10000 at q = 0.
        let mut e = custom(100.0, 1250.0, 0.0, 1);
        e.scaling = 1;
        let mut s = setup(&e, 1);
        s.mission = Some(MissionModifier::Icebind);
        s.party = 5;
        assert_eq!(sh(&scale(&r, &e, &s)), 10000.0);
        s.squad_shield_disruption = SquadAuras {
            count: 4,
            coaction_drift: 4,
        };
        assert!(near(sh(&scale(&r, &e, &s)), 2000.0));
        s.shield_strips = vec![0.5];
        assert!(near(sh(&scale(&r, &e, &s)), 1000.0));
        // Three auras with Coaction Drift: 3·0.18·1.15 = 0.621, below the cap.
        s.shield_strips.clear();
        s.squad_shield_disruption.count = 3;
        s.squad_shield_disruption.coaction_drift = 3;
        assert!(near(sh(&scale(&r, &e, &s)), 10000.0 * (1.0 - 0.621)));
        // `shield_strip_immune` (Eidolon, Profit-Taker): 10000.
        s.shield_strips = vec![0.5];
        e.flags = EnemyFlags::SHIELD_STRIP_IMMUNE;
        assert_eq!(sh(&scale(&r, &e, &s)), 10000.0);
        // Ability shield strips are gated by ability_debuff_immune = all (13.1), the aura is not.
        e.flags = EnemyFlags::ABILITY_DEBUFF_IMMUNE;
        s.squad_shield_disruption = SquadAuras {
            count: 1,
            coaction_drift: 0,
        };
        assert!(near(sh(&scale(&r, &e, &s)), 8200.0));
    }

    /// E-5.16 with the build's own Shield Disruption (`shield_strip_aura`, CONTRACTS.md "T19"): it joins the squad's
    /// auras under the shared cap 0.80 (three squad auras with Coaction Drift 0.621 plus one own aura 0.18 → 0.80).
    #[test]
    fn enemy_own_shield_disruption_joins_the_cap() {
        let r = rules();
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b;
        let mut e = custom(100.0, 1250.0, 0.0, 1);
        e.scaling = 1;
        let mut s = setup(&e, 1);
        s.mission = Some(MissionModifier::Icebind);
        s.party = 5;
        let none = scale(&r, &e, &s);
        assert!(near(
            none.layered_pools_with_aura(0.0, 0.0, 0.18).sh,
            10000.0 * 0.82
        ));
        assert_eq!(
            none.layered_pools_with_aura(0.0, 0.0, 0.0),
            none.layered_pools(0.0, 0.0)
        );
        s.squad_shield_disruption = SquadAuras {
            count: 3,
            coaction_drift: 3,
        };
        let en = scale(&r, &e, &s);
        assert!(near(en.ext.squad_sd, 0.621));
        assert!(near(en.layered_pools_with_aura(0.0, 0.0, 0.18).sh, 2000.0));
        assert!(near(en.layered_pools_with_aura(0.5, 0.0, 0.18).sh, 1000.0));
        e.flags = EnemyFlags::SHIELD_STRIP_IMMUNE;
        let imm = scale(&r, &e, &s);
        assert_eq!(imm.layered_pools_with_aura(0.0, 0.0, 0.18).sh, 10000.0);
    }

    /// TV-05-28: Icebind and Empowered factors (Lancer armor, health 1000).
    #[test]
    fn enemy_tv_05_28_icebind_and_empowered() {
        let r = rules();
        let lancer = enemy("grineer", "lancer");
        let lam = level_multiplier(&class(&r, "grineer").armor, 10);
        assert_eq!(f64::from(lam), 1.2811706066131592);
        let mut s = setup(&lancer, 11);
        assert_eq!(scale(&r, &lancer, &s).armor0, 200.0);
        s.mission = Some(MissionModifier::Icebind);
        for (n, a0) in [(1, 512.0), (4, 896.0), (6, 1153.0)] {
            s.party = n;
            assert_eq!(scale(&r, &lancer, &s).armor0, a0, "n {n}");
        }
        let mut s = setup(&lancer, 100);
        s.mission = Some(MissionModifier::Icebind);
        assert_eq!(scale(&r, &lancer, &s).armor0, 2700.0);
        let e = custom(1000.0, 0.0, 0.0, 1);
        let mut s = setup(&e, 1);
        s.mission = Some(MissionModifier::Empowered);
        for (n, want) in [(1, 2500.0), (2, 3000.0), (3, 3500.0), (4, 4000.0)] {
            s.party = n;
            assert_eq!(hp(&scale(&r, &e, &s)), want);
        }
        s.party = 5;
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        assert!(matches!(
            try_scale_enemy(&ctx, &e, &s, &Toggles::default()),
            Err(EngineError::InvalidBuild(_))
        ));
    }

    /// TV-05-30: the level domain: q = 0 gives Λ = 1; L < L0 is rejected; Lancer at L 9999.
    #[test]
    fn enemy_tv_05_30_level_domain() {
        let r = rules();
        let g = class(&r, "grineer");
        for c in [&g.health, &g.shield, &g.armor] {
            assert_eq!(level_multiplier(c, 0), 1.0);
        }
        let e = enemy("grineer", "heavy_gunner");
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let s = setup(&e, 7);
        let Err(EngineError::InvalidBuild(m)) = try_scale_enemy(&ctx, &e, &s, &Toggles::default())
        else {
            panic!("L < L0 accepted");
        };
        assert!(m[0].key == DocKey::ValueRange);
        assert_eq!(hp(&scale(&r, &e, &setup(&e, 8))), 300.0);
        let lancer = enemy("grineer", "lancer");
        assert_eq!(f64::from(level_multiplier(&g.health, 9998)), 8142.0);
        assert_eq!(hp(&scale(&r, &lancer, &setup(&lancer, 9999))), 814200.0);
        assert!(
            try_scale_enemy(&ctx, &lancer, &setup(&lancer, 10000), &Toggles::default()).is_err()
        );
    }

    /// E-5.7 and 05 §7.5: context-only overguard (Dax Malleus), `eximus_og = false`, the Eximus override, and
    /// `bolstered_belligerents` with `bolstered_og_factor` (Techrot Babau 0.25).
    #[test]
    fn enemy_overguard_rules() {
        let r = rules();
        let mut e = custom(1000.0, 0.0, 0.0, 1);
        e.overguard = 8.0;
        e.overguard_context = Some("Only in The Undercroft/The Circuit".into());
        let mut s = setup(&e, 1);
        assert_eq!(og(&scale(&r, &e, &s)), 0.0);
        s.context_overguard = true;
        assert_eq!(og(&scale(&r, &e, &s)), 8.0);
        let mut s = setup(&e, 1);
        s.eximus = true;
        e.eximus.og = false;
        assert_eq!(og(&scale(&r, &e, &s)), 0.0);
        e.eximus.og = true;
        e.eximus.overguard = Some(24.0);
        assert_eq!(og(&scale(&r, &e, &s)), 24.0);
        let mut s = setup(&e, 1);
        s.mission = Some(MissionModifier::BolsteredBelligerents);
        assert_eq!(og(&scale(&r, &e, &s)), 500.0);
        e.bolstered_og_factor = Some(0.25);
        assert_eq!(og(&scale(&r, &e, &s)), 125.0);
    }

    /// TV-05-11 (a), TV-05-22, TV-05-23 (a), TV-05-43: φ' on health from the damage faction, the type resistances
    /// and the Prosecutor auras; overguard φ is 1 except Void.
    #[test]
    fn enemy_phi_faction_resistance_and_auras() {
        let r = rules();
        let kuva = enemy("grineer", "kuva_trokarian");
        let en = scale(&r, &kuva, &setup(&kuva, 20));
        let p = en.phi[Layer::HP.index()];
        assert_eq!(
            (
                p[DamageType::HEA.index()],
                p[DamageType::COR.index()],
                p[DamageType::IMP.index()]
            ),
            (0.5, 1.5, 1.5)
        );
        assert_eq!(en.phi[Layer::OG.index()][DamageType::VOI.index()], 1.5);
        assert_eq!(en.phi[Layer::OG.index()][DamageType::IMP.index()], 1.0);
        // TV-05-22: Corrupted Jackal (Orokin) with override "Corpus" takes Corpus modifiers.
        let mut jackal = enemy("orokin", "corrupted_heavy_gunner");
        jackal.damage_faction = Some(FactionId(2));
        let p = scale(&r, &jackal, &setup(&jackal, 8)).phi[Layer::HP.index()];
        assert_eq!(
            (p[DamageType::PUN.index()], p[DamageType::VIR.index()]),
            (1.5, 1.0)
        );
        // TV-05-22: Jordas Golem (override "" → Neutral): W = PUN 100, IMP 100, VIR 100 gives 300 (`health` view).
        let mut rn = r.clone();
        rn.factions.push(wfd_model::Faction {
            id: FactionId(rn.factions.len() as u8),
            slug: "neutral".into(),
            name: wfd_model::NameKey::new("Neutral"),
            type_mods: [1.0; N_DT],
            bane_of: SmallVec::new(),
            weakness: None,
            scaling_family: 4,
        });
        let mut golem = custom(1000.0, 0.0, 100.0, 1);
        golem.damage_faction = Some(FactionId((rn.factions.len() - 1) as u8));
        let en = scale(&rn, &golem, &setup(&golem, 1));
        let mut w = [0.0; N_DT];
        for t in [DamageType::PUN, DamageType::IMP, DamageType::VIR] {
            w[t.index()] = 100.0;
        }
        let ctx = StageCtx::new(&rn, CompatFlags::empty());
        let health_view = crate::enemy::HitTerms::default().health_view();
        let st = crate::enemy::TargetStateView::default();
        let d = crate::enemy::instance_on_layer_with(&ctx, &w, Layer::HP, &st, &health_view, &en);
        assert_eq!(d, 300.0);
        // TV-05-23 (a): Hyekka type_res[HEA] = 0.8 on Grineer: φ'_HEA = 0.2 (f64 0.19999999999999996).
        let mut hyekka = enemy("grineer", "lancer");
        let mut res = [0.0; N_DT];
        res[DamageType::HEA.index()] = 0.8;
        hyekka.resist = Some(res);
        let p = scale(&r, &hyekka, &setup(&hyekka, 1)).phi[Layer::HP.index()];
        assert_eq!(100.0 * p[DamageType::HEA.index()], 19.999999999999996);
        // TV-05-39: type resistances stay with T-28 off (05 §15.5).
        let off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let p = scale_enemy(&ctx, &hyekka, &setup(&hyekka, 1), &off).phi[Layer::HP.index()];
        assert_eq!(100.0 * p[DamageType::HEA.index()], 19.999999999999996);
        // TV-05-43: Prosecutor auras.
        let lancer = enemy("grineer", "lancer");
        let mut s = setup(&lancer, 1);
        s.aura_prosecutor = vec![DamageType::HEA];
        let p = scale(&r, &lancer, &s).phi[Layer::HP.index()];
        let w = [
            (DamageType::IMP, 0.0),
            (DamageType::HEA, 2.0),
            (DamageType::VOI, 1.0),
            (DamageType::TOX, 0.0),
        ];
        for (t, f) in w {
            assert_eq!(p[t.index()], f, "{t:?}");
        }
        assert!((100.0 * p[DamageType::COR.index()] - 22.5).abs() < 1e-12);
        s.aura_prosecutor = vec![DamageType::HEA, DamageType::HEA];
        let p = scale(&r, &lancer, &s).phi[Layer::HP.index()];
        assert_eq!(p[DamageType::HEA.index()], 4.0);
        assert!((100.0 * p[DamageType::COR.index()] - 3.375).abs() < 1e-12);
        // The overguard row has no type resistance.
        assert_eq!(
            scale(&r, &lancer, &s).phi[Layer::OG.index()][DamageType::IMP.index()],
            1.0
        );
    }

    /// 03 E-3.2 and 05 §4.4: caps with and without overguard; boss caps; the fixture Hemocyte (boss, status ALL).
    #[test]
    fn enemy_caps_and_tv_05_34_35() {
        let r = rules();
        let hg = enemy("grineer", "heavy_gunner");
        let mut s = setup(&hg, 58);
        let col = StatusType::COL.index();
        let pun = StatusType::PUN.index();
        let en = scale(&r, &hg, &s);
        assert_eq!((en.caps[col], en.caps_og[col]), (10, 10));
        s.eximus = true;
        let en = scale(&r, &hg, &s);
        assert_eq!((en.caps[col], en.caps_og[col]), (10, OG_COLD_CAP));
        assert_eq!(en.caps_og[pun], 5);
        let mut vip = hg.clone();
        vip.flags = EnemyFlags::VIP;
        assert_eq!(scale(&r, &vip, &s).caps_og[pun], VIP_PUNCTURE_CAP);
        // TV-05-35: an ordinary boss: VIR 10, COR 10, COL 4, BLA 4.
        let mut boss = hg.clone();
        boss.flags = EnemyFlags::BOSS;
        let en = scale(&r, &boss, &setup(&boss, 10));
        let c = |t: StatusType| en.caps[t.index()];
        assert_eq!(
            (
                c(StatusType::VIR),
                c(StatusType::COR),
                c(StatusType::COL),
                c(StatusType::BLA)
            ),
            (10, 10, 4, 4)
        );
        assert_eq!(c(StatusType::SLA), CAP_UNBOUNDED);
        // An Acolyte row: every status 4, IMP 3 (data caps win below the base cap).
        let mut acolyte = hg.clone();
        acolyte.caps = [Some(4); N_ST];
        acolyte.caps[StatusType::IMP.index()] = Some(3);
        let en = scale(&r, &acolyte, &setup(&acolyte, 10));
        assert_eq!(
            (
                en.caps[StatusType::IMP.index()],
                en.caps[StatusType::SLA.index()]
            ),
            (3, 4)
        );
        let hemo = enemy("infestation", "hemocyte");
        let en = scale(&r, &hemo, &setup(&hemo, 1));
        assert_eq!(en.immune, StatusSet::all());
        assert_eq!(en.caps[col], 4);
    }

    /// 05 E-5.15, §13.1, §4.5, E-5.27: bypass sets, the Entropic and Guardian Eximus rows, the Guardian aura
    /// exceptions, T-28 off, and the special-DR entry of the fixture Hemocyte.
    #[test]
    fn enemy_flags_dr_and_t28() {
        let r = rules();
        let lancer = enemy("grineer", "lancer");
        let en = scale(&r, &lancer, &setup(&lancer, 1));
        assert_eq!(en.shield_bypass, DamageTypeSet::TOX | DamageTypeSet::TRU);
        let mut hound = lancer.clone();
        hound.flags = EnemyFlags::TOXIN_BLOCKED;
        assert_eq!(
            scale(&r, &hound, &setup(&hound, 1)).shield_bypass,
            DamageTypeSet::TRU
        );
        let mut treasurer = lancer.clone();
        treasurer.flags = EnemyFlags::TOXIN_NULLIFY;
        treasurer.innate_dr = [0.0, 0.99, 0.98];
        let en = scale(&r, &treasurer, &setup(&treasurer, 1));
        assert!(en.shield_bypass.is_empty());
        assert!((en.dr[Layer::SH.index()] - 0.01).abs() < 1e-15);
        assert!(en.ext.notes.contains(EnemyNotes::FLAT_DR));
        let t28_off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let en = scale_enemy(&ctx, &treasurer, &setup(&treasurer, 1), &t28_off);
        assert_eq!(en.dr, [1.0; 3]);
        assert!(!en.ext.notes.contains(EnemyNotes::FLAT_DR));
        // Entropic: base armor 50, non-melee DR 0.9, ability-debuff immune; Guardian: radial DR on SH, HP and OG.
        let mut s = setup(&lancer, 1);
        s.eximus = true;
        s.eximus_kind = EximusKind::Entropic;
        let en = scale(&r, &lancer, &s);
        assert_eq!(en.ext.base_armor, 50.0);
        assert_eq!(en.armor0, 200.0);
        assert_eq!(en.dr_class.non_melee, 0.90);
        assert!(en.flags.contains(EnemyFlags::ABILITY_DEBUFF_IMMUNE));
        s.eximus_kind = EximusKind::Guardian;
        s.aura_guardian = true;
        let en = scale(&r, &lancer, &s);
        assert_eq!((en.dr_class.radial, en.dr_class_og.radial), (0.90, 0.90));
        assert!(
            !en.guardian_aura,
            "a Guardian Eximus is not affected by its own kind's aura"
        );
        s.eximus = false;
        assert!(scale(&r, &lancer, &s).guardian_aura);
        let mut boss = lancer.clone();
        boss.flags = EnemyFlags::BOSS;
        assert!(!scale(&r, &boss, &s).guardian_aura);
        let mut demo = lancer.clone();
        demo.flags = EnemyFlags::GUARDIAN_AURA_IMMUNE;
        assert!(!scale(&r, &demo, &s).guardian_aura);
        // The aura stays with T-28 off (05 §15.5).
        assert!(scale_enemy(&ctx, &lancer, &s, &t28_off).guardian_aura);
        // Hemocyte: attenuation {0.05, HP} with T-28 on; none with it off.
        let hemo = enemy("infestation", "hemocyte");
        let en = scale(&r, &hemo, &setup(&hemo, 1));
        assert_eq!(en.attenuation.as_ref().and_then(|a| a.p_att), Some(0.05));
        assert!(en.ext.notes.contains(EnemyNotes::ATTENUATION));
        let en = scale_enemy(&ctx, &hemo, &setup(&hemo, 1), &t28_off);
        assert!(en.attenuation.is_none() && en.special_dr.is_none());
        // Hemocyte's body is its head weak spot (TV-05-41).
        assert_eq!((en.parts[1].multiplier, en.parts[1].headcrit), (1.0, 2.0));
    }

    /// 05 E-5.26: shields that weapons cannot damage start the layered pass at 0 by default (TV-05-40).
    #[test]
    fn enemy_shield_weapon_immune_start() {
        let r = rules();
        let mut e = custom(1000.0, 500.0, 0.0, 1);
        e.flags = EnemyFlags::SHIELD_WEAPON_IMMUNE;
        let mut s = setup(&e, 1);
        let en = scale(&r, &e, &s);
        assert!(
            en.ext
                .notes
                .contains(EnemyNotes::SHIELD_PHASE_SKIPPED | EnemyNotes::SHIELD_IMMUNE)
        );
        assert_eq!(en.layered_pools(0.0, 0.0).sh, 0.0);
        s.shield_removed_externally = false;
        let en = scale(&r, &e, &s);
        assert_eq!(en.layered_pools(0.0, 100.0).sh, 400.0);
    }

    /// T-03 part selection through scale_enemy (`part(<name>)` unknown is an input error of try_scale_enemy).
    #[test]
    fn enemy_hit_location_parts() {
        let r = rules();
        let e = enemy("grineer", "lancer");
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let t = Toggles {
            hit_location: wfd_model::HitLocation::Head,
            ..Toggles::default()
        };
        let en = scale_enemy(&ctx, &e, &setup(&e, 1), &t);
        assert_eq!((en.parts[0].multiplier, en.parts[0].headshot), (3.0, true));
        assert_eq!(en.parts[1].multiplier, 1.0);
        let t = Toggles {
            hit_location: wfd_model::HitLocation::Part(wfd_model::NameKey::new("Tail")),
            ..Toggles::default()
        };
        assert!(try_scale_enemy(&ctx, &e, &setup(&e, 1), &t).is_err());
        let t = Toggles {
            hit_location: wfd_model::HitLocation::WeakPoint,
            ..Toggles::default()
        };
        let en = scale_enemy(&ctx, &e, &setup(&e, 1), &t);
        assert!(en.ext.notes.contains(EnemyNotes::NO_WEAK_POINT));
    }

    /// `target_strips`: the squad's Corrosive Projections, T-07 against ability-debuff immunity, flat-only immunity,
    /// and Polarize on shielded targets (05 E-5.10, §9.3, §9.6, §13.1; TV-05-38).
    #[test]
    fn enemy_target_strips() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut e = enemy("grineer", "lancer");
        let mut s = setup(&e, 1);
        s.party = 3;
        s.squad_cp = SquadAuras {
            count: 2,
            coaction_drift: 1,
        };
        let own = ArmorStrips {
            ability: 0.6,
            toggle: 0.3,
            points: 400.0,
            ..ArmorStrips::default()
        };
        let en = scale(&r, &e, &s);
        let st = en.target_strips(&ctx, &own, 0.0, true);
        assert!((st.aura - (0.18 + 0.18 * 1.15)).abs() < 1e-15);
        assert_eq!((st.toggle, st.points, st.flat), (0.3, 400.0, 1.0));
        e.flags = EnemyFlags::ABILITY_DEBUFF_IMMUNE | EnemyFlags::STRIP_IMMUNE_FLAT;
        let en = scale(&r, &e, &s);
        let st = en.target_strips(&ctx, &ArmorStrips { flat: 0.5, ..own }, 0.0, false);
        assert_eq!((st.toggle, st.flat), (0.0, 1.0));
        let crewman = enemy("corpus", "elite_crewman");
        let en = scale(&r, &crewman, &setup(&crewman, 1));
        assert_eq!(en.target_strips(&ctx, &own, 0.0, true).points, 0.0);
        assert_eq!(en.target_strips(&ctx, &own, 0.0, false).points, 400.0);
    }

    /// 05 §9.3 "shields first" (TV-05-27 (a)): Pillage (0.25·Str) and Polarize (400·Str) act on the shield of a
    /// shielded target in the layered pass and add nothing to Σ_add or P_pts; on an unshielded target, and in the
    /// `armor` and `health` views, they act on armor. A `shield_strip_immune` shield keeps its value against the
    /// ability strip.
    #[test]
    fn enemy_shields_first_pillage_and_polarize() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let polarize = ArmorStrips {
            ability: 0.60,
            points: 400.0,
            ..ArmorStrips::default()
        };
        let pillage = 0.25;
        // Shielded target (base shield 1000, armor 100, q = 0): A0 = 200.
        let mut e = custom(1000.0, 1000.0, 100.0, 1);
        e.scaling = 1;
        let en = scale(&r, &e, &setup(&e, 1));
        assert!(en.shield_at_start());
        let st = en.target_strips(&ctx, &polarize, pillage, true);
        assert_eq!((st.ability, st.points), (0.60, 0.0));
        assert_eq!(en.effective_armor(&st, 0.0, 0), 200.0 * (1.0 - 0.60));
        let p = en.layered_pools(pillage, polarize.points);
        assert_eq!(p.sh, 1000.0 * 0.75 - 400.0);
        // The armor view: both act on armor (Σ_add 0.85, P_pts 400 → max(0, 30 − 400) = 0).
        let st = en.target_strips(&ctx, &polarize, pillage, false);
        assert_eq!((st.ability, st.points), (0.85, 400.0));
        assert_eq!(en.effective_armor(&st, 0.0, 0), 0.0);
        // Unshielded target: on armor in the layered pass too.
        let bare = custom(1000.0, 0.0, 100.0, 1);
        let en = scale(&r, &bare, &setup(&bare, 1));
        assert!(!en.shield_at_start());
        let st = en.target_strips(
            &ctx,
            &ArmorStrips {
                points: 0.0,
                ..polarize
            },
            pillage,
            true,
        );
        assert_eq!(st.ability, 0.85);
        assert!((en.effective_armor(&st, 0.0, 0) - 30.0).abs() < 1e-12);
        assert_eq!(en.layered_pools(pillage, 0.0).sh, 0.0);
        // Shield strip immunity: Pillage strips nothing, Polarize's points still apply (E-5.16).
        e.flags = EnemyFlags::SHIELD_STRIP_IMMUNE;
        let en = scale(&r, &e, &setup(&e, 1));
        assert_eq!(en.layered_pools(pillage, 400.0).sh, 600.0);
    }

    /// The target's armor rules (05 §9.6, E-5.12; TV-05-10 immune rows): `armor_strip_immune = all` keeps A0 against
    /// every strip, Heat and Corrosive (2700, DR 0.9, m_arm 0.1); the Hydroid flag uses the 0.50 first stack.
    #[test]
    fn enemy_target_armor_rules() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let mut archon = custom(1000.0, 0.0, 500.0, 1);
        archon.flags = EnemyFlags::STRIP_IMMUNE;
        let en = scale(&r, &archon, &setup(&archon, 100));
        assert_eq!(en.armor0, 2700.0);
        let all = ArmorStrips {
            ability: 0.6,
            aura: 0.18,
            points: 400.0,
            flat: 0.5,
            ..ArmorStrips::default()
        };
        let st = en.target_strips(&ctx, &all, 0.0, false);
        assert_eq!(en.effective_armor(&st, 0.5, 10), 2700.0);
        assert!((1.0 - crate::enemy::armor_dr(2700.0) - 0.1).abs() < 1e-15);
        let lancer = custom(1000.0, 0.0, 500.0, 1);
        let mut s = setup(&lancer, 100);
        let en = scale(&r, &lancer, &s);
        let none = ArmorStrips::default();
        assert!((en.effective_armor(&none, 0.0, 1) - 1998.0).abs() < 1e-9);
        s.armor_hydroid = true;
        let en = scale(&r, &lancer, &s);
        assert!(en.ext.hydroid);
        assert!((en.effective_armor(&none, 0.0, 1) - 1350.0).abs() < 1e-9);
        assert_eq!(en.effective_armor(&none, 0.0, 10), 0.0);
    }

    /// 05 §7.3, §4.1 "Eximus kind", E-5.27: Eximus on a record that cannot be Eximus, a kind the record does not
    /// list, a Prosecutor element outside {HEA, COL, ELE, TOX} are input errors; a record without kind data accepts
    /// every kind.
    #[test]
    fn enemy_scenario_validation() {
        let r = rules();
        let ctx = StageCtx::new(&r, CompatFlags::empty());
        let t = Toggles::default();
        let key = |res: Result<ScaledEnemy, EngineError>| match res {
            Err(EngineError::InvalidBuild(m)) => m[0].key.clone(),
            other => panic!("not rejected: {other:?}"),
        };
        let mut e = enemy("grineer", "lancer");
        let mut s = setup(&e, 10);
        s.eximus = true;
        s.eximus_kind = EximusKind::Entropic;
        assert!(
            try_scale_enemy(&ctx, &e, &s, &t).is_ok(),
            "no kind data: every kind"
        );
        e.eximus.kinds = vec![EximusKind::Generic, EximusKind::Guardian];
        assert_eq!(key(try_scale_enemy(&ctx, &e, &s, &t)), DocKey::KeyUnknown);
        s.eximus_kind = EximusKind::Guardian;
        assert!(try_scale_enemy(&ctx, &e, &s, &t).is_ok());
        e.eximus.off = true;
        assert_eq!(key(try_scale_enemy(&ctx, &e, &s, &t)), DocKey::KeyUnknown);
        s.eximus = false;
        assert!(try_scale_enemy(&ctx, &e, &s, &t).is_ok());
        s.aura_prosecutor = vec![DamageType::COL, DamageType::TOX];
        assert!(try_scale_enemy(&ctx, &e, &s, &t).is_ok());
        s.aura_prosecutor = vec![DamageType::VOI];
        assert_eq!(key(try_scale_enemy(&ctx, &e, &s, &t)), DocKey::KeyUnknown);
        // `SquadAuras.count` are squadmates' auras: 0 ..= party − 1.
        let mut s = setup(&e, 10);
        s.squad_cp.count = 1;
        assert_eq!(key(try_scale_enemy(&ctx, &e, &s, &t)), DocKey::ValueRange);
        s.party = 2;
        assert!(try_scale_enemy(&ctx, &e, &s, &t).is_ok());
    }

    /// 05 §10.5: `shield_regen_possible` is the precondition of the MC result flag: a shield at the start of the
    /// layered pass and `shield_regen = normal`.
    #[test]
    fn enemy_shield_regen_possible() {
        let r = rules();
        let crew = enemy("corpus", "elite_crewman");
        assert!(scale(&r, &crew, &setup(&crew, 1)).shield_regen_possible);
        for f in [
            EnemyFlags::SHIELD_NO_REGEN,
            EnemyFlags::SHIELD_NO_REGEN_AFTER_BREAK,
            EnemyFlags::SHIELD_WEAPON_IMMUNE,
        ] {
            let mut e = crew.clone();
            e.flags = f;
            assert!(!scale(&r, &e, &setup(&e, 1)).shield_regen_possible, "{f:?}");
        }
        let lancer = enemy("grineer", "lancer");
        assert!(!scale(&r, &lancer, &setup(&lancer, 1)).shield_regen_possible);
    }

    /// A trace sink that records the touched register rows (engine.md §10).
    #[derive(Default)]
    pub(crate) struct Rows(std::sync::Mutex<Vec<&'static str>>);

    impl crate::TraceSink for Rows {
        fn enabled(&self) -> bool {
            true
        }
        fn record(&self, _entry: crate::trace::TraceEntry) {}
        fn touch_row(&self, row: &'static str) {
            let mut v = self.0.lock().unwrap();
            if !v.contains(&row) {
                v.push(row);
            }
        }
    }

    impl Rows {
        pub(crate) fn sorted(&self) -> Vec<&'static str> {
            let mut v = self.0.lock().unwrap().clone();
            v.sort_unstable();
            v
        }
    }

    /// engine.md §10, 08 §11.4: `scale_enemy` records the rows of 05 whose code path the scenario takes, whether or not
    /// their flag is set; an enemy at its base level with no feature touches none.
    #[test]
    fn enemy_touched_rows_of_scaling() {
        let r = rules();
        let touched = |f: CompatFlags, e: &Enemy, s: &EnemyInstance, t: &Toggles| {
            let rows = Rows::default();
            scale_enemy(&StageCtx::traced(&r, f, &rows), e, s, t);
            rows.sorted()
        };
        let t = Toggles::default();
        // A neutral, unarmored, unshielded record at its base level: nothing.
        let mut plain = custom(1000.0, 0.0, 0.0, 1);
        plain.damage_faction = None;
        plain.type_mod_override = Some([1.0; N_DT]);
        assert_eq!(
            touched(CompatFlags::empty(), &plain, &setup(&plain, 1), &t),
            Vec::<&str>::new()
        );
        // Lancer L 100 Steel Path Eximus with T-07, an Archon Hunt: the same rows in both profiles.
        let lancer = enemy("grineer", "lancer");
        let mut s = setup(&lancer, 100);
        s.steel_path = true;
        s.eximus = true;
        s.mission = Some(MissionModifier::ArchonHunt);
        let t7 = Toggles {
            armor_strip: 0.3,
            ..Toggles::default()
        };
        let want = vec![
            "D-042", "D-043", "D-044", "D-045", "D-046", "D-051", "D-503", "D-507",
        ];
        assert_eq!(touched(CompatFlags::empty(), &lancer, &s, &t7), want);
        assert_eq!(touched(CompatFlags::INSPIRATION, &lancer, &s, &t7), want);
        // Unique DR (with T-28 off too), type resistance, Toxin blocking, strip and ability-debuff immunity.
        let mut odd = custom(1000.0, 100.0, 100.0, 1);
        odd.innate_dr = [0.0, 0.5, 0.5];
        let mut res = [0.0; N_DT];
        res[DamageType::HEA.index()] = 0.8;
        odd.resist = Some(res);
        odd.flags = EnemyFlags::TOXIN_BLOCKED
            | EnemyFlags::STRIP_IMMUNE
            | EnemyFlags::ABILITY_DEBUFF_IMMUNE;
        let off = Toggles {
            unique_dr: false,
            ..Toggles::default()
        };
        assert_eq!(
            touched(CompatFlags::empty(), &odd, &setup(&odd, 1), &off),
            vec![
                "D-046", "D-047", "D-050", "D-052", "D-502", "D-503", "D-506", "D-508"
            ]
        );
        // Steel Path flat bonuses.
        let mut sp = plain.clone();
        sp.sp_health_bonus = 100.0;
        let mut s = setup(&sp, 1);
        s.steel_path = true;
        assert_eq!(touched(CompatFlags::empty(), &sp, &s, &t), vec!["D-055"]);
    }

    /// The Compat rows of 05 §22 whose inspiration behaviour is per-enemy data the bundle does not carry (D-501
    /// Corpus crewmen resistances, D-502 innate DR values, D-510 partial status immunities; request T07-R2, ruled
    /// option (b) on 2026-12-01: they stay in `CompatFlags::INSPIRATION` and are inert, option (a) is T36's) and D-504
    /// (a view definition, owned by the evaluators' `health` and `armor` views): their flags change nothing in T07's
    /// stages. This is their test (T17's compat suite keeps it); under option (a) they would become targeted tests where
    /// only that row's output changes (testing.md §2.2).
    #[test]
    fn enemy_compat_inert_rows_pending_t07_r2() {
        let r = rules();
        let inert = [
            CompatFlags::D501_CORPUS_CREWMANS_RANGERS_RESISTANCES,
            CompatFlags::D502_INNATE_DR_VALUES,
            CompatFlags::D504_HEALTH_ARMOR_PANELS_SHIELDED,
            CompatFlags::D510_PARTIAL_STATUS_IMMUNITIES_WIKI,
        ];
        // An Elite Crewman (one of the inspiration's "crewmans-rangers") with innate DR, hit by Cold, Blast, Magnetic,
        // Viral and Toxin on shield and health; its status immunities.
        let mut crew = enemy("corpus", "elite_crewman");
        crew.innate_dr = [0.0, 0.5, 0.2];
        let s = setup(&crew, 50);
        let t = Toggles::default();
        let base = with(&r, CompatFlags::empty(), &crew, &s, &t);
        let mut w = [0.0; N_DT];
        for ty in [
            DamageType::COL,
            DamageType::BLA,
            DamageType::MAG,
            DamageType::VIR,
            DamageType::TOX,
        ] {
            w[ty.index()] = 100.0;
        }
        let st = crate::enemy::TargetStateView::default();
        for f in inert {
            let en = with(&r, f, &crew, &s, &t);
            assert_eq!(en, base, "{f:?} changed scale_enemy");
            assert_eq!(en.immune, crew.immune);
            for l in Layer::ALL {
                let ctx = StageCtx::new(&r, f);
                let game = StageCtx::new(&r, CompatFlags::empty());
                assert_eq!(
                    crate::enemy::instance_on_layer_types(&ctx, &w, *l, &st, &en),
                    crate::enemy::instance_on_layer_types(&game, &w, *l, &st, &base),
                    "{f:?} on {l:?}"
                );
            }
        }
    }

    // ---- compatibility flags of 05 (testing.md §2.2: each changes only its own row's output) ----

    fn with(r: &Rules, f: CompatFlags, e: &Enemy, s: &EnemyInstance, t: &Toggles) -> ScaledEnemy {
        scale_enemy(&StageCtx::new(r, f), e, s, t)
    }

    /// Every 05 flag that [`scale_enemy`] does not read leaves its result unchanged.
    fn others_unchanged(r: &Rules, e: &Enemy, s: &EnemyInstance, t: &Toggles) {
        let base = with(r, CompatFlags::empty(), e, s, t);
        let read = CompatFlags::D042_OVERGUARD_SCALING
            | CompatFlags::D043_EXIMUS_SCALING
            | CompatFlags::D044_FACTION_SCALING_CURVES
            | CompatFlags::D045_SCALING_ARITHMETIC
            | CompatFlags::D051_ARMOR_STRIP_OPTION_CORROSIVE
            | CompatFlags::D514_SQUAD_SIZE_FACTOR_ROUNDING;
        for f in (CompatFlags::INSPIRATION - read).iter() {
            assert_eq!(with(r, f, e, s, t), base, "{f:?} changed scale_enemy");
        }
    }

    /// D-042: overguard f1 below Δ 45, f2 from Δ 45, no smoothstep, Δ = L − L0 (00 §5.2; TV-05-06 (b)).
    #[test]
    fn enemy_compat_d042_overguard_scaling() {
        let r = rules();
        let e = custom(100.0, 0.0, 0.0, 1);
        let mut s = setup(&e, 46);
        s.eximus = true;
        let t = Toggles::default();
        let f = CompatFlags::D042_OVERGUARD_SCALING;
        assert_eq!(og(&with(&r, CompatFlags::empty(), &e, &s, &t)), 73823.25);
        // Δ = 45: the inspiration uses f2 (95,962 with its arithmetic).
        let got = og(&with(&r, f, &e, &s, &t));
        assert_eq!(got.round(), 95962.0);
        let both = og(&with(
            &r,
            f | CompatFlags::D045_SCALING_ARITHMETIC,
            &e,
            &s,
            &t,
        ));
        assert!((both - 95962.0).abs() < 1.0);
        // Below Δ 45 the low curve: the same as the game at q_OG = Δ.
        let mut lo = setup(&e, 30);
        lo.eximus = true;
        let c = class(&r, "grineer").overguard;
        assert_eq!(
            og(&with(&r, f, &e, &lo, &t)),
            scaled_value(12.0, level_multiplier(&c, 29))
        );
        // Only the overguard changes.
        let (a, b) = (
            with(&r, f, &e, &s, &t),
            with(&r, CompatFlags::empty(), &e, &s, &t),
        );
        assert_eq!(
            (a.pools[Layer::HP.index()], a.armor0),
            (b.pools[Layer::HP.index()], b.armor0)
        );
        others_unchanged(&r, &e, &s, &t);
    }

    /// D-043: the inspiration's Eximus health on default curves with the step factor on the absolute level
    /// (TV-05-05 reference: 300·4.74·(1 + 0.015·50²) = 54747).
    #[test]
    fn enemy_compat_d043_eximus_scaling() {
        let r = rules();
        let e = enemy("grineer", "heavy_gunner");
        let mut s = setup(&e, 58);
        s.eximus = true;
        let t = Toggles::default();
        let f = CompatFlags::D043_EXIMUS_SCALING;
        let en = with(&r, f, &e, &s, &t);
        assert_eq!(hp(&en), 54747.0);
        // Armor × the armor step (1.375 + 0.005·8 = 1.415) on the low armor curve:
        // round(500·1.415·(1 + 0.005·50^1.75)).
        let want = (500.0 * 1.415 * (1.0 + 0.005 * 50f64.powf(1.75))).round();
        assert_eq!(en.armor0, want.clamp(200.0, 2700.0));
        // Not Eximus: unchanged.
        s.eximus = false;
        assert_eq!(
            with(&r, f, &e, &s, &t),
            with(&r, CompatFlags::empty(), &e, &s, &t)
        );
        s.eximus = true;
        others_unchanged(&r, &e, &s, &t);
    }

    /// D-043 with D-051 (both in `CompatFlags::INSPIRATION`): the Eximus armor reads the base armor with the option
    /// applied off Steel Path (`currEnemy.armor.val = d − d·n`, min.pretty.js@7bb6 L7715, read at L8120): Heavy
    /// Gunner L 58, T-07 0.5: round(250·1.415·(1 + 0.005·50^1.75)) = round(2016.64) = 2017 (python3), inside the
    /// clamps; on Steel Path the option is skipped (4033) and the upper clamp reapplies it: 2700·0.5 = 1350.
    #[test]
    fn enemy_compat_d043_with_d051_eximus_armor() {
        let r = rules();
        let e = enemy("grineer", "heavy_gunner");
        let mut s = setup(&e, 58);
        s.eximus = true;
        let t = Toggles {
            armor_strip: 0.5,
            ..Toggles::default()
        };
        let f = CompatFlags::D043_EXIMUS_SCALING | CompatFlags::D051_ARMOR_STRIP_OPTION_CORROSIVE;
        assert_eq!(
            with(&r, CompatFlags::D043_EXIMUS_SCALING, &e, &s, &t).armor0,
            2700.0
        );
        assert_eq!(with(&r, f, &e, &s, &t).armor0, 2017.0);
        s.steel_path = true;
        assert_eq!(with(&r, f, &e, &s, &t).armor0, 1350.0);
    }

    /// D-044: the inspiration's faction curves (Orokin health f2 `(24·Δ^0.685·√5)/5`; 05 §20 step 6: −14.5601 health
    /// on TV-05-01's enemy in f64). References computed with python3 from the written expressions
    /// (`1 + 0.015·Δ^2.1`, `1 + (24·Δ^0.685·√5)/5`, `trans` = 1 at Δ = 992; binary32 per 05 §6.3 for D-044 alone).
    #[test]
    fn enemy_compat_d044_faction_curves() {
        let r = rules();
        let e = enemy("orokin", "corrupted_heavy_gunner");
        let mut s = setup(&e, 1000);
        s.steel_path = true;
        let t = Toggles::default();
        let f = CompatFlags::D044_FACTION_SCALING_CURVES;
        assert_eq!(hp(&with(&r, CompatFlags::empty(), &e, &s, &t)), 2121953.5);
        // D-044 alone, binary32: Λ_H = 1212.537109375, HP = f32(1750·Λ_H).
        let row = &COMPAT_D044_CURVES[3];
        assert_eq!(row.factions, &["orokin"]);
        let kh = CurveCoeffs::of(&class(&r, "orokin").health).with(row.health);
        assert_eq!(
            f64::from(level_multiplier(&kh.curve(), 992)),
            1212.537109375
        );
        assert_eq!(hp(&with(&r, f, &e, &s, &t)), 2121940.0);
        // With the inspiration's arithmetic (D-045): Λ_H = 1212.5371480240553 in f64, HP 2121940 (TV-05-01).
        assert_eq!(compat_lambda(kh, 992.0), 1212.5371480240553);
        let both = hp(&with(
            &r,
            f | CompatFlags::D045_SCALING_ARITHMETIC,
            &e,
            &s,
            &t,
        ));
        assert_eq!(both, 2121940.0);
        others_unchanged(&r, &e, &s, &t);
    }

    /// D-045: f64 `f1(1 − s) + f2·s`, `round(round(x·100)/100)`, armor rounded (TV-05-01 reference 2121954.57 with
    /// the game's 10.7332 → 2121955, Λ_H = 1212.5454680585822 in f64 (python3); TV-05-02: 35851.98 rounds to 35852);
    /// the smoothstep inside the band is `3t² − 2t³` (t = 0.5 at Δ = 75: 0.5).
    #[test]
    fn enemy_compat_d045_scaling_arithmetic() {
        let r = rules();
        let e = enemy("orokin", "corrupted_heavy_gunner");
        let mut s = setup(&e, 1000);
        s.steel_path = true;
        let t = Toggles::default();
        let f = CompatFlags::D045_SCALING_ARITHMETIC;
        let kh = CurveCoeffs::of(&class(&r, "orokin").health);
        assert_eq!(compat_lambda(kh, 992.0), 1212.5454680585822);
        assert_eq!(hp(&with(&r, f, &e, &s, &t)), 2121955.0);
        assert_eq!(compat_trans(70.0, 80.0, 75.0), 0.5);
        assert_eq!(
            (
                compat_trans(70.0, 80.0, 69.0),
                compat_trans(70.0, 80.0, 81.0)
            ),
            (0.0, 1.0)
        );
        assert_eq!(
            (js_round(0.49999999999999994), js_round(2.5), js_round(-2.5)),
            (0.0, 3.0, -2.0)
        );
        // An unclamped armor value that floors and rounds differently: Lancer L 100: 1355.41 → 1355 either way;
        // Flayer-type armor 10 at q = 174: 201.63 → floor 201, round 202.
        let flayer = custom(100.0, 0.0, 10.0, 1);
        assert_eq!(with(&r, f, &flayer, &setup(&flayer, 175), &t).armor0, 202.0);
        assert_eq!(
            with(&r, CompatFlags::empty(), &flayer, &setup(&flayer, 175), &t).armor0,
            201.0
        );
        others_unchanged(&r, &e, &s, &t);
    }

    /// D-051: T-07 on base armor before the clamps, skipped on Steel Path except at the clamps, and no longer in
    /// Σ_add (Corrosive Projection then multiplies with it).
    #[test]
    fn enemy_compat_d051_armor_strip_option() {
        let r = rules();
        let lancer = enemy("grineer", "lancer");
        let t = Toggles {
            armor_strip: 0.5,
            ..Toggles::default()
        };
        let f = CompatFlags::D051_ARMOR_STRIP_OPTION_CORROSIVE;
        let s = setup(&lancer, 100);
        // Game: A0 = 1355 and T-07 in Σ_add. Compat: B_A·0.5 → floor(677.7) = 677.
        assert_eq!(
            with(&r, CompatFlags::empty(), &lancer, &s, &t).armor0,
            1355.0
        );
        assert_eq!(with(&r, f, &lancer, &s, &t).armor0, 677.0);
        // Steel Path skips the option inside the clamps; at the clamp of 200 it applies: 200·0.5.
        let mut sp = setup(&lancer, 100);
        sp.steel_path = true;
        assert_eq!(with(&r, f, &lancer, &sp, &t).armor0, 1355.0);
        let mut sp1 = setup(&lancer, 1);
        sp1.steel_path = true;
        assert_eq!(with(&r, f, &lancer, &sp1, &t).armor0, 100.0);
        // CP multiplies: T-07 leaves Σ_add.
        let ctx = StageCtx::new(&r, f);
        let own = ArmorStrips {
            toggle: 0.5,
            aura: 0.18,
            ..ArmorStrips::default()
        };
        let en = with(&r, f, &lancer, &s, &t);
        assert_eq!(en.target_strips(&ctx, &own, 0.0, false).toggle, 0.0);
        others_unchanged(&r, &lancer, &s, &t);
    }

    /// D-514 (05 §22, 7.1): the inspiration multiplies its health pool by the party factor after its roundings
    /// (`Math.round(Math.round(B·Λ·100)/100)·P`), the engine puts P_party into B_H before E-5.3 (E-5.6). The row's
    /// example: B·Λ = 100.5 and P_party = 3 (a Demolisher-family record, party 4) give 303 against 302 with D-045 on
    /// (at q = 0, Λ = 1: round(100.5)·3 = 303; round(301.5) = 302). Without D-045 the two orders agree here (binary32
    /// 301.5 either way); on the Eximus path of D-043 P multiplies its rounded health (TV-05-05: 54747).
    #[test]
    fn enemy_compat_d514_squad_size_factor_rounding() {
        let r = rules();
        let f = CompatFlags::D514_SQUAD_SIZE_FACTOR_ROUNDING;
        let arith = CompatFlags::D045_SCALING_ARITHMETIC;
        let t = Toggles::default();
        let mut demo = custom(100.5, 0.0, 0.0, 1);
        demo.party_scaling = Some(vec![1.0, 1.5, 2.0, 3.0]);
        let mut s = setup(&demo, 1);
        s.party = 4;
        assert_eq!(hp(&with(&r, arith, &demo, &s, &t)), 302.0);
        assert_eq!(hp(&with(&r, f | arith, &demo, &s, &t)), 303.0);
        assert_eq!(hp(&with(&r, CompatFlags::empty(), &demo, &s, &t)), 301.5);
        assert_eq!(hp(&with(&r, f, &demo, &s, &t)), 301.5);
        // The bound (P_party + 1)/2 of the row: |303 − 302| ≤ 2.
        assert!((303.0_f64 - 302.0).abs() <= (3.0 + 1.0) / 2.0);
        // P_party = 1 (party 1, or a record without a squad table): the flag changes nothing.
        s.party = 1;
        assert_eq!(
            with(&r, f | arith, &demo, &s, &t),
            with(&r, arith, &demo, &s, &t)
        );
        // D-043 Eximus path: P multiplies `Math.round(B·enemyEximusHealth(L))`.
        let mut gunner = enemy("grineer", "heavy_gunner");
        gunner.party_scaling = Some(vec![1.0, 1.5, 2.0, 3.0]);
        let mut ex = setup(&gunner, 58);
        ex.eximus = true;
        ex.party = 4;
        let exi = CompatFlags::D043_EXIMUS_SCALING;
        assert_eq!(hp(&with(&r, exi | f, &gunner, &ex, &t)), 54747.0 * 3.0);
        // Only the health pool changes.
        let (a, b) = (
            with(&r, f | arith, &demo, &setup_party(&demo, 4), &t),
            with(&r, arith, &demo, &setup_party(&demo, 4), &t),
        );
        assert_eq!(
            (
                a.pools[Layer::SH.index()],
                a.pools[Layer::OG.index()],
                a.armor0
            ),
            (
                b.pools[Layer::SH.index()],
                b.pools[Layer::OG.index()],
                b.armor0
            )
        );
        others_unchanged(&r, &demo, &setup_party(&demo, 4), &t);
        // Touched when P_party ≠ 1, in both profiles (engine.md §10).
        let touched = |fl: CompatFlags, p: u8| {
            let rows = Rows::default();
            scale_enemy(
                &StageCtx::traced(&r, fl, &rows),
                &demo,
                &setup_party(&demo, p),
                &t,
            );
            rows.sorted().contains(&"D-514")
        };
        assert!(touched(CompatFlags::empty(), 4) && touched(CompatFlags::INSPIRATION, 2));
        assert!(!touched(CompatFlags::INSPIRATION, 1));
    }

    fn setup_party(e: &Enemy, party: u8) -> EnemyInstance {
        let mut s = setup(e, 1);
        s.party = party;
        s
    }
}
