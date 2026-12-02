//! The `WindowFast` fidelity (engine.md §7.2): the window walk of 08 E-8.12 with the kernel evaluated only at nodes,
//! the other events holding their node's procs and taking their damage and their ticks by interpolation in time
//! between the nodes around them; `WindowExact` at 64 shots or fewer and for the units the plan does not cover. Tested
//! ≤ ε = 0.5 % from `WindowExact` (`tests/properties.rs` `fast_error`). Owner: T15c.
//!
//! **Pieces.** The shots of one firing root are cut where the per-shot quantities stop being smooth (engine.md §7.2:
//! "breakpoints at segment ends, segment ends + D_s, and Heat-ramp steps"): at the first shot of every magazine
//! (06 E-6.11), where the shot record's kernel inputs change (the first- and last-shot marks of 06 §6.1, the Kohm
//! pellets of 06 E-6.18, the beam ramp of 06 §7.1, the weight, the Peacemaker burst, the strike multiplier: a ramp or
//! a spool is walked shot by shot), at the first shot after `s + D_s` and `e + D_s` for the first shot s and the last
//! shot e of every magazine and every distinct duration D_s of a status the unit can apply (the live count of E-8.4
//! stops ramping, or the previous magazine's procs expire), and at the Heat strip's up steps `t_0 + j·h_up` (03 E-3.8,
//! E-8.6). The first and the last event of every piece are nodes.
//!
//! **Nodes.** Inside a piece the walk forms every event's state (E-8.4, E-8.5/E-8.6, E-8.9 step 5, E-8.15; cheap next
//! to the kernel event) and makes it a node when it moved by more than [`crate::spec_constants::FAST_STATE_TOL`] from the last node's
//! ([`StateSummary`]: live-count means and presences, Heat presence and strip, flat strip, condition values): the
//! smooth pieces of engine.md §7.2 with nodes placed where the state curves (a status saturating at its cap before
//! D_s), instead of a fixed three Gauss-Legendre nodes, which miss such a kink (a 1.7 % error on the fixture's Furis
//! Incarnon, measured).
//!
//! **Walk.** `ev::window_exact::window_walk` with the plan: a node is walked as in `WindowExact` (the kernel event with
//! the gate splits and dynamic terms); a held event records the procs (η, π, c, durations, ragdoll entry, Heat
//! quantities, condition triggers) of the last node, so the live counts, the Heat track and the condition chains of
//! later events see every shot of the schedule. After the walk each held event's direct damage is the linear
//! interpolation in time of the nodes before and after it in its piece ([`FastPlan::interpolation`]), and each of its
//! ticks (E-8.11, the "+1" groups among the nodes' registrations) the same interpolation of the nodes' ticks at the same
//! offset after their own times, landed at its own landing point (the window edge of 08 §4.6 from its own time). The
//! Heat pool (E-8.8), the uptime curves and the crit tiers are the walk's over every record.
//!
//! **Not covered** (the exact walk runs): several firing roots, delayed child events, melee schedules, gauge-gated
//! attacks, sniper combos (06 E-6.16a: per-shot jumps), `counter_bonus` counters (the walk's counter chain reads each
//! event's own state), schedules of 64 shots or fewer.

use smallvec::SmallVec;
use wfd_model::{N_ST, StatusType};

use crate::ev::group::{EventKind, UnitPrep};
use crate::ev::opt_kernel::Workspace;
use crate::ev::steady::durations_us;
use crate::ev::window_exact::{WalkOpts, WindowOut, WindowReq, window_walk};
use crate::schedule::grid;
use crate::spec_constants::FAST_MIN_SHOTS;
use crate::status::rules::{heat_up_interval, sd_eff};

/// The plan of one `WindowFast` walk: per walked event (the order of `UnitPrep::events`), its piece and whether it is
/// a forced node (the first and the last event of every piece). The walk adds a node wherever the state moved by more
/// than [`crate::spec_constants::FAST_STATE_TOL`] since the last node ([`StateSummary`]) and interpolates the rest ([`FastPlan::interpolation`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FastPlan {
    /// Per event: its piece.
    piece: Vec<u32>,
    /// Per event: a forced node.
    forced: Vec<bool>,
}

/// The interpolation of a finished `WindowFast` walk: per event, `(node, weight)` of its damage and ticks (linear in
/// time between the nodes before and after it in its piece); empty for a node.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Interp {
    interp: Vec<SmallVec<[(usize, f64); 2]>>,
    nodes: usize,
}

impl Interp {
    /// The interpolation of event `k`; `None` for a node.
    pub fn interp_of(&self, k: usize) -> Option<&[(usize, f64)]> {
        self.interp
            .get(k)
            .filter(|v| !v.is_empty())
            .map(|v| v.as_slice())
    }

    /// Event `k` was evaluated by the kernel.
    pub fn is_node(&self, k: usize) -> bool {
        self.interp_of(k).is_none()
    }

    /// The number of nodes (kernel evaluations) of the walk.
    pub fn nodes(&self) -> usize {
        self.nodes
    }
}

/// The state a node is compared by (08 E-8.3, E-8.5, E-8.9): per status that the walk has seen active, the expected
/// count before its cap (N_c + μ) and P(no own proc live) (Z, or 0 with a certain proc); the Heat presence and its
/// strip law's probability of a full strip; the flat strip; the class (b) condition values. Cheap next to the capped
/// means (no zero-truncated λ is solved).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateSummary {
    count: [f64; N_ST],
    none: [f64; N_ST],
    heat: (f64, f64),
    s_flat: f64,
    cond: [f64; crate::ev::kernel::MAX_COND_VARS],
}

impl StateSummary {
    /// The summary of a consumer's state.
    pub fn of(es: &crate::ev::kernel::EvState, active: &[bool; N_ST]) -> StateSummary {
        let mut count = [0.0; N_ST];
        let mut none = [1.0; N_ST];
        for s in 0..N_ST {
            if active[s] {
                let l = &es.live[s];
                count[s] = f64::from(l.certain) + l.mu;
                none[s] = if l.certain > 0 { 0.0 } else { l.z };
            }
        }
        let strip = es.heat.strip();
        StateSummary {
            count,
            none,
            heat: (es.heat.presence(), strip[4]),
            s_flat: es.point.s_flat,
            cond: es.point.cond_stacks,
        }
    }

    /// The largest relative move between two states: |Δ count|/max(1, count), |Δ Z|, the Heat presence and full-strip
    /// probability, the flat strip and the condition values relative to max(1, value).
    pub fn distance(&self, o: &StateSummary) -> f64 {
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs().max(1.0);
        let mut d = 0.0f64;
        for s in 0..N_ST {
            d = d
                .max(rel(self.count[s], o.count[s]))
                .max((self.none[s] - o.none[s]).abs());
        }
        d = d
            .max((self.heat.0 - o.heat.0).abs())
            .max((self.heat.1 - o.heat.1).abs())
            .max(rel(self.s_flat, o.s_flat));
        for (a, b) in self.cond.iter().zip(&o.cond) {
            d = d.max(rel(*a, *b));
        }
        d
    }
}

impl FastPlan {
    /// The plan of `unit` over [0, t_win], or `None` when the unit is not covered (module doc) or has at most
    /// [`FAST_MIN_SHOTS`] shots in the window (`WindowExact` then).
    pub fn new(unit: &UnitPrep, t_win: f64) -> Option<FastPlan> {
        if unit.firing.len() != 1 || crate::ev::window_exact::has_counters(unit) {
            return None;
        }
        let fp = &unit.firing[0];
        let root = unit.attacks.get(fp.pos)?;
        let ra = &root.ra;
        if !root.member
            || ra.melee.is_some()
            || ra.firing.gauge_gated
            || ra.firing.sched.sniper.is_some()
        {
            return None;
        }
        let events = unit.events(grid(t_win).max(0));
        if events.len() <= FAST_MIN_SHOTS {
            return None;
        }
        let mut shots: Vec<usize> = Vec::with_capacity(events.len());
        for e in &events {
            match e.kind {
                EventKind::Shot { firing: 0, shot } => shots.push(shot),
                _ => return None,
            }
        }
        let sched = &fp.sched;
        if shots
            .iter()
            .any(|i| sched.shots.get(*i).is_none_or(|s| s.attack != ra.attack))
        {
            return None;
        }
        // The distinct durations of the statuses the unit's attacks can apply (their zero-delay children included).
        let mut durs: SmallVec<[i64; 8]> = SmallVec::new();
        for (p, ua) in unit.attacks.iter().enumerate() {
            let d = durations_us(&unit.cx(p), &ua.ra);
            for (s, ds) in d.iter().enumerate() {
                let can = ua.ra.status.w[s] > 0.0 || ua.ra.status.n_ext[s] > 0;
                if can && *ds > 0 && *ds < i64::MAX / 4 && !durs.contains(ds) {
                    durs.push(*ds);
                }
            }
        }
        let t_of = |k: usize| events[k].t;
        let mag_of = |k: usize| sched.shots[shots[k]].mag;
        // Breakpoints (module doc).
        let mut cuts: Vec<i64> = Vec::new();
        let mut first = 0usize;
        for k in 1..=shots.len() {
            if k == shots.len() || mag_of(k) != mag_of(k - 1) {
                let (s, e) = (t_of(first), t_of(k - 1));
                for d in &durs {
                    cuts.push(s + d);
                    cuts.push(e + d);
                }
                first = k;
            }
        }
        let h = StatusType::HEA.index();
        if unit
            .attacks
            .iter()
            .any(|a| a.ra.status.w[h] > 0.0 && a.ra.status.n_ext[h] == 0)
        {
            let up = grid(heat_up_interval(sd_eff(ra.status.sd, ra.status.sd_type[h])));
            for j in 1..=4 {
                cuts.push(t_of(0) + j * up);
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        // The shot record's kernel inputs (06 §6.1 marks, 06 E-6.18 Kohm pellets, 06 §7.1 beam ramp, the weight, the
        // Peacemaker burst, the strike multiplier): a change is a breakpoint (a ramp or a spool is walked shot by shot).
        let sig = |k: usize| {
            let s = &sched.shots[shots[k]];
            (
                s.flags.0,
                s.pellets.to_bits(),
                s.ramp.to_bits(),
                s.weight.to_bits(),
                s.peacemaker_burst,
                s.strike_mult.to_bits(),
            )
        };
        // Pieces: maximal runs of events with no magazine start, no change of the shot record's kernel inputs and no
        // cut in (t_{k−1}, t_k].
        let mut pieces: Vec<(usize, usize)> = Vec::new();
        let mut start = 0usize;
        for k in 1..=shots.len() {
            let split = k == shots.len() || mag_of(k) != mag_of(k - 1) || sig(k) != sig(k - 1) || {
                let (a, b) = (t_of(k - 1), t_of(k));
                let i = cuts.partition_point(|c| *c <= a);
                i < cuts.len() && cuts[i] <= b
            };
            if split {
                pieces.push((start, k));
                start = k;
            }
        }
        let n = shots.len();
        let mut plan = FastPlan {
            piece: vec![0; n],
            forced: vec![false; n],
        };
        for (p, (a, b)) in pieces.into_iter().enumerate() {
            for k in a..b {
                plan.piece[k] = p as u32;
            }
            plan.forced[a] = true;
            plan.forced[b - 1] = true;
        }
        Some(plan)
    }

    /// Event `k` is a node whatever its state (the first or the last event of its piece, or outside the plan).
    pub fn forced(&self, k: usize) -> bool {
        self.forced.get(k).is_none_or(|f| *f)
    }

    /// The interpolation of a walk whose nodes were `nodes` (per event) at the event times `times` (s): a held event
    /// between nodes j < k < l of its piece takes `(t_l − t_k)/(t_l − t_j)` of j and the rest of l; with no later node
    /// in its piece, all of j.
    pub fn interpolation(&self, nodes: &[bool], times: &[f64]) -> Interp {
        let n = nodes.len();
        let mut out = Interp {
            interp: vec![SmallVec::new(); n],
            nodes: nodes.iter().filter(|x| **x).count(),
        };
        let mut prev: Option<usize> = None;
        for k in 0..n {
            if nodes[k] {
                prev = Some(k);
                continue;
            }
            let Some(j) = prev.filter(|j| self.piece.get(*j) == self.piece.get(k)) else {
                continue;
            };
            let next = (k + 1..n)
                .find(|l| nodes[*l])
                .filter(|l| self.piece.get(*l) == self.piece.get(k));
            match next {
                Some(l) if times[l] > times[j] => {
                    let w = (times[k] - times[j]) / (times[l] - times[j]);
                    out.interp[k].push((j, 1.0 - w));
                    out.interp[k].push((l, w));
                }
                _ => out.interp[k].push((j, 1.0)),
            }
        }
        out
    }
}

/// `WindowFast` (engine.md §7.2): the walk with the node plan of [`FastPlan::new`], or `WindowExact` when the unit
/// has none (module doc).
pub fn window_fast(unit: &UnitPrep, req: &WindowReq, ws: &mut Workspace) -> WindowOut {
    window_fast_with(unit, req, &WalkOpts::default(), ws)
}

/// [`window_fast`] with walk options (the landings of the TTK walk at `WindowFast`, `ev::ttk`).
pub fn window_fast_with(
    unit: &UnitPrep,
    req: &WindowReq,
    opts: &WalkOpts,
    ws: &mut Workspace,
) -> WindowOut {
    match FastPlan::new(unit, req.t_win) {
        Some(pl) => window_walk(
            unit,
            req,
            &WalkOpts {
                fast: Some(&pl),
                ..*opts
            },
            ws,
        ),
        None => window_walk(unit, req, opts, ws),
    }
}
