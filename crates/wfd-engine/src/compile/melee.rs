//! Melee compile step (07 E-7.0b, §8.1, E-7.31; domain-model.md §9.3): the combo tables of the equipped stance
//! resolved once per scenario, and the [`MeleePlan`] of every melee attack from the T-30 toggles
//! (`Toggles.melee_plans`, `Toggles.melee_plan`) and the T-09 rule. `melee_schedule` (`schedule/melee.rs`) takes the
//! plan. Owner: T08b.
//!
//! Besides the combos, the E-7.0b resolution fixes what only the whole bundle can give (CONTRACTS.md "T08b · Engine
//! melee"): the loop durations D_K of E-7.3 with their fallback `N_K·τ_class·f_K` (τ_class and f_sl are medians
//! over every stance and stanceless table), the heavy swing time T_sw of E-7.5 with its fallback τ_heavy (a median
//! over every heavy combo with a Duration), and the 9-D row each combo type reads for r_in (E-7.21: the equipped
//! stance's own row, or the class's first row for the shared combos). 07 §5.2 says the pipeline recomputes τ_class
//! and f_sl from the module; the bundle holds the normalised module tables, so the engine forms the same medians
//! from them (and a median over an empty set leaves the duration unresolved, `EngineError::MissingData` at the
//! event bound).

use smallvec::SmallVec;
use wfd_model::{
    Attack, AttackIdx, AttackKey, AttackRoles, Bundle, Combo, ComboDuration, ComboSource,
    ComboSpecials, ComboTable, ComboTableId, ComboType, HeavyPolicy, MeleeClass, MeleeData,
    MeleePlanSel, MeleeTables, N_COMBO_TYPES, StanceId, Synthesized, ThrowKind, Toggles, Weapon,
    WeaponId,
};

use crate::spec_constants::COMBO_CAP;

/// The plan kinds of 07 §8.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanKind {
    /// `light_loop(K)`: combo K repeated.
    LightLoop,
    /// `slide_loop`: the shared Slide combo repeated.
    SlideLoop,
    /// `heavy_loop`: heavies back to back, alternating h = 1, 2.
    HeavyLoop,
    /// `build_spend(M_trig)`: light loop until M(c̄) ≥ M_trig, then one heavy.
    BuildSpend,
    /// `tennokai`: n_tk qualifying inputs, then one Tennokai heavy (E-7.17).
    Tennokai,
    /// `slam_loop`: one slam every T_slam.
    SlamLoop,
    /// `heavy_slam_loop`: one heavy slam every max(T_slam, regeneration wait).
    HeavySlamLoop,
    /// `glaive_cycle`: throw, hit, heavy detonation, catch (07 §9.4).
    GlaiveCycle,
    /// `cycle_loop`: one 100 % strike every T_cyc (weapons without a light combo).
    CycleLoop,
    /// `data_attack_loop`: one instance of a directly selected data attack every T_cyc.
    DataAttackLoop,
}

/// The plan of one melee attack with its parameters resolved (07 §8.1, E-7.31). Fields a kind does not use keep
/// their defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeleePlan {
    /// The plan kind.
    pub kind: PlanKind,
    /// The combo K of light phases (`BuildDoc.stance_combo`, default Neutral; Slide for `slide_loop`).
    pub combo: ComboType,
    /// `build_spend` M_trig (default M_cap).
    pub k: f64,
    /// `heavy_loop` policy (`full_regen` default).
    pub policy: HeavyPolicy,
    /// `heavy_loop` `heavy_cancel` t_dmg (s); `None` = off (07 E-7.30, OQ-701).
    pub heavy_cancel: Option<f64>,
    /// `slam_loop` / `heavy_slam_loop` T_slam (s, default 1).
    pub t_slam: f64,
    /// `glaive_cycle` throw kind (charged default).
    pub throw: ThrowKind,
    /// `cycle_loop` / `data_attack_loop` user cycle time T_cyc (s); `None` = the 07 §8.1 default.
    pub t_cyc: Option<f64>,
    /// T-09 M_start (07 E-7.31; `Toggles.heavy.start_combo` clamped to [1, M_cap], D-063); `None` = T-09 off. The
    /// schedule computes the start count from the build: c(0) = IC, or max(IC, k_tier·(M_start − 1)) with T-09,
    /// with IC = `MeleeResolved.initial_combo` and k_tier = `MeleeResolved.k_tier` (E-7.15 sources are build stats,
    /// which L0 does not see). Replaces `start_count: f64` (contract review ENG-14).
    pub m_start: Option<f64>,
    /// T-10 value V (07 E-7.31, E-7.18): every instance of the default row of E-7.18 (light-type instances) uses
    /// M_b = min(V, M_bcap) instead of the count, while the count still evolves, and heavies and the Lifted duration
    /// read the count (E-7.31: "the count still evolves (used by heavies and Lifted)"); `None` = T-10 off. Addition,
    /// contract review ENG-13.
    pub light_combo_fixed: Option<f64>,
}

impl MeleePlan {
    /// A plan of kind `kind` on combo `combo` with every parameter at its 07 §8.1 default (M_trig = `m_cap`,
    /// `full_regen`, no `heavy_cancel`, T_slam 1 s, charged throws, default T_cyc, T-09 and T-10 off). Addition
    /// (T08b).
    pub fn new(kind: PlanKind, combo: ComboType, m_cap: f64) -> MeleePlan {
        MeleePlan {
            kind,
            combo,
            k: m_cap,
            policy: HeavyPolicy::FullRegen,
            heavy_cancel: None,
            t_slam: 1.0,
            throw: ThrowKind::Charged,
            t_cyc: None,
            m_start: None,
            light_combo_fixed: None,
        }
    }
}

/// One combo of a table in the bundle: `Bundle.combo_tables[table].combos[index]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ComboRef {
    /// The table.
    pub table: ComboTableId,
    /// Index of the combo within the table.
    pub index: u8,
}

/// The E-7.0b result held by a compiled scenario (owned indices instead of the borrowed `MeleeTables`). The fields
/// after `combos` are additions of T08b (CONTRACTS.md "T08b · Engine melee"; `Eq` was dropped with them): the
/// bundle-wide parts of the resolution, copied into every [`MeleeTables`] that [`MeleeTablesOwned::tables`] builds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MeleeTablesOwned {
    /// The combo supplying each `ComboType`, indexed by `ComboType::index`.
    pub combos: [Option<ComboRef>; N_COMBO_TYPES],
    /// The weapon (its bundle record supplies `MeleeTables.attacks`).
    pub weapon: Option<WeaponId>,
    /// D_K at attack speed 1.0 per combo type (07 E-7.3; `MeleeTables.durations`).
    pub durations: [Option<ComboDuration>; N_COMBO_TYPES],
    /// T_sw at attack speed 1.0 (07 E-7.5; `MeleeTables.heavy_swing`).
    pub heavy_swing: Option<ComboDuration>,
    /// Index into `Rules.melee.stance_co` of the 9-D row each combo type reads (07 E-7.21); the cell is that row's
    /// column of the combo type.
    pub co_rows: [Option<u16>; N_COMBO_TYPES],
}

impl MeleeTablesOwned {
    /// The borrowed form over the bundle; the heavy and the specials come from the (assembled) weapon's melee data.
    /// `md.heavy_swing`, when set, wins over the stored T_sw (an assembled weapon's own value). T08b.
    pub fn tables<'b>(&self, b: &'b Bundle, md: &'b MeleeData) -> MeleeTables<'b> {
        let mut combos: [Option<&'b Combo>; N_COMBO_TYPES] = [None; N_COMBO_TYPES];
        for (slot, r) in combos.iter_mut().zip(self.combos.iter()) {
            *slot = r.and_then(|r| combo_at(b, &r));
        }
        let rules = &b.rules.melee;
        let mut co_ratios: [Option<&'b [f64]>; N_COMBO_TYPES] = [None; N_COMBO_TYPES];
        for (k, slot) in co_ratios.iter_mut().enumerate() {
            *slot = self.co_rows[k]
                .and_then(|i| rules.stance_co.get(usize::from(i)))
                .and_then(|row| row.cells.get(&ComboType::ALL[k]))
                .map(|v| v.as_slice());
        }
        let attacks = self
            .weapon
            .and_then(|w| b.weapons.get(w.idx()))
            .map(|w| w.attacks.as_slice())
            .unwrap_or(&[]);
        MeleeTables {
            combos,
            heavy: md.heavy.as_ref(),
            rules,
            specials: &md.specials,
            data: Some(md),
            attacks,
            durations: self.durations,
            heavy_swing: md.heavy_swing.map(data_duration).or(self.heavy_swing),
            co_ratios,
        }
    }

    /// [`MeleeTablesOwned::tables`] over the assembled weapon `w` (`CompiledScenario.weapon.weapon`): its melee data and
    /// its attacks, so the schedule sees an assembled zaw's synthesized slam attacks and fire rates (07 E-7.42) and an
    /// `AttackIdx` of the scenario names the assembled attack; `None` without melee data. `melee_schedule_for` uses it.
    /// Addition (T08b review fix).
    pub fn tables_for<'x>(&self, b: &'x Bundle, w: &'x Weapon) -> Option<MeleeTables<'x>> {
        let md = w.melee.as_ref()?;
        let mut t = self.tables(b, md);
        t.attacks = w.attacks.as_slice();
        Some(t)
    }
}

/// Melee part of a compiled scenario (engine.md §5).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompiledMelee {
    /// E-7.0b result for the equipped stance.
    pub tables: MeleeTablesOwned,
    /// The plan of every melee attack the scenario evaluates.
    pub plans: SmallVec<[(AttackIdx, MeleePlan); 4]>,
}

impl CompiledMelee {
    /// The plan of attack `a`, if the scenario evaluates it. Addition (T08b).
    pub fn plan(&self, a: AttackIdx) -> Option<&MeleePlan> {
        self.plans.iter().find(|(x, _)| *x == a).map(|(_, p)| p)
    }
}

/// L0's melee part in one call (engine.md §3, §5): [`resolve_combo_refs`] for the equipped stance and, for every
/// attack of the weapon, [`plan_selection`] then [`melee_plan`] with the build's light combo `combo`
/// (`BuildDoc.stance_combo`, Neutral by default). `None` for a weapon without melee data. Addition (T08b).
pub fn compile_melee(
    b: &Bundle,
    w: &Weapon,
    stance: Option<StanceId>,
    toggles: &Toggles,
    combo: ComboType,
) -> Option<CompiledMelee> {
    let md = w.melee.as_ref()?;
    let plans = w
        .attacks
        .iter()
        .enumerate()
        .filter_map(|(i, atk)| {
            let idx = AttackIdx(u8::try_from(i).ok()?);
            let sel = plan_selection(toggles, &atk.key, atk);
            Some((idx, melee_plan(&sel, atk, toggles, combo, md)))
        })
        .collect();
    Some(CompiledMelee {
        tables: resolve_combo_refs(b, w, stance),
        plans,
    })
}

/// 07 E-7.0b: the table that supplies each combo type for weapon `w` with stance `stance` (fixed stance of exalted
/// melee, UniqueToWeapon tables, the stanceless table of the class, `FromWeapon` combos). The borrowed form of
/// [`resolve_combo_refs`] over the bundle's record of `w` (`MeleeTables` borrows from the bundle). T08b.
pub fn resolve_combo_tables<'b>(
    b: &'b Bundle,
    w: &Weapon,
    stance: Option<StanceId>,
) -> MeleeTables<'b> {
    let owned = resolve_combo_refs(b, w, stance);
    match b.weapons.get(w.id.idx()).and_then(|bw| bw.melee.as_ref()) {
        Some(md) => owned.tables(b, md),
        None => MeleeTables {
            combos: [None; N_COMBO_TYPES],
            heavy: None,
            rules: &b.rules.melee,
            specials: &NO_SPECIALS,
            data: None,
            attacks: &[],
            durations: [None; N_COMBO_TYPES],
            heavy_swing: None,
            co_ratios: [None; N_COMBO_TYPES],
        },
    }
}

/// The specials of a weapon without melee data (every default of 07 E-7.10).
static NO_SPECIALS: ComboSpecials = ComboSpecials {
    k_tier: None,
    m_cap: None,
    m_bcap: None,
    combo_dur: None,
    initial_combo: None,
    slam_gain: None,
    heavy_slam_entries: Vec::new(),
};

/// Where a resolved combo came from (E-7.0b rules; E-7.21 reads it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// The UniqueToWeapon table (rule 1).
    Unique,
    /// The equipped (or fixed) stance (rules 2-3).
    Stance,
    /// The stanceless table of the class (rule 4).
    Stanceless,
}

/// 07 E-7.0b in the owned form a compiled scenario keeps ([`MeleeTablesOwned`]: table and combo indices instead of
/// the borrowed `MeleeTables` of [`resolve_combo_tables`]); `CompiledMelee.tables` is built with it. Addition,
/// contract review ENG-21. T08b.
///
/// Besides the combos it resolves D_K (E-7.3), T_sw (E-7.5) and the 9-D rows of E-7.21 (module doc).
pub fn resolve_combo_refs(b: &Bundle, w: &Weapon, stance: Option<StanceId>) -> MeleeTablesOwned {
    let mut out = MeleeTablesOwned {
        weapon: Some(w.id),
        ..MeleeTablesOwned::default()
    };
    let Some(md) = w.melee.as_ref() else {
        return out;
    };
    // E-7.0b: exalted melee always uses its fixed stance (09 stance_fixed).
    let exalted = md.class == MeleeClass::ExaltedWeapon;
    let st = if exalted { md.fixed_stance } else { stance };
    let st_table = st
        .and_then(|s| b.stances.get(s.idx()))
        .map(|s| s.table)
        .filter(|t| b.combo_tables.get(t.idx()).is_some());
    let u_table = md.unique.filter(|t| b.combo_tables.get(t.idx()).is_some());
    // Rule 4 needs a stanceless table; the exalted classes have none (`MeleeData.stanceless` names their stance).
    let t_table = Some(md.stanceless).filter(|t| {
        b.combo_tables
            .get(t.idx())
            .is_some_and(|tb| matches!(tb.source, ComboSource::Stanceless(_)))
    });

    let mut origins: [Option<Origin>; N_COMBO_TYPES] = [None; N_COMBO_TYPES];
    for kind in ComboType::ALL {
        let pick = |t: Option<ComboTableId>, accept_from_weapon: bool| {
            t.and_then(|t| {
                find_combo(b, t, kind)
                    .filter(|(_, c)| accept_from_weapon || !c.from_weapon)
                    .map(|(i, _)| ComboRef { table: t, index: i })
            })
        };
        let chosen = if let Some(r) = pick(u_table, false) {
            Some((r, Origin::Unique))
        } else if let Some(r) = pick(st_table, false) {
            Some((r, Origin::Stance))
        } else if let Some(r) = pick(st_table, true).filter(|_| exalted) {
            Some((r, Origin::Stance))
        } else {
            pick(t_table, true).map(|r| (r, Origin::Stanceless))
        };
        if let Some((r, o)) = chosen {
            out.combos[kind.index()] = Some(r);
            origins[kind.index()] = Some(o);
        }
    }

    // E-7.3 durations of the loops; the Heavy combo keeps only a data duration (E-7.5 gives the swing time).
    let mut stats = DurationStats::new(b, md.class);
    for kind in ComboType::ALL {
        let k = kind.index();
        let (Some(r), Some(o)) = (out.combos[k], origins[k]) else {
            continue;
        };
        let (Some(table), Some(combo)) = (b.combo_tables.get(r.table.idx()), combo_at(b, &r))
        else {
            continue;
        };
        out.durations[k] = match data_duration_of(table, combo) {
            Some(d) => Some(data_duration(d)),
            None if kind == ComboType::Heavy => None,
            None => stats.fallback(combo, o == Origin::Stanceless || combo.from_weapon),
        };
    }
    // E-7.5 T_sw: data on the weapon, else the Heavy combo's Duration per heavy attack, else τ_heavy.
    let heavy_combo = out.combos[ComboType::Heavy.index()].and_then(|r| combo_at(b, &r));
    out.heavy_swing = md
        .heavy_swing
        .map(data_duration)
        .or_else(|| match heavy_combo {
            Some(c) if c.n_inputs > 0 && c.duration.is_some() => {
                c.duration.map(|d| data_duration(d / f64::from(c.n_inputs)))
            }
            _ if md.heavy.is_some() || heavy_combo.is_some() => tau_heavy(b).map(fallback_duration),
            _ => None,
        });

    // E-7.21: the 9-D row of each combo type.
    let rules = &b.rules.melee;
    let stance_row = st.and_then(|s| stance_co_row(b, s));
    let class_row = rules
        .stance_co
        .iter()
        .position(|r| r.first_of_class && r.class == md.class)
        .and_then(|i| u16::try_from(i).ok());
    for kind in ComboType::ALL {
        let k = kind.index();
        let present = out.combos[k].is_some() || (kind == ComboType::Heavy && md.heavy.is_some());
        if !present || matches!(kind, ComboType::Slam | ComboType::HeavySlam) {
            continue;
        }
        out.co_rows[k] = if exalted {
            // Exalted stances read every column from their own row (07 E-7.21; CONTRACTS.md T03c "9-D exalted rows").
            stance_row
        } else {
            match origins[k] {
                Some(Origin::Unique) => None,
                Some(Origin::Stance) if kind.is_stance_specific() => stance_row,
                _ if kind.is_stance_specific() => None,
                _ => class_row,
            }
        };
    }
    out
}

/// The 9-D row of a stance: the row whose resolved `stance_id` is the stance (T08b-13, CONTRACTS.md "T18"); else the
/// row whose `stance` is the stance item's English name (the class breaks a tie).
fn stance_co_row(b: &Bundle, s: StanceId) -> Option<u16> {
    let rows = &b.rules.melee.stance_co;
    if let Some(pos) = rows.iter().position(|r| r.stance_id == Some(s)) {
        return u16::try_from(pos).ok();
    }
    let stance = b.stances.get(s.idx())?;
    let item = b.items.get(stance.item.idx())?;
    let name = b.names.get("en", &item.name)?.trim();
    let named = |i: &usize| rows[*i].stance.trim().eq_ignore_ascii_case(name);
    let pos = (0..rows.len())
        .filter(named)
        .find(|i| rows[*i].class == stance.class)
        .or_else(|| (0..rows.len()).find(named))?;
    u16::try_from(pos).ok()
}

/// The combo of type `kind` in table `t`, with its index.
fn find_combo(b: &Bundle, t: ComboTableId, kind: ComboType) -> Option<(u8, &Combo)> {
    let table = b.combo_tables.get(t.idx())?;
    table
        .combos
        .iter()
        .enumerate()
        .find(|(_, c)| c.kind == kind)
        .and_then(|(i, c)| u8::try_from(i).ok().map(|i| (i, c)))
}

/// The combo a reference names.
fn combo_at<'b>(b: &'b Bundle, r: &ComboRef) -> Option<&'b Combo> {
    b.combo_tables
        .get(r.table.idx())?
        .combos
        .get(usize::from(r.index))
}

/// A data value of E-7.3 or E-7.5.
fn data_duration(secs: f64) -> ComboDuration {
    ComboDuration {
        secs,
        fallback: false,
    }
}

/// A fallback value of E-7.3 or E-7.5.
fn fallback_duration(secs: f64) -> ComboDuration {
    ComboDuration {
        secs,
        fallback: true,
    }
}

/// E-7.3 data branches: the combo's own Duration, else the Duration of another combo of the same table with an
/// identical strike list.
fn data_duration_of(table: &ComboTable, combo: &Combo) -> Option<f64> {
    combo.duration.or_else(|| {
        table
            .combos
            .iter()
            .filter(|c| c.duration.is_some() && !c.strikes.is_empty())
            .find(|c| c.strikes == combo.strikes)
            .and_then(|c| c.duration)
    })
}

/// The medians of E-7.3 for one weapon class, formed on first use.
struct DurationStats<'b> {
    b: &'b Bundle,
    class: MeleeClass,
    tau: Option<Option<f64>>,
    f_sl: Option<Option<f64>>,
}

impl<'b> DurationStats<'b> {
    fn new(b: &'b Bundle, class: MeleeClass) -> Self {
        DurationStats {
            b,
            class,
            tau: None,
            f_sl: None,
        }
    }

    /// E-7.3 fallback `N_K·τ_class·f_K` (f_K = f_sl for a combo of a stanceless table, 1 otherwise); `None` when a
    /// median cannot be formed from the bundle.
    fn fallback(&mut self, combo: &Combo, stanceless: bool) -> Option<ComboDuration> {
        let (b, class) = (self.b, self.class);
        let tau = (*self.tau.get_or_insert_with(|| tau_class(b, class)))?;
        let f = if stanceless {
            (*self.f_sl.get_or_insert_with(|| stanceless_factor(b)))?
        } else {
            1.0
        };
        let n = combo.strikes.len() as f64;
        (n > 0.0).then(|| fallback_duration(n * tau * f))
    }
}

/// Median of a list (the mean of the two middle values for an even count); `None` for an empty list. Addition
/// (T08b).
pub fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    Some(if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) * 0.5
    })
}

/// Duration / N of every stance-specific combo with a Duration of every stance table (not stanceless, not unique;
/// the bundle holds no Conclave-only table) whose stance has class `class`, or of every class for `None`.
fn stance_ratios(b: &Bundle, class: Option<MeleeClass>) -> Vec<f64> {
    let mut out = Vec::new();
    for t in &b.combo_tables {
        let ComboSource::Stance(sid) = t.source else {
            continue;
        };
        let Some(st) = b.stances.get(sid.idx()) else {
            continue;
        };
        if class.is_some_and(|c| c != st.class) {
            continue;
        }
        for c in &t.combos {
            if !c.kind.is_stance_specific() || c.strikes.is_empty() {
                continue;
            }
            if let Some(d) = c.duration {
                out.push(d / c.strikes.len() as f64);
            }
        }
    }
    out
}

/// τ_class of 07 E-7.3: the median of Duration / N_combo over the stance-specific combos with a Duration of the
/// stances of `class`; for a class with none, the median over every class; `None` when the bundle has none at all.
/// Addition (T08b).
pub fn tau_class(b: &Bundle, class: MeleeClass) -> Option<f64> {
    median(stance_ratios(b, Some(class))).or_else(|| median(stance_ratios(b, None)))
}

/// f_sl of 07 E-7.3: the median over the stanceless tables whose Neutral has a Duration of
/// Duration / (N_Neutral·τ_class); `None` when no stanceless Neutral has a Duration. Addition (T08b).
pub fn stanceless_factor(b: &Bundle) -> Option<f64> {
    let mut v = Vec::new();
    for t in &b.combo_tables {
        let ComboSource::Stanceless(class) = t.source else {
            continue;
        };
        let Some(n) = t.combos.iter().find(|c| c.kind == ComboType::Neutral) else {
            continue;
        };
        let (Some(d), Some(tau)) = (n.duration, tau_class(b, class)) else {
            continue;
        };
        if !n.strikes.is_empty() && tau > 0.0 {
            v.push(d / (n.strikes.len() as f64 * tau));
        }
    }
    median(v)
}

/// τ_heavy of 07 E-7.5: the median of Duration / (number of heavy attacks) over the distinct heavy combos with a
/// Duration: the Heavy of every stanceless table, and the own (not `FromWeapon`) Heavy of every other table; a
/// `FromWeapon` copy is the class table's object (07 §4.1), counted once there. Addition (T08b).
pub fn tau_heavy(b: &Bundle) -> Option<f64> {
    let v = b
        .combo_tables
        .iter()
        .flat_map(|t| {
            let stanceless = matches!(t.source, ComboSource::Stanceless(_));
            t.combos
                .iter()
                .filter(move |c| stanceless || !c.from_weapon)
        })
        .filter(|c| c.kind == ComboType::Heavy && c.n_inputs > 0)
        .filter_map(|c| c.duration.map(|d| d / f64::from(c.n_inputs)))
        .collect();
    median(v)
}

/// What an attack is for the plans of 07 §8.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttackKind {
    /// The Normal Attack (light, slide, aerial, wall and cycle strikes).
    Normal,
    /// The synthesized heavy attack (07 §9.1).
    Heavy,
    /// The synthesized slide attack (07 §9.3).
    Slide,
    /// `Slam Attack` (07 §9.2).
    Slam,
    /// `Heavy Slam Attack` (07 §9.2).
    HeavySlam,
    /// A glaive or thrown-weapon throw (07 §9.4).
    Throw,
    /// A thrown weapon's explosion (07 §9.4).
    Explosion,
    /// Exalted light and slide waves (07 E-7.43).
    LightWaves,
    /// Exalted heavy waves (07 E-7.43).
    HeavyWaves,
    /// Any other data attack (07 §8.1 `data_attack_loop`).
    Data,
}

/// The kind of an attack, from its synthesis or its roles.
pub(crate) fn attack_kind(atk: &Attack) -> AttackKind {
    match atk.synthesized {
        Some(Synthesized::HeavyFrom { .. }) => return AttackKind::Heavy,
        Some(Synthesized::SlideFrom { .. }) => return AttackKind::Slide,
        Some(Synthesized::LightWavesFrom { .. }) => return AttackKind::LightWaves,
        Some(Synthesized::HeavyWavesFrom { .. }) => return AttackKind::HeavyWaves,
        _ => {}
    }
    let r = atk.roles;
    if r.contains(AttackRoles::HEAVY_SLAM) {
        AttackKind::HeavySlam
    } else if r.contains(AttackRoles::SLAM) {
        AttackKind::Slam
    } else if r.contains(AttackRoles::THROWN) {
        AttackKind::Throw
    } else if r.contains(AttackRoles::EXPLOSION) {
        AttackKind::Explosion
    } else if r.contains(AttackRoles::NORMAL) && atk.parent.is_none() {
        AttackKind::Normal
    } else {
        AttackKind::Data
    }
}

/// Whether the scenario-wide T-30 plan `sel` names attack `atk` (07 §8.1; domain-model.md §9.3).
fn plan_names_attack(sel: &MeleePlanSel, atk: &Attack) -> bool {
    use AttackKind as K;
    let kind = attack_kind(atk);
    match sel {
        MeleePlanSel::Auto => false,
        MeleePlanSel::LightLoop
        | MeleePlanSel::BuildSpend { .. }
        | MeleePlanSel::Tennokai
        | MeleePlanSel::CycleLoop => matches!(kind, K::Normal | K::LightWaves),
        MeleePlanSel::HeavyLoop { .. } => matches!(kind, K::Heavy | K::HeavyWaves),
        MeleePlanSel::SlideLoop => kind == K::Slide,
        MeleePlanSel::SlamLoop { .. } => kind == K::Slam,
        MeleePlanSel::HeavySlamLoop { .. } => kind == K::HeavySlam,
        MeleePlanSel::GlaiveCycle { .. } => matches!(kind, K::Throw | K::Explosion),
        MeleePlanSel::DataAttackLoop { .. } => kind == K::Data,
    }
}

/// T-30 selection for one melee attack (domain-model.md §9.3): the attack's `toggles.melee_plans` entry, else
/// `toggles.melee_plan` when that plan's kind names the attack (07 §8.1: `light_loop`, `build_spend`, `tennokai` the
/// Normal Attack, `heavy_loop` the heavy attack, `slide_loop` the slide attack, …), else `Auto`. When the document
/// was resolved (wfd-data), an entry whose attack key names no attack of the weapon was dropped with
/// `doc.attack_unknown`, and a second entry for one attack rejected the document (`doc.attack_duplicate`), so at most
/// one entry per attack reaches the engine. T08b.
pub fn plan_selection(toggles: &Toggles, key: &AttackKey, atk: &Attack) -> MeleePlanSel {
    if let Some(p) = toggles.melee_plans.iter().find(|p| p.attack == *key) {
        return p.plan.clone();
    }
    if plan_names_attack(&toggles.melee_plan, atk) {
        toggles.melee_plan.clone()
    } else {
        MeleePlanSel::Auto
    }
}

/// M_cap of a weapon (07 E-7.10; combo specials, D-063).
pub(crate) fn m_cap_of(specials: &ComboSpecials) -> f64 {
    specials.m_cap.map_or(COMBO_CAP, f64::from)
}

/// 07 §8.1 and E-7.31: the [`MeleePlan`] of attack `atk` from its selection `sel` ([`plan_selection`]): `Auto` maps
/// by attack kind (Normal Attack → `light_loop(combo)`, heavy → `heavy_loop`, slide → `slide_loop`, slam →
/// `slam_loop`, heavy slam → `heavy_slam_loop`, throws → `glaive_cycle`, no light combo → `cycle_loop`, a directly
/// selected data attack → `data_attack_loop`); T-09 (`toggles.heavy`) moves attacks without a data role to
/// `heavy_loop` and sets `m_start`; T-10 (`toggles.light_combo`) sets `light_combo_fixed`, which the schedule reads
/// (E-7.31). T08b.
///
/// "No light combo" needs the resolved tables, which this function does not see: `Auto` gives `cycle_loop` to the
/// weapons that have no stance table at all (the ability-combo weapons and exalted melee without a fixed stance,
/// 07 §8.1), and the schedule runs every light-type plan whose combo E-7.0b does not give as `cycle_loop` (Vinquibus
/// without a stance, whose Bayonet table has no Neutral). T-09 moves the Normal Attack, the heavy, the slide attack
/// and the heavy waves of a weapon that has a heavy attack (an attack whose `is_heavy` is explicitly `false` keeps
/// its plan: the inspiration's `isHeavy` auto mode, 07 E-7.31); data attacks keep theirs.
pub fn melee_plan(
    sel: &MeleePlanSel,
    atk: &Attack,
    toggles: &Toggles,
    combo: ComboType,
    md: &MeleeData,
) -> MeleePlan {
    use AttackKind as K;
    let m_cap = m_cap_of(&md.specials);
    let kind = attack_kind(atk);
    let mut plan = MeleePlan::new(PlanKind::LightLoop, combo, m_cap);
    match sel {
        MeleePlanSel::Auto => {
            let t09 = toggles.heavy.is_some()
                && md.heavy.is_some()
                && atk.is_heavy != Some(false)
                && matches!(kind, K::Normal | K::Heavy | K::Slide | K::HeavyWaves);
            plan.kind = if t09 {
                PlanKind::HeavyLoop
            } else {
                match kind {
                    K::Normal if no_stance_table(md) => PlanKind::CycleLoop,
                    K::Normal | K::LightWaves => PlanKind::LightLoop,
                    K::Heavy | K::HeavyWaves => PlanKind::HeavyLoop,
                    K::Slide => PlanKind::SlideLoop,
                    K::Slam => PlanKind::SlamLoop,
                    K::HeavySlam => PlanKind::HeavySlamLoop,
                    K::Throw | K::Explosion => PlanKind::GlaiveCycle,
                    K::Data => PlanKind::DataAttackLoop,
                }
            };
        }
        MeleePlanSel::LightLoop => plan.kind = PlanKind::LightLoop,
        MeleePlanSel::SlideLoop => plan.kind = PlanKind::SlideLoop,
        MeleePlanSel::HeavyLoop {
            policy,
            heavy_cancel,
        } => {
            plan.kind = PlanKind::HeavyLoop;
            plan.policy = *policy;
            plan.heavy_cancel = *heavy_cancel;
        }
        MeleePlanSel::BuildSpend { k } => {
            plan.kind = PlanKind::BuildSpend;
            plan.k = k.unwrap_or(m_cap);
        }
        MeleePlanSel::Tennokai => plan.kind = PlanKind::Tennokai,
        MeleePlanSel::SlamLoop { t_slam } => {
            plan.kind = PlanKind::SlamLoop;
            plan.t_slam = *t_slam;
        }
        MeleePlanSel::HeavySlamLoop { t_slam } => {
            plan.kind = PlanKind::HeavySlamLoop;
            plan.t_slam = *t_slam;
        }
        MeleePlanSel::GlaiveCycle { throw } => {
            plan.kind = PlanKind::GlaiveCycle;
            plan.throw = *throw;
        }
        MeleePlanSel::CycleLoop => plan.kind = PlanKind::CycleLoop,
        MeleePlanSel::DataAttackLoop { t_cyc } => {
            plan.kind = PlanKind::DataAttackLoop;
            plan.t_cyc = *t_cyc;
        }
    }
    if plan.kind == PlanKind::SlideLoop {
        plan.combo = ComboType::Slide;
    }
    // E-7.31: the T-09 start multiplier clamped to [1, M_cap] (D-063); T-10 for the light-type M_b.
    plan.m_start = toggles
        .heavy
        .as_ref()
        .map(|h| f64::from(h.start_combo).clamp(1.0, m_cap));
    plan.light_combo_fixed = toggles.light_combo.map(f64::from);
    plan
}

/// The weapons that have no stance table (07 §8.1: the ability-combo weapons, and exalted melee without a fixed
/// stance such as Diwata).
fn no_stance_table(md: &MeleeData) -> bool {
    md.ability_combo || (md.class == MeleeClass::ExaltedWeapon && md.fixed_stance.is_none())
}

/// The mini fixture as a bundle, for the melee unit tests (`data/fixtures/mini`, read through serde as overview.md
/// §3.1 says; enemies and frames are left out).
#[cfg(test)]
pub(crate) mod test_fixture {
    use wfd_model::{Bundle, Item, NameTable, Weapon};

    macro_rules! parse {
        ($what:expr, $s:expr) => {
            serde_json::from_str($s).unwrap_or_else(|e| panic!("mini fixture {}: {e}", $what))
        };
    }

    macro_rules! fixture {
        ($p:literal) => {
            include_str!(concat!("../../../../data/fixtures/mini/", $p))
        };
    }

    /// The mini bundle (weapons, items, sets, stances, modular parts, combo tables, rules, English names).
    pub(crate) fn mini_bundle() -> Bundle {
        let mut weapons: Vec<Weapon> = Vec::new();
        for (n, s) in [
            ("weapons/archgun.json", fixture!("weapons/archgun.json")),
            ("weapons/archmelee.json", fixture!("weapons/archmelee.json")),
            ("weapons/companion.json", fixture!("weapons/companion.json")),
            ("weapons/exalted.json", fixture!("weapons/exalted.json")),
            ("weapons/melee.json", fixture!("weapons/melee.json")),
            ("weapons/modular.json", fixture!("weapons/modular.json")),
            ("weapons/primary.json", fixture!("weapons/primary.json")),
            ("weapons/secondary.json", fixture!("weapons/secondary.json")),
        ] {
            let v: Vec<Weapon> = parse!(n, s);
            weapons.extend(v);
        }
        weapons.sort_by_key(|w| w.id);
        let mut items: Vec<Item> = Vec::new();
        for (n, s) in [
            ("items/aura.json", fixture!("items/aura.json")),
            ("items/buff.json", fixture!("items/buff.json")),
            ("items/custom.json", fixture!("items/custom.json")),
            (
                "items/frame_arcane.json",
                fixture!("items/frame_arcane.json"),
            ),
            ("items/frame_mod.json", fixture!("items/frame_mod.json")),
            ("items/incarnon.json", fixture!("items/incarnon.json")),
            ("items/shard.json", fixture!("items/shard.json")),
            ("items/stance.json", fixture!("items/stance.json")),
            (
                "items/weapon_arcane.json",
                fixture!("items/weapon_arcane.json"),
            ),
            ("items/weapon_mod.json", fixture!("items/weapon_mod.json")),
        ] {
            let v: Vec<Item> = parse!(n, s);
            items.extend(v);
        }
        items.sort_by_key(|i| i.id);
        let en = parse!("names/en.json", fixture!("names/en.json"));
        let mut names = NameTable::default();
        names.0.insert("en".into(), en);
        Bundle {
            manifest: parse!("manifest.json", fixture!("manifest.json")),
            weapons,
            items,
            sets: parse!("sets.json", fixture!("sets.json")),
            stances: parse!("stances.json", fixture!("stances.json")),
            modular: parse!("modular.json", fixture!("modular.json")),
            combo_tables: parse!("combo_tables.json", fixture!("combo_tables.json")),
            frames: Vec::new(),
            enemies: Vec::new(),
            rules: parse!("rules.json", fixture!("rules.json")),
            names,
            stable_keys: parse!("stable_keys.json", fixture!("stable_keys.json")),
            retired_keys: Vec::new(),
        }
    }

    /// The weapon whose uniqueName ends with `/<last>`.
    pub(crate) fn weapon_by_slug<'b>(b: &'b Bundle, last: &str) -> &'b Weapon {
        b.weapons
            .iter()
            .find(|w| w.unique_name.0.rsplit('/').next() == Some(last))
            .unwrap_or_else(|| panic!("mini fixture has no weapon {last}"))
    }
}

#[cfg(test)]
// Exact comparisons are intended: the expected values are the spec's exact numbers or the same f64 operations.
#[allow(clippy::float_cmp)]
mod tests {
    use super::test_fixture::{mini_bundle, weapon_by_slug};
    use super::*;
    use wfd_model::{AttackPlan, Heavy};

    fn nikana(b: &Bundle) -> &Weapon {
        weapon_by_slug(b, "PrimeNikana")
    }

    #[test]
    fn melee_e7_0b_stance_combo_wins_for_the_stance_specific_combos() {
        let b = mini_bundle();
        let w = nikana(&b);
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        // Neutral, Forward, Block, Forward Block and the stance's own Slide come from the stance table 0.
        for kind in [
            ComboType::Neutral,
            ComboType::Forward,
            ComboType::Block,
            ComboType::ForwardBlock,
            ComboType::Slide,
        ] {
            let c = t.combo(kind).expect("combo resolved");
            assert!(std::ptr::eq(c, &b.combo_tables[0].combos[kind.index()]));
        }
        // TV-07-01 data: Guiding Light, 8 strikes, Duration 2.6 s.
        assert_eq!(
            t.combo(ComboType::Neutral).map(|c| c.strikes.len()),
            Some(8)
        );
        assert_eq!(
            t.duration(ComboType::Neutral),
            Some(ComboDuration {
                secs: 2.6,
                fallback: false
            })
        );
    }

    #[test]
    fn melee_e7_0b_from_weapon_combos_fall_back_to_the_stanceless_table() {
        let b = mini_bundle();
        let w = nikana(&b);
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        // The stance's Heavy, Aerial, Finisher and Slam are FromWeapon copies: rule 4 takes the stanceless table 1.
        for kind in [
            ComboType::Heavy,
            ComboType::Aerial,
            ComboType::Finisher,
            ComboType::Slam,
        ] {
            let c = t.combo(kind).expect("combo resolved");
            let stanceless = b.combo_tables[1]
                .combos
                .iter()
                .find(|x| x.kind == kind)
                .expect("stanceless combo");
            assert!(std::ptr::eq(c, stanceless), "{kind:?}");
        }
        // The stance's own Wall (no FromWeapon flag) wins.
        let wall = t.combo(ComboType::Wall).expect("wall");
        assert!(std::ptr::eq(wall, &b.combo_tables[0].combos[6]));
        assert!(t.combo(ComboType::HeavySlam).is_none());
        // Without a stance every combo comes from the stanceless table.
        let t = resolve_combo_tables(&b, w, None);
        let n = t.combo(ComboType::Neutral).expect("neutral");
        assert!(std::ptr::eq(n, &b.combo_tables[1].combos[0]));
    }

    #[test]
    fn melee_e7_0b_unique_override_wins_over_stance_and_stanceless() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "AHBoltace");
        let t = resolve_combo_tables(&b, w, None);
        // TV-07-21: Telos Boltace Slide from its unique table (name match), Duration 1.48.
        let slide = t.combo(ComboType::Slide).expect("slide");
        assert!(std::ptr::eq(slide, &b.combo_tables[3].combos[0]));
        assert_eq!(t.duration(ComboType::Slide).map(|d| d.secs), Some(1.48));
        // TV-07-21: the unique Heavy is a FromWeapon copy, so the Tonfa stanceless Heavy is used.
        let heavy = t.combo(ComboType::Heavy).expect("heavy");
        let tonfa = b.combo_tables[2]
            .combos
            .iter()
            .find(|c| c.kind == ComboType::Heavy)
            .expect("tonfa heavy");
        assert!(std::ptr::eq(heavy, tonfa));
        // The stance-specific combos come from the stanceless Tonfa table.
        let n = t.combo(ComboType::Neutral).expect("neutral");
        assert!(std::ptr::eq(n, &b.combo_tables[2].combos[0]));
        // A weapon-unique combo reads r_in 1.0 (E-7.21).
        assert!(t.co_ratios[ComboType::Slide.index()].is_none());
    }

    #[test]
    fn melee_tv_07_15_fallback_durations() {
        let b = mini_bundle();
        // The fixture has one stance table (Nikana) with four stance-specific durations.
        let ratios = [2.6 / 8.0, 3.05 / 7.0, 1.7 / 6.0, 2.45 / 9.0];
        let expect = median(ratios.to_vec()).expect("median");
        assert_eq!(tau_class(&b, MeleeClass::Nikana), Some(expect));
        // A class without stances takes the median over every class.
        assert_eq!(tau_class(&b, MeleeClass::Tonfa), Some(expect));
        // No stanceless Neutral and no heavy combo has a Duration in the fixture: f_sl and τ_heavy cannot be formed.
        assert_eq!(stanceless_factor(&b), None);
        assert_eq!(tau_heavy(&b), None);
    }

    /// TV-07-15 through the resolution: a bundle whose stance durations give τ_Nikana = 0.4625 and whose one
    /// stanceless ratio gives f_sl = 2.55 / 2.2 resolves the stanceless Nikana Neutral (2 strikes) to the vector's
    /// D_K = 1.0721591 s; six heavy quotients give τ_heavy = 1.95 s.
    #[test]
    fn melee_tv_07_15_fallback_durations_through_the_resolution() {
        let mut b = mini_bundle();
        // Stance-specific combos of the Nikana stance at 0.4625 s per strike (τ_class of the vector).
        for c in b.combo_tables[0].combos.iter_mut() {
            if c.kind.is_stance_specific() && !c.strikes.is_empty() {
                c.duration = Some(0.4625 * c.strikes.len() as f64);
            }
        }
        assert!((tau_class(&b, MeleeClass::Nikana).expect("tau") - 0.4625).abs() < 1e-15);
        // One stanceless ratio, on the Tonfa table (3 strikes; Tonfa has no stance: τ_class over every class).
        let f_sl = 2.55 / 2.2;
        b.combo_tables[2].combos[0].duration = Some(f_sl * 3.0 * 0.4625);
        assert!((stanceless_factor(&b).expect("f_sl") - 1.1590909).abs() < 1e-7);
        let w = nikana(&b).clone();
        let t = resolve_combo_tables(&b, &w, None);
        let d = t.duration(ComboType::Neutral).expect("fallback D_K");
        assert!(d.fallback);
        assert!((d.secs - 1.0721591).abs() < 1e-7, "{}", d.secs);
        // τ_heavy: the six quotients 2.2, 1.65, 3.3, 1.0, 2.1, 1.8 on six heavy combos (one per input count).
        let quotients = [2.2, 1.65, 3.3, 1.0, 2.1, 1.8];
        for (ti, q) in [1usize, 2, 3, 4, 5, 6].into_iter().zip(quotients) {
            let c = b.combo_tables[ti]
                .combos
                .iter_mut()
                .find(|c| c.kind == ComboType::Heavy)
                .expect("heavy combo");
            c.from_weapon = ti != 3 && c.from_weapon;
            c.duration = Some(q * f64::from(c.n_inputs.max(1)));
            c.n_inputs = c.n_inputs.max(1);
        }
        assert!((tau_heavy(&b).expect("tau_heavy") - 1.95).abs() < 1e-12);
    }

    /// E-7.3 data branch: a combo without a Duration takes the Duration of another combo of the same table with an
    /// identical strike list (not a fallback).
    #[test]
    fn melee_e7_3_identical_strike_list_shares_the_duration() {
        let mut b = mini_bundle();
        let neutral = b.combo_tables[0].combos[0].strikes.clone();
        let fwd = &mut b.combo_tables[0].combos[1];
        assert_eq!(fwd.kind, ComboType::Forward);
        fwd.duration = None;
        fwd.strikes = neutral;
        let w = nikana(&b).clone();
        let t = resolve_combo_tables(&b, &w, Some(StanceId(0)));
        assert_eq!(
            t.duration(ComboType::Forward),
            Some(ComboDuration {
                secs: 2.6,
                fallback: false
            })
        );
        // A different strike list falls back instead (τ_class, flagged).
        let mut b = mini_bundle();
        b.combo_tables[0].combos[1].duration = None;
        let t = resolve_combo_tables(&b, &w, Some(StanceId(0)));
        assert!(t.duration(ComboType::Forward).is_some_and(|d| d.fallback));
    }

    /// TV-07-21, Keratinos row: a UniqueToWeapon table with its own Heavy beside an equipped stance: Neutral and Slide
    /// from the stance (the Slide is defined by the stance), Heavy from the unique table (rule 1), whose r_in is 1.
    #[test]
    fn melee_tv_07_21_unique_heavy_beside_the_stance() {
        let mut b = mini_bundle();
        let mut u = b.combo_tables[3].clone();
        u.id = ComboTableId(u16::try_from(b.combo_tables.len()).expect("id"));
        u.combos.retain(|c| c.kind != ComboType::Slide);
        let hi = u
            .combos
            .iter()
            .position(|c| c.kind == ComboType::Heavy)
            .expect("heavy");
        u.combos[hi].from_weapon = false;
        b.combo_tables.push(u.clone());
        let mut w = nikana(&b).clone();
        w.melee.as_mut().expect("melee").unique = Some(u.id);
        b.weapons[w.id.idx()] = w.clone();
        let t = resolve_combo_tables(&b, &w, Some(StanceId(0)));
        let last = b.combo_tables.len() - 1;
        assert!(std::ptr::eq(
            t.combo(ComboType::Neutral).expect("neutral"),
            &b.combo_tables[0].combos[0]
        ));
        assert!(std::ptr::eq(
            t.combo(ComboType::Slide).expect("slide"),
            &b.combo_tables[0].combos[4]
        ));
        assert!(std::ptr::eq(
            t.combo(ComboType::Heavy).expect("heavy"),
            &b.combo_tables[last].combos[hi]
        ));
        assert!(t.co_ratios[ComboType::Heavy.index()].is_none());
        // The unique table's FromWeapon copies do not override: Aerial from the stanceless table.
        let aerial = t.combo(ComboType::Aerial).expect("aerial");
        assert!(std::ptr::eq(aerial, &b.combo_tables[1].combos[5]));
    }

    /// TV-07-21, Desert Wind, Iron Staff and Shadow Claws rows: an exalted weapon on a fixed stance whose table defines
    /// its own Heavy (rule 1) and has no Wall: the Heavy is the stance's, Wall does not exist (no stanceless table),
    /// and the stance's FromWeapon combos are accepted.
    #[test]
    fn melee_tv_07_21_exalted_stance_heavy_and_missing_wall() {
        let mut b = mini_bundle();
        let mut tb = b.combo_tables[0].clone();
        tb.id = ComboTableId(u16::try_from(b.combo_tables.len()).expect("id"));
        let sid = StanceId(u16::try_from(b.stances.len()).expect("stance id"));
        tb.source = ComboSource::Stance(sid);
        tb.combos.retain(|c| c.kind != ComboType::Wall);
        let hi = tb
            .combos
            .iter()
            .position(|c| c.kind == ComboType::Heavy)
            .expect("heavy");
        tb.combos[hi].from_weapon = false;
        let ai = tb
            .combos
            .iter()
            .position(|c| c.kind == ComboType::Aerial)
            .expect("aerial");
        b.combo_tables.push(tb.clone());
        let mut st = b.stances[0].clone();
        st.id = sid;
        st.table = tb.id;
        b.stances.push(st);
        let mut w = nikana(&b).clone();
        {
            let md = w.melee.as_mut().expect("melee");
            md.class = MeleeClass::ExaltedWeapon;
            md.fixed_stance = Some(sid);
            md.stanceless = tb.id;
        }
        b.weapons[w.id.idx()] = w.clone();
        // The equipped stance argument is ignored: exalted melee always uses its fixed stance.
        let t = resolve_combo_tables(&b, &w, Some(StanceId(0)));
        let last = b.combo_tables.len() - 1;
        assert!(std::ptr::eq(
            t.combo(ComboType::Heavy).expect("heavy"),
            &b.combo_tables[last].combos[hi]
        ));
        assert!(t.combo(ComboType::Wall).is_none(), "Wall does not exist");
        assert!(std::ptr::eq(
            t.combo(ComboType::Aerial).expect("aerial"),
            &b.combo_tables[last].combos[ai]
        ));
        assert!(std::ptr::eq(
            t.combo(ComboType::Neutral).expect("neutral"),
            &b.combo_tables[last].combos[0]
        ));
    }

    /// TV-07-21, Diwata row: an exalted weapon without a stance table resolves no combo, and its Normal Attack plan is
    /// `cycle_loop` (07 §8.1).
    #[test]
    fn melee_tv_07_21_exalted_without_a_table() {
        let mut b = mini_bundle();
        let mut w = nikana(&b).clone();
        {
            let md = w.melee.as_mut().expect("melee");
            md.class = MeleeClass::ExaltedWeapon;
            md.fixed_stance = None;
            // `stanceless` names a stance table, which rule 4 does not accept.
            md.stanceless = ComboTableId(0);
        }
        b.weapons[w.id.idx()] = w.clone();
        let t = resolve_combo_tables(&b, &w, None);
        assert!(ComboType::ALL.iter().all(|k| t.combo(*k).is_none()));
        let cm = compile_melee(&b, &w, None, &Toggles::default(), ComboType::Neutral)
            .expect("melee weapon");
        assert_eq!(
            cm.plan(AttackIdx(0)).map(|p| p.kind),
            Some(PlanKind::CycleLoop)
        );
    }

    /// `tables_for` borrows the attacks of the assembled weapon (an assembled zaw's synthesized attacks), not the
    /// bundle record's.
    #[test]
    fn melee_tables_for_reads_the_assembled_attacks() {
        let b = mini_bundle();
        let mut w = nikana(&b).clone();
        let mut extra = w.attacks[1].clone();
        extra.key.idx = 9;
        w.attacks.push(extra);
        let owned = resolve_combo_refs(&b, &w, Some(StanceId(0)));
        let md = w.melee.as_ref().expect("melee");
        assert_eq!(owned.tables(&b, md).attacks.len(), w.attacks.len() - 1);
        let t = owned.tables_for(&b, &w).expect("melee data");
        assert_eq!(t.attacks.len(), w.attacks.len());
        assert!(std::ptr::eq(t.attacks, w.attacks.as_slice()));
        let mut no_melee = w.clone();
        no_melee.melee = None;
        assert!(owned.tables_for(&b, &no_melee).is_none());
    }

    #[test]
    fn melee_e7_3_fallback_is_flagged_and_uses_the_stanceless_factor() {
        let mut b = mini_bundle();
        // A stanceless Neutral with a Duration makes f_sl formable: the stanceless Tonfa Neutral of 3 strikes.
        b.combo_tables[2].combos[0].duration = Some(1.2);
        // A heavy combo with a Duration makes τ_heavy formable (two heavies: 1.5 s each).
        b.combo_tables[5].combos[9].duration = Some(3.0);
        let w = nikana(&b).clone();
        let t = resolve_combo_tables(&b, &w, None);
        let tau_n = tau_class(&b, MeleeClass::Nikana).expect("tau");
        let f_sl = 1.2 / (3.0 * tau_class(&b, MeleeClass::Tonfa).expect("tau"));
        assert_eq!(stanceless_factor(&b), Some(f_sl));
        let d = t.duration(ComboType::Neutral).expect("fallback");
        assert!(d.fallback);
        assert!((d.secs - 2.0 * tau_n * f_sl).abs() < 1e-12);
        // The data Slide duration of the stanceless table is kept.
        assert_eq!(
            t.duration(ComboType::Slide).map(|d| d.fallback),
            Some(false)
        );
        // E-7.5: no data swing on the weapon, no Duration on its Heavy: τ_heavy (fallback).
        let sw = t.heavy_swing.expect("swing");
        assert!(sw.fallback);
        assert_eq!(sw.secs, 1.5);
    }

    #[test]
    fn melee_e7_21_rows_of_the_stance_and_of_the_class() {
        let b = mini_bundle();
        let w = nikana(&b);
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        // Blind Justice row: Neutral 0.58, Forward 0.69, Block 0.71, Forward Block 0.71.
        assert_eq!(t.co_ratio(ComboType::Neutral, 0), 0.58);
        assert_eq!(t.co_ratio(ComboType::Forward, 3), 0.69);
        assert_eq!(t.co_ratio(ComboType::ForwardBlock, 1), 0.71);
        // Shared combos read the class's first row (Decisive Judgement): Heavy 1.0.
        assert!(t.co_ratios[ComboType::Heavy.index()].is_some());
        assert_eq!(t.co_ratio(ComboType::Heavy, 0), 1.0);
        // Stanceless stance-specific combos: 1.0.
        let t = resolve_combo_tables(&b, w, None);
        assert!(t.co_ratios[ComboType::Neutral.index()].is_none());
        assert_eq!(t.co_ratio(ComboType::Neutral, 0), 1.0);
        // A stanceless Dagger heavy reads the Heavy column of its class's first row (Homing Fang 0.40, TV-07-29).
        let mut b2 = mini_bundle();
        let mut w2 = nikana(&b2).clone();
        let md = w2.melee.as_mut().expect("melee");
        md.class = MeleeClass::Dagger;
        md.stanceless = ComboTableId(4);
        b2.weapons[w2.id.idx()] = w2.clone();
        let t = resolve_combo_tables(&b2, &w2, None);
        assert_eq!(t.co_ratio(ComboType::Heavy, 0), 0.4);
    }

    #[test]
    fn melee_plan_selection_entries_then_scenario_plan_then_auto() {
        let b = mini_bundle();
        let w = nikana(&b);
        let normal = &w.attacks[0];
        let heavy = &w.attacks[3];
        let mut toggles = Toggles {
            melee_plan: MeleePlanSel::BuildSpend { k: None },
            ..Toggles::default()
        };
        assert_eq!(
            plan_selection(&toggles, &normal.key, normal),
            MeleePlanSel::BuildSpend { k: None }
        );
        // build_spend names the Normal Attack only.
        assert_eq!(
            plan_selection(&toggles, &heavy.key, heavy),
            MeleePlanSel::Auto
        );
        toggles.melee_plans.push(AttackPlan {
            attack: heavy.key.clone(),
            plan: MeleePlanSel::HeavyLoop {
                policy: HeavyPolicy::BackToBack,
                heavy_cancel: None,
            },
        });
        assert_eq!(
            plan_selection(&toggles, &heavy.key, heavy),
            MeleePlanSel::HeavyLoop {
                policy: HeavyPolicy::BackToBack,
                heavy_cancel: None
            }
        );
    }

    #[test]
    fn melee_plan_auto_by_attack_kind_and_t09_t10() {
        let b = mini_bundle();
        let w = nikana(&b);
        let md = w.melee.as_ref().expect("melee");
        let auto = |a: &Attack, t: &Toggles, c| melee_plan(&MeleePlanSel::Auto, a, t, c, md);
        let t = Toggles::default();
        let kinds: Vec<PlanKind> = w
            .attacks
            .iter()
            .map(|a| auto(a, &t, ComboType::Forward).kind)
            .collect();
        assert_eq!(
            kinds,
            [
                PlanKind::LightLoop,
                PlanKind::SlamLoop,
                PlanKind::HeavySlamLoop,
                PlanKind::HeavyLoop
            ]
        );
        let p = auto(&w.attacks[0], &t, ComboType::Forward);
        assert_eq!((p.combo, p.k, p.m_start), (ComboType::Forward, 12.0, None));
        // T-09: attacks without a data role use heavy_loop; M_start clamped to M_cap (D-063); T-10.
        let t = Toggles {
            heavy: Some(Heavy { start_combo: 13 }),
            light_combo: Some(6),
            ..Toggles::default()
        };
        let kinds: Vec<PlanKind> = w
            .attacks
            .iter()
            .map(|a| auto(a, &t, ComboType::Neutral).kind)
            .collect();
        assert_eq!(
            kinds,
            [
                PlanKind::HeavyLoop,
                PlanKind::SlamLoop,
                PlanKind::HeavySlamLoop,
                PlanKind::HeavyLoop
            ]
        );
        let p = auto(&w.attacks[0], &t, ComboType::Neutral);
        assert_eq!((p.m_start, p.light_combo_fixed), (Some(12.0), Some(6.0)));
        // Explicit selections copy their parameters.
        let none = Toggles::default();
        let p = melee_plan(
            &MeleePlanSel::BuildSpend { k: Some(8.0) },
            &w.attacks[0],
            &none,
            ComboType::Neutral,
            md,
        );
        assert_eq!((p.kind, p.k), (PlanKind::BuildSpend, 8.0));
        let p = melee_plan(
            &MeleePlanSel::SlideLoop,
            &w.attacks[0],
            &none,
            ComboType::Neutral,
            md,
        );
        assert_eq!((p.kind, p.combo), (PlanKind::SlideLoop, ComboType::Slide));
        // The glaive's throws and explosion use glaive_cycle; the Telos Boltace data slide attack data_attack_loop.
        let g = weapon_by_slug(&b, "LightGlaiveWeapon");
        let gm = g.melee.as_ref().expect("melee");
        let kinds: Vec<PlanKind> = g
            .attacks
            .iter()
            .map(|a| melee_plan(&MeleePlanSel::Auto, a, &none, ComboType::Neutral, gm).kind)
            .collect();
        assert_eq!(kinds[1..4], [PlanKind::GlaiveCycle; 3]);
        let tb = weapon_by_slug(&b, "AHBoltace");
        let tm = tb.melee.as_ref().expect("melee");
        let p = melee_plan(
            &MeleePlanSel::Auto,
            &tb.attacks[1],
            &none,
            ComboType::Neutral,
            tm,
        );
        assert_eq!(p.kind, PlanKind::DataAttackLoop);
    }

    #[test]
    fn melee_plan_auto_cycle_loop_without_a_stance_table() {
        // Diwata (exalted melee without a stance table) and the ability-combo weapons: cycle_loop (07 §8.1).
        let b = mini_bundle();
        let w = nikana(&b);
        let mut md = w.melee.clone().expect("melee");
        md.class = MeleeClass::ExaltedWeapon;
        md.fixed_stance = None;
        let none = Toggles::default();
        let p = melee_plan(
            &MeleePlanSel::Auto,
            &w.attacks[0],
            &none,
            ComboType::Neutral,
            &md,
        );
        assert_eq!(p.kind, PlanKind::CycleLoop);
        let mut md = w.melee.clone().expect("melee");
        md.ability_combo = true;
        let p = melee_plan(
            &MeleePlanSel::Auto,
            &w.attacks[0],
            &none,
            ComboType::Neutral,
            &md,
        );
        assert_eq!(p.kind, PlanKind::CycleLoop);
    }

    #[test]
    fn melee_compile_melee_plans_every_attack() {
        let b = mini_bundle();
        let w = nikana(&b);
        let toggles = Toggles {
            melee_plan: MeleePlanSel::LightLoop,
            ..Toggles::default()
        };
        let cm = compile_melee(&b, w, Some(StanceId(0)), &toggles, ComboType::Neutral)
            .expect("melee weapon");
        assert_eq!(cm.plans.len(), w.attacks.len());
        assert_eq!(
            cm.plan(AttackIdx(0)).map(|p| p.kind),
            Some(PlanKind::LightLoop)
        );
        assert_eq!(
            cm.plan(AttackIdx(3)).map(|p| p.kind),
            Some(PlanKind::HeavyLoop)
        );
        let md = w.melee.as_ref().expect("melee");
        let t = cm.tables.tables(&b, md);
        assert_eq!(t.attacks.len(), w.attacks.len());
        assert!(t.data.is_some());
    }
}
