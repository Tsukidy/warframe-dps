//! The distinct-status count n (03 §14, E-3.12): what is present on the target (CD-04), the external statuses (T-06,
//! T-43), the sequential count of the CO family inside one shot (σ_S^{<j}: n_j and n_COL,j, 04 E-4.1, E-4.2), and
//! the T-05 count modes `expected`, `weapon_types` (D-056) and `manual`. The MC forms read the run state; the EV
//! expectation of E-8.10 is T15a's. Owner: T14.

use wfd_model::{CoCountMode, N_ST, StatusSet, StatusType};

use crate::mc::state::{McState, SingleStatus};
use crate::resolve::ResolvedAttack;
use crate::spec_constants::COLD_FREEZE_STACKS;
use crate::status::rules::CAP_UNBOUNDED;

/// The single-instance slot of `s` in `McState.single` (VOI, KND, LIF, MIC; 03 §8.7-§8.9).
pub fn single_slot(s: StatusType) -> Option<SingleStatus> {
    match s {
        StatusType::VOI => Some(SingleStatus::Voi),
        StatusType::KND => Some(SingleStatus::Knd),
        StatusType::LIF => Some(SingleStatus::Lif),
        StatusType::MIC => Some(SingleStatus::Mic),
        _ => None,
    }
}

/// `present(s, σ)` of 03 E-3.12 on the run state: SLA, TOX, ELE, GAS with ≥ 1 live instance; HEA with a live
/// episode; BLA with ≥ 1 live fuse; COL with n_COL ≥ 1 or Frozen; the other stacking statuses with ≥ 1 live stack;
/// VOI, KND, LIF live; MIC once applied; every status also while N_ext,s ≥ 1 (T-43, T-06).
pub fn present(st: &McState, s: StatusType) -> bool {
    let i = s.index();
    if st.external[i] > 0 {
        return true;
    }
    if let Some(k) = single_slot(s) {
        return st.single[k as usize].is_some();
    }
    match s {
        StatusType::HEA => st.heat.live,
        StatusType::BLA => !st.blast_fuses.is_empty(),
        StatusType::COL => !st.stacks[i].is_empty() || st.frozen_until.is_some(),
        _ => !st.stacks[i].is_empty(),
    }
}

/// n(σ) of 03 E-3.12: the number of present status types (KND and LIF exclusive, so n ≤ 17).
pub fn count(st: &McState) -> u8 {
    StatusType::ALL.iter().filter(|s| present(st, **s)).count() as u8
}

/// The presence set of the run state (03 E-3.12).
pub fn present_set(st: &McState) -> StatusSet {
    let mut out = StatusSet::empty();
    for s in StatusType::ALL {
        if present(st, *s) {
            out |= StatusSet::of(*s);
        }
    }
    out
}

/// n_s of 03 §6.3 on the run state: live stacks, live DoT instances, Heat pool procs or live fuses, plus the external
/// stacks; the single-instance statuses count 0 or 1. Frozen reads 10 for COL only through [`n_col_reported`].
pub fn stacks(st: &McState, s: StatusType) -> u8 {
    let i = s.index();
    let own = if let Some(k) = single_slot(s) {
        usize::from(st.single[k as usize].is_some())
    } else {
        match s {
            StatusType::HEA => st.heat.pool.len(),
            StatusType::BLA => st.blast_fuses.len(),
            _ => st.stacks[i].len(),
        }
    };
    u8::try_from(own)
        .unwrap_or(u8::MAX)
        .saturating_add(st.external[i])
}

/// The live stack counts of every status (the `TargetStateView.stacks` an instance sees, 05 E-12).
pub fn stack_counts(st: &McState) -> [u8; N_ST] {
    let mut out = [0u8; N_ST];
    for s in StatusType::ALL {
        out[s.index()] = stacks(st, *s);
    }
    out
}

/// n_COL as the CO family reads it (03 E-3.11, E-3.12): 10 while Frozen (Decision, UNVERIFIED, OQ-305), else the live
/// count.
pub fn n_col_reported(st: &McState) -> u8 {
    if st.frozen_until.is_some() {
        COLD_FREEZE_STACKS
    } else {
        stacks(st, StatusType::COL)
    }
}

/// The CO-family reads of the instances of one shot S (03 E-3.12, §7.1 P4a; 04 E-4.1, E-4.2): σ_S^{<j} = σ_S with the
/// procs of instances 0 … j−1 of S applied for the counts only, with the presence rules of 03 (discards of immune
/// types and of nullified procs add nothing, §5.1, §6.2, §6.4; an Impact proc on a target ragdolled in σ_S is
/// discarded, 02 E-2.13; a Cold proc on a Frozen target is discarded; the 10th Cold stack freezes, n_COL then reads 10;
/// a Blast detonation clears the own BLA stacks, the external ones stay, §6.3; KND and LIF remove each other, and a LIF
/// proc on a Lifted target ends Lifted without a LIF stack, §8.9). The same rules as [`crate::status::apply::apply_one`].
/// No debuff takes effect on damage: every debuff function reads σ_S.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeqCount {
    /// Present statuses.
    pub present: StatusSet,
    /// n_COL (10 while Frozen).
    pub n_col: u8,
    /// Frozen.
    pub frozen: bool,
    /// Live Blast stacks.
    pub n_bla: u8,
    /// cap_COL (10 unless overguard or a boss cap lowers it; only cap 10 freezes).
    pub cap_col: u8,
    /// cap_BLA (10; 4 on capped enemies and bosses).
    pub cap_bla: u8,
    /// The target cannot freeze (`no_freeze`).
    pub no_freeze: bool,
    /// Immunities.
    pub immune: StatusSet,
    /// External Blast stacks N_ext,BLA (03 §6.3): they stay through a detonation.
    pub n_ext_bla: u8,
    /// RAG in σ_S (03 E-3.13): Impact procs of the shot are discarded (02 E-2.13).
    pub rag: bool,
}

impl SeqCount {
    /// σ_S of the shot (the state after P1-P3 at its time).
    pub fn of(st: &McState, caps: &[u8; N_ST], immune: StatusSet, no_freeze: bool) -> Self {
        SeqCount {
            present: present_set(st),
            n_col: n_col_reported(st),
            frozen: st.frozen_until.is_some(),
            n_bla: stacks(st, StatusType::BLA),
            cap_col: caps[StatusType::COL.index()],
            cap_bla: caps[StatusType::BLA.index()],
            no_freeze,
            immune,
            n_ext_bla: st.external[StatusType::BLA.index()],
            rag: st.ragdoll_until.is_some(),
        }
    }

    /// n_j: the distinct count instance j reads.
    pub fn n(&self) -> u8 {
        self.present.bits().count_ones() as u8
    }

    /// Adds the delivered procs of one instance (`count` procs of `s`; `nullified` for a proc whose SD_p ≤ −1, which
    /// adds nothing except Blast's immediate host hit, 03 §5.1).
    pub fn add(&mut self, s: StatusType, count: u8, nullified: bool) {
        if count == 0
            || self.immune.has(s)
            || (nullified && s != StatusType::BLA)
            || (s == StatusType::IMP && self.rag)
        {
            return;
        }
        match s {
            StatusType::COL => {
                if self.frozen {
                    return; // discarded (03 §6.4)
                }
                let cap = if self.cap_col == CAP_UNBOUNDED {
                    u8::MAX
                } else {
                    self.cap_col
                };
                self.n_col = self.n_col.saturating_add(count).min(cap);
                self.present |= StatusSet::COL;
                if self.n_col >= COLD_FREEZE_STACKS
                    && self.cap_col == COLD_FREEZE_STACKS
                    && !self.no_freeze
                {
                    self.frozen = true;
                    self.n_col = COLD_FREEZE_STACKS;
                }
            }
            StatusType::BLA => {
                if nullified {
                    return; // the host hit lands at once, no stack (03 §5.1)
                }
                for _ in 0..count {
                    self.n_bla = self.n_bla.saturating_add(1);
                    self.present |= StatusSet::BLA;
                    if self.cap_bla != CAP_UNBOUNDED && self.n_bla >= self.cap_bla {
                        // 03 E-3.9, §6.3: the own stacks detonate; the external ones stay.
                        self.n_bla = self.n_ext_bla;
                        if self.n_ext_bla == 0 {
                            self.present.remove(StatusSet::BLA);
                        }
                    }
                }
            }
            StatusType::KND => {
                self.present.remove(StatusSet::LIF);
                self.present |= StatusSet::KND;
            }
            StatusType::LIF => {
                for _ in 0..count {
                    if self.present.has(StatusType::LIF) {
                        // 03 §8.9: a LIF proc on a Lifted target ends Lifted (and ragdolls); no LIF stack results.
                        self.present.remove(StatusSet::LIF);
                    } else {
                        self.present.remove(StatusSet::KND);
                        self.present |= StatusSet::LIF;
                    }
                }
            }
            _ => self.present |= StatusSet::of(s),
        }
    }
}

/// The `weapon_types` count of T-05 (00 §6.1, D-056): the nonzero damage types of the attack after combination (the
/// quantized composition), +1 when T-06 (external Viral) is on and the attack has no Viral.
pub fn weapon_types(ra: &ResolvedAttack, external_viral: bool) -> u8 {
    let n = ra.ratio_q.iter().filter(|q| **q != 0.0).count() as u8;
    let vir = ra.ratio_q[wfd_model::DamageType::VIR.index()] != 0.0;
    n + u8::from(external_viral && !vir)
}

/// n for the CO family under T-05 (00 §6.1; 04 E-4.1): `expected` reads the target state (`live`, the live or
/// sequential count in MC), `weapon_types` the static count of [`weapon_types`], `manual` the user's N.
pub fn co_count(mode: CoCountMode, manual: u8, types: u8, live: u8) -> u8 {
    match mode {
        CoCountMode::Expected => live,
        CoCountMode::WeaponTypes => types,
        CoCountMode::Manual => manual,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::state::{SingleState, StackEntry};
    use wfd_model::AttackIdx;

    fn entry(t: i64, seq: u64) -> StackEntry {
        StackEntry {
            t_apply_us: t,
            t_expire_us: t + 6_000_000,
            source: AttackIdx(0),
            seq,
            dot: None,
        }
    }

    fn caps() -> [u8; N_ST] {
        let mut c = [10u8; N_ST];
        for s in [
            StatusType::SLA,
            StatusType::HEA,
            StatusType::ELE,
            StatusType::TOX,
        ] {
            c[s.index()] = CAP_UNBOUNDED;
        }
        c[StatusType::IMP.index()] = 5;
        c[StatusType::PUN.index()] = 5;
        c
    }

    #[test]
    fn tv_03_26_sequential_count_with_exclusivity_and_discards() {
        // TV-03-26: immune to RAD; σ_S holds Lifted and 2 Viral (n = 2); pellet 0 forced KND and COR; pellet 1 forced
        // RAD (discarded): n_0 = 2, n_1 = 3 (KND removes LIF), n_2 = 3.
        let mut st = McState::default();
        st.single[SingleStatus::Lif as usize] = Some(SingleState {
            t_apply_us: 0,
            until_us: 5_000_000,
            seq: 0,
        });
        st.stacks[StatusType::VIR.index()] = vec![entry(0, 1), entry(0, 2)];
        assert_eq!(count(&st), 2);
        let mut seq = SeqCount::of(&st, &caps(), StatusSet::RAD, false);
        let n0 = seq.n();
        seq.add(StatusType::KND, 1, false);
        seq.add(StatusType::COR, 1, false);
        let n1 = seq.n();
        seq.add(StatusType::RAD, 1, false);
        let n2 = seq.n();
        assert_eq!((n0, n1, n2), (2, 3, 3));
    }

    #[test]
    fn tv_03_39_sequential_cold_count_against_cold_cd() {
        // TV-03-39: σ_S 8 Cold stacks; three pellets with one Cold proc each: n_COL,j = 8, 9, 10 (Frozen in σ^{<2}),
        // Shiver 0.45·n_COL = 3.60, 4.05, 4.50, n_j = 1; cold_cd(σ_S) = cold_cd(8) = 0.45 for every pellet. Fresh
        // target: Shiver 0, 0.45, 0.90, cold_cd 0.
        let shiver = 0.45;
        for (pre, want, cd) in [
            (8usize, [3.60, 4.05, 4.50], 0.45),
            (0, [0.0, 0.45, 0.90], 0.0),
        ] {
            let mut st = McState::default();
            st.stacks[StatusType::COL.index()] = (0..pre).map(|k| entry(0, k as u64)).collect();
            let cold_cd = crate::status::rules::cold_cd(stacks(&st, StatusType::COL), false);
            assert!((cold_cd - cd).abs() < 1e-12);
            let mut seq = SeqCount::of(&st, &caps(), StatusSet::empty(), false);
            for w in want {
                assert!((shiver * f64::from(seq.n_col) - w).abs() < 1e-12);
                if pre > 0 {
                    assert_eq!(seq.n(), 1);
                }
                seq.add(StatusType::COL, 1, false);
            }
            if pre == 8 {
                assert!(seq.frozen);
            }
        }
    }

    #[test]
    fn sequential_count_mirrors_apply_one() {
        // 03 §8.9: a LIF proc on a target already Lifted (in σ_S or by an earlier pellet) ends Lifted, no LIF stack.
        let mut st = McState::default();
        st.single[SingleStatus::Lif as usize] = Some(SingleState {
            t_apply_us: 0,
            until_us: 5_000_000,
            seq: 0,
        });
        let mut seq = SeqCount::of(&st, &caps(), StatusSet::empty(), false);
        assert_eq!(seq.n(), 1);
        seq.add(StatusType::LIF, 1, false);
        assert_eq!(seq.n(), 0);
        seq.add(StatusType::LIF, 1, false);
        assert!(seq.present.has(StatusType::LIF));
        // 03 §6.3: a detonation keeps the external Blast stacks (cap 4: 2 external + 2 own).
        let mut st = McState::default();
        st.external[StatusType::BLA.index()] = 2;
        let mut c = caps();
        c[StatusType::BLA.index()] = 4;
        let mut seq = SeqCount::of(&st, &c, StatusSet::empty(), false);
        assert_eq!(seq.n_bla, 2);
        seq.add(StatusType::BLA, 2, false);
        assert_eq!(seq.n_bla, 2);
        assert!(seq.present.has(StatusType::BLA));
        // 02 E-2.13: an Impact proc on a target ragdolled in σ_S is not delivered.
        let st = McState {
            ragdoll_until: Some(3_000_000),
            ..McState::default()
        };
        let mut seq = SeqCount::of(&st, &caps(), StatusSet::empty(), false);
        seq.add(StatusType::IMP, 1, false);
        assert_eq!(seq.n(), 0);
    }

    #[test]
    fn tv_03_25_negative_duration_adds_nothing() {
        // TV-03-25 (a): SD −1.0, pellet 0 applies SLA and BLA: SLA nullified, BLA's host hit lands at once without a
        // stack; pellet 1's n_1 = 0.
        let st = McState::default();
        let mut seq = SeqCount::of(&st, &caps(), StatusSet::empty(), false);
        seq.add(StatusType::SLA, 1, true);
        seq.add(StatusType::BLA, 1, true);
        assert_eq!(seq.n(), 0);
    }

    #[test]
    fn present_follows_e_3_12() {
        let mut st = McState::default();
        assert_eq!(count(&st), 0);
        st.external[StatusType::VIR.index()] = 2;
        st.frozen_until = Some(10);
        st.heat.live = true;
        st.single[SingleStatus::Mic as usize] = Some(SingleState {
            t_apply_us: 0,
            until_us: i64::MAX,
            seq: 0,
        });
        assert_eq!(count(&st), 4);
        assert_eq!(n_col_reported(&st), 10);
        assert_eq!(stacks(&st, StatusType::VIR), 2);
        assert_eq!(co_count(CoCountMode::Manual, 7, 3, 1), 7);
        assert_eq!(co_count(CoCountMode::WeaponTypes, 7, 3, 1), 3);
        assert_eq!(co_count(CoCountMode::Expected, 7, 3, 1), 1);
    }
}
