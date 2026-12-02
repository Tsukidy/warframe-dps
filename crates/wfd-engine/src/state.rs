//! State variables (domain-model.md §12.2): the quantities a dynamic term multiplies by. EV reads expectations over
//! their distributions (engine.md §7.1), MC reads live values (engine.md §8.1). Owner: T06 (the table and the
//! distribution helpers; T15a and T16 read them).

use smallvec::SmallVec;
use wfd_model::{CritOutcome, HitKind, InstanceFlags, LayerSet, ProcOutcome, StatusType};

/// One state variable (domain-model.md §12.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StateVar {
    /// n, the distinct-status count (T-05; 03 E-3.12, 08 E-8.10).
    Distinct,
    /// n_s, live stacks of a status (03 §6.3, external stacks included).
    Stacks(StatusType),
    /// 1{n_s ≥ 1}.
    Present(StatusType),
    /// The target is Frozen (03 §8.6).
    Frozen,
    /// Health fraction below the threshold (false in non-depleting views, live in the layered pass).
    HealthBelow(f64),
    /// M(c̄), the melee combo multiplier (07 §6; T-10 fixes it).
    ComboTier,
    /// The sniper combo multiplier (06 §7.2; T-12 fixes it).
    SniperCombo,
    /// Stacks of a class (b) conditional effect (04 E-4.8 / E-4.9); its condition id (index into
    /// `CompiledScenario.conditions`, `CondKind::Stacks`).
    CondStacks(u16),
    /// 1{n < k}: the distinct-status count below k (`TargetPred::DistinctBelow`, Spiteful Defilement n < 3; 08 E-8.9
    /// step 4a, a predicate on n itself). Addition, contract review ENG-12.
    DistinctBelow(u8),
    /// 1{n ≥ k} (`TargetPred::StatusCountAtLeast`; 08 E-8.9 step 4a). Addition, contract review ENG-12.
    DistinctAtLeast(u8),
    /// The on-state of a class (c)/(u) on/off process with u_e < 1 used nonlinearly (08 E-8.9 step 4c, A-12; Vauban
    /// passive, Mecha Empowered on the incapacitated or marked sub-condition): its condition id (`CondKind::Switch`).
    /// EV mixes the on and off branches (`PointState.switch_on`), MC reads the live switch. Addition, contract review
    /// ENG-12.
    Switch(u16),
    /// A `counter_bonus` counter; `StatKey` index of its `mech.<n>` slot.
    Counter(u16),
    /// (Mag − left)/Mag of the latest reload while it lasts (06 ReloadRec, `Per::ReloadedFraction`).
    ReloadedFraction,
    /// The shot is the first of its magazine (06 E-6.13).
    FirstShot,
    /// The shot is the last of its magazine (06 E-6.13).
    LastShot,
    /// 1 on an instance whose own rolls satisfy a hit-outcome gate (`Scope.hit.outcome`, domain-model.md §11.1
    /// `OutcomeFilter`, §12.2 "gated per instance"): EV weights the term by the branch probability (P(k = 0)·P(no proc
    /// of the instance) for `{ crit = "none", status = "none" }`), MC evaluates it after the instance's rolls; procs of
    /// extra hits do not count. Addition (CONTRACTS.md T06, review fixes).
    Outcome {
        /// Crit-tier part of the gate.
        crit: CritOutcome,
        /// Proc part of the gate.
        status: ProcOutcome,
    },
    /// 1 on an instance that carries every listed flag (`Scope.hit.flags`; 07 §7.5 `tennokai`, a heavy or heavy slam
    /// inside a Tennokai window, 07 E-7.17; contract review DC-6), 0 otherwise. Addition (CONTRACTS.md T06, review
    /// fixes).
    InstanceFlag(InstanceFlags),
    /// 1 on the pellets j ≥ 1 of a shot (`Scope.hit.pellet = extra_only`: the multishot-created pellets), 0 on pellet
    /// 0. Addition (CONTRACTS.md T06, review fixes).
    ExtraPellet,
    /// 1 on an instance whose kind is in the mask, 0 otherwise: bit i is the `HitKind` with index i
    /// ([`hit_kind_bit`]: direct 0, radial 1, DoT tick 2, extra hit 3). Emitted for a scope whose kinds exclude the
    /// attack's own instance kind but name DoT ticks or extra hits (`Scope.hit.kinds`). Addition (CONTRACTS.md T06,
    /// review fixes).
    HitKinds(u8),
    /// 1 while the instance is applied to a layer of the set (`Scope.layers` on a target other than a vulnerability:
    /// the per-layer pass of 05 E-5.25 knows the layer), 0 otherwise. Addition (CONTRACTS.md T06, review fixes).
    Layers(LayerSet),
    /// 1{M(c̄) ≥ n}: the `combo(n)` predicate (`TriggerId::Combo(n)`, Amanata Pressure), read from the combo model of
    /// the instance like [`StateVar::ComboTier`] (07 §6; T-10 fixes it). Addition (CONTRACTS.md T13, T06 request 3).
    ComboAtLeast(u8),
}

/// The bit of a hit kind in [`StateVar::HitKinds`].
pub fn hit_kind_bit(k: HitKind) -> u8 {
    match k {
        HitKind::Direct => 1,
        HitKind::Radial => 1 << 1,
        HitKind::DotTick => 1 << 2,
        HitKind::ExtraHit => 1 << 3,
    }
}

impl StateVar {
    /// Whether the variable is a 0/1 indicator (a predicate, a switch, a shot mark or an instance gate), so a
    /// coefficient on it can gate a `max` row (`stats::Coeff` on a `max` row). `CondStacks` is an indicator only for a
    /// single-stack condition, which the caller checks against the condition table.
    pub fn is_indicator(&self) -> bool {
        matches!(
            self,
            StateVar::Present(_)
                | StateVar::Frozen
                | StateVar::HealthBelow(_)
                | StateVar::DistinctBelow(_)
                | StateVar::DistinctAtLeast(_)
                | StateVar::Switch(_)
                | StateVar::FirstShot
                | StateVar::LastShot
                | StateVar::Outcome { .. }
                | StateVar::InstanceFlag(_)
                | StateVar::ExtraPellet
                | StateVar::HitKinds(_)
                | StateVar::Layers(_)
                | StateVar::ComboAtLeast(_)
        )
    }

    /// The canonical order of variables (`StateVarTable`): the variant in declaration order, then its payload (status
    /// index, threshold bits, condition id, slot, flag bits).
    pub fn canonical_key(&self) -> (u8, u64) {
        let crit = |c: &CritOutcome| -> u64 {
            match c {
                CritOutcome::Any => 0,
                CritOutcome::None => 1,
                CritOutcome::Exactly(k) => 0x100 | u64::from(*k),
                CritOutcome::AtLeast(k) => 0x200 | u64::from(*k),
            }
        };
        let proc_ = |p: &ProcOutcome| -> u64 {
            match p {
                ProcOutcome::Any => 0,
                ProcOutcome::None => 1,
                ProcOutcome::Some => 2,
            }
        };
        match self {
            StateVar::Distinct => (0, 0),
            StateVar::Stacks(s) => (1, s.index() as u64),
            StateVar::Present(s) => (2, s.index() as u64),
            StateVar::Frozen => (3, 0),
            StateVar::HealthBelow(x) => (4, x.to_bits()),
            StateVar::ComboTier => (5, 0),
            StateVar::SniperCombo => (6, 0),
            StateVar::CondStacks(id) => (7, u64::from(*id)),
            StateVar::DistinctBelow(k) => (8, u64::from(*k)),
            StateVar::DistinctAtLeast(k) => (9, u64::from(*k)),
            StateVar::Switch(id) => (10, u64::from(*id)),
            StateVar::Counter(slot) => (11, u64::from(*slot)),
            StateVar::ReloadedFraction => (12, 0),
            StateVar::FirstShot => (13, 0),
            StateVar::LastShot => (14, 0),
            StateVar::Outcome { crit: c, status } => (15, (crit(c) << 8) | proc_(status)),
            StateVar::InstanceFlag(f) => (16, u64::from(f.bits())),
            StateVar::ExtraPellet => (17, 0),
            StateVar::HitKinds(m) => (18, u64::from(*m)),
            StateVar::Layers(l) => (19, u64::from(l.bits())),
            StateVar::ComboAtLeast(n) => (20, u64::from(*n)),
        }
    }
}

/// The state variables that exist in one scenario (`CompiledScenario.state_vars`), in canonical order
/// ([`StateVar::canonical_key`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StateVarTable {
    /// The variables.
    pub vars: SmallVec<[StateVar; 8]>,
}

impl StateVarTable {
    /// Index of a variable, if the scenario has it.
    pub fn position(&self, v: StateVar) -> Option<usize> {
        self.vars.iter().position(|x| *x == v)
    }

    /// Adds a variable at its canonical position (no duplicates).
    pub fn insert(&mut self, v: StateVar) {
        if self.position(v).is_some() {
            return;
        }
        let key = v.canonical_key();
        let i = self
            .vars
            .iter()
            .position(|x| x.canonical_key() > key)
            .unwrap_or(self.vars.len());
        self.vars.insert(i, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_in_canonical_order() {
        let mut t = StateVarTable::default();
        for v in [
            StateVar::LastShot,
            StateVar::CondStacks(3),
            StateVar::Distinct,
            StateVar::CondStacks(1),
            StateVar::Distinct,
            StateVar::InstanceFlag(InstanceFlags::TENNOKAI),
        ] {
            t.insert(v);
        }
        assert_eq!(
            t.vars.as_slice(),
            &[
                StateVar::Distinct,
                StateVar::CondStacks(1),
                StateVar::CondStacks(3),
                StateVar::LastShot,
                StateVar::InstanceFlag(InstanceFlags::TENNOKAI),
            ]
        );
    }
}
