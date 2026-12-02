//! The `WindowExact` walk (08 E-8.12; engine.md §7.2-§7.3): every shot and every DoT tick in [0, t_win] from the
//! fresh state, μ_s(τ) by a backward scan per consumer and status bounded by the longest duration (a sliding window
//! over the events, not a two-pointer cursor), one walk per view (CONTRACTS.md "T15b" choice 1). Owner: T15b.
//!
//! The walk ([`window_exact`]) goes through the proc events of a prepared unit (`ev::group::UnitPrep::events`, 08
//! §4.2 in the order of §4.3). Before each event it forms the expected target state from the earlier events
//! ([`EvState`]): the live count of every status in the E-8.3 form over the events whose procs of s cover the event
//! (E-8.4, a backward scan bounded by the longest duration), ρ_RAG (E-8.27, forced ragdoll of melee strikes included,
//! R-T15a-8), the Heat presence and strip law (E-8.5, E-8.6 through `ev::heat::HeatTrack`; T-43 external Heat live at
//! k_h = 4), the class (b) condition states of the window chain (E-8.15, [`CondWalk`]), the `counter_bonus` counters
//! ([`CounterWalk`]), the expected flat strip s_flat(t_e) (E-8.9 step 5) and the schedule multipliers of the shot
//! (sniper combo per shot, 06 E-6.16a). It then evaluates the event
//! with the kernel (`ev::kernel::event_unit` with the shot's zero-delay member children, or `child_event` for a delayed
//! child; L3's gates and the build's switches split and the evaluator's dynamic terms applied by re-resolution as in
//! the steady evaluator, 08 §5.10, engine.md §7.4) and records its η, π, c, the ragdoll entry, the Heat event of E-8.8
//! and the condition trigger units. After the walk every DoT registration is evaluated tick by tick at its landing
//! point with the state there (E-8.11: survival under the cap, two-time CO expectations, the ELE/GAS group "+1"), the
//! Heat pool by E-8.8 (`ev::heat::pool_pulses`), and the curves of 08 §8.1-§8.4 (`ev::series`). Damage that lands
//! after t_win from procs applied in the window is the pending DoT (08 §4.6, E-8.1a); no event exists after t_win.

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, ConsumeOn, HitUnit, N_DT, N_ST, N_TIER_BINS, Refresh, StackModel, StackTimer,
    StatusType, TriggerId, View,
};

use crate::compile::CondKind;
use crate::ev::dot::ProcCount;
use crate::ev::group::{EventKind, UnitPrep};
use crate::ev::heat::{HeatEvent, HeatParams, HeatTrack, external_pulses, pool_pulses};
use crate::ev::joint::{ArmModel, HeatDist};
use crate::ev::kernel::{
    ChildUnit, EvState, EventEv, InstanceSummary, MAX_COND_VARS, UnitZ, XhUnit, child_event,
    event_unit, fresh_point, mix_events, switch_uptimes, tick_side,
};
use crate::ev::opt_kernel::Workspace;
use crate::ev::poisson::{LiveCount, poisson_binomial};
use crate::ev::series::{Bins, crit_tiers};
use crate::ev::steady::{durations_us, dyn_deltas, evaluator_term};
use crate::instance::InstanceKind;
use crate::mechanics::MechInst;
use crate::outputs::SourceKind;
use crate::resolve::{GateAssign, ResolvedAttack};
use crate::schedule::{ShotFlags, ShotRec, grid};
use crate::state::StateVar;
use crate::status::CAP_UNBOUNDED;
use crate::status::rules::{heat_down_interval, heat_up_interval, sd_eff};
use crate::{EvalCtx, StageCtx};

/// What one window walk computes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowReq {
    /// The view (a non-depleting view; `Layered` reads the armor view's quantities, the layered TTK walk is T15c's).
    pub view: View,
    /// T_end = t_win (s).
    pub t_win: f64,
    /// Series bin width (s; 08 §8.1).
    pub bin_s: f64,
    /// Keep the per-event records ([`WindowOut::events`]) for tests and probes.
    pub keep: bool,
}

/// One proc event of a walk as it was evaluated (kept on request).
#[derive(Debug, Clone, PartialEq)]
pub struct EventRec {
    /// t (s).
    pub t: f64,
    /// The attack evaluated (the root's for a shot, the child's for a delayed child).
    pub attack: AttackIdx,
    /// The state before the event.
    pub state: EvState,
    /// The event.
    pub ev: EventEv,
}

/// The result of one window walk on one view (08 E-8.12, §8.1-§8.4, §8.7).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WindowOut {
    /// The view.
    pub view: Option<View>,
    /// t_win (s).
    pub t_win: f64,
    /// Expected landed damage in [0, t_win] (direct, derived hits, copies, children, ticks, Heat pulses, Blast hits).
    pub landed: f64,
    /// `landed / t_win` (08 E-8.12).
    pub dps_window: f64,
    /// Damage landing after t_win from procs applied in the window (08 §4.6, §8.7).
    pub pending: f64,
    /// Landed direct damage (instances, derived hits, copies, children).
    pub direct: f64,
    /// Landed DoT per status (ticks; Blast host hits under BLA).
    pub dot: [f64; N_ST],
    /// Landed Heat pulses (E-8.8).
    pub heat: f64,
    /// Landed direct damage by final type (the instances of the event's own attack).
    pub per_type: [f64; N_DT],
    /// Landed damage by (attack, source) (08 §8.2).
    pub per_source: SmallVec<[(AttackIdx, SourceKind, f64); 8]>,
    /// Landed damage per member attack (the members' shares of the unit, 08 E-8.23).
    pub per_attack: SmallVec<[(AttackIdx, f64); 3]>,
    /// Expected damage per bin (08 §8.1; not yet divided by the bin length).
    pub bins: Vec<f64>,
    /// DPS per bin (08 §8.1).
    pub series: Vec<f64>,
    /// Per status with activity: `uptime[k]` and `stacks_mean[k]` per bin (08 §8.3).
    pub uptime: Vec<(StatusType, Vec<f64>, Vec<f64>)>,
    /// The window crit-tier distribution (08 §8.4).
    pub crit_tiers: [f64; N_TIER_BINS],
    /// The summed weights of the crit-rolling instances behind [`WindowOut::crit_tiers`] (the weights of a sum of walks).
    pub tier_w: f64,
    /// The events (when kept).
    pub events: Vec<EventRec>,
    /// Every consumer with its landed damage in [0, t_win] in the order of 08 §4.3 (when [`WalkOpts::landings`]):
    /// the expected path of the EV TTK (08 E-8.21, `ev::ttk`). Addition of T15c.
    pub landings: Vec<Landing>,
}

/// One consumer of a walk with its expected landed damage (08 §4.2-§4.3): the P4 of one proc event (its instances,
/// derived hits, copies, zero-delay children and its P4c tick group), or a P2 tick, Blast hit or Heat pulse. The EV TTK
/// (08 E-8.21, `ev::ttk`) routes them in order through the layered pools. Addition of T15c (CONTRACTS.md "T15c").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
    /// Landing time t̂ (µs grid, 08 E-8.0a).
    pub t: i64,
    /// Order at one time (08 §4.3): 0 for P2 (ticks m ≥ 1 of earlier events, Blast hits, Heat pulses), e + 1 for the
    /// P4 of walked event e (its instances and its P4c ticks).
    pub phase: u32,
    /// Expected landed damage on the walk's view.
    pub dmg: f64,
    /// [`Landing::dmg`] by final damage type (ticks and pulses by the status's tick type; derived hits and copies in
    /// the proportions of the event's direct types).
    pub types: wfd_model::DamageVec,
    /// The P4 of a shot of a firing root (it counts in shots and ammo to kill, E-8.21).
    pub shot: bool,
    /// The shot's ammo cost c_i (06 §6.1) when [`Landing::shot`].
    pub cost: f64,
    /// E[n_MAG] in the state the event saw (the P4 of an event; 0 for P2): the Magnetic-break proc of a layer break
    /// (03 E-3.10 is linear in n; E-8.21).
    pub n_mag: f64,
    /// The source of a tick, Blast hit or Heat pulse (08 §8.2); `None` for the P4 of an event (its direct types in
    /// [`Landing::types`]).
    pub source: Option<SourceKind>,
}

/// What a window walk records and reads beyond [`WindowReq`] (T15c: the expected path of 08 E-8.21 and the
/// `WindowFast` node plan). [`window_exact`] is [`window_walk`] with the default options.
#[derive(Debug, Clone, Copy, Default)]
pub struct WalkOpts<'o> {
    /// Record every consumer ([`WindowOut::landings`]).
    pub landings: bool,
    /// HP/HP_max along the expected path of E-8.21 as a step function `(t̂, frac)` in time order: the fraction before a
    /// consumer at τ is that of the last entry with t̂ < τ, 1 before the first (08 §4.5 health-threshold predicates on
    /// the layered EV path). Empty: 1 everywhere (the non-depleting views).
    pub hp_path: &'o [(i64, f64)],
    /// `WindowFast` (engine.md §7.2; `ev::window_fast`): the events evaluated by the kernel and the interpolation of
    /// the others. `None`: every event (WindowExact).
    pub fast: Option<&'o crate::ev::window_fast::FastPlan>,
    /// Only the sums (landed, `dps_window`, pending, breakdowns): the uptime curves of 08 §8.3 are not formed (the
    /// optimizer kernel's scores and the TTK walks read none of them).
    pub sums_only: bool,
}

impl WindowOut {
    fn add_source(&mut self, a: AttackIdx, s: SourceKind, v: f64) {
        if v == 0.0 {
            return;
        }
        match self
            .per_source
            .iter_mut()
            .find(|(x, k, _)| *x == a && *k == s)
        {
            Some(e) => e.2 += v,
            None => self.per_source.push((a, s, v)),
        }
    }

    fn add_attack(&mut self, a: AttackIdx, v: f64) {
        match self.per_attack.iter_mut().find(|(x, _)| *x == a) {
            Some(e) => e.1 += v,
            None => self.per_attack.push((a, v)),
        }
    }

    /// The sum of another walk (08 E-8.23, T-22 off: the members' timelines summed; `events` concatenated).
    pub fn add(&mut self, o: &WindowOut) {
        self.landed += o.landed;
        self.dps_window += o.dps_window;
        self.pending += o.pending;
        self.direct += o.direct;
        self.heat += o.heat;
        for s in 0..N_ST {
            self.dot[s] += o.dot[s];
        }
        for t in 0..N_DT {
            self.per_type[t] += o.per_type[t];
        }
        for (a, s, v) in &o.per_source {
            self.add_source(*a, *s, *v);
        }
        for (a, v) in &o.per_attack {
            self.add_attack(*a, *v);
        }
        if self.bins.len() < o.bins.len() {
            self.bins.resize(o.bins.len(), 0.0);
            self.series.resize(o.series.len(), 0.0);
        }
        for (x, y) in self.bins.iter_mut().zip(&o.bins) {
            *x += y;
        }
        for (x, y) in self.series.iter_mut().zip(&o.series) {
            *x += y;
        }
        // 08 §8.4 over the members' instances: the distributions weighted by their instance weights.
        let tw = self.tier_w + o.tier_w;
        if tw > 0.0 {
            for (a, b) in self.crit_tiers.iter_mut().zip(o.crit_tiers) {
                *a = (*a * self.tier_w + b * o.tier_w) / tw;
            }
        }
        self.tier_w = tw;
        // The curves of separate timelines are not additive; the first member's are kept (08 §8.3 is per unit).
        if self.uptime.is_empty() {
            self.uptime = o.uptime.clone();
        }
        self.events.extend(o.events.iter().cloned());
        self.landings.extend(o.landings.iter().copied());
    }
}

/// The record of one walked event that later consumers read.
#[derive(Debug, Clone)]
struct Rec {
    t: i64,
    pos: usize,
    eta: [f64; N_ST],
    pi: [f64; N_ST],
    certain: [f64; N_ST],
    dur: [i64; N_ST],
    rag_in: f64,
    /// The attack positions of its zero-delay children (DoT owners k ≥ 1).
    children: SmallVec<[usize; 2]>,
    ev: EventEv,
}

/// Per attack: the constants the walk reads.
struct AttackConst {
    dur: [i64; N_ST],
    caps: [u8; N_ST],
    n_ext: [u8; N_ST],
    class: crate::enemy::InstanceClass,
}

/// A cached re-resolution: (branch mask, dynamic deltas, resolution, mechanics).
type CachedRes = (
    usize,
    SmallVec<[(u16, i64); 4]>,
    ResolvedAttack,
    SmallVec<[MechInst; 4]>,
);

/// One split gate of a window evaluation (engine.md §7.4; 08 E-8.9 step 4c).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Gate {
    id: u16,
    pos: Option<usize>,
    full: Option<f64>,
    switch: bool,
}

/// The resolutions of one attack for the walk: its split gates and a cache of re-resolutions by (branch, deltas).
struct Branching {
    gates: SmallVec<[Gate; 4]>,
    l3: usize,
    deltas: bool,
    cache: Vec<CachedRes>,
}

impl Branching {
    fn new(unit: &UnitPrep, pos: usize, ws: &mut Workspace) -> Branching {
        let cx = unit.cx(pos);
        let ra = &unit.attacks[pos].ra;
        let mut gates: SmallVec<[Gate; 4]> = SmallVec::new();
        let gate_of = |id: u16| -> Gate {
            let kind = cx.cs.conditions.get(usize::from(id)).map(|c| &c.kind);
            Gate {
                id,
                pos: cx.conditions.iter().position(|c| *c == id),
                full: match kind {
                    Some(CondKind::Stacks(s)) => {
                        Some(s.stacks.as_ref().map_or(1.0, |m| f64::from(m.max.max(1))))
                    }
                    _ => None,
                },
                switch: matches!(kind, Some(CondKind::Switch { .. })),
            }
        };
        let mut linearized = ra.gates.linearized || ra.gates.elem_approx;
        for id in &ra.gates.ids[..usize::from(ra.gates.len)] {
            gates.push(gate_of(*id));
        }
        let l3 = gates.len();
        let mut switches: SmallVec<[u16; 4]> = SmallVec::new();
        for c in cx.coeffs {
            for v in &c.vars {
                if let StateVar::Switch(id) = v
                    && !switches.contains(id)
                    && !gates.iter().any(|g| g.id == *id)
                {
                    switches.push(*id);
                }
            }
        }
        switches.sort_unstable();
        for id in switches {
            if gates.len() < crate::resolve::MAX_SPLIT_GATES {
                gates.push(gate_of(id));
            } else {
                linearized = true;
            }
        }
        if linearized {
            ws.warn(wfd_model::message::EngineKey::GateSplitLimit.message());
        }
        Branching {
            gates,
            l3,
            deltas: cx.coeffs.iter().any(evaluator_term),
            cache: Vec::new(),
        }
    }

    fn weight(&self, cx: &EvalCtx, mask: usize, es: &EvState) -> f64 {
        let mut w = 1.0;
        for (k, g) in self.gates.iter().enumerate() {
            let p = crate::ev::gates::gate_prob(cx.cs, cx.conditions, g.id, es);
            w *= if mask & (1 << k) != 0 { p } else { 1.0 - p };
        }
        w
    }

    fn state(&self, mask: usize, es: &EvState) -> EvState {
        let mut o = *es;
        for (k, g) in self.gates.iter().enumerate() {
            let on = mask & (1 << k) != 0;
            if let Some(p) = g.pos.filter(|p| *p < MAX_COND_VARS) {
                if g.switch {
                    o.point.switch_on[p] = f64::from(u8::from(on));
                } else if let Some(full) = g.full {
                    o.point.cond_stacks[p] = if on { full } else { 0.0 };
                }
            }
        }
        o
    }

    /// The event of `shot` at `es` mixed over the gate branches, each re-resolved with its dynamic deltas.
    #[allow(clippy::too_many_arguments)]
    fn event(
        &mut self,
        unit: &UnitPrep,
        pos: usize,
        shot: &ShotRec,
        es: &EvState,
        view: View,
        children: &[ChildUnit],
        prev: Option<&EventEv>,
    ) -> EventEv {
        let cx = unit.cx(pos);
        let ua = &unit.attacks[pos];
        let n = 1usize << self.gates.len();
        if n == 1 && !self.deltas {
            return event_unit(&cx, &ua.mechs, &ua.ra, shot, es, view, children);
        }
        let attacks = [ua.attack];
        let point = ua.point(&attacks, &unit.conditions);
        let src = unit.source(pos, &point);
        let mut parts: SmallVec<[(f64, EventEv); 4]> = SmallVec::new();
        for mask in 0..n {
            let w = if n == 1 {
                1.0
            } else {
                self.weight(&cx, mask, es)
            };
            if w <= 0.0 {
                continue;
            }
            let st = if n == 1 { *es } else { self.state(mask, es) };
            let key = if self.deltas {
                dyn_deltas(&cx, &st, shot, view, prev)
            } else {
                SmallVec::new()
            };
            let hit = self
                .cache
                .iter()
                .position(|(m, k, _, _)| *m == mask && *k == key);
            let idx = match hit {
                Some(i) => i,
                None => {
                    if self.cache.len() >= 64 {
                        self.cache.clear();
                    }
                    let assign = if self.l3 > 0 {
                        GateAssign::Fixed((mask & ((1 << self.l3) - 1)) as u8)
                    } else {
                        GateAssign::Mean
                    };
                    let ra = src.resolve(assign, &key);
                    let mechs = src.mechs(&ra);
                    self.cache.push((mask, key, ra, mechs));
                    self.cache.len() - 1
                }
            };
            let (_, _, ra, mechs) = &self.cache[idx];
            parts.push((w, event_unit(&cx, mechs, ra, shot, &st, view, children)));
        }
        mix_events(parts)
    }
}

/// r_f,forced of 08 E-8.27 (R-T15a-8): `1 − Π (1 − w_ι)` over the instances ι of an event whose strike carries a
/// forced "Ragdoll" crowd control (`MeleeHit.cc`, 07 §4.1; 03 E-3.13) and whose own hit part lets statuses through
/// (ς_ι ≠ 0, 02 E-2.13: the direct part for a direct instance, the radial part for a radial one, as the kernel reads
/// them); 0 for every other event (ranged weapon-level forced crowd control is not in the bundle yet, R-T14-4).
pub fn forced_ragdoll(cx: &EvalCtx, shot: &ShotRec, ev: &EventEv) -> f64 {
    let Some(m) = shot.melee else {
        return 0.0;
    };
    if !m.cc.has(wfd_model::CrowdControl::Ragdoll) {
        return 0.0;
    }
    let en = &cx.cs.enemy;
    if en.is_object {
        return 0.0;
    }
    let status_ok = |i: &InstanceSummary| -> bool {
        let part = usize::from(i.kind == InstanceKind::Radial);
        en.ext
            .part_flags
            .get(part)
            .copied()
            .unwrap_or_default()
            .status_ok
    };
    let z: f64 = ev
        .instances
        .iter()
        .filter(|i| i.kind != InstanceKind::Duplicate && status_ok(i))
        .map(|i| 1.0 - i.w.clamp(0.0, 1.0))
        .product();
    1.0 - z
}

/// r_f of 08 E-8.27: `1 − (1 − r_f,forced)·(1 − A_LIF,f·P_LIF(t_f))`, 0 on `cc_immune` targets and in the overguard
/// view.
pub fn ragdoll_entry(cx: &EvalCtx, shot: &ShotRec, ev: &EventEv, es: &EvState, view: View) -> f64 {
    let rag_ok =
        !cx.cs.enemy.flags.contains(wfd_model::EnemyFlags::CC_IMMUNE) && view != View::Overguard;
    if !rag_ok {
        return 0.0;
    }
    let lif = (ev.lif * es.presence(StatusType::LIF)).clamp(0.0, 1.0);
    let forced = forced_ragdoll(cx, shot, ev);
    1.0 - (1.0 - forced) * (1.0 - lif)
}

// ---------------------------------------------------------------------------------------------------------------
// Trigger units (04 §4.1, E-4.9; 08 E-8.15)

/// P(trigger condition | the instance exists) of an instance's own unit (04 E-4.9, 08 E-8.15; extra hits are units of
/// their own, [`xh_p`]).
pub fn inst_p(trig: &TriggerId, i: &InstanceSummary) -> f64 {
    match trig {
        TriggerId::OnHit => 1.0,
        TriggerId::OnCrit => i.p_crit,
        TriggerId::OnTier1Crit => i.p_tier1,
        TriggerId::OnBigCrit => i.p_big,
        TriggerId::OnStatus(s) => i.unit.a[s.index()],
        TriggerId::OnAnyStatus => 1.0 - i.unit.none,
        TriggerId::OnHeadshot => f64::from(u8::from(i.unit.head)),
        TriggerId::OnWeakPointHit => f64::from(u8::from(i.unit.weak_point)),
        TriggerId::OnPlainHit => i.unit.plain,
        TriggerId::OnMeleeHitCount(n) if *n > 0 => 1.0 / f64::from(*n),
        _ => 0.0,
    }
}

/// P(trigger condition | it exists) of an extra-hit unit of parent `i` (04 §4.1, E-4.9; 08 E-8.15): its parent's P for
/// `on_crit` and `on_tier1_crit` (0 for Xata's Whisper), 0 for `on_big_crit`, `on_headshot` and
/// `on_weak_point_hit`; `on_status(s)` P(its proc of s is delivered); `on_plain_hit` 1 for Xata's Whisper, 0 for a
/// delivered forced proc (04 §5.12), else its parent's P(k = 0).
pub fn xh_p(trig: &TriggerId, i: &InstanceSummary, x: &XhUnit) -> f64 {
    match trig {
        TriggerId::OnHit => 1.0,
        TriggerId::OnCrit if x.crit => i.p_crit,
        TriggerId::OnTier1Crit if x.crit => i.p_tier1,
        TriggerId::OnStatus(s) if x.status == Some(*s) => x.p_proc,
        TriggerId::OnAnyStatus => x.p_proc,
        // Open item 04 E-4.9 / 08 E-8.15 (docs/project/open-items.md §17): a Xata's Whisper extra hit counts with
        // probability 1 − Σ_s e_s,i under Secondary Encumber; the Encumber proc does not land on extra hits in the
        // kernel yet (02 E-2.17, CONTRACTS.md "T15b"), so this is 1.
        TriggerId::OnPlainHit if !x.crit => 1.0,
        TriggerId::OnPlainHit => (1.0 - x.p_proc) * (1.0 - i.p_crit),
        TriggerId::OnMeleeHitCount(n) if *n > 0 => 1.0 / f64::from(*n),
        _ => 0.0,
    }
}

/// `E[(1 − f_a)^n_p]` of a shot (04 E-4.9 `on_miss`): n_p = floor(x) + Bernoulli(frac(x)) pellets of `pellets` x
/// (02 E-2.2; 1 for a merged beam tick), each hitting with f_a.
pub fn p_miss(pellets: f64, f_a: f64) -> f64 {
    let q = (1.0 - f_a).clamp(0.0, 1.0);
    let n = pellets.max(0.0).floor();
    let f = pellets.max(0.0) - n;
    (1.0 - f) * libm::pow(q, n) + f * libm::pow(q, n + 1.0)
}

/// The P(trigger condition at the unit) (without the effect's chance) of the trigger units of one proc event, in the
/// order of 08 §4.3 (04 §4.1, E-4.9; 08 E-8.15), each weighted by its existence: `hit_unit` pellet and instance one
/// unit per instance (pellets, Melee Duplicate copies), per extra hit and per zero-delay child instance; `shot` one
/// unit for the shot's pellets (`EventEv::units.shot`: the product over the pellets formed inside each RAG branch and
/// gate branch by the kernel and mixed after, EC-08-61) and the extra hits, copies and child instances as units of
/// their own; `input` none here: one unit per input over all its strikes, extra hits and children, which the caller
/// accumulates over the input's proc events ([`InputAcc`]). `shot_event` false: a delayed child's event, whose
/// instances are units of their own. Schedule triggers: `on_fire` 1 per shot, `on_miss` `E[(1 − f_a)^n_p]` per shot,
/// `first_shot`/`last_shot` the marks, `on_throw` a throw, `on_melee_input` the input starts. Not events (no units):
/// `combo`, `while_*`, the external class (c) triggers; `count_within` and `next_shot_after` are formed from the units
/// of their inner trigger by the caller.
#[allow(clippy::too_many_arguments)]
pub fn event_units(
    trig: &TriggerId,
    unit: HitUnit,
    ev: &EventEv,
    shot: &ShotRec,
    shot_event: bool,
    ra: &ResolvedAttack,
    out: &mut SmallVec<[f64; 8]>,
) {
    let melee_kind = shot.melee.map(|m| m.kind);
    match trig {
        TriggerId::OnFire => {
            if shot_event {
                out.push(1.0);
            }
            return;
        }
        TriggerId::OnMiss => {
            if shot_event {
                out.push(shot_miss(shot, ra));
            }
            return;
        }
        TriggerId::FirstShot => {
            if shot_event && shot.flags.contains(ShotFlags::FIRST) {
                out.push(1.0);
            }
            return;
        }
        TriggerId::LastShot => {
            if shot_event && shot.flags.contains(ShotFlags::LAST) {
                out.push(1.0);
            }
            return;
        }
        TriggerId::OnThrow => {
            if shot_event && melee_kind == Some(crate::schedule::MeleeKind::Thrown) {
                out.push(1.0);
            }
            return;
        }
        TriggerId::OnMeleeInput(_) => {
            if shot_event && shot.melee.is_some() && shot.flags.contains(ShotFlags::INPUT_START) {
                out.push(1.0 - all_instances(ev).map(|(w, _)| 1.0 - w).product::<f64>());
            }
            return;
        }
        TriggerId::OnHit
        | TriggerId::OnCrit
        | TriggerId::OnTier1Crit
        | TriggerId::OnBigCrit
        | TriggerId::OnStatus(_)
        | TriggerId::OnAnyStatus
        | TriggerId::OnHeadshot
        | TriggerId::OnWeakPointHit
        | TriggerId::OnPlainHit
        | TriggerId::OnMeleeHitCount(_) => {}
        _ => return,
    }
    let own_units = |list: &SmallVec<[InstanceSummary; 4]>, out: &mut SmallVec<[f64; 8]>| {
        for i in list {
            out.push(i.w * inst_p(trig, i));
            for x in &i.unit.xh[..usize::from(i.unit.xh_n)] {
                out.push(i.w * xh_p(trig, i, x));
            }
        }
    };
    let child_units = |out: &mut SmallVec<[f64; 8]>| {
        for i in &ev.child_units {
            out.push(i.w * inst_p(trig, i));
            for x in &i.unit.xh[..usize::from(i.unit.xh_n)] {
                out.push(i.w * xh_p(trig, i, x));
            }
        }
    };
    match (unit, shot_event) {
        // The caller's [`InputAcc`].
        (HitUnit::Input, _) => {}
        (HitUnit::Pellet | HitUnit::Instance, _) | (HitUnit::Shot, false) => {
            own_units(&ev.instances, out);
            child_units(out);
        }
        (HitUnit::Shot, true) => {
            // The shot unit: its pellets (merged beam tick, melee hit); copies, extra hits and children apart.
            out.push(ev.units.shot.success(trig));
            for i in &ev.instances {
                if i.kind == InstanceKind::Duplicate {
                    out.push(i.w * inst_p(trig, i));
                }
                for x in &i.unit.xh[..usize::from(i.unit.xh_n)] {
                    out.push(i.w * xh_p(trig, i, x));
                }
            }
            child_units(out);
        }
    }
}

/// P(no direct instance of the shot hits) of a shot record of `ra` (04 E-4.9 `on_miss`, 08 E-8.15): `E[(1 − f_a)^n_p]`
/// over its pellet count (1 for a merged beam tick or a melee hit); 0 at f_a = 1.
pub fn shot_miss(shot: &ShotRec, ra: &ResolvedAttack) -> f64 {
    let beam = ra.firing.trigger == wfd_model::Trigger::Held && shot.melee.is_none();
    let pellets = if beam || shot.melee.is_some() {
        1.0
    } else {
        ra.ms.max(0.0) * shot.pellets.max(0.0)
    };
    let f_a = ra.hit_fraction.clamp(0.0, 1.0) * shot.weight.clamp(0.0, 1.0);
    p_miss(pellets, f_a)
}

/// The input units of `hit_unit = input` (04 §4.1: one unit per input "whatever its number of strikes, extra hits or
/// enemies hit"; 08 E-8.15): the products of the proc events of one melee input (`EventEv::units.input`) multiplied
/// until the next input starts, the unit then finished at the time of its last strike; a ranged shot is an input of
/// its own. The instances of a delayed child's event add nothing (approximation: their input's unit is formed from
/// its strikes; no curated effect uses `input` with delayed children). Addition of T15b.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InputAcc {
    open: Option<(i64, UnitZ)>,
}

impl InputAcc {
    /// Feeds the proc event at t̂; returns the inputs it finishes (`(t̂ of the last strike, products)`).
    pub fn feed(
        &mut self,
        t: i64,
        ev: &EventEv,
        shot: &ShotRec,
        shot_event: bool,
    ) -> SmallVec<[(i64, UnitZ); 2]> {
        let mut out = SmallVec::new();
        if !shot_event {
            return out;
        }
        let z = ev.units.input;
        match shot.melee {
            None => {
                if let Some(o) = self.open.take() {
                    out.push(o);
                }
                out.push((t, z));
            }
            Some(_) => {
                let start = shot.flags.contains(ShotFlags::INPUT_START);
                match self.open.as_mut() {
                    Some(o) if !start => {
                        o.0 = t;
                        o.1 = o.1.times(&z);
                    }
                    _ => {
                        if let Some(o) = self.open.take() {
                            out.push(o);
                        }
                        self.open = Some((t, z));
                    }
                }
            }
        }
        out
    }

    /// The open input, finished (the end of the events).
    pub fn flush(&mut self) -> Option<(i64, UnitZ)> {
        self.open.take()
    }
}

/// Every instance of an event (pellets, copies, zero-delay children) with its weight.
fn all_instances(ev: &EventEv) -> impl Iterator<Item = (f64, &InstanceSummary)> {
    ev.instances
        .iter()
        .chain(ev.child_units.iter())
        .map(|i| (i.w, i))
}

/// 04 E-4.9 / 08 E-8.15 `count_within(of, k, Δt)` at unit i: `q_i · P(at least k − 1 successes among the earlier units
/// j of `of` with t_i − t_j ≤ Δt)` (grid, inclusive), a Poisson-binomial of their q_j; a firing does not consume its
/// hits (04 OQ-443). `earlier` holds the earlier units `(t̂, q)` in order.
pub fn count_within_p(q_i: f64, t_i: i64, earlier: &[(i64, f64)], k: u8, window_us: i64) -> f64 {
    if k <= 1 {
        return q_i;
    }
    let need = usize::from(k - 1);
    let qs: SmallVec<[f64; 16]> = earlier
        .iter()
        .filter(|(t, _)| t_i - *t <= window_us && *t <= t_i)
        .map(|(_, q)| *q)
        .collect();
    if qs.len() < need {
        return 0.0;
    }
    let law = poisson_binomial(&qs);
    let below: f64 = law.iter().take(need).sum();
    q_i * (1.0 - below).clamp(0.0, 1.0)
}

/// 04 E-4.9 `count_within(of, k, Δt)` per steady period: `Σ_i q_i · P(at least k − 1 successes among the earlier
/// units j of `of`, earlier periods included, with t_i − t_j ≤ Δt)` over the units `(offset, q)` of one period of
/// length `t_per` (µs; in processing order, offsets non-decreasing), the period repeated from an infinite past; exact
/// over the units, not the Poisson form at the mean rate (TV-04-52).
pub fn count_within_period(units: &[(i64, f64)], t_per: i64, k: u8, window_us: i64) -> f64 {
    if units.is_empty() || t_per <= 0 {
        return 0.0;
    }
    let mut total = 0.0;
    for (i, (ti, qi)) in units.iter().enumerate() {
        let mut earlier: SmallVec<[(i64, f64); 16]> = SmallVec::new();
        // Earlier periods: m ≥ 1 back while within Δt.
        let mut m = 1i64;
        loop {
            let shift = m * t_per;
            let mut any = false;
            for (tj, qj) in units {
                let t = tj - shift;
                if ti - t <= window_us {
                    earlier.push((t, *qj));
                    any = true;
                }
            }
            if !any && units.iter().all(|(tj, _)| ti - (tj - shift) > window_us) {
                break;
            }
            m += 1;
            if m > 1_000_000 {
                break;
            }
        }
        for (tj, qj) in &units[..i] {
            if ti - tj <= window_us {
                earlier.push((*tj, *qj));
            }
        }
        total += count_within_p(*qi, *ti, &earlier, k, window_us);
    }
    total
}

/// One hit unit of Secondary Enervate (04 E-4.21): a crit-rolling unit (a shot unit's pellets, a child instance) with
/// `P(k ≥ 2 | CC)` of its instances as a function of the unit's CC, or an extra-hit unit (no crit roll of its own,
/// its parent's k: it raises h and never b, 04 §4.1).
#[derive(Clone, Copy)]
pub enum EnervateUnit<'f> {
    /// A crit-rolling unit: P(some instance of the unit has k ≥ 2) at CC.
    Rolls(&'f dyn Fn(f64) -> f64),
    /// An extra-hit unit.
    ExtraHit,
}

/// 04 E-4.21 forward over (h, b) along hit units at rank r from the reset state: each unit at its CC = CC_E-5 + 0.10·h
/// (h before the unit), then h ← h + 1, b ← b + [big] (an extra-hit unit never raises b), (h, b) ← (0, 0) when
/// b = r + 1. Returns E[h] before each unit and once more after the last (TV-04-56 (d)). Addition of T15b; the
/// per-unit rules beyond the text's (child units, once per grid time, the steady mean over crit-rolling units) are
/// open item 04 E-4.21 (docs/project/open-items.md §17).
pub fn enervate_forward(units: &[EnervateUnit], cc0: f64, rank: u8) -> Vec<f64> {
    let resets = u32::from(rank) + 1;
    let mut dist: Vec<((u32, u32), f64)> = vec![((0, 0), 1.0)];
    let mut out = Vec::with_capacity(units.len() + 1);
    for u in units {
        out.push(dist.iter().map(|((h, _), p)| p * f64::from(*h)).sum());
        let mut next: Vec<((u32, u32), f64)> = Vec::new();
        let mut push = |k: (u32, u32), p: f64| {
            if p <= 0.0 {
                return;
            }
            match next.iter_mut().find(|(x, _)| *x == k) {
                Some(e) => e.1 += p,
                None => next.push((k, p)),
            }
        };
        for ((h, b), p) in &dist {
            let big = match u {
                EnervateUnit::Rolls(f) => f(cc0 + 0.10 * f64::from(*h)).clamp(0.0, 1.0),
                EnervateUnit::ExtraHit => 0.0,
            };
            let h1 = h + 1;
            push((h1, *b), p * (1.0 - big));
            if b + 1 >= resets {
                push((0, 0), p * big);
            } else {
                push((h1, b + 1), p * big);
            }
        }
        dist = next;
    }
    out.push(dist.iter().map(|((h, _), p)| p * f64::from(*h)).sum());
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Window chain of one class (b) condition (08 E-8.15)

/// The form 08 E-8.15 walks a condition with.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    /// Refresh, single stack (or a cap reached by one gain): `P(active) = 1 − Π (1 − p_i)` over the units within D.
    Refresh,
    /// Independent timers: `N(τ)` Poisson-binomial over the units within D, stacks `min(m, g·N)`.
    Independent,
    /// The exact forward chain over σ = (k, t_l, c, r).
    Chain,
}

/// The form of 08 E-8.15 for a condition with stack cap m, gain g and timer `timer` (`chain`: it carries `consume_on`,
/// `reset_on` or `no_refresh_while_active`, which only the chain follows). When one gain reaches the cap (m ≤ g) every
/// stack lives D after the last gain (the refresh form), except under `shared_lose_one` with m ≥ 2, which loses one
/// stack per D (the chain's k_eff).
fn form_of(chain: bool, m: u32, g: u32, timer: StackTimer) -> Form {
    if chain {
        Form::Chain
    } else if m <= g && (m == 1 || timer != StackTimer::SharedLoseOne) {
        Form::Refresh
    } else {
        match timer {
            StackTimer::Independent => Form::Independent,
            StackTimer::SharedLoseOne | StackTimer::SharedLoseAll => Form::Chain,
        }
    }
}

/// One state of the chain: k stacks, last refresh t_l, uses c, reset events r, probability.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ChainState {
    k: u32,
    tl: i64,
    c: u32,
    r: u32,
    p: f64,
}

/// The window walk of one class (b) condition (08 E-8.15).
#[derive(Debug, Clone)]
pub struct CondWalk {
    /// Position in the build's condition list.
    pub pos: usize,
    trig: TriggerId,
    chance: f64,
    hit_unit: HitUnit,
    m: u32,
    g: u32,
    d: i64,
    shared_lose_one: bool,
    no_refresh: bool,
    consume: ConsumeOn,
    reset: Option<(TriggerId, u16)>,
    form: Form,
    /// The successful-trigger units (t̂, p) seen so far (Refresh and Independent forms).
    units: Vec<(i64, f64)>,
    /// The chain's states.
    states: Vec<ChainState>,
    /// The units (t̂, q) of `of` of a `count_within` trigger.
    of_units: Vec<(i64, f64)>,
    /// The open melee input of `hit_unit = input` ([`InputAcc`]).
    input: InputAcc,
}

impl CondWalk {
    /// The walk of condition `id` at position `pos`, `None` when it is no class (b) stack condition or has no gain
    /// trigger.
    pub fn of(cx: &EvalCtx, pos: usize, id: u16) -> Option<CondWalk> {
        let c = cx.cs.conditions.get(usize::from(id))?;
        let CondKind::Stacks(sc) = &c.kind else {
            return None;
        };
        let (trig, chance, hit_unit) = gain_trigger(&sc.gain)?;
        let model: Option<&StackModel> = sc.stacks.as_ref();
        let (m, g, d, timer, refresh, consume, reset) = match model {
            Some(s) => (
                if s.unbounded {
                    u32::MAX
                } else {
                    u32::from(s.max.max(1))
                },
                u32::from(s.gain.max(1)),
                if s.duration > 0.0 {
                    grid(s.duration)
                } else {
                    i64::MAX
                },
                s.stack_timer,
                s.refresh,
                s.consume_on.clone(),
                s.reset_on.as_ref().map(|r| (r.on.clone(), r.count.max(1))),
            ),
            None => (
                1,
                1,
                i64::MAX,
                StackTimer::SharedLoseAll,
                Refresh::Refresh,
                ConsumeOn::None,
                None,
            ),
        };
        let chain = !matches!(consume, ConsumeOn::None)
            || reset.is_some()
            || refresh == Refresh::NoRefreshWhileActive;
        let form = form_of(chain, m, g, timer);
        Some(CondWalk {
            pos,
            trig: trig.clone(),
            chance,
            hit_unit,
            m,
            g,
            d,
            shared_lose_one: timer == StackTimer::SharedLoseOne,
            no_refresh: refresh == Refresh::NoRefreshWhileActive,
            consume,
            reset,
            form,
            units: Vec::new(),
            states: vec![ChainState {
                k: 0,
                tl: i64::MIN,
                c: 0,
                r: 0,
                p: 1.0,
            }],
            of_units: Vec::new(),
            input: InputAcc::default(),
        })
    }

    fn k_eff(&self, s: &ChainState, tau: i64) -> u32 {
        if s.k == 0 || self.d == i64::MAX {
            return s.k;
        }
        let age = tau.saturating_sub(s.tl);
        if self.shared_lose_one {
            let lost = (age / self.d.max(1)).clamp(0, i64::from(u32::MAX)) as u32;
            s.k.saturating_sub(lost)
        } else if age < self.d {
            s.k
        } else {
            0
        }
    }

    /// E[stacks] at τ before the consumer (08 E-8.15).
    pub fn value(&self, tau: i64) -> f64 {
        let in_window = |t: i64| self.d == i64::MAX || tau - t < self.d;
        match self.form {
            Form::Refresh => {
                let z: f64 = self
                    .units
                    .iter()
                    .filter(|(t, _)| in_window(*t))
                    .map(|(_, p)| 1.0 - p)
                    .product();
                f64::from(self.g.min(self.m)) * (1.0 - z)
            }
            Form::Independent => {
                let ps: Vec<f64> = self
                    .units
                    .iter()
                    .filter(|(t, _)| in_window(*t))
                    .map(|(_, p)| *p)
                    .collect();
                let law = poisson_binomial(&ps);
                law.iter()
                    .enumerate()
                    .map(|(n, p)| p * f64::from((self.g.saturating_mul(n as u32)).min(self.m)))
                    .sum()
            }
            Form::Chain => self
                .states
                .iter()
                .map(|s| s.p * f64::from(self.k_eff(s, tau)))
                .sum(),
        }
    }

    /// One trigger unit at t̂ with success probability p (chance included).
    fn unit(&mut self, t: i64, p: f64) {
        if p <= 0.0 {
            return;
        }
        match self.form {
            Form::Refresh | Form::Independent => self.units.push((t, p.min(1.0))),
            Form::Chain => {
                let mut next: Vec<ChainState> = Vec::with_capacity(self.states.len() * 2);
                for s in &self.states {
                    let ke = self.k_eff(s, t);
                    if p < 1.0 {
                        next.push(ChainState {
                            p: s.p * (1.0 - p),
                            ..*s
                        });
                    }
                    let mut o = *s;
                    o.p = s.p * p;
                    if !(self.no_refresh && ke > 0) {
                        o.k = ke.saturating_add(self.g).min(self.m);
                        o.tl = t;
                    }
                    next.push(o);
                }
                self.states = next;
                self.merge(t);
            }
        }
    }

    /// A reset event at t̂ with probability p (04 §4.2 `reset_on`).
    fn reset_event(&mut self, t: i64, p: f64) {
        let Some((_, count)) = self.reset else {
            return;
        };
        if p <= 0.0 {
            return;
        }
        let mut next = Vec::with_capacity(self.states.len() * 2);
        for s in &self.states {
            if p < 1.0 {
                next.push(ChainState {
                    p: s.p * (1.0 - p),
                    ..*s
                });
            }
            let mut o = *s;
            o.p = s.p * p;
            o.r += 1;
            if o.r >= u32::from(count) {
                o.k = 0;
                o.r = 0;
            }
            next.push(o);
        }
        self.states = next;
        self.merge(t);
    }

    /// A consume use at t̂ (04 §4.2 `consume_on`): c ← c + 1, k ← 0 and c ← 0 at the use count; the use happens with
    /// probability `p` (the shot hits: a missed shot does not consume, 04 §5.12 Sagek Prime "persists through
    /// misses"; docs/project/open-items.md §17, Gotva/Sagek).
    fn use_at(&mut self, t: i64, p: f64) {
        let count = match self.consume {
            ConsumeOn::None => return,
            ConsumeOn::NextShot | ConsumeOn::NextHeavy => 1,
            ConsumeOn::NextShots(k) => u32::from(k.max(1)),
        };
        let p = p.clamp(0.0, 1.0);
        if p <= 0.0 {
            return;
        }
        let mut next: Vec<ChainState> = Vec::with_capacity(self.states.len() * 2);
        for s in &self.states {
            let ke = self.k_eff(s, t);
            if ke == 0 {
                next.push(*s);
                continue;
            }
            if p < 1.0 {
                next.push(ChainState {
                    p: s.p * (1.0 - p),
                    ..*s
                });
            }
            let mut o = *s;
            o.p = s.p * p;
            o.c += 1;
            if o.c >= count {
                o.k = 0;
                o.c = 0;
            }
            next.push(o);
        }
        self.states = next;
        self.merge(t);
    }

    /// Merges equal states; states with no live stack and zero counters become the empty state.
    fn merge(&mut self, t: i64) {
        let d = self.d;
        let slo = self.shared_lose_one;
        let k_eff = |s: &ChainState| -> u32 {
            if s.k == 0 || d == i64::MAX {
                return s.k;
            }
            let age = t.saturating_sub(s.tl);
            if slo {
                s.k.saturating_sub((age / d.max(1)).clamp(0, i64::from(u32::MAX)) as u32)
            } else if age < d {
                s.k
            } else {
                0
            }
        };
        for s in &mut self.states {
            if k_eff(s) == 0 && s.c == 0 && s.r == 0 {
                s.k = 0;
                s.tl = i64::MIN;
            }
        }
        self.states.sort_by_key(|a| (a.k, a.tl, a.c, a.r));
        let mut out: Vec<ChainState> = Vec::with_capacity(self.states.len());
        for s in self.states.drain(..) {
            match out.last_mut() {
                Some(l) if (l.k, l.tl, l.c, l.r) == (s.k, s.tl, s.c, s.r) => l.p += s.p,
                _ => out.push(s),
            }
        }
        out.retain(|s| s.p > crate::spec_constants::EV_BRANCH_WEIGHT_EPS);
        self.states = out;
    }

    /// Feeds the trigger units of one event (after its procs, 08 §4.3: P4b gains) and its reset and use events.
    #[allow(clippy::too_many_arguments)]
    fn event(
        &mut self,
        t: i64,
        ev: &EventEv,
        shot: &ShotRec,
        shot_event: bool,
        ra: &ResolvedAttack,
        own_attack: bool,
    ) {
        if !own_attack {
            return;
        }
        // Reset by a miss (04 E-4.9, 08 E-8.15: a shot's miss and its own units are one outcome; TV-08-34).
        if let Some((TriggerId::OnMiss, count)) = &self.reset
            && shot_event
        {
            self.miss_step(t, ev, shot, ra, u32::from(*count));
            return;
        }
        // `hit_unit = input`: the inputs this event finishes (04 §4.1, 08 E-8.15).
        if self.hit_unit == HitUnit::Input {
            for (tc, z) in self.input.feed(t, ev, shot, shot_event) {
                self.input_unit(tc, &z);
            }
        }
        let mut us: SmallVec<[f64; 8]> = SmallVec::new();
        match &self.trig {
            TriggerId::CountWithin { of, n, window } => {
                let mut qs: SmallVec<[f64; 8]> = SmallVec::new();
                event_units(of, self.hit_unit, ev, shot, shot_event, ra, &mut qs);
                let w_us = grid(window.max(0.0));
                for q in qs {
                    let p = count_within_p(q, t, &self.of_units, *n, w_us);
                    self.of_units.push((t, q));
                    us.push(p);
                }
                let lo = self.of_units.partition_point(|(x, _)| t - *x > w_us);
                self.of_units.drain(..lo);
            }
            TriggerId::NextShotAfter(x) => {
                event_units(x, self.hit_unit, ev, shot, shot_event, ra, &mut us)
            }
            tr => event_units(tr, self.hit_unit, ev, shot, shot_event, ra, &mut us),
        }
        for q in us {
            self.unit(t, self.chance * q);
        }
        if let Some((rt, _)) = self.reset.clone() {
            let mut rs: SmallVec<[f64; 8]> = SmallVec::new();
            event_units(&rt, self.hit_unit, ev, shot, shot_event, ra, &mut rs);
            for p in rs {
                self.reset_event(t, p);
            }
        }
    }

    /// One finished input unit of `hit_unit = input` at t̂ with its products `z` ([`InputAcc`]): the gain trigger's unit
    /// (`count_within`'s `of` through its window, `next_shot_after`'s inner trigger) and the reset trigger's.
    fn input_unit(&mut self, t: i64, z: &UnitZ) {
        let p = match &self.trig {
            TriggerId::CountWithin { of, n, window } => {
                let q = z.success(of);
                let w_us = grid(window.max(0.0));
                let p = count_within_p(q, t, &self.of_units, *n, w_us);
                self.of_units.push((t, q));
                let lo = self.of_units.partition_point(|(x, _)| t - *x > w_us);
                self.of_units.drain(..lo);
                p
            }
            TriggerId::NextShotAfter(x) => z.success(x),
            tr => z.success(tr),
        };
        self.unit(t, self.chance * p);
        if let Some((rt, _)) = self.reset.clone() {
            let q = z.success(&rt);
            if q > 0.0 {
                self.reset_event(t, q);
            }
        }
    }

    /// The per-shot step of `reset_on = (on_miss, count)` (08 E-8.15, TV-08-34): with P(miss) no unit and a reset
    /// event; otherwise h ≥ 1 pellets hit with the binomial law of the shot's pellet count, each with its extra hits a
    /// trigger unit with chance × P(trigger condition | it hits).
    fn miss_step(&mut self, t: i64, ev: &EventEv, shot: &ShotRec, ra: &ResolvedAttack, count: u32) {
        let beam = ra.firing.trigger == wfd_model::Trigger::Held && shot.melee.is_none();
        let x = if beam || shot.melee.is_some() {
            1.0
        } else {
            ra.ms.max(0.0) * shot.pellets.max(0.0)
        };
        let f_a = (ra.hit_fraction * shot.weight).clamp(0.0, 1.0);
        let n = x.floor() as u32;
        let fr = x - x.floor();
        // P(h) = Σ_n P(n_p = n)·C(n, h)·f_a^h·(1 − f_a)^(n − h).
        let binom = |nn: u32| -> Vec<f64> {
            let mut v = vec![0.0; nn as usize + 1];
            for (h, x) in v.iter_mut().enumerate() {
                let c = (0..h).fold(1.0, |acc, i| {
                    acc * f64::from(nn - i as u32) / (i as f64 + 1.0)
                });
                *x = c * libm::pow(f_a, h as f64) * libm::pow(1.0 - f_a, f64::from(nn) - h as f64);
            }
            v
        };
        let mut ph = vec![0.0; n as usize + 2];
        for (h, p) in binom(n).iter().enumerate() {
            ph[h] += (1.0 - fr) * p;
        }
        if fr > 0.0 {
            for (h, p) in binom(n + 1).iter().enumerate() {
                ph[h] += fr * p;
            }
        }
        // P(trigger condition | it hits) of one pellet and its extra hits (the first instance: pellets of a shot
        // are alike).
        let mut q_one: SmallVec<[f64; 4]> = SmallVec::new();
        if let Some(i) = ev.instances.first() {
            q_one.push(inst_p(&self.trig, i));
            for xh in &i.unit.xh[..usize::from(i.unit.xh_n)] {
                q_one.push(xh_p(&self.trig, i, xh));
            }
        }
        let start = std::mem::take(&mut self.states);
        let mut acc: Vec<ChainState> = Vec::new();
        for (h, p_h) in ph.iter().enumerate() {
            if *p_h <= 0.0 {
                continue;
            }
            self.states = start
                .iter()
                .map(|s| ChainState { p: s.p * p_h, ..*s })
                .collect();
            if h == 0 {
                for s in &mut self.states {
                    s.r += 1;
                    if s.r >= count {
                        s.k = 0;
                        s.r = 0;
                    }
                }
            } else {
                for _ in 0..h {
                    for q in q_one.clone() {
                        self.unit(t, self.chance * q);
                    }
                }
            }
            acc.append(&mut self.states);
        }
        self.states = acc;
        self.merge(t);
    }

    /// Whether `shot` is a use of the effect (04 §4.2 `consume_on`: next shot or next heavy).
    fn is_use(&self, shot: &ShotRec) -> bool {
        match self.consume {
            ConsumeOn::None => false,
            ConsumeOn::NextHeavy => shot.flags.contains(ShotFlags::HEAVY),
            ConsumeOn::NextShot | ConsumeOn::NextShots(_) => true,
        }
    }
}

/// The first trigger of a gain condition with its chance and hit unit (domain-model.md §12.1).
fn gain_trigger(c: &wfd_model::Cond) -> Option<(&TriggerId, f64, HitUnit)> {
    match c {
        wfd_model::Cond::Trigger {
            trigger,
            chance,
            hit_unit,
            ..
        } => Some((trigger, *chance, *hit_unit)),
        wfd_model::Cond::All(v) | wfd_model::Cond::Any(v) => v.iter().find_map(gain_trigger),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// `counter_bonus` counters along the walk (04 §5.4, E-4.21; 07 §7.5; 08 E-8.15)

/// One `counter_bonus` counter of an attack of the unit along the walk: the expected value the kernel reads as
/// `PointState.counters[n]` (`StateVar::Counter`) before each event of the attack. Input and throw counters are the
/// schedule's (07 §7.5: `MeleeHit.n_anim`, `n_thr`; `mechanics::counter_bonus::schedule_count`). Hit counters
/// (Secondary Enervate, Hata-Satya) walk the forward distribution over (h, b) of 08 E-8.15 / 04 E-4.21 along their hit
/// units in the order of 08 §4.3: each unit that exists raises h by one and is a reset event with its P(k ≥ K) (K of
/// `reset_on = crit_tier_at_least`), the probability at h taken from the event's instances at the counter's expected
/// value h̄ shifted linearly by the counter's crit-chance step (P(k ≥ 2 | CC) = CC − 1 in [1, 2], 02 E-2.7), b ← b + 1
/// on a reset event and (h, b) ← (0, 0) at `reset_after`; `reset_on = reload` at the first shot after a reload,
/// `heavy`/`other_input` at a change of melee input (`mechanics::counter_bonus::input_reset`). The kernel evaluates
/// the event at E[min(h, cap)] (exact for E[c], which is linear in CC without Vigilante, 08 E-8.15). Approximations:
/// every instance of one event reads h before the event (the units of a shot after its first: an extra hit, a
/// child, see the same h; the per-unit rules are open item 04 E-4.21, docs/project/open-items.md §17); an input unit
/// counts at its first strike and takes each strike's reset event; a zero-delay child reads its root's counters.
#[derive(Debug, Clone)]
struct CounterWalk {
    /// The attack position whose mechanic it is.
    pos: usize,
    /// n of its `mech.<n>` slot.
    slot: usize,
    /// The parameters at the pick's rank.
    p: wfd_model::CounterBonusParams,
    /// The cap (∞ with `unbounded`).
    cap: f64,
    /// dCC per count (the crit-chance stats; 0 otherwise).
    step: f64,
    /// The reset-event tier K (`crit_tier_at_least`).
    tier: Option<u8>,
    /// The resets that return the counter to 0.
    resets: u32,
    /// The law of (h, b) (hit counters).
    dist: Vec<((u32, u32), f64)>,
    /// The kind of the last melee record (`heavy`/`other_input` resets).
    last_kind: Option<crate::schedule::MeleeKind>,
}

/// The unit's attacks carry `counter_bonus` counters that the walk follows (`WindowFast` does not cover them).
pub(crate) fn has_counters(unit: &UnitPrep) -> bool {
    !CounterWalk::of_unit(unit).is_empty()
}

impl CounterWalk {
    /// The counters of every attack of the unit.
    fn of_unit(unit: &UnitPrep) -> Vec<CounterWalk> {
        use crate::mechanics::counter_bonus::ranked;
        let mut out = Vec::new();
        for (pos, ua) in unit.attacks.iter().enumerate() {
            for m in &ua.mechs {
                let wfd_model::Mechanic::CounterBonus(p0) = &m.mechanic else {
                    continue;
                };
                let Some(slot) = m.mech_slot.map(usize::from) else {
                    continue;
                };
                if slot >= crate::resolve::N_MECH {
                    continue;
                }
                let p = ranked(p0, m.rank).into_owned();
                let cr = &ua.ra.crit;
                let step = match p.stat {
                    wfd_model::StatKey::CcAbs => m.magnitude * cr.cc_final_mul,
                    wfd_model::StatKey::CcRel => {
                        m.magnitude * (cr.cc0 + cr.cc_base_add) * cr.cc_final_mul
                    }
                    _ => 0.0,
                };
                let tier = match p.reset_on {
                    Some(wfd_model::CounterReset::CritTierAtLeast(k)) => Some(k),
                    _ => None,
                };
                out.push(CounterWalk {
                    pos,
                    slot,
                    cap: if p.unbounded {
                        f64::INFINITY
                    } else {
                        f64::from(p.max)
                    },
                    step,
                    tier,
                    resets: u32::from(p.reset_after.unwrap_or(1).max(1)),
                    p,
                    dist: vec![((0, 0), 1.0)],
                    last_kind: None,
                });
            }
        }
        out
    }

    fn reset(&mut self) {
        self.dist.clear();
        self.dist.push(((0, 0), 1.0));
    }

    /// E[min(h, cap)].
    fn mean(&self) -> f64 {
        self.dist
            .iter()
            .map(|((h, _), p)| p * f64::from(*h).min(self.cap))
            .sum()
    }

    /// The counter the kernel reads before an event of its attack with the shot record `shot` (`shot_event` false: a
    /// delayed child's event).
    fn before(&mut self, shot: &ShotRec, shot_event: bool) -> f64 {
        use crate::mechanics::counter_bonus::{input_reset, schedule_count};
        if self.p.per_event != wfd_model::CounterEvent::Hit {
            return schedule_count(&self.p, None, shot).unwrap_or(0.0);
        }
        if shot_event {
            let reload = self.p.reset_on == Some(wfd_model::CounterReset::Reload)
                && shot.flags.contains(ShotFlags::AFTER_RELOAD);
            let input = shot.melee.is_some_and(|m| {
                let last = self.last_kind.replace(m.kind);
                input_reset(self.p.reset_on, last, m.kind)
            });
            if reload || input {
                self.reset();
            }
        }
        self.mean()
    }

    /// One hit unit after the event: it exists with probability `q` and is a reset event at count h with
    /// `p_reset(h)` (joint with existence); `inc` false: an input's later strike (a reset event only).
    fn unit(&mut self, q: f64, inc: bool, p_reset: &dyn Fn(u32) -> f64) {
        let q = q.clamp(0.0, 1.0);
        if q <= 0.0 {
            return;
        }
        let cap_h = if self.cap.is_finite() {
            self.cap.max(0.0) as u32
        } else {
            u32::MAX
        };
        let mut next: Vec<((u32, u32), f64)> = Vec::with_capacity(self.dist.len() * 2);
        let mut push = |k: (u32, u32), p: f64| {
            if p > 0.0 {
                next.push((k, p));
            }
        };
        for &((h, b), p) in &self.dist {
            let r = if self.tier.is_some() {
                p_reset(h).clamp(0.0, q)
            } else {
                0.0
            };
            push((h, b), p * (1.0 - q));
            let h1 = if inc {
                h.saturating_add(1).min(cap_h)
            } else {
                h
            };
            push((h1, b), p * (q - r));
            if b + 1 >= self.resets {
                push((0, 0), p * r);
            } else {
                push((h1, b + 1), p * r);
            }
        }
        next.sort_by_key(|x| x.0);
        let mut merged: Vec<((u32, u32), f64)> = Vec::with_capacity(next.len());
        for (k, p) in next {
            match merged.last_mut() {
                Some(l) if l.0 == k => l.1 += p,
                _ => merged.push((k, p)),
            }
        }
        merged.retain(|x| x.1 > crate::spec_constants::EV_BRANCH_WEIGHT_EPS);
        self.dist = merged;
    }

    /// The hit units of the event `ev` of its attack (evaluated at the counter `h_bar`), after the event (P4b).
    fn after(&mut self, ev: &EventEv, shot: &ShotRec, shot_event: bool, h_bar: f64) {
        if self.p.per_event != wfd_model::CounterEvent::Hit {
            return;
        }
        let step = self.step;
        let tier = self.tier.unwrap_or(2);
        // P(k ≥ K) of an instance at count h, shifted linearly from its value at h̄ (02 E-2.7).
        let shifted = move |i: &InstanceSummary, h: u32| -> f64 {
            let p = if tier <= 1 { i.p_crit } else { i.p_big };
            (p + step * (f64::from(h) - h_bar)).clamp(0.0, 1.0)
        };
        match self.p.hit_unit {
            HitUnit::Input if shot_event && shot.melee.is_some() => {
                let start = shot.flags.contains(ShotFlags::INPUT_START);
                let all: SmallVec<[InstanceSummary; 4]> = ev.instances.iter().copied().collect();
                let q = 1.0 - ev.units.input.none;
                self.unit(if start { q } else { 1.0 }, start, &|h| {
                    1.0 - all
                        .iter()
                        .map(|i| 1.0 - i.w * shifted(i, h))
                        .product::<f64>()
                });
            }
            // A ranged shot is one input; a shot unit holds its pellets, its copies and extra hits units of their own
            // (an input's are instances of it).
            HitUnit::Shot | HitUnit::Input if shot_event => {
                let pellets: SmallVec<[InstanceSummary; 4]> = ev
                    .instances
                    .iter()
                    .filter(|i| i.kind != InstanceKind::Duplicate)
                    .copied()
                    .collect();
                let q = 1.0 - ev.units.shot.none;
                self.unit(q, true, &|h| {
                    1.0 - pellets
                        .iter()
                        .map(|i| 1.0 - i.w * shifted(i, h))
                        .product::<f64>()
                });
                if self.p.hit_unit == HitUnit::Shot {
                    self.derived(ev, &shifted);
                }
            }
            // A delayed child's instances are instances of their input's unit.
            HitUnit::Input => {}
            _ => {
                for i in ev.instances.iter() {
                    let i = *i;
                    self.unit(i.w, true, &|h| i.w * shifted(&i, h));
                    for _ in 0..i.unit.xh_n {
                        self.unit(i.w, true, &|_| 0.0);
                    }
                }
            }
        }
    }

    /// The Melee Duplicate copies and extra hits of a shot unit's event, units of their own (04 §4.1, EC-04-45): an
    /// extra hit never a reset event (its k is its parent's, 04 E-4.21).
    fn derived(&mut self, ev: &EventEv, shifted: &dyn Fn(&InstanceSummary, u32) -> f64) {
        for i in ev.instances.iter() {
            let i = *i;
            if i.kind == InstanceKind::Duplicate {
                self.unit(i.w, true, &|h| i.w * shifted(&i, h));
            }
            for _ in 0..i.unit.xh_n {
                self.unit(i.w, true, &|_| 0.0);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The walk

/// The live count of status `s` at τ over the records [lo, n) whose procs of s cover τ (08 E-8.4: t_e + D > τ),
/// scanning back from n while the longest duration can still reach τ.
#[allow(clippy::too_many_arguments)]
fn live(
    recs: &[Rec],
    lo: usize,
    n: usize,
    s: usize,
    tau: i64,
    dmax: i64,
    n_ext: u8,
    cap: u8,
) -> LiveCount {
    let mut c = 0.0;
    let mut mu = 0.0;
    let mut z = 1.0;
    for r in recs[lo..n].iter().rev() {
        if dmax != i64::MAX && r.t.saturating_add(dmax) <= tau {
            break;
        }
        if r.pi[s] <= 0.0 && r.eta[s] <= 0.0 {
            continue;
        }
        if r.dur[s] != i64::MAX && r.t.saturating_add(r.dur[s]) <= tau {
            continue;
        }
        c += r.certain[s];
        mu += (r.eta[s] - r.certain[s]).max(0.0);
        z *= 1.0 - r.pi[s];
    }
    LiveCount {
        certain: c.round().max(0.0) as u32,
        mu,
        z,
        n_ext,
        cap,
    }
}

/// The conditional count of 08 E-8.9 step 4b without the earlier instances of the seed's own event.
fn without_siblings(c: LiveCount, sib: ProcCount) -> LiveCount {
    if sib.eta <= 0.0 && sib.certain <= 0.0 {
        return c;
    }
    let cert = sib.certain.round().max(0.0) as u32;
    LiveCount {
        certain: c.certain.saturating_sub(cert),
        mu: (c.mu - (sib.eta - sib.certain).max(0.0)).max(0.0),
        z: if sib.certain <= 0.0 && sib.z > 0.0 {
            (c.z / sib.z).min(1.0)
        } else {
            c.z
        },
        ..c
    }
}

/// The flat-strip terms of 05 E-5.11 on `view` (08 E-8.9 step 5): `(strip_flat_per_hit, r_flat)` of `ra` on an
/// armored view of an armored, strippable, non-object target, else (0, 0).
pub(crate) fn flat_terms(
    cs: &crate::compile::CompiledScenario,
    ra: &ResolvedAttack,
    view: View,
) -> (f64, f64) {
    let en = &cs.enemy;
    let armored = matches!(view, View::Armor | View::Layered)
        && en.armor0 > 0.0
        && !en.is_object
        && !en.flags.contains(wfd_model::EnemyFlags::STRIP_IMMUNE_FLAT);
    if armored {
        (ra.target.flat_per_hit, en.ext.flat_strip_rate)
    } else {
        (0.0, 0.0)
    }
}

/// The qualifying flat-strip hits of an event (05 §9.4 as the simulator counts them: the direct instances with their
/// existence weights).
pub(crate) fn flat_hits(ev: &EventEv) -> f64 {
    ev.instances
        .iter()
        .filter(|x| x.kind == InstanceKind::Direct)
        .map(|x| x.w)
        .sum()
}

/// The Heat state under T-43 external Heat (08 E-8.8: P_H ≡ 1, P_kh(4) ≡ 1).
const EXTERNAL_HEAT: HeatDist = HeatDist {
    live: [0.0, 0.0, 0.0, 0.0, 1.0],
    dead: [0.0; 5],
};

/// The factor by which T-43 external Heat changes the tick multiplier X of an own Heat proc of `ra` (03 §6.3 HEA,
/// §10.3; 08 E-8.8 "X̄_e … with the external source's inherited E^dot_HEA and F_tick"): the episode's first source is
/// the external one, so every own proc takes E^dot_HEA = v of T-26 `heatInherit` and F_tick = F_inh (each 0 when
/// unset) instead of its own `(1 + E^dot_HEA)·(1 + F)`; compat D-028: E^dot = v when set, F its own
/// (`status::heat::inherit_external`). 1 without external Heat.
pub fn external_heat_x(ctx: &StageCtx, ra: &ResolvedAttack) -> f64 {
    let h = StatusType::HEA.index();
    if ra.status.n_ext[h] == 0 {
        return 1.0;
    }
    let k = crate::status::rules::k_dot(ctx, StatusType::HEA);
    let own_e = if k > 0.0 { ra.status.dot_k[h] / k } else { 1.0 };
    let v = ra.status.heat_inherit;
    let own_f = 1.0 + ra.faction;
    if own_e <= 0.0 || own_f <= 0.0 {
        return 1.0;
    }
    if ctx
        .compat
        .contains(wfd_model::CompatFlags::D028_HEAT_INHERIT)
    {
        return if v != 0.0 { (1.0 + v) / own_e } else { 1.0 };
    }
    (1.0 + v) * (1.0 + ra.status.heat_inherit_faction) / (own_e * own_f)
}

/// The walk's shared data.
struct Walk<'u, 'a> {
    unit: &'u UnitPrep<'a>,
    view: View,
    consts: Vec<AttackConst>,
    dmax: [i64; N_ST],
    recs: Vec<Rec>,
    heat: HeatTrack,
    /// Per record: the HEA quantities of E-8.8.
    heat_ev: Vec<HeatEvent>,
    /// The flat-strip qualifying hits before each record (prefix sums).
    flat_prefix: Vec<f64>,
    active: [bool; N_ST],
    /// HP/HP_max along the expected path (`WalkOpts::hp_path`; empty: 1).
    hp_path: &'u [(i64, f64)],
}

impl Walk<'_, '_> {
    /// The state of a consumer at τ after the records [0, n) on behalf of the attack at `pos`, with the live counts of
    /// `need` (every active status when empty) and the Heat law.
    fn state(&self, pos: usize, n: usize, tau: i64, need: &[StatusType], heat: bool) -> EvState {
        let ac = &self.consts[pos];
        let ra = &self.unit.attacks[pos].ra;
        let mut p = fresh_point();
        p.og_present = self.view == View::Overguard;
        p.n_ext = ra.status.n_ext;
        p.t = tau as f64 / crate::spec_constants::TIME_GRID_PER_S;
        p.hp_frac = hp_at(self.hp_path, tau);
        let mut es = EvState::of(&p, ra, self.view);
        for s in 0..N_ST {
            if !self.active[s] && ac.n_ext[s] == 0 {
                continue;
            }
            if !need.is_empty() && !need.iter().any(|x| x.index() == s) {
                continue;
            }
            es.live[s] = live(
                &self.recs,
                0,
                n,
                s,
                tau,
                self.dmax[s],
                ac.n_ext[s],
                ac.caps[s],
            );
        }
        let h = StatusType::HEA.index();
        if heat && ac.n_ext[h] > 0 {
            // T-43 external Heat (08 E-8.8, §5.3): one episode live for the whole evaluation, P_H ≡ 1 and P_kh(4) ≡ 1;
            // own procs never ignite (03 §6.3).
            es.heat = EXTERNAL_HEAT;
        } else if heat && self.active[h] {
            es.heat = self.heat.strip(n, tau);
        }
        es
    }

    /// The expected flat strip s_flat at τ before the records [0, n) are joined by the consumer (05 E-5.11; 08 E-8.9
    /// step 5): `strip_flat_per_hit·(qualifying hits before) + r_flat·τ` on an armored view.
    fn s_flat(&self, pos: usize, n: usize, tau: i64) -> f64 {
        let (fph, rate) = flat_terms(self.unit.cs, &self.unit.attacks[pos].ra, self.view);
        let hits = self.flat_prefix.get(n).copied().unwrap_or(0.0);
        fph * hits + rate * (tau as f64 / crate::spec_constants::TIME_GRID_PER_S)
    }

    /// The records [0, n) with t < u (a P2 consumer at u).
    fn before(&self, u: i64) -> usize {
        self.recs.partition_point(|r| r.t < u)
    }
}

/// HP/HP_max before a consumer at τ on the step function `path` (`WalkOpts::hp_path`): the last entry with t̂ < τ, 1
/// before the first.
fn hp_at(path: &[(i64, f64)], tau: i64) -> f64 {
    let k = path.partition_point(|(t, _)| *t < tau);
    if k == 0 { 1.0 } else { path[k - 1].1 }
}

/// 08 E-8.12: the window walk of a prepared unit on one view (one status timeline; a unit with T-22 off is walked
/// member by member by the caller, `ev::group::timelines`): [`window_walk`] with the default options.
pub fn window_exact(unit: &UnitPrep, req: &WindowReq, ws: &mut Workspace) -> WindowOut {
    window_walk(unit, req, &WalkOpts::default(), ws)
}

/// Per walked event: what the direct accounting after the walk reads (the event's attack position, its delayed-child
/// link, its zero-delay children's positions, its shot cost and E[n_MAG] before it).
#[derive(Debug, Clone)]
struct EventMeta {
    pos: usize,
    link: Option<usize>,
    children: SmallVec<[usize; 2]>,
    cost: f64,
    n_mag: f64,
    /// The kernel evaluated it (always, except a `WindowFast` hold).
    node: bool,
}

/// The window walk of 08 E-8.12 with the options of [`WalkOpts`] (T15c): the landings of the expected path of E-8.21,
/// the HP path of its health-threshold predicates, and the `WindowFast` node plan (`ev::window_fast`), under which only
/// the plan's nodes are evaluated by the kernel and every other event holds the procs of its node and takes its damage
/// and its ticks by interpolation over the nodes of its piece.
pub fn window_walk(
    unit: &UnitPrep,
    req: &WindowReq,
    opts: &WalkOpts,
    ws: &mut Workspace,
) -> WindowOut {
    let view = req.view;
    let fast = opts.fast;
    let t_win_us = grid(req.t_win).max(0);
    let bins = Bins::new(req.t_win, req.bin_s);
    let mut out = WindowOut {
        view: Some(view),
        t_win: req.t_win,
        bins: vec![0.0; bins.n],
        ..WindowOut::default()
    };
    let events = unit.events(t_win_us);
    let og = view == View::Overguard;
    let consts: Vec<AttackConst> = unit
        .attacks
        .iter()
        .enumerate()
        .map(|(p, a)| AttackConst {
            dur: durations_us(&unit.cx(p), &a.ra),
            caps: if og {
                a.ra.status.caps_og
            } else {
                a.ra.status.caps
            },
            n_ext: a.ra.status.n_ext,
            class: crate::enemy::InstanceClass {
                radial: a.ra.roles.contains(wfd_model::AttackRoles::RADIAL),
                melee: Some(a.ra.melee.is_some()),
                tick: true,
                ms_att: 1.0,
            },
        })
        .collect();
    let mut dmax = [0i64; N_ST];
    for c in &consts {
        for (m, d) in dmax.iter_mut().zip(c.dur) {
            *m = (*m).max(d);
        }
    }
    // Heat (08 §5.4): one D for the unit, the largest D_HEA of its Heat sources, and the strip intervals of that
    // source's SD*.
    let h = StatusType::HEA.index();
    let heat_src = (0..unit.attacks.len())
        .max_by_key(|p| consts[*p].dur[h])
        .unwrap_or(0);
    let sd_star = {
        let ra = &unit.attacks[heat_src].ra;
        sd_eff(ra.status.sd, ra.status.sd_type[h])
    };
    let heat_track = HeatTrack::new(
        dmax[h].min(i64::MAX / 4),
        grid(heat_up_interval(sd_star)),
        grid(heat_down_interval(sd_star)),
    );
    let mut w = Walk {
        unit,
        view,
        consts,
        dmax,
        recs: Vec::with_capacity(events.len()),
        heat: heat_track,
        heat_ev: Vec::with_capacity(events.len()),
        flat_prefix: vec![0.0],
        active: [false; N_ST],
        hp_path: opts.hp_path,
    };
    // The conditions of the build (class (b) stacks walked by E-8.15; switches at u_e).
    let cx0 = unit.cx(0);
    let mut conds: Vec<CondWalk> = cx0
        .conditions
        .iter()
        .enumerate()
        .take(MAX_COND_VARS)
        .filter_map(|(p, id)| CondWalk::of(&cx0, p, *id))
        .collect();
    let uptimes = switch_uptimes(&cx0);
    let mut counters = CounterWalk::of_unit(unit);
    let mut branching: Vec<Option<Branching>> = (0..unit.attacks.len()).map(|_| None).collect();
    let mut prev_ev: Vec<Option<EventEv>> = vec![None; unit.attacks.len()];
    // Per firing root: the sniper-combo multiplier of each shot (06 E-6.16a; 1 without a sniper combo).
    let sniper: Vec<Vec<f64>> = unit
        .firing
        .iter()
        .map(|fp| sniper_per_shot(unit, fp.pos, &fp.sched))
        .collect();
    // Reload units of the conditions (on_reload, on_reload_from_empty) in time order.
    let mut reloads: Vec<(i64, bool)> = unit
        .firing
        .iter()
        .flat_map(|fp| {
            fp.sched
                .reloads
                .iter()
                .map(|r| (grid(r.start), r.from_empty))
        })
        .filter(|(t, _)| *t <= t_win_us)
        .collect();
    reloads.sort_unstable();
    let mut next_reload = 0;
    let mut tiers = [0.0; N_TIER_BINS];
    let mut tier_w = 0.0;
    let mut metas: Vec<EventMeta> = Vec::with_capacity(events.len());
    // WindowFast: the last node and its state summary.
    let mut fast_last: Option<(usize, crate::ev::window_fast::StateSummary)> = None;
    let h_idx = StatusType::HEA.index();

    for (k_ev, we) in events.iter().enumerate() {
        // Reloads before this event feed the conditions.
        while next_reload < reloads.len() && reloads[next_reload].0 <= we.t {
            let (tr, empty) = reloads[next_reload];
            for c in &mut conds {
                let p = match c.trig {
                    TriggerId::OnReload => 1.0,
                    TriggerId::OnReloadFromEmpty if empty => 1.0,
                    _ => 0.0,
                };
                c.unit(tr, c.chance * p);
                if let Some((TriggerId::OnReload, _)) = c.reset {
                    c.reset_event(tr, 1.0);
                }
            }
            next_reload += 1;
        }
        let (f, i, link) = match we.kind {
            EventKind::Shot { firing, shot } => (firing, shot, None),
            EventKind::Child { firing, shot, link } => (firing, shot, Some(link)),
        };
        let fp = &unit.firing[f];
        let parent = fp.sched.shots[i];
        let pos = match link {
            Some(l) => fp.link_pos.get(l).copied().unwrap_or(fp.pos),
            None => unit
                .attacks
                .iter()
                .position(|a| a.attack == parent.attack)
                .unwrap_or(fp.pos),
        };
        let ua = &unit.attacks[pos];
        let cx = unit.cx(pos);
        let shot = match link {
            None => parent,
            Some(_) => ShotRec {
                attack: ua.attack,
                hit: we.time,
                pellets: 1.0,
                ..parent
            },
        };
        let n = w.recs.len();
        // ---- the state before the event (E-8.4, E-8.27, E-8.5/E-8.6, E-8.15, s_flat) ----
        let mut es = w.state(pos, n, we.t, &[], true);
        es.point.t = we.time;
        es.point.switch_on = uptimes;
        for c in &conds {
            if c.pos < MAX_COND_VARS {
                es.point.cond_stacks[c.pos] = c.value(we.t);
            }
        }
        let d_rag = grid(crate::spec_constants::RAGDOLL_DURATION);
        let z_rag: f64 = w
            .recs
            .iter()
            .rev()
            .take_while(|r| we.t - r.t < d_rag)
            .map(|r| 1.0 - r.rag_in.clamp(0.0, 1.0))
            .product();
        es.point.rag = 1.0 - z_rag;
        es.point.s_flat = w.s_flat(pos, n, we.t);
        es.point.sniper_combo = sniper[f].get(i).copied().unwrap_or(1.0);
        if let Some(r) = last_reload_before(&fp.sched.reloads, parent.attack, parent.fire) {
            es.point.marks.reloaded_fraction = r;
        }
        // `counter_bonus` counters of the event's attack (04 E-4.21, 07 §7.5; 08 E-8.15).
        for c in counters.iter_mut().filter(|c| c.pos == pos) {
            es.point.counters[c.slot] = c.before(&shot, link.is_none());
        }
        // ---- consume uses read the state before the shot, then use the stacks ----
        if link.is_none() {
            let hits = 1.0 - shot_miss(&shot, &ua.ra);
            for c in &mut conds {
                if c.is_use(&shot) {
                    c.use_at(we.t, hits);
                }
            }
        }
        // ---- WindowFast (engine.md §7.2, `ev::window_fast`): an event whose state is within the tolerance of the
        // last node's (and not a breakpoint of the plan) is not evaluated: it records the node's procs, its damage
        // and ticks are interpolated after the walk ----
        if let Some(pl) = fast {
            let summ = crate::ev::window_fast::StateSummary::of(&es, &w.active);
            let hold = match &fast_last {
                Some((h, sh)) if !pl.forced(k_ev) && *h < n => {
                    summ.distance(sh) <= crate::spec_constants::FAST_STATE_TOL
                }
                _ => false,
            };
            if hold {
                let h = fast_last.as_ref().map_or(0, |x| x.0);
                let src = &w.recs[h];
                let (eta, pi, certain, dur, rag_in) =
                    (src.eta, src.pi, src.certain, src.dur, src.rag_in);
                let children = src.children.clone();
                let hflat = flat_hits(&src.ev);
                for (a, b) in tiers.iter_mut().zip(src.ev.tiers) {
                    *a += b;
                }
                tier_w += src.ev.tier_w;
                for c in &mut conds {
                    c.event(we.t, &w.recs[h].ev, &shot, link.is_none(), &ua.ra, true);
                }
                let he = HeatEvent {
                    t: we.t,
                    ..w.heat_ev[h]
                };
                w.heat.push(we.t, pi[h_idx]);
                w.heat_ev.push(he);
                let last = *w.flat_prefix.last().unwrap_or(&0.0);
                w.flat_prefix.push(last + hflat);
                metas.push(EventMeta {
                    pos,
                    link,
                    children: children.clone(),
                    cost: shot.cost,
                    n_mag: if opts.landings {
                        es.live[StatusType::MAG.index()].mean()
                    } else {
                        0.0
                    },
                    node: false,
                });
                w.recs.push(Rec {
                    t: we.t,
                    pos,
                    eta,
                    pi,
                    certain,
                    dur,
                    rag_in,
                    children,
                    ev: EventEv::default(),
                });
                continue;
            }
            fast_last = Some((n, summ));
        }
        // ---- the event ----
        let mut children_pos: SmallVec<[usize; 2]> = SmallVec::new();
        let ev = match link {
            None => {
                let zl = unit.zero_delay_links(f, i);
                let mut cu: SmallVec<[(usize, f64); 2]> = SmallVec::new();
                for l in zl {
                    let cp = fp.link_pos[l];
                    let times = unit.child_times_at(f, i, l, we.t).max(1) as f64;
                    cu.push((cp, unit.child_n(f, &parent, l, view) * times));
                    children_pos.push(cp);
                }
                let ctxs: SmallVec<[EvalCtx; 2]> = cu.iter().map(|(cp, _)| unit.cx(*cp)).collect();
                let units: SmallVec<[ChildUnit; 2]> = cu
                    .iter()
                    .zip(&ctxs)
                    .map(|((cp, nn), ccx)| ChildUnit {
                        cx: *ccx,
                        ra: &unit.attacks[*cp].ra,
                        mechs: &unit.attacks[*cp].mechs,
                        n: *nn,
                    })
                    .collect();
                let b = branching[pos].get_or_insert_with(|| Branching::new(unit, pos, ws));
                b.event(unit, pos, &shot, &es, view, &units, prev_ev[pos].as_ref())
            }
            Some(l) => {
                let times = unit.child_times_at(f, i, l, we.t).max(1) as f64;
                let nn = unit.child_n(f, &parent, l, view) * times;
                child_event(&cx, &ua.mechs, &ua.ra, &shot, &es, view, nn)
            }
        };
        // ---- record ----
        let rag_in = ragdoll_entry(&cx, &shot, &ev, &es, view);
        let flat_hits = flat_hits(&ev);
        for s in 0..N_ST {
            if ev.pi[s] > 0.0 || ev.eta[s] > 0.0 {
                w.active[s] = true;
            }
        }
        // Heat of E-8.8: v with the seeds' Heat indicator at 0 (ignition) and 1 (joining) when the CO count reads Heat.
        let pi_h = ev.pi[h];
        let (v_ign, v_live) = if pi_h > 0.0 && ev.heat_v > 0.0 {
            heat_values(&cx, ua, &shot, &es, view, &ev)
        } else {
            (ev.heat_v, ev.heat_v)
        };
        w.heat.push(we.t, pi_h);
        // T-43 external Heat: every own proc inherits the external source's E^dot_HEA and F_tick (03 §6.3, §10.3).
        let x_ext = external_heat_x(&cx.stage, &ua.ra);
        w.heat_ev.push(HeatEvent {
            t: we.t,
            pi: pi_h,
            v_ign: v_ign * x_ext,
            v_live: v_live * x_ext,
            eta: ev.eta[h],
            x_bar: if ev.eta[h] > 0.0 {
                x_ext * ev.heat_xeta / ev.eta[h]
            } else {
                0.0
            },
        });
        let last = *w.flat_prefix.last().unwrap_or(&0.0);
        w.flat_prefix.push(last + flat_hits);
        // Direct damage lands at the event's time (08 E-8.1a: only events up to t_win exist): accounted after the walk
        // (`account_direct`), where `WindowFast` interpolates the events that are not nodes.
        metas.push(EventMeta {
            pos,
            link,
            children: children_pos.clone(),
            cost: shot.cost,
            n_mag: if opts.landings {
                es.live[StatusType::MAG.index()].mean()
            } else {
                0.0
            },
            node: true,
        });
        for (a, b) in tiers.iter_mut().zip(ev.tiers) {
            *a += b;
        }
        tier_w += ev.tier_w;
        // Condition gains of the event (P4b, after its procs).
        for c in &mut conds {
            c.event(we.t, &ev, &shot, link.is_none(), &ua.ra, true);
        }
        for c in counters.iter_mut().filter(|c| c.pos == pos) {
            let h_bar = es.point.counters[c.slot];
            c.after(&ev, &shot, link.is_none(), h_bar);
        }
        prev_ev[pos] = Some(ev.clone());
        let mut dur = w.consts[pos].dur;
        // A zero-delay child's procs carry their own durations; the event takes the longest per status.
        for cp in &children_pos {
            for (m, d) in dur.iter_mut().zip(w.consts[*cp].dur) {
                *m = (*m).max(d);
            }
        }
        if req.keep {
            out.events.push(EventRec {
                t: we.time,
                attack: ua.attack,
                state: es,
                ev: ev.clone(),
            });
        }
        w.recs.push(Rec {
            t: we.t,
            pos,
            eta: ev.eta,
            pi: ev.pi,
            certain: ev.certain,
            dur,
            rag_in,
            children: children_pos,
            ev,
        });
    }
    // ---- WindowFast: the interpolation of every held event between the nodes of its piece ----
    let interp = fast.map(|pl| {
        let nodes: Vec<bool> = metas.iter().map(|m| m.node).collect();
        let times: Vec<f64> = events.iter().map(|e| e.time).collect();
        pl.interpolation(&nodes, &times)
    });
    let interp = interp.as_ref();
    // ---- direct damage of every event at its time (with WindowFast's interpolation) ----
    account_direct(
        &w,
        &events,
        &metas,
        interp,
        &bins,
        t_win_us,
        opts.landings,
        &mut out,
    );
    // ---- DoT ticks and Blast hits at their landing points (E-8.11) ----
    match interp {
        None => {
            let mut sink = |x: TickLand| land_tick(&mut out, &bins, t_win_us, opts.landings, &x);
            dot_ticks_emit(&w, None, &mut sink);
        }
        Some(ip) => fast_ticks(&w, ip, &bins, t_win_us, opts.landings, &mut out),
    }
    // ---- Heat pool (E-8.8) ----
    heat_pool_rec(&w, &bins, t_win_us, opts.landings, &mut out);
    // ---- curves (08 §8.1, §8.3, §8.4) ----
    out.series = bins.to_dps(&out.bins);
    if !opts.sums_only {
        out.uptime = uptime_curves(&w, &bins, t_win_us);
    }
    out.crit_tiers = crit_tiers(&tiers, tier_w);
    out.tier_w = tier_w;
    out.landed = out.direct + out.dot.iter().sum::<f64>() + out.heat;
    out.dps_window = if req.t_win > 0.0 {
        out.landed / req.t_win
    } else {
        0.0
    };
    out
}

/// The reloaded fraction of the attack's last reload ending at or before `fire` (`Per::ReloadedFraction`).
fn last_reload_before(
    reloads: &[crate::schedule::ReloadRec],
    attack: AttackIdx,
    fire: f64,
) -> Option<f64> {
    let g = grid(fire);
    reloads
        .iter()
        .rfind(|r| r.attack == attack && grid(r.end) <= g)
        .map(|r| r.reloaded_fraction)
}

/// The sniper-combo multiplier M̄_snp of each shot of a firing root's schedule (06 E-6.16a; T-12 fixed, T-38 not
/// aiming 1; 1 without a sniper combo).
fn sniper_per_shot(unit: &UnitPrep, pos: usize, sched: &crate::schedule::Schedule) -> Vec<f64> {
    let ra = &unit.attacks[pos].ra;
    let n = sched.shots.len();
    let Some(sn) = ra.firing.sched.sniper else {
        return vec![1.0; n];
    };
    if let Some(m) = sn.fixed {
        return vec![m; n];
    }
    if !sn.aiming {
        return vec![1.0; n];
    }
    let hits: Vec<f64> = sched.shots.iter().map(|s| s.hit).collect();
    let sh = crate::ev::steady::sniper_pmf(&hits, &sched.sniper_decay, ra.ms.max(0.0), sn.min);
    sh.iter().map(|s| s.pellet_weighted).collect()
}

/// v^ign and v^live of an event's Heat procs (08 E-8.8: the seeds' Heat indicator of the CO count fixed at 0 for an
/// igniting event, 1 for a joining one): the plain event at the state with the Heat episode dead and live scales the
/// event's own v (its gate branches and dynamic terms kept); without a CO term both are v.
fn heat_values(
    cx: &EvalCtx,
    ua: &crate::ev::group::UnitAttack,
    shot: &ShotRec,
    es: &EvState,
    view: View,
    ev: &EventEv,
) -> (f64, f64) {
    if ua.ra.co.behaviour == wfd_model::CoBehaviour::None {
        return (ev.heat_v, ev.heat_v);
    }
    let mut dead = *es;
    dead.heat = HeatDist::default();
    let mut live = *es;
    let strip = es.heat.strip();
    live.heat = HeatDist {
        live: strip,
        dead: [0.0; 5],
    };
    let v_mean = event_unit(cx, &ua.mechs, &ua.ra, shot, es, view, &[]).heat_v;
    if v_mean <= 0.0 {
        return (ev.heat_v, ev.heat_v);
    }
    let v0 = event_unit(cx, &ua.mechs, &ua.ra, shot, &dead, view, &[]).heat_v;
    let v1 = event_unit(cx, &ua.mechs, &ua.ra, shot, &live, view, &[]).heat_v;
    (ev.heat_v * v0 / v_mean, ev.heat_v * v1 / v_mean)
}

/// One registration's part of an ELE/GAS tick group at one landing point (08 E-8.11 "+1").
#[derive(Debug, Clone, Copy)]
struct PlusOne {
    /// The status index.
    s: usize,
    /// The landing point û.
    u: i64,
    /// The processing step: 0 for P2 (ticks m ≥ 1 of earlier events), e + 1 for the P4c of event e (its tick 0): two
    /// steps never share a group (03 E-3.5 "formed within one processing step"; EC-08-43).
    phase: usize,
    /// The event.
    e: usize,
    /// The attack position the registration's procs belong to (the event's attack, or its zero-delay child).
    pos: usize,
    /// η_{s,ι} of the registration (its weight times its procs given the instance).
    eta: f64,
    /// η_{s,ι}·R_s(ι, û).
    eta_r: f64,
    /// η_{s,ι}·a·X_base,s (0 for procs without a "+1": an extra hit's).
    eta_ax: f64,
}

/// E-8.11 over every registration of the walk: ticks at `t_e + δ + m` with the state at the landing point (P2: the
/// events before u; the ELE/GAS tick 0 in P4c of its own event, which sees the event), the two-time conditional of
/// each seed group (E-8.9 step 4b), the survival under the cap with the later procs of the event and of the later
/// events before u, and the ELE/GAS "+1" once per tick group: per landing point and processing step (P2, or the P4c
/// of one event), `a·X̄·(1 − Π_e (1 − π_{s,e}·R̄_s(e, u)))·E[F_s(u)]` with X̄ the η-weighted X_base of the group's
/// registrations, credited to their attacks in proportion to η·X.
#[cfg(test)]
fn dot_ticks(w: &Walk, bins: &Bins, t_win_us: i64, out: &mut WindowOut) {
    let mut sink = |x: TickLand| land_tick(out, bins, t_win_us, false, &x);
    dot_ticks_emit(w, None, &mut sink);
}

/// One landed tick, Blast hit or Heat pulse of the walk (the consumers of 08 E-8.11 and E-8.8) before it is credited:
/// the record it belongs to, its landing point, its processing step (0 for P2, e + 1 for the P4c of event e), its
/// attack, source, value and status index.
#[derive(Debug, Clone, Copy)]
struct TickLand {
    e: usize,
    u: i64,
    phase: u32,
    attack: AttackIdx,
    source: SourceKind,
    v: f64,
    status: usize,
}

/// Credits one tick ([`land`]) and records its landing for the expected path of E-8.21 when `rec`.
fn land_tick(out: &mut WindowOut, bins: &Bins, t_win_us: i64, rec: bool, x: &TickLand) {
    land(out, bins, t_win_us, x.u, x.attack, x.source, x.v, x.status);
    if rec && x.u <= t_win_us && x.v != 0.0 {
        let ty = match x.source {
            SourceKind::Heat => wfd_model::DamageType::HEA,
            _ => crate::ev::kernel::tick_type(StatusType::ALL[x.status]),
        };
        let mut types = [0.0; N_DT];
        types[ty.index()] = x.v;
        out.landings.push(Landing {
            t: x.u,
            phase: x.phase,
            dmg: x.v,
            types,
            shot: false,
            cost: 0.0,
            n_mag: 0.0,
            source: Some(x.source),
        });
    }
}

/// The direct damage of every walked event at its time (08 E-8.1a), into `out`'s sums, breakdowns and bins, with its
/// landing when `rec`: the event's own kernel result, or under `WindowFast` the interpolation of the nodes of its piece
/// (`ev::window_fast::Interp`).
#[allow(clippy::too_many_arguments)]
fn account_direct(
    w: &Walk,
    events: &[crate::ev::group::WalkEvent],
    metas: &[EventMeta],
    fast: Option<&crate::ev::window_fast::Interp>,
    bins: &Bins,
    t_win_us: i64,
    rec: bool,
    out: &mut WindowOut,
) {
    let unit = w.unit;
    for (k, (we, m)) in events.iter().zip(metas).enumerate() {
        let ua = &unit.attacks[m.pos];
        let mut parts: SmallVec<[(usize, f64); 3]> = SmallVec::new();
        match fast.and_then(|p| p.interp_of(k)) {
            Some(ip) => parts.extend(ip.iter().copied().filter(|(j, _)| *j < w.recs.len())),
            None => parts.push((k, 1.0)),
        }
        let mut direct = 0.0;
        let mut per_type = [0.0; N_DT];
        let mut per_source: SmallVec<[(SourceKind, f64); 8]> = SmallVec::new();
        let mut child: SmallVec<[f64; 2]> = SmallVec::new();
        let mut child_per_type = [0.0; N_DT];
        for (j, wj) in &parts {
            let ev = &w.recs[*j].ev;
            direct += wj * (ev.direct + ev.extra + ev.duplicate);
            for (a, b) in per_type.iter_mut().zip(ev.per_type) {
                *a += wj * b;
            }
            for (s, v) in &ev.per_source {
                match per_source.iter_mut().find(|(x, _)| x == s) {
                    Some(e) => e.1 += wj * v,
                    None => per_source.push((*s, wj * v)),
                }
            }
            if child.len() < ev.child.len() {
                child.resize(ev.child.len(), 0.0);
            }
            for (a, b) in child.iter_mut().zip(&ev.child) {
                *a += wj * b;
            }
            for (a, b) in child_per_type.iter_mut().zip(ev.child_per_type) {
                *a += wj * b;
            }
        }
        let mut landed = 0.0;
        let mut types = [0.0; N_DT];
        if ua.member {
            let dmg = direct;
            out.direct += dmg;
            for (a, b) in out.per_type.iter_mut().zip(per_type) {
                *a += b;
            }
            if m.link.is_some() {
                // A delayed child's instances are its own attack's (08 §8.2 `child.<slug>`), as a zero-delay
                // child's below.
                out.add_source(ua.attack, SourceKind::Child(ua.attack), dmg);
            } else {
                for (s, v) in &per_source {
                    out.add_source(ua.attack, *s, *v);
                }
            }
            out.add_attack(ua.attack, dmg);
            if let Some(b) = bins.of(we.t) {
                out.bins[b] += dmg;
            }
            landed += dmg;
            // Derived hits and copies in the proportions of the direct types (or of the attack's composition).
            let typed: f64 = per_type.iter().sum();
            if typed > 0.0 {
                for (a, b) in types.iter_mut().zip(per_type) {
                    *a += dmg * b / typed;
                }
            } else {
                for (a, b) in types.iter_mut().zip(ua.ra.ratio_q) {
                    *a += dmg * b;
                }
            }
        }
        if !m.children.is_empty() {
            for (a, b) in out.per_type.iter_mut().zip(child_per_type) {
                *a += b;
            }
        }
        let mut child_typed = 0.0;
        for (c, cp) in m.children.iter().enumerate() {
            let dmg = child.get(c).copied().unwrap_or(0.0);
            let a = unit.attacks[*cp].attack;
            out.direct += dmg;
            out.add_source(a, SourceKind::Child(a), dmg);
            out.add_attack(a, dmg);
            if let Some(b) = bins.of(we.t) {
                out.bins[b] += dmg;
            }
            landed += dmg;
            child_typed += dmg;
        }
        if child_typed > 0.0 {
            let ct: f64 = child_per_type.iter().sum();
            for (a, b) in types.iter_mut().zip(child_per_type) {
                *a += if ct > 0.0 { child_typed * b / ct } else { 0.0 };
            }
        }
        if rec && we.t <= t_win_us {
            let shot = matches!(we.kind, crate::ev::group::EventKind::Shot { .. });
            out.landings.push(Landing {
                t: we.t,
                phase: k as u32 + 1,
                dmg: landed,
                types,
                shot,
                cost: if shot { m.cost } else { 0.0 },
                n_mag: m.n_mag,
                source: None,
            });
        }
    }
}

/// `WindowFast` ticks (engine.md §7.2): E-8.11 for the registrations of the plan's nodes only (each as the walk
/// evaluates it, the "+1" groups among the nodes' registrations), then every event takes the ticks of the nodes of its
/// piece by interpolation, tick by tick at the same offset after its own time, landed at its own landing points (the
/// window edge and the pending DoT of 08 §4.6 from its own time).
fn fast_ticks(
    w: &Walk,
    pl: &crate::ev::window_fast::Interp,
    bins: &Bins,
    t_win_us: i64,
    rec: bool,
    out: &mut WindowOut,
) {
    let n = w.recs.len();
    let mut per_node: Vec<Vec<TickLand>> = vec![Vec::new(); n];
    {
        let is_node = |e: usize| pl.is_node(e);
        let mut sink = |x: TickLand| {
            if x.e < n {
                per_node[x.e].push(x);
            }
        };
        dot_ticks_emit(w, Some(&is_node), &mut sink);
    }
    type Key = (i64, bool, AttackIdx, SourceKind, usize);
    let mut acc: Vec<(Key, f64)> = Vec::new();
    for (k, r) in w.recs.iter().enumerate() {
        let own = pl
            .interp_of(k)
            .is_none_or(|ip| ip.len() == 1 && ip[0].0 == k);
        if own {
            for x in &per_node[k] {
                land_tick(out, bins, t_win_us, rec, x);
            }
            continue;
        }
        acc.clear();
        for (j, wj) in pl.interp_of(k).into_iter().flatten() {
            let Some(xs) = per_node.get(*j) else {
                continue;
            };
            let tj = w.recs[*j].t;
            for x in xs {
                let key: Key = (x.u - tj, x.phase != 0, x.attack, x.source, x.status);
                match acc.iter_mut().find(|(kk, _)| *kk == key) {
                    Some(e) => e.1 += wj * x.v,
                    None => acc.push((key, wj * x.v)),
                }
            }
        }
        for ((off, p4c, attack, source, status), v) in &acc {
            land_tick(
                out,
                bins,
                t_win_us,
                rec,
                &TickLand {
                    e: k,
                    u: r.t + off,
                    phase: if *p4c { k as u32 + 1 } else { 0 },
                    attack: *attack,
                    source: *source,
                    v: *v,
                    status: *status,
                },
            );
        }
    }
}

/// [`dot_ticks`] emitting every credited tick to `emit` instead of crediting it, for the records `only` admits (all
/// when `None`; the "+1" groups are formed among the admitted records' registrations).
fn dot_ticks_emit(w: &Walk, only: Option<&dyn Fn(usize) -> bool>, emit: &mut dyn FnMut(TickLand)) {
    let unit = w.unit;
    let view = w.view;
    let en = &unit.cs.enemy;
    let mut groups: Vec<PlusOne> = Vec::new();
    let ctx_of = |_p: usize| StageCtx::new(&unit.engine.bundle().rules, unit.cs.profile);
    for (e, r) in w.recs.iter().enumerate() {
        if only.is_some_and(|f| !f(e)) {
            continue;
        }
        for d in &r.ev.dots {
            let pos = match usize::from(d.owner).checked_sub(1) {
                None => r.pos,
                Some(k) => r.children.get(k).copied().unwrap_or(r.pos),
            };
            let ua = &unit.attacks[pos];
            if !ua.member {
                continue;
            }
            let ctx = ctx_of(pos);
            let s = d.status;
            let si = s.index();
            let ac = &w.consts[pos];
            let side = tick_side(&ctx, en, &ua.ra, s, ac.class, view);
            let need = side.groups();
            let source = if s == StatusType::BLA {
                SourceKind::Blast
            } else {
                SourceKind::Dot(s)
            };
            for m in 0..d.ticks {
                let u = r.t + grid(d.delta + f64::from(m));
                let p4c = u == r.t;
                let n_u = if p4c { e + 1 } else { w.before(u) };
                let es_u = w.state(pos, n_u, u, &need, need.contains(&StatusType::HEA));
                let arm = ArmModel::of(&ctx, &ua.ra, en, w.s_flat(pos, n_u, u));
                let f = side.factor_with(Some(&arm), &es_u);
                let cond = |g: StatusType| -> f64 {
                    let mut es_c = es_u;
                    let gi = g.index();
                    let sib = d
                        .sib
                        .iter()
                        .find(|(x, _)| *x == g)
                        .map_or(ProcCount::ZERO, |(_, c)| *c);
                    if g == StatusType::HEA && ac.n_ext[gi] > 0 {
                        // External Heat: present whatever the own procs (08 E-8.8, T-43).
                        es_c.heat = EXTERNAL_HEAT;
                    } else if g == StatusType::HEA {
                        // W_HEA(t_e): the events in (t_e − D, t_e) and those at t_e before e; e's own π without its
                        // earlier instances.
                        let lo = w.heat.first_after(r.t - w.heat.duration(), e);
                        let own = if sib.z > 0.0 {
                            Some((e, (1.0 - (1.0 - r.pi[gi]) / sib.z).clamp(0.0, 1.0)))
                        } else {
                            None
                        };
                        es_c.heat = w.heat.strip_without(n_u, u, lo, e, own);
                    } else {
                        let c = live(
                            &w.recs,
                            e,
                            n_u,
                            gi,
                            u,
                            w.dmax[gi],
                            ac.n_ext[gi],
                            ac.caps[gi],
                        );
                        es_c.live[gi] = without_siblings(c, sib);
                    }
                    side.factor_with(Some(&arm), &es_c)
                };
                let tick = d.tick(f, &cond);
                let surv = if ac.caps[si] == CAP_UNBOUNDED {
                    1.0
                } else {
                    let mut later = ProcCount::ZERO;
                    for x in &w.recs[(e + 1).min(n_u)..n_u] {
                        if x.eta[si] > 0.0 || x.pi[si] > 0.0 {
                            later = later.plus(ProcCount {
                                certain: x.certain[si],
                                eta: x.eta[si],
                                z: 1.0 - x.pi[si],
                            });
                        }
                    }
                    d.survival(later, ac.caps[si])
                };
                let v = tick * surv;
                emit(TickLand {
                    e,
                    u,
                    phase: if p4c { e as u32 + 1 } else { 0 },
                    attack: ua.attack,
                    source,
                    v,
                    status: si,
                });
                if matches!(s, StatusType::ELE | StatusType::GAS) {
                    let eta = d.weight * d.own.eta;
                    groups.push(PlusOne {
                        s: si,
                        u,
                        phase: if p4c { e + 1 } else { 0 },
                        e,
                        pos,
                        eta,
                        eta_r: eta * surv,
                        eta_ax: d.own.eta * d.group_plus_one,
                    });
                }
            }
        }
    }
    // ELE, GAS: the "+1" of each tick group (E-8.11; cap ∞ on ordinary targets: R̄ = 1).
    groups.sort_by_key(|g| (g.s, g.u, g.phase, g.e, g.pos));
    let mut k = 0;
    while k < groups.len() {
        let key = (groups[k].s, groups[k].u, groups[k].phase);
        let mut j = k;
        while j < groups.len() && (groups[j].s, groups[j].u, groups[j].phase) == key {
            j += 1;
        }
        let (si, u, _) = key;
        let members = &groups[k..j];
        k = j;
        let eta_ax: f64 = members.iter().map(|g| g.eta_ax).sum();
        if eta_ax <= 0.0 {
            continue;
        }
        let eta_x: f64 = members
            .iter()
            .filter(|g| g.eta_ax > 0.0)
            .map(|g| g.eta)
            .sum();
        let ax_bar = if eta_x > 0.0 { eta_ax / eta_x } else { 0.0 };
        // 1 − Π_e (1 − π_{s,e}·R̄_s(e, u)), R̄ = Σ η·R / Σ η over the event's registrations.
        let mut z = 1.0;
        let mut i = 0;
        while i < members.len() {
            let e = members[i].e;
            let (mut eta, mut eta_r) = (0.0, 0.0);
            while i < members.len() && members[i].e == e {
                eta += members[i].eta;
                eta_r += members[i].eta_r;
                i += 1;
            }
            let r_bar = if eta > 0.0 {
                (eta_r / eta).clamp(0.0, 1.0)
            } else {
                1.0
            };
            z *= 1.0 - (w.recs[e].pi[si] * r_bar).clamp(0.0, 1.0);
        }
        let s = StatusType::ALL[si];
        let value = ax_bar * (1.0 - z);
        for g in members.iter().filter(|g| g.eta_ax > 0.0) {
            let r = &w.recs[g.e];
            let ua = &unit.attacks[g.pos];
            let ctx = ctx_of(g.pos);
            let side = tick_side(&ctx, en, &ua.ra, s, w.consts[g.pos].class, view);
            let need = side.groups();
            let n_u = if g.phase > 0 { g.e + 1 } else { w.before(u) };
            debug_assert!(g.phase == 0 || u == r.t);
            let es_u = w.state(g.pos, n_u, u, &need, need.contains(&StatusType::HEA));
            let arm = ArmModel::of(&ctx, &ua.ra, en, w.s_flat(g.pos, n_u, u));
            let f = side.factor_with(Some(&arm), &es_u);
            let v = value * (g.eta_ax / eta_ax) * f;
            emit(TickLand {
                e: g.e,
                u,
                phase: g.phase as u32,
                attack: ua.attack,
                source: SourceKind::Dot(s),
                v,
                status: si,
            });
        }
    }
}

/// Credits damage `v` landing at û: the window (≤ t̂_win) or the pending sum (08 §4.6).
#[allow(clippy::too_many_arguments)]
fn land(
    out: &mut WindowOut,
    bins: &Bins,
    t_win_us: i64,
    u: i64,
    attack: AttackIdx,
    source: SourceKind,
    v: f64,
    status: usize,
) {
    if v == 0.0 {
        return;
    }
    if u <= t_win_us {
        if source == SourceKind::Heat {
            out.heat += v;
        } else {
            out.dot[status] += v;
        }
        out.add_source(attack, source, v);
        out.add_attack(attack, v);
        if let Some(k) = bins.of(u) {
            out.bins[k] += v;
        }
    } else {
        out.pending += v;
    }
}

/// E-8.8 over the walk's Heat events (external Heat of T-43 instead when the target carries it), every pulse valued
/// with the state at its time (P2) and the conditional Heat law of the ignition; each pulse's landing (P2) recorded for
/// the expected path of E-8.21 when `rec`.
fn heat_pool_rec(w: &Walk, bins: &Bins, t_win_us: i64, rec: bool, out: &mut WindowOut) {
    let h = StatusType::HEA.index();
    if !w.heat_ev.iter().any(|e| e.pi > 0.0) {
        return;
    }
    let unit = w.unit;
    // The Heat pulses are an instance of the attack whose Heat source sets the unit's D (08 §5.4).
    let pos = (0..unit.attacks.len())
        .filter(|p| unit.attacks[*p].member)
        .max_by_key(|p| w.consts[*p].dur[h])
        .unwrap_or(0);
    let ua = &unit.attacks[pos];
    let ctx = StageCtx::new(&unit.engine.bundle().rules, unit.cs.profile);
    let en = &unit.cs.enemy;
    let side = tick_side(
        &ctx,
        en,
        &ua.ra,
        StatusType::HEA,
        w.consts[pos].class,
        w.view,
    );
    let need = side.groups();
    let cap = w.consts[pos].caps[h];
    let p = HeatParams {
        d: w.heat.duration(),
        h_up: grid(heat_up_interval(sd_eff(
            ua.ra.status.sd,
            ua.ra.status.sd_type[h],
        ))),
        h_dn: grid(heat_down_interval(sd_eff(
            ua.ra.status.sd,
            ua.ra.status.sd_type[h],
        ))),
        a: crate::status::dot::dot_acc(&ctx),
        cap: (cap != CAP_UNBOUNDED).then_some(cap),
    };
    let horizon = grid(unit.cs.horizon.max(w.unit.cs.window));
    let mut cache: Vec<(i64, EvState, f64)> = Vec::new();
    let mut factor = |g: i64, cond: &HeatDist| -> f64 {
        let (es, s_flat) = match cache.iter().find(|c| c.0 == g) {
            Some(c) => (c.1, c.2),
            None => {
                let n = w.before(g);
                let es = w.state(pos, n, g, &need, false);
                let s_flat = w.s_flat(pos, n, g);
                if cache.len() > 256 {
                    cache.clear();
                }
                cache.push((g, es, s_flat));
                (es, s_flat)
            }
        };
        let mut es = es;
        es.heat = *cond;
        let arm = ArmModel::of(&ctx, &ua.ra, en, s_flat);
        side.factor_with(Some(&arm), &es)
    };
    let pulses = if ua.ra.status.n_ext[h] > 0 {
        external_pulses(&w.heat_ev, &p, horizon, &mut factor)
    } else {
        pool_pulses(&w.heat_ev, &p, horizon, &mut factor)
    };
    for (g, v) in pulses {
        land_tick(
            out,
            bins,
            t_win_us,
            rec,
            &TickLand {
                e: 0,
                u: g,
                phase: 0,
                attack: ua.attack,
                source: SourceKind::Heat,
                v,
                status: h,
            },
        );
    }
}

/// 08 §8.3 EV window curves: per active status the bin averages of P(n_s ≥ 1) and E[n_s] (Heat: P(live)), piecewise
/// constant between the event times and the expiries t_e + D_s.
fn uptime_curves(w: &Walk, bins: &Bins, t_win_us: i64) -> Vec<(StatusType, Vec<f64>, Vec<f64>)> {
    let mut out = Vec::new();
    let pos = (0..w.unit.attacks.len())
        .find(|p| w.unit.attacks[*p].member)
        .unwrap_or(0);
    let ac = &w.consts[pos];
    for s in StatusType::ALL {
        let si = s.index();
        if !w.active[si] && ac.n_ext[si] == 0 {
            continue;
        }
        let mut cuts: Vec<i64> = vec![0, t_win_us];
        for r in &w.recs {
            if r.pi[si] > 0.0 || r.eta[si] > 0.0 {
                cuts.push(r.t);
                if r.dur[si] != i64::MAX {
                    cuts.push(r.t.saturating_add(r.dur[si]));
                }
            }
        }
        cuts.retain(|t| *t >= 0 && *t <= t_win_us);
        cuts.sort_unstable();
        cuts.dedup();
        let mut up = vec![0.0; bins.n];
        let mut mean = vec![0.0; bins.n];
        for pair in cuts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let n = w.recs.partition_point(|r| r.t <= a);
            let (p_any, e_n) = if *s == StatusType::HEA && ac.n_ext[si] == 0 {
                let lc = live(&w.recs, 0, n, si, a, w.dmax[si], ac.n_ext[si], ac.caps[si]);
                (w.heat.presence(n, a), lc.mean())
            } else {
                let lc = live(&w.recs, 0, n, si, a, w.dmax[si], ac.n_ext[si], ac.caps[si]);
                (lc.presence(), lc.mean())
            };
            bins.add_piece(&mut up, a, b, p_any);
            bins.add_piece(&mut mean, a, b, e_n);
        }
        out.push((*s, bins.averages(&up), bins.averages(&mean)));
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Heat window means of the steady metrics (E-8.14) and the Heat credit of hit_fresh (08 §10)

/// E-8.14 `H_burst[v]` (`sustained` false: the uninterrupted schedule, the steady period repeated from t = 0) or
/// `H_sust[v]` (the real schedule of 06 E-6.11): E-8.8 on those shot times in [0, t_win], and on the times of the
/// delayed children's events (each shot's time plus the child's offset after its slot, R-T15a-12 (b)), with the
/// per-slot Heat quantities of the steady view `sv` (its events at the steady state) and every other state at the
/// steady state (the arrival state of the period's first slot), s_flat at its expected value before each pulse
/// (E-8.13); T-43 external Heat by the external form of E-8.8; divided by t_win. `pos` is the unit's firing attack.
pub fn steady_heat(
    p: &UnitPrep,
    pos: usize,
    sv: &crate::ev::steady::SteadyView,
    view: View,
    sustained: bool,
) -> f64 {
    let h = StatusType::HEA.index();
    let t_win = p.cs.window;
    let n_slots = sv.slots.max(1);
    if (sv.events.is_empty() && sv.child_events.is_empty()) || t_win <= 0.0 {
        return 0.0;
    }
    let ua = &p.attacks[pos];
    let cx = p.cx(pos);
    let t_win_us = grid(t_win);
    // The shot times with their slot.
    let mut shot_times: Vec<(i64, usize)> = Vec::new();
    let real = sustained || ua.ra.melee.is_some();
    if real {
        if let Some(fp) = p.firing.iter().find(|f| f.pos == pos) {
            for (k, s) in fp
                .sched
                .shots
                .iter()
                .filter(|s| s.attack == ua.attack)
                .enumerate()
            {
                let g = grid(s.hit);
                if g <= t_win_us {
                    shot_times.push((g, k % n_slots));
                }
            }
        }
    } else {
        let sc = crate::schedule::ranged::steady_cycle(
            &cx.stage,
            ua.ra.attack,
            ua.ra.roles,
            &ua.ra.firing,
        );
        if let Some(per) = crate::ev::steady::Period::of_ranged(&ua.ra, &sc.cycle) {
            let mut k = 0u32;
            'outer: loop {
                let base = f64::from(k) * per.t_per;
                for (j, s) in per.slots.iter().enumerate() {
                    let g = grid(base + s.offset);
                    if g > t_win_us {
                        break 'outer;
                    }
                    shot_times.push((g, j % n_slots));
                }
                k += 1;
                if shot_times.len() > 10_000_000 {
                    break;
                }
            }
        }
    }
    // The events: the shots' own (when they are the unit's) and their delayed children's, in time order.
    let mut evs: Vec<(i64, &EventEv)> = Vec::new();
    for (g, j) in &shot_times {
        if let Some(e) = sv.events.get(*j) {
            evs.push((*g, e));
        }
        for (delay, parent, _, e) in &sv.child_events {
            let gc = g + grid(*delay);
            if parent == j && gc <= t_win_us {
                evs.push((gc, e));
            }
        }
    }
    evs.sort_by_key(|x| x.0);
    let x_ext = external_heat_x(&cx.stage, &ua.ra);
    let events: Vec<HeatEvent> = evs
        .iter()
        .map(|(g, e)| HeatEvent {
            t: *g,
            pi: e.pi[h],
            v_ign: x_ext * e.heat_v,
            v_live: x_ext * e.heat_v,
            eta: e.eta[h],
            x_bar: if e.eta[h] > 0.0 {
                x_ext * e.heat_xeta / e.eta[h]
            } else {
                0.0
            },
        })
        .collect();
    // E-8.13: s_flat at its expected value before each pulse, from the qualifying hits of the events before it.
    let (fph, rate) = flat_terms(p.cs, &ua.ra, view);
    let mut hits_before: Vec<(i64, f64)> = Vec::with_capacity(evs.len());
    let mut acc = 0.0;
    for (g, e) in &evs {
        hits_before.push((*g, acc));
        acc += flat_hits(e);
    }
    let s_flat_at = |g: i64| -> f64 {
        if fph == 0.0 && rate == 0.0 {
            return 0.0;
        }
        // The events strictly before the pulse (P2 at g precedes the shots at g).
        let k = hits_before.partition_point(|(t, _)| *t < g);
        let hits = if k < hits_before.len() {
            hits_before[k].1
        } else {
            acc
        };
        fph * hits + rate * (g as f64 / crate::spec_constants::TIME_GRID_PER_S)
    };
    let en = &p.cs.enemy;
    let caps = if view == View::Overguard {
        ua.ra.status.caps_og
    } else {
        ua.ra.status.caps
    };
    let class = crate::enemy::InstanceClass {
        radial: ua.ra.roles.contains(wfd_model::AttackRoles::RADIAL),
        melee: Some(ua.ra.melee.is_some()),
        tick: true,
        ms_att: 1.0,
    };
    let side = tick_side(&cx.stage, en, &ua.ra, StatusType::HEA, class, view);
    let sd = sd_eff(ua.ra.status.sd, ua.ra.status.sd_type[h]);
    let d = durations_us(&cx, &ua.ra)[h];
    let params = HeatParams {
        d,
        h_up: grid(heat_up_interval(sd)),
        h_dn: grid(heat_down_interval(sd)),
        a: crate::status::dot::dot_acc(&cx.stage),
        cap: (caps[h] != CAP_UNBOUNDED).then_some(caps[h]),
    };
    let base = sv
        .arrivals
        .first()
        .or(sv.child_arrivals.first())
        .map_or_else(|| EvState::fresh(&ua.ra, view), |a| a.state);
    let mut factor = |g: i64, cond: &HeatDist| -> f64 {
        let mut es = base;
        es.heat = *cond;
        let arm = ArmModel::of(&cx.stage, &ua.ra, en, s_flat_at(g));
        side.factor_with(Some(&arm), &es)
    };
    // T-43 external Heat: one episode for the whole window (08 E-8.8 external form).
    let pulses = if ua.ra.status.n_ext[h] > 0 {
        external_pulses(&events, &params, t_win_us, &mut factor)
    } else {
        pool_pulses(&events, &params, t_win_us, &mut factor)
    };
    pulses.iter().map(|x| x.1).sum::<f64>() / t_win
}

/// The Heat pulses of the first shot's procs alone on the fresh target (08 §10 `hit_fresh`: the state after that
/// shot's P4b and no later shot): E-8.8 on the one event, every pulse until its episode ends.
pub fn fresh_heat(
    cx: &EvalCtx,
    ua: &crate::ev::group::UnitAttack,
    children: &[ChildUnit],
    shot: &ShotRec,
    view: View,
) -> f64 {
    let fresh = EvState::fresh(&ua.ra, view);
    let ev = event_unit(cx, &ua.mechs, &ua.ra, shot, &fresh, view, children);
    fresh_heat_event(cx, &ua.ra, &ev, view)
}

/// [`fresh_heat`] for a given event at the fresh state of attack `ra` (a child-only unit's first child event).
/// Addition of T15b.
pub fn fresh_heat_event(cx: &EvalCtx, ra: &ResolvedAttack, ev: &EventEv, view: View) -> f64 {
    let h = StatusType::HEA.index();
    let fresh = EvState::fresh(ra, view);
    if ev.pi[h] <= 0.0 {
        return 0.0;
    }
    let en = &cx.cs.enemy;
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
    let side = tick_side(&cx.stage, en, ra, StatusType::HEA, class, view);
    let sd = sd_eff(ra.status.sd, ra.status.sd_type[h]);
    let dur = durations_us(cx, ra);
    let params = HeatParams {
        d: dur[h],
        h_up: grid(heat_up_interval(sd)),
        h_dn: grid(heat_down_interval(sd)),
        a: crate::status::dot::dot_acc(&cx.stage),
        cap: (caps[h] != CAP_UNBOUNDED).then_some(caps[h]),
    };
    let x_ext = external_heat_x(&cx.stage, ra);
    let one = [HeatEvent {
        t: 0,
        pi: ev.pi[h],
        v_ign: x_ext * ev.heat_v,
        v_live: x_ext * ev.heat_v,
        eta: ev.eta[h],
        x_bar: if ev.eta[h] > 0.0 {
            x_ext * ev.heat_xeta / ev.eta[h]
        } else {
            0.0
        },
    }];
    // s_flat after that shot alone (05 E-5.11: its qualifying hits and the rate strip at g; E-8.13).
    let (fph, rate) = flat_terms(cx.cs, ra, view);
    let shot_hits = flat_hits(ev);
    let external = ra.status.n_ext[h] > 0;
    // External Heat keeps the shot's procs in the pool to the end of the evaluation (08 E-8.8, A-14).
    let t_end = if external {
        grid(cx.cs.horizon.max(cx.cs.window))
    } else {
        dur[h].min(i64::MAX / 4) + crate::spec_constants::EV_HEAT_PULSE_STEP_US
    };
    let mut factor = |g: i64, cond: &HeatDist| {
        // The shot's own procs alive at g (no later shot).
        let mut es = fresh;
        for s in 0..N_ST {
            if dur[s] == i64::MAX || g < dur[s] {
                es.live[s] = LiveCount {
                    certain: ev.certain[s].round() as u32,
                    mu: (ev.eta[s] - ev.certain[s]).max(0.0),
                    z: 1.0 - ev.pi[s],
                    n_ext: ra.status.n_ext[s],
                    cap: caps[s],
                };
            }
        }
        es.heat = *cond;
        let s_flat = fph * shot_hits + rate * (g as f64 / crate::spec_constants::TIME_GRID_PER_S);
        let arm = ArmModel::of(&cx.stage, ra, en, s_flat);
        side.factor_with(Some(&arm), &es)
    };
    let pulses = if external {
        external_pulses(&one, &params, t_end, &mut factor)
    } else {
        pool_pulses(&one, &params, t_end, &mut factor)
    };
    pulses.iter().map(|x| x.1).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engine;
    use crate::compile::CompiledScenario;
    use crate::ev::dot::DotTerm;
    use crate::ev::group::UnitAttack;
    use crate::ev::kernel::tests::{Fixture, close, plain_attack, shot_at};
    use crate::schedule::Schedule;
    use crate::stats::StatVec;

    /// A one-attack unit over a hand-made schedule of shots at `times`.
    fn unit_of<'a>(
        f: &'a Fixture,
        cs: &'a CompiledScenario,
        ra: ResolvedAttack,
        times: &[f64],
    ) -> UnitPrep<'a> {
        let engine = Engine::new(f.gd.bundle());
        let shots = times
            .iter()
            .enumerate()
            .map(|(i, t)| shot_at(ra.attack, i as u32, *t))
            .collect();
        let sched = Schedule {
            shots,
            ..Schedule::default()
        };
        let ua = UnitAttack {
            attack: ra.attack,
            sv: StatVec::ZERO,
            el: Default::default(),
            coeffs: SmallVec::new(),
            mech: Default::default(),
            ra,
            mechs: SmallVec::new(),
            member: true,
        };
        UnitPrep::assemble(engine, cs, &[], vec![ua], vec![(0, sched)])
    }

    fn walk(u: &UnitPrep, view: View, t_win: f64) -> WindowOut {
        let mut ws = Workspace::new();
        window_exact(
            u,
            &WindowReq {
                view,
                t_win,
                bin_s: 1.0,
                keep: true,
            },
            &mut ws,
        )
    }

    fn window_cs(f: &Fixture, t_win: f64) -> CompiledScenario {
        let mut cs = f.cs.clone();
        cs.window = t_win;
        cs.horizon = cs.horizon.max(t_win + 30.0);
        cs
    }

    #[test]
    fn tv_08_03_crit_only_window() {
        // SEMI 2 shots/s at 0, 0.5, …, 10 (21 shots), MS 1.9, 100 per pellet, CC 1.3, CDM 2.5, SC 0, health view:
        // E[c] = 2.95, dps_window = 21 × 1.9 × 295 / 10 = 1177.05.
        let f = Fixture::braton();
        let cs = window_cs(&f, 10.0);
        let mut ra = plain_attack(&f);
        ra.ms = 1.9;
        ra.crit.cc0 = 1.3;
        ra.crit.cc = 1.3;
        ra.crit.q.q = 2.5;
        ra.crit.q_cond.q = 2.5;
        ra.crit.cd_rel = 0.0;
        ra.crit.cd_abs = 0.0;
        ra.crit.m_cdf = 1.0;
        ra.crit.theta_p = None;
        let times: Vec<f64> = (0..21).map(|i| 0.5 * f64::from(i)).collect();
        let u = unit_of(&f, &cs, ra, &times);
        let w = walk(&u, View::Health, 10.0);
        let e_c = w.events[0].ev.instances[0].e_c;
        assert!(close(e_c, 2.95, 1e-12), "{e_c}");
        assert!(close(w.dps_window, 1177.05, 1e-12), "{}", w.dps_window);
        assert!(close(w.pending, 0.0, 1e-12));
        // 08 §8.4: tiers 1 and 2 with P = 0.7 and 0.3 on every pellet.
        assert!(close(w.crit_tiers[1], 0.7, 1e-12) && close(w.crit_tiers[2], 0.3, 1e-12));
    }

    /// A one-pellet attack whose rolled procs are of one status `s` with chance `sc`, SD 0, no crit, health view.
    fn proc_attack(f: &Fixture, s: StatusType, sc: f64) -> ResolvedAttack {
        let mut ra = plain_attack(f);
        ra.status.sc = sc;
        ra.status.w = [0.0; N_ST];
        ra.status.w[s.index()] = 1.0;
        ra.status.sd = 0.0;
        ra.status.sd_type = [0.0; N_ST];
        ra
    }

    #[test]
    fn tv_08_05_viral_window_walk() {
        // SEMI 1 shot/s at 0 … 10, P(Viral proc) 0.5 per shot (η = π = 0.5), D_VIR 6, cap 10, weapon damage 100, CC 0,
        // health view: E[Vir] per shot 1, 1.5, 1.8124999999748, 2.0312499791073, 2.2031241199431, 2.3515515928594
        // (× 6); landed 2265.6183656182, dps_window 226.56183656.
        let f = Fixture::braton();
        let cs = window_cs(&f, 10.0);
        let ra = proc_attack(&f, StatusType::VIR, 0.5);
        let times: Vec<f64> = (0..11).map(f64::from).collect();
        let u = unit_of(&f, &cs, ra, &times);
        let w = walk(&u, View::Health, 10.0);
        let want = [
            1.0,
            1.5,
            1.8124999999748,
            2.0312499791073,
            2.2031241199431,
            2.3515515928594,
        ];
        for (k, e) in w.events.iter().enumerate() {
            let vir = e.ev.direct / 100.0;
            let x = want[k.min(5)];
            assert!(close(vir, x, 1e-9), "shot {k}: {vir} {x}");
        }
        assert!(close(w.landed, 2265.6183656182, 1e-9), "{}", w.landed);
        assert!(close(w.dps_window, 226.56183656, 1e-9), "{}", w.dps_window);
        // 08 §8.3: the Viral uptime of bin 0 ([0, 1)): one event at 0 with π 0.5 → 0.5; the mean stacks 0.5.
        let vir = w
            .uptime
            .iter()
            .find(|(s, _, _)| *s == StatusType::VIR)
            .expect("viral curve");
        assert!(close(vir.1[0], 0.5, 1e-12) && close(vir.2[0], 0.5, 1e-12));
    }

    #[test]
    fn tv_08_06_heat_pool_through_the_walk() {
        // TV-08-06 (a) through the walk: 21 shots at 0, 0.5, …, 10, one Heat proc with probability 0.3 per shot, seed
        // 100, X = 0.5: v = 15 per event, X̄ 0.5, a = 1, D = 6: the walk's Heat equals E-8.8 on its events (1574.19068297
        // with S·X = 50 per proc, `ev::heat::tests::tv_08_06_heat_pool`), scaled by the kernel's S·X.
        let f = Fixture::braton();
        let cs = window_cs(&f, 10.0);
        let ra = proc_attack(&f, StatusType::HEA, 0.3);
        let times: Vec<f64> = (0..21).map(|i| 0.5 * f64::from(i)).collect();
        let u = unit_of(&f, &cs, ra, &times);
        let w = walk(&u, View::Health, 10.0);
        let e0 = &w.events[0].ev;
        let h = StatusType::HEA.index();
        assert!(close(e0.pi[h], 0.3, 1e-12));
        let sx = e0.heat_v / 0.3;
        let x_bar = e0.heat_xeta / e0.eta[h];
        let ev: Vec<HeatEvent> = times
            .iter()
            .map(|t| HeatEvent {
                t: grid(*t),
                pi: 0.3,
                v_ign: 0.3 * sx,
                v_live: 0.3 * sx,
                eta: 0.3,
                x_bar,
            })
            .collect();
        let ctx = StageCtx::new(&f.gd.bundle().rules, cs.profile);
        let p = HeatParams {
            d: grid(6.0),
            h_up: grid(0.5),
            h_dn: grid(1.5),
            a: crate::status::dot::dot_acc(&ctx),
            cap: None,
        };
        let want: f64 = pool_pulses(&ev, &p, grid(10.0), &mut |_, _| 1.0)
            .iter()
            .map(|x| x.1)
            .sum();
        assert!(close(w.heat, want, 1e-12), "{} {want}", w.heat);
        // With S·X = 50 and X̄ = 0.5 (a = 1) the same pool gives the vector's 1574.190682970.
        let ev50: Vec<HeatEvent> = ev
            .iter()
            .map(|e| HeatEvent {
                v_ign: 15.0,
                v_live: 15.0,
                x_bar: 0.5,
                ..*e
            })
            .collect();
        let p1 = HeatParams { a: 1.0, ..p };
        let v50: f64 = pool_pulses(&ev50, &p1, grid(10.0), &mut |_, _| 1.0)
            .iter()
            .map(|x| x.1)
            .sum();
        assert!(close(v50, 1574.190682970, 1e-11));
    }

    /// A walk holding one recorded event at `t` with one DoT registration, for the accounting vectors.
    fn one_dot_walk<'u, 'a>(u: &'u UnitPrep<'a>, d: DotTerm, t: f64, view: View) -> Walk<'u, 'a> {
        let pos = 0;
        let ac = AttackConst {
            dur: durations_us(&u.cx(pos), &u.attacks[pos].ra),
            caps: u.attacks[pos].ra.status.caps,
            n_ext: [0; N_ST],
            class: crate::enemy::InstanceClass {
                radial: false,
                melee: Some(false),
                tick: true,
                ms_att: 1.0,
            },
        };
        let mut ev = EventEv::default();
        ev.dots.push(d);
        let mut dmax = [0; N_ST];
        dmax.copy_from_slice(&ac.dur);
        Walk {
            unit: u,
            view,
            consts: vec![ac],
            dmax,
            recs: vec![Rec {
                t: grid(t),
                pos,
                eta: [0.0; N_ST],
                pi: [0.0; N_ST],
                certain: [0.0; N_ST],
                dur: dmax,
                rag_in: 0.0,
                children: SmallVec::new(),
                ev,
            }],
            heat: HeatTrack::new(grid(6.0), grid(0.5), grid(1.5)),
            heat_ev: Vec::new(),
            flat_prefix: vec![0.0, 0.0],
            active: [false; N_ST],
            hp_path: &[],
        }
    }

    fn tick_reg(s: StatusType, delta: f64, base: f64) -> DotTerm {
        DotTerm {
            status: s,
            t: 0.0,
            ticks: 6,
            delta,
            own: ProcCount {
                certain: 1.0,
                eta: 1.0,
                z: 0.0,
            },
            base,
            tt: SmallVec::new(),
            group_plus_one: 0.0,
            later: ProcCount::ZERO,
            weight: 1.0,
            sib: SmallVec::new(),
            owner: 0,
        }
    }

    #[test]
    fn tv_08_12_dot_accounting_at_the_window_edge() {
        // t_win = 20, health view, neutral, SD 0. (a) One Slash proc at t = 17, tick 100: ticks at 18 … 23, landed 300,
        // pending 300 (credited 600). (b) One Electricity proc at 17, tick 100: ticks at 17 (P4c), 18 … 22, landed 400,
        // pending 200.
        let f = Fixture::braton();
        let cs = window_cs(&f, 20.0);
        let ra = proc_attack(&f, StatusType::SLA, 0.0);
        let u = unit_of(&f, &cs, ra, &[]);
        let bins = Bins::new(20.0, 1.0);
        for (s, delta, landed, pending) in [
            (StatusType::SLA, 1.0, 300.0, 300.0),
            (StatusType::ELE, 0.0, 400.0, 200.0),
        ] {
            let w = one_dot_walk(&u, tick_reg(s, delta, 100.0), 17.0, View::Health);
            let mut out = WindowOut {
                bins: vec![0.0; bins.n],
                ..WindowOut::default()
            };
            dot_ticks(&w, &bins, grid(20.0), &mut out);
            let got = out.dot[s.index()];
            assert!(close(got, landed, 1e-12), "{s:?} landed {got}");
            assert!(
                close(out.pending, pending, 1e-12),
                "{s:?} pending {}",
                out.pending
            );
            assert!(close(got + out.pending, 600.0, 1e-12), "credited");
            // dps_window contribution of (a): 300 / 20 = 15.
            if s == StatusType::SLA {
                assert!(close(got / 20.0, 15.0, 1e-12));
            }
        }
    }

    #[test]
    fn tv_08_18_tick_at_the_expiry_time() {
        // One Slash proc at t = 0, SD 0 (D 6, N 6, δ 1), tick 100, t_win 20: ticks at 1 … 6, the sixth at the expiry time
        // lands: landed 600, pending 0. A shot at t = 6 does not count Slash; one at 5.999999 does.
        let f = Fixture::braton();
        let cs = window_cs(&f, 20.0);
        let ra = proc_attack(&f, StatusType::SLA, 0.0);
        let u = unit_of(&f, &cs, ra, &[]);
        let bins = Bins::new(20.0, 1.0);
        let mut w = one_dot_walk(&u, tick_reg(StatusType::SLA, 1.0, 100.0), 0.0, View::Health);
        let mut out = WindowOut {
            bins: vec![0.0; bins.n],
            ..WindowOut::default()
        };
        dot_ticks(&w, &bins, grid(20.0), &mut out);
        assert!(close(out.dot[StatusType::SLA.index()], 600.0, 1e-12));
        assert!(close(out.pending, 0.0, 1e-12));
        let i = StatusType::SLA.index();
        w.recs[0].pi[i] = 1.0;
        w.recs[0].eta[i] = 1.0;
        w.recs[0].certain[i] = 1.0;
        w.active[i] = true;
        let at6 = w.state(0, 1, grid(6.0), &[StatusType::SLA], false);
        assert!(close(at6.presence(StatusType::SLA), 0.0, 0.0));
        let at_before = w.state(0, 1, 5_999_999, &[StatusType::SLA], false);
        assert!(close(at_before.presence(StatusType::SLA), 1.0, 0.0));
    }

    #[test]
    fn tv_04_52_hits_within_on_a_burst() {
        // Final Tap-type hits_within(4, 0.05), pellet units, T_per 0.5 s with one burst of 5 single-pellet shots at 0,
        // 0.0125, 0.025, 0.0375, 0.05: f_a = 1: units 4 and 5 fire (unit 5 counts unit 1 at exactly Δt = 0.05), λ =
        // 4.0 /s; f_a = 0.8: 0.4096 + 0.65536 = 1.06496 per period, λ = 2.12992 /s. Rejected: the Poisson form at the
        // mean rate (0.143877 /s, 0.063411 /s); a firing that consumes its hits (2.0 /s, 1.47456 /s).
        let t_per = grid(0.5);
        let offs = [0.0, 0.0125, 0.025, 0.0375, 0.05];
        for (fa, per, lambda) in [(1.0, 2.0, 4.0), (0.8, 1.06496, 2.12992)] {
            let units: Vec<(i64, f64)> = offs.iter().map(|o| (grid(*o), fa)).collect();
            let got = count_within_period(&units, t_per, 4, grid(0.05));
            assert!(close(got, per, 1e-12), "{fa}: {got}");
            assert!(close(got / 0.5, lambda, 1e-12));
        }
        let poisson = |rate: f64| -> f64 {
            let lam = rate * 0.05;
            let cdf: f64 = (0..3)
                .map(|k| {
                    libm::exp(-lam) * libm::pow(lam, f64::from(k)) / [1.0, 1.0, 2.0][k as usize]
                })
                .sum();
            rate * (1.0 - cdf)
        };
        assert!((poisson(10.0) - 0.143877).abs() < 5e-7);
        assert!((poisson(8.0) - 0.063411).abs() < 5e-7);
        // A consuming firing (rejected, OQ-443): at most one per burst, at its 4th hit: 2.0 /s at f_a = 1; at 0.8,
        // P(≥ 4 of 5 hits) = 0.73728 per period, 1.47456 /s (enumerated over the 32 hit patterns).
        let mut p4 = 0.0;
        for mask in 0u32..32 {
            let hits = mask.count_ones();
            let p = libm::pow(0.8, f64::from(hits)) * libm::pow(0.2, f64::from(5 - hits));
            if hits >= 4 {
                p4 += p;
            }
        }
        assert!(close(p4, 0.73728, 1e-12) && close(p4 / 0.5, 1.47456, 1e-12));
        assert!(close(1.0 / 0.5, 2.0, 0.0));
        // The units 4 and 5 of f_a = 0.8.
        let units: Vec<(i64, f64)> = offs.iter().map(|o| (grid(*o), 0.8)).collect();
        assert!(close(
            count_within_p(0.8, units[3].0, &units[..3], 4, grid(0.05)),
            0.4096,
            1e-12
        ));
        assert!(close(
            count_within_p(0.8, units[4].0, &units[..4], 4, grid(0.05)),
            0.65536,
            1e-12
        ));
    }

    #[test]
    fn tv_04_53_on_miss_rate() {
        // Double Tap reset: 4 shots/s, MS 2.4 (2 pellets w.p. 0.6, 3 w.p. 0.4), T-41 f_a 0.5: P(miss) = 0.6·0.5² +
        // 0.4·0.5³ = 0.2, rate 0.8 /s; at f_a = 1 the rate is 0. Rejected per-pellet reading: pellets/s·(1 − f_a) = 4.8.
        let p = p_miss(2.4, 0.5);
        assert!(close(p, 0.2, 1e-15) && close(4.0 * p, 0.8, 1e-15));
        assert!(close(p_miss(2.4, 1.0), 0.0, 0.0));
        assert!(close(4.0 * 2.4 * (1.0 - 0.5), 4.8, 1e-15));
    }

    /// A summary of one instance with weight w (no extra hit), crit P(k ≥ 1) `crit` and A_s of `s` `a`.
    fn inst(w: f64, crit: f64, s: Option<(StatusType, f64)>) -> InstanceSummary {
        let mut unit = crate::ev::kernel::UnitTrig::default();
        if let Some((st, a)) = s {
            unit.a[st.index()] = a;
        }
        InstanceSummary {
            kind: InstanceKind::Direct,
            w,
            direct: 0.0,
            extra: 0.0,
            e_n: 0.0,
            e_n_col: 0.0,
            e_c: 1.0,
            e_y: 0.0,
            p_crit: crit,
            p_big: 0.0,
            p_tier1: crit,
            p_plain: 1.0 - crit,
            p_none: 1.0,
            unit,
        }
    }

    fn with_lash(mut i: InstanceSummary) -> InstanceSummary {
        i.unit.xh[0] = XhUnit {
            crit: true,
            status: Some(StatusType::TOX),
            p_proc: 1.0,
        };
        i.unit.xh_n = 1;
        i
    }

    fn units_of(
        trig: &TriggerId,
        unit: HitUnit,
        ev: &EventEv,
        shot: &ShotRec,
        ra: &ResolvedAttack,
    ) -> f64 {
        let mut v: SmallVec<[f64; 8]> = SmallVec::new();
        event_units(trig, unit, ev, shot, true, ra, &mut v);
        v.iter().sum()
    }

    /// A hand-built event with its trigger-unit products formed as the kernel forms them in one branch.
    fn with_units(mut ev: EventEv) -> EventEv {
        ev.units = crate::ev::kernel::branch_units(&ev);
        ev
    }

    #[test]
    fn tv_04_55_on_status_per_hit_unit() {
        // 0.25 shots/s, 2 pellets of SC 1.5 (N = 1 or 2) with Cold weight 0.5, f_a 1, chance 1: per pellet A_COL =
        // 1 − Γ(0.5) = 0.625, per shot 1 − 0.375² = 0.859375. (a) pellet units: 1.25 per shot, λ 0.3125 /s, D 12,
        // shared_lose_all m 40: p = 1 − e^{−3.75} = 0.976482, E[stacks] 25.494428. (b) shot units: 0.859375 per shot,
        // λ 0.21484375 /s, D 10: p 0.883334, E[stacks] 7.518468 (per pellet instead 18.153125). Rejected proc rate
        // 0.375 /s: 32.078027 at D 12, 25.494428 at D 10.
        let f = Fixture::braton();
        let cx = f.cx();
        let mut ra = plain_attack(&f);
        ra.ms = 2.0;
        ra.status.sc = 1.5;
        ra.status.w = [0.0; N_ST];
        ra.status.w[StatusType::COL.index()] = 0.5;
        ra.status.w[StatusType::SLA.index()] = 0.5;
        let shot = shot_at(ra.attack, 0, 0.0);
        let es = EvState::fresh(&ra, View::Health);
        let ev = event_unit(&cx, &[], &ra, &shot, &es, View::Health, &[]);
        let col = TriggerId::OnStatus(StatusType::COL);
        assert!(close(
            ev.instances[0].unit.a[StatusType::COL.index()],
            0.625,
            1e-15
        ));
        let per_pellet = units_of(&col, HitUnit::Pellet, &ev, &shot, &ra);
        let per_shot = units_of(&col, HitUnit::Shot, &ev, &shot, &ra);
        assert!(close(per_pellet, 1.25, 1e-15) && close(per_shot, 0.859375, 1e-15));
        let (la, lb) = (0.25 * per_pellet, 0.25 * per_shot);
        assert!(close(la, 0.3125, 1e-15) && close(lb, 0.21484375, 1e-15));
        use crate::ev::cond_stacks::shared_lose_all;
        assert!((shared_lose_all(la, 12.0, 40, 1) - 25.494428).abs() < 5e-7);
        assert!((shared_lose_all(lb, 10.0, 40, 1) - 7.518468).abs() < 5e-7);
        assert!((shared_lose_all(la, 10.0, 40, 1) - 18.153125).abs() < 5e-7);
        assert!((shared_lose_all(0.375, 12.0, 40, 1) - 32.078027).abs() < 5e-7);
        assert!((-libm::expm1(-la * 12.0) - 0.976482).abs() < 5e-7);
        assert!((-libm::expm1(-lb * 10.0) - 0.883334).abs() < 5e-7);
    }

    #[test]
    fn tv_04_56_hit_units_of_extra_hits_and_children() {
        let f = Fixture::braton();
        let ra = plain_attack(&f);
        let shot = shot_at(ra.attack, 0, 0.0);
        let hit = TriggerId::OnHit;
        // (a) 2 projectiles, each with a zero-delay explosion, Toxic Lash on direct and radial instances (4 extra hits):
        // pellet 8, shot 7, instance 8 units per shot.
        let mut ev = EventEv::default();
        ev.instances.push(with_lash(inst(1.0, 0.0, None)));
        ev.instances.push(with_lash(inst(1.0, 0.0, None)));
        ev.child_units.push(with_lash(inst(1.0, 0.0, None)));
        ev.child_units.push(with_lash(inst(1.0, 0.0, None)));
        let ev = with_units(ev);
        assert!(close(
            units_of(&hit, HitUnit::Pellet, &ev, &shot, &ra),
            8.0,
            0.0
        ));
        assert!(close(
            units_of(&hit, HitUnit::Shot, &ev, &shot, &ra),
            7.0,
            0.0
        ));
        assert!(close(
            units_of(&hit, HitUnit::Instance, &ev, &shot, &ra),
            8.0,
            0.0
        ));
        // (b) one light input of 2 strikes with Toxic Lash: instance 4 units, input 1 (the first strike starts it).
        let mut strike = EventEv::default();
        strike.instances.push(with_lash(inst(1.0, 0.0, None)));
        let strike = with_units(strike);
        let mut m = shot;
        m.melee = Some(crate::schedule::MeleeHit {
            kind: crate::schedule::MeleeKind::Light,
            input: 0,
            strike: 0,
            s_phys: [0.0; 3],
            forced: [0.0; N_ST],
            r_in: 1.0,
            heavy: 0,
            m: 1.0,
            m_dmg: 1.0,
            m_b: 1.0,
            gain: 0.0,
            gain_extra: 0.0,
            n_anim: 0,
            n_thr: 0,
            gunblade_pellets: false,
            cc: crate::schedule::CcMask::NONE,
        });
        let mut first = m;
        first.flags = ShotFlags::INPUT_START;
        let inst_units = units_of(&hit, HitUnit::Instance, &strike, &first, &ra)
            + units_of(&hit, HitUnit::Instance, &strike, &m, &ra);
        // The input unit spans both strikes (InputAcc): one unit, finished at the next input or the end.
        let mut acc = InputAcc::default();
        let mut inputs: Vec<(i64, UnitZ)> = acc.feed(0, &strike, &first, true).into_vec();
        inputs.extend(acc.feed(grid(0.3), &strike, &m, true));
        inputs.extend(acc.flush());
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].0, grid(0.3));
        let input_units: f64 = inputs.iter().map(|(_, z)| z.success(&hit)).sum();
        assert!(close(inst_units, 4.0, 0.0) && close(input_units, 1.0, 0.0));
        // Issue of the input unit's later strikes: on_crit at CC 0.3 per strike, two strikes: 1 − 0.7² = 0.51 per
        // input (the first strike alone would give 0.3); the Toxic Lash extra hits add nothing to on_crit (their k is
        // their parent's) and make the input never plain.
        let mut s3 = EventEv::default();
        s3.instances.push(with_lash(inst(1.0, 0.3, None)));
        let s3 = with_units(s3);
        let mut acc = InputAcc::default();
        assert!(acc.feed(0, &s3, &first, true).is_empty());
        assert!(acc.feed(grid(0.3), &s3, &m, true).is_empty());
        let (_, z) = acc.flush().expect("input");
        assert!(close(z.success(&TriggerId::OnCrit), 0.51, 1e-15));
        assert!(close(z.success(&TriggerId::OnPlainHit), 0.0, 1e-15));
        // (c) on_crit, hit_unit shot, CC 0.30 on each projectile and explosion, no extra hits, 0.5 shots/s: 1 − 0.7² +
        // 2 × 0.30 = 1.11 per shot, λ 0.555 /s; inside the shot unit 1 − 0.7⁴ = 0.7599 (rejected).
        let mut c = EventEv::default();
        c.instances.push(inst(1.0, 0.3, None));
        c.instances.push(inst(1.0, 0.3, None));
        c.child_units.push(inst(1.0, 0.3, None));
        c.child_units.push(inst(1.0, 0.3, None));
        let c = with_units(c);
        let per = units_of(&TriggerId::OnCrit, HitUnit::Shot, &c, &shot, &ra);
        assert!(close(per, 1.11, 1e-15) && close(0.5 * per, 0.555, 1e-15));
        assert!(close(1.0 - 0.7f64.powi(4), 0.7599, 1e-12));
        // (d) Secondary Enervate rank 0, CC_E-5 1.00, one hitscan pellet per shot, Toxic Lash: units shot, extra hit,
        // shot, extra hit: before shot 3 P(h = 1) 0.2, P(h = 4) 0.8, E[h] 3.4, E[CC] 1.34 (an extra-hit unit that raised
        // b would give 3.2 and 1.32).
        let big = |cc: f64| (cc - 1.0).clamp(0.0, 1.0);
        let units = [
            EnervateUnit::Rolls(&big),
            EnervateUnit::ExtraHit,
            EnervateUnit::Rolls(&big),
            EnervateUnit::ExtraHit,
        ];
        let h = enervate_forward(&units, 1.0, 0);
        assert!(close(h[4], 3.4, 1e-12), "{h:?}");
        assert!(close(1.0 + 0.1 * h[4], 1.34, 1e-12));
    }

    #[test]
    fn tv_08_34_per_shot_miss_step_window() {
        // Double Tap-type counter: on_hit per pellet, chance 1, g 1, no cap, reset (on_miss, 1); MS 2, f_a 0.5, 4 shots
        // per second, D 2. Before shot 2: P(k = 0, 1, 2) 0.25, 0.5, 0.25 (E[k] 1); before shot 3: 0.25, 0.125, 0.3125,
        // 0.25, 0.0625, E[k] 1.75 (E[k_{n+1}] = 0.75·E[k_n] + 1).
        let f = Fixture::braton();
        let mut ra = plain_attack(&f);
        ra.ms = 2.0;
        ra.hit_fraction = 0.5;
        let mut walk = CondWalk {
            pos: 0,
            trig: TriggerId::OnHit,
            chance: 1.0,
            hit_unit: HitUnit::Pellet,
            m: u32::MAX,
            g: 1,
            d: grid(2.0),
            shared_lose_one: false,
            no_refresh: false,
            consume: ConsumeOn::None,
            reset: Some((TriggerId::OnMiss, 1)),
            form: Form::Chain,
            units: Vec::new(),
            states: vec![ChainState {
                k: 0,
                tl: i64::MIN,
                c: 0,
                r: 0,
                p: 1.0,
            }],
            of_units: Vec::new(),
            input: InputAcc::default(),
        };
        let mut ev = EventEv::default();
        ev.instances.push(inst(0.5, 0.0, None));
        ev.instances.push(inst(0.5, 0.0, None));
        let law = |w: &CondWalk, t: i64| -> Vec<f64> {
            let mut p = vec![0.0; 6];
            for s in &w.states {
                p[w.k_eff(s, t) as usize] += s.p;
            }
            p
        };
        for k in 0..2 {
            let t = grid(0.25 * f64::from(k));
            let shot = shot_at(ra.attack, k, 0.25 * f64::from(k));
            walk.event(t, &ev, &shot, true, &ra, true);
        }
        let t2 = grid(0.5);
        // After shot 1 only (before shot 2) — rebuild for the first check.
        let mut first = CondWalk {
            states: vec![ChainState {
                k: 0,
                tl: i64::MIN,
                c: 0,
                r: 0,
                p: 1.0,
            }],
            ..walk.clone()
        };
        first.event(0, &ev, &shot_at(ra.attack, 0, 0.0), true, &ra, true);
        let p1 = law(&first, grid(0.25));
        for (x, w) in p1.iter().zip([0.25, 0.5, 0.25]) {
            assert!(close(*x, w, 1e-15), "{p1:?}");
        }
        assert!(close(first.value(grid(0.25)), 1.0, 1e-15));
        let p2 = law(&walk, t2);
        for (x, w) in p2.iter().zip([0.25, 0.125, 0.3125, 0.25, 0.0625]) {
            assert!(close(*x, w, 1e-15), "{p2:?}");
        }
        assert!(close(walk.value(t2), 1.75, 1e-15));
    }

    /// A walk over records `(t, π of s)`, each with one registration `d` of status s.
    fn dot_walk<'u, 'a>(
        u: &'u UnitPrep<'a>,
        regs: &[(f64, f64, DotTerm)],
        view: View,
    ) -> Walk<'u, 'a> {
        let mut w = one_dot_walk(u, regs[0].2.clone(), regs[0].0, view);
        w.recs.clear();
        w.flat_prefix = vec![0.0];
        for (t, pi, d) in regs {
            let si = d.status.index();
            let mut ev = EventEv::default();
            ev.dots.push(d.clone());
            let mut r = Rec {
                t: grid(*t),
                pos: 0,
                eta: [0.0; N_ST],
                pi: [0.0; N_ST],
                certain: [0.0; N_ST],
                dur: w.dmax,
                rag_in: 0.0,
                children: SmallVec::new(),
                ev,
            };
            r.pi[si] = *pi;
            r.eta[si] = *pi;
            w.recs.push(r);
            w.flat_prefix.push(0.0);
            w.active[si] = true;
        }
        w
    }

    #[test]
    fn ele_plus_one_per_processing_step() {
        // 03 E-3.5, 08 E-8.11, EC-08-43: two Electricity events at t = 0 and 1 (π 0.5 each, a·X = 1, no seed), six
        // ticks each from δ = 0: at u = 1 the P2 group of the first event (its tick 1) and the P4c group of the second
        // (its tick 0) are two groups, 0.5 + 0.5; u = 2 … 5 one P2 group, 1 − 0.5² = 0.75 each; u = 0 and u = 6: 0.5.
        // Total 5.0 (4.75 if the two steps at u = 1 shared one "+1").
        let f = Fixture::braton();
        let cs = window_cs(&f, 20.0);
        let ra = proc_attack(&f, StatusType::ELE, 0.0);
        let u = unit_of(&f, &cs, ra, &[]);
        let mut d = tick_reg(StatusType::ELE, 0.0, 0.0);
        d.own = ProcCount {
            certain: 0.0,
            eta: 0.5,
            z: 0.5,
        };
        d.group_plus_one = 1.0;
        let w = dot_walk(
            &u,
            &[(0.0, 0.5, d.clone()), (1.0, 0.5, d.clone())],
            View::Health,
        );
        let bins = Bins::new(20.0, 1.0);
        let mut out = WindowOut {
            bins: vec![0.0; bins.n],
            ..WindowOut::default()
        };
        dot_ticks(&w, &bins, grid(20.0), &mut out);
        let got = out.dot[StatusType::ELE.index()];
        assert!(close(got, 5.0, 1e-12), "{got}");
        // Bin 1 ([1, 2)) holds both groups at u = 1.
        assert!(close(out.bins[1], 1.0, 1e-12), "{}", out.bins[1]);
        // Two shots at the same time, each with its own P4c group: two "+1" at u = 0 (0.5 each), then one P2 group of
        // both per later tick (0.75 × 5): 4.75; one shared group at u = 0 would give 0.75 + 3.75 = 4.5.
        let w2 = dot_walk(&u, &[(0.0, 0.5, d.clone()), (0.0, 0.5, d)], View::Health);
        let mut out2 = WindowOut {
            bins: vec![0.0; bins.n],
            ..WindowOut::default()
        };
        dot_ticks(&w2, &bins, grid(20.0), &mut out2);
        let got2 = out2.dot[StatusType::ELE.index()];
        assert!(close(got2, 4.75, 1e-12), "{got2}");
    }

    #[test]
    fn ele_plus_one_x_bar_is_eta_weighted() {
        // 08 E-8.11: X̄ = Σ η·X / Σ η over the group's registrations. One P2 group at u = 1 of two events with
        // η 0.2 (a·X 3) and 0.6 (a·X 1), π = η: a·X̄ = (0.6 + 0.6)/0.8 = 1.5, presence 1 − 0.8·0.4 = 0.68: 1.02 at u = 1
        // (a π-share would weigh a·X by π: the same here; with η ≠ π it differs: η 0.2 but π 0.1 on the first gives
        // presence 1 − 0.9·0.4 = 0.64 and X̄ still 1.5).
        let f = Fixture::braton();
        let cs = window_cs(&f, 20.0);
        let ra = proc_attack(&f, StatusType::ELE, 0.0);
        let u = unit_of(&f, &cs, ra, &[]);
        let reg = |eta: f64, ax: f64| {
            let mut d = tick_reg(StatusType::ELE, 1.0, 0.0);
            d.ticks = 1;
            d.own = ProcCount {
                certain: 0.0,
                eta,
                z: 1.0 - eta,
            };
            d.group_plus_one = ax;
            d
        };
        let w = dot_walk(
            &u,
            &[(0.0, 0.1, reg(0.2, 3.0)), (0.0, 0.6, reg(0.6, 1.0))],
            View::Health,
        );
        let bins = Bins::new(20.0, 1.0);
        let mut out = WindowOut {
            bins: vec![0.0; bins.n],
            ..WindowOut::default()
        };
        dot_ticks(&w, &bins, grid(20.0), &mut out);
        let got = out.dot[StatusType::ELE.index()];
        assert!(close(got, 1.5 * 0.64, 1e-12), "{got}");
    }

    #[test]
    fn shot_unit_products_inside_each_branch() {
        // 08 E-8.15, EC-08-61: two gate branches of weight 0.5 whose 2 pellets have P(crit) 0.2 and 0.6: the shot
        // unit's on_crit is 0.5·(1 − 0.8²) + 0.5·(1 − 0.4²) = 0.6, not the product of the mixed pellets 1 − 0.6² = 0.64.
        let f = Fixture::braton();
        let ra0 = plain_attack(&f);
        let shot = shot_at(ra0.attack, 0, 0.0);
        let mk = |c: f64| {
            let mut e = EventEv::default();
            e.instances.push(inst(1.0, c, None));
            e.instances.push(inst(1.0, c, None));
            with_units(e)
        };
        let mixed = mix_events(smallvec::smallvec![(0.5, mk(0.2)), (0.5, mk(0.6))]);
        let crit = units_of(&TriggerId::OnCrit, HitUnit::Shot, &mixed, &shot, &ra0);
        assert!(close(crit, 0.6, 1e-15), "{crit}");
        assert!(close(1.0 - 0.6f64 * 0.6, 0.64, 1e-15));
        // ρ_RAG = 0.5 on a 2-pellet shot that procs Impact: RAG = 1 delivers no Impact (02 E-2.13a), so the shot unit's
        // on_status(IMP) is 0.5·(1 − (1 − A0)²) + 0.5·(1 − (1 − A1)²) with A0, A1 the pellet's presence per branch.
        let cx = f.cx();
        let mut ra = proc_attack(&f, StatusType::IMP, 0.6);
        ra.ms = 2.0;
        let fresh = EvState::fresh(&ra, View::Health);
        let at = |rho: f64| {
            let mut es = fresh;
            es.point.rag = rho;
            event_unit(&cx, &[], &ra, &shot, &es, View::Health, &[])
        };
        let a0 = at(0.0).instances[0].unit.a[StatusType::IMP.index()];
        let a1 = at(1.0).instances[0].unit.a[StatusType::IMP.index()];
        assert!(a0 > 0.0 && a1 < a0, "{a0} {a1}");
        let imp = TriggerId::OnStatus(StatusType::IMP);
        let got = units_of(&imp, HitUnit::Shot, &at(0.5), &shot, &ra);
        let want = 0.5 * (1.0 - (1.0 - a0).powi(2)) + 0.5 * (1.0 - (1.0 - a1).powi(2));
        assert!(close(got, want, 1e-12), "{got} {want}");
        let wrong = 1.0 - (1.0 - 0.5 * (a0 + a1)).powi(2);
        assert!((got - wrong).abs() > 1e-3, "{got} {wrong}");
        // on_plain_hit likewise.
        let plain = TriggerId::OnPlainHit;
        let p0 = units_of(&plain, HitUnit::Shot, &at(0.0), &shot, &ra);
        let p1 = units_of(&plain, HitUnit::Shot, &at(1.0), &shot, &ra);
        let pm = units_of(&plain, HitUnit::Shot, &at(0.5), &shot, &ra);
        assert!(close(pm, 0.5 * (p0 + p1), 1e-12), "{pm} {p0} {p1}");
    }

    #[test]
    fn external_heat_is_live_at_full_strip_in_every_state() {
        // 08 E-8.8, §5.3, T-43: external Heat keeps one episode live at k_h = 4 for the whole window, whatever the own
        // procs: every event state of the walk on the armor view has P_H = 1 and P_kh(4) = 1 (before: the dead fresh law
        // k_h = 0 when the unit has no Heat procs of its own), and the first shot's direct damage is the one at the full
        // strip, above the shot without external Heat.
        let f = Fixture::braton();
        let mut cs = window_cs(&f, 3.0);
        cs.external[StatusType::HEA.index()] = 1;
        let e = Engine::new(f.gd.bundle());
        let p = UnitPrep::new(e, &cs, &f.cb, &[f.cb.attacks[0]]).expect("unit");
        assert_eq!(p.attacks[0].ra.status.n_ext[StatusType::HEA.index()], 1);
        let w = walk(&p, View::Armor, 3.0);
        for r in &w.events {
            assert!(close(r.state.heat.live[4], 1.0, 0.0), "{:?}", r.state.heat);
            assert!(close(r.state.presence(StatusType::HEA), 1.0, 0.0));
        }
        let cs0 = window_cs(&f, 3.0);
        let p0 = UnitPrep::new(e, &cs0, &f.cb, &[f.cb.attacks[0]]).expect("unit");
        let w0 = walk(&p0, View::Armor, 3.0);
        assert!(w.events[0].ev.direct > 1.05 * w0.events[0].ev.direct);
        // The X of an own Heat proc under T-43 takes the external source's E^dot = v and F_tick = F_inh (0 unset).
        let ctx = StageCtx::new(&f.gd.bundle().rules, cs.profile);
        let x = external_heat_x(&ctx, &p.attacks[0].ra);
        let ra = &p.attacks[0].ra;
        let k = crate::status::rules::k_dot(&ctx, StatusType::HEA);
        let want = 1.0 / (ra.status.dot_k[StatusType::HEA.index()] / k * (1.0 + ra.faction));
        assert!(close(x, want, 1e-12), "{x} {want}");
        assert!(close(external_heat_x(&ctx, &p0.attacks[0].ra), 1.0, 0.0));
    }

    /// Enervate-type counter parameters (04 §5.4: CC_abs per unit, reset after `resets` big crits, unbounded).
    fn enervate(hit_unit: HitUnit, resets: u16) -> wfd_model::CounterBonusParams {
        wfd_model::CounterBonusParams {
            stat: wfd_model::StatKey::CcAbs,
            per_event: wfd_model::CounterEvent::Hit,
            max: 0,
            unbounded: true,
            reset_on: Some(wfd_model::CounterReset::CritTierAtLeast(2)),
            reset_after: Some(resets),
            applies_to: None,
            hit_unit,
            max_rank: None,
            reset_after_rank: None,
        }
    }

    fn counter_walk(p: wfd_model::CounterBonusParams, step: f64) -> CounterWalk {
        CounterWalk {
            pos: 0,
            slot: 0,
            cap: if p.unbounded {
                f64::INFINITY
            } else {
                f64::from(p.max)
            },
            step,
            tier: match p.reset_on {
                Some(wfd_model::CounterReset::CritTierAtLeast(k)) => Some(k),
                _ => None,
            },
            resets: u32::from(p.reset_after.unwrap_or(1).max(1)),
            p,
            dist: vec![((0, 0), 1.0)],
            last_kind: None,
        }
    }

    #[test]
    fn enervate_counter_along_the_walk() {
        // 04 E-4.21, 08 E-8.15: Secondary Enervate rank 0 (reset after 1 big crit), CC_E-5 1.00, one hitscan pellet per
        // shot, step 0.10: before each shot E[h] is that of `enervate_forward` (P(big | h) = 0.10·h, the kernel's
        // P(k ≥ 2) at h̄ shifted linearly, exact in [1, 2]).
        let f = Fixture::braton();
        let ra = plain_attack(&f);
        let mut c = counter_walk(enervate(HitUnit::Shot, 1), 0.10);
        let big = |cc: f64| (cc - 1.0).clamp(0.0, 1.0);
        let units = [EnervateUnit::Rolls(&big); 8];
        let want = enervate_forward(&units, 1.0, 0);
        for (k, w) in want.iter().take(8).enumerate() {
            let shot = shot_at(ra.attack, k as u32, 0.5 * k as f64);
            let h_bar = c.before(&shot, true);
            assert!(close(h_bar, *w, 1e-12), "shot {k}: {h_bar} {w}");
            // The kernel's pellet at the counter: CC 1 + 0.1·h̄, P(k ≥ 2) = 0.1·h̄.
            let mut i = inst(1.0, 1.0, None);
            i.p_big = 0.1 * h_bar;
            let mut ev = EventEv::default();
            ev.instances.push(i);
            let ev = with_units(ev);
            c.after(&ev, &shot, true, h_bar);
        }
        assert!(want[3] > 0.0 && want[7] > want[1]);
        // A Toxic Lash extra hit is a unit of its own that raises h, never b (EC-04-45, 04 E-4.21): the units shot,
        // extra hit, shot, extra hit of TV-04-56 (d) give E[h] 3.4 before shot 3.
        let mut c = counter_walk(enervate(HitUnit::Shot, 1), 0.10);
        for k in 0..2u32 {
            let shot = shot_at(ra.attack, k, 0.5 * f64::from(k));
            let h_bar = c.before(&shot, true);
            let mut i = with_lash(inst(1.0, 1.0, None));
            i.p_big = 0.1 * h_bar;
            let mut ev = EventEv::default();
            ev.instances.push(i);
            let ev = with_units(ev);
            c.after(&ev, &shot, true, h_bar);
        }
        let h = c.before(&shot_at(ra.attack, 2, 1.0), true);
        assert!(close(h, 3.4, 1e-12), "{h}");
    }

    #[test]
    fn input_and_throw_counters_come_from_the_schedule() {
        // 07 §7.5, 04 §5.4 (Melee Animosity: one count per light input, max 10): the counter of a record is its
        // n_anim, capped; a throw counter its n_thr; a ranged record none.
        let f = Fixture::braton();
        let ra = plain_attack(&f);
        let mut p = enervate(HitUnit::Input, 1);
        p.per_event = wfd_model::CounterEvent::AnyInput;
        p.unbounded = false;
        p.max = 10;
        p.reset_on = Some(wfd_model::CounterReset::Heavy);
        let mut c = counter_walk(p.clone(), 0.0);
        let mut m = shot_at(ra.attack, 0, 0.0);
        m.melee = Some(crate::schedule::MeleeHit {
            kind: crate::schedule::MeleeKind::Heavy,
            input: 0,
            strike: 0,
            s_phys: [0.0; 3],
            forced: [0.0; N_ST],
            r_in: 1.0,
            heavy: 1,
            m: 1.0,
            m_dmg: 1.0,
            m_b: 1.0,
            gain: 0.0,
            gain_extra: 0.0,
            n_anim: 3,
            n_thr: 1,
            gunblade_pellets: false,
            cc: crate::schedule::CcMask::NONE,
        });
        assert!(close(c.before(&m, true), 3.0, 0.0));
        if let Some(h) = m.melee.as_mut() {
            h.n_anim = 14;
        }
        assert!(close(c.before(&m, true), 10.0, 0.0));
        p.per_event = wfd_model::CounterEvent::Throw;
        let mut t = counter_walk(p, 0.0);
        assert!(close(t.before(&m, true), 1.0, 0.0));
        assert!(close(t.before(&shot_at(ra.attack, 0, 0.0), true), 0.0, 0.0));
    }

    #[test]
    fn the_walk_sets_the_counters_of_its_attack() {
        // The kernel reads `PointState.counters` (StateVar::Counter): the walk sets the Enervate counter of the unit's
        // attack before every event (the first at 0, later ones above it), no longer the fresh 0.
        let f = Fixture::braton();
        let cs = window_cs(&f, 2.0);
        let mut ra = plain_attack(&f);
        ra.crit.cc0 = 1.5;
        ra.crit.cc = 1.5;
        let times: Vec<f64> = (0..5).map(|i| 0.4 * f64::from(i)).collect();
        let mut u = unit_of(&f, &cs, ra, &times);
        let mut m = crate::mechanics::bare_inst(
            wfd_model::Mechanic::CounterBonus(enervate(HitUnit::Shot, 6)),
            0.10,
            crate::stats::EffectRef {
                item: wfd_model::ItemId(0),
                effect: 0,
            },
            wfd_model::EffectKey::new("test#enervate"),
        );
        m.mech_slot = Some(0);
        u.attacks[0].mechs.push(m);
        let w = walk(&u, View::Health, 2.0);
        let c: Vec<f64> = w.events.iter().map(|e| e.state.point.counters[0]).collect();
        assert!(close(c[0], 0.0, 0.0), "{c:?}");
        assert!(c[1] > 0.0 && c[4] > c[1], "{c:?}");
    }

    #[test]
    fn refresh_form_only_when_one_gain_fills_every_timer() {
        // 08 E-8.15: m ≤ g is the refresh form under shared_lose_all and independent timers and for one stack; under
        // shared_lose_one with m ≥ 2 the stacks are lost one per D (the chain).
        assert_eq!(form_of(false, 2, 2, StackTimer::SharedLoseOne), Form::Chain);
        assert_eq!(
            form_of(false, 1, 1, StackTimer::SharedLoseOne),
            Form::Refresh
        );
        assert_eq!(
            form_of(false, 2, 2, StackTimer::SharedLoseAll),
            Form::Refresh
        );
        assert_eq!(form_of(false, 2, 3, StackTimer::Independent), Form::Refresh);
        assert_eq!(
            form_of(false, 4, 1, StackTimer::Independent),
            Form::Independent
        );
        assert_eq!(form_of(true, 1, 1, StackTimer::SharedLoseAll), Form::Chain);
    }

    #[test]
    fn tv_08_27_series_through_the_walk_accounting() {
        // TV-08-27 through the walk's landing accounting (`land` on the bins of 08 §8.1): t_win 2.5, b 1: damage 100 at
        // 0, 100 at 1.0, 50 at 2.2, 100 at 2.5, 100 at 2.5000000004 (grid 2,500,000, inside), 100 at 2.5000006 (grid
        // 2,500,001, outside: pending): series 100, 100, 500; dps_window 180.
        let bins = Bins::new(2.5, 1.0);
        let mut out = WindowOut {
            bins: vec![0.0; bins.n],
            ..WindowOut::default()
        };
        let t_win = grid(2.5);
        let s = StatusType::SLA.index();
        for (t, v) in [
            (0.0, 100.0),
            (1.0, 100.0),
            (2.2, 50.0),
            (2.5, 100.0),
            (2.5000000004, 100.0),
            (2.5000006, 100.0),
        ] {
            land(
                &mut out,
                &bins,
                t_win,
                grid(t),
                ra_attack(),
                SourceKind::Dot(StatusType::SLA),
                v,
                s,
            );
        }
        let series = bins.to_dps(&out.bins);
        assert_eq!(series.len(), 3);
        for (x, want) in series.iter().zip([100.0, 100.0, 500.0]) {
            assert!(close(*x, want, 1e-12), "{series:?}");
        }
        assert!(close(out.dot[s] / 2.5, 180.0, 1e-12));
        assert!(close(out.pending, 100.0, 0.0));
    }

    fn ra_attack() -> AttackIdx {
        AttackIdx(0)
    }
}
