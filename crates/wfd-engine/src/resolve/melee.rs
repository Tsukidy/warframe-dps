//! Melee resolution (07 §5-§7): attack speed and the k/60 snap (E-7.1, E-7.2), wind-up, combo duration, Initial Combo,
//! heavy efficiency η, combo gains and their bonuses (E-7.12-E-7.17), the heavy-attack synthesis inputs (E-7.40), the
//! melee instance base of E-7.20 / E-7.20b. Owner: T08b.
//!
//! The stage functions below are pure and cite their equation; [`melee_resolved`] combines them for one attack.

use wfd_model::{DamageVec, FinisherMode, MeleeData, MeleeTables, N_DT, StatKey};

use crate::StageCtx;
use crate::spec_constants::{
    COMBO_BONUS_CAP, COMBO_DUR_FLOOR, COMBO_REGEN_RATE, COMBO_TIER_SIZE, HEAVY_EFF_CAP,
    MELEE_AS_FLOOR, MELEE_FR_GRID, MELEE_ROUND_EPS, TENNOKAI_CHANCE, TENNOKAI_WINDOW,
    WAVE_FALLOFF_DIST,
};
use crate::stage_registry::StageError;
use crate::stats::StatVecF;

/// Melee stats of one attack (07 §5-§7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeleeResolved {
    /// Attack speed AS (E-7.2).
    pub attack_speed: f64,
    /// Heavy wind-up WU (s, E-7.4 with wind-up speed).
    pub wind_up: f64,
    /// Heavy swing time T_sw (s) of one heavy at attack speed 1.0 (E-7.5: `MeleeTables.heavy_swing`); the schedule
    /// uses T_sw / AS. `f64::INFINITY` when the tables give none (no heavy data and no τ_heavy).
    pub swing: f64,
    /// Combo duration D_cb (s); `f64::INFINITY` = no expiry (E-7.12); 0 = undefined (D_raw ≤ 0: no combo gain and
    /// no timer, heavies still spend).
    pub combo_dur: f64,
    /// Initial Combo IC (E-7.15).
    pub initial_combo: f64,
    /// Heavy efficiency η (fraction of the combo kept after a heavy, E-7.16).
    pub heavy_eff: f64,
    /// Regeneration rate ρ_IC of Initial Combo (E-7.15).
    pub ic_regen: f64,
    /// k_tier (hits per tier, 07 §6; D-063).
    pub k_tier: f64,
    /// M_cap.
    pub m_cap: f64,
    /// M_bcap.
    pub m_bcap: f64,
    /// Combo gain chance p_gain (E-7.13).
    pub p_gain: f64,
    /// Extra combo gain chance p_acc (`combo_acc`, E-7.13).
    pub p_acc: f64,
    /// Relentless Combination chance (`combo_rc`, E-7.13b).
    pub p_rc: f64,
    /// Tennokai chance (E-7.17).
    pub tennokai_chance: f64,
    /// Tennokai window T_tk (s; E-7.17: 2, or `tennokai_window` when a mod sets it). Addition, contract review ENG-21.
    pub tennokai_window: f64,
    /// Deterministic Tennokai spacing n_tk of the `tennokai` plan (E-7.17, 07 §8.3: `tennokai_every` when a mod sets
    /// it, else ceil(1/p_tk)); 0 when no Tennokai mod is equipped. Addition, contract review ENG-21.
    pub tennokai_every: u32,
    /// Tennokai wind-up WU_tk (s, E-7.4, E-7.17). Addition, contract review ENG-21.
    pub wind_up_tk: f64,
    /// Power Spike decay step δ_PS (E-7.14); 0 without Power Spike. Addition, contract review ENG-21.
    pub power_spike: f64,
    /// External combo gain rate (points/s, `combo_gain_ext`, class (c), default 0; E-7.13: adds points, never
    /// refreshes the timer). Addition, contract review ENG-21.
    pub combo_gain_ext: f64,
    /// η for heavy slams (E-7.16: sources scoped to heavy slams, the Furax Incarnon form's +0.90, enter only here);
    /// `heavy_eff` is the heavy attacks'. Addition, contract review ENG-21.
    pub heavy_eff_slam: f64,
    /// T-08 stealth damage bonus SDB of 04 E-4.16 (`1 + 0.2·min(rank, 30)`, the rank of T-08 or the weapon's
    /// maximum) for `stealth_ok` instances (07 §7.5); `None` when T-08 is off. Addition, contract review ENG-13.
    pub stealth_sdb: Option<f64>,
    /// M_ab of an ability-combo weapon (07 E-7.44, T-11; a G member, and M_b = min(M_ab, 12) for the combo-scaled
    /// bonuses, E-7.18); `None` for other weapons. Addition, contract review ENG-13.
    pub m_ab: Option<f64>,
    /// T-34 finisher mode (04 §7.2, E-4.17; 07 §9.11); `None` = off. Addition, contract review ENG-13.
    pub finisher: Option<FinisherMode>,
    /// ΣAS, the attack-speed bonus of E-7.2, for the attacks timed by their own data fire rate (`cycle_loop`, 07 §8.1).
    /// Addition (T08b).
    pub as_bonus: f64,
    /// 1 + ΣWU, the wind-up speed factor of E-7.4, which also times charged glaive throws (E-7.6:
    /// CT_g = ChargeTime / (1 + ΣWU)). Addition (T08b).
    pub wind_up_speed: f64,
    /// p_vol, the Volatile explosion chance per glaive throw (`glaive_volatile_chance`, E-7.36), the expected weight
    /// of a `Throw Bounce Explosion` hit record. Addition (T08b).
    pub p_vol: f64,
    /// d, the T-27 target distance (m) of the hit times (07 §8.4, E-7.43 waves at 30 m/s, 06 E-6.22 projectiles,
    /// E-7.36 throws); 0 = point blank, every hit at its fire time. A scenario field: [`melee_resolved`] leaves it 0
    /// and L3 sets it from T-27, as for `stealth_sdb`. Addition (T08b review fix).
    pub distance: f64,
    /// 1 + ΣPS of the attack, the projectile speed factor of 06 E-6.22 (`v_proj = ShotSpeed·(1 + ΣPS)`) for the
    /// flight times of the projectile instances the schedule emits. Addition (T08b review fix).
    pub proj_speed: f64,
}

/// 07 E-7.1: the base attack speed FR_w = k/60 with k = round(60·FR_src) when |FR_src − k/60| ≤ `tol`, else FR_src
/// (tolerance 1e-6 for a Public Export `fireRate`, 0.005 for a wiki value or a zaw sum;
/// [`crate::spec_constants::MELEE_FR_TOL_PE`], [`crate::spec_constants::MELEE_FR_TOL_WIKI`]). The pipeline applies
/// it (`MeleeData.fr_base` holds FR_w); the engine provides the rule for the stage vectors. Addition (T08b).
pub fn snap_base_speed(fr_src: f64, tol: f64) -> f64 {
    let k = (MELEE_FR_GRID * fr_src).round();
    let snapped = k / MELEE_FR_GRID;
    if (fr_src - snapped).abs() <= tol {
        snapped
    } else {
        fr_src
    }
}

/// 07 E-7.2: `AS = max(0.05, FR_w·(1 + ΣAS))`, ΣAS additive over every source. Addition (T08b).
pub fn attack_speed(fr_w: f64, as_sum: f64) -> f64 {
    (fr_w * (1.0 + as_sum)).max(MELEE_AS_FLOOR)
}

/// 07 E-7.4: `WU = WU0 / (1 + ΣWU)`; an infinite wind-up when 1 + ΣWU ≤ 0. Also E-7.6 (`CT_g = ChargeTime /
/// (1 + ΣWU)`) and the Tennokai wind-up (`WU0 / (1 + s_tk)`). Addition (T08b).
pub fn wind_up(wu0: f64, speed_sum: f64) -> f64 {
    let f = 1.0 + speed_sum;
    if f > 0.0 { wu0 / f } else { f64::INFINITY }
}

/// 07 E-7.12: `D_raw = D0_cb·(1 + Σpct) + Σflat`; `D_cb = max(0.1, D_raw)`, or 0 for "undefined" when D_raw ≤ 0;
/// `d0 = None` (Xoris) is an infinite duration. Addition (T08b).
pub fn combo_duration(d0: Option<f64>, pct: f64, flat: f64) -> f64 {
    let Some(d0) = d0 else {
        return f64::INFINITY;
    };
    let raw = d0 * (1.0 + pct) + flat;
    if raw <= 0.0 {
        0.0
    } else {
        raw.max(COMBO_DUR_FLOOR)
    }
}

/// 07 E-7.10: `M(c) = clamp(floor(c / k_tier) + 1, 1, M_cap)`. Addition (T08b).
pub fn combo_mult(c: f64, k_tier: f64, m_cap: f64) -> f64 {
    ((c / k_tier).floor() + 1.0).clamp(1.0, m_cap)
}

/// 07 E-7.11: `M_b = min(M(c), M_bcap)`. Addition (T08b).
pub fn combo_mult_bonus(c: f64, k_tier: f64, m_cap: f64, m_bcap: f64) -> f64 {
    combo_mult(c, k_tier, m_cap).min(m_bcap)
}

/// 07 E-7.13: the combo points of a stance strike with hit multiplier `s` = Dmg/100, `g = floor(Dmg/100 + 0.5)`
/// (round half up per strike, `M:Stances` `calcTotalComboGain`; [`MELEE_ROUND_EPS`] guards the representation of
/// Dmg/100). Addition (T08b).
pub fn strike_gain(s: f64) -> f64 {
    (s + 0.5 + MELEE_ROUND_EPS).floor().max(0.0)
}

/// 07 E-7.13: the gain-event probability `p_gain = max(0, 1 − x_cur)` of the riven curse. Addition (T08b).
pub fn gain_probability(x_cur: f64) -> f64 {
    (1.0 - x_cur).max(0.0)
}

/// 07 §6.9: the expected-path gain of one gain event of base points `g`: `p_gain·(g + p_acc·[g > 0])`.
/// Addition (T08b).
pub fn expected_gain(g: f64, p_acc: f64, p_gain: f64) -> f64 {
    if g > 0.0 { p_gain * (g + p_acc) } else { 0.0 }
}

/// 07 E-7.17, 07 §8.3: the deterministic Tennokai spacing `n_tk = ceil(1 / p_tk)` (7 at p_tk = 0.15, 5 at 0.225),
/// at least 1; [`MELEE_ROUND_EPS`] guards the representation of 1/p_tk. Addition (T08b review fix).
pub fn tennokai_spacing(p_tk: f64) -> u32 {
    (1.0 / p_tk - MELEE_ROUND_EPS).ceil().max(1.0) as u32
}

/// 07 E-7.16: `η = clamp(ΣHAE, 0, 0.9)`. Addition (T08b).
pub fn heavy_efficiency(sum: f64) -> f64 {
    sum.clamp(0.0, HEAVY_EFF_CAP)
}

/// 07 E-7.43: the Exalted Blade wave falloff `Φ_w = max(0, 1 − d/70)`. Addition (T08b).
pub fn wave_falloff(d: f64) -> f64 {
    (1.0 - d / WAVE_FALLOFF_DIST).max(0.0)
}

/// 07 E-7.20 (`heavy` false) and E-7.20b (`heavy` true): the base vector B'_j and B_ref,j of melee instance j with
/// hit multiplier `mult` (S_j or H_j) from the Normal Attack's per-type parts `bw_v` (Bw_t + V_t), the Incarnon flat
/// `x` (X_t, split per 01 E-1.3) and B_ref: light-type `B' = S·(Bw + V + X)`, heavy `B' = H·(Bw + V) + X`; B_ref,j =
/// mult·B_ref in both. Addition (T08b).
pub fn melee_instance_base(
    bw_v: &DamageVec,
    x: &DamageVec,
    b_ref: f64,
    mult: f64,
    heavy: bool,
) -> (DamageVec, f64) {
    let mut out = [0.0; N_DT];
    for (t, o) in out.iter_mut().enumerate() {
        *o = if heavy {
            mult * bw_v[t] + x[t]
        } else {
            mult * (bw_v[t] + x[t])
        };
    }
    (out, mult * b_ref)
}

/// 07 E-7.17: whether a Tennokai mod is equipped, read from the Tennokai stat rows (`tennokai_chance`,
/// `tennokai_window`, `tennokai_every`). Tennokai mods whose only effect is gated on the `tennokai` hit flag carry
/// none of these rows (domain-model.md §16.13), so they enable no window on their own (data gap, CONTRACTS.md T08b).
fn tennokai_enabled(sv: &StatVecF) -> bool {
    sv.get(StatKey::TennokaiChance) > 0.0
        || sv.get(StatKey::TennokaiWindow) > 0.0
        || sv.get(StatKey::TennokaiEvery) > 0.0
}

/// 07 §5-§7: the melee stats of an attack from its melee data, the stat vector and the resolved tables; the
/// scenario-derived fields (`stealth_sdb`, `m_ab`, `finisher`) are set at L3 from the toggles (T-08, T-11, T-34), as
/// for `ScheduleInputs`. T08b.
///
/// `m_ab` is `Some(1.0)` for the four ability-combo weapons (E-7.44: M_ab = 1 without T-11) and `None` otherwise;
/// L3 replaces it with T-11's value. `power_spike` is the `combo_decay` row (CONTRACTS.md "T19", T08b-4).
/// The stat vector is the attack's own (scopes already applied), so `heavy_eff_slam` equals `heavy_eff` of the same
/// vector: on a heavy slam attack it holds the heavy-slam-scoped sources.
pub fn melee_resolved(
    ctx: &StageCtx,
    md: &MeleeData,
    sv: &StatVecF,
    t: &MeleeTables,
) -> MeleeResolved {
    let _ = ctx;
    let sp = t.specials;
    let as_bonus = sv.get(StatKey::AttackSpeed);
    let wu_sum = sv.get(StatKey::WindUp);
    let eta = heavy_efficiency(sv.get(StatKey::HeavyEff));
    let k_tier = sp.k_tier.map_or(COMBO_TIER_SIZE, f64::from);
    let m_cap = crate::compile::melee::m_cap_of(sp);
    let m_bcap = sp.m_bcap.map_or(COMBO_BONUS_CAP, f64::from);
    let d0 = sp.combo_dur.or(md.combo_dur);
    let combo_dur = combo_duration(d0, sv.get(StatKey::ComboDur), sv.get(StatKey::ComboDurFlat));
    let ic = (sv.get(StatKey::InitialCombo) + sp.initial_combo.unwrap_or(0.0)).max(0.0);
    // E-7.17: p_tk = 0.15·(1 + modifiers), a window after every n_tk-th qualifying event.
    let enabled = tennokai_enabled(sv);
    let p_tk = if enabled {
        TENNOKAI_CHANCE * (1.0 + sv.get(StatKey::TennokaiChance))
    } else {
        0.0
    };
    let every_stat = sv.get(StatKey::TennokaiEvery).round();
    let tennokai_every = if every_stat >= 1.0 {
        every_stat as u32
    } else if p_tk > 0.0 {
        tennokai_spacing(p_tk)
    } else {
        0
    };
    let window_stat = sv.get(StatKey::TennokaiWindow);
    MeleeResolved {
        attack_speed: attack_speed(md.fr_base, as_bonus),
        wind_up: wind_up(md.wind_up, wu_sum),
        swing: t.heavy_swing.map_or(f64::INFINITY, |d| d.secs),
        combo_dur,
        initial_combo: ic,
        heavy_eff: eta,
        ic_regen: COMBO_REGEN_RATE,
        k_tier,
        m_cap,
        m_bcap,
        p_gain: gain_probability(sv.get(StatKey::ComboCurse)),
        p_acc: sv.get(StatKey::ComboAcc).max(0.0),
        p_rc: sv.get(StatKey::ComboRc).max(0.0),
        tennokai_chance: p_tk,
        tennokai_window: if window_stat > 0.0 {
            window_stat
        } else {
            TENNOKAI_WINDOW
        },
        tennokai_every,
        // E-7.4: the Tennokai wind-up ignores ΣWU; s_tk = 0 (OQ-708).
        wind_up_tk: md.wind_up,
        // 07 E-7.14 δ_PS: the registry row `combo_decay` (a `max` row; 0 = no Power Spike; CONTRACTS.md "T19").
        power_spike: sv.get(StatKey::ComboDecay).max(0.0),
        combo_gain_ext: sv.get(StatKey::ComboGainExt).max(0.0),
        heavy_eff_slam: eta,
        stealth_sdb: None,
        m_ab: md.ability_combo.then_some(1.0),
        finisher: None,
        as_bonus,
        wind_up_speed: 1.0 + wu_sum,
        p_vol: sv.get(StatKey::GlaiveVolatileChance).clamp(0.0, 1.0),
        distance: 0.0,
        proj_speed: 1.0 + sv.get(StatKey::ProjectileSpeed),
    }
}

// ---- stage adapters of the spec-vector harness (engine.md §14; registered in `stage_registry.rs`) ----

/// The stage input object; `StageError::BadInput` for any other JSON value or for a key outside `keys` (a misspelt
/// field is an error, never a silent default). Keys starting with `$` are the harness's reserved fields (`"$ctx"`,
/// `stage_registry.rs` module doc) and are skipped, as T09's adapters do.
fn only<'v>(
    v: &'v serde_json::Value,
    keys: &[&str],
) -> Result<&'v serde_json::Map<String, serde_json::Value>, StageError> {
    let obj = v
        .as_object()
        .ok_or_else(|| StageError::BadInput("the input must be an object".into()))?;
    if let Some(k) = obj
        .keys()
        .find(|k| !k.starts_with('$') && !keys.contains(&k.as_str()))
    {
        return Err(StageError::BadInput(
            format!("unknown field `{k}` (expected one of {})", keys.join(", ")).into(),
        ));
    }
    Ok(obj)
}

/// A JSON number field of a stage input (`None` when absent or `null`).
fn num(v: &serde_json::Value, key: &str) -> Result<Option<f64>, StageError> {
    match v.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(x) => x
            .as_f64()
            .map(Some)
            .ok_or_else(|| StageError::BadInput(format!("`{key}` is not a number").into())),
    }
}

/// A JSON number for a stage output (∞ as the string `"Infinity"`, the readable form of `serde_util::ext_f64`).
fn out_num(x: f64) -> serde_json::Value {
    if x.is_finite() {
        serde_json::json!(x)
    } else if x > 0.0 {
        serde_json::json!("Infinity")
    } else {
        serde_json::Value::Null
    }
}

/// The input fields of stage `melee_timing` (the key set of T09's `07.toml` twin; CONTRACTS.md T08b).
const MELEE_TIMING_KEYS: &[&str] = &[
    "fr_src", "tol", "fr_w", "sum_as", "d_k", "n_k", "sum_s", "wu0", "sum_wu", "t_sw",
];

/// The input fields of stage `combo_gain` (the key set of T09's `07.toml` twin; CONTRACTS.md T08b).
const COMBO_GAIN_KEYS: &[&str] = &[
    "dmg_pct", "p_acc", "x_cur", "c", "k_tier", "m_cap", "m_bcap", "d0", "pct", "flat", "hae",
];

/// The input fields of stage `heavy_hits` (CONTRACTS.md T08b).
const HEAVY_HITS_KEYS: &[&str] = &["base", "flat", "b_ref", "mult", "heavy", "a", "m"];

/// Stage `melee_timing` (07 E-7.1 to E-7.5; CONTRACTS.md T08b). Input fields, each optional (any other field is
/// `StageError::BadInput`): `fr_src` with `tol` (E-7.1, default the wiki tolerance) or `fr_w`; `sum_as` (ΣAS, default
/// 0); `d_k` and `n_k` (E-7.3), `sum_s` (Σ S_e of a loop); `wu0` and `sum_wu` (ΣWU, E-7.4); `t_sw` (E-7.5). Output:
/// `fr_w`, `as`, and when their inputs are given `t_loop`, `dt`, `strikes_per_s`, `s_per_s`, `wu`, `swing`
/// (T_sw / AS).
pub fn stage_melee_timing(v: &serde_json::Value) -> Result<serde_json::Value, StageError> {
    only(v, MELEE_TIMING_KEYS)?;
    let fr_w = match (num(v, "fr_src")?, num(v, "fr_w")?) {
        (Some(src), _) => snap_base_speed(
            src,
            num(v, "tol")?.unwrap_or(crate::spec_constants::MELEE_FR_TOL_WIKI),
        ),
        (None, Some(fr)) => fr,
        (None, None) => {
            return Err(StageError::BadInput(
                "`fr_src` or `fr_w` is required".into(),
            ));
        }
    };
    let as_ = attack_speed(fr_w, num(v, "sum_as")?.unwrap_or(0.0));
    let mut out = serde_json::Map::new();
    out.insert("fr_w".into(), out_num(fr_w));
    out.insert("as".into(), out_num(as_));
    if let (Some(d), Some(n)) = (num(v, "d_k")?, num(v, "n_k")?) {
        let t_loop = d / as_;
        out.insert("t_loop".into(), out_num(t_loop));
        out.insert("dt".into(), out_num(t_loop / n));
        out.insert("strikes_per_s".into(), out_num(n / t_loop));
        if let Some(s) = num(v, "sum_s")? {
            out.insert("s_per_s".into(), out_num(s / t_loop));
        }
    }
    if let Some(wu0) = num(v, "wu0")? {
        out.insert(
            "wu".into(),
            out_num(wind_up(wu0, num(v, "sum_wu")?.unwrap_or(0.0))),
        );
    }
    if let Some(t_sw) = num(v, "t_sw")? {
        out.insert("swing".into(), out_num(t_sw / as_));
    }
    Ok(serde_json::Value::Object(out))
}

/// Stage `combo_gain` (07 E-7.10 to E-7.13, E-7.16; CONTRACTS.md T08b). Input fields, each optional (any other field
/// is `StageError::BadInput`): `dmg_pct` (Dmg %) with `p_acc` and `x_cur` (default 0) → `g`, `p_gain`, `expected`;
/// `c` with `k_tier`, `m_cap`, `m_bcap` (defaults 20, 12, 12) → `m`, `m_b`; `d0` (absent or `null` with `pct` present
/// = no base, ∞), `pct`, `flat` → `d_cb` (`null` = undefined, `"Infinity"` = no expiry); `hae` → `eta`.
pub fn stage_combo_gain(v: &serde_json::Value) -> Result<serde_json::Value, StageError> {
    only(v, COMBO_GAIN_KEYS)?;
    let mut out = serde_json::Map::new();
    if let Some(d) = num(v, "dmg_pct")? {
        let g = strike_gain(d / crate::spec_constants::STANCE_DMG_PERCENT);
        let p_gain = gain_probability(num(v, "x_cur")?.unwrap_or(0.0));
        out.insert("g".into(), out_num(g));
        out.insert("p_gain".into(), out_num(p_gain));
        out.insert(
            "expected".into(),
            out_num(expected_gain(g, num(v, "p_acc")?.unwrap_or(0.0), p_gain)),
        );
    }
    if let Some(c) = num(v, "c")? {
        let k = num(v, "k_tier")?.unwrap_or(COMBO_TIER_SIZE);
        let cap = num(v, "m_cap")?.unwrap_or(crate::spec_constants::COMBO_CAP);
        let bcap = num(v, "m_bcap")?.unwrap_or(COMBO_BONUS_CAP);
        out.insert("m".into(), out_num(combo_mult(c, k, cap)));
        out.insert("m_b".into(), out_num(combo_mult_bonus(c, k, cap, bcap)));
    }
    if v.get("d0").is_some() || v.get("pct").is_some() || v.get("flat").is_some() {
        let d = combo_duration(
            num(v, "d0")?,
            num(v, "pct")?.unwrap_or(0.0),
            num(v, "flat")?.unwrap_or(0.0),
        );
        let d = if d > 0.0 {
            out_num(d)
        } else {
            serde_json::Value::Null
        };
        out.insert("d_cb".into(), d);
    }
    if let Some(hae) = num(v, "hae")? {
        out.insert("eta".into(), out_num(heavy_efficiency(hae)));
    }
    Ok(serde_json::Value::Object(out))
}

/// Stage `heavy_hits` (07 E-7.20, E-7.20b; CONTRACTS.md T08b): the base of each melee instance of a hit list.
/// Input (any other field is `StageError::BadInput`): `base` (Bw_t + V_t per type, a map `{ "IMP": 189 }`), `flat` (X_t, same form, default none), `b_ref`,
/// `mult` (the list of H_j or S_j), `heavy` (E-7.20b, default true), `a` (A, default 0), `m` (the combo multiplier,
/// default 1). Output: `hits`, one `{ base_total, b_ref, y, y_m }` per entry, with `y = B'·(1 + A)` (the base scalar
/// without CO and G_F) and `y_m = y·m`.
pub fn stage_heavy_hits(v: &serde_json::Value) -> Result<serde_json::Value, StageError> {
    only(v, HEAVY_HITS_KEYS)?;
    let vec_of = |key: &str| -> Result<DamageVec, StageError> {
        let mut out = [0.0; N_DT];
        if let Some(map) = v.get(key).and_then(|x| x.as_object()) {
            for (k, x) in map {
                let t: wfd_model::DamageType = k.parse().map_err(|_| {
                    StageError::BadInput(format!("unknown damage type `{k}`").into())
                })?;
                out[t.index()] = x.as_f64().ok_or_else(|| {
                    StageError::BadInput(format!("`{key}.{k}` is not a number").into())
                })?;
            }
        }
        Ok(out)
    };
    let base = vec_of("base")?;
    let flat = vec_of("flat")?;
    let b_ref = num(v, "b_ref")?.unwrap_or_else(|| base.iter().sum());
    let heavy = v.get("heavy").and_then(|x| x.as_bool()).unwrap_or(true);
    let a = num(v, "a")?.unwrap_or(0.0);
    let m = num(v, "m")?.unwrap_or(1.0);
    let mults = v
        .get("mult")
        .and_then(|x| x.as_array())
        .ok_or_else(|| StageError::BadInput("`mult` must be a list".into()))?;
    let mut hits = Vec::new();
    for x in mults {
        let h = x
            .as_f64()
            .ok_or_else(|| StageError::BadInput("`mult` holds a non-number".into()))?;
        let (b, r) = melee_instance_base(&base, &flat, b_ref, h, heavy);
        let total: f64 = b.iter().sum();
        let y = total * (1.0 + a);
        hits.push(serde_json::json!({
            "base_total": total, "b_ref": r, "y": y, "y_m": y * m,
        }));
    }
    Ok(serde_json::json!({ "hits": hits }))
}

#[cfg(test)]
// Exact comparisons are intended: the expected values are the spec's exact numbers or the same f64 operations.
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::compile::melee::resolve_combo_tables;
    use crate::compile::melee::test_fixture::{mini_bundle, weapon_by_slug};
    use crate::spec_constants::{MELEE_FR_TOL_PE, MELEE_FR_TOL_WIKI};
    use wfd_model::{CompatFlags, N_STATS, StanceId};

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    fn sv_with(entries: &[(StatKey, f64)]) -> StatVecF {
        let mut sv = StatVecF([0.0; N_STATS]);
        for (k, v) in entries {
            sv.0[k.index()] = *v;
        }
        sv
    }

    #[test]
    fn melee_tv_07_01_attack_speed_and_loop_timing() {
        // E-7.1: Nikana Prime 1.08 → 65/60 (wiki tolerance); Spinnerex 1.36 stays (PE tolerance).
        let fr = snap_base_speed(1.08, MELEE_FR_TOL_WIKI);
        assert_eq!(fr, 65.0 / 60.0);
        assert_eq!(snap_base_speed(1.36, MELEE_FR_TOL_PE), 1.36);
        assert_eq!(snap_base_speed(0.833, MELEE_FR_TOL_WIKI), 50.0 / 60.0);
        // Guiding Light D_K = 2.6, N_K = 8, ΣS = 19.0.
        for (sum, as_, t_loop, sps, s_per_s) in [
            (0.0, 1.0833333333, 2.4, 3.3333333333, 7.9166666667),
            (
                1.45,
                2.6541666667,
                0.9795918367,
                8.1666666667,
                19.3958333333,
            ),
        ] {
            let a = attack_speed(fr, sum);
            assert!(close(a, as_, 1e-9), "{a}");
            let tl = 2.6 / a;
            assert!(close(tl, t_loop, 1e-9));
            assert!(close(8.0 / tl, sps, 1e-9));
            assert!(close(19.0 / tl, s_per_s, 1e-9));
        }
        // Without the snap: 2.4074074 s and 0.9826152 s.
        assert!(close(2.6 / attack_speed(1.08, 0.0), 2.4074074, 1e-7));
        assert!(close(2.6 / attack_speed(1.08, 1.45), 0.9826152, 1e-7));
        // The 0.05 floor (Spoiled Strike −0.20 cannot reach it, a larger penalty can).
        assert_eq!(attack_speed(1.0, -2.0), MELEE_AS_FLOOR);
    }

    #[test]
    fn melee_tv_07_06_combo_duration() {
        for (d0, pct, flat, expect) in [
            (5.0, 0.0, 0.0, 5.0),
            (5.0, -0.5, 12.0, 14.5),
            (5.0, -1.0, 0.0, 0.0),
            (5.0, -1.0, 10.0, 10.0),
            (5.0, 0.0, 28.0, 33.0),
            (6.0, 0.0, 0.0, 6.0),
            (5.0, -1.0, 0.05, 0.1),
        ] {
            assert!(close(combo_duration(Some(d0), pct, flat), expect, 1e-12));
        }
        assert_eq!(combo_duration(None, -0.5, 0.0), f64::INFINITY);
    }

    #[test]
    fn melee_tv_07_11_combo_gain_rounding() {
        for (pct, g) in [
            (40.0, 0.0),
            (50.0, 1.0),
            (100.0, 1.0),
            (125.0, 1.0),
            (150.0, 2.0),
            (166.0, 2.0),
            (180.0, 2.0),
            (185.0, 2.0),
            (215.0, 2.0),
            (220.0, 2.0),
            (225.0, 2.0),
            (250.0, 3.0),
            (450.0, 5.0),
            (555.0, 6.0),
        ] {
            assert_eq!(strike_gain(pct / 100.0), g, "{pct}");
        }
    }

    #[test]
    fn melee_tv_07_25_expected_gains() {
        // A 300 % strike, p_acc 0.20: 3.2; curses 0.561, 0.685, 1.038.
        assert!(close(expected_gain(3.0, 0.2, 1.0), 3.2, 1e-12));
        assert!(close(
            expected_gain(3.0, 0.2, gain_probability(0.561)),
            1.4048,
            1e-12
        ));
        assert!(close(
            expected_gain(3.0, 0.2, gain_probability(0.685)),
            1.008,
            1e-12
        ));
        assert_eq!(expected_gain(3.0, 0.2, gain_probability(1.038)), 0.0);
        // A 0-point strike never gains (x_cb needs g > 0).
        assert_eq!(expected_gain(0.0, 0.2, 1.0), 0.0);
        // Redeemer Prime shot: 10 pellets × (1 + 0.2).
        assert!(close(10.0 * expected_gain(1.0, 0.2, 1.0), 12.0, 1e-12));
        // The Relentless Combination events of the vector run through the generator (schedule::melee TV-07-25).
    }

    #[test]
    fn melee_tv_07_26_combo_tiers() {
        let m = |c, k, cap| combo_mult(c, k, cap);
        let got: Vec<f64> = [19.0, 20.0, 219.0, 220.0, 1000.0]
            .iter()
            .map(|c| m(*c, 20.0, 12.0))
            .collect();
        assert_eq!(got, [1.0, 2.0, 11.0, 12.0, 12.0]);
        // Venka Prime: M_cap 13, bonuses at 12.
        let got: Vec<(f64, f64)> = [219.0, 220.0, 239.0, 240.0, 400.0]
            .iter()
            .map(|c| (m(*c, 20.0, 13.0), combo_mult_bonus(*c, 20.0, 13.0, 12.0)))
            .collect();
        assert_eq!(
            got,
            [
                (11.0, 11.0),
                (12.0, 12.0),
                (12.0, 12.0),
                (13.0, 12.0),
                (13.0, 12.0)
            ]
        );
        // Dex Nikana: k_tier 11, M_cap 11, M_bcap 11.
        let got: Vec<f64> = [10.0, 11.0, 109.0, 110.0, 300.0]
            .iter()
            .map(|c| combo_mult_bonus(*c, 11.0, 11.0, 11.0))
            .collect();
        assert_eq!(got, [1.0, 2.0, 10.0, 11.0, 11.0]);
    }

    #[test]
    fn melee_tv_07_16_wave_falloff() {
        let got: Vec<f64> = [0.0, 2.5, 35.0, 70.0, 80.0]
            .iter()
            .map(|d| wave_falloff(*d))
            .collect();
        assert!(close(got[1], 0.9642857, 1e-7));
        assert_eq!([got[0], got[2], got[3], got[4]], [1.0, 0.5, 0.0, 0.0]);
    }

    #[test]
    fn melee_tv_07_04_incarnon_flat_on_a_heavy() {
        // B_ref = 200 (one type), X = 30, A = 1.65, H = 6, M = 4, no CO.
        let mut bw = [0.0; N_DT];
        bw[0] = 200.0;
        let mut x = [0.0; N_DT];
        x[0] = 30.0;
        let (b, b_ref) = melee_instance_base(&bw, &x, 200.0, 6.0, true);
        let y = b[0] * 2.65;
        assert!(close(y, 3259.5, 1e-12));
        assert!(close(y * 4.0, 13038.0, 1e-12));
        assert_eq!(b_ref, 1200.0);
        // The inspiration's (B + X)·H·(1 + A)·M = 14,628 (D-702) is the light form with H: S·(B + X).
        let (b, _) = melee_instance_base(&bw, &x, 200.0, 6.0, false);
        assert!(close(b[0] * 2.65 * 4.0, 14628.0, 1e-12));
        // A 300 % light strike: S·(Bw + V + X) (Decision); the OQ-725 alternative S·(Bw + V) + X is the heavy form.
        let (b, _) = melee_instance_base(&bw, &x, 200.0, 3.0, false);
        assert!(close(b[0] * 2.65, 1828.5, 1e-12));
        let (b, _) = melee_instance_base(&bw, &x, 200.0, 3.0, true);
        assert!(close(b[0] * 2.65, 1669.5, 1e-12));
    }

    #[test]
    fn melee_tv_07_17_paracesis_heavy_base() {
        // Paracesis IMP 48.8, PUN 17.8, SLA 155.4 (B = 222), Pressure Point 1.20, Fever Strike 0.90, H 6, M 7.
        let mut bw = [0.0; N_DT];
        bw[0] = 48.8;
        bw[1] = 17.8;
        bw[2] = 155.4;
        let (b, b_ref) = melee_instance_base(&bw, &[0.0; N_DT], 222.0, 6.0, true);
        let total: f64 = b.iter().sum();
        assert!(close(total, 1332.0, 1e-12));
        assert!(close(b_ref, 1332.0, 1e-12));
        // Without quantization: 222 × 2.2 × 1.9 × 6 × 7 = 38,974.32 (the page's number).
        assert!(close(total * 2.2 * 1.9 * 7.0, 38974.32, 1e-12));
        // With the E-3 quantization (q = 7, 3, 22, 29 / 32): 39,102.525, T13's part of TV-07-17 (composition).
    }

    #[test]
    fn melee_resolved_reads_the_stat_rows_and_the_tables() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let md = w.melee.as_ref().expect("melee");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let ctx = StageCtx::new(&b.rules, CompatFlags::empty());
        let sv = sv_with(&[
            (StatKey::AttackSpeed, 1.45),
            (StatKey::WindUp, 0.6),
            (StatKey::HeavyEff, 1.4),
            (StatKey::InitialCombo, 30.0),
            (StatKey::ComboDur, -0.5),
            (StatKey::ComboDurFlat, 12.0),
            (StatKey::ComboAcc, 0.2),
            (StatKey::ComboCurse, 0.561),
            (StatKey::TennokaiEvery, 4.0),
        ]);
        let m = melee_resolved(&ctx, md, &sv, &t);
        assert!(close(m.attack_speed, md.fr_base * 2.45, 1e-12));
        assert!(close(m.wind_up, 0.5 / 1.6, 1e-12));
        assert_eq!(m.wind_up_tk, 0.5);
        assert_eq!(m.heavy_eff, 0.9);
        assert_eq!(m.initial_combo, 30.0);
        assert!(close(m.combo_dur, 14.5, 1e-12));
        assert_eq!((m.k_tier, m.m_cap, m.m_bcap), (20.0, 12.0, 12.0));
        assert!(close(m.p_gain, 0.439, 1e-12));
        assert_eq!(m.tennokai_every, 4);
        assert_eq!(m.tennokai_window, 2.0);
        assert_eq!(m.m_ab, None);
        // The fixture has no heavy Duration: no T_sw.
        assert_eq!(m.swing, f64::INFINITY);
        // Dreamer's Wrath alone: p_tk = 0.225, n_tk = ceil(1/0.225) = 5; plain chance: 7.
        let m = melee_resolved(&ctx, md, &sv_with(&[(StatKey::TennokaiChance, 0.5)]), &t);
        assert!(close(m.tennokai_chance, 0.225, 1e-12));
        assert_eq!(m.tennokai_every, 5);
        assert_eq!(tennokai_spacing(TENNOKAI_CHANCE), 7, "ceil(1 / 0.15)");
        assert_eq!(tennokai_spacing(0.2), 5, "ceil(1 / 0.2)");
        assert_eq!(tennokai_spacing(2.0), 1);
        // No Tennokai row: no window.
        let m = melee_resolved(&ctx, md, &sv_with(&[]), &t);
        assert_eq!((m.tennokai_chance, m.tennokai_every), (0.0, 0));
        assert_eq!(m.power_spike, 0.0);
        // Power Spike (07 E-7.14): the registry row `combo_decay` is δ_PS (CONTRACTS.md "T19", T08b-4).
        let m = melee_resolved(&ctx, md, &sv_with(&[(StatKey::ComboDecay, 5.0)]), &t);
        assert_eq!(m.power_spike, 5.0);
    }

    #[test]
    fn melee_stage_adapters() {
        let out = stage_melee_timing(&serde_json::json!({
            "fr_src": 1.08, "sum_as": 1.45, "d_k": 2.6, "n_k": 8, "sum_s": 19.0, "wu0": 1.2, "sum_wu": 0.6,
            "t_sw": 1.95
        }))
        .expect("timing");
        assert_eq!(out["fr_w"].as_f64(), Some(65.0 / 60.0));
        assert!(close(
            out["t_loop"].as_f64().expect("t_loop"),
            0.9795918367,
            1e-9
        ));
        assert!(close(
            out["s_per_s"].as_f64().expect("s"),
            19.3958333333,
            1e-9
        ));
        assert!(close(out["wu"].as_f64().expect("wu"), 0.75, 1e-12));
        assert!(stage_melee_timing(&serde_json::json!({})).is_err());
        let out = stage_combo_gain(&serde_json::json!({
            "dmg_pct": 300, "p_acc": 0.2, "x_cur": 0.561, "c": 239, "m_cap": 13, "d0": 5, "pct": -1.0, "hae": 1.2
        }))
        .expect("gain");
        assert_eq!(out["g"].as_f64(), Some(3.0));
        assert!(close(out["expected"].as_f64().expect("e"), 1.4048, 1e-12));
        assert_eq!(
            (out["m"].as_f64(), out["m_b"].as_f64()),
            (Some(12.0), Some(12.0))
        );
        assert!(out["d_cb"].is_null());
        assert_eq!(out["eta"].as_f64(), Some(0.9));
        let out = stage_combo_gain(&serde_json::json!({ "d0": null, "pct": 0.0 })).expect("xoris");
        assert_eq!(out["d_cb"], serde_json::json!("Infinity"));
        let out = stage_heavy_hits(&serde_json::json!({
            "base": { "IMP": 200 }, "flat": { "IMP": 30 }, "b_ref": 200, "mult": [6.0], "a": 1.65, "m": 4
        }))
        .expect("heavy");
        assert!(close(
            out["hits"][0]["y_m"].as_f64().expect("y"),
            13038.0,
            1e-12
        ));
        let out = stage_heavy_hits(&serde_json::json!({
            "base": { "IMP": 200 }, "flat": { "IMP": 30 }, "mult": [3.0], "heavy": false, "a": 1.65
        }))
        .expect("light");
        assert!(close(
            out["hits"][0]["y"].as_f64().expect("y"),
            1828.5,
            1e-12
        ));
        assert!(
            stage_heavy_hits(&serde_json::json!({ "base": { "XYZ": 1 }, "mult": [1] })).is_err()
        );
    }

    /// The inputs of T09's twin (`tests/spec_vectors/07.toml`, TV-07-01 and TV-07-11) run through the adapters, and a
    /// field outside the documented set is an error rather than a silent default (CONTRACTS.md T08b).
    #[test]
    fn melee_stage_adapters_take_the_twin_inputs_and_reject_unknown_fields() {
        for (sum_as, as_, t_loop, sps, s_per_s) in [
            (0.0, 1.0833333333, 2.4, 3.3333333333, 7.9166666667),
            (
                1.45,
                2.6541666667,
                0.9795918367,
                8.1666666667,
                19.3958333333,
            ),
        ] {
            let out = stage_melee_timing(&serde_json::json!({
                "fr_src": 1.08, "d_k": 2.6, "n_k": 8, "sum_s": 19.0, "sum_as": sum_as
            }))
            .expect("TV-07-01");
            let get = |k: &str| out[k].as_f64().unwrap_or(f64::NAN);
            assert!(close(get("fr_w"), 1.0833333333, 1e-10));
            assert!(close(get("as"), as_, 1e-10));
            assert!(close(get("t_loop"), t_loop, 1e-10));
            assert!(close(get("strikes_per_s"), sps, 1e-10));
            assert!(close(get("s_per_s"), s_per_s, 1e-10));
        }
        for (pct, g) in [
            (40, 0.0),
            (50, 1.0),
            (125, 1.0),
            (150, 2.0),
            (250, 3.0),
            (555, 6.0),
        ] {
            let out = stage_combo_gain(&serde_json::json!({ "dmg_pct": pct })).expect("TV-07-11");
            assert_eq!(out["g"].as_f64(), Some(g), "{pct} %");
        }
        for bad in [
            serde_json::json!({ "fr_src": 1.08, "as_sum": 1.45 }),
            serde_json::json!({ "fr_src": 1.08, "s_sum": 19.0, "d_k": 2.6, "n_k": 8 }),
        ] {
            assert!(matches!(
                stage_melee_timing(&bad),
                Err(StageError::BadInput(_))
            ));
        }
        assert!(matches!(
            stage_combo_gain(&serde_json::json!({ "dmg": 40 })),
            Err(StageError::BadInput(_))
        ));
        assert!(matches!(
            stage_heavy_hits(&serde_json::json!({ "mult": [1.0], "M": 4 })),
            Err(StageError::BadInput(_))
        ));
        assert!(stage_combo_gain(&serde_json::json!([1, 2])).is_err());
    }
}
