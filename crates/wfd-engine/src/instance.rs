//! Damage instances as the evaluators and the mechanics see them (contract review ENG-1, CONTRACTS.md "Contract review
//! fixes (engine)"): the identity of one instance of the schedule (08 §4.1 `Instance`, E-8.0), its outcome after its
//! own rolls (the crit tier, the delivered procs, the weapon side, the DoT seed base, the status chance, the class), the
//! damage instances a mechanic derives from it (extra hits E-14, Melee Duplicate copies 04 E-4.15, flat damage on proc,
//! Blast-detonation extra hits 04 E-4.13a) and the procs it applies in P4b (03 §7.1). The EV kernel
//! ([`crate::ev::kernel::point`]), both mechanic traits ([`crate::mechanics::MechanicEv`],
//! [`crate::mechanics::MechanicMc`]) and the MC simulator use these types, so the tasks that implement them (T14,
//! T15a, T16) exchange instances through one contract. Owner: T14 (changes through a CONTRACTS.md entry; T14's own
//! additions are listed in CONTRACTS.md "T14").
//!
//! # Who does what (the contract T15a and T16 build on)
//!
//! - **The evaluator** builds an [`InstanceOutcome`] per instance after the instance's own rolls of 02 4.8 (MC) or
//!   with its expected outcome (EV), calls every mechanic of the attack (`crate::mechanics::instances` builds them, in
//!   the order of `crate::mechanics::call_order`) once per instance, never once per view, then evaluates the enemy side
//!   of the instance and of every [`DerivedHit`] the mechanics emitted (MC: once per view of pass V, routed once in the
//!   layered passes; EV: jointly with the parent's state, 08 E-8.9 step 1), and applies the instance's own procs and
//!   the mechanics' [`ProcApply`]s in P4b (`crate::status::apply`).
//! - **A mechanic** never applies the enemy side and never changes the instance's own damage, except through the G
//!   factor `McSink.g_mult` (MC) and `MechanicEv::ev_tier_factor` (EV; 02 E-2.19). It rolls the procs of the derived
//!   instances it emits (ENG-R4), with the derived ids of 08 E-8.16. On a Melee Duplicate copy it draws with the
//!   `"dup/"` form of each of its ids (08 E-8.17; `crate::mechanics` `draw_id`).
//! - **`McSink.g_mult`** (MC): `random_multiplier` runs first (`crate::mechanics::call_order`), so every later
//!   mechanic that reads the instance's H_w or its DoT seed base applies `sink.g_mult` itself (extra hits, the
//!   duplicated extra hit of `repeat_hit`'s bug path, the procs of `proc_on_event` and `proc_after_ticks`); the
//!   derived hits and procs a mechanic emits are final. The simulator multiplies `g_mult` into the instance's own weapon
//!   side and the seeds of the instance's own procs only, never into `McSink.hits` or `McSink.procs` (a Melee Duplicate
//!   copy draws its own `random_multiplier`).
//! - **The Melee Duplicate copy** (04 E-4.15) is the one derived instance the evaluator evaluates as a full instance:
//!   E-8.18 processes it "as the next instance" of the shot, with its own crit roll, status roll, forced procs and CO
//!   count (the parent's procs and those of its extra hits counted), drawn with the `"dup/"` ids at the parent's
//!   anchor. The `repeat_hit` mechanic decides that the copy exists (its `"dup/…"` trigger draw, MC) or its weight
//!   (EV) and emits it as a [`DerivedHit`] of kind [`InstanceKind::Duplicate`] carrying the parent's weapon side at
//!   crit factor 1 (the template); the evaluator rolls or takes the expectation of the copy's own tier (independent of
//!   the parent's) and its own procs. A copy triggers no Melee Duplicate (no recursion, OQ-419).

use wfd_model::{AttackIdx, DamageVec, N_ST, StatusType};

use crate::enemy::InstanceClass;
use crate::ev::kernel::ProcMass;
use crate::mc::events::Anchor;
use crate::outputs::SourceKind;
use crate::resolve::{HitPart, TierDist, XhProc};
use crate::schedule::ShotRec;
use crate::status::{HitWeaponSide, ProcSnapshot};

/// Kinds of damage instances (08 §4.1 `Instance.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstanceKind {
    /// A pellet, a merged beam tick (CD-10), a melee hit or a non-radial child instance (08 E-8.0).
    Direct,
    /// A radial instance: an explosion, a slam or heavy slam, a radial child (02 E-2.10 radial branch; 07 §7.5).
    Radial,
    /// An extra hit (00 E-14; 04 §6), including the Blast-detonation extra hit of 04 E-4.13a.
    ExtraHit,
    /// A Melee Duplicate copy (04 E-4.15; 08 §4.2).
    Duplicate,
    /// One tick of a lingering child (06 E-6.25; 08 E-8.0).
    LingeringTick,
}

/// The identity of one damage instance of a schedule (08 §4.1, E-8.0): what the EV kernel evaluates at one point and
/// what the MC simulator processes in P4a.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instance<'s> {
    /// The kind.
    pub kind: InstanceKind,
    /// The anchor (a, i, j) of E-8.0 (derived instances: their parent's anchor, E-8.16). EV reads `j` for the
    /// sequential-pellet terms of 08 E-8.10; MC keys its draws by it.
    pub anchor: Anchor,
    /// The attack of the instance (a child or reload-triggered attack for their instances).
    pub attack: AttackIdx,
    /// The schedule record the instance belongs to (its shot or melee hit; a child instance: its parent shot), with
    /// the flags of 06 E-6.13 and 07 §7.5 and the melee hit record of 07 §8.2 (`ShotRec::melee`).
    pub shot: &'s ShotRec,
}

/// The crit outcome of an instance, as far as the evaluator knows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TierOutcome {
    /// MC: the rolled tier k (02 E-2.6, Critical Promotion included) and its crit factor c_k (00 E-12, 02 E-2.9 at
    /// the live Puncture and Cold stacks).
    Rolled {
        /// Tier k.
        k: u32,
        /// c_k.
        c: f64,
    },
    /// EV: the tier distribution of 02 E-2.7 (marginal over the Puncture stacks) and, per tier of `dist`, the
    /// conditional expectation of the crit factor `c[i] = E[c | k = dist.base + i]` over the PUN and COL groups (08
    /// E-8.9 step 3).
    Expected {
        /// The tier distribution.
        dist: TierDist,
        /// E[c | k = dist.base + i], i = 0, 1, 2.
        c: [f64; 3],
    },
}

/// The procs an instance delivers by its own rolls (02 §4.7, E-2.12-E-2.14, E-2.20), before any mechanic adds procs
/// (the triggered and event procs of E-2.15-E-2.17b are the mechanics': `proc_on_event`, `proc_after_ticks`).
// One evaluator fills each variant and both are read by reference; boxing the EV variant would cost a heap
// allocation per instance and the `Copy` bound (engine.md §13).
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProcOutcome {
    /// MC: procs of each status the instance carries (rolled, forced), applied in P4b. Immune types are dropped; an
    /// IMP on a ragdolled target is kept here, because it still counts as an Impact proc for Internal Bleeding,
    /// Hemorrhage and Magnetic Welt (02 E-2.13, E-2.15), and is dropped at application
    /// ([`crate::status::apply::ApplyCtx::rag_before`], RAG of σ_S: not inserted, not delivered). An instance with ς = 0
    /// (02 E-2.13) carries none.
    Rolled([u8; N_ST]),
    /// EV: the instance's expected procs (mass, presence, certain part; 08 E-8.2) in the branch the kernel evaluates
    /// (RAG of 02 E-2.13a; the kernel mixes the branches).
    Expected(ProcMass),
}

/// The outcome of one instance after its own rolls, which the mechanics react to (contract review ENG-1 (c)): the
/// crit tier (Melee Duplicate on k = 1, Devouring Attrition on k = 0, `counter_bonus.reset_on` tiers, `proc_on_event`
/// on crit), the delivered procs (`proc_on_event` on proc, `stack_present_statuses` on Knockdown or Lifted), the
/// weapon side (extra hits read H_w, 00 E-14), the part and the kind; T14 added the DoT seed base, the status chance,
/// the class and V_sd, which the procs a mechanic creates read (03 E-3.4, 02 E-2.11, 05 E-5.20, 03 §9.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InstanceOutcome<'s> {
    /// The instance.
    pub inst: Instance<'s>,
    /// The hit location's terms (02 E-2.10; the radial part for radial instances).
    pub part: HitPart,
    /// The weapon side of the instance at crit factor 1: `W_t(k) = c_k·w.w[t]` and `H_w = c_k·w.total` (00 E-12,
    /// E-14); F and Part as applied to the instance. With the instance's own `g_mult` of [`crate::mc::McSink`] not
    /// yet applied (MC). [`crate::status::extra_hit()`] expects the crit-scaled form, so a mechanic scales `w` and
    /// `total` by c_k (MC) before calling it, or calls it at c = 1 and marks the result `DerivedHit::crit_scaled`
    /// (EV; contract review ENG-R4).
    pub w: HitWeaponSide,
    /// The crit outcome.
    pub tier: TierOutcome,
    /// The delivered procs.
    pub procs: ProcOutcome,
    /// The DoT seed of a proc of this instance at crit factor 1: `Y·(1 + F)·G·b·Part_dot` (03 E-3.4 without c_k; Y with
    /// the attack's `co_dot_mode` and the instance's CO count, 04 E-4.7; G with the live G members the evaluator
    /// applied, without the mechanics' `McSink.g_mult`; b the merged beam count). A mechanic's proc of the instance has
    /// seed `seed·c·g_mult` (MC: c = c_k and the `sink.g_mult` of the earlier mechanics; EV: E[c] or the conditional
    /// factor of its branch). Addition of T14 (CONTRACTS.md "T14").
    pub seed: f64,
    /// SC_r of the instance (02 E-2.11 with the Tau stacks before the instance, the set-override when active; beams
    /// SC_tick = b·SC_r): Xata's Whisper's Void roll (04 E-4.14) and the rolled-proc generating function Γ of the
    /// `proc_on_event` triggers (02 E-2.15-E-2.17). EV: the value of the branch the kernel evaluates (Tau enumerated
    /// where Γ is nonlinear in it, 02 §4.9). Addition of T14.
    pub sc: f64,
    /// The instance's class for the enemy side (05 E-5.20, E-5.21); the derived instances inherit it (an extra hit
    /// with `ms_att` 1). Addition of T14.
    pub class: InstanceClass,
    /// V_sd,p of a proc this instance creates (03 §9.4): the build's `StatusResolved.dot_vuln` (1 + Σ v_j of the
    /// custom stat) plus the status-damage vulnerabilities live on the target (Burning Hate, Pageflight). Addition of
    /// T14.
    pub v_sd: f64,
}

impl InstanceOutcome<'_> {
    /// The crit factor of the instance: MC the rolled c_k; EV E[c] = Σ_i P(k = base + i)·E[c | k = base + i] (08 E-8.9
    /// step 3).
    pub fn mean_c(&self) -> f64 {
        match self.tier {
            TierOutcome::Rolled { c, .. } => c,
            TierOutcome::Expected { dist, c } => dist.p.iter().zip(c).map(|(p, c)| p * c).sum(),
        }
    }

    /// P(k = `k`): MC 1 or 0; EV from the tier distribution (02 E-2.7).
    pub fn p_tier(&self, k: u32) -> f64 {
        match self.tier {
            TierOutcome::Rolled { k: r, .. } => f64::from(u8::from(r == k)),
            TierOutcome::Expected { dist, .. } => k
                .checked_sub(dist.base)
                .and_then(|i| dist.p.get(i as usize))
                .copied()
                .unwrap_or(0.0),
        }
    }

    /// P(k ≥ `k`).
    pub fn p_tier_at_least(&self, k: u32) -> f64 {
        match self.tier {
            TierOutcome::Rolled { k: r, .. } => f64::from(u8::from(r >= k)),
            TierOutcome::Expected { dist, .. } => (0u32..)
                .zip(dist.p.iter())
                .filter(|(i, _)| dist.base + i >= k)
                .map(|(_, p)| p)
                .sum(),
        }
    }

    /// E[c | k = `k`] (EV) or the rolled c_k when the rolled tier is `k` (MC); 0 when the tier is impossible.
    pub fn c_at(&self, k: u32) -> f64 {
        match self.tier {
            TierOutcome::Rolled { k: r, c } => {
                if r == k {
                    c
                } else {
                    0.0
                }
            }
            TierOutcome::Expected { dist, c } => k
                .checked_sub(dist.base)
                .and_then(|i| c.get(i as usize))
                .copied()
                .unwrap_or(0.0),
        }
    }

    /// E[c·1{k ≥ `k`}] (02 E-2.8's C1 for k = 1): the crit-conditional mass of a quantity that exists only on those
    /// tiers.
    pub fn c_mass_at_least(&self, k: u32) -> f64 {
        match self.tier {
            TierOutcome::Rolled { k: r, c } => {
                if r >= k {
                    c
                } else {
                    0.0
                }
            }
            TierOutcome::Expected { dist, c } => (0u32..)
                .zip(dist.p.iter().zip(c))
                .filter(|(i, _)| dist.base + i >= k)
                .map(|(_, (p, c))| p * c)
                .sum(),
        }
    }
}

/// A damage instance a mechanic derives from the current instance (00 E-14 extra hits, 04 E-4.15 Melee Duplicate
/// copies, flat damage on proc, 04 E-4.13a Blast-detonation extra hits), on the weapon side only.
///
/// The mechanic never applies the enemy side itself: the evaluator applies 05 E-5.24 once per view of MC pass V (on
/// both `og_present` timelines, 08 §4.5), routes it once in the layered passes (05 E-5.25), or, in EV, takes its
/// expectation jointly with the parent's state as a term of the parent instance (08 E-8.9 step 1). So a mechanic is
/// called once per instance whatever the number of views, and its draws keep their E-8.16 ordinals (contract review
/// ENG-1 (b)).
///
/// The procs of a derived instance belong to the mechanic that emits it (contract review ENG-R4, pass 3): it rolls
/// them itself with the derived ids of 08 E-8.16 at the parent's anchor (`"xh/<source>/<name>"`, `"dup/<name>"`,
/// `"xd/<name>"`, which repeat the ids of 02 4.8 such as `"sc_count"`) and emits them as [`ProcApply`] in
/// `McSink.procs` (MC), or adds their expectation through `MechanicEv::ev_procs` into the event's `ProcMass` and its
/// DoTs into `EvAcc.dots` (EV). The evaluators never roll, add or apply procs from a `DerivedHit`: they evaluate its
/// damage only, so no proc is applied twice. The one exception is the Melee Duplicate copy ([`InstanceKind::Duplicate`],
/// module doc): E-8.18 processes it as the next instance of the shot, so the evaluator rolls (MC) or takes the
/// expectation of (EV) its own crit tier and procs, as for any instance; its `w` is the parent's weapon side at crit
/// factor 1 and `crit_scaled` is true, but the factor is the copy's own (independent) crit factor, never the parent's
/// (TV-08-28: "its own crit and CO count").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivedHit {
    /// Its breakdown source (08 §8.2).
    pub source: SourceKind,
    /// `ExtraHit` or `Duplicate` (a flat damage on proc is an `ExtraHit` of source `FlatOnProc`).
    pub kind: InstanceKind,
    /// Weapon-side damage per type. MC: final (the parent's `McSink.g_mult` already applied where the hit reads H_w),
    /// except a Duplicate copy: the parent's weapon side at crit factor 1, without the parent's g_mult, which the
    /// evaluator evaluates as an instance (its own crit factor and G). EV: at the parent's crit factor 1 when
    /// `crit_scaled` (the evaluator multiplies by the parent's c), else final.
    pub w: DamageVec,
    /// EV: the damage scales with the parent's crit factor (00 E-14: H_w = Σ_t W_t(k)); MC: always false.
    pub crit_scaled: bool,
    /// Existence weight: EV the probability that the instance exists (Melee Duplicate `p_dup·P(k = 1)`, 08 §4.2;
    /// TV-08-28; flat damage on proc: the expected procs that trigger it), MC 1.
    pub weight: f64,
    /// Its status behaviour (rolls the weapon's SC, a forced proc, or none; 04 §6). Informational (breakdown, traces,
    /// Explain): the emitting mechanic has already rolled or added these procs (type doc; ENG-R4).
    pub status: XhProc,
    /// Its class for the enemy side: inherited from the parent instance (05 E-5.20).
    pub class: InstanceClass,
    /// Its shield-gate factor g (05 E-5.25: 1 for extra hits and special instances). A Duplicate copy takes its
    /// parent's factor, which the mechanic does not know (`InstanceOutcome` carries none): `repeat_hit` emits 1 and the
    /// evaluator sets the copy's factor to its parent's.
    pub gate_factor: f64,
}

/// One application of a status in P4b of the current shot (03 §7.1), emitted by a mechanic (contract review ENG-1
/// (d)): the procs of an extra hit or a Melee Duplicate copy (rolled by the mechanic with its derived ids, see
/// [`DerivedHit`]), `proc_on_event`, `proc_after_ticks`, `stack_present_statuses`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProcApply {
    /// The status.
    pub status: StatusType,
    /// The anchor of the instance that made it (E-8.16: derived draws of its tick groups and fuses).
    pub anchor: Anchor,
    /// The attack whose proc applies it (`StackEntry.source`, 08 §6.2).
    pub source: AttackIdx,
    /// Stacks applied (1; N of 04 E-4.20 for `stack_present_statuses`).
    pub stacks: u8,
    /// Its duration D_s (s, before the grid of 08 E-8.0a): 03 E-3.1 with the source's SD, SD_s and an extra hit's
    /// `status_duration_add`.
    pub duration: f64,
    /// The snapshotted weapon-side terms of a damaging status (SLA, TOX, ELE, GAS DoTs, HEA pool, BLA fuse; 00 E-13,
    /// CD-05), with `plus_one` false for the forced proc of an extra hit (00 E-14) and Primary Debilitate (03 §9.8);
    /// `None` for the other statuses.
    pub snap: Option<ProcSnapshot>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_contract_types_are_copy() {
        fn assert_copy<T: Copy + Send + Sync>() {}
        assert_copy::<Instance<'static>>();
        assert_copy::<InstanceOutcome<'static>>();
        assert_copy::<DerivedHit>();
        assert_copy::<ProcApply>();
    }
}
