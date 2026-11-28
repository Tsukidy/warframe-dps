//! Run-length form of a schedule (engine.md §5): maximal runs of shots with constant spacing and equal fields other
//! than time; a 20 s rifle window is about 3-10 segments. `WindowExact` visits every shot; `WindowFast` and `Bound`
//! work per segment (engine.md §7.2). Owner: T08a.

use crate::schedule::{ShotRec, grid};

/// A run of evenly spaced, otherwise equal shots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    /// Index of the first shot in `Schedule.shots`.
    pub first: u32,
    /// Number of shots.
    pub len: u32,
    /// Fire time of the first shot (s).
    pub start: f64,
    /// Spacing between consecutive shots (s; 0 for a single shot).
    pub spacing: f64,
}

/// The maximal segments of a shot list. T08a.
///
/// Consecutive shots join a run while every field other than the time and the positional counters is equal (attack,
/// magazine, cost, flags, rate, Kohm pellets, Peacemaker burst, ramp level, the melee fields and the flight time
/// h − s on the grid) and their fire-time difference equals the run's spacing on the grid of 06 E-6.11 (CD-14). The
/// positional fields (index, cycle start, fire and hit times, index in magazine, ammo before and after, burst number
/// and position, spool index) vary inside a run. The runs are taken greedily from the first shot, so they cover the
/// list in order.
pub fn segments(shots: &[ShotRec]) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < shots.len() {
        let mut len = 1usize;
        let mut spacing = 0.0;
        if i + 1 < shots.len() && same_fields(&shots[i], &shots[i + 1]) {
            spacing = shots[i + 1].fire - shots[i].fire;
            let g = grid(spacing);
            len = 2;
            while i + len < shots.len()
                && same_fields(&shots[i + len - 1], &shots[i + len])
                && grid(shots[i + len].fire - shots[i + len - 1].fire) == g
            {
                len += 1;
            }
        }
        out.push(Segment {
            first: u32::try_from(i).unwrap_or(u32::MAX),
            len: u32::try_from(len).unwrap_or(u32::MAX),
            start: shots[i].fire,
            spacing,
        });
        i += len;
    }
    out
}

/// Bit equality of two f64 fields (the schedule computes equal values the same way).
fn eq(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

/// Every field of two shots other than time and the positional counters is equal.
fn same_fields(a: &ShotRec, b: &ShotRec) -> bool {
    a.attack == b.attack
        && a.mag == b.mag
        && a.flags == b.flags
        && a.peacemaker_burst == b.peacemaker_burst
        && eq(a.cost, b.cost)
        && eq(a.rate, b.rate)
        && eq(a.pellets, b.pellets)
        && eq(a.ramp, b.ramp)
        && eq(a.strike_mult, b.strike_mult)
        && eq(a.combo, b.combo)
        && eq(a.weight, b.weight)
        && a.melee == b.melee
        && grid(a.hit - a.fire) == grid(b.hit - b.fire)
}
