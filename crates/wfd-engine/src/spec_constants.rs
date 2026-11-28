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
