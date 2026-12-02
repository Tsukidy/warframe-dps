//! Hit metrics (08 §10): `hit_infight` (one parent hit at the steady state, with the credited DoT `L_s` of E-8.14) and
//! `hit_fresh` (the first shot on the fresh target), and the tie-break `ammo_window`. Owner: T15a.
//!
//! The Heat credit `L_HEA = H_burst/λ_HEA` of `hit_infight` comes from `SteadyView::h` once T15b's E-8.8 window walk
//! fills it (`SteadyView::with_heat`); the Heat episode of `hit_fresh` is T15b's too: until then the functions report
//! them as pending (`HitOut::heat_pending`) for a unit with Heat procs.

use wfd_model::{N_ST, StatusType, View};

use crate::EvalCtx;
use crate::ev::dot::ProcCount;
use crate::ev::kernel::{ChildUnit, EvState, EventEv, event, event_unit, fresh_point, tick_side};
use crate::ev::poisson::LiveCount;
use crate::ev::steady::{SteadyView, durations_us};
use crate::mechanics::MechInst;
use crate::resolve::ResolvedAttack;
use crate::schedule::{Schedule, ShotRec, grid};

/// A hit metric with its parts (08 §10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitOut {
    /// The metric: direct + derived hits + copies + the credited DoT of the hit's procs.
    pub value: f64,
    /// The instances' damage.
    pub direct: f64,
    /// The credited DoT per status.
    pub dot: [f64; N_ST],
    /// The unit has Heat procs whose credit is T15b's (E-8.8): not in `value`.
    pub heat_pending: bool,
}

/// 08 §10 `hit_infight[v]`: the expected damage of one parent hit at the steady state, `D_per/n + Σ_s η_{s,hit}·L_s`
/// with `L_s` the expected landed damage of one proc at the steady state (Little's law of E-8.14): the period's damage
/// and credited DoT over its parent hits (the slots of the period). `None` for a period without hits.
pub fn hit_infight(burst: &SteadyView) -> Option<HitOut> {
    let n = burst.events.len();
    if n == 0 {
        return None;
    }
    let k = 1.0 / n as f64;
    let mut dot = [0.0; N_ST];
    for (d, s) in dot.iter_mut().zip(burst.dot_per) {
        *d = k * s;
    }
    // The Heat credit L_HEA = H/λ_HEA per Heat proc (08 §10): the period's Heat landed per parent hit, once T15b has
    // filled `h` (`SteadyView::with_heat`).
    if burst.h > 0.0 && burst.rho > 0.0 {
        dot[StatusType::HEA.index()] += k * burst.h * burst.t_per / burst.rho;
    }
    let direct = k * burst.d_per;
    Some(HitOut {
        value: direct + dot.iter().sum::<f64>(),
        direct,
        dot,
        heat_pending: burst.heat_pending,
    })
}

/// 08 §10 `hit_fresh[v]`: the expected damage of the first shot on the fresh target without zero-delay children:
/// [`hit_fresh_unit`] with none.
pub fn hit_fresh(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    shot: &ShotRec,
    view: View,
) -> HitOut {
    hit_fresh_unit(cx, ra, mechs, &[], shot, view)
}

/// 08 §10 `hit_fresh[v]`: the expected damage of the first shot on the fresh target: "all its instances at the first
/// fire time (pellets, zero-delay children, extra hits)" (`ev::kernel::event_unit`: the children after the pellets,
/// with the parents' procs as siblings, 08 §4.2) plus the credited DoT of their procs, every tick at its landing time
/// with the target state produced by that shot's procs alone (no later shot, normal expiry: a Viral proc of the shot
/// stops amplifying its ticks after D_VIR; a tick at the expiry time lands, 08 §4.3).
pub fn hit_fresh_unit(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    children: &[ChildUnit],
    shot: &ShotRec,
    view: View,
) -> HitOut {
    let fresh = EvState::fresh(ra, view);
    let ev = event_unit(cx, mechs, ra, shot, &fresh, view, children);
    hit_fresh_event(cx, ra, &ev, view)
}

/// [`hit_fresh_unit`] for a given event at the fresh state (its own instances and zero-delay children evaluated by
/// the caller; a child-only unit's first child event, `ev::kernel::child_event`): its damage plus the credited DoT of
/// its procs alone. Addition of T15b.
pub fn hit_fresh_event(cx: &EvalCtx, ra: &ResolvedAttack, ev: &EventEv, view: View) -> HitOut {
    let ctx = &cx.stage;
    let en = &cx.cs.enemy;
    let d_us = durations_us(cx, ra);
    let caps = if view == View::Overguard {
        ra.status.caps_og
    } else {
        ra.status.caps
    };
    let class = crate::enemy::InstanceClass {
        radial: ra.roles.contains(wfd_model::AttackRoles::RADIAL),
        melee: Some(ra.melee.is_some()),
        tick: true,
        ms_att: 1.0,
    };
    // The state at u produced by this event alone (its procs alive at u) and the external stacks; a tick at u = 0 is
    // the ELE/GAS tick 0 in P4c of the shot, after its P4b (03 §7.1), which sees the shot's procs.
    let alone = |u: i64| -> EvState {
        let mut p = fresh_point();
        p.n_ext = ra.status.n_ext;
        p.og_present = view == View::Overguard;
        let mut st = EvState::of(&p, ra, view);
        for s in 0..N_ST {
            let alive = d_us[s] == i64::MAX || u < d_us[s];
            if alive && u >= 0 {
                st.live[s] = LiveCount {
                    certain: ev.certain[s].round() as u32,
                    mu: (ev.eta[s] - ev.certain[s]).max(0.0),
                    z: 1.0 - ev.pi[s],
                    n_ext: ra.status.n_ext[s],
                    cap: caps[s],
                };
            }
        }
        st
    };
    let mut dot = [0.0; N_ST];
    for d in &ev.dots {
        let s = d.status.index();
        let side = tick_side(ctx, en, ra, d.status, class, view);
        for m in 0..d.ticks {
            let u = grid(d.delta + f64::from(m));
            let f = side.factor(ctx, ra, en, &alone(u));
            let tick = d.tick(f, &|_| f);
            dot[s] += tick * d.survival(ProcCount::ZERO, caps[s]);
        }
    }
    for s in [StatusType::ELE, StatusType::GAS] {
        let si = s.index();
        let Some(d0) = ev
            .dots
            .iter()
            .find(|d| d.status == s && d.group_plus_one > 0.0)
        else {
            continue;
        };
        let ax = d0.group_plus_one / d0.weight.max(f64::MIN_POSITIVE);
        let side = tick_side(ctx, en, ra, s, class, view);
        for m in 0..d0.ticks {
            let u = grid(d0.delta + f64::from(m));
            dot[si] += ax * ev.pi[si] * side.factor(ctx, ra, en, &alone(u));
        }
    }
    let direct = ev.damage() + ev.child.iter().sum::<f64>();
    HitOut {
        value: direct + dot.iter().sum::<f64>(),
        direct,
        dot,
        heat_pending: ev.heat_v > 0.0,
    }
}

/// 08 §10 `ammo_window`: Σ c_i over the shots with s_i ≤ t_win (grid, 06 §6.3).
pub fn ammo_window(sched: &Schedule, attack: wfd_model::AttackIdx, t_win: f64) -> f64 {
    let tw = grid(t_win);
    sched
        .shots
        .iter()
        .filter(|s| s.attack == attack && grid(s.fire) <= tw)
        .map(|s| s.cost)
        .sum()
}

/// The first shot of a unit's events for [`hit_fresh`] from its schedule (the record at the first fire time).
pub fn first_shot(sched: &Schedule) -> Option<&ShotRec> {
    sched.shots.first()
}

/// The event of one shot at the fresh state (for callers that combine units, 08 §9).
pub fn fresh_event(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    mechs: &[MechInst],
    shot: &ShotRec,
    view: View,
) -> EventEv {
    event(cx, mechs, ra, shot, &EvState::fresh(ra, view), view)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ev::kernel::tests::{Fixture, shot_at};
    use crate::ev::opt_kernel::Workspace;

    #[test]
    fn hit_fresh_of_the_worked_example() {
        // The first shot on the fresh Lancer (armor view): 750.0170 direct (00 §3.8 step 5) plus the Slash ticks of its
        // procs (Cinematic, 6 ticks of (143.7625·E[c] + 1)·0.5425 per proc, E[c] 2.0203224, η_SLA 1.9 × 0.26 × w_SLA).
        let f = Fixture::braton();
        let cx = f.cx();
        let shot = shot_at(f.ra.attack, 0, 0.0);
        let h = hit_fresh(&cx, &f.ra, &f.mechs(), &shot, View::Armor);
        assert!((h.direct - 750.0170).abs() < 5e-5);
        let eta = 1.9 * 0.26 * f.ra.status.w[StatusType::SLA.index()];
        let want = eta * 6.0 * (143.7625 * 2.0203224 + 1.0) * 0.35 * 1.55;
        let got = h.dot[StatusType::SLA.index()];
        assert!((got - want).abs() <= 1e-6 * want, "{got} {want}");
        assert!(!h.heat_pending);
    }

    #[test]
    fn hit_infight_is_the_steady_hit_with_its_credited_dot() {
        // One shot per period: hit_infight = dps_burst/EFR (direct + Little's-law DoT of the shot's procs).
        let f = Fixture::braton();
        let cx = f.cx();
        let mut ws = Workspace::new();
        let st = crate::ev::steady::steady_ranged(&cx, &f.ra, &f.mechs(), View::Armor, &mut ws)
            .expect("steady");
        let h = hit_infight(&st.burst).expect("hit");
        let per_shot = st.burst.dps / st.cycle.efr;
        assert!(
            (h.value - per_shot).abs() <= 1e-9 * per_shot,
            "{} {per_shot}",
            h.value
        );
    }
}
