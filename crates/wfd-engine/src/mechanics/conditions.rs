//! The condition-effect state machine of 04 E-4.8 for the MC run state (`McState.conditions`, one [`CondState`] per
//! condition id of `CompiledScenario.conditions`): stacks gained on trigger events (with the effect's chance drawn by
//! the simulator under `"eff/<effect key>"`), the three timer rules (`shared_lose_one`, `shared_lose_all`,
//! `independent`), refresh, the stack cap, `reset_on` counters and `consume_on` uses, and the read value
//! `v·stacks(τ⁻)·decay(τ)`. The simulator calls [`gain`] at a trigger event, [`next_expiry`] / [`expire`] for the P1
//! condition-expiry events, [`reset_event`] and [`consume`] at their events, and reads [`stacks`] (the
//! `StateVar::CondStacks` value) before each instance. The EV forms are 04 E-4.9 / 08 E-8.15 (T15a, T15b). Times are
//! on the µs grid (08 E-8.0a). Owner: T14.

use wfd_model::{StackModel, StackTimer};

use crate::mc::state::CondState;
use crate::schedule::grid;

/// The stack cap m (`None` for an unbounded user count, 04 §4.2 `max_stacks = none`).
fn cap(m: &StackModel) -> Option<usize> {
    (!m.unbounded).then_some(usize::from(m.max))
}

/// D̂ of the stacks (µs), `None` without expiry (D = 0: no expiry in every class, 04 §4.2, DC-21).
fn dur_us(m: &StackModel) -> Option<i64> {
    (m.duration > 0.0).then(|| grid(m.duration))
}

/// The live stack count (the `StateVar::CondStacks` value, 04 E-4.8).
pub fn stacks(st: &CondState) -> u16 {
    u16::try_from(st.stacks.len()).unwrap_or(u16::MAX)
}

/// 04 E-4.8 on a trigger event at grid time `t_us` that succeeded its chance draw: ignored while active with
/// `no_refresh_while_active`; `stacks ← min(m, stacks + g)`; a shared timer restarts for every stack at `τ + D`; an
/// independent timer is added per gained stack, the oldest replaced at the cap.
pub fn gain(st: &mut CondState, m: &StackModel, t_us: i64) {
    if m.refresh == wfd_model::Refresh::NoRefreshWhileActive && !st.stacks.is_empty() {
        return;
    }
    let exp = dur_us(m).map_or(i64::MAX, |d| t_us + d);
    match m.stack_timer {
        StackTimer::Independent => {
            for _ in 0..m.gain.max(1) {
                if let Some(c) = cap(m)
                    && st.stacks.len() >= c
                {
                    if c == 0 {
                        return;
                    }
                    // At the cap the oldest timer is replaced (the earliest expiry of equal-duration stacks).
                    let (i, _) = st
                        .stacks
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, e)| **e)
                        .expect("a full stack list");
                    st.stacks.remove(i);
                }
                st.stacks.push(exp);
            }
        }
        StackTimer::SharedLoseOne | StackTimer::SharedLoseAll => {
            let n = st.stacks.len() + usize::from(m.gain.max(1));
            let n = cap(m).map_or(n, |c| n.min(c));
            st.stacks.clear();
            st.stacks.extend(std::iter::repeat_n(exp, n));
        }
    }
    st.decay_at = Some(t_us);
}

/// The next expiry time of the state (a P1 condition-expiry event), if any.
pub fn next_expiry(st: &CondState) -> Option<i64> {
    st.stacks.iter().copied().filter(|t| *t != i64::MAX).min()
}

/// 04 E-4.8 at an expiry τ_e = `t_us` (P1): `shared_lose_one` loses one stack and restarts the timer for the rest at
/// `τ_e + D`; `shared_lose_all` loses every stack; `independent` loses the stacks whose own timer ends now.
pub fn expire(st: &mut CondState, m: &StackModel, t_us: i64) {
    if next_expiry(st).is_none_or(|t| t > t_us) {
        return;
    }
    match m.stack_timer {
        StackTimer::SharedLoseOne => {
            st.stacks.pop();
            let exp = dur_us(m).map_or(i64::MAX, |d| t_us + d);
            for e in st.stacks.iter_mut() {
                *e = exp;
            }
        }
        StackTimer::SharedLoseAll => st.stacks.clear(),
        StackTimer::Independent => st.stacks.retain(|e| *e > t_us),
    }
}

/// Every expiry due at or before `t_us`, in order (a walk to `t_us` without trigger events).
pub fn advance(st: &mut CondState, m: &StackModel, t_us: i64) {
    while let Some(t) = next_expiry(st) {
        if t > t_us {
            break;
        }
        expire(st, m, t);
    }
}

/// 04 E-4.8 `reset_on = (kind, k)`: one event of the kind; at the k-th the stacks return to 0.
pub fn reset_event(st: &mut CondState, m: &StackModel) {
    let Some(r) = &m.reset_on else { return };
    st.resets += 1;
    if st.resets >= u32::from(r.count.max(1)) {
        st.resets = 0;
        st.stacks.clear();
    }
}

/// 04 E-4.8 `consume_on`: after the qualifying use read the value (Secondary Surge's next shot, even a miss; the
/// k-th of `next_shots(k)`), the stacks return to 0.
pub fn consume(st: &mut CondState, m: &StackModel) {
    let k = match m.consume_on {
        wfd_model::ConsumeOn::None => return,
        wfd_model::ConsumeOn::NextShot | wfd_model::ConsumeOn::NextHeavy => 1,
        wfd_model::ConsumeOn::NextShots(k) => u32::from(k.max(1)),
    };
    st.uses += 1;
    if st.uses >= k {
        st.uses = 0;
        st.stacks.clear();
    }
}

/// `TriggerId::CountWithin { of, n, window }` (04 `hits_within(k, Δt)`: Final Tap, Triple Tap, Sudden Justice; Combat
/// Reload's "5 pellets of one shot are headshots" with Δt = 0, 04 §5.3, contract review DC-10): called at each event
/// of `of` (one per hit unit of the condition's `hit_unit`) at grid time `t_us`; the trigger fires when the event
/// makes `n` events within the last `window` seconds (inclusive: events at `t − Δt` count, so pellets of one shot,
/// which land at one time, count together with Δt = 0). A firing does not consume its events: every event that is the
/// n-th or a later one within Δt fires (04 E-4.9, OQ-443, Decision UNVERIFIED; changed by T15b from T14's consuming
/// reading, made while 04 was silent, CONTRACTS.md "T15b"). The simulator then calls [`gain`] (with the effect's
/// chance draw) for the condition.
pub fn count_within(st: &mut CondState, t_us: i64, n: u8, window: f64) -> bool {
    let from = t_us - grid(window.max(0.0));
    st.window.retain(|t| *t >= from);
    st.window.push(t_us);
    st.window.len() >= usize::from(n.max(1))
}

/// The read value factor `stacks(τ⁻)·decay(τ)` of 04 E-4.8 (multiply by v): decay 1, `linear`
/// `1 − (τ − τ_trigger)/D`, `idle` `1 − rate·max(0, τ − τ_last − t_idle)` floored at 0. Garuda's decay (04 §3.1) is
/// the ability's and reads 1 here.
pub fn value(st: &CondState, m: &StackModel, t_us: i64) -> f64 {
    let n = f64::from(stacks(st));
    let since = st.decay_at.map_or(0.0, |t0| {
        (t_us - t0).max(0) as f64 / crate::spec_constants::TIME_GRID_PER_S
    });
    let decay = match m.decay {
        wfd_model::ValueDecay::None | wfd_model::ValueDecay::Garuda => 1.0,
        wfd_model::ValueDecay::Linear if m.duration > 0.0 => (1.0 - since / m.duration).max(0.0),
        wfd_model::ValueDecay::Linear => 1.0,
        wfd_model::ValueDecay::Idle { t_idle, rate } => {
            (1.0 - rate * (since - t_idle).max(0.0)).max(0.0)
        }
    };
    n * decay
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(max: u16, duration: f64, timer: StackTimer) -> StackModel {
        serde_json::from_value(serde_json::json!({ "max": max, "duration": duration }))
            .map(|mut m: StackModel| {
                m.stack_timer = timer;
                m
            })
            .expect("a stack model")
    }

    #[test]
    fn count_within_of_the_04_catalogue_rows() {
        // Final Tap `hits_within(4, 0.05)` per pellet (04 §5.12 row): hits at 0, 20, 40 ms do not fire; the 4th at
        // 50 ms does (the first at exactly t − Δt counts); the count then starts over.
        let mut st = CondState::default();
        let ms = |x: i64| x * 1000;
        assert!(!count_within(&mut st, ms(0), 4, 0.05));
        assert!(!count_within(&mut st, ms(20), 4, 0.05));
        assert!(!count_within(&mut st, ms(40), 4, 0.05));
        assert!(count_within(&mut st, ms(50), 4, 0.05));
        // A firing keeps its hits (04 E-4.9, OQ-443): a 5th hit at 60 ms is the 4th within 50 ms and fires again; one
        // at 115 ms has only the 60 ms hit with it.
        assert_eq!(st.window.len(), 4);
        assert!(count_within(&mut st, ms(60), 4, 0.05));
        assert!(!count_within(&mut st, ms(115), 4, 0.05));
        // Triple Tap `hits_within(2, 0.02)`: hits 30 ms apart never fire; 10 ms apart do.
        let mut st = CondState::default();
        assert!(!count_within(&mut st, ms(0), 2, 0.02));
        assert!(!count_within(&mut st, ms(30), 2, 0.02));
        assert!(count_within(&mut st, ms(40), 2, 0.02));
        // Sudden Justice `hits_within(2, 0.2)`: a hit leaves the window after 0.2 s.
        let mut st = CondState::default();
        assert!(!count_within(&mut st, ms(0), 2, 0.2));
        assert!(!count_within(&mut st, ms(201), 2, 0.2));
        assert!(count_within(&mut st, ms(400), 2, 0.2));
        // Combat Reload `count_within(on_headshot, 5, 0)` per pellet: 5 headshot pellets of one shot (one time) fire
        // once; 4 of one shot and 1 of the next do not.
        let mut st = CondState::default();
        let fired = (0..5)
            .filter(|_| count_within(&mut st, ms(100), 5, 0.0))
            .count();
        assert_eq!(fired, 1);
        let mut st = CondState::default();
        for _ in 0..4 {
            assert!(!count_within(&mut st, ms(100), 5, 0.0));
        }
        assert!(!count_within(&mut st, ms(150), 5, 0.0));
    }

    #[test]
    fn tv_04_14_galvanized_shot_shared_lose_one() {
        // TV-04-14: 3 stacks at t = 0, no further kills, shared_lose_one, D = 14 s: 3 at 0 and 13.9, 2 at 14 and 27.9,
        // 1 at 28 and 41.9, 0 at 42 (b_co 1.2, 0.8, 0.4).
        let m = model(3, 14.0, StackTimer::SharedLoseOne);
        let mut st = CondState::default();
        for _ in 0..3 {
            gain(&mut st, &m, 0);
        }
        let at = |t: f64| {
            let mut s = st.clone();
            advance(&mut s, &m, grid(t));
            stacks(&s)
        };
        assert_eq!(
            [
                at(0.0),
                at(13.9),
                at(14.0),
                at(27.9),
                at(28.0),
                at(41.9),
                at(42.0)
            ],
            [3, 3, 2, 2, 1, 1, 0]
        );
        assert!((0.4 * value(&st, &m, 0) - 1.2).abs() < 1e-12);
    }

    #[test]
    fn tv_04_14_galvanized_scope_independent() {
        // TV-04-14: stacks gained at 0, 1, 2, 3, 4 (independent, 12 s, max 5): 4 at 12.5; with the weak-point part
        // CC_rel = 1.20 + 4 × 0.40 = 2.80.
        let m = model(5, 12.0, StackTimer::Independent);
        let mut st = CondState::default();
        for t in 0..5 {
            advance(&mut st, &m, grid(f64::from(t)));
            gain(&mut st, &m, grid(f64::from(t)));
        }
        advance(&mut st, &m, grid(12.5));
        assert_eq!(stacks(&st), 4);
        assert!((1.20 + 0.40 * f64::from(stacks(&st)) - 2.80).abs() < 1e-12);
    }

    #[test]
    fn shared_lose_all_refresh_reset_and_consume() {
        let mut m = model(5, 10.0, StackTimer::SharedLoseAll);
        let mut st = CondState::default();
        gain(&mut st, &m, 0);
        gain(&mut st, &m, grid(5.0));
        advance(&mut st, &m, grid(14.9));
        assert_eq!(stacks(&st), 2, "the second gain restarted the shared timer");
        advance(&mut st, &m, grid(15.0));
        assert_eq!(stacks(&st), 0);
        // no_refresh_while_active: a gain while active is ignored.
        m.refresh = wfd_model::Refresh::NoRefreshWhileActive;
        gain(&mut st, &m, 0);
        gain(&mut st, &m, grid(5.0));
        assert_eq!(next_expiry(&st), Some(grid(10.0)));
        // consume_on next_shots(2) and reset_on count 2.
        m.consume_on = wfd_model::ConsumeOn::NextShots(2);
        consume(&mut st, &m);
        assert_eq!(stacks(&st), 1);
        consume(&mut st, &m);
        assert_eq!(stacks(&st), 0);
    }
}
