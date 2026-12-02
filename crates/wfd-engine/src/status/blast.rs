//! Blast (03 §11, E-3.9): fuses of 1.5·(1 + SD) s, `max(1, 0.3·H)` per stack at expiry or at detonation (10 stacks, 4
//! on bosses and status-capped enemies), no "+1", no elemental scaling, faction twice. The functions act on the run
//! state's fuse list ([`BlastFuse`], 08 §6.2, T16's type); the simulator calls them in P4b (insertion, detonation) and
//! P2 (expiry). The EV side of Blast is 08's (A-9). Owner: T14.

use wfd_model::{CompatFlags, StatusType};

use crate::StageCtx;
use crate::mc::state::BlastFuse;
use crate::spec_constants::{BLAST_HIT_MIN, BLAST_RADIAL_FACTOR};
use crate::status::dot::ProcSnapshot;
use crate::status::rules::{CAP_UNBOUNDED, k_dot};

/// 03 E-3.9: the stack value `H_p = S_p·(1 + F_i)·(1 + A_sd,i + A_sd,BLA,i)·V_sd,p` of a Blast proc (S_p of E-3.4
/// with c_k and Part_dot inside; `snap.f_tick` = F_i).
pub fn stack_value(snap: &ProcSnapshot) -> f64 {
    snap.seed * (1.0 + snap.f_tick) * (1.0 + snap.a_sd + snap.a_sd_type) * snap.v_sd
}

/// 03 E-3.9: the host hit `H_det = max(1, 0.3·H_p)` on the weapon side (0.3 = K_BLA of the bundle), then × M_tick(τ);
/// E-12 with type BLA follows (the `max(1, ·)` on the weapon side and at detonation is a Decision, UNVERIFIED,
/// OQ-306). Read by 04 E-4.13a (Xata's Whisper on a detonation).
pub fn host_hit(ctx: &StageCtx, h_p: f64, m_tick: f64) -> f64 {
    (k_dot(ctx, StatusType::BLA) * h_p).max(BLAST_HIT_MIN) * m_tick
}

/// The outcome of inserting one Blast stack (03 §6.2, E-3.9).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlastInsert {
    /// The stack count reached the cap: the live own stacks (the new one included) detonated, in stack order; each
    /// gives the host one hit [`host_hit`] (Decision per the Blast page, D-306, UNVERIFIED) and is removed.
    pub detonated: Vec<BlastFuse>,
    /// The radial instance to other enemies `3·Σ_q H_q` (multi-target, not evaluated; reported for traces).
    pub others: f64,
}

/// 03 §6.2, E-3.9: inserts the fuse `f` (P4b) into the live fuses; when the stack count (own plus `n_ext` external
/// stacks, 03 §6.3) reaches `cap` (10; 4 on status-capped enemies and bosses), every live own stack detonates: the
/// host takes one [`host_hit`] per own stack in stack order and the external stacks stay (OQ-336). Compat D-034:
/// unlimited stacks and no detonation (JS L5571, L11291-11361).
pub fn insert(
    ctx: &StageCtx,
    fuses: &mut Vec<BlastFuse>,
    f: BlastFuse,
    cap: u8,
    n_ext: u8,
) -> BlastInsert {
    fuses.push(f);
    ctx.trace.touch_row("D-034");
    if ctx.compat.contains(CompatFlags::D034_BLAST) || cap == CAP_UNBOUNDED {
        return BlastInsert::default();
    }
    let n = fuses.len() + usize::from(n_ext);
    if n < usize::from(cap) {
        return BlastInsert::default();
    }
    ctx.trace.touch_row("D-306");
    let detonated: Vec<BlastFuse> = std::mem::take(fuses);
    let others = BLAST_RADIAL_FACTOR * detonated.iter().map(|q| stack_value(&q.snap)).sum::<f64>();
    BlastInsert { detonated, others }
}

/// 03 E-3.9 expiry (P2 at the fuse's expiry): removes the fuse with application number `seq` and returns it (its
/// host hit is [`host_hit`] of its [`stack_value`]); `None` when it was detonated earlier.
pub fn expire(fuses: &mut Vec<BlastFuse>, seq: u64) -> Option<BlastFuse> {
    let i = fuses.iter().position(|q| q.seq == seq)?;
    Some(fuses.remove(i))
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the floor of 1 (E-3.9) is returned exactly
mod tests {
    use super::*;
    use crate::mc::events::Anchor;
    use crate::test_support::mini_rules;
    use wfd_model::AttackIdx;

    fn snap(seed: f64, f: f64) -> ProcSnapshot {
        ProcSnapshot {
            seed,
            elem_dot: 0.0,
            f_tick: f,
            a_sd: 0.0,
            a_sd_type: 0.0,
            v_sd: 1.0,
            m_og: 1.0,
            t_proc: 0.0,
            ticks: 0,
            mbd: 0.0,
            plus_one: false,
        }
    }

    fn fuse(seq: u64, s: ProcSnapshot) -> BlastFuse {
        BlastFuse {
            seq,
            snap: s,
            t_expire_us: 1_500_000,
            source: AttackIdx(0),
            anchor: Anchor::default(),
        }
    }

    #[test]
    fn tv_03_12_blast_values_and_detonation() {
        // TV-03-12: Y 100, F 0.55, k 0: S = 155, H = 240.25, hit 72.075; ten stacks: host 10 × 72.075 = 720.75, others
        // 3 × 2402.5 = 7207.5; capped (4): 288.3, others 2883; k = 1 with Q(2.0): S 310.075721, H 480.617367, hit
        // 144.185210.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let s0 = snap(100.0 * 1.55, 0.55);
        assert!((stack_value(&s0) - 240.25).abs() < 1e-9);
        assert!((host_hit(&ctx, stack_value(&s0), 1.0) - 72.075).abs() < 1e-9);
        for (cap, host, others) in [(10u8, 720.75, 7207.5), (4, 288.3, 2883.0)] {
            let mut fuses = Vec::new();
            let mut last = BlastInsert::default();
            for i in 0..u64::from(cap) {
                last = insert(&ctx, &mut fuses, fuse(i, s0), cap, 0);
            }
            let total: f64 = last
                .detonated
                .iter()
                .map(|q| host_hit(&ctx, stack_value(&q.snap), 1.0))
                .sum();
            assert_eq!(last.detonated.len(), usize::from(cap));
            assert!((total - host).abs() < 1e-9 && (last.others - others).abs() < 1e-9);
            assert!(fuses.is_empty());
        }
        let s1 = snap(155.0 * 2.000_488_519_668_579, 0.55);
        assert!((s1.seed - 310.075721).abs() < 5e-7);
        assert!((stack_value(&s1) - 480.617367).abs() < 5e-7);
        assert!((host_hit(&ctx, stack_value(&s1), 1.0) - 144.185210).abs() < 5e-7);
        // Compat D-034: no detonation, unlimited stacks (the Calculation-page and inspiration readings give the host
        // nothing at the 10th stack).
        let compat = StageCtx::new(&rules, CompatFlags::D034_BLAST);
        let mut fuses = Vec::new();
        for i in 0..10 {
            assert!(
                insert(&compat, &mut fuses, fuse(i, s0), 10, 0)
                    .detonated
                    .is_empty()
            );
        }
        assert_eq!(fuses.len(), 10);
    }

    #[test]
    fn tv_03_23_procs_crossing_the_cap_in_one_shot() {
        // TV-03-23: H = 100 (H_det 30); eight stacks, then a three-pellet shot: the 10th detonates (10 × 30), the 11th
        // becomes a new stack that expires with 30: host total 330.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let s = snap(100.0, 0.0);
        let mut fuses = Vec::new();
        let mut host = 0.0;
        for i in 0..11u64 {
            let out = insert(&ctx, &mut fuses, fuse(i, s), 10, 0);
            host += out
                .detonated
                .iter()
                .map(|q| host_hit(&ctx, stack_value(&q.snap), 1.0))
                .sum::<f64>();
        }
        assert_eq!(fuses.len(), 1);
        assert!((host_hit(&ctx, 100.0, 1.0) - 30.0).abs() < 1e-12);
        let last = expire(&mut fuses, 10).expect("the 11th stack");
        host += host_hit(&ctx, stack_value(&last.snap), 1.0);
        assert!((host - 330.0).abs() < 1e-9);
        assert!(expire(&mut fuses, 3).is_none());
        // A tiny stack still deals 1 (03 E-3.9 floor).
        assert_eq!(host_hit(&ctx, 0.5, 1.0), 1.0);
    }
}
