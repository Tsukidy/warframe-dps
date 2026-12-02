//! L3 on a build point: `Engine::resolve_point` (engine.md §4, §7.4; contract review ENG-8). It runs ST-1..ST-7 of one
//! build attack with the stage functions of this module's siblings and fills every field of [`ResolvedAttack`]:
//! the base vector (01 E-1 with the base conversions of E-1.13 and the T-33 Strength), the composition per target
//! layer (01 E-1.9, Table 4.10-A), the base scalar (04 E-4.3), the weapon-side multipliers (01 E-1.12, 04 §3), the
//! body part (02 E-2.10), crit (02 E-2.4, E-2.5, E-2.5a), status (02 E-2.11, E-2.13, 03 E-3.2, E-3.4), multishot (02
//! E-2.1), the firing stats with their scenario fields (06 §5, T-12, T-27, T-38 … T-42) and the melee stats (07 §5-§7,
//! T-08, T-11, T-34, T-27). Owner: T13.
//!
//! Dynamic terms (`BuildPoint.coeffs`) stay the evaluators' (engine.md §4: target-state terms are applied by the
//! kernel and the simulator), except the terms on the composition rows (`phys.*`, `elem_nc.*`, `phoenix_talons`) and
//! on the set-override rows (`cc_set`, `sc_set`), which feed nonlinear stages (01 E-1.14, engine.md §7.4). Those are
//! folded in per gate resolution ([`fold_gates`]): a gate split by [`GateAssign::Fixed`] with its condition on (its
//! full stack count) or off; every other gate at its mean where L3 knows it (a switch at u_e = on/period). A stack or
//! target gate has no mean at L3 (its mean is the evaluators', 08 E-8.15, E-8.9), so it stays out unless split, and
//! `gates` lists the conditions an exact EV evaluation splits. Combining element entries gated by a condition
//! (`ElemOutcome.gated`, 01 E-1.14) are recombined the same way per gate assignment, an unsplit switch as the mixture
//! of its two states (`resolve_gated_elements`; T13b).

use smallvec::SmallVec;
use wfd_model::{
    Attack, AttackIdx, AttackRoles, Bundle, CoBehaviour, ConditionMode, DamageType, ElemSel,
    HeadshotRule, HitLocation, Layer, LayerSet, Mechanic, MprojMode, MultSlot, MultStage, N_DT,
    N_ST, ShotType, StatKey, StatusSet, StatusType, Synthesized, TriggerId, XhPart, XhStatus,
    XhTrigger,
};

use crate::StageCtx;
use crate::compile::conditions::{CompiledCondition, CondKind};
use crate::compile::scenario::CompiledScenario;
use crate::elements::{ElemOutcome, GatedElem};
use crate::enemy::{
    ArmorStrips, EnemyNotes, PartFlags, ScaledPart, body_part, faction_default_parts, select_part,
};
use crate::ev::BuildPoint;
use crate::resolve::base::base_vector_converted;
use crate::resolve::composition::{
    ComposeInputs, ConvResolved, ConvTo, MAX_CONVERSIONS, TargetWeakness, compose,
    elemental_mod_sum,
};
use crate::resolve::crit::{CritMult, crit_chance, crit_multiplier_terms, doughty};
use crate::resolve::firing::{
    TimingBuff, TimingSums, TimingTrigger, falloff, falloff_eff, falloff_progenitor, firing_stats,
    flight_time, out_of_range,
};
use crate::resolve::scalar::ABuckets;
use crate::resolve::weapon_mult::weapon_mult_for;
use crate::resolve::{
    CoResolved, CritResolved, ExtraHitResolved, GateAssign, GateSet, HitPart, MAX_SPLIT_GATES,
    MechResolved, N_XH, PartResolved, ResolvedAttack, StatusResolved, TargetTerms, XhProc,
    multishot, status_chance,
};
use crate::spec_constants::{
    COMPAT_D104_CYTE_FACTOR, COMPAT_D211_HEAD_CRIT, COMPAT_D211_HEAD_MULT,
    STEALTH_SDB_MAX_RANK_R40, STEALTH_SDB_PER_RANK, STEALTH_SDB_PER_RANK_R40, STEALTH_SDB_RANK_CAP,
    WP_HEAD_FACTOR,
};
use crate::state::StateVar;
use crate::stats::{Coeff, StatVec, StatVecF};
use crate::status::CAP_UNBOUNDED;

/// `Engine::resolve_point` (see the module doc): attack `attack` of the build point `x` in the compiled scenario
/// `cs`, for the gate resolution `gates`. An attack that is not one of `x.attacks` resolves with an empty stat vector
/// and no element contribution (the bare attack data), so the function is total. No heap allocation beyond the
/// fixed-size inline buffers. T13.
pub fn resolve_point(
    b: &Bundle,
    cs: &CompiledScenario,
    x: &BuildPoint,
    attack: AttackIdx,
    gates: GateAssign,
) -> ResolvedAttack {
    let ctx = StageCtx::new(&b.rules, cs.profile);
    let w = &cs.weapon;
    // `assemble` rejects a weapon without attacks (`EngineError::MissingData`), so `first()` exists for every compiled
    // scenario. An index the weapon lacks is a caller error: it resolves the first attack's record as a neutral attack
    // (no base, no pellets: zero damage and no procs) under the requested index (debug builds assert).
    debug_assert!(
        attack.idx() < w.weapon.attacks.len(),
        "resolve_point: attack {} of {}",
        attack.idx(),
        w.weapon.attacks.len()
    );
    let (atk, neutral) = match w.weapon.attacks.get(attack.idx()) {
        Some(a) => (a, false),
        None => (
            w.weapon
                .attacks
                .first()
                .expect("assemble rejects a weapon without attacks"),
            true,
        ),
    };
    let k = x.attacks.iter().position(|a| *a == attack);
    let empty_el = ElemOutcome::default();
    let (raw_sv, el, coeffs, mech) = match k {
        Some(k) => (
            x.sv.get(k).copied().unwrap_or(StatVec::ZERO),
            x.elements.get(k).unwrap_or(&empty_el),
            x.coeffs.get(k).map_or(&[][..], |c| &c[..]),
            x.mech.get(k).map_or(&[][..], |m| &m.insts[..]),
        ),
        None => (StatVec::ZERO, &empty_el, &[][..], &[][..]),
    };
    let mut sv = raw_sv.to_f64();
    // engine.md §7.4: the conditions of the nonlinear rows and of the gated elements, the split gates, and their fold
    // for this assignment.
    let gate_set = split_gates(&cs.conditions, coeffs, &el.gated);
    fold_gates(&cs.conditions, coeffs, &gate_set, gates, &mut sv);
    let mut ra = if el.gated.is_empty() {
        let e_mod = elemental_mod_sum(el, |_| None);
        resolve_with(
            b, &ctx, cs, atk, attack, &sv, el, e_mod, coeffs, mech, gate_set,
        )
    } else {
        resolve_gated_elements(
            b, &ctx, cs, atk, attack, &sv, el, coeffs, mech, gate_set, gates,
        )
    };
    if neutral {
        neutralize(&mut ra);
    }
    ra
}

/// A resolved attack that deals nothing: no base, no pellets, no proc weights, no forced or extra-hit procs.
fn neutralize(ra: &mut ResolvedAttack) {
    ra.base = [0.0; N_DT];
    ra.base_total = 0.0;
    ra.base_ref = 0.0;
    ra.ratio = [0.0; N_DT];
    ra.ratio_q = [0.0; N_DT];
    ra.ratio_q_og = None;
    ra.ms = 0.0;
    ra.status.w = [0.0; N_ST];
    ra.status.w_og = None;
    ra.status.forced = [0.0; N_ST];
    ra.xh = [ExtraHitResolved::default(); N_XH];
    ra.mask = StatusSet::empty();
}

/// The rows whose dynamic terms feed a nonlinear stage of L3 (01 E-1.14: the composition; 02 E-2.4, E-2.11: the
/// set-overrides).
fn nonlinear_row(slot: u16) -> bool {
    let Some(key) = StatKey::from_index(usize::from(slot)) else {
        return false;
    };
    matches!(
        key,
        StatKey::Phys(_)
            | StatKey::ElemNc(_)
            | StatKey::PhoenixTalons
            | StatKey::CcSet
            | StatKey::ScSet
    )
}

/// The condition ids a dynamic term depends on.
fn cond_ids(c: &Coeff) -> impl Iterator<Item = u16> + '_ {
    c.vars.iter().filter_map(|v| match v {
        StateVar::CondStacks(id) | StateVar::Switch(id) => Some(*id),
        _ => None,
    })
}

/// engine.md §7.4: the gates split exactly, at most [`MAX_SPLIT_GATES`]; more are linearized (`GateSet.linearized`;
/// the evaluator warns `ev.approx.gate_split_limit`). Priority (T13b, review fixes):
///
/// 1. the conditions of the nonlinear rows (CC thresholds, proc weights, `cc_set`/`sc_set`), ascending, as before
///    T13b: an element gate never displaces a row gate (an unsplit row switch is linearized at u_e, an unsplit row
///    stack or target gate is left out);
/// 2. the conditions only gated element entries name (01 E-1.14): their stack and target gates ascending (unsplit,
///    L3 leaves the entry off, R-T13-2), then their switch gates ascending (unsplit, L3 still mixes them exactly at
///    the attack level, losing only their correlation with other outputs, 08 A-6).
pub(crate) fn split_gates(
    conds: &[CompiledCondition],
    coeffs: &[Coeff],
    gated: &[GatedElem],
) -> GateSet {
    let mut ids: SmallVec<[u16; 8]> = SmallVec::new();
    for c in coeffs.iter().filter(|c| nonlinear_row(c.slot)) {
        for id in cond_ids(c) {
            if usize::from(id) < conds.len() && !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids.sort_unstable();
    let mut elem: SmallVec<[(bool, u16); 4]> = SmallVec::new();
    for g in gated {
        for &id in &g.conds {
            if usize::from(id) < conds.len()
                && !ids.contains(&id)
                && !elem.iter().any(|(_, x)| *x == id)
            {
                let switch = matches!(conds[usize::from(id)].kind, CondKind::Switch { .. });
                elem.push((switch, id));
            }
        }
    }
    elem.sort_unstable();
    ids.extend(elem.iter().map(|(_, id)| *id));
    let mut g = GateSet::default();
    for (slot, id) in g.ids.iter_mut().zip(ids.iter()) {
        *slot = *id;
    }
    g.len = u8::try_from(ids.len().min(MAX_SPLIT_GATES)).unwrap_or(0);
    g.linearized = ids.len() > MAX_SPLIT_GATES;
    g
}

/// The value of a condition variable when its gate is on: the full stack count of a stacking condition (the
/// `all_max` state), 1 for a single stack or a switch.
fn gate_on_value(conds: &[CompiledCondition], id: u16) -> f64 {
    match conds.get(usize::from(id)).map(|c| &c.kind) {
        Some(CondKind::Stacks(s)) => s.stacks.as_ref().map_or(1.0, |m| f64::from(m.max.max(1))),
        _ => 1.0,
    }
}

/// The mean of a condition variable that L3 knows: u_e = on/period of a switch (08 E-8.9 step 4c, 04 §4.3). The mean
/// stack count of a class (b) condition (08 E-8.15) and the probability of a target predicate (08 E-8.9 step 4a)
/// come from the evaluators' schedule and target state, which L3 does not have: `None`.
fn gate_mean(conds: &[CompiledCondition], id: u16) -> Option<f64> {
    match conds.get(usize::from(id)).map(|c| &c.kind) {
        Some(CondKind::Switch { on, period }) if *period > 0.0 => {
            Some((on / period).clamp(0.0, 1.0))
        }
        _ => None,
    }
}

/// Folds the nonlinear-row terms (01 E-1.14, engine.md §7.4) into `sv` for the gate resolution `assign`:
///
/// - a split gate (`GateSet::ids[k]`, k < `len`) under [`GateAssign::Fixed`]: on (bit k set) at [`gate_on_value`],
///   off: the term stays out;
/// - every other gate (all of them under [`GateAssign::Mean`], the gates beyond the split limit under `Fixed`): at its
///   mean, linearized, where L3 knows the mean ([`gate_mean`]: a switch at u_e). A stack or target gate, whose mean
///   is the evaluators' (08 E-8.15, E-8.9), stays out: the evaluators split it (≤ 4 gates) or apply its mean
///   themselves (CONTRACTS.md T13, review fixes: request on the `GateAssign::Mean` text).
///
/// On a `max` row (`cc_set`, `sc_set`) a term is a gated override (`stats::Coeff` doc): the row becomes `max(sv,
/// coef)` when every gate of the term is fixed on; a mean cannot be folded into an override, so such a term stays
/// out unless all of its gates are split and on.
pub(crate) fn fold_gates(
    conds: &[CompiledCondition],
    coeffs: &[Coeff],
    g: &GateSet,
    assign: GateAssign,
    sv: &mut StatVecF,
) {
    let split =
        |id: u16| -> Option<usize> { g.ids[..usize::from(g.len)].iter().position(|x| *x == id) };
    for c in coeffs.iter().filter(|c| nonlinear_row(c.slot)) {
        let slot = usize::from(c.slot);
        let max_row = matches!(
            StatKey::from_index(slot),
            Some(StatKey::CcSet | StatKey::ScSet)
        );
        let mut v = c.coef;
        let mut all_fixed_on = true;
        let mut ok = !c.vars.is_empty();
        for var in &c.vars {
            let id = match var {
                StateVar::CondStacks(id) | StateVar::Switch(id) => *id,
                _ => {
                    ok = false;
                    break;
                }
            };
            match (assign, split(id)) {
                (GateAssign::Fixed(bits), Some(k)) => {
                    if bits & (1 << k) != 0 {
                        v *= gate_on_value(conds, id);
                    } else {
                        ok = false;
                        break;
                    }
                }
                _ => {
                    all_fixed_on = false;
                    match gate_mean(conds, id) {
                        Some(u) => v *= u,
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
            }
        }
        if !ok {
            continue;
        }
        if max_row {
            if all_fixed_on {
                sv.0[slot] = sv.0[slot].max(c.coef);
            }
        } else {
            sv.0[slot] += v;
        }
    }
}

/// The most switch gates of gated element entries that one resolution mixes at their u_e: 2^6 = 64 joint states of
/// those switches. 01 E-1.14's limit of 64 counts the joint states of every member of S (class (b) stack counts
/// included); L3 enumerates only the unsplit switches (it leaves stack and target gates off, R-T13-2), so this is the
/// same bound on the part L3 enumerates, not E-1.14's count. A further unsplit switch gate is left off and the
/// resolution sets `GateSet.elem_approx` (01 `comp_approx`; E-1.14's fallback, E[v | active] for the combining
/// primaries, is still a two-state enumeration per switch and so not smaller). No current item reaches it.
pub const MAX_MEAN_ELEMENT_SWITCHES: usize = 6;

/// How a gated element entry's gate stands in one resolution (01 E-1.14, engine.md §7.4; T13b).
enum ElemGate {
    /// Split and on, or every condition on: active at this factor (the stack count of a stacking condition, else 1).
    On(f64),
    /// Off: a split gate off, or an unsplit stack or target gate (its mean is the evaluators', R-T13-2).
    Off,
    /// Depends on the unsplit switch gates of this mask (bits of the `switches` list) being on, at this factor.
    Mixed(u8, f64),
}

/// 01 E-1.14 at L3 for an attack with gated element entries (T13b): the element outcome is recombined
/// ([`ElemOutcome::recombine`]) for the gate assignment:
///
/// - a split gate (`GateSet::ids[k]`, k < `len`) under [`GateAssign::Fixed`]: on (bit k) at its stack count or 1, off
///   otherwise (the entry holds no position, EC-01-53);
/// - an unsplit switch gate (every switch under [`GateAssign::Mean`], those beyond the split limit under `Fixed`): the
///   attack is resolved in both states of each such switch (their joint states, independent, 08 A-6) and the
///   composition-dependent outputs are their mixture with the probabilities u_e = on/period: `ratio`, `ratio_q`,
///   `ratio_q_og`, `status.w`, `status.w_og` (E-1.14: E[q_t] = Σ_σ P(σ)·q_t(σ), and Σ_σ P(σ)·w(σ) for the proc
///   weights), `status.dot_k` and `crit.doughty`; `mask` is the union; `gates.elem_mixed` is set, and `compose`
///   holds the inputs of the most probable state (ties: the first in enumeration order, all switches off first),
///   which do not compose to the mixture (the `GateSet.elem_mixed` doc; R-T13b-2). Never the point value u_e·v (01
///   E-1.14); the mixture is the R-T13-2 fold of a switch at u_e for a combining element. Quantities that read several of
///   these outputs jointly lose their correlation (A-6): the exact EV path splits the gates (`ev::gates`, T15a);
/// - an unsplit stack or target gate: off (no mean at L3, R-T13-2; the evaluators split it);
/// - an unsplit switch beyond [`MAX_MEAN_ELEMENT_SWITCHES`]: off, and `gates.elem_approx` is set.
#[allow(clippy::too_many_arguments)]
fn resolve_gated_elements(
    b: &Bundle,
    ctx: &StageCtx,
    cs: &CompiledScenario,
    atk: &Attack,
    attack: AttackIdx,
    sv: &StatVecF,
    el: &ElemOutcome,
    coeffs: &[Coeff],
    mech: &[crate::stats::MechanicInst],
    gates: GateSet,
    assign: GateAssign,
) -> ResolvedAttack {
    let conds = &cs.conditions;
    let split = |id: u16| -> Option<usize> {
        gates.ids[..usize::from(gates.len)]
            .iter()
            .position(|x| *x == id)
    };
    let mut switches: SmallVec<[u16; MAX_MEAN_ELEMENT_SWITCHES]> = SmallVec::new();
    let mut state: SmallVec<[ElemGate; 4]> = SmallVec::new();
    let mut approx = false;
    for g in &el.gated {
        let mut f = 1.0;
        let mut mask = 0u8;
        let mut on = true;
        for &id in &g.conds {
            match (assign, split(id)) {
                (GateAssign::Fixed(bits), Some(k)) => {
                    if bits & (1 << k) != 0 {
                        f *= gate_on_value(conds, id);
                    } else {
                        on = false;
                    }
                }
                _ => match conds.get(usize::from(id)).map(|c| &c.kind) {
                    Some(CondKind::Switch { .. }) => {
                        let i = match switches.iter().position(|x| *x == id) {
                            Some(i) => Some(i),
                            None if switches.len() < MAX_MEAN_ELEMENT_SWITCHES => {
                                switches.push(id);
                                Some(switches.len() - 1)
                            }
                            None => None,
                        };
                        match i {
                            Some(i) => mask |= 1 << i,
                            None => {
                                on = false;
                                approx = true;
                            }
                        }
                    }
                    _ => on = false,
                },
            }
        }
        state.push(match (on, mask) {
            (false, _) => ElemGate::Off,
            (true, 0) => ElemGate::On(f),
            (true, m) => ElemGate::Mixed(m, f),
        });
    }
    // The outcome of joint switch state σ and its E_all (04 E-4.13a, the same gate state; T13c).
    let outcome = |sigma: u8| -> (ElemOutcome, f64) {
        let gate = |i: usize| match state[i] {
            ElemGate::On(f) => Some(f),
            ElemGate::Off => None,
            ElemGate::Mixed(m, f) => (sigma & m == m).then_some(f),
        };
        let mut i = 0;
        let o = el.recombine(|_| {
            let r = gate(i);
            i += 1;
            r
        });
        let mut j = 0;
        let e_mod = elemental_mod_sum(el, |_| {
            let r = gate(j);
            j += 1;
            r
        });
        (o, e_mod)
    };
    let mut gates = gates;
    gates.elem_approx = approx;
    if switches.is_empty() {
        let (o, e_mod) = outcome(0);
        return resolve_with(b, ctx, cs, atk, attack, sv, &o, e_mod, coeffs, mech, gates);
    }
    gates.elem_mixed = true;
    // The joint states of the unsplit switches (independent, 08 A-6) with P(σ) = Π u or (1 − u).
    let u: SmallVec<[f64; MAX_MEAN_ELEMENT_SWITCHES]> = switches
        .iter()
        .map(|id| gate_mean(conds, *id).unwrap_or(0.0))
        .collect();
    let n_states = 1u16 << switches.len();
    let mut acc: Option<ResolvedAttack> = None;
    let mut og = Mix::default();
    let mut best = -1.0;
    let mut e_mean = 0.0;
    for sigma in 0..n_states {
        let sigma = sigma as u8;
        let p: f64 = u
            .iter()
            .enumerate()
            .map(|(i, ui)| if sigma & (1 << i) != 0 { *ui } else { 1.0 - ui })
            .product();
        let (o, e_mod) = outcome(sigma);
        e_mean += p * e_mod;
        let ra = resolve_with(b, ctx, cs, atk, attack, sv, &o, e_mod, coeffs, mech, gates);
        let a = acc.get_or_insert_with(|| {
            let mut z = ra;
            z.ratio = [0.0; N_DT];
            z.ratio_q = [0.0; N_DT];
            z.status.w = [0.0; N_ST];
            z.status.dot_k = [0.0; N_ST];
            z.crit.doughty = 0.0;
            z.mask = StatusSet::empty();
            z
        });
        if p > best {
            best = p;
            a.compose = ra.compose;
        }
        for t in 0..N_DT {
            a.ratio[t] += p * ra.ratio[t];
            a.ratio_q[t] += p * ra.ratio_q[t];
        }
        for s in 0..N_ST {
            a.status.w[s] += p * ra.status.w[s];
            a.status.dot_k[s] += p * ra.status.dot_k[s];
        }
        a.crit.doughty += p * ra.crit.doughty;
        a.mask |= ra.mask;
        og.add(&ra, p);
    }
    let mut a = acc.expect("at least one state");
    // E_all (04 E-4.13a) is linear in the gate states, and no stage recomposes from it: the mixture holds its mean
    // E[E_all] = Σ_σ P(σ)·E_all(σ), not the most probable state's like `compose` (review of T13c; a consumer of one
    // live state takes `elemental_mod_sum` of that state).
    a.e_all = e_mean;
    a.ratio_q_og = og.has_q.then_some(og.q);
    a.status.w_og = og.has_w.then_some(og.w);
    a
}

/// The overguard rows of the mixture of [`resolve_gated_elements`]: a state whose row is `None` contributes its main
/// row (the `ResolvedAttack.ratio_q_og` and `StatusResolved.w_og` docs); the mixture has a row once one state has one.
struct Mix {
    q: [f64; N_DT],
    w: [f64; N_ST],
    has_q: bool,
    has_w: bool,
}

impl Default for Mix {
    fn default() -> Self {
        Mix {
            q: [0.0; N_DT],
            w: [0.0; N_ST],
            has_q: false,
            has_w: false,
        }
    }
}

impl Mix {
    fn add(&mut self, x: &ResolvedAttack, p: f64) {
        self.has_q |= x.ratio_q_og.is_some();
        self.has_w |= x.status.w_og.is_some();
        let q = x.ratio_q_og.unwrap_or(x.ratio_q);
        let w = x.status.w_og.unwrap_or(x.status.w);
        for (a, x) in self.q.iter_mut().zip(q.iter()) {
            *a += p * x;
        }
        for (a, x) in self.w.iter_mut().zip(w.iter()) {
            *a += p * x;
        }
    }
}

/// The body of [`resolve_point`] after the stat vector is fixed; `elem_mod` is E_all of 04 E-4.13a for the element
/// state `el` ([`elemental_mod_sum`], `ResolvedAttack.e_all`).
#[allow(clippy::too_many_arguments)]
fn resolve_with(
    b: &Bundle,
    ctx: &StageCtx,
    cs: &CompiledScenario,
    atk: &Attack,
    attack: AttackIdx,
    sv: &StatVecF,
    el: &ElemOutcome,
    elem_mod: f64,
    coeffs: &[Coeff],
    mech: &[crate::stats::MechanicInst],
    gates: GateSet,
) -> ResolvedAttack {
    let w = &cs.weapon;
    let t = &cs.toggles;
    let en = &cs.enemy;
    let roles = atk.roles;

    // ---- ST-1 base vector (01 E-1.0 … E-1.4, E-1.13; T-33 derive Strength on model 1) ----
    let mut base_conv: SmallVec<[ConvResolved; 2]> = SmallVec::new();
    let mut after_conv: SmallVec<[ConvResolved; MAX_CONVERSIONS]> = SmallVec::new();
    for m in mech {
        if let Mechanic::ConvertDamage(p) = &m.mechanic {
            let from = crate::resolve::composition::conv_from_set(&p.from);
            match p.to {
                ElemSel::Type(to) => base_conv.push(ConvResolved {
                    from,
                    to: ConvTo::Type(to),
                    fraction: p.fraction,
                }),
                ElemSel::TargetWeakness if after_conv.len() < MAX_CONVERSIONS => {
                    after_conv.push(ConvResolved {
                        from,
                        to: ConvTo::TargetWeakness,
                        fraction: p.fraction,
                    });
                }
                _ => {}
            }
        }
    }
    let str_build = 1.0 + sv.get(StatKey::Strength);
    let derive = crate::assemble::m_str_derive_factor(w, t, sv.get(StatKey::Strength));
    let mut base = base_vector_converted(ctx, atk, w, sv, &base_conv);
    if matches!(t.strength_mode, wfd_model::StrengthMode::Derive) {
        // T-33 `derive`: m_str = Str·R_r with the build's Strength (assemble stored R_r).
        let x_total: f64 = base.x.iter().sum();
        for (bi, xi) in base.b.iter_mut().zip(base.x.iter()) {
            *bi = (*bi - xi) * derive + xi;
        }
        base.b_ref *= derive;
        base.total = base.b_ref + x_total;
    }

    // ---- ST-2, ST-3 composition per layer (01 E-1.9, E-1.10, Table 4.10-A) ----
    let layers = weakness_layers(b, cs);
    let mut compose_in = ComposeInputs::new(&base, sv, el, &after_conv, layers);
    if compose_in.pt != 0.0
        && w.weapon.exalted.is_some()
        && ctx
            .compat
            .contains(wfd_model::CompatFlags::D007_PHOENIX_TALONS)
    {
        // D-007 (compat): the inspiration's Madurai factor is off for `POWER_WEAPON` (exalted weapons; JS L9258,
        // L9498); the game applies E-1.7 to them (`W:Focus/Madurai` lines 28-36). The row is touched either way.
        ctx.trace.touch_row("D-007");
        compose_in.pt = 0.0;
    }
    let main = compose(ctx, &compose_in, [0.0; 3], false, en.immune);
    let og_differs = layers[0] != layers[1]
        && (compose_in.weakness != 0.0 || compose_in.n_conv > 0)
        && en.pools[Layer::OG.index()] > 0.0;
    let og = og_differs.then(|| compose(ctx, &compose_in, [0.0; 3], true, en.immune));

    // ---- ST-4 base scalar inputs (04 E-4.3; 01 E-1.11; exalted models 2 and 3) ----
    let str_now = match t.strength_mode {
        wfd_model::StrengthMode::Manual => t.strength,
        wfd_model::StrengthMode::Derive => str_build,
    };
    let mut a = sv.get(StatKey::BaseDmg);
    let mut cyte_factor = 1.0;
    let r = usize::from(t.exalted_rank.min(3));
    match &w.weapon.exalted {
        Some(wfd_model::ExaltedScaling::MultInA { m }) => {
            if ctx
                .compat
                .contains(wfd_model::CompatFlags::D104_NEUTRALIZER_STRENGTH_FACTOR)
            {
                // D-104: the inspiration's separate factor 1.25·Str on every type (JS L9356-9358).
                cyte_factor = COMPAT_D104_CYTE_FACTOR * str_now;
            } else {
                a += m[r] * str_now - 1.0;
            }
            ctx.trace.touch_row("D-104");
        }
        Some(wfd_model::ExaltedScaling::Peacemaker { p }) => a += p[r] * str_now,
        _ => {}
    }
    let a_w = match atk.co.mproj {
        MprojMode::Standard => 0.0,
        _ => sv.get(StatKey::BaseDmgUniversal),
    };

    // ---- ST-5 weapon-side multipliers (01 E-1.12, 04 §3) ----
    let two_bucket = atk.co.mproj == MprojMode::TwoBucket;
    let wm = weapon_mult_for(ctx, sv, &cs.mult_slots, two_bucket);
    // G_F "range falloff" members (00 §2.4 `mult_final_omitted`): the T-27 falloff Φ_eff of 06 E-6.20, E-6.21 (an AoE
    // or radial instance is evaluated at the epicentre of the single target, d_aoe = 0, 06 §8.2) and the Exalted Blade
    // wave falloff Φ_w of 07 E-7.43 on the wave attacks.
    let mut g_f = wm.g_f * range_falloff(w, atk, &base, sv, t.distance_m);
    if matches!(
        atk.synthesized,
        Some(Synthesized::LightWavesFrom { .. } | Synthesized::HeavyWavesFrom { .. })
    ) {
        g_f *= crate::resolve::melee::wave_falloff(t.distance_m);
    }
    let g_extra_pellets = extra_pellet_g(ctx, cs, sv, coeffs);

    // ---- CO family (04 §2; T-02, T-04, T-05) ----
    let mut behaviour = atk.co.behaviour;
    let mut rho = atk.co.ratio;
    let mut b_co = match (atk.co.co_ref, atk.co.fixed_abs) {
        (wfd_model::CoRef::Fixed, Some(abs)) => abs,
        _ => atk.co.ratio * base.b_ref,
    };
    if t.co_multiplicative && behaviour == CoBehaviour::Adding {
        // 00 §6.1 T-04: "every attack whose CO behaviour is `adding` uses `multiplying` with ρ_co = 1".
        behaviour = CoBehaviour::Multiplying;
        rho = 1.0;
        b_co = base.b_ref;
    }
    if cs.mode == ConditionMode::None {
        behaviour = CoBehaviour::None;
    }
    let co = CoResolved {
        behaviour,
        rho,
        b_co,
        kappa: atk.co.ms_proj_factor.unwrap_or(1.0),
        // C_x ⊆ C (04 E-4.3 row 36, OQ-442): the `co_flat_excluded` row adds to C and is its flat-excluded part
        // (CONTRACTS.md "T19", R-T13-5).
        c_flat: sv.get(StatKey::CoFlat) + sv.get(StatKey::CoFlatExcluded),
        c_status: sv.get(StatKey::CoPerStatus),
        c_cold: sv.get(StatKey::CoPerColdStack),
        multiplicative: t.co_multiplicative,
        flags: atk.co.flags,
        mproj: atk.co.mproj,
        c_x: sv.get(StatKey::CoFlatExcluded),
        count: t.co_status_count.mode,
        count_manual: match t.co_status_count.mode {
            wfd_model::CoCountMode::Manual => t.co_status_count.n.unwrap_or(0),
            _ => 0,
        },
    };

    // ---- ST-6 body part (02 E-2.10; T-03, T-32) ----
    let part = part_terms(ctx, b, cs, atk, sv);

    // ---- status chance (02 E-2.11) ----
    let sc_w = status_chance(
        atk.sc,
        sv.get(StatKey::ScBaseAdd),
        sv.get(StatKey::ScRel),
        sv.get(StatKey::ScAbs),
        sv.get(StatKey::ScMul),
    );
    let mut m_sc_t = 1.0;
    let mut n_sc_vuln = 0;
    let d212 = ctx
        .compat
        .contains(wfd_model::CompatFlags::D212_STATUS_CHANCE_MULTIPLIERS);
    for (n, g) in cs.mult_slots.groups.iter().enumerate() {
        if let (Some(def), Some(slot)) = (
            b.rules.mult_groups.get(g.idx()),
            u8::try_from(n).ok().and_then(MultSlot::new),
        ) && def.stage == MultStage::ScVuln
        {
            let f = sv.get(StatKey::Mult(slot));
            if (f - 1.0).abs() > 0.0 {
                n_sc_vuln += 1;
            }
            if d212 {
                // D-212: the inspiration adds the multipliers into one factor (JS L9891-9895).
                m_sc_t += f - 1.0;
            } else {
                m_sc_t *= f;
            }
        }
    }
    if n_sc_vuln >= 2 {
        // D-212 is exercised where the sum and the product differ: two or more factors other than 1.
        ctx.trace.touch_row("D-212");
    }
    let sc_set = sv.get(StatKey::ScSet);
    let sc = if sc_set > 0.0 { sc_set } else { sc_w * m_sc_t };

    // ---- crit (02 E-2.4, E-2.5, E-2.5a) ----
    let crit = crit_terms(ctx, atk, sv, &main.ratio, sc_w);

    // ---- multishot (02 E-2.1) ----
    let ms_locked = sv.get(StatKey::LockMultishot) != 0.0;
    let ms = if atk.parent.is_some() {
        // 02 E-2.1: a child attack has no multishot draw; its data Multishot is the cluster count K_c.
        atk.multishot
    } else if roles.contains(AttackRoles::SPEARGUN_THROW) {
        1.0
    } else {
        multishot(
            atk.multishot,
            sv.get(StatKey::MultishotBaseAdd),
            sv.get(StatKey::Multishot),
            ms_locked,
        )
    };

    // ---- status terms (02 E-2.13, 03 E-3.2, E-3.4) ----
    let mut status = status_terms(b, cs, atk, sv, el, &main, og.as_ref(), sc, sc_w);
    // The listed SC0's share of SC (ruling 3 (g) on R-T15a-12: the Kohm division applies to it only).
    status.sc_listed = if sc_set > 0.0 {
        0.0
    } else {
        atk.sc * (1.0 + sv.get(StatKey::ScRel)) * sv.get(StatKey::ScMul) * m_sc_t
    };

    // ---- extra hits and mechanic magnitudes (E-14, 04 §6) ----
    let is_melee = w.weapon.melee.is_some();
    let xh = extra_hits(mech, sv, is_melee);
    let mut mags = MechResolved::default();
    for (n, m) in mags.mag.iter_mut().enumerate() {
        if let Some(slot) = u8::try_from(n).ok().and_then(wfd_model::MechSlot::new) {
            *m = sv.get(StatKey::Mech(slot));
        }
    }

    // ---- target-side terms of the build (05 E-5.10, E-5.11, E-5.19) ----
    let target = target_terms(b, cs, sv);

    // ---- firing (06 §5, §10; T-12, T-27, T-38 … T-42) ----
    let firing = firing_l3(ctx, cs, atk, attack, sv, coeffs);

    // ---- melee (07 §5-§7; T-08, T-11, T-27, T-34) ----
    let melee = melee_l3(b, ctx, cs, sv);

    let mut mask = StatusSet::empty();
    for s in StatusType::ALL {
        let i = s.index();
        let w_og = status.w_og.map_or(0.0, |w| w[i]);
        if status.w[i] > 0.0 || w_og > 0.0 || status.forced[i] > 0.0 || status.n_ext[i] > 0 {
            mask |= StatusSet::of(*s);
        }
    }
    for x in xh.iter().filter(|x| x.p > 0.0) {
        match x.status {
            XhProc::Forced(s) => mask |= StatusSet::of(s),
            XhProc::Roll => {
                if let Some(s) = x.ty.and_then(|t| t.status()) {
                    mask |= StatusSet::of(s);
                }
            }
            XhProc::None => {}
        }
    }
    mask &= !en.immune;

    ResolvedAttack {
        attack,
        roles,
        base: base.b,
        base_total: base.total,
        base_ref: base.b_ref,
        ratio: main.ratio,
        ratio_q: main.ratio_q,
        ratio_q_og: og.map(|c| c.ratio_q),
        compose: compose_in,
        e_all: elem_mod,
        a,
        a_w,
        co,
        g_f,
        faction: wm.faction,
        g: wm.g * cyte_factor,
        g_extra_pellets,
        m_og: wm.m_og,
        dot_only: wm.dot_only,
        target,
        part,
        crit,
        status,
        ms,
        ms_locked,
        firing,
        melee,
        xh,
        mech: mags,
        gates,
        mask,
        hit_fraction: cs.hit_fraction.get(attack.idx()).copied().unwrap_or(1.0),
        twice: twice_ticks(b, cs, sv),
    }
}

/// The `dot = "twice"` multiplier groups of the build (03 §9.4): each group's row value in this resolution (ruling 2
/// on T15a and T16; T15b). At most two groups (Mecha Empowered, Vauban passive).
fn twice_ticks(b: &Bundle, cs: &CompiledScenario, sv: &StatVecF) -> crate::resolve::TwiceTicks {
    let mut t = crate::resolve::TwiceTicks::default();
    for (n, g) in cs.mult_slots.groups.iter().enumerate() {
        let Some(def) = b.rules.mult_groups.get(g.idx()) else {
            continue;
        };
        if def.dot != wfd_model::DotInheritance::Twice {
            continue;
        }
        let Some(slot) = u8::try_from(n).ok().and_then(MultSlot::new) else {
            continue;
        };
        if usize::from(t.n) < t.factor.len() {
            t.factor[usize::from(t.n)] = sv.get(StatKey::Mult(slot));
            t.n += 1;
        }
    }
    t
}

/// Φ_eff of 06 E-6.21 at the T-27 distance `d`: Φ(d) of E-6.20 on the listed base (× m_str), Φ_v(d) on the
/// progenitor part V, the Incarnon flat X exempt; d_s and d_e scaled by 1 + ΣPS (`projectile_speed`). An AoE attack
/// or a radial instance is hit at its epicentre (d_aoe = 0, 06 §8.2): Φ = 1. 1 without a falloff record.
fn range_falloff(
    w: &crate::assemble::AssembledWeapon,
    atk: &Attack,
    base: &crate::resolve::BaseVector,
    sv: &StatVecF,
    d: f64,
) -> f64 {
    if atk.falloff.is_none() || atk.shot == ShotType::Aoe || atk.roles.contains(AttackRoles::RADIAL)
    {
        return 1.0;
    }
    let ps = sv.get(StatKey::ProjectileSpeed);
    let phi = falloff(atk.falloff.as_ref(), d, false, ps, 0.0);
    let phi_v = falloff_progenitor(atk.falloff.as_ref(), d, false, ps, 0.0);
    let x: f64 = base.x.iter().sum();
    let v = w
        .progenitor
        .map_or(0.0, |p| p.v * atk.base.iter().sum::<f64>());
    falloff_eff(base.b_ref - v, v, x, phi, phi_v)
}

/// The A buckets of a resolved attack (01 E-1.11; `base_scalar`'s input).
pub fn a_buckets(ra: &ResolvedAttack) -> ABuckets {
    ABuckets {
        a: ra.a,
        a_w: ra.a_w,
    }
}

/// Table 4.10-A of 01 §4.10.4 for the target (keyed on its `damage_faction`, the `weakness` of its `Rules.factions`
/// row): index 0 the layers other than overguard, index 1 the overguard layer (Reactive Storm stays IMP, Sentient
/// Incision COR). The weakness is never a physical type ("never choosing a Physical Damage type"), so a conversion
/// target of IMP is skipped.
fn weakness_layers(b: &Bundle, cs: &CompiledScenario) -> [TargetWeakness; 2] {
    let faction = b
        .enemies
        .get(cs.enemy.enemy.idx())
        .map(|e| e.damage_faction.unwrap_or(e.faction))
        .unwrap_or(cs.enemy.faction);
    let weak = b
        .rules
        .factions
        .get(faction.idx())
        .and_then(|f| f.weakness)
        .filter(|t| *t != DamageType::IMP);
    [
        TargetWeakness {
            convert_to: weak,
            element: weak,
        },
        TargetWeakness {
            convert_to: None,
            element: Some(DamageType::COR),
        },
    ]
}

/// The product of the G-stage factors that only the pellets j ≥ 1 of a shot take (`Scope.hit.pellet = extra_only`,
/// `StateVar::ExtraPellet`; the Braton Incarnon "+Y on multishot pellets", 01 §4.8): for each G group with such a
/// term, `(1 + x + coef)/(1 + x)`.
fn extra_pellet_g(ctx: &StageCtx, cs: &CompiledScenario, sv: &StatVecF, coeffs: &[Coeff]) -> f64 {
    let mut out = 1.0;
    for c in coeffs {
        if c.vars.as_slice() != [StateVar::ExtraPellet] {
            continue;
        }
        let Some(StatKey::Mult(slot)) = StatKey::from_index(usize::from(c.slot)) else {
            continue;
        };
        let is_g = cs
            .mult_slots
            .groups
            .get(usize::from(slot.get()))
            .and_then(|g| ctx.rules.mult_groups.get(g.idx()))
            .is_some_and(|d| d.stage == MultStage::G);
        let f = sv.get(StatKey::Mult(slot));
        if is_g && f != 0.0 {
            out *= (f + c.coef) / f;
        }
    }
    out
}

/// One weak-spot source as ST-6 reads it (02 E-2.10): the factor s_σ of one node (the `spot` group's `mult.<n>` − 1),
/// its location L_σ (`torso` or `hit_part`) and its node count ν_σ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotTerm {
    /// s_σ.
    pub s: f64,
    /// L_σ = `torso`; `false` = `hit_part` (the T-03 part).
    pub torso: bool,
    /// ν_σ (≥ 1).
    pub nodes: f64,
}

/// The inputs of ST-6 (02 E-2.10) for one attack: the two scaled parts of `ScaledEnemy.parts` (`[T-03 part, body]`),
/// their flags, the T-03 selection, the attack's part rules and the build's part sums.
#[derive(Debug, Clone, Copy)]
pub struct PartInputs<'a> {
    /// `ScaledEnemy.parts`: index 0 the T-03 part, index 1 the body part.
    pub parts: &'a [ScaledPart],
    /// `ScaledEnemyExt.part_flags`, index for index.
    pub flags: &'a [PartFlags],
    /// T-03 selects the body part (`body`, or a fallback to it: `NO_HEAD_PART`, `NO_WEAK_POINT`, `PART_UNKNOWN`, or a
    /// `part(<name>)` naming the body part).
    pub t03_body: bool,
    /// `is_object` target (02 E-2.6: no crit tiers).
    pub is_object: bool,
    /// `torso_only` attack (or `HeadshotRule::NoBodyPart`): every direct instance hits the body part.
    pub torso_only: bool,
    /// 1×-headshot attack (`HeadshotRule::OneX`).
    pub one_x: bool,
    /// The part index of the attack's radial instances: 1 (the body part), or for a `radial_parent_part` attack the
    /// parent's direct part (0, the T-03 part, unless the parent is `torso_only`).
    pub radial_part: usize,
    /// M_hsu (Cernos Prime 1.5; 1 elsewhere).
    pub m_hsu: f64,
    /// ΣWP, ΣHS, ΣBP.
    pub wp: f64,
    /// ΣHS.
    pub hs: f64,
    /// ΣBP.
    pub bp: f64,
    /// The weak-spot sources with s_σ > 0.
    pub spots: &'a [SpotTerm],
}

/// ST-6, 02 E-2.10: Part = Part_A·Part_B·M_son of the direct hit (part `parts[0]`, the body part `parts[1]` for a
/// `torso_only` attack) and of the radial instances (`P_r·(1 − ΣBP)·M_son` on `parts[radial_part]`, wp = hs = 0).
/// spot_σ: on the direct hit 1 when L_σ = `hit_part` and the hit part is the T-03 part, or L_σ = `torso` and it is
/// the body part; on a radial instance 1 when L_σ = `torso`, or L_σ = `hit_part` and T-03 selects the body (UNVERIFIED,
/// OQ-224). A direct hit with any spot_σ = 1 is a weak-point hit; the part keeps its multiplier, h and headshot flag
/// (OQ-227). D-211 (compat): P 3, h 2 on headshot parts (touched on every headshot part, flag or not). T13.
pub fn part_factors(ctx: &StageCtx, x: &PartInputs) -> PartResolved {
    let hit_i = usize::from(x.torso_only);
    // The direct part is the T-03 part unless a torso-only attack hits the body; it is the body part when T-03 selects
    // the body or the attack is torso-only.
    let direct_is_t03 = !x.torso_only || x.t03_body;
    let direct_is_body = x.torso_only || x.t03_body;
    let mut m_son_direct = 1.0;
    let mut m_son_radial = 1.0;
    let mut spot_direct = false;
    for sp in x.spots.iter().filter(|s| s.s > 0.0) {
        let on_direct = if sp.torso {
            direct_is_body
        } else {
            direct_is_t03
        };
        let on_radial = sp.torso || x.t03_body;
        if on_direct {
            m_son_direct *= sp.s.powf(sp.nodes);
            spot_direct = true;
        }
        if on_radial {
            m_son_radial *= sp.s.powf(sp.nodes);
        }
    }
    let d211 = ctx
        .compat
        .contains(wfd_model::CompatFlags::D211_HEAD_MULTIPLIER_PER_ENEMY);
    let none = HitPart {
        factor: 1.0,
        h: 1.0,
        tier_add: 0,
        weak_point: false,
        headshot: false,
        crit_disabled: x.is_object,
    };
    // Radial: P_r·(1 − ΣBP)·M_son (wp_i = hs_i = 0; ΣBP on radial instances, OQ-228).
    let radial = x.parts.get(x.radial_part).map_or(none, |p| HitPart {
        factor: p.multiplier * (1.0 - x.bp) * m_son_radial,
        h: p.headcrit,
        tier_add: p.tier_add,
        weak_point: false,
        headshot: false,
        crit_disabled: p.crit_disabled || x.is_object,
    });
    let direct = x.parts.get(hit_i).map_or(none, |p| {
        let flags = x.flags.get(hit_i).copied().unwrap_or_default();
        let wpt = p.weak_point || spot_direct;
        let mut p_p = p.multiplier;
        let mut h = p.headcrit;
        if p.headshot {
            // D-211: exercised on every headshot part; the compat profile takes the inspiration's fixed head
            // multiplier 3 and head-crit 2.
            ctx.trace.touch_row("D-211");
            if d211 {
                p_p = COMPAT_D211_HEAD_MULT;
                h = COMPAT_D211_HEAD_CRIT;
            }
        }
        let k_wp = if p.headshot { WP_HEAD_FACTOR } else { 1.0 };
        let part_a = if x.one_x && wpt {
            1.0
        } else if wpt && flags.wp_bonus_ok {
            p_p + k_wp * x.wp
        } else {
            p_p
        };
        let part_b = if p.headshot {
            (1.0 + x.hs) * x.m_hsu
        } else if p.non_body {
            1.0
        } else {
            1.0 - x.bp
        };
        if x.one_x && wpt {
            h = 1.0;
        }
        HitPart {
            factor: part_a * part_b * m_son_direct,
            h,
            tier_add: p.tier_add,
            weak_point: wpt,
            headshot: p.headshot,
            crit_disabled: p.crit_disabled || x.is_object,
        }
    });
    let hp = x.parts.get(hit_i);
    PartResolved {
        p_part: hp.map_or(1.0, |p| p.multiplier),
        k_wp: if hp.is_some_and(|p| p.headshot) {
            WP_HEAD_FACTOR
        } else {
            1.0
        },
        wp: x.wp,
        hs: x.hs,
        bp: x.bp,
        m_son: m_son_direct,
        direct,
        radial,
    }
}

/// Whether T-03 selects the body part (02 E-2.10 "T-03 = body"): the `body` location, a fallback to the body
/// (`NO_HEAD_PART`, `NO_WEAK_POINT`, `PART_UNKNOWN`, 05 §4.3), or a `part(<name>)` that names the body part of the
/// record's part list (the 05 §4.3 F faction default for a record without parts).
fn t03_selects_body(b: &Bundle, cs: &CompiledScenario) -> bool {
    let notes = cs.enemy.ext.notes;
    if [
        EnemyNotes::NO_HEAD_PART,
        EnemyNotes::NO_WEAK_POINT,
        EnemyNotes::PART_UNKNOWN,
    ]
    .into_iter()
    .any(|n| notes.contains(n))
    {
        return true;
    }
    let loc = &cs.toggles.hit_location;
    match loc {
        HitLocation::Body => true,
        HitLocation::Head | HitLocation::WeakPoint => false,
        HitLocation::Part(_) => {
            let Some(e) = b.enemies.get(cs.enemy.enemy.idx()) else {
                return false;
            };
            let is_body = |list: &[wfd_model::BodyPart]| {
                let (hit, _) = select_part(list, loc);
                hit.is_some() && hit == body_part(list)
            };
            if e.parts.is_empty() {
                let slug = b
                    .rules
                    .factions
                    .get(e.faction.idx())
                    .map_or("", |f| &*f.slug);
                is_body(&faction_default_parts(&b.rules, slug))
            } else {
                is_body(&e.parts)
            }
        }
    }
}

/// ST-6 of an attack in a compiled scenario: [`part_factors`] with the scenario's parts, T-03 selection, the spot
/// sources of `CompiledScenario.spots` (T-32 defaults for a spot group without one) and the attack's part rules.
fn part_terms(
    ctx: &StageCtx,
    b: &Bundle,
    cs: &CompiledScenario,
    atk: &Attack,
    sv: &StatVecF,
) -> PartResolved {
    let en = &cs.enemy;
    let torso_of = |a: &Attack| {
        a.roles.contains(AttackRoles::TORSO_ONLY) || a.headshot == HeadshotRule::NoBodyPart
    };
    let radial_part = if atk.roles.contains(AttackRoles::RADIAL_PARENT_PART) {
        // 02 E-2.10, 06 §9.6: the parent instance's part (the parent's direct part).
        let parent_torso = atk
            .parent
            .and_then(|p| cs.weapon.weapon.attacks.get(p.idx()))
            .is_some_and(torso_of);
        usize::from(parent_torso)
    } else {
        1
    };
    let mut spots: SmallVec<[SpotTerm; 2]> = SmallVec::new();
    for (n, g) in cs.mult_slots.groups.iter().enumerate() {
        if let (Some(def), Some(slot)) = (
            ctx.rules.mult_groups.get(g.idx()),
            u8::try_from(n).ok().and_then(MultSlot::new),
        ) && def.stage == MultStage::Spot
        {
            let s = sv.get(StatKey::Mult(slot)) - 1.0;
            if s > 0.0 {
                let src = cs.spots.iter().find(|p| p.slot == slot);
                spots.push(SpotTerm {
                    s,
                    torso: src.is_some_and(|p| p.torso),
                    nodes: src.map_or(1.0, |p| p.nodes),
                });
            }
        }
    }
    part_factors(
        ctx,
        &PartInputs {
            parts: &en.parts,
            flags: &en.ext.part_flags,
            t03_body: t03_selects_body(b, cs),
            is_object: en.is_object,
            torso_only: torso_of(atk),
            one_x: atk.headshot == HeadshotRule::OneX,
            radial_part,
            m_hsu: atk.hs_unique.unwrap_or(1.0),
            wp: sv.get(StatKey::WpDmg),
            hs: sv.get(StatKey::HsMult),
            bp: sv.get(StatKey::PartBodyPen),
            spots: &spots,
        },
    )
}

/// ST-7 static crit terms (02 E-2.4, E-2.5, E-2.5a) at zero Puncture and Cold stacks.
fn crit_terms(
    ctx: &StageCtx,
    atk: &Attack,
    sv: &StatVecF,
    ratio: &[f64; N_DT],
    sc_w: f64,
) -> CritResolved {
    let cc_base_add = sv.get(StatKey::CcBaseAdd);
    let cc_rel = sv.get(StatKey::CcRel);
    let cc_abs = sv.get(StatKey::CcAbs);
    let cc_floor = sv.get(StatKey::CcFloor);
    let cc_final_mul = sv.get(StatKey::CcFinalMul);
    let cc_set = sv.get(StatKey::CcSet);
    // E-2.4: a set-override replaces every other term (the maximum of the active ones).
    let cc = if cc_set > 0.0 {
        cc_set
    } else {
        crit_chance(atk.cc, cc_base_add, cc_rel, cc_abs, cc_floor, cc_final_mul)
    };
    let cd_base_add = sv.get(StatKey::CdBaseAdd);
    let cdm0c = sv.get(StatKey::CdBaseCond);
    let cd_rel = sv.get(StatKey::CdRel);
    let cd_abs = sv.get(StatKey::CdAbs);
    let m_cdf = sv.get(StatKey::CdFieldMul);
    let d003 = ctx
        .compat
        .contains(wfd_model::CompatFlags::D003_BASE_CRIT_MULTIPLIER_QUANTIZATION);
    ctx.trace.touch_row("D-003");
    let q_of = |c: f64| -> CritMult {
        if d003 {
            // D-003: the inspiration does not quantize the base multiplier: Q = x (JS L8268-8329).
            let x = atk.cd + cd_base_add + c;
            CritMult {
                x: x as f32,
                code: 0,
                q: x,
                cdm: (x * (1.0 + cd_rel) + cd_abs) * m_cdf,
            }
        } else {
            crit_multiplier_terms(atk.cd, &[cd_base_add], c, cd_rel, cd_abs, m_cdf)
        }
    };
    let q = q_of(0.0);
    let (q_cond, theta_p) = if cdm0c != 0.0 {
        (q_of(cdm0c), Some(sv.get(StatKey::CdBaseCondThr)))
    } else {
        (q, None)
    };
    let sum_r: f64 = ratio.iter().sum();
    let share = if sum_r != 0.0 {
        ratio[DamageType::PUN.index()] / sum_r
    } else {
        0.0
    };
    let b_r = sv.get(StatKey::DoughtyRank);
    CritResolved {
        cc0: atk.cc,
        cc_set: (cc_set > 0.0).then_some(cc_set),
        cc_base_add,
        cc_rel,
        cc_abs,
        cc_floor,
        cc_final_mul,
        cc,
        q,
        q_cond,
        theta_p,
        cd_rel,
        cd_abs,
        m_cdf,
        p_vig: sv.get(StatKey::TierRaise),
        doughty_rank: b_r,
        doughty: doughty(share, sc_w, b_r),
    }
}

/// Status terms (02 E-2.11 … E-2.13, 03 E-3.2, E-3.4, §9.3): proc weights per layer, forced procs per pellet without
/// immune types, status damage and duration, caps with the build's increases, the DoT coefficients
/// `K_s·(1 + E^dot_s)` (E^dot_s = `elem_dot_sum[s]` for HEA, ELE, TOX, GAS; 0 for SLA, BLA), the external stacks.
#[allow(clippy::too_many_arguments)]
fn status_terms(
    b: &Bundle,
    cs: &CompiledScenario,
    atk: &Attack,
    sv: &StatVecF,
    el: &ElemOutcome,
    main: &crate::resolve::composition::Composition,
    og: Option<&crate::resolve::composition::Composition>,
    sc: f64,
    sc_w: f64,
) -> StatusResolved {
    let en = &cs.enemy;
    let mut forced = [0.0; N_ST];
    for s in &atk.forced {
        forced[s.index()] += 1.0;
    }
    let mut a_sd_type = [0.0; N_ST];
    let mut sd_type = [0.0; N_ST];
    let mut caps = [0u8; N_ST];
    let mut caps_og = [0u8; N_ST];
    let mut dot_k = [0.0; N_ST];
    let mut n_ext = [0u8; N_ST];
    for s in StatusType::ALL {
        let i = s.index();
        forced[i] += sv.get(StatKey::Forced(*s));
        if en.immune.has(*s) {
            forced[i] = 0.0;
        }
        a_sd_type[i] = sv.get(StatKey::StatusDmgType(*s));
        sd_type[i] = sv.get(StatKey::StatusDurType(*s));
        let inc = sv
            .get(StatKey::StackCap(*s))
            .round()
            .clamp(0.0, f64::from(CAP_UNBOUNDED - 1)) as u8;
        let raise = |c: u8| -> u8 {
            if c == CAP_UNBOUNDED {
                c
            } else {
                c.saturating_add(inc).min(CAP_UNBOUNDED - 1)
            }
        };
        caps[i] = raise(en.caps[i]);
        caps_og[i] = raise(en.caps_og[i]);
        let e_dot = match s {
            StatusType::HEA | StatusType::ELE | StatusType::TOX | StatusType::GAS => {
                s.damage_type().map_or(0.0, |t| el.elem_dot[t.index()])
            }
            _ => 0.0,
        };
        dot_k[i] = b.rules.status[i].k_dot.unwrap_or(0.0) * (1.0 + e_dot);
        let ext_build = sv
            .get(StatKey::External(*s))
            .round()
            .clamp(0.0, f64::from(u8::MAX)) as u8;
        n_ext[i] = if en.immune.has(*s) {
            0
        } else {
            cs.external[i].max(ext_build)
        };
    }
    StatusResolved {
        sc,
        sc_w,
        sc_listed: 0.0,
        w: main.w,
        w_og: og.map(|c| c.w),
        forced,
        a_sd: sv.get(StatKey::StatusDmg),
        a_sd_type,
        sd: sv.get(StatKey::StatusDur),
        sd_type,
        caps,
        caps_og,
        dot_k,
        dot_vuln: sv.get(StatKey::DotVuln),
        heat_inherit: sv.get(StatKey::HeatInherit),
        heat_inherit_faction: sv.get(StatKey::HeatInheritFaction),
        n_ext,
    }
}

/// The extra-hit kinds of the attack (E-14, 04 §6) from its `extra_hit` mechanics and their `xh.<k>` magnitudes;
/// `melee_factor` applies on melee weapons (Toxic Lash 2.0).
fn extra_hits(
    mech: &[crate::stats::MechanicInst],
    sv: &StatVecF,
    is_melee: bool,
) -> [ExtraHitResolved; N_XH] {
    let mut out = [ExtraHitResolved::default(); N_XH];
    let xh0 = StatKey::Xh(wfd_model::XhSlot::new(0).expect("xh slot 0")).index();
    for m in mech {
        let Mechanic::ExtraHit(p) = &m.mechanic else {
            continue;
        };
        let Some(slot) = m.slot else { continue };
        let Some(k) = usize::from(slot).checked_sub(xh0).filter(|k| *k < N_XH) else {
            continue;
        };
        let mag = sv.0[usize::from(slot)];
        out[k] = ExtraHitResolved {
            p: if is_melee { mag * p.melee_factor } else { mag },
            ty: Some(p.element),
            part: p.part == XhPart::Twice,
            status: match p.status {
                XhStatus::RollWeaponSc => XhProc::Roll,
                XhStatus::Forced => p.element.status().map_or(XhProc::None, XhProc::Forced),
                XhStatus::None => XhProc::None,
            },
            dur_add: p.status_duration_add,
            on_pellet: p.triggers.contains(&XhTrigger::PelletHit),
            on_detonation: p.triggers.contains(&XhTrigger::BlastDetonation),
        };
    }
    out
}

/// The build's target-side terms (05 E-5.10, E-5.11, E-5.19): V per layer and type with both groups folded, the
/// %-strips and point strips (T-07 from the scenario), the flat strip per qualifying hit.
fn target_terms(b: &Bundle, cs: &CompiledScenario, sv: &StatVecF) -> TargetTerms {
    let mut vuln = [[1.0; N_DT]; Layer::N];
    for l in Layer::ALL {
        for t in DamageType::ALL {
            let key = StatKey::VulnAdd(wfd_model::LayerType { layer: *l, ty: *t });
            vuln[l.index()][t.index()] = 1.0 + sv.get(key);
        }
    }
    for (n, g) in cs.mult_slots.groups.iter().enumerate() {
        let (Some(def), Some(slot)) = (
            b.rules.mult_groups.get(g.idx()),
            u8::try_from(n).ok().and_then(MultSlot::new),
        ) else {
            continue;
        };
        if def.stage != MultStage::TargetVuln {
            continue;
        }
        let f = sv.get(StatKey::Mult(slot));
        if (f - 1.0).abs() < f64::EPSILON {
            continue;
        }
        let (types, layers) = match &def.vuln {
            Some(m) => match &m.types {
                wfd_model::TypeSel::Set(s) => (*s, m.layers),
                // A parameter type has no carrier: L2 rejects a source of such a group (`UnsupportedMechanic`,
                // `compile/lower.rs`), so the group is never set here; it applies to no type rather than to all.
                wfd_model::TypeSel::Param(_) => continue,
            },
            None => (wfd_model::DamageTypeSet::all(), LayerSet::HP),
        };
        for l in Layer::ALL {
            if !layers.contains(LayerSet::of(*l)) {
                continue;
            }
            for t in types.iter_types() {
                vuln[l.index()][t.index()] *= f;
            }
        }
    }
    TargetTerms {
        vuln,
        strips: ArmorStrips {
            ability: sv.get(StatKey::StripAbility),
            aura: sv.get(StatKey::StripAura),
            toggle: cs.toggles.armor_strip,
            companion: sv.get(StatKey::StripCompanion),
            flat: 1.0,
            points: sv.get(StatKey::StripPoints),
        },
        flat_per_hit: sv.get(StatKey::StripFlatPerHit),
        shields_first: sv.get(StatKey::StripAbilitySf),
        shield_aura: sv.get(StatKey::ShieldStripAura),
    }
}

/// The active zoom level of T-38 (as the L0 zoom source of `compile/passives.rs`): none while not aiming, the T-38
/// level, else the highest level except under T-02 `none`.
fn active_zoom(cs: &CompiledScenario) -> Option<usize> {
    let t = &cs.toggles;
    let w = &cs.weapon.weapon;
    match t.zoom_level {
        _ if !t.aiming => None,
        Some(i) => Some(usize::from(i)),
        None if cs.mode == ConditionMode::None => None,
        None => w.zoom.len().checked_sub(1),
    }
}

/// `firing_stats` (T08a) plus the scenario fields of L3 (`ScheduleInputs` doc) and the recomputed steady values.
fn firing_l3(
    ctx: &StageCtx,
    cs: &CompiledScenario,
    atk: &Attack,
    attack: AttackIdx,
    sv: &StatVecF,
    coeffs: &[Coeff],
) -> crate::resolve::FiringResolved {
    let w = &cs.weapon;
    let t = &cs.toggles;
    let mut f = firing_stats(ctx, atk, w, sv);
    let s = &mut f.sched;
    // T-12 / D-066: a fixed sniper combo multiplier (the inspiration's 1.5 when the option is off).
    if let Some(sn) = s.sniper.as_mut() {
        sn.aiming = t.aiming;
        sn.fixed = match t.sniper_combo {
            Some(m) => Some(m),
            None if ctx
                .compat
                .contains(wfd_model::CompatFlags::D066_SNIPER_COMBO) =>
            {
                Some(crate::spec_constants::SNIPER_COMBO_BASE)
            }
            None => None,
        };
        ctx.trace.touch_row("D-066");
    }
    // T-27: flight time and range at the target distance (06 E-6.22, §8.4).
    let d = t.distance_m;
    s.flight_time = flight_time(
        atk.shot,
        atk.projectile_speed,
        sv.get(StatKey::ProjectileSpeed),
        d,
    );
    s.out_of_range = out_of_range(atk.shot, f.trigger, atk.range, d);
    // T-38: zoom-only children exist only at their zoom level (06 §9.1).
    let zoom = active_zoom(cs);
    let weapon = &w.weapon;
    let enabled = |a: AttackIdx| -> bool {
        let Some(x) = weapon.attacks.get(a.idx()) else {
            return true;
        };
        if !x.roles.contains(AttackRoles::ZOOM_ONLY) {
            return true;
        }
        if !t.aiming {
            return false;
        }
        let listed = weapon.zoom.iter().any(|z| z.enables.contains(&a));
        if !listed {
            return true;
        }
        zoom.and_then(|i| weapon.zoom.get(i))
            .is_some_and(|z| z.enables.contains(&a))
    };
    s.retain_children(|l| enabled(l.attack));
    // T-39, T-40, T-42.
    if let Some(form) = s.form.as_mut() {
        form.switch_counted = t.incarnon_switch;
    }
    s.reload.timed_reload = t.timed_reload;
    f.gauge_uses_per_min = t.gauge_uses_per_min;
    // 06 §5.9: class (b) own-event buffs of the timing rows under `simulated`.
    timing_buffs(cs, coeffs, &mut f);
    // The steady values follow the scenario fields (06 §10).
    let st = crate::schedule::ranged::steady_cycle(ctx, attack, atk.roles, &f);
    f.efr = st.cycle.efr;
    f.t_mag = st.cycle.t_mag;
    f.duty = st.cycle.duty;
    f
}

/// The 06 §5.9 timing buffs of the build (`ScheduleInputs::timing_buffs`): every dynamic term on a timing row whose
/// one variable is a stacking condition gained on the attack's own reload, reload from empty, first or last shot,
/// at its full stack count, on for the stack duration (∞ without one: until the magazine ends).
fn timing_buffs(cs: &CompiledScenario, coeffs: &[Coeff], f: &mut crate::resolve::FiringResolved) {
    let s = &mut f.sched;
    s.n_timing_buffs = 0;
    for c in coeffs {
        let [StateVar::CondStacks(id)] = c.vars.as_slice() else {
            continue;
        };
        let Some(CondKind::Stacks(st)) = cs.conditions.get(usize::from(*id)).map(|c| &c.kind)
        else {
            continue;
        };
        let trigger = match gain_trigger(&st.gain) {
            Some(TriggerId::OnReload) => TimingTrigger::Reload,
            Some(TriggerId::OnReloadFromEmpty) => TimingTrigger::ReloadFromEmpty,
            Some(TriggerId::FirstShot) => TimingTrigger::FirstShot,
            Some(TriggerId::LastShot) => TimingTrigger::LastShot,
            _ => continue,
        };
        let full = c.coef * gate_on_value(&cs.conditions, *id);
        let mut add = TimingSums::default();
        match StatKey::from_index(usize::from(c.slot)) {
            Some(StatKey::FireRate) => add.fire = full,
            Some(StatKey::ChargeRate) => add.charge = full,
            Some(StatKey::Magazine) => add.magazine = full,
            Some(StatKey::MagazineFlat) => add.magazine_flat = full,
            Some(StatKey::ReloadSpeed) => add.reload = full,
            Some(StatKey::AmmoEff) => add.ammo_eff = full,
            _ => continue,
        }
        let duration = st
            .stacks
            .as_ref()
            .map(|m| m.duration)
            .filter(|d| *d > 0.0)
            .unwrap_or(f64::INFINITY);
        let n = usize::from(s.n_timing_buffs);
        if n >= s.timing_buffs.len() {
            break;
        }
        s.timing_buffs[n] = TimingBuff {
            trigger,
            duration,
            add,
        };
        s.n_timing_buffs += 1;
    }
}

/// The trigger of a gain event (`Cond::Trigger`, or the one trigger of a `Cond::All`).
fn gain_trigger(c: &wfd_model::Cond) -> Option<&TriggerId> {
    match c {
        wfd_model::Cond::Trigger { trigger, .. } => Some(trigger),
        wfd_model::Cond::All(v) => v.iter().find_map(gain_trigger),
        _ => None,
    }
}

/// SDB of 04 E-4.16 at a weapon rank (00 §2.4 `stealth_bonus`, 00 §6.1 T-08): `1 + 0.2·min(rank, 30)` on a weapon
/// with maximum rank 30, `1 + 0.15·rank` on a weapon with maximum rank 40 (Paracesis, Kuva and Tenet melee; 7 at
/// rank 40 in both). T13.
pub fn stealth_sdb(max_rank: u8, rank: u8) -> f64 {
    if max_rank >= STEALTH_SDB_MAX_RANK_R40 {
        1.0 + STEALTH_SDB_PER_RANK_R40 * f64::from(rank.min(STEALTH_SDB_MAX_RANK_R40))
    } else {
        1.0 + STEALTH_SDB_PER_RANK * f64::from(rank.min(STEALTH_SDB_RANK_CAP))
    }
}

/// `melee_resolved` (T08b) plus the scenario fields of L3: T-08 SDB (04 E-4.16), T-11 M_ab, T-34, T-27 d.
fn melee_l3(
    b: &Bundle,
    ctx: &StageCtx,
    cs: &CompiledScenario,
    sv: &StatVecF,
) -> Option<crate::resolve::MeleeResolved> {
    let w = &cs.weapon.weapon;
    let md = w.melee.as_ref()?;
    let cm = cs.melee.as_ref()?;
    let tables = cm.tables.tables_for(b, w)?;
    let mut m = crate::resolve::melee_resolved(ctx, md, sv, &tables);
    let t = &cs.toggles;
    m.stealth_sdb = t
        .stealth
        .as_ref()
        .map(|st| stealth_sdb(w.max_rank, st.rank.unwrap_or(w.max_rank)));
    if m.m_ab.is_some() {
        m.m_ab = Some(t.ability_combo.map_or(1.0, f64::from));
    }
    m.finisher = t.finisher;
    m.distance = t.distance_m;
    Some(m)
}
