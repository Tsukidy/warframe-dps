//! The timeline of one run (08 §8.9): per parent hit the time, damage on the view, crit tier and c_k, effective armor
//! and DR, stance and combo multipliers, extra hits, statuses applied, one-tick DoT values, live stacks before the
//! hit; reloads and Heat episodes interleaved by time. The run is pass V of run `req.run` under `req.seed` (the
//! E-8.16 key of every draw), so it replays the MC run of that seed (API-1, C-32). Owner: T16.

use std::collections::BTreeMap;

use smallvec::SmallVec;
use wfd_model::api::{ExtraHitRecord, HeatEpisode, HitFlag, ReloadRecord, Timeline, TimelineHit};
use wfd_model::{AttackIdx, N_ST, StatusType};

use crate::StageCtx;
use crate::enemy::armor_dr;
use crate::outputs::SourceKind;
use crate::schedule::{ReloadRec, ShotFlags};
use crate::status::dot::{dot_tick, is_damaging};

/// One parent hit as the pass records it.
#[derive(Debug, Clone, PartialEq)]
pub struct HitLog {
    /// Time (s).
    pub t: f64,
    /// Damage on the view.
    pub damage: f64,
    /// Crit tier k.
    pub k: u32,
    /// c_k.
    pub c: f64,
    /// A_eff before the hit.
    pub armor_eff: f64,
    /// S_j or H_j of a melee hit.
    pub strike_mult: Option<f64>,
    /// M_h of a heavy hit.
    pub heavy_m: Option<f64>,
    /// The instance's own procs per status.
    pub procs: [u8; N_ST],
    /// Procs the mechanics added (Primary Debilitate's components among them).
    pub added: SmallVec<[StatusType; 2]>,
    /// Live stacks before the hit (game order, CD-04).
    pub stacks: [u8; N_ST],
    /// The record's flags.
    pub flags: ShotFlags,
    /// The DoT seed of the hit's own procs (c_k and the G factor applied).
    pub seed: f64,
    /// The attack.
    pub attack: AttackIdx,
    /// Extra hits after it: (source, damage on the view).
    pub extra: Vec<(SourceKind, f64)>,
}

/// What one pass records for the timeline.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineLog {
    /// Parent hits in processing order.
    pub hits: Vec<HitLog>,
    /// Heat episodes: ignition and end (s).
    pub heat: Vec<(f64, Option<f64>)>,
    /// The hit limit cut the log.
    pub truncated: bool,
}

impl TimelineLog {
    /// Appends a parent hit.
    pub fn push_hit(&mut self, h: HitLog) {
        self.hits.push(h);
    }

    /// Appends an extra hit to the last parent hit.
    pub fn push_extra(&mut self, source: SourceKind, damage: f64) {
        if let Some(h) = self.hits.last_mut() {
            h.extra.push((source, damage));
        }
    }

    /// A Heat episode ignites at `t`.
    pub fn heat_ignite(&mut self, t: f64) {
        self.heat.push((t, None));
    }

    /// The live Heat episode ends at `t`.
    pub fn heat_end(&mut self, t: f64) {
        if let Some(e) = self.heat.iter_mut().rev().find(|e| e.1.is_none()) {
            e.1 = Some(t);
        }
    }
}

/// The `kind` label of an extra hit (`TimelineHit.extra_hits`): the effect key of its mechanic when known.
fn extra_kind(source: SourceKind, keys: &dyn Fn(SourceKind) -> Option<Box<str>>) -> Box<str> {
    keys(source).unwrap_or_else(|| match source {
        SourceKind::Duplicate => "duplicate".into(),
        SourceKind::Child(_) => "child".into(),
        _ => "extra_hit".into(),
    })
}

/// The 08 §8.9 timeline from a pass's log: hits numbered from 1 in time order, the one-tick weapon-side value of each
/// damaging proc applied (E-13 with the hit's seed), live stacks before the hit, the armor DR at A_eff, the reload
/// records of the schedule up to the end, the Heat episodes (an episode still live at the end closes there).
pub fn build(
    ctx: &StageCtx,
    log: &TimelineLog,
    reloads: &[ReloadRec],
    duration: f64,
    keys: &dyn Fn(SourceKind) -> Option<Box<str>>,
) -> Timeline {
    let hits = log
        .hits
        .iter()
        .enumerate()
        .map(|(n, h)| {
            let mut tick_values = BTreeMap::new();
            let mut applied = Vec::new();
            for s in StatusType::ALL {
                if h.procs[s.index()] > 0 {
                    applied.push(*s);
                    if is_damaging(*s) && *s != StatusType::BLA {
                        let snap = crate::status::dot::ProcSnapshot {
                            seed: h.seed,
                            elem_dot: 0.0,
                            f_tick: 0.0,
                            a_sd: 0.0,
                            a_sd_type: 0.0,
                            v_sd: 1.0,
                            m_og: 1.0,
                            t_proc: h.t,
                            ticks: 1,
                            mbd: 0.0,
                            plus_one: true,
                        };
                        tick_values.insert(*s, dot_tick(ctx, &snap, *s));
                    }
                }
            }
            let mut stacks = BTreeMap::new();
            for s in StatusType::ALL {
                let n = h.stacks[s.index()];
                if n > 0 {
                    stacks.insert(*s, u16::from(n));
                }
            }
            let mut flags = Vec::new();
            if h.flags.contains(ShotFlags::FIRST) {
                flags.push(HitFlag::First);
            }
            if h.flags.contains(ShotFlags::LAST) {
                flags.push(HitFlag::Last);
            }
            if h.flags.contains(ShotFlags::AFTER_RELOAD) {
                flags.push(HitFlag::AfterReload);
            }
            TimelineHit {
                n: u32::try_from(n + 1).unwrap_or(u32::MAX),
                t: h.t,
                damage: h.damage,
                crit_tier: u8::try_from(h.k).unwrap_or(u8::MAX),
                crit_mult: Some(h.c),
                armor_eff: (h.armor_eff > 0.0).then_some(h.armor_eff),
                armor_reduction: (h.armor_eff > 0.0).then(|| armor_dr(h.armor_eff)),
                stance_mult: h.strike_mult,
                heavy_combo_mult: h.heavy_m,
                extra_hits: h
                    .extra
                    .iter()
                    .map(|(s, d)| ExtraHitRecord {
                        kind: extra_kind(*s, keys),
                        damage: *d,
                    })
                    .collect(),
                statuses_applied: applied,
                statuses_added: h.added.to_vec(),
                tick_values,
                stacks,
                flags,
            }
        })
        .collect();
    let reloads = reloads
        .iter()
        .filter(|r| r.start <= duration)
        .map(|r| ReloadRecord {
            n: r.index,
            start: r.start,
            end: r.end,
        })
        .collect();
    let heat_episodes = log
        .heat
        .iter()
        .map(|(a, b)| HeatEpisode {
            ignition: *a,
            end: b.unwrap_or(duration),
        })
        .collect();
    Timeline {
        duration,
        hits,
        reloads,
        heat_episodes,
        truncated: log.truncated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heat_episodes_close_at_their_end_or_the_duration() {
        let mut log = TimelineLog::default();
        log.heat_ignite(1.0);
        log.heat_end(7.0);
        log.heat_ignite(9.0);
        let rules = crate::test_support::mini_rules();
        let ctx = StageCtx::new(&rules, wfd_model::CompatFlags::empty());
        let t = build(&ctx, &log, &[], 20.0, &|_| None);
        assert_eq!(t.heat_episodes.len(), 2);
        assert!((t.heat_episodes[0].end - 7.0).abs() < 1e-12);
        assert!((t.heat_episodes[1].end - 20.0).abs() < 1e-12);
    }
}
