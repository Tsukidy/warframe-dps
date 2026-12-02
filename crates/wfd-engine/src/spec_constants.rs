//! Formula constants of the spec (overview.md I-1): game numbers come from the bundle; the engine holds only the
//! constants that the spec's equations themselves contain, each with its equation number. `xtask lint-engine` rejects
//! float literals other than 0, 1, 2 and 0.5 in every other engine source file. Owner: T13 (each implementing task
//! adds the constants its equations need here, with the E-number).

/// Quantization grid of the composition ratios: `q_t = sign(r_t)·floor(|r_t|·32 + 0.5)/32` (00 E-3, CD-02).
pub const QUANT_GRID: f64 = 32.0;

/// Clamp of the base crit multiplier before quantization: `clamp(x, 0, 32)` (00 E-4, 02 E-2.5, NP-1).
pub const CDM_CLAMP: f32 = 32.0;

/// Largest crit-multiplier code: `code = floor(clamp(x, 0, 32)·4095/32 + 0.5)` (00 E-4, 02 E-2.5, NP-1).
pub const CDM_CODES: u32 = 4095;

/// ε = 1e-9 of the arithmetic guards, never a time tolerance: the DoT tick count `floor(6·(1 + SD + SD_s) + ε)`
/// (CD-06, 03 E-3.1) and the ammo and magazine arithmetic of 06 (E-6.6 magazine rounding, E-6.8 `can_fire`,
/// `from_empty` a_left ≤ ε, the HUD counter of E-6.13, the repetition test of E-6.28; 06 E-6.11 "1e-9 elsewhere in
/// this document is not a time tolerance"). Time tests ("τ ≤ t_win + ε" and every other equality, ordering, expiry
/// and window test) are exact integer comparisons on the grid of [`TIME_GRID_PER_S`] (CD-14, 08 E-8.0a).
pub const ARITH_EPS: f64 = 1e-9;

/// Time grid of both evaluators and of the schedule tests: `τ̂ = round_half_even(τ·10^6)` µs (08 E-8.0a, CD-14,
/// 06 E-6.11, 03 §7). Every time equality, ordering, expiry and window test compares grid values.
pub const TIME_GRID_PER_S: f64 = 1e6;

/// z-value of the EV-MC consistency test: pass iff `|dps_window − x̄| ≤ 2.5758293035489004·SE + 0.02·|x̄|` (08 E-8.24).
pub const DEVIATION_Z: f64 = 2.5758293035489004;

/// Relative term of the EV-MC consistency test (08 E-8.24).
pub const DEVIATION_REL: f64 = 0.02;

/// Minimum MC runs for the EV-MC consistency test (08 E-8.24, "MC with n_runs ≥ 1000").
pub const DEVIATION_MIN_RUNS: u32 = 1000;

/// Display quantum q of the OC2 comparison for the DPS and per-bullet values (08 E-8.25).
pub const OC2_QUANTUM_DPS: f64 = 1.0;

/// Display quantum q of the OC2 comparison for the TTK median, 0.001 s (`toFixed(3)`, 08 E-8.25).
pub const OC2_QUANTUM_TTK: f64 = 0.001;

// ---- 01, 02, 04 resolve (T13) ----------------------------------------------------------------------------------------
// The constants written in the equations of ST-1..ST-7 (01 §4, 02 §4, 04 §2-§3) beyond the quantization grid and the
// NP-1 constants above.

/// Quantization grid of the compatibility profile: the inspiration's `Math.round(value/(unit/16))·(unit/16)`
/// (`setQuantize`, JS L9787-9791; register row D-001, 01 §7).
pub const COMPAT_D001_QUANT_GRID: f64 = 16.0;

/// Cap of Melee Doughty's absolute crit damage, applied after the rounding: `min(50, round1(…))` (02 E-2.5a,
/// TV-02-14).
pub const DOUGHTY_CAP: f64 = 50.0;

/// The status chance in percent of 02 E-2.5a: `(r_PUN/Σr)·(100·SC_w)·0.1·b_r`.
pub const DOUGHTY_PERCENT: f64 = 100.0;

/// The factor 0.1 of 02 E-2.5a (`× 0.1 × d_rank`).
pub const DOUGHTY_RANK_SCALE: f64 = 0.1;

/// `round1(x) = floor(10·x + 0.5)/10` of 02 E-2.5a.
pub const DOUGHTY_ROUND: f64 = 10.0;

/// k_wp on headshot parts: `Part_A = P_p + 1.5·ΣWP` on a head weak point, `P_p + 1.0·ΣWP` on other weak points (00
/// E-7, 02 E-2.10).
pub const WP_HEAD_FACTOR: f64 = 1.5;

/// The stealth damage bonus per weapon rank, `SDB = 1 + 0.2·min(rank, 30)` for weapons with maximum rank 30 (04
/// E-4.16, 00 §2.4 `stealth_bonus`, `W:Stealth` L37-49).
pub const STEALTH_SDB_PER_RANK: f64 = 0.2;

/// The rank cap of 04 E-4.16 (`min(rank, 30)`) on weapons with maximum rank 30.
pub const STEALTH_SDB_RANK_CAP: u8 = 30;

/// The stealth damage bonus per weapon rank on weapons with maximum rank 40 (Paracesis, Kuva and Tenet melee),
/// `SDB = 1 + 0.15·rank` (00 §2.4 `stealth_bonus`, 00 §6.1 T-08, `W:Finisher` L103-104): 7 at rank 40.
pub const STEALTH_SDB_PER_RANK_R40: f64 = 0.15;

/// The maximum weapon rank that selects [`STEALTH_SDB_PER_RANK_R40`] (00 §2.4).
pub const STEALTH_SDB_MAX_RANK_R40: u8 = 40;

/// The inspiration's fixed head multiplier `headShotMultInitial = 3` on every headshot (JS L5456, L9070-9076;
/// register row D-211, 02 §7), with h = 2 (D-013).
pub const COMPAT_D211_HEAD_MULT: f64 = 3.0;

/// The inspiration's head-crit factor on every headshot under D-211 (with D-013): h = 2 (JS L9070-9076; 02 §7).
pub const COMPAT_D211_HEAD_CRIT: f64 = 2.0;

/// The inspiration's Neutralizer factor `1.25·Str` on every type (JS L9356-9358, L9513; register row D-104, 01 §7).
pub const COMPAT_D104_CYTE_FACTOR: f64 = 1.25;

/// Plague Keewar and Plague Kripath split the added zaw damage over their four types: `B0_t = Z_s.Damage_t + (B_zaw −
/// Σ_t Z_s.Damage_t)/4` (07 E-7.42, `M:Modular` L384-425).
pub const ZAW_PLAGUE_SPLIT_TYPES: f64 = 4.0;

/// The synthesized zaw heavy slam, `Heavy Slam Attack = 3·B_zaw` Blast (07 §9.9, Decision, UNVERIFIED, OQ-719).
pub const ZAW_HEAVY_SLAM_FACTOR: f64 = 3.0;

/// The status chance of the synthesized zaw slam and heavy slam, SC 0.10 (07 §9.9, Decision, UNVERIFIED, OQ-719).
pub const ZAW_SLAM_SC: f64 = 0.10;

/// The zaw slam multiplier `Z_s.Multi[τ].Leap = 2` (07 E-7.42, §9.2 synthesis): the value the `zaw_assemble` stage
/// adapter fills in for a strike given by numbers.
pub const ZAW_LEAP: f64 = 2.0;

/// v of 01 E-1.2 from the build's `ProgenitorPick.v10`, in tenths of a percent (v = v10/1000; 09 §5.6).
pub const PROGENITOR_V10_SCALE: f64 = 1000.0;

// ---- Enemy side (spec 05; T07) -------------------------------------------------------------------------------------
// The level curves (05 §6.1), the E-5.4 and E-5.5 base-value factors (`Rules.game_constants`, contract review DC-19),
// the special-DR tables (05 §15) and the adaptation parameters are bundle data; these are the constants written in
// the equations of 05 and 03 themselves.

/// Lower clamp of the initial armor: `A0 = clamp(floor(A_raw), 200, 2700)` when B_A > 0 (05 E-5.8, U36).
pub const ARMOR_MIN: f64 = 200.0;

/// Upper clamp of the initial armor and the end of the square-root branch of DR(A) (05 E-5.8, E-5.9).
pub const ARMOR_CAP: f64 = 2700.0;

/// DR at the armor cap: `DR(A) = 0.9·sqrt(A/2700)` for 0 ≤ A ≤ 2700 (05 E-5.9, `W:Armor` L33-39).
pub const ARMOR_DR_AT_CAP: f64 = 0.9;

/// Offset of the high branch `DR(A) = A/(A + 300)` for A > 2700 (05 E-5.9; "exceptional conditions" only).
pub const ARMOR_DR_HIGH_OFFSET: f64 = 300.0;

/// Highest enemy level of the engine domain: `L0 ≤ L ≤ 9999` (05 §6.5, `W:Enemy_Level_Scaling` L8).
pub const MAX_ENEMY_LEVEL: u16 = 9999;

/// Largest squad size: n_party ∈ 1..4 (05 E-5.4).
pub const MAX_PARTY: u8 = 4;

/// Largest squad size under the `icebind` mission modifier: n_party ∈ 1..6 (05 E-5.4, `W:Coaction_Drift` L36).
pub const MAX_PARTY_ICEBIND: u8 = 6;

/// Overguard base of every Eximus without an `EximusOverguard` value (05 E-5.7, `G:slider` L135).
pub const EXIMUS_OG_BASE: f64 = 12.0;

/// `bolstered_belligerents`: OG_max = bolstered_og_factor·0.5·HP_max (05 §7.5, E-5.7, `W:Overguard` L65).
pub const BOLSTERED_OG_OF_HP: f64 = 0.5;

/// Eximus base armor of an Entropic Eximus (05 §4.5 row, E-5.4, `W:Eximus` L92).
pub const ENTROPIC_BASE_ARMOR: f64 = 50.0;

/// Entropic Eximus `dr_class[non_melee]` (05 §4.5 row, U44.0.1; `W:Eximus` L89-95, L262).
pub const ENTROPIC_NON_MELEE_DR: f64 = 0.90;

/// Guardian Eximus `dr_class[radial]` and `dr_class_og[radial]` on itself (05 §4.5 row, `W:Eximus` L116-118).
pub const GUARDIAN_RADIAL_DR: f64 = 0.90;

/// Guardian Eximus aura on an ally target: R_ℓ × (1 − 0.90) on SH and HP (05 E-5.27, `W:Eximus` L116).
pub const GUARDIAN_AURA_DR: f64 = 0.90;

/// Prosecutor aura ρ^res_t of the physical and primary-element types other than its own element: "−100 %"
/// (05 E-5.27, `W:Guardsman` L39-42).
pub const PROSECUTOR_RES_PRIMARY: f64 = 1.0;

/// Prosecutor aura ρ^res_t of the combined elements: "−85 %" (05 E-5.27, `W:Guardsman` L39-42).
pub const PROSECUTOR_RES_COMBINED: f64 = 0.85;

/// Prosecutor aura ρ^res_e of its own element: "+100 %", φ' ×2 (05 E-5.27, `W:Guardsman` L39-42).
pub const PROSECUTOR_RES_OWN: f64 = -1.0;

/// Corrosive Projection strip per aura at max rank: Σ_CP 0.18·aura_str (05 E-5.10, U27.2).
pub const CP_STRIP: f64 = 0.18;

/// Aura strength of an aura worn with Coaction Drift: aura_str = 1.15 (05 E-5.10, E-5.16; 04 E-4.11).
pub const COACTION_DRIFT_AURA_STR: f64 = 1.15;

/// Shield Disruption strip per aura: SH_max' = SH_max·(1 − min(0.80, Σ 0.18·aura_str)) (05 E-5.16, `W:Shield`
/// L357-415).
pub const SHIELD_DISRUPTION_STRIP: f64 = 0.18;

/// Cap of the Shield Disruption term of E-5.16 (05 E-5.16).
pub const SHIELD_DISRUPTION_CAP: f64 = 0.80;

/// First Corrosive stack: `corr_strip(n) = min(1, c₁ + 0.06·(n − 1))`, c₁ = 0.26 (03 E-3.3).
pub const CORR_STRIP_FIRST: f64 = 0.26;

/// First Corrosive stack under the Hydroid passive: c₁ = 0.50 (05 E-5.12, `W:Armor` L417, L552-556).
pub const CORR_STRIP_FIRST_HYDROID: f64 = 0.50;

/// Corrosive strip of every further stack (03 E-3.3, 05 E-5.12).
pub const CORR_STRIP_PER_STACK: f64 = 0.06;

/// `viral_mult(n)` and `mag_mult(n)` = `2 + 0.25·(n − 1)` for n ≥ 1: the factor of the first stack (03 E-3.3).
pub const VIR_MAG_FIRST: f64 = 2.0;

/// `viral_mult(n)` and `mag_mult(n)`: the factor added by every further stack (03 E-3.3).
pub const VIR_MAG_PER_STACK: f64 = 0.25;

/// Overguard Void factor: φ^OG_t = 1.5 for VOI, else 1 (05 E-5.17, 00 E-12, `W:Overguard`).
pub const OG_VOID_FACTOR: f64 = 1.5;

/// Per-type minimum on armor-reduced health damage: `D_t ← max(1, D_t)` (05 E-5.13, `W:Armor` L41).
pub const MIN_ARMORED_DAMAGE: f64 = 1.0;

/// Length of the enemy shield gate, 0.1 s (05 E-5.25, `W:Shield` L341).
pub const SHIELD_GATE_S: f64 = 0.1;

/// Cold cap while `og_present` (03 E-3.2; `W:Overguard` L37, `W:Damage/Cold_Damage` L27).
pub const OG_COLD_CAP: u8 = 4;

/// Puncture cap of `vip` enemies while `og_present` (03 E-3.2, U36 "intended 3").
pub const VIP_PUNCTURE_CAP: u8 = 3;

/// Caps of ordinary bosses: Cold 4 (cannot freeze) and Blast 4 (05 §4.4, CD-07; `W:Damage/Cold_Damage` L27, L364,
/// `W:Damage/Calculation` L643-645).
pub const BOSS_COLD_BLAST_CAP: u8 = 4;

/// The constant 3 of the smoothstep `s = t²·(3 − 2t)` (05 E-5.2; the inspiration's written form is
/// [`COMPAT_TRANS`]).
pub const SMOOTHSTEP_3: f32 = 3.0;

/// Compatibility profile, D-045 (00 §5.2): the inspiration rounds every pool to 0.01, then to an integer:
/// `Math.round(Math.round(x·100)/100)` (min.pretty.js@7bb6 L8105-8124).
pub const COMPAT_D045_ROUND_TO: f64 = 100.0;

/// One level-curve term of the inspiration, in the form and operation order it is written in (compatibility profile,
/// D-043, D-044; evaluated in f64 with `pow` = `libm::pow` and `Math.sqrt` = `libm::sqrt`, 05 OQ-504).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompatTerm {
    /// `1 + c·Math.pow(Δ, e)`.
    Pow {
        /// c.
        c: f64,
        /// e.
        e: f64,
    },
    /// `1 + (k·Math.pow(Δ, e)·Math.sqrt(5))/5` (`correctEnemyLvl` health f2 of a faction case, min.pretty.js@7bb6
    /// L8063-8099).
    PowSqrt5 {
        /// k.
        k: f64,
        /// e.
        e: f64,
    },
    /// `1 + (k·Math.sqrt(Δ)·Math.sqrt(5))/5` (the default health f2 of `correctEnemyLvl`, min.pretty.js@7bb6 L8061).
    SqrtSqrt5 {
        /// k.
        k: f64,
    },
    /// `1 + ((k·Math.sqrt(5))/5)·Math.pow(Δ, e)` (`enemyEximusHealth` f2, min.pretty.js@7bb6 L7664).
    Sqrt5Pow {
        /// k.
        k: f64,
        /// e.
        e: f64,
    },
}

/// The 5 of the inspiration's `√5/5` coefficients, its radicand and its divisor (`(24·Math.sqrt(5))/5 = 10.7331263`,
/// 05 §20 step 6, D-043, D-044).
pub const COMPAT_FIVE: f64 = 5.0;

/// The inspiration's smoothstep `3·Math.pow(t, 2) − 2·Math.pow(t, 3)` (`trans`, min.pretty.js@7bb6 L7619-7624; D-045):
/// (coefficient, exponent) of its two terms in written order.
pub const COMPAT_TRANS: [(f64, f64); 2] = [(3.0, 2.0), (2.0, 3.0)];

/// One faction group of the inspiration's level curves (compatibility profile, D-044; `correctEnemyLvl`,
/// min.pretty.js@7bb6 L8047-8099): health f1 / f2 and shield f1 / f2, selected by the enemy's faction slug (an empty
/// list is the fallback of every other faction). Armor and overguard use the same coefficients as the game profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompatCurveRow {
    /// Faction slugs of the group (`Rules.factions[..].slug`); empty = every other faction.
    pub factions: &'static [&'static str],
    /// Health f1, f2.
    pub health: [CompatTerm; 2],
    /// Shield f1, f2.
    pub shield: [CompatTerm; 2],
}

const fn pw(c: f64, e: f64) -> CompatTerm {
    CompatTerm::Pow { c, e }
}

const fn s5(k: f64, e: f64) -> CompatTerm {
    CompatTerm::PowSqrt5 { k, e }
}

/// The inspiration's curves (D-044, 00 §5.2: "Techrot health 0.015Δ^2.1 / 13.64Δ^0.72, shield 3.4106; Scaldra,
/// Amalgam, Anarchs on default; Sentient shield f2 2.0; Infested C2 16.0997"), in the order of its `switch`
/// (min.pretty.js@7bb6 L8055-8099; the f2 coefficients are written `k·√5/5`, D-044); the last row is its default.
pub const COMPAT_D044_CURVES: [CompatCurveRow; 7] = [
    CompatCurveRow {
        factions: &["infested", "infested_deimos"],
        health: [pw(0.0225, 2.12), s5(36.0, 0.72)],
        shield: [pw(0.02, 1.75), pw(1.6, 0.75)],
    },
    CompatCurveRow {
        factions: &["corpus"],
        health: [pw(0.015, 2.12), s5(30.0, 0.55)],
        shield: [pw(0.02, 1.76), pw(2.0, 0.76)],
    },
    CompatCurveRow {
        factions: &["kuva_grineer", "grineer"],
        health: [pw(0.015, 2.12), s5(24.0, 0.72)],
        shield: [pw(0.02, 1.75), pw(1.6, 0.75)],
    },
    CompatCurveRow {
        factions: &["orokin"],
        health: [pw(0.015, 2.1), s5(24.0, 0.685)],
        shield: [pw(0.02, 1.75), pw(2.0, 0.75)],
    },
    CompatCurveRow {
        factions: &["techrot"],
        health: [pw(0.015, 2.1), s5(30.5, 0.72)],
        shield: [pw(0.02, 1.76), pw(3.4106, 0.76)],
    },
    CompatCurveRow {
        factions: &["sentient", "neutral", "murmur"],
        health: [pw(0.015, 2.0), s5(24.0, 0.5)],
        shield: [pw(0.02, 1.75), pw(2.0, 0.75)],
    },
    CompatCurveRow {
        factions: &[],
        health: [pw(0.015, 2.0), CompatTerm::SqrtSqrt5 { k: 24.0 }],
        shield: [pw(0.02, 1.75), pw(1.6, 0.75)],
    },
];

/// The inspiration's Eximus multipliers (compatibility profile, D-043, 00 §5.2: "default health/shield curves × step
/// factor on absolute level; armor × up to 1.625"; `enemyEximusHealth`, `enemyEximusShields`, `enemyEximusArmor`,
/// min.pretty.js@7bb6 L7645-7694): f1 and f2 of health, shield and armor in Δ = L − L0, blended over Δ 70-80 only for
/// 50 < L ≤ 100 and replaced by f2 above L 100.
pub const COMPAT_D043_CURVES: [[CompatTerm; 2]; 3] = [
    [pw(0.015, 2.0), CompatTerm::Sqrt5Pow { k: 24.0, e: 0.5 }],
    [pw(0.02, 1.75), pw(2.0, 0.75)],
    [pw(0.005, 1.75), pw(0.4, 0.75)],
];

/// The step factor of the inspiration's Eximus health and shields on the absolute level L (D-043): bands
/// `(upper L, a, b, from)` give `a + b·(L − from)` for L ≤ upper; above the last band the constant `COMPAT_D043_TOP`.
pub const COMPAT_D043_STEP_HS: [(f64, f64, f64, f64); 5] = [
    (15.0, 1.0, 0.0, 15.0),
    (25.0, 1.0, 0.025, 15.0),
    (35.0, 1.25, 0.125, 25.0),
    (50.0, 2.5, 2.0 / 15.0, 35.0),
    (100.0, 4.5, 0.03, 50.0),
];

/// The step factor of the inspiration's Eximus armor on the absolute level L (D-043), bands as
/// [`COMPAT_D043_STEP_HS`].
pub const COMPAT_D043_STEP_ARMOR: [(f64, f64, f64, f64); 4] = [
    (25.0, 1.0, 0.0, 25.0),
    (35.0, 1.0, 0.0125, 25.0),
    (50.0, 1.125, 0.06667, 35.0),
    (100.0, 1.375, 0.005, 50.0),
];

/// The step factor above L 100 of health and shields (6) and of armor (1.625) in the inspiration's Eximus model
/// (D-043).
pub const COMPAT_D043_TOP: [f64; 2] = [6.0, 1.625];

/// The level band (L ≤ 50: low curve only) below which the inspiration's Eximus multipliers do not blend (D-043).
pub const COMPAT_D043_NO_BLEND_TO: f64 = 50.0;

/// Compatibility profile, D-039 (00 §5.2): the inspiration multiplies DoT ticks on the shield layer by 3 (`Ob`,
/// min.pretty.js@7bb6 L10583).
pub const COMPAT_D039_SHIELD_DOT: f64 = 3.0;

// ---- 06 ranged firing model (T08a) --------------------------------------------------------------------------------

/// Fire-rate floor: `FR = max(0.05, FR0·(1 + ΣFR)·ΠM_fr)` (06 E-6.2; `W:Fire_Rate` L334).
pub const FIRE_RATE_FLOOR: f64 = 0.05;

/// Default semi-auto cap FR_cap of SEMI (incl. Active) and DUPLEX attacks without a per-weapon override (06 E-6.3;
/// `W:Fire_Rate` L8; value UNVERIFIED, OQ-012).
pub const SEMI_CAP_DEFAULT: f64 = 10.0;

/// Floor of the charge-time divisor: `CT = CT0 / max(0.1, 1 + ΣFR)`, the 10 × CT0 ceiling (06 E-6.4;
/// `W:Fire_Rate` L21-29).
pub const CHARGE_DIVISOR_FLOOR: f64 = 0.1;

/// Ammo-efficiency cap: `AE = min(0.75, ΣAE)` (06 E-6.7; `W:Ammo` L222, Hotfix 44.1.3).
pub const AMMO_EFF_CAP: f64 = 0.75;

/// Guard of the reload divisor: `1 + RS` clamped to ≥ 0.05 (06 E-6.9, a Decision).
pub const RELOAD_DIVISOR_FLOOR: f64 = 0.05;

/// Battery recharge-delay floor: `δ_rech' = max(min(δ0, 0.5), δ0 / (1 + RS))` (06 E-6.9; `W:Reload` L54).
pub const BATTERY_DELAY_FLOOR: f64 = 0.5;

/// Beam ramp start s_rmp when the attack carries no `Held` record (06 E-6.15, "0.2 default";
/// `W:Continuous_Weapon` L19-20).
pub const BEAM_RAMP_START_DEFAULT: f64 = 0.2;

/// Beam ramp time: L rises at `(1 − s_rmp)/0.6` per second of hitting, when the attack carries no `Held` record
/// (06 E-6.15; `W:Continuous_Weapon` L19-20).
pub const BEAM_RAMP_TIME_DEFAULT: f64 = 0.6;

/// Idle time before the beam ramp decays: `L − (1 − s_rmp)·max(0, g − 0.8)/2.0` (06 E-6.15).
pub const BEAM_RAMP_DECAY_DELAY: f64 = 0.8;

/// Decay time of the beam ramp after the idle delay: `L − (1 − s_rmp)·max(0, g − 0.8)/2.0` (06 E-6.15).
pub const BEAM_RAMP_DECAY_TIME: f64 = 2.0;

/// Kohm-family cost divisor: `c_k = max(1, n_k / 3)·(1 − AE)` (06 E-6.18; UNVERIFIED, OQ-604).
pub const KOHM_COST_DIVISOR: f64 = 3.0;

/// Seconds per minute of the T-42 gauge-use spacing `s_m = s_0 + m·60/u` (06 E-6.14a).
pub const SECONDS_PER_MINUTE: f64 = 60.0;

/// Sniper-combo multiplier at the first milestone: `M_snp = 1.5 + 0.5·m*` (06 E-6.16; `W:Sniper_Rifle` L14-41).
pub const SNIPER_COMBO_BASE: f64 = 1.5;

/// Sniper-combo milestone factor: `m* = max{ m ≥ 0 : C_min·3^m ≤ c }` (06 E-6.16, integer arithmetic).
pub const SNIPER_COMBO_MILESTONE: u64 = 3;

/// Largest number of magazines the steady walk of 06 E-6.28 simulates before it averages over what it has ("until
/// the post-reload ammo repeats within 1e-9 or 10,000 magazines have been simulated").
pub const STEADY_MAX_MAGAZINES: u32 = 10_000;

// ---- 07 melee (T08b) ----

/// Base attack speeds are multiples of 1/60: `k = round(60·FR_src)`, FR_w = k/60 within tolerance (07 E-7.1).
pub const MELEE_FR_GRID: f64 = 60.0;

/// Snap tolerance of E-7.1 for a Public Export `fireRate` (07 E-7.1).
pub const MELEE_FR_TOL_PE: f64 = 1e-6;

/// Snap tolerance of E-7.1 for a wiki `FireRate` and a zaw sum, which the wiki rounds to 2-3 decimals (07 E-7.1).
pub const MELEE_FR_TOL_WIKI: f64 = 0.005;

/// Stance hit multipliers are written in percent: `S_j = Dmg[e]/100` (07 §4.1, E-7.20).
pub const STANCE_DMG_PERCENT: f64 = 100.0;

/// Floor of the melee attack speed: `AS = max(0.05, FR_w·(1 + ΣAS))` (07 E-7.2, after 06 D-603).
pub const MELEE_AS_FLOOR: f64 = 0.05;

/// Combo counts per multiplier tier by default, k_tier = 20 (07 E-7.10).
pub const COMBO_TIER_SIZE: f64 = 20.0;

/// Default cap of the combo multiplier, M_cap = 12 (07 E-7.10).
pub const COMBO_CAP: f64 = 12.0;

/// Default cap of the multiplier the combo-scaled bonuses read, M_bcap = 12 (07 E-7.11; the ability combo's cap of
/// E-7.44 is the same 12).
pub const COMBO_BONUS_CAP: f64 = 12.0;

/// Floor of a defined combo duration: `D_cb = max(0.1, D_raw)` (07 E-7.12).
pub const COMBO_DUR_FLOOR: f64 = 0.1;

/// Initial Combo regeneration rate ρ_IC = 40 points/s (07 E-7.15).
pub const COMBO_REGEN_RATE: f64 = 40.0;

/// Cap of the heavy attack efficiency: `η = clamp(ΣHAE, 0, 0.9)` (07 E-7.16).
pub const HEAVY_EFF_CAP: f64 = 0.9;

/// Tennokai window chance per qualifying event before modifiers, 0.15 (07 E-7.17).
pub const TENNOKAI_CHANCE: f64 = 0.15;

/// Default Tennokai window T_tk = 2 s (07 E-7.17).
pub const TENNOKAI_WINDOW: f64 = 2.0;

/// Exalted Blade wave falloff distance: `Φ_w = max(0, 1 − d/70)` (07 E-7.43).
pub const WAVE_FALLOFF_DIST: f64 = 70.0;

/// Exalted Blade wave speed, 30 m/s: a wave's flight time at the T-27 distance d > 0 is d / 30 (07 E-7.43).
pub const WAVE_SPEED: f64 = 30.0;

/// Representation guard of the two melee roundings, never a time tolerance: E-7.13 `g = floor(Dmg/100 + 0.5)` (a
/// decimal Dmg/100 such as 2.5 may land an ulp below the half) and the E-7.17 spacing `ceil(1/p_tk)` (1/0.15 must give
/// 7, 1/0.2 must give 5). The magnitude of 07 E-7.30's ε = 1e-9; kept apart from [`ARITH_EPS`], whose scope is the
/// DoT tick count and 06's ammo arithmetic.
pub const MELEE_ROUND_EPS: f64 = 1e-9;

/// Base tick count of a DoT proc, `N_s = floor(6·(1 + SD_p) + ε)` (03 E-3.1), read by the Relentless Combination
/// events of 07 E-7.13b (one event per Slash tick).
pub const DOT_BASE_TICKS: f64 = 6.0;

/// Rounding unit of the counts in the E-7.37 state key (c̄⁻ and the regeneration deficit rounded to 1e-9).
pub const MELEE_KEY_UNIT: f64 = 1e-9;

/// E-7.37 periodic rule: stop after 1000 heavies or loops.
pub const MELEE_STEADY_MAX_CYCLES: u32 = 1000;

/// E-7.37 periodic rule: stop at 3600 s of simulated time.
pub const MELEE_STEADY_MAX_TIME: f64 = 3600.0;

/// E-7.37 without a period: `dps_burst` = damage landed in the last 60 s of the run / 60.
pub const MELEE_STEADY_TAIL: f64 = 60.0;

// ---- 03 status effects, 04 extra hits and mechanics (T14) ----------------------------------------------------------

/// The "+1" accumulator `a = dot_acc` of a tick group in the game profile (03 E-3.5, 00 E-13, D-025); the
/// compatibility profile uses 0 (`D025_DOT_1_ACCUMULATOR`).
pub const DOT_ACC: f64 = 1.0;

/// Heat strip base: `heat_strip(k_h) = 1 − 0.5^(k_h/4)` (03 E-3.3, E-3.8).
pub const HEAT_STRIP_BASE: f64 = 0.5;

/// Heat strip steps to the full strip: `k_h ∈ {0 … 4}`, `1 − 0.5^(k_h/4)` (03 E-3.3, E-3.8).
pub const HEAT_STRIP_STEPS: u8 = 4;

/// Heat strip up-step interval `h_up = 0.5·(1 + SD*)` (03 E-3.1, E-3.8).
pub const HEAT_UP_INTERVAL: f64 = 0.5;

/// Heat strip down-step interval `h_dn = 1.5·(1 + SD*)` (03 E-3.1, E-3.8).
pub const HEAT_DOWN_INTERVAL: f64 = 1.5;

/// `cold_cd(n) = 0.10 + 0.05·(min(n, 9) − 1)` for n ≥ 1: the value of the first stack (03 E-3.3).
pub const COLD_CD_FIRST: f64 = 0.10;

/// `cold_cd(n)`: the increase per further stack (03 E-3.3).
pub const COLD_CD_PER_STACK: f64 = 0.05;

/// `cold_cd(n)`: the stack count at which the table stops, `min(n, 9)` (03 E-3.3, E-3.11 "no_freeze targets:
/// cold_cd(10) = 0.50").
pub const COLD_CD_MAX_STACKS: u8 = 9;

/// `cold_cd` while Frozen: 1.0 (03 E-3.3, E-3.11).
pub const COLD_CD_FROZEN: f64 = 1.0;

/// The Cold stack count that freezes (cap 10, the 10th stack; 03 E-3.11).
pub const COLD_FREEZE_STACKS: u8 = 10;

/// Frozen duration base `D_frz = 3·(1 + SD_p)` (03 E-3.1, E-3.11); the bundle's `frozen_duration` parameter of the
/// COL row wins when present.
pub const FROZEN_DURATION: f64 = 3.0;

/// Cold stacks inserted at thaw (03 E-3.11: "3 Cold stacks will remain").
pub const FROZEN_THAW_STACKS: u8 = 3;

/// `punc_cc(n) = 0.05·n` (03 E-3.3); the bundle's `punc_cc` parameter of the PUN row wins when present.
pub const PUNC_CC_PER_STACK: f64 = 0.05;

/// `tau_sc(n) = 1 + 0.10·n` (03 E-3.3, 02 E-2.11); the bundle's `per_stack` parameter of the TAU row wins when
/// present.
pub const TAU_SC_PER_STACK: f64 = 0.10;

/// Evensong Puncture cap (03 E-3.2: `cap0 = 5 if (ecap_PUN < 5 or og_present) else 7`).
pub const EVENSONG_PUNCTURE_CAP: u8 = 7;

/// Evensong Puncture cap on enemies capped below 5 and on overguarded enemies (03 E-3.2).
pub const EVENSONG_PUNCTURE_CAP_LOW: u8 = 5;

/// Blast host hit floor `H_det = max(1, 0.3·H_p)` (03 E-3.9; Decision, OQ-306).
pub const BLAST_HIT_MIN: f64 = 1.0;

/// Magnetic break: 3 % of the broken layer's maximum per Magnetic stack (03 E-3.10:
/// `T_brk = (0.03·n·P_max/6)·…`).
pub const MAG_BREAK_FRACTION: f64 = 0.03;

/// Ragdoll duration D_RAG = 3 s, not scaled by SD (03 E-3.13; Decision, UNVERIFIED, OQ-326).
pub const RAGDOLL_DURATION: f64 = 3.0;

/// Lifted duration from a non-melee source: 1 s (03 §8.9).
pub const LIFTED_NON_MELEE: f64 = 1.0;

/// Blast detonation radial to other enemies: one instance `3·Σ_q H_q` (03 E-3.9; multi-target, not evaluated).
pub const BLAST_RADIAL_FACTOR: f64 = 3.0;

// ---- 08 EV kernel and steady metrics (T15a) ------------------------------------------------------------------------

/// λ° of the zero-truncated Poisson part to 1e-14 relative (08 E-8.3: "λ° to 1e-14 relative").
pub const EV_LAMBDA0_REL_TOL: f64 = 1e-14;

/// λ° = 0, the point mass at 1, when `μ/(1 − Z) − 1 < 1e-15` (08 E-8.3).
pub const EV_POINT_MASS_EPS: f64 = 1e-15;

/// An uncapped count is evaluated up to the smallest K with `P(N > K) < 1e-15` (08 E-8.3, cap = ∞).
pub const EV_TAIL_EPS: f64 = 1e-15;

/// The steady fixed point stops when every component changes by at most `1e-12·max(1, |x|)` (08 E-8.13).
pub const EV_STEADY_TOL: f64 = 1e-12;

/// … or after 200 iterations (warning `ev.steady.no_convergence`; 08 E-8.13).
pub const EV_STEADY_MAX_ITER: u32 = 200;

/// From iteration 50 on, a coupling that is not monotone is damped, `x ← (x + F(x))/2` (08 E-8.13, Decision).
pub const EV_STEADY_DAMP_FROM: u32 = 50;

/// A consume_on chain over one steady period is iterated until its state at the period start repeats within 1e-12
/// (08 E-8.15b).
pub const EV_CHAIN_REPEAT_TOL: f64 = 1e-12;

/// Renewal-reward forward reach probabilities stop when the remaining mass is below 1e-15 (08 E-8.15b).
pub const EV_RENEWAL_MASS_EPS: f64 = 1e-15;

/// A first/last-mark case of the steady event (06 §10.4) whose weight is at most 1e-15 is skipped: the negligible-mass
/// threshold of 08 (E-8.3's 1e-15; 08 §5.4 lets ignitions with ι_k < 1e-15 be skipped). Moved out of `ev/steady.rs`
/// at the T15a/T16 integration (lint-engine I-1); the value is T15a's.
pub const EV_BRANCH_WEIGHT_EPS: f64 = 1e-15;

// ---- 08 Monte Carlo: statistics, oracle comparison, parity (T16) ---------------------------------------------------

/// z of the normal-approximation CI95 of the mean: `x̄ ± 1.959963984540054·SE` (08 E-8.19).
pub const MC_CI95_Z: f64 = 1.959963984540054;

/// z of the normal-approximation CI99 of the mean: `x̄ ± 2.5758293035489004·SE` (08 E-8.19).
pub const MC_CI99_Z: f64 = 2.5758293035489004;

/// The distribution-free median CI99 ranks `l = floor(R/2 − 1.28791465·√R)`, `u = ceil(1 + R/2 + 1.28791465·√R)`
/// (08 E-8.19; 1.28791465 = z_0.995/2).
pub const MC_MEDIAN_CI99_K: f64 = 1.28791465;

/// The quantile levels of `Summary` (08 §8.1 `dps_window_mc`: qnt(0.05), qnt(0.25), qnt(0.75), qnt(0.95); E-8.19,
/// E-8.20 TTK qnt(0.05), qnt(0.95)).
pub const MC_Q05: f64 = 0.05;
/// qnt(0.25) of `Summary` (08 §8.1).
pub const MC_Q25: f64 = 0.25;
/// qnt(0.75) of `Summary` (08 §8.1).
pub const MC_Q75: f64 = 0.75;
/// qnt(0.95) of `Summary` (08 §8.1, E-8.20).
pub const MC_Q95: f64 = 0.95;
/// qnt(0.10) of the series band (08 §8.1 `dps_series`, TV-08-27).
pub const MC_Q10: f64 = 0.10;
/// qnt(0.90) of the series band (08 §8.1 `dps_series`, TV-08-27).
pub const MC_Q90: f64 = 0.90;

/// The relative widening of the OC2 intervals: `w = max(0.01·m, q)` (08 E-8.25).
pub const OC2_WIDEN: f64 = 0.01;

/// g(instance) of 05 E-5.25 for an instance that is neither a weak-point hit, a DoT tick, an extra hit, a special
/// instance (1) nor a slam radial (0): 0.05 of its health damage passes during the 0.1 s shield gate (CD-08).
pub const MC_SHIELD_GATE_FACTOR: f64 = 0.05;

/// The gap of 05 §10.5 after which MC TTK raises `shield_regen_possible`: more than 3 s between two consecutive
/// instances that reach a damaged shield with no live Magnetic stack (EC-05-44).
pub const MC_SHIELD_REGEN_GAP_S: f64 = 3.0;

// ---- 08 EV window walk (T15b) --------------------------------------------------------------------------------------

/// The Heat pulse period on the grid: pulses at t_ign + m·1 s (03 E-3.7; 08 E-8.8 "pulses g = t_k + m"; T-43 external
/// episode g = 1, 2, …).
pub const EV_HEAT_PULSE_STEP_US: i64 = 1_000_000;

/// Ignitions with ι_k below this are skipped (08 E-8.8: "An implementation MAY skip ignitions with ι_k < 1e-15").
pub const EV_HEAT_IGNITION_EPS: f64 = 1e-15;

/// |ENC13|: the statuses Secondary Encumber's proc is drawn from uniformly (02 E-2.17: IMP, PUN, SLA, HEA, COL, ELE, TOX,
/// BLA, COR, MAG, VIR, GAS, RAD); the `d_s/13` of 08 E-8.2's forward pass.
pub const ENCUMBER_TYPES: u8 = 13;

// ---- 08 EV bound, fast window, TTK, optimizer kernel (T15c) ---------------------------------------------------------

/// `WindowFast` runs `WindowExact` for a window of this many shots or fewer (engine.md §7.2: "used only when the window
/// has more than 64 shots").
pub const FAST_MIN_SHOTS: usize = 64;

/// The state tolerance of `WindowFast` (`ev::window_fast::StateSummary::distance`): an event whose target state moved
/// by at most this much (relative live-count means, presences, Heat strip, flat strip, condition values) since the last
/// node is interpolated, not evaluated (engine.md §7.2; chosen so the `fast_error` property holds with margin).
pub const FAST_STATE_TOL: f64 = 0.1;

/// ε of the `WindowFast` error budget: |WindowFast − WindowExact| / WindowExact ≤ 0.5 % (engine.md §7.2; optimizer.md
/// §5.2 θ = relax(s_best, 4ε); testing.md §2.3 `fast_error`).
pub const FAST_ERROR_EPS: f64 = 0.005;

/// The number of intervals of the `Bound` fidelity over [0, t_win] (engine.md §7.2 "8 intervals").
pub const BOUND_INTERVALS: usize = 8;

/// E-8.21 "no steady metric": the extrapolation rates of a gauge-gated attack are the walk's mean per-layer DPS over
/// [t_ttk_max − min(t_ttk_max, 10 s), t_ttk_max] (Decision of 08 §7.2).
pub const TTK_EXTRAP_TAIL_S: f64 = 10.0;

/// The passes of the EV TTK's health-threshold fixed point (08 §4.5, E-8.21: health-threshold predicates read the
/// expected HP before each consumer): the walk is repeated with the HP path of the previous pass until the kill
/// time no longer moves, at most this many times (only when the scenario has `HealthBelow` predicates).
pub const TTK_HP_PASSES: usize = 4;
