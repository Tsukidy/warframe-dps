//! Application of procs to the run state (03 §6.2 insertion and replacement, §6.3 external stacks, §6.4 delivered
//! procs, §5.1 negative status duration, §8.6 Frozen (E-3.11), §8.7-§8.9 single-instance statuses, §8.10 ragdoll
//! (E-3.13), §9.7 DoT detonation (E-3.14), §13 the Magnetic break proc (E-3.10)). The functions change T16's
//! [`McState`] and report what the simulator must schedule (expiries, DoT ticks, Heat pulses, fuses, Frozen and
//! ragdoll ends) and the host hits that land at once; they are called in the phases of 03 §7.1 (P4b insertions, P1
//! expiries and thaws, P4d detonations). Owner: T14.

use smallvec::SmallVec;
use wfd_model::{N_ST, StatusSet, StatusType};

use crate::StageCtx;
use crate::instance::ProcApply;
use crate::mc::state::{BlastFuse, DotInst, HeatProc, McState, SingleState, StackEntry};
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
    /// The target cannot be ragdolled (`cc_immune`, or overguard present in this view or pass: 03 E-3.13).
    pub ragdoll_immune: bool,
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
                if !cx.ragdoll_immune {
                    let until = t_us + grid(RAGDOLL_DURATION);
                    st.ragdoll_until = Some(until);
                    out.ragdoll_until = Some(until);
                }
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
            out.heat = Some(heat::join(
                ctx,
                &mut st.heat,
                hp,
                t_us,
                cx.caps[i],
                cx.heat_inherit,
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
/// Returns the new entries (their expiries are P1 events).
pub fn thaw(
    cx: &ApplyCtx,
    st: &mut McState,
    t_us: i64,
    seq: &mut u64,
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
            t_expire_us: t_us + st.frozen_thaw_us,
            source: wfd_model::AttackIdx(0),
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
        t_expire_us: t_us + grid(d),
        source: wfd_model::AttackIdx(0),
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
        let h = &st.heat;
        let mut n_rem = 0u32;
        let mut m = h.next_pulse;
        while h.t_ign + i64::from(m) * crate::spec_constants::TIME_GRID_PER_S as i64 <= h.t_exp {
            n_rem += 1;
            m += 1;
        }
        let per = heat::pulse_value(ctx, h, i64::MAX, m_tick);
        heat::end(&mut st.heat, t_us);
        if n_rem > 0 {
            out.push((StatusType::HEA, f64::from(n_rem) * per));
        }
    }
    out
}

/// 03 §6.3: the external stacks N_ext,s of T-43 (T-06 folded in) at the start of a run: they never expire, are never
/// replaced, deal no damage and count everywhere; 0 on immune types; external Heat makes the episode live for the
/// whole window with k_h = 4 ([`heat::external`]).
pub fn init_external(st: &mut McState, n_ext: &[u8; N_ST], immune: StatusSet) {
    for s in StatusType::ALL {
        let i = s.index();
        st.external[i] = if immune.has(*s) { 0 } else { n_ext[i] };
    }
    if st.external[StatusType::HEA.index()] > 0 {
        heat::external(&mut st.heat);
    }
}
