//! The `counter_bonus` mechanic kind: 04 §5.4, §5.12 and 07 §7.5 (Secondary Enervate, Melee Animosity, Power Throw,
//! Hata-Satya; `unbounded` counters of ruling C-4). The bonus itself is a `Coeff` on `StateVar::Counter(mech)` (L1,
//! domain-model.md §12.2): the evaluators read the counter `McState.counters[n]` (MC) or `PointState.counters[n]` (EV)
//! when they evaluate an instance. This kind keeps the counter:
//!
//! - **input and throw counters** (`per_event` = input, any input, throw: Melee Animosity, Power Throw) are
//!   deterministic in the melee schedule, which carries them on its hit records (07 §7.5: `MeleeHit.n_anim`,
//!   `MeleeHit.n_thr`); [`schedule_count`] reads them for both evaluators.
//! - **hit counters** (`per_event = hit`: Secondary Enervate, Hata-Satya) follow 04 E-4.21 in MC: every pellet of a hit
//!   unit uses the count h before the unit, then h ← h + 1; a unit with a pellet of tier ≥ k counts one reset event;
//!   after `reset_after` of them (or at a reload with `reset_on = reload`) the counter returns to 0. Extra hits are hit
//!   units of their own (04 §4.1, EC-04-45). The increment of a unit is committed when the next unit starts
//!   ([`MechanicMc::mc_before`]), so every instance of a unit reads h before it. EV: the renewal-reward mean of E-4.21
//!   ([`enervate_mean`]); the expected path of other hit counters is the window walk's (08).
//!
//! - **`reset_on = heavy | other_input` on a hit counter** (no catalogue member: an R-2 construct of
//!   work-breakdown.md §2; Melee Animosity and Power Throw are input and throw counters, whose resets the schedule's
//!   n_anim and n_thr already carry, 07 §7.5): at the first hit unit of a melee record whose instance kind differs
//!   from the last record's, the counter returns to 0 when the last record was a heavy (`heavy`: the heavy that read
//!   the count consumed it, as Melee Animosity's "consumed by the next heavy", 04 §5.12) or whenever the kind changed
//!   (`other_input`: Power Throw's "reset by another input", 04 §3.4) ([`input_reset`]; Decision, UNVERIFIED).
//!   Consecutive heavies share one count.
//!
//! The per-rank rules `max_rank` and `reset_after_rank` are read at the pick's rank (`MechInst::rank`, filled at L1;
//! [`ranked`]; request R-T14-2, added by T16: CONTRACTS.md "T16"). Owner: T14.

use smallvec::SmallVec;
use wfd_model::{CounterBonusParams, CounterEvent, CounterReset, HitUnit, Mechanic, View};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, PointState, ProcMass, is_weapon_hit,
};
use crate::EvalCtx;
use crate::instance::{InstanceKind, TierOutcome};
use crate::resolve::ResolvedAttack;
use crate::schedule::{MeleeKind, ShotFlags, ShotRec};

/// The `counter_bonus` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CounterBonus;

fn params(inst: &MechInst) -> Option<&CounterBonusParams> {
    match &inst.mechanic {
        Mechanic::CounterBonus(p) => Some(p),
        _ => None,
    }
}

/// The parameters at the pick's rank (09 E-9.13, X-RANK; request R-T14-2, `MechInst::rank` filled at L1 by T16):
/// `max` from `max_rank` (rounded, as the L1 coefficient of `compile/lower.rs` does) and `reset_after` from
/// `reset_after_rank` (rounded) at rank r of R; unchanged without a rank or without per-rank rules (the maximum-rank
/// values).
pub fn ranked(
    p: &CounterBonusParams,
    rank: Option<(u8, u8)>,
) -> std::borrow::Cow<'_, CounterBonusParams> {
    let Some((r, max_r)) = rank else {
        return std::borrow::Cow::Borrowed(p);
    };
    if p.max_rank.is_none() && p.reset_after_rank.is_none() {
        return std::borrow::Cow::Borrowed(p);
    }
    let mut q = p.clone();
    if let Some(c) = &p.max_rank {
        q.max = c.value(f64::from(p.max), r, max_r).round().max(0.0) as u16;
    }
    if let (Some(c), Some(x)) = (&p.reset_after_rank, p.reset_after) {
        q.reset_after = Some(c.value(f64::from(x), r, max_r).round().max(1.0) as u16);
    }
    q.max_rank = None;
    q.reset_after_rank = None;
    std::borrow::Cow::Owned(q)
}

/// The counter's cap: `max` (at the pick's rank, [`ranked`]), none with `unbounded`.
fn cap(p: &CounterBonusParams) -> f64 {
    if p.unbounded {
        f64::INFINITY
    } else {
        f64::from(p.max)
    }
}

/// The count an input or throw counter has at the schedule record `shot` (07 §7.5: n_anim for input counters on the
/// heavies and `anim_read` instances that read them, n_thr for throw counters), capped at `max` at the pick's rank
/// `rank` (`MechInst::rank`, [`ranked`]: both evaluators read the cap of the rank, R-T14-2); `None` for a hit counter
/// or a record without melee fields.
pub fn schedule_count(
    p: &CounterBonusParams,
    rank: Option<(u8, u8)>,
    shot: &ShotRec,
) -> Option<f64> {
    let p = &*ranked(p, rank);
    let m = shot.melee?;
    let n = match p.per_event {
        CounterEvent::Input(_) | CounterEvent::AnyInput => f64::from(m.n_anim),
        CounterEvent::Throw => f64::from(m.n_thr),
        CounterEvent::Hit => return None,
    };
    Some(n.min(cap(p)))
}

/// `reset_on = heavy | other_input` of a hit counter (module doc): whether a melee record of kind `now` after a record
/// of kind `last` resets the counter. Records of the same kind never reset it.
pub fn input_reset(
    reset_on: Option<CounterReset>,
    last: Option<MeleeKind>,
    now: MeleeKind,
) -> bool {
    let Some(last) = last else {
        return false;
    };
    if last == now {
        return false;
    }
    match reset_on {
        Some(CounterReset::Heavy) => last == MeleeKind::Heavy,
        Some(CounterReset::OtherInput) => true,
        _ => false,
    }
}

/// The hit unit of an instance (04 §4.1 `hit_unit`): (attack, shot index, discriminator): one per pellet or instance
/// (j), one per shot, one per melee input.
fn unit(p: &CounterBonusParams, out: &InstanceOutcome) -> (u16, u32, u16) {
    let a = out.inst.anchor;
    match p.hit_unit {
        HitUnit::Shot => (a.a, a.i, u16::MAX),
        HitUnit::Input => (
            a.a,
            out.inst.shot.melee.map_or(a.i, |m| u32::from(m.input)),
            u16::MAX - 1,
        ),
        HitUnit::Pellet | HitUnit::Instance => (a.a, a.i, a.j),
    }
}

/// The reset-event tier threshold of the counter, if it resets on big crits.
fn reset_tier(p: &CounterBonusParams) -> Option<u32> {
    match p.reset_on {
        Some(CounterReset::CritTierAtLeast(k)) => Some(u32::from(k)),
        _ => None,
    }
}

/// Commits the pending units of the counter in slot `n` (04 E-4.21: h after the unit, the reset count).
fn commit(p: &CounterBonusParams, st: &mut McState, n: usize) {
    let s = &mut st.mech[n];
    let pending = f64::from(s.pending);
    s.pending = 0;
    let mut h = st.counters[n] + pending;
    if s.unit_reset {
        s.unit_reset = false;
        s.resets += 1;
        if p.reset_after
            .is_some_and(|r| s.resets >= u32::from(r.max(1)))
        {
            s.resets = 0;
            h = 0.0;
        }
    }
    st.counters[n] = h.min(cap(p));
}

impl MechanicEv for CounterBonus {
    /// Nothing per instance: the bonus is the `Coeff` on `StateVar::Counter(mech)` and the counter's expected value
    /// is `PointState.counters` (the kernel's, from [`schedule_count`] or [`enervate_mean`]).
    fn ev_instance(
        &self,
        _cx: &EvalCtx,
        _inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &PointState,
        _out: &InstanceOutcome,
        _view: View,
        _acc: &mut EvAcc,
    ) {
    }

    /// No procs.
    fn ev_procs(
        &self,
        _cx: &EvalCtx,
        _inst: &MechInst,
        _ra: &ResolvedAttack,
        _st: &PointState,
        _out: &InstanceOutcome,
        _procs: &mut ProcMass,
    ) {
    }
}

impl MechanicMc for CounterBonus {
    /// Hit counters: the instance's unit and its reset event (a pellet of tier ≥ k), plus one unit per extra hit the
    /// earlier mechanics emitted for the instance (EC-04-45); the units are committed when the next unit starts.
    fn mc_instance(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        _ra: &ResolvedAttack,
        st: &mut McState,
        _ev: &McEvent,
        out: &InstanceOutcome,
        _rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Some(p) = params(inst) else { return };
        let p = &*ranked(p, inst.rank);
        let Some(n) = inst.mech_slot.map(usize::from) else {
            return;
        };
        if p.per_event != CounterEvent::Hit || !is_weapon_hit(out.inst.kind) {
            return;
        }
        let u = unit(p, out);
        if st.mech[n].unit != Some(u) {
            // The first instance of a new unit (mc_before has committed the previous one).
            st.mech[n].unit = Some(u);
            st.mech[n].pending += 1;
        }
        if let (Some(k), TierOutcome::Rolled { k: r, .. }) = (reset_tier(p), out.tier)
            && r >= k
        {
            st.mech[n].unit_reset = true;
        }
        let extra = sink
            .hits
            .iter()
            .filter(|h| h.kind == InstanceKind::ExtraHit)
            .count();
        st.mech[n].pending += u32::try_from(extra).unwrap_or(u32::MAX);
    }

    /// No draws.
    fn mechanic_ids(&self, _inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        SmallVec::new()
    }

    /// Before an instance's damage: input and throw counters from the schedule record ([`schedule_count`]); hit
    /// counters commit the previous unit when a new unit starts, and reset at the first shot after a reload with
    /// `reset_on = reload` (04 §5.3 Hata-Satya) or at a change of melee input with `reset_on = heavy | other_input`
    /// ([`input_reset`]).
    fn mc_before(
        &self,
        _cx: &EvalCtx,
        inst: &MechInst,
        _ra: &ResolvedAttack,
        st: &mut McState,
        shot: &ShotRec,
    ) {
        let Some(p) = params(inst) else { return };
        let p = &*ranked(p, inst.rank);
        let Some(n) = inst.mech_slot.map(usize::from) else {
            return;
        };
        if let Some(c) = schedule_count(p, None, shot) {
            st.counters[n] = c;
            return;
        }
        if p.per_event != CounterEvent::Hit {
            return;
        }
        let same_shot = st.mech[n]
            .unit
            .is_some_and(|(a, i, _)| a == u16::from(shot.attack.0) && i == shot.index);
        if !same_shot {
            commit(p, st, n);
            let input = shot.melee.is_some_and(|m| {
                let last = st.mech[n].last_kind.replace(m.kind);
                input_reset(p.reset_on, last, m.kind)
            });
            if input
                || (p.reset_on == Some(CounterReset::Reload)
                    && shot.flags.contains(ShotFlags::AFTER_RELOAD))
            {
                st.counters[n] = 0.0;
                st.mech[n].resets = 0;
            }
        } else if p.hit_unit != HitUnit::Shot {
            commit(p, st, n);
        }
    }
}

/// The longest reset cycle [`enervate_mean`] walks unit by unit (units before the crit chance reaches 2); beyond it
/// the step is negligible over a cycle and the closed form of a constant chance is used.
const ENERVATE_MAX_UNITS: u32 = 10_000_000;

/// 04 E-4.21 EV (Secondary Enervate, rank r, one pellet per unit, no Vigilante): the long-run mean crit chance per
/// unit `E[S]/E[L]` and the mean units per reset cycle `E[L]`, by the recursion over (h, b): each unit at CC
/// `x + step·h` is big with `P(k ≥ 2) = clamp(CC − 1, 0, 1)`, h ← h + 1, a big unit b ← b + 1, the cycle ends at
/// b = `resets`. The engine uses `E[S]/E[L]` (Decision of 04 §5.4; the wiki's AFCC is `E[S/L]`).
///
/// Computed bottom-up over h (no recursion: the depth is the number of units before CC reaches 2), from the
/// deterministic tail at h* = ⌈(2 − x)/step⌉ where every unit is big. With `step ≤ 0` (a gated or zero magnitude) or
/// h* beyond [`ENERVATE_MAX_UNITS`] the chance is constant over a cycle: E[L] = `resets`/p with p = clamp(x − 1, 0, 1)
/// and the mean is x; with p = 0 no cycle ends (E[L] = ∞, mean x).
pub fn enervate_mean(x: f64, step: f64, resets: u32) -> (f64, f64) {
    let resets = resets.max(1);
    let p_of = |cc: f64| (cc - 1.0).clamp(0.0, 1.0);
    let h_star = if x >= 2.0 {
        0.0
    } else if step > 0.0 && step.is_finite() {
        ((2.0 - x) / step).ceil()
    } else {
        f64::INFINITY
    };
    if !x.is_finite() || h_star > f64::from(ENERVATE_MAX_UNITS) {
        let p = p_of(x);
        return if p > 0.0 {
            (x, f64::from(resets) / p)
        } else {
            (x, f64::INFINITY)
        };
    }
    // Deterministic tail from unit h with `left` big units to go: Σ_{i<left} (x + step·(h + i)).
    let tail = |h: f64, left: u32| {
        let l = f64::from(left);
        (l * x + step * (l * h + l * (l - 1.0) / 2.0), l)
    };
    let hs = h_star as u32;
    // next[b] = (E_S, E_L)(h + 1, b) for b < resets, starting from the tail at h*.
    let mut next: Vec<(f64, f64)> = (0..resets)
        .map(|b| tail(f64::from(hs), resets - b))
        .collect();
    let mut cur = next.clone();
    for h in (0..hs).rev() {
        let cc = x + step * f64::from(h);
        let p = p_of(cc);
        for b in 0..resets as usize {
            let big = if b + 1 >= resets as usize {
                (0.0, 0.0)
            } else {
                next[b + 1]
            };
            let small = next[b];
            cur[b] = (
                cc + p * big.0 + (1.0 - p) * small.0,
                1.0 + p * big.1 + (1.0 - p) * small.1,
            );
        }
        std::mem::swap(&mut next, &mut cur);
    }
    let (s, l) = next[0];
    (s / l, l)
}

impl MechanicImpl for CounterBonus {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::MeleeHit;
    use wfd_model::{AttackIdx, InputKind, N_ST, StatKey};

    fn params(
        per_event: CounterEvent,
        max: u16,
        reset_on: Option<CounterReset>,
    ) -> CounterBonusParams {
        CounterBonusParams {
            stat: StatKey::CcRel,
            per_event,
            max,
            unbounded: false,
            reset_on,
            reset_after: None,
            applies_to: None,
            hit_unit: HitUnit::Instance,
            max_rank: None,
            reset_after_rank: None,
        }
    }

    fn melee_rec(kind: MeleeKind, n_anim: u8, n_thr: u8) -> ShotRec {
        ShotRec {
            attack: AttackIdx(0),
            index: 0,
            cycle_start: 0.0,
            fire: 0.0,
            hit: 0.0,
            mag: 1,
            mag_index: 0,
            ammo_before: 1.0,
            ammo_after: 1.0,
            cost: 0.0,
            flags: ShotFlags::default(),
            burst: 0,
            burst_pos: 0,
            spool_index: 0,
            rate: 1.0,
            pellets: 1.0,
            peacemaker_burst: 0,
            ramp: 1.0,
            strike_mult: 1.0,
            combo: 0.0,
            weight: 1.0,
            melee: Some(MeleeHit {
                kind,
                input: 0,
                strike: 0,
                s_phys: [0.0; 3],
                forced: [0.0; N_ST],
                r_in: 1.0,
                heavy: u8::from(kind == MeleeKind::Heavy),
                m: 1.0,
                m_dmg: 1.0,
                m_b: 1.0,
                gain: 0.0,
                gain_extra: 0.0,
                n_anim,
                n_thr,
                gunblade_pellets: false,
                cc: crate::schedule::CcMask::NONE,
            }),
        }
    }

    #[test]
    fn per_rank_rules_at_the_picks_rank() {
        // R-T14-2 (09 E-9.13, X-RANK): Secondary Enervate resets after r + 1 big crits, 6 at R = 5 (`linear` from 6);
        // a capped counter with a table of caps. Without a rank: the maximum-rank values.
        let p = CounterBonusParams {
            stat: wfd_model::StatKey::CcAbs,
            per_event: CounterEvent::Hit,
            max: 0,
            unbounded: true,
            reset_on: Some(CounterReset::CritTierAtLeast(2)),
            reset_after: Some(6),
            applies_to: None,
            hit_unit: HitUnit::Pellet,
            max_rank: None,
            reset_after_rank: Some(wfd_model::RankCurve::Linear),
        };
        assert_eq!(ranked(&p, Some((2, 5))).reset_after, Some(3));
        assert_eq!(ranked(&p, Some((5, 5))).reset_after, Some(6));
        assert_eq!(ranked(&p, None).reset_after, Some(6));
        let q = CounterBonusParams {
            unbounded: false,
            max: 40,
            max_rank: Some(wfd_model::RankCurve::Table(vec![10.0, 20.0, 30.0, 40.0])),
            reset_after_rank: None,
            ..p.clone()
        };
        assert!((cap(&ranked(&q, Some((1, 3)))) - 20.0).abs() < 1e-12);
        assert!((cap(&ranked(&q, None)) - 40.0).abs() < 1e-12);
        // The schedule counters (the EV-facing helper as well) cap at the pick's rank.
        let anim = CounterBonusParams {
            max_rank: Some(wfd_model::RankCurve::Table(vec![4.0, 6.0, 8.0, 10.0])),
            ..params(CounterEvent::AnyInput, 10, Some(CounterReset::Heavy))
        };
        let rec = melee_rec(MeleeKind::Heavy, 9, 0);
        assert_eq!(schedule_count(&anim, Some((1, 3)), &rec), Some(6.0));
        assert_eq!(schedule_count(&anim, None, &rec), Some(9.0));
    }

    #[test]
    fn melee_animosity_and_power_throw_read_the_schedule_counts() {
        // 04 catalogue rows (domain-model.md §16): Melee Animosity `per_event = any_input`, `max = 10`, `reset_on =
        // heavy` (04 §5.4, §5.12, 07 §7.5 n_anim); Power Throw `per_event = throw`, `max = 3`, `reset_on =
        // other_input` (04 §3.4, n_thr). The schedule carries the counts with their resets; the counter caps them.
        let anim = params(CounterEvent::AnyInput, 10, Some(CounterReset::Heavy));
        assert_eq!(
            schedule_count(&anim, None, &melee_rec(MeleeKind::Heavy, 7, 0)),
            Some(7.0)
        );
        assert_eq!(
            schedule_count(&anim, None, &melee_rec(MeleeKind::Heavy, 10, 0)),
            Some(10.0)
        );
        let light = params(
            CounterEvent::Input(InputKind::Light),
            10,
            Some(CounterReset::Heavy),
        );
        assert_eq!(
            schedule_count(&light, None, &melee_rec(MeleeKind::Light, 4, 0)),
            Some(4.0)
        );
        let throw = params(CounterEvent::Throw, 3, Some(CounterReset::OtherInput));
        assert_eq!(
            schedule_count(&throw, None, &melee_rec(MeleeKind::Thrown, 0, 2)),
            Some(2.0)
        );
        assert_eq!(
            schedule_count(&throw, None, &melee_rec(MeleeKind::Thrown, 0, 5)),
            Some(3.0)
        );
        // A hit counter has no schedule count; neither has a gun shot.
        let hit = params(CounterEvent::Hit, 10, Some(CounterReset::Heavy));
        assert_eq!(
            schedule_count(&hit, None, &melee_rec(MeleeKind::Light, 4, 0)),
            None
        );
        let mut gun = melee_rec(MeleeKind::Light, 4, 0);
        gun.melee = None;
        assert_eq!(schedule_count(&anim, None, &gun), None);
    }

    #[test]
    fn hit_counter_resets_on_heavy_and_on_other_input() {
        use MeleeKind::{Heavy, Light, Slide, Thrown};
        let heavy = Some(CounterReset::Heavy);
        let other = Some(CounterReset::OtherInput);
        // `heavy`: the record after a heavy resets (the heavy consumed the count); lights after lights and the heavy
        // itself (which reads the count) do not; consecutive heavies share one count.
        assert!(!input_reset(heavy, None, Light));
        assert!(!input_reset(heavy, Some(Light), Light));
        assert!(!input_reset(heavy, Some(Light), Heavy));
        assert!(input_reset(heavy, Some(Heavy), Light));
        assert!(!input_reset(heavy, Some(Heavy), Heavy));
        // `other_input`: any change of input kind resets (Power Throw's "reset by another input").
        assert!(!input_reset(other, Some(Thrown), Thrown));
        assert!(input_reset(other, Some(Thrown), Light));
        assert!(input_reset(other, Some(Light), Slide));
        // Other rules never reset on an input change.
        assert!(!input_reset(Some(CounterReset::Reload), Some(Heavy), Light));
        assert!(!input_reset(None, Some(Heavy), Light));
    }

    #[test]
    fn tv_04_21_secondary_enervate_renewal_reward() {
        // 04 TV-04-21: rank 5 (6 big crits reset), step 0.10: x 0.5 → 1.279708, E[L] 16.491691; x 1.0 → 1.531938,
        // 11.491691; x 1.5 → 1.831333, 7.5; x 2.0 → 2.25, 6.0.
        for (x, mean, len) in [
            (0.5, 1.279708, 16.491691),
            (1.0, 1.531938, 11.491691),
            (1.5, 1.831333, 7.5),
            (2.0, 2.25, 6.0),
        ] {
            let (m, l) = enervate_mean(x, 0.10, 6);
            assert!((m - mean).abs() < 5e-7, "x {x}: {m} vs {mean}");
            assert!((l - len).abs() < 5e-7, "x {x}: {l} vs {len}");
        }
    }

    #[test]
    fn enervate_mean_without_a_usable_step() {
        // step 0 (a gated magnitude): the chance stays x, E[L] = resets/p, the mean is x; p = 0: no cycle ends.
        let (m, l) = enervate_mean(1.5, 0.0, 6);
        assert!((m - 1.5).abs() < 1e-12 && (l - 12.0).abs() < 1e-12);
        let (m, l) = enervate_mean(0.5, 0.0, 6);
        assert!((m - 0.5).abs() < 1e-12 && l.is_infinite());
        assert!((enervate_mean(0.5, -0.1, 6).0 - 0.5).abs() < 1e-15);
        // A tiny step walks ~1.5e6 units without recursion and approaches the constant-chance result.
        let (m, l) = enervate_mean(0.5, 1e-6, 6);
        assert!(
            m.is_finite() && l.is_finite() && m > 0.5 && m < 2.0,
            "{m} {l}"
        );
        let (m, l) = enervate_mean(1.5, 1e-9, 6);
        assert!((m - 1.5).abs() < 1e-6 && (l - 12.0).abs() < 1e-3, "{m} {l}");
        // x ≥ 2: every unit is big, the cycle is `resets` units.
        let (m, l) = enervate_mean(2.0, 0.1, 6);
        assert!((l - 6.0).abs() < 1e-12 && (m - (2.0 + 0.25)).abs() < 1e-12);
    }
}
