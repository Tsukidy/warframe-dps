//! Condition classes and the T-02 compile table (domain-model.md §12; 00 §6.2): derived class, mode, overrides,
//! constants versus state-variable coefficients; and the scenario's **condition table** (contract review ENG-2), the
//! one record of every condition that stays dynamic in a scenario, which the evaluators index. Owner: T06.
//!
//! Under the scenario's T-02 mode and overrides most conditional effects compile to constants (domain-model.md
//! §12.2). The rest stay dynamic and get one [`CompiledCondition`] each in `CompiledScenario.conditions`, allocated
//! at L0 like the `mech.<n>` slots, in canonical (`EffectRef`, rank) order, with the rank applied (09 E-9.13,
//! `RankCurve::value`). **Allocation rule** (contract review ENG-R8, pass 3): L0 sees no candidate pool (the
//! optimizer builds its pools after L0, optimizer.md §2, and `compile_pick` cannot add entries), so it allocates from
//! the scenario's fixed sources plus, without an objective (the calculator), the build's own picks at their ranks,
//! and with an objective (the optimizer) every bundle item legal in some position of the build's search (the weapon's
//! slots, Incarnon tiers and modular parts, plus the build frame's mods, aura, arcanes and shards, by 09 legality), at
//! every rank the optimizer may pick (maximum rank; every rank with T-36; contract review P3-1: frame positions too,
//! e.g. Archon Continuity on an exalted weapon): a superset of the build and of any pool, so a candidate's ids exist
//! before it is compiled and stay stable across candidates. The
//! index of an entry is its **condition id**, the `u16` of `StateVar::CondStacks`, `StateVar::Switch`,
//! `GateSet::ids`, `McEventKind::ConditionExpiry` and `McEventKind::Switch`; a contribution names the ids it brings
//! in `SparseContrib.conditions`, and a compiled build lists its active ids in `CompiledBuild.conditions`. The slot
//! and coefficient a condition feeds are the `Coeff` terms that read it (domain-model.md §18), not a field here.

use wfd_model::{ClassSet, Cond, EffectKey, StackModel, TargetPred};

use crate::stats::EffectRef;

/// One dynamic condition of a scenario (contract review ENG-2): everything 04 E-4.8 (MC), 04 E-4.9 and 08 E-8.15,
/// E-8.15b (EV), the on/off processes of 08 E-8.9 step 4c and E-8.18, the 06 §5.9 timing buffs and
/// `CalcReport.conditions` need.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledCondition {
    /// The effect whose condition this is.
    pub source: EffectRef,
    /// Its key: the MC mechanic ids `"eff/<key>"` (trigger draws) and `"eff/<key>/phase"` (the per-run phase of a
    /// switch) of 08 E-8.16.
    pub key: EffectKey,
    /// The derived classes of the effect (domain-model.md §12.1), (u) added for buffs.
    pub class: ClassSet,
    /// What varies.
    pub kind: CondKind,
}

/// The three kinds of dynamic condition (domain-model.md §12.2 under `simulated`).
#[derive(Debug, Clone, PartialEq)]
pub enum CondKind {
    /// Class (b) stacks gained on the attack's own events from 0 stacks: 04 E-4.8 (MC), 04 E-4.9 and 08 E-8.15,
    /// E-8.15b (EV); also an effect without a maximum under `all_max` (08 E-8.15). Read through
    /// `StateVar::CondStacks(id)`.
    Stacks(Box<StackCond>),
    /// A class (c) or (u) effect with uptime u_e < 1 that a nonlinear use reads (08 E-8.9 step 4c, A-12; 04 §4.3):
    /// on for `on` s of every `period` s, with a random phase per MC run (08 E-8.18, mechanic `"eff/<key>/phase"`);
    /// EV mixes the on and off branches with u_e = on/period. Read through `StateVar::Switch(id)`.
    Switch {
        /// On-time of one cycle (s).
        on: f64,
        /// Period (s).
        period: f64,
    },
    /// A class (a) threshold predicate used as a gate or a nonlinear condition (domain-model.md §12.2:
    /// `HasStatus`, `Frozen`, `HealthBelow`, `DistinctBelow`, `StatusCountAtLeast`): the probability of the
    /// predicate (EV, 08 E-8.9 steps 2 and 4a) or its live value (MC) before the instance (CD-04). A linear count
    /// term reads `StateVar::Distinct`, `Stacks` or `Present` directly and needs no entry.
    Target(TargetPred),
}

/// The class (b) stack condition of [`CondKind::Stacks`].
#[derive(Debug, Clone, PartialEq)]
pub struct StackCond {
    /// The gain event with its event filters, read as domain-model.md §12.1 says: the effect's `stacks.gain_on` when
    /// set, else its `when`; the chance of its `Trigger` at the picked rank (`chance_rank` applied).
    pub gain: Cond,
    /// The activity condition evaluated at use: the effect's `when` when `stacks.gain_on` is set, else
    /// `Cond::Always`.
    pub active: Cond,
    /// The stack model with `max` and `duration` at the picked rank (`max_rank`, `duration_rank` applied); `None` = a
    /// single stack (domain-model.md §12.2 "class (b), single stack": m = 1, g = 1, no expiry).
    pub stacks: Option<StackModel>,
}

// ---------------------------------------------------------------------------------------------------------------
// The T-02 compile table (domain-model.md §12.2; 04 §4.3)
// ---------------------------------------------------------------------------------------------------------------

use smallvec::SmallVec;
use wfd_model::{
    Attack, CondOverride, ConditionMode, ReadTiming, StackModel as Stacks, Toggles, TriggerClass,
    TriggerId, Weapon,
};

use crate::compile::lower::{RawVar, conjuncts};
use crate::compile::scenario::CompiledOverrides;
use crate::state::StateVar;

/// A factor of an effect's value: `coef · Π vars`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactorTerm {
    /// The constant part.
    pub coef: f64,
    /// The state variables multiplied in.
    pub vars: SmallVec<[RawVar; 2]>,
}

impl FactorTerm {
    /// The neutral factor.
    pub fn one() -> Self {
        FactorTerm::constant(1.0)
    }

    /// A constant factor.
    pub fn constant(coef: f64) -> Self {
        FactorTerm {
            coef,
            vars: SmallVec::new(),
        }
    }

    fn times(&mut self, other: &FactorTerm) {
        self.coef *= other.coef;
        self.vars.extend(other.vars.iter().cloned());
    }
}

/// How a conditional effect enters under the scenario's T-02 mode and overrides (domain-model.md §12.2).
#[derive(Debug, Clone, PartialEq)]
pub enum Factor {
    /// The effect contributes nothing in this scenario.
    Off,
    /// The effect contributes: value terms that carry the stack count (`per = stack`) take `count`, the others
    /// `presence` (the constant part of a stacking value applies while the effect is active, 04 §3.2 Double Tap).
    On {
        /// Factor of the stack-count terms.
        count: FactorTerm,
        /// Factor of the other terms.
        presence: FactorTerm,
        /// Set when the other terms have no carrier: the constant part of a multi-stack class (b) value read at
        /// value(τ⁻) under `simulated` needs 1{stacks > 0}, which no state variable holds (`CondStacks` counts
        /// stacks); the lowering reports it as unsupported when the effect has such a term.
        presence_unsupported: Option<&'static str>,
    },
    /// A construct the compiled contributions cannot carry.
    Unsupported(&'static str),
}

/// The inputs of [`decide`] for one effect of one source on one attack.
pub struct DecideIn<'a> {
    /// The effect.
    pub eff: &'a wfd_model::EffectDef,
    /// Its key (overrides, condition entries).
    pub key: &'a EffectKey,
    /// Its reference.
    pub source: EffectRef,
    /// Rank r (09 E-9.13 for chances, caps and durations).
    pub rank: u8,
    /// Maximum rank R.
    pub max_rank: u8,
    /// Class (u) source (a buff or custom stat of the scenario, 04 §4.1).
    pub user: bool,
    /// Dur_e of a `duration_scaled` buff (04 E-4.10), else 1.
    pub duration_scale: f64,
    /// T-02.
    pub mode: ConditionMode,
    /// Overrides (domain-model.md §9.4).
    pub overrides: &'a CompiledOverrides,
    /// The toggles (T-38 aiming).
    pub toggles: &'a Toggles,
    /// The scenario's Eximus switch (05 §7).
    pub eximus: bool,
    /// The attack (attack-role filters).
    pub attack: &'a Attack,
    /// The weapon (base magazine of `last_of_magazine`).
    pub weapon: &'a Weapon,
    /// The target is used nonlinearly (04 §4.3: a `dot = "twice"` group, a combining element of 01 E-1.14, 01 §4.10.1;
    /// T13b's `combining` field, which only fed this one, is gone since T13c).
    pub nonlinear: bool,
    /// The target enters the composition ST-2/ST-3 (01 E-1.14 `S`: an element contribution of 01 §4.10, combining
    /// or not, a P_t entry `phys.*`, Phoenix Talons). A partial uptime there is a nonlinear use: a class (u) uptime
    /// 0 < u_e < 1 is the on/off mixture in every T-02 mode, a class (c) one under `simulated` (04 §4.3 "User uptime
    /// outside `simulated`", second item; 01 E-1.14; 08 §5.10). T13c.
    pub composition: bool,
    /// The target is a timing stat (04 §4.3, 06 §5.9).
    pub timing: bool,
    /// The target's bucket is multiplied by a target-state count (`co_per_status`, `co_per_cold_stack`): class (a),
    /// 0 under `none` (04 §4.3; spec 00 §6.2 "CO-type per status").
    pub target_count: bool,
    /// The effect's default uptime (on, period) of `EffectDef.uptime`, already evaluated.
    pub uptime: Option<(f64, f64)>,
}

/// The stack model with the rank applied (09 E-9.13: caps and durations per rank) and Dur_e for duration-scaled buffs.
pub fn stacks_at_rank(s: &Stacks, rank: u8, max_rank: u8, duration_scale: f64) -> Stacks {
    let mut out = s.clone();
    if let Some(c) = &s.max_rank {
        out.max = c.value(f64::from(s.max), rank, max_rank).round().max(0.0) as u16;
    }
    if let Some(c) = &s.duration_rank {
        out.duration = c.value(s.duration, rank, max_rank);
    }
    out.duration *= duration_scale;
    out.max_rank = None;
    out.duration_rank = None;
    out.bind_max = None;
    out.bind_duration = None;
    out
}

/// A gain event with its chance at the picked rank (`chance_rank` applied, binding dropped).
fn at_rank(c: &Cond, rank: u8, max_rank: u8) -> Cond {
    match c {
        Cond::Trigger {
            trigger,
            chance,
            hit_unit,
            chance_rank,
            ..
        } => Cond::Trigger {
            trigger: trigger.clone(),
            chance: chance_rank
                .as_ref()
                .map(|r| r.value(*chance, rank, max_rank))
                .unwrap_or(*chance),
            hit_unit: *hit_unit,
            bind_chance: None,
            chance_rank: None,
        },
        Cond::All(v) => Cond::All(v.iter().map(|x| at_rank(x, rank, max_rank)).collect()),
        Cond::Any(v) => Cond::Any(v.iter().map(|x| at_rank(x, rank, max_rank)).collect()),
        other => other.clone(),
    }
}

/// State triggers read as conditions, not as stack gains (04 §4.3: "while aiming" and "while invisible" are conditions;
/// `while_firing` holds while the weapon fires).
fn state_trigger(t: &TriggerId) -> bool {
    matches!(
        t,
        TriggerId::WhileAiming | TriggerId::WhileInvisible | TriggerId::WhileFiring
    )
}

/// Triggers of deterministic schedule events (04 §4.3 timing stats follow them as 06 §5.9 defines).
fn schedule_trigger(t: &TriggerId) -> bool {
    matches!(
        t,
        TriggerId::OnReload
            | TriggerId::OnReloadFromEmpty
            | TriggerId::FirstShot
            | TriggerId::LastShot
    )
}

/// The state variable of a simulated threshold predicate (domain-model.md §12.2; `None` = not simulated).
fn target_var(p: &TargetPred) -> Option<StateVar> {
    Some(match p {
        TargetPred::HasStatus(s) => StateVar::Present(*s),
        TargetPred::Frozen => StateVar::Frozen,
        TargetPred::HealthBelow(x) => StateVar::HealthBelow(*x),
        TargetPred::DistinctBelow(k) => StateVar::DistinctBelow(*k),
        TargetPred::StatusCountAtLeast(k) => StateVar::DistinctAtLeast(*k),
        TargetPred::Marked
        | TargetPred::Incapacitated
        | TargetPred::Debuffed(_)
        | TargetPred::Eximus => {
            return None;
        }
    })
}

/// The role filter of `Cond::Attack(Roles)`: any of `any_of` (empty = any), none of `none_of`, trigger class in
/// `triggers` (empty = any).
fn roles_match(a: &Attack, f: &wfd_model::RoleFilter) -> bool {
    (f.any_of.is_empty() || a.roles.intersects(f.any_of))
        && !a.roles.intersects(f.none_of)
        && (f.triggers.is_empty() || f.triggers.contains(&a.fire.trigger))
}

/// 04 §4.3 / domain-model.md §12.2: how one effect enters under the scenario's mode and overrides. The derived class
/// decides; class (u) (`user`) applies with its user inputs in every mode, and its (a) sub-conditions follow T-02;
/// gates (`target = eximus`, attack roles, `last_of_magazine` with a base-magazine minimum) are static; shot
/// positions are schedule-driven in every mode. Under `simulated` a class (b) effect gains its stacks from the
/// attack's own events (a `CondStacks` condition), a class (c) or (u) effect enters as `u_e·v·m_e` (an on/off switch
/// when the use is nonlinear and u_e < 1), and a threshold predicate is read from the target state (a `Target`
/// condition).
///
/// A partial uptime in a nonlinear use (04 §4.3, 01 E-1.14, 08 E-8.9 step 4c; T13c): a `dot = "twice"` group, a
/// combining element (`nonlinear`) or any composition contribution (`composition`) with 0 < u_e < 1 is a `Switch`
/// with probability u_e, never the point value: a class (u) buff's own uptime in every T-02 mode, a class (c) uptime
/// (the default one or a user's) under `simulated` only.
///
/// A user `Uptime` override (04 §4.3 "User uptime outside `simulated`", EC-04-100, TV-04-51): on an effect whose
/// uptime T-02 governs (every conditional effect that is not a class (u) buff; on a class (u) buff, a class (a)
/// target state the engine does not simulate, the Mecha mark or Vauban passive's incapacitated target, and "while
/// aiming" / "while invisible", 08 E-8.9 step 4c) it is a
/// `simulated` input: under `all_max` and `none` it is not read and the effect follows the ordinary T-02 path (on at
/// its `all_max` value, off under `none`), in linear and nonlinear uses alike. A class (u) buff's own uptime is read
/// in every mode. `Force` and `Stacks` are point masses in every mode.
pub fn decide(d: &DecideIn<'_>) -> Factor {
    let eff = d.eff;
    let mut class = eff.derived_class();
    if d.user {
        class |= ClassSet::U;
    }
    let sm = eff
        .stacks
        .as_ref()
        .map(|s| stacks_at_rank(s, d.rank, d.max_rank, d.duration_scale));
    let m_max = sm.as_ref().map(|s| f64::from(s.max)).unwrap_or(1.0);
    let m_user = sm
        .as_ref()
        .map(|s| f64::from(s.default_count.unwrap_or(s.max)))
        .unwrap_or(1.0);
    let (gain_cj, act_cj) = match sm.as_ref().and_then(|s| s.gain_on.as_ref()) {
        Some(g) => (conjuncts(g), conjuncts(&eff.when)),
        None => (conjuncts(&eff.when), SmallVec::new()),
    };
    let mut trigger: Option<&Cond> = None;
    let mut rest: SmallVec<[(&Cond, bool); 2]> = SmallVec::new();
    for c in gain_cj {
        match c {
            // `combo(n)` is a combo-state predicate, not an event (StateVar::ComboAtLeast, T13; T06 request 3).
            Cond::Trigger {
                trigger: TriggerId::Combo(_),
                ..
            } => rest.push((c, true)),
            Cond::Trigger { trigger: t, .. } if !state_trigger(t) => {
                if trigger.is_some() {
                    return Factor::Unsupported("two triggers in one gain event");
                }
                trigger = Some(c);
            }
            other => rest.push((other, true)),
        }
    }
    for c in act_cj {
        rest.push((c, false));
    }
    let trig_class = match trigger {
        Some(Cond::Trigger {
            trigger: TriggerId::Combo(_),
            ..
        }) => return Factor::Unsupported("combo(n) predicate"),
        Some(Cond::Trigger { trigger: t, .. }) => Some(t.class()),
        _ => None,
    };
    let mode = d.mode;
    // 04 §4.3, 01 E-1.14, 08 §5.10: the uses in which a partial uptime is the on/off mixture.
    let mixes = d.nonlinear || d.composition;
    // 04 §4.3 "User uptime outside `simulated`", first item, and 08 E-8.9 step 4c: the user's u_e and m_e "are read
    // only where the table above reads those inputs". On an effect that is not a class (u) buff that is `simulated`
    // only: the class (c) column reads them under `simulated` alone, and the class (a) and (b) columns read no user
    // uptime under `all_max` (every threshold true, `stacks = m`) or `none` (0); the item's list (class (c) uptimes,
    // unsimulated target states, "while aiming", "while invisible", timing stats with random triggers) are such
    // effects. On a class (u) buff, the uptime of a sub-condition that T-02 governs: a class (a) target state the
    // engine does not simulate (Marked, Incapacitated, Debuffed; Vauban passive), "while aiming" and "while
    // invisible" (08 E-8.9 step 4c names them without restriction). A class (u) buff's own uptime (its external
    // trigger, or none) is the second item's (every mode).
    let governed = if d.user {
        rest.iter().any(|(c, _)| match c {
            Cond::Target(p) => !matches!(p, TargetPred::Eximus) && target_var(p).is_none(),
            Cond::Trigger {
                trigger: TriggerId::WhileAiming | TriggerId::WhileInvisible,
                ..
            } => true,
            _ => false,
        })
    } else {
        class.intersects(ClassSet::A | ClassSet::B | ClassSet::C)
    };
    let over = d
        .overrides
        .entries
        .iter()
        .find(|(k, _)| k == d.key)
        .map(|(_, o)| o)
        .filter(|o| {
            // Not read under `all_max` and `none` when T-02 governs the uptime: the ordinary path below.
            !(matches!(o, CondOverride::Uptime { .. })
                && governed
                && mode != ConditionMode::Simulated)
        });
    let uptime_u = d
        .uptime
        .map(|(on, period)| if period > 0.0 { on / period } else { 1.0 });

    // Gates and schedule terms: apply whatever the mode (04 §4.3 "Gates are never assumed"; 00 §6.2 last paragraph).
    let mut both = FactorTerm::one();
    // T-02 terms of the (a) sub-conditions and state conditions (replaced by an override).
    let mut t02 = FactorTerm::one();
    let mut t02_off = false;
    let with_trigger = trigger.is_some();
    // The effect's uptime u_e is applied once: by a class (c) trigger when there is one, else by the first
    // not-simulated predicate or external activity condition.
    let ext_trigger = trig_class == Some(TriggerClass::External);
    for (c, in_gain) in rest {
        match c {
            Cond::Always => {}
            Cond::Any(_) => return Factor::Unsupported("`any` condition"),
            Cond::All(_) => {}
            Cond::Target(TargetPred::Eximus) => {
                if !d.eximus {
                    return Factor::Off;
                }
            }
            Cond::Target(p) => match mode {
                ConditionMode::AllMax => {}
                ConditionMode::None => t02_off = true,
                ConditionMode::Simulated => {
                    if in_gain && with_trigger {
                        // A filter of the gain event: part of the (b) gain (StackCond.gain) or of the (c) uptime.
                        continue;
                    }
                    match target_var(p) {
                        // A nonlinear use needs the predicate's table entry (the gate of 08 E-8.9 steps 2 and 4a);
                        // a linear term reads the plain state variable (engine.md §3, CondKind::Target).
                        Some(v) if d.nonlinear => {
                            let cc = CompiledCondition {
                                source: d.source,
                                key: d.key.clone(),
                                class: ClassSet::A,
                                kind: CondKind::Target(p.clone()),
                            };
                            t02.vars.push(RawVar::Target(v, Box::new(cc)));
                        }
                        Some(v) => t02.vars.push(RawVar::Plain(v)),
                        None if ext_trigger => {
                            // Not simulated, under a class (c) trigger: the trigger's uptime covers it (applied once).
                        }
                        None => {
                            // Not simulated (Marked, Incapacitated, Debuffed): the effect's uptime.
                            let u = uptime_u.unwrap_or(1.0);
                            match d.uptime {
                                Some((on, period)) if mixes && u < 1.0 => {
                                    t02.vars.push(RawVar::Switch(Box::new(switch_cond(
                                        d, class, on, period,
                                    ))));
                                }
                                _ => t02.coef *= u,
                            }
                        }
                    }
                }
            },
            Cond::Shot(pos) => match pos {
                wfd_model::ShotPos::FirstOfMagazine => {
                    both.vars.push(RawVar::Plain(StateVar::FirstShot))
                }
                wfd_model::ShotPos::LastOfMagazine { min_base_magazine } => {
                    let base = d.weapon.magazine.as_ref().map(|m| m.size).unwrap_or(0.0);
                    if *min_base_magazine > 0 && base < f64::from(*min_base_magazine) {
                        return Factor::Off;
                    }
                    both.vars.push(RawVar::Plain(StateVar::LastShot));
                }
            },
            Cond::Attack(wfd_model::AttackPred::Roles(f)) => {
                if !roles_match(d.attack, f) {
                    return Factor::Off;
                }
            }
            Cond::Attack(_) => return Factor::Unsupported("attack predicate on a resolved stat"),
            // 07 §6: M(c̄) ≥ n from the combo model in every mode, as `Per::ComboTier` (T13; T06 request 3).
            Cond::Trigger {
                trigger: TriggerId::Combo(n),
                ..
            } => both.vars.push(RawVar::Plain(StateVar::ComboAtLeast(*n))),
            Cond::Trigger { trigger: t, .. } => {
                // A state condition (while aiming, invisible, firing) or an activity trigger.
                if matches!(t, TriggerId::WhileAiming) && !d.toggles.aiming {
                    return Factor::Off;
                }
                if state_trigger(t) {
                    // "While aiming" and "while invisible" are T-02-governed conditions also on a class (u) buff (04
                    // §4.3 "User uptime outside `simulated`", first item: off under `none`; 08 E-8.9 step 4c; T13c
                    // review); "while firing" on a class (u) buff keeps the user's inputs (T06).
                    let governed_state =
                        matches!(t, TriggerId::WhileAiming | TriggerId::WhileInvisible);
                    if mode == ConditionMode::None && (!d.user || governed_state) {
                        t02_off = true;
                    }
                } else {
                    match (t.class(), mode) {
                        (_, ConditionMode::None) if !d.user => t02_off = true,
                        (TriggerClass::External, ConditionMode::Simulated) if !ext_trigger => {
                            // The effect's uptime (applied once); on a nonlinear target a switch, never the point
                            // value u_e·v (04 §4.3, 01 E-1.14), as for the not-simulated predicates above (T13b).
                            let u = uptime_u.unwrap_or(1.0);
                            match d.uptime {
                                Some((on, period)) if mixes && u < 1.0 => {
                                    t02.vars.push(RawVar::Switch(Box::new(switch_cond(
                                        d, class, on, period,
                                    ))));
                                }
                                _ => t02.coef *= u,
                            }
                        }
                        (TriggerClass::OwnEvent, ConditionMode::Simulated) if !d.user => {
                            return Factor::Unsupported("own-event activity condition");
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // Overrides win over the T-02 rules (domain-model.md §9.4, §12.2 last row).
    if let Some(o) = over {
        let (count, presence) = match o {
            CondOverride::Force(false) => return Factor::Off,
            CondOverride::Force(true) => (m_max, 1.0),
            CondOverride::Stacks(k) => {
                let k = f64::from(*k);
                (k, if k > 0.0 { 1.0 } else { 0.0 })
            }
            CondOverride::Uptime { u, stacks } if mixes && *u > 0.0 && *u < 1.0 => {
                // 04 §4.3 "Nonlinear use of a partial uptime", 01 E-1.14: in a nonlinear use (a combining element,
                // T13b; a `dot = "twice"` group, R-T13b-3; any composition contribution, T13c) the user's u_e is an
                // on/off switch with probability u_e, never the point value u_e·v·m_e; the override reaches this arm
                // under `simulated`, or in every mode for a class (u) buff's own uptime (`governed` above). EV reads
                // only u_e = on/period. The on/off cycle MC draws (08 E-8.18, Decision, UNVERIFIED: a user uptime
                // states no period; TV-08-33): the effect's default period with on-time u_e·period, else its stack
                // duration D as the on-time and period D/u_e, else a unit cycle (u_e, 1 s).
                let m = stacks.map(f64::from).unwrap_or(m_max);
                let dur = sm.as_ref().map_or(0.0, |s| s.duration);
                let (on, period) = match d.uptime {
                    Some((_, p)) if p > 0.0 && p.is_finite() => (u * p, p),
                    _ if dur > 0.0 && dur.is_finite() => (dur, dur / u),
                    _ => (*u, 1.0),
                };
                let sw = RawVar::Switch(Box::new(switch_cond(d, class, on, period)));
                let mut c = FactorTerm {
                    coef: m,
                    vars: SmallVec::from_elem(sw.clone(), 1),
                };
                let mut p = FactorTerm {
                    coef: 1.0,
                    vars: SmallVec::from_elem(sw, 1),
                };
                c.times(&both);
                p.times(&both);
                return Factor::On {
                    count: c,
                    presence: p,
                    presence_unsupported: None,
                };
            }
            CondOverride::Uptime { u, stacks } => {
                let m = stacks.map(f64::from).unwrap_or(m_max);
                (u * m, *u)
            }
        };
        let mut c = FactorTerm::constant(count);
        let mut p = FactorTerm::constant(presence);
        c.times(&both);
        p.times(&both);
        return Factor::On {
            count: c,
            presence: p,
            presence_unsupported: None,
        };
    }
    if t02_off || (d.target_count && mode == ConditionMode::None) {
        return Factor::Off;
    }

    let u = uptime_u.unwrap_or(1.0);
    let mut presence_unsupported = None;
    let (count, presence) = match (trig_class, d.user) {
        // Class (u): the user's inputs in every mode (04 §4.1); the uptime belongs to a (c) trigger of the buff (its
        // (a) sub-conditions applied theirs above).
        // With 0 < u_e < 1 in a nonlinear use (a composition contribution, a `dot = "twice"` group) that uptime is a
        // switch in every mode, never the point value (04 §4.3 second item, 01 E-1.14; T13c).
        (_, true) => {
            let uu = if ext_trigger { u } else { 1.0 };
            match d.uptime {
                Some((on, period)) if ext_trigger && mixes && uu > 0.0 && uu < 1.0 => {
                    let sw = RawVar::Switch(Box::new(switch_cond(d, class, on, period)));
                    (
                        FactorTerm {
                            coef: m_user,
                            vars: SmallVec::from_elem(sw.clone(), 1),
                        },
                        FactorTerm {
                            coef: 1.0,
                            vars: SmallVec::from_elem(sw, 1),
                        },
                    )
                }
                _ => (FactorTerm::constant(uu * m_user), FactorTerm::constant(uu)),
            }
        }
        // No trigger: unconditional, a user count when the effect has its own stacks.
        (None, false) => (FactorTerm::constant(m_user), FactorTerm::one()),
        (Some(TriggerClass::OwnEvent), false) => match mode {
            ConditionMode::AllMax => (FactorTerm::constant(m_max), FactorTerm::one()),
            ConditionMode::None => return Factor::Off,
            ConditionMode::Simulated => {
                let t = match trigger {
                    Some(Cond::Trigger { trigger: t, .. }) => t,
                    _ => return Factor::Unsupported("trigger"),
                };
                if d.timing && !schedule_trigger(t) {
                    // 04 §4.3 timing stats: random own-event triggers enter as u_e × max value.
                    (FactorTerm::constant(u * m_max), FactorTerm::constant(u))
                } else {
                    let cc = stack_cond(d, class, trigger, sm.as_ref());
                    let read_after = sm.as_ref().is_some_and(|s| s.read == ReadTiming::AfterShot);
                    let count = FactorTerm {
                        coef: 1.0,
                        vars: SmallVec::from_elem(RawVar::Stacks(Box::new(cc.clone())), 1),
                    };
                    // The constant part of a stacking value applies while the effect is active (04 §3.2): always
                    // with `read = after_shot` (Double Tap: the shot's own hits are counted), else while
                    // stacks > 0. `CondStacks` is that indicator only for a single stack; a multi-stack effect's
                    // constant part has no carrier (contract review of T06: rejected, not approximated).
                    let single = sm.as_ref().is_none_or(|s| s.max <= 1);
                    let presence = if read_after {
                        FactorTerm::one()
                    } else {
                        if !single {
                            presence_unsupported = Some(
                                "constant part of a multi-stack class (b) value under simulated (needs 1{stacks > 0})",
                            );
                        }
                        count.clone()
                    };
                    (count, presence)
                }
            }
        },
        (Some(TriggerClass::External), false) => match mode {
            ConditionMode::AllMax => (FactorTerm::constant(m_max), FactorTerm::one()),
            ConditionMode::None => return Factor::Off,
            ConditionMode::Simulated => match d.uptime {
                Some((on, period)) if mixes && u < 1.0 => {
                    let sw = RawVar::Switch(Box::new(switch_cond(d, class, on, period)));
                    (
                        FactorTerm {
                            coef: m_user,
                            vars: SmallVec::from_elem(sw.clone(), 1),
                        },
                        FactorTerm {
                            coef: 1.0,
                            vars: SmallVec::from_elem(sw, 1),
                        },
                    )
                }
                _ => (FactorTerm::constant(u * m_user), FactorTerm::constant(u)),
            },
        },
    };
    let (mut count, mut presence) = (count, presence);
    for f in [&both, &t02] {
        count.times(f);
        presence.times(f);
    }
    Factor::On {
        count,
        presence,
        presence_unsupported,
    }
}

fn switch_cond(d: &DecideIn<'_>, class: ClassSet, on: f64, period: f64) -> CompiledCondition {
    CompiledCondition {
        source: d.source,
        key: d.key.clone(),
        class,
        kind: CondKind::Switch { on, period },
    }
}

fn stack_cond(
    d: &DecideIn<'_>,
    class: ClassSet,
    trigger: Option<&Cond>,
    sm: Option<&Stacks>,
) -> CompiledCondition {
    let gain_src: &Cond = match sm.and_then(|s| s.gain_on.as_ref()) {
        Some(g) => g,
        None => &d.eff.when,
    };
    let gain = match gain_src {
        Cond::All(_) => at_rank(gain_src, d.rank, d.max_rank),
        _ => trigger
            .map(|t| at_rank(t, d.rank, d.max_rank))
            .unwrap_or(Cond::Always),
    };
    let active = if sm.is_some_and(|s| s.gain_on.is_some()) {
        d.eff.when.clone()
    } else {
        Cond::Always
    };
    let stacks = sm.map(|s| {
        let mut s = s.clone();
        s.gain_on = None;
        s
    });
    CompiledCondition {
        source: d.source,
        key: d.key.clone(),
        class,
        kind: CondKind::Stacks(Box::new(StackCond {
            gain,
            active,
            stacks,
        })),
    }
}
