//! The 02 provider of π_i for the melee schedule (07 E-7.13b; CONTRACTS.md T08b-5): L3 resolves every attack of the
//! weapon on the build point and answers [`SlashProcs`] with the expected Slash procs of one pellet of an instance of
//! attack a at the instance's combo-bonus multiplier M_b, "as `02` computes them":
//!
//! ```text
//! π_i = [SLA not immune]·( max(0, SC_a(M_b))·w_SLA,a + φ_SLA,a + forced_sla )
//! SC_a(M_b) = SC_set,a                                          if a set-override is active (02 E-2.11)
//!           = ((SC0 + SC0+)·(1 + ΣSC_rel + β_rel·M_b) + ΣSC_abs + β_abs·M_b)·M_sc,w·M_sc,t      otherwise
//! ```
//!
//! with β the coefficients of the combo-scaled terms on `sc_rel` and `sc_abs` (Weeping Wounds `0.4·(M − 1)`: the
//! constant −0.4 sits in ΣSC_rel, the 0.4 on `StateVar::ComboTier`, `compile/lower.rs`), the Tau term and the enemy
//! caps at their fresh values (07 OQ-729). Hunter Munitions and Internal Bleeding are proc-on-event mechanics of the
//! status kernel (T14), which this provider does not evaluate; [`crate::schedule::melee::StaticSlash`] stays the
//! fallback of `melee_schedule`. Owner: T13.

use smallvec::SmallVec;
use wfd_model::{AttackIdx, Bundle, StatKey, StatusType};

use crate::compile::scenario::CompiledScenario;
use crate::error::EngineError;
use crate::ev::BuildPoint;
use crate::resolve::{GateAssign, ResolvedAttack};
use crate::schedule::melee::{MeleeSteady, SlashProcs};
use crate::schedule::{MeleeKind, Schedule};
use crate::state::StateVar;

/// The Slash terms of one attack (see the module doc).
#[derive(Debug, Clone, Copy, PartialEq)]
struct SlashTerms {
    attack: AttackIdx,
    /// SC_w at the static terms (02 E-2.11 weapon side, the constant part of the combo terms included).
    sc_w: f64,
    /// d SC_w / d M_b: `((SC0 + SC0+)·β_rel + β_abs)·M_sc,w`.
    sc_m: f64,
    /// M_sc,t at the static terms (the `sc_vuln` groups; Tau fresh).
    m_sc_t: f64,
    /// SC_set (0 = none).
    sc_set: f64,
    w_sla: f64,
    forced_sla: f64,
    immune: bool,
}

impl SlashTerms {
    fn pi(&self, forced_sla: f64, m_b: f64) -> f64 {
        if self.immune {
            return 0.0;
        }
        let sc = if self.sc_set > 0.0 {
            self.sc_set
        } else {
            (self.sc_w + self.sc_m * m_b) * self.m_sc_t
        };
        sc.max(0.0) * self.w_sla + self.forced_sla + forced_sla
    }
}

/// The 02 [`SlashProcs`] of a build point: one entry per attack of the weapon (module doc). T13.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSlash {
    terms: SmallVec<[SlashTerms; 4]>,
}

impl ResolvedSlash {
    /// Resolves every attack of the scenario's weapon on the build point `x` (`resolve_point` with the gates at their
    /// mean) and keeps its Slash terms.
    pub fn new(b: &Bundle, cs: &CompiledScenario, x: &BuildPoint) -> ResolvedSlash {
        let s = StatusType::SLA.index();
        let mut terms = SmallVec::new();
        for (i, atk) in cs.weapon.weapon.attacks.iter().enumerate() {
            let Ok(i) = u8::try_from(i) else { break };
            let a = AttackIdx(i);
            let ra = crate::resolve::point::resolve_point(b, cs, x, a, GateAssign::Mean);
            let k = x.attacks.iter().position(|y| *y == a);
            let coeffs = k.and_then(|k| x.coeffs.get(k)).map_or(&[][..], |c| &c[..]);
            let sv = k
                .and_then(|k| x.sv.get(k))
                .map_or_else(|| crate::stats::StatVec::ZERO.to_f64(), |v| v.to_f64());
            let (mut rel_m, mut abs_m) = (0.0, 0.0);
            for c in coeffs
                .iter()
                .filter(|c| c.vars.as_slice() == [StateVar::ComboTier])
            {
                match StatKey::from_index(usize::from(c.slot)) {
                    Some(StatKey::ScRel) => rel_m += c.coef,
                    Some(StatKey::ScAbs) => abs_m += c.coef,
                    _ => {}
                }
            }
            let st = &ra.status;
            let base = atk.sc + sv.get(StatKey::ScBaseAdd);
            let sc_set = sv.get(StatKey::ScSet);
            terms.push(SlashTerms {
                attack: a,
                sc_w: st.sc_w,
                sc_m: (base * rel_m + abs_m) * sv.get(StatKey::ScMul),
                m_sc_t: if sc_set <= 0.0 && st.sc_w != 0.0 {
                    st.sc / st.sc_w
                } else {
                    1.0
                },
                sc_set,
                w_sla: st.w[s],
                forced_sla: st.forced[s],
                immune: cs.enemy.immune.has(StatusType::SLA),
            });
        }
        ResolvedSlash { terms }
    }
}

impl SlashProcs for ResolvedSlash {
    fn slash_procs(&self, attack: AttackIdx, kind: MeleeKind, forced_sla: f64, m_b: f64) -> f64 {
        let _ = kind;
        match self.terms.iter().find(|t| t.attack == attack) {
            Some(t) => t.pi(forced_sla, m_b),
            None => forced_sla,
        }
    }
}

/// The melee schedule of `ra` with the 02 π_i of the build point `x` ([`ResolvedSlash`]): `melee_schedule_with` on the
/// attack's plan of `cs.melee` and the tables over the assembled weapon, after the event bound (07 §8.1; T08b-5).
/// The same errors as `Engine::try_schedule`. T13.
pub fn melee_schedule_resolved(
    b: &Bundle,
    cs: &CompiledScenario,
    x: &BuildPoint,
    ra: &ResolvedAttack,
    horizon: f64,
) -> Result<Schedule, EngineError> {
    let pi = ResolvedSlash::new(b, cs, x);
    let missing = |what: &str| EngineError::MissingData { what: what.into() };
    let cm = cs
        .melee
        .as_ref()
        .ok_or_else(|| missing("melee part of the compiled scenario"))?;
    let plan = cm
        .plan(ra.attack)
        .ok_or_else(|| missing("melee plan of the attack"))?;
    let tables = cm
        .tables
        .tables_for(b, &cs.weapon.weapon)
        .ok_or_else(|| missing("melee data of the weapon"))?;
    crate::schedule::event_bound(ra, Some(plan), Some(&tables), horizon)?;
    let ctx = crate::StageCtx::new(&b.rules, cs.profile);
    Ok(crate::schedule::melee::melee_schedule_with(
        &ctx, ra, plan, &tables, horizon, &pi,
    ))
}

/// [`crate::schedule::melee::melee_steady_with`] with the π_i of [`ResolvedSlash`] (07 E-7.37). T13.
pub fn melee_steady_resolved(
    b: &Bundle,
    cs: &CompiledScenario,
    x: &BuildPoint,
    ra: &ResolvedAttack,
) -> Result<MeleeSteady, EngineError> {
    let pi = ResolvedSlash::new(b, cs, x);
    let missing = |what: &str| EngineError::MissingData { what: what.into() };
    let cm = cs
        .melee
        .as_ref()
        .ok_or_else(|| missing("melee part of the compiled scenario"))?;
    let plan = cm
        .plan(ra.attack)
        .ok_or_else(|| missing("melee plan of the attack"))?;
    let tables = cm
        .tables
        .tables_for(b, &cs.weapon.weapon)
        .ok_or_else(|| missing("melee data of the weapon"))?;
    let ctx = crate::StageCtx::new(&b.rules, cs.profile);
    crate::schedule::melee::melee_steady_with(&ctx, ra, plan, &tables, &pi)
}
