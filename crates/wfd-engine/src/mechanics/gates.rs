//! Hit-outcome gates (domain-model.md §11.1 `OutcomeFilter`, `Scope.hit.outcome`; lowered by L1 to
//! `StateVar::Outcome { crit, status }`, §12.2 "gated per instance"): the value of the gate for one instance from its
//! own rolls. No 04 catalogue row uses a gate since D-410 (Laetum's Overwhelming Attrition became an `OnPlainHit`
//! buff, 04 §5.12); the construct stays (R-2 of work-breakdown.md §2) and is tested here on that row's
//! `{ crit = "none", status = "none" }` form. Procs of extra hits do not count (`W:Extra_Hit` §Bugs, 04 §5.12): the
//! gate reads only the instance's own procs (`InstanceOutcome.procs`, before any mechanic adds procs). Owner: T14.
//!
//! MC (T16) evaluates the gate after the instance's crit and proc rolls and before its damage: 1 or 0. EV (T15a) takes
//! the probability that the instance's rolls satisfy it: P(crit part)·P(status part), the crit and status rolls being
//! independent draws (02 E-2.6, E-2.12); for `{ crit = "none", … }` the kernel applies the term on the branch k = 0
//! with the crit factor 1 there (domain-model.md §11.1 `OutcomeFilter`).

use wfd_model::{CritOutcome, N_ST, ProcOutcome as ProcGate};

use super::gamma;
use crate::instance::{InstanceOutcome, ProcOutcome, TierOutcome};

/// The gate `{ crit, status }` on the instance `out`: MC 1 or 0 from its rolled tier and procs; EV the probability that
/// its rolls satisfy the gate, `P(crit part)·P(status part)` (module doc).
pub fn outcome_gate(crit: CritOutcome, status: ProcGate, out: &InstanceOutcome) -> f64 {
    p_crit(crit, out) * p_status(status, out)
}

/// P(the tier satisfies the crit part).
fn p_crit(crit: CritOutcome, out: &InstanceOutcome) -> f64 {
    match crit {
        CritOutcome::Any => 1.0,
        CritOutcome::None => out.p_tier(0),
        CritOutcome::Exactly(k) => out.p_tier(u32::from(k)),
        CritOutcome::AtLeast(k) => out.p_tier_at_least(u32::from(k)),
    }
}

/// P(the instance delivers no proc of its own).
pub fn p_no_proc(out: &InstanceOutcome) -> f64 {
    match out.procs {
        ProcOutcome::Rolled(n) => f64::from(u8::from(n.iter().all(|&c| c == 0))),
        ProcOutcome::Expected(m) => {
            if m.certain.iter().any(|&c| c > 0) {
                return 0.0;
            }
            if out.sc <= 0.0 {
                return 1.0;
            }
            // N rolled procs (02 E-2.12, Γ(z) = E[z^N]); each is delivered with the share Σ_s m_s / SC of its type
            // weights (immune types carry no mass), so P(none delivered) = Γ(1 − Σ m / SC).
            let delivered: f64 = (0..N_ST).map(|s| m.mass[s]).sum::<f64>() / out.sc;
            gamma(out.sc, (1.0 - delivered).clamp(0.0, 1.0))
        }
    }
}

/// P(the procs satisfy the status part).
fn p_status(status: ProcGate, out: &InstanceOutcome) -> f64 {
    match status {
        ProcGate::Any => 1.0,
        ProcGate::None => p_no_proc(out),
        ProcGate::Some => 1.0 - p_no_proc(out),
    }
}

/// Whether the rolled tier satisfies the crit part (MC convenience for a `TierOutcome::Rolled`).
pub fn crit_matches(crit: CritOutcome, tier: &TierOutcome) -> bool {
    match (crit, tier) {
        (CritOutcome::Any, _) => true,
        (CritOutcome::None, TierOutcome::Rolled { k, .. }) => *k == 0,
        (CritOutcome::Exactly(x), TierOutcome::Rolled { k, .. }) => *k == u32::from(x),
        (CritOutcome::AtLeast(x), TierOutcome::Rolled { k, .. }) => *k >= u32::from(x),
        (_, TierOutcome::Expected { .. }) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ev::kernel::ProcMass;
    use crate::instance::InstanceKind;
    use crate::mechanics::vector_tests::{hws, outcome_ev, shot_rec};
    use wfd_model::{AttackIdx, N_DT, StatusType};

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn plain_hit_gate_of_overwhelming_attrition_in_mc() {
        // 04 §5.12 row (Laetum Overwhelming Attrition, its gated form): `{ crit = "none", status = "none" }`.
        let sh = shot_rec(AttackIdx(0), 0.0);
        let mut out = outcome_ev(
            &sh,
            InstanceKind::Direct,
            hws([0.0; N_DT], 0.0, 1.0),
            0.3,
            2.0,
            0.0,
            0.26,
            false,
        );
        let gate = |o: &InstanceOutcome| outcome_gate(CritOutcome::None, ProcGate::None, o);
        out.tier = TierOutcome::Rolled { k: 0, c: 1.0 };
        out.procs = ProcOutcome::Rolled([0; N_ST]);
        assert!(close(gate(&out), 1.0));
        out.tier = TierOutcome::Rolled { k: 1, c: 2.0 };
        assert!(close(gate(&out), 0.0));
        out.tier = TierOutcome::Rolled { k: 0, c: 1.0 };
        let mut n = [0u8; N_ST];
        n[StatusType::SLA.index()] = 1;
        out.procs = ProcOutcome::Rolled(n);
        assert!(close(gate(&out), 0.0));
        // The other parts.
        assert!(close(
            outcome_gate(CritOutcome::Any, ProcGate::Some, &out),
            1.0
        ));
        out.tier = TierOutcome::Rolled { k: 2, c: 3.0 };
        assert!(close(
            outcome_gate(CritOutcome::AtLeast(2), ProcGate::Any, &out),
            1.0
        ));
        assert!(close(
            outcome_gate(CritOutcome::Exactly(1), ProcGate::Any, &out),
            0.0
        ));
        assert!(crit_matches(CritOutcome::AtLeast(2), &out.tier));
        assert!(!crit_matches(CritOutcome::None, &out.tier));
    }

    #[test]
    fn plain_hit_gate_of_overwhelming_attrition_in_ev() {
        // CC 0.3: P(k = 0) = 0.7; SC 0.26 with every rolled proc delivered: P(no proc) = Γ(0) = 0.74; the gate's
        // weight is 0.7·0.74 = 0.518 (domain-model.md §11.1: P(k = 0)·P(instance applies no proc)).
        let sh = shot_rec(AttackIdx(0), 0.0);
        let mut out = outcome_ev(
            &sh,
            InstanceKind::Direct,
            hws([0.0; N_DT], 0.0, 1.0),
            0.3,
            2.0,
            0.0,
            0.26,
            false,
        );
        let mut m = ProcMass::default();
        m.mass[StatusType::SLA.index()] = 0.26;
        out.procs = ProcOutcome::Expected(m);
        assert!(close(
            outcome_gate(CritOutcome::None, ProcGate::None, &out),
            0.7 * 0.74
        ));
        assert!(close(
            outcome_gate(CritOutcome::AtLeast(1), ProcGate::Some, &out),
            0.3 * 0.26
        ));
        // Half the weight on an immune type: a rolled proc is delivered with 1/2, P(none) = 1 − 0.26·0.5.
        m.mass[StatusType::SLA.index()] = 0.13;
        out.procs = ProcOutcome::Expected(m);
        assert!(close(p_no_proc(&out), 1.0 - 0.13));
        // SC 1.5 (one certain rolled proc): never procless; a forced proc likewise.
        out.sc = 1.5;
        m.mass[StatusType::SLA.index()] = 1.5;
        out.procs = ProcOutcome::Expected(m);
        assert!(close(p_no_proc(&out), 0.0));
        out.sc = 0.0;
        m.mass = [0.0; N_ST];
        m.certain[StatusType::IMP.index()] = 1;
        out.procs = ProcOutcome::Expected(m);
        assert!(close(p_no_proc(&out), 0.0));
    }
}
