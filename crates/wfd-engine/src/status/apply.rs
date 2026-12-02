//! Application of procs to the run state (03 §6.2 insertion and replacement, §6.3 external stacks, §6.4 delivered
//! procs, §5.1 negative status duration, §8.6 Frozen (E-3.11), §8.7-§8.9 single-instance statuses and the end of
//! Lifted by a non-melee instance, §8.10 ragdoll (E-3.13), §9.7 DoT detonation (E-3.14; under T-43 external Heat
//! E-3.15), §13 the Magnetic break proc (E-3.10)). The functions change T16's [`McState`] and report what the simulator must schedule (expiries, DoT
//! ticks, Heat pulses, fuses, Frozen and ragdoll ends) and the host hits that land at once; they are called in the
//! phases of 03 §7.1 (P4b insertions, crowd-control entries and Lifted ends, P1 expiries and thaws, P4d detonations).
//! Owner: T14.

use smallvec::SmallVec;
use wfd_model::{AttackIdx, N_ST, StatusSet, StatusType};

use crate::StageCtx;
use crate::instance::{InstanceKind, ProcApply};
use crate::mc::state::{
    BlastFuse, DotInst, HeatProc, McState, SingleState, SingleStatus, StackEntry,
};
use crate::schedule::grid;
use crate::spec_constants::{COLD_FREEZE_STACKS, FROZEN_THAW_STACKS, RAGDOLL_DURATION};
use crate::status::blast::{self, BlastInsert};
use crate::status::distinct::single_slot;
use crate::status::dot::{ProcSnapshot, dot_tick, is_tick_dot};
use crate::status::heat::{self, HeatJoin, InheritInputs};
use crate::status::magnetic_break::{BreakSource, MagBreak, break_proc};
use crate::status::rules::{CAP_UNBOUNDED, duration, frozen_duration, rule};

/// The target-side terms of one application (03 E-3.2, §6.2, E-3.13).
#[derive(Debug, Clone, Copy)]
pub struct ApplyCtx<'a> {
    /// Rules, compat flags, trace.
    pub stage: StageCtx<'a>,
    /// cap_s for this view or pass (`status::rules::cap_for`: `og_present`, Evensong, β_COR applied).
    pub caps: [u8; N_ST],
    /// The enemy's status immunities (03 §6.2: a proc of an immune type is discarded).
    pub immune: StatusSet,
    /// The target cannot freeze (`no_freeze`, 03 E-3.11).
    pub no_freeze: bool,
    /// The target cannot be ragdolled (`cc_immune`, or overguard present in this view or pass: 03 E-3.13,
    /// [`ragdoll_immune`]).
    pub ragdoll_immune: bool,
    /// RAG of σ_S, the target state before the shot whose procs are applied (03 E-3.13, §8.10, CD-04: the shot's Impact
    /// procs were rolled against it): an Impact proc on a ragdolled target is discarded, not delivered (02 E-2.13, 03
    /// §6.4, EC-03-78), although it still triggered Internal Bleeding, Hemorrhage and Magnetic Welt (02 E-2.15; those
    /// are the mechanics', which read σ_S themselves). The simulator sets it from `McState::ragdoll_until` before P4b of
    /// the shot, not after a ragdoll entry of the same step.
    pub rag_before: bool,
    /// Heat inherit inputs of the proc's source (03 §10.3).
    pub heat_inherit: InheritInputs,
}

/// What one application did (03 §6.2, §6.4).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Applied {
    /// The proc was delivered (03 §6.4): on-proc triggers may fire.
    pub delivered: bool,
    /// The oldest own stack removed by the cap (03 §6.2); its DoT instance, if any, is cancelled.
    pub replaced: Option<StackEntry>,
    /// The new stack or DoT-instance entry (its `t_expire_us` is the P1 expiry event).
    pub entry: Option<StackEntry>,
    /// The slab index of the new DoT instance (its ticks: `status::dot::tick_time_us`).
    pub dot: Option<u32>,
    /// Frozen started, until this grid time (03 E-3.11).
    pub frozen_until: Option<i64>,
    /// A Blast insertion that detonated (03 E-3.9).
    pub blast: BlastInsert,
    /// The new Blast fuse (its expiry is a P2 event at `t_expire_us`).
    pub fuse: Option<BlastFuse>,
    /// SD_p ≤ −1 on a Blast proc: no stack; its host hit of this stack value H_p lands at once in P4b (03 §5.1).
    pub blast_now: Option<f64>,
    /// A Heat join or ignition (03 E-3.7).
    pub heat: Option<HeatJoin>,
    /// A single-instance status (VOI, KND, LIF, MIC) is live until this grid time.
    pub single_until: Option<i64>,
    /// The target entered the ragdoll state until this grid time (03 E-3.13).
    pub ragdoll_until: Option<i64>,
}

/// SD_p of a proc from its duration: `D_s/D0_s − 1` (03 E-3.1; the emitter computed D_s with SD, SD_s and an extra
/// hit's `status_duration_add`); 0 for a status whose duration does not scale.
fn sd_of(ctx: &StageCtx, s: StatusType, d: f64) -> f64 {
    match rule(ctx, s) {
        Some(r) if r.sd_scales => r.duration.map_or(0.0, |d0| d / d0 - 1.0),
        _ => 0.0,
    }
}

/// A free slot of the DoT slab (or a new one).
fn push_dot(st: &mut McState, d: DotInst) -> u32 {
    if let Some(i) = st.dots.iter().position(Option::is_none) {
        st.dots[i] = Some(d);
        return i as u32;
    }
    st.dots.push(Some(d));
    (st.dots.len() - 1) as u32
}

/// Removes the oldest own stack of `s` (smallest application time, ties by application order; 03 §6.2) and cancels its
/// DoT instance's ticks not yet landed.
fn remove_oldest(st: &mut McState, s: StatusType) -> Option<StackEntry> {
    let v = &mut st.stacks[s.index()];
    let (i, _) = v
        .iter()
        .enumerate()
        .min_by_key(|(_, e)| (e.t_apply_us, e.seq))?;
    let e = v.remove(i);
    if let Some(d) = e
        .dot
        .and_then(|d| st.dots.get_mut(d as usize))
        .and_then(Option::as_mut)
    {
        d.cancelled = true;
    }
    Some(e)
}

/// The insertion rule of 03 §6.2 for an independently timed status with cap `cap`: own stacks use the slots left by
/// the external ones (03 §6.3); at the cap the oldest own stack is removed first. Returns the removed stack and
/// whether the new one may be inserted (no own slot when the external stacks fill the cap).
fn make_room(st: &mut McState, s: StatusType, cap: u8) -> (Option<StackEntry>, bool) {
    if cap == CAP_UNBOUNDED {
        return (None, true);
    }
    let ext = usize::from(st.external[s.index()]);
    if ext >= usize::from(cap) {
        return (None, false);
    }
    if st.stacks[s.index()].len() + ext >= usize::from(cap) {
        return (remove_oldest(st, s), true);
    }
    (None, true)
}

/// Applies one stack of the proc `p` at grid time `t_us` with application number `seq` (03 §6.2, §6.4, §5.1, §8.6 …
/// §8.10, E-3.7, E-3.9). `p.duration` is D_s of 03 E-3.1 (for LIF the M(c) of `status::rules::lifted_duration`);
/// `p.snap` the proc's snapshot for the damaging statuses.
pub fn apply_one(cx: &ApplyCtx, st: &mut McState, p: &ProcApply, t_us: i64, seq: u64) -> Applied {
    let ctx = &cx.stage;
    let s = p.status;
    let i = s.index();
    let mut out = Applied::default();
    if cx.immune.has(s) {
        return out; // 03 §6.2, §6.4: discarded, not delivered
    }
    if s == StatusType::IMP && cx.rag_before {
        // 02 E-2.13, 03 §6.4 (EC-03-78): no Impact status on a ragdolled target; not delivered.
        return out;
    }
    let d_us = grid(p.duration);
    let scales = rule(ctx, s).is_some_and(|r| r.sd_scales);
    if scales && d_us <= 0 {
        // 03 §5.1: nullified; Blast's host hit lands at once (delivered).
        if s == StatusType::BLA {
            out.delivered = true;
            out.blast_now = p.snap.map(|x| blast::stack_value(&x));
        }
        return out;
    }
    let snap = p.snap;
    let entry = |dot: Option<u32>| StackEntry {
        t_apply_us: t_us,
        t_expire_us: t_us.saturating_add(d_us),
        source: p.source,
        seq,
        dot,
    };
    if let Some(slot) = single_slot(s) {
        let k = slot as usize;
        match s {
            StatusType::MIC => {
                if st.single[k].is_none() {
                    st.single[k] = Some(SingleState {
                        t_apply_us: t_us,
                        until_us: i64::MAX,
                        seq,
                    });
                    out.delivered = true;
                    out.single_until = Some(i64::MAX);
                }
            }
            StatusType::LIF if st.single[k].is_some() => {
                // 03 §8.9, E-3.13: a LIF proc on a Lifted target ends Lifted and ragdolls; no LIF stack results.
                st.single[k] = None;
                out.delivered = true;
                out.ragdoll_until = ragdoll(cx, st, t_us);
            }
            _ => {
                // VOI restarts; KND restarts and removes LIF; LIF removes KND (03 §8.8, §8.9).
                let other = match s {
                    StatusType::KND => single_slot(StatusType::LIF),
                    StatusType::LIF => single_slot(StatusType::KND),
                    _ => None,
                };
                if let Some(o) = other {
                    st.single[o as usize] = None;
                }
                let until = t_us.saturating_add(d_us);
                st.single[k] = Some(SingleState {
                    t_apply_us: t_us,
                    until_us: until,
                    seq,
                });
                out.delivered = true;
                out.single_until = Some(until);
            }
        }
        return out;
    }
    match s {
        StatusType::COL if st.frozen_until.is_some() => out, // 03 §8.6: discarded, not delivered
        StatusType::HEA if !heat::own_timers(ctx) => {
            let Some(snap) = snap else { return out };
            let hp = HeatProc {
                seq,
                snap,
                dur_us: d_us,
                sd: sd_of(ctx, s, p.duration),
            };
            let external = st.external[i] > 0;
            out.heat = Some(heat::join(
                ctx,
                &mut st.heat,
                hp,
                t_us,
                cx.caps[i],
                cx.heat_inherit,
                external,
            ));
            out.delivered = true;
            out
        }
        StatusType::BLA => {
            let Some(snap) = snap else { return out };
            let f = BlastFuse {
                seq,
                snap,
                t_expire_us: t_us.saturating_add(d_us),
                source: p.source,
                anchor: p.anchor,
            };
            out.fuse = Some(f);
            out.blast = blast::insert(ctx, &mut st.blast_fuses, f, cx.caps[i], st.external[i]);
            out.delivered = true;
            out
        }
        _ => {
            let (replaced, room) = make_room(st, s, cx.caps[i]);
            out.replaced = replaced;
            if !room {
                return out;
            }
            let own_heat = s == StatusType::HEA && heat::own_timers(ctx);
            let dot = match snap {
                Some(snap) if is_tick_dot(s) || own_heat => Some(push_dot(
                    st,
                    DotInst {
                        status: s,
                        seq,
                        snap,
                        next_tick: 0,
                        cancelled: false,
                        magnetic_break: false,
                    },
                )),
                _ => None,
            };
            let e = entry(dot);
            st.stacks[i].push(e);
            out.entry = Some(e);
            out.dot = dot;
            out.delivered = true;
            if s == StatusType::COL {
                let n = st.stacks[i].len() + usize::from(st.external[i]);
                if n >= usize::from(COLD_FREEZE_STACKS)
                    && cx.caps[i] == COLD_FREEZE_STACKS
                    && !cx.no_freeze
                {
                    // 03 E-3.11: Frozen removes the own Cold stacks; the thaw inserts 3 fresh ones.
                    st.stacks[i].clear();
                    let sd_p = sd_of(ctx, s, p.duration);
                    let until = t_us + grid(frozen_duration(ctx, sd_p));
                    st.frozen_until = Some(until);
                    st.frozen_thaw_us = d_us;
                    out.frozen_until = Some(until);
                }
            }
            out
        }
    }
}

/// Applies every stack of `p` (`p.stacks`, N of 04 E-4.20; 1 otherwise), with application numbers `*seq`, `*seq + 1`
/// … (03 §6.2 per stack).
pub fn apply(
    cx: &ApplyCtx,
    st: &mut McState,
    p: &ProcApply,
    t_us: i64,
    seq: &mut u64,
) -> SmallVec<[Applied; 1]> {
    let mut out = SmallVec::new();
    for _ in 0..p.stacks.max(1) {
        out.push(apply_one(cx, st, p, t_us, *seq));
        *seq += 1;
    }
    out
}

/// 03 E-3.11 thaw (P1 at `frozen_until`): Frozen ends and `min(3, cap_COL − N_ext,COL)` own Cold stacks are inserted
/// with fresh timers of the freezing proc's duration (Decision, UNVERIFIED, OQ-305, OQ-336); no new Frozen from them.
/// `source` is the attack of the proc that started Frozen (`ProcApply.source` of the application whose
/// [`Applied::frozen_until`] was set): the new entries' `StackEntry.source` (08 §6.2, per-source attribution). Returns
/// the new entries (their expiries are P1 events).
pub fn thaw(
    cx: &ApplyCtx,
    st: &mut McState,
    t_us: i64,
    seq: &mut u64,
    source: AttackIdx,
) -> SmallVec<[StackEntry; 3]> {
    st.frozen_until = None;
    let i = StatusType::COL.index();
    let cap = cx.caps[i];
    let room = if cap == CAP_UNBOUNDED {
        FROZEN_THAW_STACKS
    } else {
        cap.saturating_sub(st.external[i]).min(FROZEN_THAW_STACKS)
    };
    let mut out = SmallVec::new();
    for _ in 0..room {
        let e = StackEntry {
            t_apply_us: t_us,
            t_expire_us: t_us.saturating_add(st.frozen_thaw_us),
            source,
            seq: *seq,
            dot: None,
        };
        *seq += 1;
        st.stacks[i].push(e);
        out.push(e);
    }
    out
}

/// P1 expiry of the stack or DoT-instance entry `seq` of `s` (03 §7.2): presence ends; a DoT instance keeps its tick
/// scheduled at this time (03 §7.3), so its slab entry stays until its last tick.
pub fn expire(st: &mut McState, s: StatusType, seq: u64) -> Option<StackEntry> {
    let v = &mut st.stacks[s.index()];
    let i = v.iter().position(|e| e.seq == seq)?;
    Some(v.remove(i))
}

/// The weapon-side value of the next tick of a DoT instance (E-13 single proc; a Magnetic-break instance ticks its
/// T_brk, stored as the seed with no "+1", 03 E-3.10).
pub fn dot_inst_tick(ctx: &StageCtx, d: &DotInst) -> f64 {
    if d.magnetic_break {
        d.snap.seed
    } else {
        dot_tick(ctx, &d.snap, d.status)
    }
}

/// 03 E-3.10: creates the Magnetic break proc of a layer break at grid time `t_us` (an ELE instance of the target:
/// it counts for cap_ELE and n; its own tick group; no "+1", no crit, no V_sd or M_tick). `None` without Magnetic
/// stacks. Returns the slab index and the stack entry; its ticks land at `t_b + m` (m = 0 in P4c or right after the
/// breaking group).
pub fn magnetic_break(
    cx: &ApplyCtx,
    st: &mut McState,
    src: &BreakSource,
    n_mag: u8,
    p_max: f64,
    t_us: i64,
    seq: u64,
) -> Option<(u32, StackEntry, MagBreak)> {
    ctx_touch(&cx.stage, "D-054");
    let b = break_proc(src, n_mag, p_max)?;
    let s = StatusType::ELE;
    if cx.immune.has(s) {
        return None;
    }
    let (_, room) = make_room(st, s, cx.caps[s.index()]);
    if !room {
        return None;
    }
    let snap = ProcSnapshot {
        seed: b.tick,
        elem_dot: 0.0,
        f_tick: 0.0,
        a_sd: 0.0,
        a_sd_type: 0.0,
        v_sd: 1.0,
        m_og: 1.0,
        t_proc: t_us as f64 / crate::spec_constants::TIME_GRID_PER_S,
        ticks: b.ticks,
        mbd: 0.0,
        plus_one: false,
    };
    let idx = push_dot(
        st,
        DotInst {
            status: s,
            seq,
            snap,
            next_tick: 0,
            cancelled: false,
            magnetic_break: true,
        },
    );
    let d = duration(&cx.stage, s, src.sd_p);
    let e = StackEntry {
        t_apply_us: t_us,
        t_expire_us: t_us.saturating_add(grid(d)),
        source: src.attack,
        seq,
        dot: Some(idx),
    };
    st.stacks[s.index()].push(e);
    Some((idx, e, b))
}

fn ctx_touch(ctx: &StageCtx, row: &'static str) {
    ctx.trace.touch_row(row);
}

/// 03 E-3.14 DoT detonation in P4d of a shot with a `dot_detonate` instance (Harmony heavy attacks): every live DoT
/// instance of SLA, TOX, ELE, GAS (Magnetic-break instances included), in creation order, deals its `N_rem` ticks not
/// yet landed as one instance of its type, `N_rem·(S_p + a)·X_p·M_tick(τ)`, and is removed; a live Heat episode deals
/// its pulses with `τ̂_m ≤ t̂_exp` not yet landed, valued with the current pool, and ends at τ (03 E-3.7 end). Blast
/// fuses stay. Returns (status, weapon-side value) per detonated instance.
///
/// External Heat (T-43, 03 §6.3): 03 E-3.15 replaces E-3.14's Heat step. The own procs of the pool (the heavy's own
/// Heat procs of P4b included) deal the pulses of their shared timer just reset at τ,
/// `N_rem = floor((τ̂ + D̂_det − t̂_ign)/10^6) − floor((τ̂ − t̂_ign)/10^6)` with D̂_det the largest D̂_HEA among them
/// ([`heat::external_detonation_pulses`]), as one HEA instance valued with the current pool; then every own proc leaves
/// the pool (n_HEA = N_ext,HEA). The episode does not end: t̂_exp, the pulse grid (t̂_ign = 0), the external first
/// source and k_h = 4 stay, no down-step is scheduled and the external stacks stay. An empty own pool deals nothing.
/// Decision of 03, UNVERIFIED (OQ-337; settles request R-T14-3 of CONTRACTS.md "T14").
pub fn detonate(
    ctx: &StageCtx,
    st: &mut McState,
    t_us: i64,
    m_tick: f64,
) -> SmallVec<[(StatusType, f64); 4]> {
    let mut out: SmallVec<[(StatusType, f64); 4]> = SmallVec::new();
    let mut live: Vec<(u64, u32)> = st
        .dots
        .iter()
        .enumerate()
        .filter_map(|(k, d)| {
            d.as_ref()
                .filter(|d| !d.cancelled)
                .map(|d| (d.seq, k as u32))
        })
        .collect();
    live.sort_unstable();
    for (_, k) in live {
        let Some(d) = st.dots[k as usize].as_mut() else {
            continue;
        };
        let n_rem = d.snap.ticks.saturating_sub(d.next_tick);
        let value =
            f64::from(n_rem) * dot_inst_tick(ctx, d) * if d.magnetic_break { 1.0 } else { m_tick };
        let s = d.status;
        d.cancelled = true;
        st.stacks[s.index()].retain(|e| e.dot != Some(k));
        st.dots[k as usize] = None;
        if n_rem > 0 {
            out.push((s, value));
        }
    }
    if st.heat.live {
        let external = st.external[StatusType::HEA.index()] > 0;
        let n_rem = if external {
            heat::external_detonation_pulses(&st.heat, t_us) // 03 E-3.15
        } else {
            heat::remaining_pulses(&st.heat) // 03 E-3.14
        };
        let own = !st.heat.pool.is_empty();
        let per = heat::pulse_value(ctx, &st.heat, i64::MAX, m_tick);
        if external {
            st.heat.pool.clear();
        } else {
            heat::end(&mut st.heat, t_us);
        }
        if n_rem > 0 && own {
            out.push((StatusType::HEA, f64::from(n_rem) * per));
        }
    }
    out
}

/// 03 §6.3: the external stacks N_ext,s of T-43 (T-06 folded in) at the start of a run: they never expire, are never
/// replaced, deal no damage and count everywhere; 0 on immune types; external Heat makes the episode live for the
/// whole horizon with k_h = 4 ([`heat::external`]; `t_end_us` the end of the pass's horizon, where the external
/// source stops keeping it live).
pub fn init_external(st: &mut McState, n_ext: &[u8; N_ST], immune: StatusSet, t_end_us: i64) {
    for s in StatusType::ALL {
        let i = s.index();
        st.external[i] = if immune.has(*s) { 0 } else { n_ext[i] };
    }
    if st.external[StatusType::HEA.index()] > 0 {
        heat::external(&mut st.heat, t_end_us);
    }
}

/// 03 E-3.13: the targets immune to ragdoll: `cc_immune` (bosses, Acolytes, the Demolisher family; 05 §4.1) and units
/// with overguard (`og_present` of the view or pass, E-3.2). The value of [`ApplyCtx::ragdoll_immune`].
pub fn ragdoll_immune(cc_immune: bool, og_present: bool) -> bool {
    cc_immune || og_present
}

/// 03 E-3.13: the target enters the ragdoll state RAG in P4b of the shot at grid time `t_us` (after the shot's Impact
/// procs, which were rolled and applied against σ_S, [`ApplyCtx::rag_before`]): by a forced crowd-control proc named
/// "Ragdoll" (03 §4.2, 02 §4.7.2; `wfd_model::CrowdControl::Ragdoll` of the weapon or stance data) or by a LIF proc on a
/// Lifted target ([`apply_one`]). Not on targets immune to ragdoll ([`ApplyCtx::ragdoll_immune`]: `cc_immune`, or
/// overguard present in the view or pass). D_RAG = 3 s, not scaled by SD; a new entry restarts it (Decision,
/// UNVERIFIED, OQ-326). Returns the end (a P1 `RagdollEnd` event), `None` when immune. RAG removes no IMP stack and
/// does not end KND (OQ-326).
pub fn ragdoll(cx: &ApplyCtx, st: &mut McState, t_us: i64) -> Option<i64> {
    if cx.ragdoll_immune {
        return None;
    }
    let until = t_us.saturating_add(grid(RAGDOLL_DURATION));
    st.ragdoll_until = Some(until);
    Some(until)
}

/// 03 E-3.13: the crowd-control procs of one instance in P4b: a `Ragdoll` enters RAG ([`ragdoll`]); the other names
/// (Knockback, Stagger, Big Stagger, Stun, Finisher, Disarmed) are crowd-control animations the model does not track
/// (03 §8.10: "crowd-control animations only"). Returns the RAG end when one was entered.
pub fn crowd_control(
    cx: &ApplyCtx,
    st: &mut McState,
    cc: &[wfd_model::CrowdControl],
    t_us: i64,
) -> Option<i64> {
    if cc.contains(&wfd_model::CrowdControl::Ragdoll) {
        ragdoll(cx, st, t_us)
    } else {
        None
    }
}

/// 03 §8.9: "Any non-melee attack on an enemy in a Lifted state will also prematurely end it" (`W:Lifted` lines
/// 10-11): every non-melee direct, radial or extra-hit instance ends Lifted in P4b of its shot. DoT ticks, Heat pulses,
/// Blast host hits and Magnetic-break ticks are not attacks and do not end it, nor do lingering child ticks or a Melee
/// Duplicate copy (Decision, UNVERIFIED, OQ-309). `melee`: the instance belongs to a melee attack (its extra hits
/// included). Returns whether Lifted ended (its pending end event is void).
pub fn end_lifted(st: &mut McState, kind: InstanceKind, melee: bool) -> bool {
    if melee
        || !matches!(
            kind,
            InstanceKind::Direct | InstanceKind::Radial | InstanceKind::ExtraHit
        )
    {
        return false;
    }
    st.single[SingleStatus::Lif as usize].take().is_some()
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact grid times and small integer sums
mod tests {
    use super::*;
    use crate::mc::events::Anchor;
    use crate::status::heat::InheritInputs;
    use crate::status::rules::tick_count;
    use crate::test_support::mini_rules;
    use wfd_model::CompatFlags;

    fn actx(ctx: StageCtx<'_>) -> ApplyCtx<'_> {
        ApplyCtx {
            stage: ctx,
            caps: [CAP_UNBOUNDED; N_ST],
            immune: StatusSet::empty(),
            no_freeze: false,
            ragdoll_immune: false,
            rag_before: false,
            heat_inherit: InheritInputs::default(),
        }
    }

    fn snap(seed: f64, t: f64) -> ProcSnapshot {
        ProcSnapshot {
            seed,
            elem_dot: 0.0,
            f_tick: 0.0,
            a_sd: 0.0,
            a_sd_type: 0.0,
            v_sd: 1.0,
            m_og: 1.0,
            t_proc: t,
            ticks: tick_count(0.0),
            mbd: seed,
            plus_one: true,
        }
    }

    fn proc(s: StatusType, t: f64, seed: f64, source: u8) -> ProcApply {
        ProcApply {
            status: s,
            anchor: Anchor::default(),
            source: AttackIdx(source),
            stacks: 1,
            duration: 6.0,
            snap: crate::status::dot::is_damaging(s).then(|| snap(seed, t)),
        }
    }

    #[test]
    fn impact_on_a_ragdolled_target_is_not_delivered() {
        // 02 E-2.13, 03 §6.4 (EC-03-78): RAG in σ_S discards the Impact proc (no stack, not delivered); without RAG
        // it is inserted.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut cx = actx(ctx);
        let mut st = McState::default();
        cx.rag_before = true;
        let a = apply_one(&cx, &mut st, &proc(StatusType::IMP, 0.0, 0.0, 0), 0, 0);
        assert!(!a.delivered && a.entry.is_none());
        assert!(st.stacks[StatusType::IMP.index()].is_empty());
        // Other statuses are unaffected by RAG.
        let a = apply_one(&cx, &mut st, &proc(StatusType::VIR, 0.0, 0.0, 0), 0, 1);
        assert!(a.delivered);
        cx.rag_before = false;
        let a = apply_one(&cx, &mut st, &proc(StatusType::IMP, 0.0, 0.0, 0), 0, 2);
        assert!(a.delivered && st.stacks[StatusType::IMP.index()].len() == 1);
    }

    #[test]
    fn ragdoll_entry_and_the_end_of_lifted() {
        // 03 E-3.13: a forced "Ragdoll" proc enters RAG for 3 s (restarted by a new entry), not on an immune target;
        // a LIF proc on a Lifted target ends Lifted and ragdolls. 03 §8.9: a non-melee direct, radial or extra-hit
        // instance ends Lifted; a melee one, a lingering tick or a copy does not.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut cx = actx(ctx);
        let mut st = McState::default();
        let rag = [wfd_model::CrowdControl::Ragdoll];
        assert_eq!(
            crowd_control(&cx, &mut st, &rag, 1_000_000),
            Some(4_000_000)
        );
        assert_eq!(
            crowd_control(&cx, &mut st, &rag, 2_000_000),
            Some(5_000_000)
        );
        assert_eq!(st.ragdoll_until, Some(5_000_000));
        let stagger = [wfd_model::CrowdControl::Stagger];
        assert_eq!(crowd_control(&cx, &mut st, &stagger, 2_500_000), None);
        cx.ragdoll_immune = ragdoll_immune(true, false);
        let mut st2 = McState::default();
        assert_eq!(ragdoll(&cx, &mut st2, 0), None);
        assert_eq!(st2.ragdoll_until, None);
        assert!(ragdoll_immune(false, true) && !ragdoll_immune(false, false));
        // LIF, then LIF on Lifted.
        let cx = actx(ctx);
        let mut st = McState::default();
        let mut lif = proc(StatusType::LIF, 0.0, 0.0, 0);
        lif.duration = 3.0;
        let a = apply_one(&cx, &mut st, &lif, 0, 0);
        assert_eq!(a.single_until, Some(3_000_000));
        let a = apply_one(&cx, &mut st, &lif, 1_000_000, 1);
        assert!(a.delivered && a.ragdoll_until == Some(4_000_000));
        assert!(st.single[SingleStatus::Lif as usize].is_none());
        // Non-melee instances end Lifted.
        apply_one(&cx, &mut st, &lif, 2_000_000, 2);
        assert!(!end_lifted(&mut st, InstanceKind::Direct, true));
        assert!(!end_lifted(&mut st, InstanceKind::LingeringTick, false));
        assert!(!end_lifted(&mut st, InstanceKind::Duplicate, false));
        assert!(st.single[SingleStatus::Lif as usize].is_some());
        assert!(end_lifted(&mut st, InstanceKind::ExtraHit, false));
        assert!(st.single[SingleStatus::Lif as usize].is_none());
        assert!(!end_lifted(&mut st, InstanceKind::Radial, false));
    }

    #[test]
    fn thaw_and_break_entries_carry_their_source() {
        // 03 E-3.11: the thaw stacks belong to the attack that froze the target; 03 E-3.10: the break proc to the
        // attack of the newest Magnetic stack (BreakSource.attack).
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut cx = actx(ctx);
        cx.caps[StatusType::COL.index()] = COLD_FREEZE_STACKS;
        let mut st = McState::default();
        let mut seq = 0;
        let mut frozen = None;
        for _ in 0..10 {
            let a = apply_one(&cx, &mut st, &proc(StatusType::COL, 0.0, 0.0, 2), 0, seq);
            seq += 1;
            frozen = frozen.or(a.frozen_until);
        }
        let until = frozen.expect("the 10th Cold stack freezes");
        let new = thaw(&cx, &mut st, until, &mut seq, AttackIdx(2));
        assert_eq!(new.len(), 3);
        assert!(new.iter().all(|e| e.source == AttackIdx(2)));
        let src = BreakSource {
            attack: AttackIdx(3),
            ..BreakSource::default()
        };
        let (_, e, _) =
            magnetic_break(&cx, &mut st, &src, 2, 1000.0, 0, seq).expect("a break proc");
        assert_eq!(e.source, AttackIdx(3));
    }

    #[test]
    fn external_heat_keeps_its_episode_and_detonates_finitely() {
        // T-43 external Heat (03 §6.3): the episode is live from t = 0 to the horizon end with k_h = 4; an own proc
        // joins it with E^dot = v and F_tick = F_inh (0 when unset), without changing t̂_exp; a DoT detonation (03
        // E-3.15) deals the own pool's pulses of one reset timer (its longest D̂_HEA from τ) at once, the own procs
        // leave and the episode stays live (OQ-337, R-T14-3).
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let mut n_ext = [0u8; N_ST];
        n_ext[StatusType::HEA.index()] = 1;
        let mut st = McState::default();
        let horizon = 20_000_000;
        init_external(&mut st, &n_ext, StatusSet::empty(), horizon);
        assert!(st.heat.live && st.heat.t_exp == horizon && st.heat.strip == 4);
        let mut cx = actx(ctx);
        cx.heat_inherit = InheritInputs { v: 0.0, f_inh: 0.0 };
        // The own proc has its own E^dot 0.9 and F 0.3: both replaced by the external source's (unset: 0).
        let mut p = proc(StatusType::HEA, 2.5, 100.0, 0);
        if let Some(s) = p.snap.as_mut() {
            s.elem_dot = 0.9;
            s.f_tick = 0.3;
        }
        let a = apply_one(&cx, &mut st, &p, 2_500_000, 0);
        assert!(a.delivered && !a.heat.unwrap().ignited);
        assert_eq!(
            st.heat.t_exp, horizon,
            "a join does not shorten the external episode"
        );
        let q = st.heat.pool[0].snap;
        assert_eq!((q.elem_dot, q.f_tick), (0.0, 0.0));
        // With T-26 set: v and F_inh.
        cx.heat_inherit = InheritInputs { v: 0.9, f_inh: 0.3 };
        apply_one(&cx, &mut st, &p, 2_500_000, 1);
        let q = st.heat.pool[1].snap;
        assert_eq!((q.elem_dot, q.f_tick), (0.9, 0.3));
        // Pulses 1 … 3 landed; detonation at 3.5 s with D̂_det = 6 s: pulses 4 … 9 (6), valued with the pool; not
        // the 17 pulses up to the horizon end (the provisional reading of R-T14-3).
        st.heat.next_pulse = 4;
        assert_eq!(heat::external_detonation_pulses(&st.heat, 3_500_000), 6);
        let per = heat::pulse_value(&ctx, &st.heat, i64::MAX, 1.0);
        let out = detonate(&ctx, &mut st, 3_500_000, 1.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, StatusType::HEA);
        assert!((out[0].1 - 6.0 * per).abs() < 1e-9);
        assert!(st.heat.live && st.heat.pool.is_empty() && st.heat.t_exp == horizon);
        assert!(st.heat.strip_steps.is_empty() && st.heat.strip == 4);
        // A second detonation with an empty own pool deals nothing.
        assert!(detonate(&ctx, &mut st, 4_000_000, 1.0).is_empty());
        // A normal episode ends at the detonation (down-steps scheduled).
        let mut st = McState::default();
        let cx = actx(ctx);
        apply_one(&cx, &mut st, &proc(StatusType::HEA, 0.0, 100.0, 0), 0, 0);
        assert_eq!(heat::remaining_pulses(&st.heat), 6);
        let out = detonate(&ctx, &mut st, 500_000, 1.0);
        assert_eq!(out.len(), 1);
        assert!(!st.heat.live);
        assert_eq!(heat::remaining_pulses(&st.heat), 0);
    }
    /// Builds the state of TV-03-41 up to the heavy at `tau_us`: external Heat over t_win = 20 s, one own Heat proc
    /// (S = 100, own E^dot 0.9 and F 0.3 that give way to the external first source's 0 and 0) at 0.5 s with status
    /// duration `sd`, and every pulse up to τ landed in P2. Returns the state and the own Heat landed so far.
    fn tv_03_41_state(ctx: &StageCtx<'_>, sd: f64, tau_us: i64) -> (McState, f64) {
        let mut n_ext = [0u8; N_ST];
        n_ext[StatusType::HEA.index()] = 1;
        let mut st = McState::default();
        init_external(&mut st, &n_ext, StatusSet::empty(), 20_000_000);
        let cx = actx(*ctx);
        let mut p = proc(StatusType::HEA, 0.5, 100.0, 0);
        p.duration = 6.0 * (1.0 + sd);
        if let Some(s) = p.snap.as_mut() {
            s.elem_dot = 0.9;
            s.f_tick = 0.3;
        }
        let a = apply_one(&cx, &mut st, &p, 500_000, 0);
        assert!(!a.heat.unwrap().ignited);
        let mut landed = 0.0;
        while heat::next_pulse_time(&st.heat).is_some_and(|t| t <= tau_us) {
            landed += heat::land_pulse(ctx, &mut st.heat, 1.0).unwrap().1;
        }
        (st, landed)
    }

    #[test]
    fn tv_03_41_harmony_detonation_with_external_heat() {
        // 03 TV-03-41 (E-3.15, OQ-337): every expected value of the vector.
        let rules = mini_rules();
        let ctx = StageCtx::new(&rules, CompatFlags::empty());
        let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
        // Heavy at 2.5 s, no procs of its own: pulses 1 and 2 landed (50.5 each), N_rem = 6, 303.0.
        let (mut st, landed) = tv_03_41_state(&ctx, 0.0, 2_500_000);
        assert!(close(landed, 101.0), "{landed}");
        assert!(close(
            heat::pulse_value(&ctx, &st.heat, 3_000_000, 1.0),
            50.5
        ));
        assert_eq!(heat::external_detonation_pulses(&st.heat, 2_500_000), 6);
        let out = detonate(&ctx, &mut st, 2_500_000, 1.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, StatusType::HEA);
        assert!(close(out[0].1, 303.0), "{}", out[0].1);
        // The proc leaves (n_HEA = 1, the external stack); the episode stays with t̂_exp at the window end, k_h = 4,
        // no down-step; later pulses deal nothing of the own proc.
        assert!(st.heat.pool.is_empty() && st.external[StatusType::HEA.index()] == 1);
        assert!(st.heat.live && st.heat.t_exp == 20_000_000 && st.heat.t_ign == 0);
        assert!(st.heat.strip == 4 && st.heat.strip_steps.is_empty());
        let mut after = 0.0;
        let mut st_late = st.clone();
        while let Some((_, v)) = heat::land_pulse(&ctx, &mut st_late.heat, 1.0) {
            after += v;
        }
        assert!(close(landed + out[0].1 + after, 404.0));
        // An own Heat proc at 3.2 s after the detonation joins the same episode (no ignition, no up-step) and lands
        // 50.5 at 4 … 20 (17 pulses, 858.5).
        let cx = actx(ctx);
        let a = apply_one(
            &cx,
            &mut st,
            &proc(StatusType::HEA, 3.2, 100.0, 0),
            3_200_000,
            9,
        );
        assert!(!a.heat.unwrap().ignited && st.heat.strip_steps.is_empty());
        let mut later = Vec::new();
        while let Some(x) = heat::land_pulse(&ctx, &mut st.heat, 1.0) {
            later.push(x);
        }
        let own: Vec<_> = later.iter().filter(|(_, v)| *v > 0.0).collect();
        assert_eq!(own.len(), 17);
        assert_eq!(own[0].0, 4_000_000);
        assert!(own.iter().all(|(_, v)| close(*v, 50.5)));
        assert!(close(own.iter().map(|(_, v)| v).sum::<f64>(), 858.5));

        // Without the heavy: pulses 1 … 20, 1010.0 (the horizon reading of R-T14-3 would detonate 18 at 2.5 s, 909.0).
        let (mut st, mut total) = tv_03_41_state(&ctx, 0.0, 2_500_000);
        assert_eq!(heat::remaining_pulses(&st.heat), 18);
        while let Some((_, v)) = heat::land_pulse(&ctx, &mut st.heat, 1.0) {
            total += v;
        }
        assert!(close(total, 1010.0));

        // Variants: SD = 0.5 (D_det = 9): N_rem = 9, 454.5; SD = 0.1 (D̂_det = 6.6 s): N_rem = 7, 353.5.
        for (sd, n, v) in [(0.5, 9, 454.5), (0.1, 7, 353.5)] {
            let (mut st, _) = tv_03_41_state(&ctx, sd, 2_500_000);
            assert_eq!(heat::external_detonation_pulses(&st.heat, 2_500_000), n);
            let out = detonate(&ctx, &mut st, 2_500_000, 1.0);
            assert!(close(out[0].1, v), "sd {sd}: {}", out[0].1);
        }
        // Heavy at 3.0 s: the pulse at 3 lands in P2 (50.5), then N_rem = 6 (pulses 4 … 9), 303.0.
        let (mut st, landed) = tv_03_41_state(&ctx, 0.0, 3_000_000);
        assert!(close(landed, 151.5));
        assert_eq!(heat::external_detonation_pulses(&st.heat, 3_000_000), 6);
        let out = detonate(&ctx, &mut st, 3_000_000, 1.0);
        assert!(close(out[0].1, 303.0));
        // The heavy applies its own Heat proc (S = 200, SD = 0, inheriting as above) in P4b at 2.5 s: pool value
        // (100 + 200 + 1) × 0.5 = 150.5, N_rem = 6, 903.0.
        let (mut st, _) = tv_03_41_state(&ctx, 0.0, 2_500_000);
        let mut h = proc(StatusType::HEA, 2.5, 200.0, 1);
        if let Some(s) = h.snap.as_mut() {
            s.elem_dot = 0.9;
            s.f_tick = 0.3;
        }
        apply_one(&actx(ctx), &mut st, &h, 2_500_000, 1);
        assert!(close(
            heat::pulse_value(&ctx, &st.heat, i64::MAX, 1.0),
            150.5
        ));
        assert_eq!(heat::external_detonation_pulses(&st.heat, 2_500_000), 6);
        let out = detonate(&ctx, &mut st, 2_500_000, 1.0);
        assert!(close(out[0].1, 903.0), "{}", out[0].1);

        // Without T-43: the proc at 0.5 s ignites its own episode (pulses at 1.5 and 2.5), E-3.14 counts the pulses
        // 3.5 … 6.5 (N_rem = 4) and ends it.
        let mut st = McState::default();
        apply_one(
            &actx(ctx),
            &mut st,
            &proc(StatusType::HEA, 0.5, 100.0, 0),
            500_000,
            0,
        );
        let times: Vec<i64> = std::iter::from_fn(|| {
            heat::next_pulse_time(&st.heat)
                .filter(|t| *t <= 2_500_000)
                .and_then(|_| heat::land_pulse(&ctx, &mut st.heat, 1.0).map(|x| x.0))
        })
        .collect();
        assert_eq!(times, vec![1_500_000, 2_500_000]);
        assert_eq!(heat::remaining_pulses(&st.heat), 4);
        let per = heat::pulse_value(&ctx, &st.heat, i64::MAX, 1.0);
        let out = detonate(&ctx, &mut st, 2_500_000, 1.0);
        assert!(close(out[0].1, 4.0 * per));
        assert!(!st.heat.live && st.heat.pool.is_empty());
    }
}
