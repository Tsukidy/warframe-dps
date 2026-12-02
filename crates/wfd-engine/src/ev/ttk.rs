//! EV TTK (08 E-8.21, E-8.26; engine.md §7.5): the window walk with T_end = t_ttk_max on the layered view, every
//! consumer's expected damage per layer routed in the order of 08 §4.3 through the pools OG → SH → HP by 05 E-5.25 with
//! no shield gate and fractional overflow (`enemy::route_layered`, `gate` false), T_EV, κ (band killed only), shots and
//! ammo to kill, the expected Magnetic-break proc of a layer break, the extrapolation with the sustained per-layer
//! rates (warning `ttk.extrapolated`), and the bands killed / extrapolated / never of E-8.26. Owner: T15c.
//!
//! **Consumers per layer.** The walk runs once per layer view the target has (05 §18, 08 E-8.1b): `overguard` (OG > 0),
//! `shield` (SH > 0) and the health layer's view A, `armor` when A0 > 0 and the metric is `ttk`, else `health` (the
//! `ttk_noarmor` metric is E-8.21 with arm_t = 1, the EV counterpart of pass L0, 08 §10). Each walk records its
//! consumers (`ev::window_exact::Landing`) keyed by (t̂, processing step): the P4 of event e (its instances, derived
//! hits, copies, zero-delay children and its P4c tick group) and the P2 group at t̂ (ticks m ≥ 1 of earlier events,
//! Blast hits and Heat pulses landing then). The consumer of a key routes `LayeredHit { og, sh, hp, hp_bypass,
//! hp_by_type }` from the three walks: `og` the overguard view's expected damage, `sh` the shield view's (bypass types
//! deal nothing there), `hp` view A's with its bypass part `hp_bypass = Σ_{t ∈ B_SH} D^HP_t` (05 E-5.15) and its types
//! for the adaptation of 05 E-5.23. A P2 group of several ticks is one consumer (its order inside one processing step
//! does not change the routed sums except at a break, where 05 E-5.25 with fractional overflow is linear in the group's
//! parts when they share their layer ratio).
//!
//! **Choices** (08 §7.2 leaves the walk's state to the evaluator; CONTRACTS.md "T15c"): `og_present` follows the
//! view (the overguard walk true, the others false from t = 0), not the expected OG of each consumer: exact when the
//! target has no overguard (every view then shares one status timeline, 08 §4.5); with overguard the history of the
//! statuses before the break is each view's own. Health-threshold predicates read the expected HP before each
//! consumer by a fixed point (the walks are repeated with the HP path of the previous pass, at most
//! [`TTK_HP_PASSES`] passes, only when the scenario reads `HealthBelow`). The Magnetic-break proc of a layer broken
//! by consumer c is valued with E[n_MAG] of the last event at or before c (03 E-3.10 is linear in n), its source the
//! unit's firing attack, its ticks at t_b + m (m = 0 right after the breaking consumer, m ≥ 1 in P2) valued with the
//! Electricity tick's enemy factor on the layer they land on at the fresh state (no Viral or Corrosive at the tick).

use smallvec::SmallVec;
use wfd_model::api::{SourceDamage, TtkBand, TtkEv};
use wfd_model::message::EngineKey;
use wfd_model::{DamageType, Layer, N_DT, StatusType, View};

use crate::StageCtx;
use crate::enemy::{InstanceClass, LayeredHit, Pools, route_layered};
use crate::ev::group::{UnitPrep, steady_metrics};
use crate::ev::joint::ArmModel;
use crate::ev::kernel::{EvState, tick_side};
use crate::ev::opt_kernel::{Fidelity, Workspace};
use crate::ev::score::Score;
use crate::ev::window_exact::{Landing, WalkOpts, WindowOut, WindowReq, window_walk};
use crate::ev::window_fast::window_fast_with;
use crate::outputs::SourceKind;
use crate::schedule::grid;
use crate::spec_constants::{TIME_GRID_PER_S, TTK_EXTRAP_TAIL_S, TTK_HP_PASSES};
use crate::state::StateVar;
use crate::status::magnetic_break::{BreakSource, break_proc};

/// The EV TTK of one unit (08 E-8.21) with its E-8.26 key.
#[derive(Debug, Clone, PartialEq)]
pub struct TtkOut {
    /// E-8.26 band: killed by t_ttk_max, extrapolated beyond it, or never.
    pub band: TtkBand,
    /// T_EV (s); +∞ in band `never`.
    pub seconds: f64,
    /// κ, the overkill margin at T_EV (band `killed` only).
    pub kappa: Option<f64>,
    /// Shots whose P4 is at or before the killing consumer (band `killed`).
    pub shots: Option<u32>,
    /// Σ of their ammo costs c_i (band `killed`).
    pub ammo: Option<f64>,
    /// The fraction of OG + SH + HP removed by t_ttk_max on the expected path (E-8.26 band 2 primary).
    pub removed: f64,
    /// `dps_sustained[auto]` (E-8.26 band 2 tie; 0 without a steady metric).
    pub dps_sustained_auto: f64,
    /// The pools left at t_ttk_max (OG, SH, HP) when not killed.
    pub remaining: [f64; Layer::N],
    /// `shield_regen_possible` of the target (05 §10.5).
    pub shield_regen_possible: bool,
    /// Damage routed up to T_EV (or t_ttk_max) by source id (08 §8.2, `magnetic_break` included).
    pub breakdown: Vec<(Box<str>, f64)>,
}

impl TtkOut {
    /// The E-8.26 key ([`Score`]): band 0 `(−T_EV, κ, −ammo_to_kill)`, band 1 `−T_EV`, band 2 `(removed fraction,
    /// dps_sustained[auto])`.
    pub fn score(&self) -> Score {
        match self.band {
            TtkBand::Killed => Score::ttk_killed(
                self.seconds,
                self.kappa.unwrap_or(0.0),
                self.ammo.unwrap_or(0.0),
            ),
            TtkBand::Extrapolated => Score::ttk_extrapolated(self.seconds),
            TtkBand::Never => Score::ttk_never(self.removed, self.dps_sustained_auto),
        }
    }

    /// The report DTO (engine.md §7.7).
    pub fn to_dto(&self) -> TtkEv {
        TtkEv {
            band: self.band,
            seconds: self.seconds.is_finite().then_some(self.seconds),
            kappa: self.kappa,
            shots_to_kill: self.shots,
            ammo_to_kill: self.ammo,
            shield_regen_possible: self.shield_regen_possible,
            breakdown: self
                .breakdown
                .iter()
                .map(|(s, d)| SourceDamage {
                    source: s.clone(),
                    damage: *d,
                })
                .collect(),
        }
    }
}

/// The per-layer rates of E-8.21's extrapolation (s⁻¹ damage on the layer's pool).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LayerRates {
    /// d_OG = dps_sustained[overguard].
    pub og: f64,
    /// d_SH = dps_sustained[shield] (non-bypass types).
    pub sh: f64,
    /// d_BP: the bypass-type part (B_SH, 05 E-5.15) of dps_sustained[A].
    pub bp: f64,
    /// d_HP = dps_sustained[A], A = armor if A0 > 0 else health.
    pub hp: f64,
}

/// 08 E-8.21 extrapolation from the pools `rem` = (OG, SH, HP) left at `t_max`, phase by phase with the sustained
/// per-layer rates: `T_OG = OG/d_OG`, `T_SH = SH/d_SH`, `HP_1 = HP − d_BP·T_SH` (Toxin drains health while the shield is
/// up; OG absorbs every type); `T_EV = t_max + T_OG + T_SH + HP_1/d_HP` if HP_1 > 0, else `t_max + T_OG + HP/d_BP`
/// (killed through the shield). A phase with no pool takes 0 s; a positive pool whose rate is 0 gives +∞ ("never",
/// TV-08-22).
pub fn extrapolate(t_max: f64, rem: [f64; Layer::N], d: &LayerRates) -> f64 {
    let phase = |pool: f64, rate: f64| -> f64 {
        if pool <= 0.0 {
            0.0
        } else if rate > 0.0 {
            pool / rate
        } else {
            f64::INFINITY
        }
    };
    let (og, sh, hp) = (
        rem[Layer::OG.index()],
        rem[Layer::SH.index()],
        rem[Layer::HP.index()],
    );
    let t_og = phase(og, d.og);
    if !t_og.is_finite() {
        return f64::INFINITY;
    }
    if hp <= 0.0 {
        return t_max + t_og;
    }
    let t_sh = phase(sh, d.sh);
    let drained = if d.bp <= 0.0 {
        0.0
    } else if t_sh.is_finite() {
        d.bp * t_sh
    } else {
        f64::INFINITY
    };
    let hp_1 = hp - drained;
    if hp_1 > 0.0 {
        t_max + t_og + t_sh + phase(hp_1, d.hp)
    } else {
        t_max + t_og + hp / d.bp
    }
}

/// One routed consumer: its key, its per-layer damage and what it carries for the counts and the breakdown.
#[derive(Debug, Clone)]
struct Consumer {
    t: i64,
    phase: u32,
    hit: LayeredHit,
    shot: bool,
    cost: f64,
    n_mag: f64,
    /// The view-A landing parts by source id (for the breakdown).
    parts: SmallVec<[(Box<str>, f64); 4]>,
}

/// The landings of one walk summed per key (t̂, processing step), in key order.
fn by_key(w: &WindowOut) -> Vec<Landing> {
    let mut ls = w.landings.clone();
    ls.sort_by_key(|a| (a.t, a.phase));
    let mut out: Vec<Landing> = Vec::with_capacity(ls.len());
    for l in ls {
        match out.last_mut() {
            Some(x) if x.t == l.t && x.phase == l.phase => {
                x.dmg += l.dmg;
                for (a, b) in x.types.iter_mut().zip(l.types) {
                    *a += b;
                }
                x.shot |= l.shot;
                x.cost += l.cost;
                x.n_mag = x.n_mag.max(l.n_mag);
            }
            _ => out.push(l),
        }
    }
    out
}

/// The source ids of a view-A landing's damage (08 §8.2): the P4 of an event by its direct types, a tick by its
/// status, a pulse `heat`, a Blast hit `blast`.
fn parts_of(l: &Landing, out: &mut SmallVec<[(Box<str>, f64); 4]>) {
    let mut push = |id: Box<str>, v: f64| {
        if v == 0.0 {
            return;
        }
        match out.iter_mut().find(|(x, _)| *x == id) {
            Some(e) => e.1 += v,
            None => out.push((id, v)),
        }
    };
    match l.source {
        Some(SourceKind::Heat) => push("heat".into(), l.dmg),
        Some(SourceKind::Blast) => push("blast".into(), l.dmg),
        Some(SourceKind::Dot(s)) => push(format!("dot.{s}").into(), l.dmg),
        Some(_) | None => {
            for t in DamageType::ALL {
                push(format!("direct.{t}").into(), l.types[t.index()]);
            }
        }
    }
}

/// The consumers of the three walks merged by key (08 §4.3 order).
fn consumers(
    a: &WindowOut,
    sh: Option<&WindowOut>,
    og: Option<&WindowOut>,
    bypass: wfd_model::DamageTypeSet,
) -> Vec<Consumer> {
    let (ka, ks, ko) = (
        by_key(a),
        sh.map(by_key).unwrap_or_default(),
        og.map(by_key).unwrap_or_default(),
    );
    let mut keys: Vec<(i64, u32)> = ka
        .iter()
        .chain(&ks)
        .chain(&ko)
        .map(|l| (l.t, l.phase))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let find = |v: &[Landing], k: (i64, u32)| -> Option<Landing> {
        v.binary_search_by(|l| (l.t, l.phase).cmp(&k))
            .ok()
            .map(|i| v[i])
    };
    keys.into_iter()
        .map(|k| {
            let la = find(&ka, k);
            let ls = find(&ks, k);
            let lo = find(&ko, k);
            let types = la.map_or([0.0; N_DT], |l| l.types);
            let hp = la.map_or(0.0, |l| l.dmg);
            let hp_bypass: f64 = bypass.iter_types().map(|t| types[t.index()]).sum();
            let mut parts = SmallVec::new();
            if let Some(l) = &la {
                parts_of(l, &mut parts);
            }
            let any = la.or(ls).or(lo);
            Consumer {
                t: k.0,
                phase: k.1,
                hit: LayeredHit {
                    og: lo.map_or(0.0, |l| l.dmg),
                    sh: ls.map_or(0.0, |l| l.dmg),
                    hp_bypass: hp_bypass.min(hp),
                    hp,
                    hp_by_type: types,
                    gate_factor: 1.0,
                },
                shot: any.is_some_and(|l| l.shot),
                cost: la.or(any).map_or(0.0, |l| l.cost),
                n_mag: la.map_or(0.0, |l| l.n_mag),
                parts,
            }
        })
        .collect()
}

/// What routing the expected path produced.
#[derive(Debug, Clone, Default)]
struct Routed {
    /// (T_EV, κ, shots, ammo) when killed by t_ttk_max.
    kill: Option<(f64, f64, u32, f64)>,
    /// The pools left at t_ttk_max (not killed).
    remaining: [f64; Layer::N],
    /// HP/HP_max after each consumer (the health-threshold path).
    hp_path: Vec<(i64, f64)>,
    /// Damage dealt by source id.
    breakdown: Vec<(Box<str>, f64)>,
}

/// The Magnetic-break consumers of a layer break at `t` (03 E-3.10 with E[n_MAG], ticks at t + m).
fn break_ticks(unit: &UnitPrep, layer: Layer, t: i64, phase: u32, n_mag: f64) -> Vec<Consumer> {
    let cs = unit.cs;
    let en = &cs.enemy;
    let Some(fp) = unit.firing.first() else {
        return Vec::new();
    };
    let ra = &unit.attacks[fp.pos].ra;
    let ctx = StageCtx::new(&unit.engine.bundle().rules, cs.profile);
    let src = BreakSource::of(&ctx, ra);
    // 03 E-3.10 is linear in n: the proc of one stack times E[n].
    let Some(b) = break_proc(&src, 1, en.pools[layer.index()]) else {
        return Vec::new();
    };
    if n_mag <= 0.0 || en.immune.has(StatusType::ELE) {
        return Vec::new();
    }
    let class = InstanceClass {
        radial: false,
        melee: Some(false),
        tick: true,
        ms_att: 1.0,
    };
    let f = |view: View| -> f64 {
        let side = tick_side(&ctx, en, ra, StatusType::ELE, class, view);
        let arm = ArmModel::of(&ctx, ra, en, 0.0);
        side.factor_with(Some(&arm), &EvState::fresh(ra, view))
    };
    let v = b.tick * n_mag;
    let (f_og, f_sh) = (f(View::Overguard), f(View::Shield));
    let f_hp = f(if en.armor0 > 0.0 {
        View::Armor
    } else {
        View::Health
    });
    let mut types = [0.0; N_DT];
    types[DamageType::ELE.index()] = v * f_hp;
    (0..b.ticks)
        .map(|m| {
            let mut parts = SmallVec::new();
            parts.push(("magnetic_break".into(), v * f_hp));
            Consumer {
                t: t + i64::from(m) * grid(1.0),
                phase: if m == 0 { phase } else { 0 },
                hit: LayeredHit {
                    og: v * f_og,
                    sh: v * f_sh,
                    hp_bypass: 0.0,
                    hp: v * f_hp,
                    hp_by_type: types,
                    gate_factor: 1.0,
                },
                shot: false,
                cost: 0.0,
                n_mag: 0.0,
                parts,
            }
        })
        .collect()
}

/// Routes the consumers in order (05 E-5.25 with no shield gate, fractional overflow, OG overflow discarded).
fn route(unit: &UnitPrep, list: Vec<Consumer>, t_max_us: i64, thresholds: &[f64]) -> Routed {
    let cs = unit.cs;
    let en = &cs.enemy;
    let ctx = StageCtx::new(&unit.engine.bundle().rules, cs.profile);
    let hp0 = en.pools[Layer::HP.index()];
    let mut pools = Pools {
        og: en.pools[Layer::OG.index()],
        sh: en.pools[Layer::SH.index()],
        hp: hp0,
        ..Pools::default()
    };
    let mut out = Routed::default();
    let mut queue: std::collections::VecDeque<Consumer> = list.into();
    // Break ticks waiting for their time, kept in key order.
    let mut later: Vec<Consumer> = Vec::new();
    let (mut shots, mut ammo) = (0u32, 0.0);
    let mut n_mag = 0.0;
    let mut kill: Option<(i64, u32, u32, f64)> = None;
    let credit = |out: &mut Routed, c: &Consumer, dealt: f64| {
        let tot: f64 = c.parts.iter().map(|(_, v)| *v).sum();
        if tot <= 0.0 || dealt <= 0.0 {
            return;
        }
        for (id, v) in &c.parts {
            let x = dealt * v / tot;
            match out.breakdown.iter_mut().find(|(k, _)| k == id) {
                Some(e) => e.1 += x,
                None => out.breakdown.push((id.clone(), x)),
            }
        }
    };
    loop {
        // The next consumer: the queue's or a pending break tick's, whichever comes first (a break's tick 0 right
        // after its breaking consumer: the same key, taken before the queue's next one).
        let take_later = match (queue.front(), later.first()) {
            (Some(q), Some(l)) => (l.t, l.phase) < (q.t, q.phase),
            (None, Some(_)) => true,
            _ => false,
        };
        let c = if take_later {
            later.remove(0)
        } else {
            match queue.pop_front() {
                Some(c) => c,
                None => break,
            }
        };
        if c.t > t_max_us {
            break;
        }
        if let Some((tk, ..)) = kill
            && c.t > tk
        {
            break;
        }
        if c.shot && kill.is_none() {
            shots += 1;
            ammo += c.cost;
        }
        if c.n_mag > 0.0 || c.shot {
            n_mag = c.n_mag;
        }
        let secs = c.t as f64 / TIME_GRID_PER_S;
        let r = route_layered(&ctx, &c.hit, &mut pools, secs, en, thresholds, false);
        let dealt: f64 = r.dealt.iter().sum();
        credit(&mut out, &c, dealt);
        if hp0 > 0.0 {
            out.hp_path.push((c.t, pools.hp / hp0));
        }
        for (broken, layer) in [(r.og_broken, Layer::OG), (r.sh_broken, Layer::SH)] {
            if broken {
                for b in break_ticks(unit, layer, c.t, c.phase, n_mag) {
                    let k = later.partition_point(|x| (x.t, x.phase) <= (b.t, b.phase));
                    later.insert(k, b);
                }
            }
        }
        if r.killed && kill.is_none() {
            kill = Some((c.t, c.phase, shots, ammo));
        }
    }
    match kill {
        Some((t, _, s, a)) => {
            let kappa = if hp0 > 0.0 {
                (-pools.hp / hp0).max(0.0)
            } else {
                0.0
            };
            out.kill = Some((t as f64 / TIME_GRID_PER_S, kappa, s, a));
        }
        None => {
            out.remaining = [pools.og.max(0.0), pools.sh.max(0.0), pools.hp.max(0.0)];
        }
    }
    out
}

/// The health-threshold fractions of the scenario (`StateVar::HealthBelow`, in table order; 05 E-5.25).
fn thresholds(unit: &UnitPrep) -> SmallVec<[f64; 4]> {
    unit.cs
        .state_vars
        .vars
        .iter()
        .filter_map(|v| match v {
            StateVar::HealthBelow(x) => Some(*x),
            _ => None,
        })
        .collect()
}

/// One walk of the expected path on `view` to T_end = t_ttk_max with its landings.
fn walk(
    unit: &UnitPrep,
    view: View,
    hp_path: &[(i64, f64)],
    fid: Fidelity,
    ws: &mut Workspace,
) -> WindowOut {
    let t_max = unit.cs.ttk_max;
    let req = WindowReq {
        view,
        t_win: t_max,
        bin_s: t_max.max(1.0),
        keep: false,
    };
    let opts = WalkOpts {
        landings: true,
        hp_path,
        fast: None,
        sums_only: true,
    };
    match fid {
        Fidelity::WindowFast => window_fast_with(unit, &req, &opts, ws),
        _ => window_walk(unit, &req, &opts, ws),
    }
}

/// 08 E-8.21 on one prepared unit (a single attack or a T-22 combined unit): `noarmor` evaluates the health layer with
/// arm_t = 1 (`ttk_noarmor`, 08 §10). `fid` is the fidelity of the walks (`WindowFast` or `WindowExact`; `Steady`
/// reads as `WindowExact`). The extrapolation reads the unit's steady metrics on each layer's view
/// (`ev::group::steady_metrics`), or, for a gauge-gated attack without them, the walk's mean per-layer DPS over the
/// last [`TTK_EXTRAP_TAIL_S`] s of the horizon.
pub fn ev_ttk(unit: &UnitPrep, noarmor: bool, fid: Fidelity, ws: &mut Workspace) -> TtkOut {
    let cs = unit.cs;
    let en = &cs.enemy;
    let t_max = cs.ttk_max;
    let t_max_us = grid(t_max);
    let pools0 = en.pools;
    let a_view = if noarmor || en.armor0 <= 0.0 {
        View::Health
    } else {
        View::Armor
    };
    let thr = thresholds(unit);
    let mut hp_path: Vec<(i64, f64)> = Vec::new();
    let mut prev_kill: Option<f64> = None;
    let mut routed;
    let mut walks: (WindowOut, Option<WindowOut>, Option<WindowOut>);
    let mut pass = 0;
    loop {
        let a = walk(unit, a_view, &hp_path, fid, ws);
        let sh =
            (pools0[Layer::SH.index()] > 0.0).then(|| walk(unit, View::Shield, &hp_path, fid, ws));
        let og = (pools0[Layer::OG.index()] > 0.0)
            .then(|| walk(unit, View::Overguard, &hp_path, fid, ws));
        let list = consumers(&a, sh.as_ref(), og.as_ref(), en.shield_bypass);
        routed = route(unit, list, t_max_us, &thr);
        walks = (a, sh, og);
        pass += 1;
        let kill_t = routed.kill.map(|k| k.0);
        if thr.is_empty() || pass >= TTK_HP_PASSES || (pass > 1 && kill_t == prev_kill) {
            break;
        }
        prev_kill = kill_t;
        hp_path = std::mem::take(&mut routed.hp_path);
    }
    let total0: f64 = pools0.iter().sum();
    let auto = if en.armor0 > 0.0 {
        View::Armor
    } else {
        View::Health
    };
    let mut out = TtkOut {
        band: TtkBand::Never,
        seconds: f64::INFINITY,
        kappa: None,
        shots: None,
        ammo: None,
        removed: 0.0,
        dps_sustained_auto: 0.0,
        remaining: pools0,
        shield_regen_possible: en.shield_regen_possible,
        breakdown: routed.breakdown.clone(),
    };
    if let Some((t, kappa, shots, ammo)) = routed.kill {
        out.band = TtkBand::Killed;
        out.seconds = t;
        out.kappa = Some(kappa);
        out.shots = Some(shots);
        out.ammo = Some(ammo);
        out.removed = 1.0;
        return out;
    }
    out.remaining = routed.remaining;
    out.removed = if total0 > 0.0 {
        ((total0 - routed.remaining.iter().sum::<f64>()) / total0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // The sustained per-layer rates (E-8.14 per view) or, without a steady metric, the walk's tail means.
    let rates = match steady_rates(unit, a_view, ws) {
        Some(r) => r,
        None => tail_rates(
            &walks.0,
            walks.1.as_ref(),
            walks.2.as_ref(),
            t_max,
            en.shield_bypass,
        ),
    };
    out.dps_sustained_auto = if auto == a_view {
        rates.hp
    } else {
        steady_metrics(unit, auto, ws).map_or(0.0, |s| s.sustained)
    };
    let t = extrapolate(t_max, routed.remaining, &rates);
    ws.warn(EngineKey::TtkExtrapolated.message());
    if t.is_finite() {
        out.band = TtkBand::Extrapolated;
        out.seconds = t;
    }
    out
}

/// The sustained per-layer rates of E-8.21 from the steady metrics of each layer's view; `None` without a steady
/// metric (gauge-gated attacks, 06 E-6.26).
fn steady_rates(unit: &UnitPrep, a_view: View, ws: &mut Workspace) -> Option<LayerRates> {
    let pools0 = unit.cs.enemy.pools;
    let a = steady_metrics(unit, a_view, ws)?;
    let sh = if pools0[Layer::SH.index()] > 0.0 {
        steady_metrics(unit, View::Shield, ws).map_or(0.0, |s| s.sustained)
    } else {
        0.0
    };
    let og = if pools0[Layer::OG.index()] > 0.0 {
        steady_metrics(unit, View::Overguard, ws).map_or(0.0, |s| s.sustained)
    } else {
        0.0
    };
    Some(LayerRates {
        og,
        sh,
        bp: a.sustained_bypass.clamp(0.0, a.sustained.max(0.0)),
        hp: a.sustained,
    })
}

/// E-8.21's Decision for an attack without a steady metric: the mean per-layer DPS of the walks over the closed
/// interval [t_max − min(t_max, 10 s), t_max] (a landing exactly at its lower edge counts: shots on an integer-second
/// grid land there).
fn tail_rates(
    a: &WindowOut,
    sh: Option<&WindowOut>,
    og: Option<&WindowOut>,
    t_max: f64,
    bypass: wfd_model::DamageTypeSet,
) -> LayerRates {
    let span = t_max.min(TTK_EXTRAP_TAIL_S);
    if span <= 0.0 {
        return LayerRates::default();
    }
    let lo = grid(t_max - span);
    let mean = |w: Option<&WindowOut>, f: &dyn Fn(&Landing) -> f64| -> f64 {
        w.map_or(0.0, |w| {
            w.landings.iter().filter(|l| l.t >= lo).map(f).sum::<f64>() / span
        })
    };
    LayerRates {
        og: mean(og, &|l| l.dmg),
        sh: mean(sh, &|l| l.dmg),
        bp: mean(Some(a), &|l| {
            bypass.iter_types().map(|t| l.types[t.index()]).sum()
        }),
        hp: mean(Some(a), &|l| l.dmg),
    }
}

// Exact comparisons are intended: the vectors' values are exact in binary and the kernel must agree with
// `Engine::ev` bit for bit.
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    //! Tests of the EV TTK (08 E-8.21, E-8.26): TV-08-13's EV cases through the walk and the layered routing, TV-08-22's
    //! extrapolation, and the E-8.26 order across bands. The `external` cases of the 08 twins name these tests
    //! (CONTRACTS.md "T15c").

    use smallvec::SmallVec;
    use wfd_model::api::TtkBand;
    use wfd_model::{DamageType, Layer, N_DT, StatusSet, View};

    use super::*;
    use crate::Engine;
    use crate::compile::CompiledScenario;
    use crate::ev::group::{UnitAttack, UnitPrep};
    use crate::ev::kernel::tests::{Fixture, plain_attack, shot_at};
    use crate::resolve::ResolvedAttack;
    use crate::schedule::Schedule;
    use crate::stats::StatVec;

    /// The fixture's scenario with a neutral target (φ 1, no DR, no armor, no overguard, no status immunity, every part a
    /// body part with multiplier 1), shields `sh`, health `hp`, B_SH = {Toxin, True}, t_win and t_ttk_max as given (the
    /// neutral target of TV-08-13; as `mc::tests::synth::neutral`).
    pub(crate) fn neutral(
        base: &CompiledScenario,
        t_win: f64,
        ttk_max: f64,
        sh: f64,
        hp: f64,
    ) -> CompiledScenario {
        let mut cs = base.clone();
        cs.window = t_win;
        cs.ttk_max = ttk_max;
        cs.horizon = t_win.max(ttk_max);
        cs.conditions.clear();
        cs.external = [0; wfd_model::N_ST];
        cs.hit_fraction.clear();
        let en = &mut cs.enemy;
        en.phi = [[1.0; N_DT]; Layer::N];
        en.dr = [1.0; Layer::N];
        en.armor0 = 0.0;
        en.attenuation = None;
        en.special_dr = None;
        en.status_dr = 0.0;
        en.dr_class = Default::default();
        en.dr_class_og = Default::default();
        en.flags = wfd_model::EnemyFlags::empty();
        en.immune = StatusSet::empty();
        en.pools = [0.0, sh, hp];
        en.guardian_aura = false;
        en.is_object = false;
        en.shield_regen_possible = false;
        en.shield_bypass = wfd_model::DamageTypeSet::of(DamageType::TOX)
            | wfd_model::DamageTypeSet::of(DamageType::TRU);
        for p in en.parts.iter_mut() {
            p.multiplier = 1.0;
            p.headcrit = 1.0;
            p.tier_add = 0;
            p.weak_point = false;
            p.headshot = false;
            p.non_body = false;
            p.crit_disabled = false;
            p.part_dr = 0.0;
        }
        en.ext.part_flags = Default::default();
        cs
    }

    /// One pellet of `total` per shot in the fractions `types`, no crit, no status, the part as given.
    fn attack(
        f: &Fixture,
        total: f64,
        types: &[(DamageType, f64)],
        wp: bool,
        head: bool,
        factor: f64,
    ) -> ResolvedAttack {
        let mut ra = plain_attack(f);
        ra.base = [0.0; N_DT];
        ra.ratio = [0.0; N_DT];
        for (t, x) in types {
            ra.ratio[t.index()] = *x;
            ra.base[t.index()] = *x * total;
        }
        ra.base_total = total;
        ra.base_ref = total;
        ra.ratio_q = ra.ratio;
        ra.m_og = 1.0;
        ra.dot_only = 1.0;
        for v in ra.target.vuln.iter_mut() {
            *v = [1.0; N_DT];
        }
        ra.target.strips = Default::default();
        ra.target.flat_per_hit = 0.0;
        ra.part.direct.weak_point = wp;
        ra.part.direct.headshot = head;
        ra.part.direct.factor = factor;
        ra.part.direct.h = 1.0;
        ra.part.direct.tier_add = 0;
        ra.part.direct.crit_disabled = false;
        ra
    }

    /// A one-attack unit firing one shot per second from t = 0 to the horizon.
    pub(crate) fn unit_every_second<'a>(
        f: &'a Fixture,
        cs: &'a CompiledScenario,
        ra: ResolvedAttack,
    ) -> UnitPrep<'a> {
        let n = cs.horizon as u32;
        let shots = (0..=n)
            .map(|i| shot_at(ra.attack, i, f64::from(i)))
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
        UnitPrep::assemble(
            Engine::new(f.gd.bundle()),
            cs,
            &[],
            vec![ua],
            vec![(0, sched)],
        )
    }

    fn ttk(u: &UnitPrep) -> TtkOut {
        let mut ws = Workspace::new();
        ev_ttk(u, false, Fidelity::WindowExact, &mut ws)
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn tv_08_13_ttk_ev_without_the_shield_gate() {
        // TV-08-13 (E-8.21): SH 100, HP 250, no armor, neutral; AUTO 1 shot/s from t = 0; each shot 40 non-bypass + 20
        // Toxin, no crit, no status. EV (no gate): HP 230, 210, 170, 110, 50, −10 → T_EV = 5.0, κ = (60 − 50)/250 = 0.04,
        // shots to kill 6 (MC is 6.0 with the gate, T16's `mc::tests::tv_08_13_ttk_with_the_shield_gate`).
        let f = Fixture::braton();
        let cs = neutral(&f.cs, 20.0, 60.0, 100.0, 250.0);
        let body = [
            (DamageType::IMP, 40.0 / 60.0),
            (DamageType::TOX, 20.0 / 60.0),
        ];
        let u = unit_every_second(&f, &cs, attack(&f, 60.0, &body, false, false, 1.0));
        let o = ttk(&u);
        assert_eq!(o.band, TtkBand::Killed);
        assert!(close(o.seconds, 5.0, 1e-12), "{}", o.seconds);
        assert!(close(o.kappa.unwrap(), 0.04, 1e-9), "{:?}", o.kappa);
        assert_eq!(o.shots, Some(6));
        assert!(close(o.ammo.unwrap(), 6.0, 1e-12));
        // The weak-point head (wp_i = 1, P_part 1): the same expected path, 5.0.
        let u = unit_every_second(&f, &cs, attack(&f, 60.0, &body, true, true, 1.0));
        assert!(close(ttk(&u).seconds, 5.0, 1e-12));
        // A typical head (P_part 3, every shot 120 + 60): t = 0 the shield takes 100 of 120, the overflow 1/6 of 120 and
        // the Toxin 60 reach health (HP 170); t = 1: −10 → 1.0.
        let u = unit_every_second(&f, &cs, attack(&f, 60.0, &body, true, true, 3.0));
        let o = ttk(&u);
        assert!(close(o.seconds, 1.0, 1e-12), "{}", o.seconds);
        assert_eq!(o.shots, Some(2));
        // Without Toxin (60 non-bypass, HP 300): HP 280 after the break, then −60 per shot → 6.0, κ = (60 − 40)/300.
        let cs = neutral(&f.cs, 20.0, 60.0, 100.0, 300.0);
        let u = unit_every_second(
            &f,
            &cs,
            attack(&f, 60.0, &[(DamageType::IMP, 1.0)], false, false, 1.0),
        );
        let o = ttk(&u);
        assert!(close(o.seconds, 6.0, 1e-12), "{}", o.seconds);
        assert!(close(o.kappa.unwrap(), 0.0666667, 5e-7), "{:?}", o.kappa);
        assert_eq!(o.shots, Some(7));
        // The report DTO and the E-8.26 key of band 0.
        let d = o.to_dto();
        assert_eq!(d.band, TtkBand::Killed);
        assert_eq!(d.seconds, Some(o.seconds));
        assert_eq!(o.score(), Score::ttk_killed(6.0, o.kappa.unwrap(), 7.0));
    }

    #[test]
    fn tv_08_22_extrapolation() {
        // TV-08-22 (E-8.21): t_ttk_max 60, health view, SH_rem 600, HP_rem 2900, d_SH 200, d_BP 50 (Toxin), d_HP 250:
        // T_SH = 3, HP_1 = 2750, T_EV = 74.0; HP_rem 100: killed through the shield, 62.0; d_BP = d_HP = 0: +∞.
        let d = LayerRates {
            og: 0.0,
            sh: 200.0,
            bp: 50.0,
            hp: 250.0,
        };
        assert_eq!(extrapolate(60.0, [0.0, 600.0, 2900.0], &d), 74.0);
        assert_eq!(extrapolate(60.0, [0.0, 600.0, 100.0], &d), 62.0);
        let none = LayerRates {
            bp: 0.0,
            hp: 0.0,
            ..d
        };
        assert_eq!(
            extrapolate(60.0, [0.0, 600.0, 2900.0], &none),
            f64::INFINITY
        );
        // A phase with no pool takes 0 s; overguard drains nothing else.
        let og = LayerRates { og: 100.0, ..d };
        assert_eq!(extrapolate(60.0, [500.0, 600.0, 2900.0], &og), 79.0);
        // No shield and no bypass rate: HP/d_HP.
        assert_eq!(
            extrapolate(
                60.0,
                [0.0, 0.0, 500.0],
                &LayerRates {
                    hp: 100.0,
                    ..LayerRates::default()
                }
            ),
            65.0
        );
        // A positive overguard with no rate: never.
        assert_eq!(
            extrapolate(
                60.0,
                [1.0, 0.0, 500.0],
                &LayerRates {
                    hp: 100.0,
                    ..LayerRates::default()
                }
            ),
            f64::INFINITY
        );
    }

    #[test]
    fn tail_rates_average_the_closed_interval() {
        // E-8.21's Decision: [t_max − min(t_max, 10 s), t_max] is closed. Shots every second from t = 0 to 60 s: the
        // 10 s tail [50, 60] holds 11 landings (50 included), its mean 11·d/10; with t_max = 5 the interval is [0, 5]
        // and the landing at t = 0 counts.
        let landing = |t: f64, dmg: f64| {
            let mut types = [0.0; N_DT];
            types[DamageType::TOX.index()] = dmg / 2.0;
            types[DamageType::IMP.index()] = dmg / 2.0;
            Landing {
                t: grid(t),
                phase: 1,
                dmg,
                types,
                shot: true,
                cost: 1.0,
                n_mag: 0.0,
                source: None,
            }
        };
        let walk = |t_max: u32| WindowOut {
            landings: (0..=t_max).map(|s| landing(f64::from(s), 10.0)).collect(),
            ..WindowOut::default()
        };
        let bypass = wfd_model::DamageTypeSet::TOX;
        let r = tail_rates(&walk(60), None, None, 60.0, bypass);
        assert!(close(r.hp, 11.0, 1e-12), "{r:?}");
        assert!(close(r.bp, 5.5, 1e-12), "{r:?}");
        assert_eq!((r.og, r.sh), (0.0, 0.0));
        let r = tail_rates(&walk(5), Some(&walk(5)), None, 5.0, bypass);
        assert!(close(r.hp, 12.0, 1e-12), "6 landings over 5 s: {r:?}");
        assert!(close(r.sh, 12.0, 1e-12), "{r:?}");
    }

    #[test]
    fn ttk_extrapolated_and_never_through_the_walk() {
        // A weak attack (10 per second, no status) against HP 1000, t_ttk_max 60: HP 400 left at 60 s (61 shots: 610);
        // extrapolated with dps_sustained[health] = 10: 60 + 390/10 = 99 (the sustained rate of a constant attack).
        let f = Fixture::braton();
        let cs = neutral(&f.cs, 20.0, 60.0, 0.0, 1000.0);
        let ra = attack(&f, 10.0, &[(DamageType::IMP, 1.0)], false, false, 1.0);
        let u = unit_every_second(&f, &cs, ra);
        let mut ws = Workspace::new();
        let o = ev_ttk(&u, false, Fidelity::WindowExact, &mut ws);
        assert_eq!(o.band, TtkBand::Extrapolated);
        assert!(
            close(o.remaining[Layer::HP.index()], 390.0, 1e-12),
            "{:?}",
            o.remaining
        );
        assert!(o.kappa.is_none() && o.shots.is_none());
        assert!(
            ws.warnings()
                .iter()
                .any(|m| *m == EngineKey::TtkExtrapolated.message())
        );
        // A Toxin-only attack against a shield of 1000 and health 1e9 with t_ttk_max 1: the shield takes nothing (Toxin
        // bypasses it), the health drains; a pure-shield target (HP 0 is not a target) is never killed by a type the
        // shield nullifies: an IMP attack with φ_SH = 0.
        let mut cs = neutral(&f.cs, 20.0, 5.0, 1000.0, 1000.0);
        cs.enemy.phi[Layer::SH.index()] = [0.0; N_DT];
        let ra = attack(&f, 10.0, &[(DamageType::IMP, 1.0)], false, false, 1.0);
        let u = unit_every_second(&f, &cs, ra);
        let o = ev_ttk(&u, false, Fidelity::WindowExact, &mut ws);
        assert_eq!(o.band, TtkBand::Never);
        assert_eq!(o.seconds, f64::INFINITY);
        assert_eq!(o.removed, 0.0);
        assert_eq!(o.to_dto().seconds, None);
    }

    #[test]
    fn e_8_26_order_across_bands() {
        // E-8.26: band 0 beats band 1 beats band 2; in band 0 the smaller T_EV, then the larger κ, then the smaller ammo;
        // in band 1 the smaller T_EV; in band 2 the larger removed fraction, then the larger dps_sustained[auto].
        let out =
            |band, seconds: f64, kappa: Option<f64>, ammo: Option<f64>, removed, dps| TtkOut {
                band,
                seconds,
                kappa,
                shots: None,
                ammo,
                removed,
                dps_sustained_auto: dps,
                remaining: [0.0; Layer::N],
                shield_regen_possible: false,
                breakdown: Vec::new(),
            };
        let k = |t: f64, kappa: f64, ammo: f64| {
            out(TtkBand::Killed, t, Some(kappa), Some(ammo), 1.0, 0.0).score()
        };
        let x = |t: f64| out(TtkBand::Extrapolated, t, None, None, 0.5, 0.0).score();
        let n = |r: f64, d: f64| out(TtkBand::Never, f64::INFINITY, None, None, r, d).score();
        assert!(k(59.0, 0.0, 100.0) > x(60.5));
        assert!(x(1e6) > n(0.99, 1e9));
        assert!(k(1.0, 0.0, 5.0) > k(1.5, 0.9, 1.0));
        assert!(k(1.0, 0.2, 5.0) > k(1.0, 0.1, 1.0));
        assert!(k(1.0, 0.2, 3.0) > k(1.0, 0.2, 4.0));
        assert!(x(70.0) > x(71.0));
        assert!(n(0.6, 1.0) > n(0.5, 100.0));
        assert!(n(0.5, 2.0) > n(0.5, 1.0));
        // A one-shot kill at T_EV = 0 (EC-08-33) is ordered by κ, not by the sign of zero.
        assert!(k(0.0, 0.5, 1.0) > k(-0.0, 0.4, 1.0));
        // Bounds (tie fields +∞) are never below a completion of their band and primary.
        assert!(k(1.0, 0.0, 0.0).as_bound() >= k(1.0, 0.9, 0.0));
    }

    #[test]
    fn engine_ev_layered_view_carries_the_ttk() {
        // Engine::ev on the layered view fills `ttk` (E-8.21) on the 00 §3.8 scenario: the Lancer at level 100 on the
        // Steel Path dies within t_ttk_max with Braton Prime's expected path.
        let f = Fixture::braton();
        let e = Engine::new(f.gd.bundle());
        let views = [View::Layered];
        let req = crate::ev::EvRequest {
            build: &f.cb,
            fidelity: Fidelity::WindowExact,
            views: &views,
            series_bin_s: 1.0,
            breakdown: false,
        };
        let unit = crate::EvalUnit {
            attacks: smallvec::smallvec![f.cb.attacks[0]],
            combined: false,
        };
        let mut ws = Workspace::new();
        let out = e.ev(&f.cs, &unit, &req, &mut ws);
        let t = out.views[0]
            .1
            .ttk
            .as_ref()
            .expect("the layered view has a TTK");
        assert_eq!(t.band, TtkBand::Killed);
        let s = t.seconds.unwrap();
        assert!(s > 0.0 && s < f.cs.ttk_max, "{s}");
        assert!(t.kappa.is_some() && t.shots_to_kill.unwrap() >= 1);
        let total: f64 = t.breakdown.iter().map(|b| b.damage).sum();
        let pools: f64 = f.cs.enemy.pools.iter().sum();
        assert!(total >= pools * (1.0 - 1e-9), "routed {total} of {pools}");
    }
}
