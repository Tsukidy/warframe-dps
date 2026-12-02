//! Evaluation groups (08 E-8.23, §9; CD-12): a T-22 combined family merges its members' schedules by time and shares
//! one target state; parent and child sums add member damage. Owner: T15b.
//!
//! [`UnitPrep`] prepares one evaluation unit (engine.md §1 `EvalUnit`) for the window walk: every attack the unit
//! evaluates or fires, resolved at its mean (L3, `GateAssign::Mean`) with its own build point (its stat vector,
//! element outcome, dynamic terms and mechanics from the compiled build, or bare when the build does not hold it, as
//! the simulator resolves it, `mc::live::LiveAttack::of_build`), the schedules of the firing roots up to the horizon
//! and their child links (06 E-6.23-E-6.25). [`UnitPrep::events`] lists the proc events of 08 §4.2 in the order of
//! §4.3: each shot of a firing root at its hit time with its zero-delay member children, and each delayed child
//! instance (explosion, embed, lingering tick) of a member as an event of its own, keyed `(t̂, firing attack index,
//! shot index, child attack index)`. A unit with `combined` false and several members (T-22 off) is evaluated member
//! by member, each on its own status timeline, and summed (E-8.23: "group outputs are sums that count every instance
//! once"); a child member is evaluated on its parent's schedule with only its own instances (08 §9).

use smallvec::SmallVec;
use wfd_model::{AttackIdx, View};

use crate::compile::{CompiledBuild, CompiledScenario};
use crate::elements::ElemOutcome;
use crate::error::EngineError;
use crate::ev::opt_kernel::BuildPoint;
use crate::ev::steady::AttackSource;
use crate::mechanics::MechInst;
use crate::resolve::{ChildLink, GateAssign, ResolvedAttack};
use crate::schedule::{Schedule, ShotRec, grid};
use crate::stats::{Coeff, MechSet, StatVec};
use crate::{Engine, EvalCtx, EvalUnit, StageCtx};

/// One attack of a unit with its own build point (one attack, the compiled build's entries for it) and its mean
/// resolution.
#[derive(Debug, Clone)]
pub struct UnitAttack {
    /// The attack.
    pub attack: AttackIdx,
    /// Its stat vector (zero when the build does not hold the attack).
    pub sv: StatVec,
    /// Its element outcome.
    pub el: ElemOutcome,
    /// Its dynamic terms.
    pub coeffs: SmallVec<[Coeff; 4]>,
    /// Its mechanic set.
    pub mech: MechSet,
    /// L3 at `GateAssign::Mean`.
    pub ra: ResolvedAttack,
    /// Its mechanics with the magnitudes of `ra`.
    pub mechs: SmallVec<[MechInst; 4]>,
    /// The unit evaluates it (its instances exist and count); otherwise only its schedule is read (a firing root of a
    /// child-only unit, 08 §9).
    pub member: bool,
}

impl UnitAttack {
    /// The attack's own build point (borrowing its arrays).
    pub fn point<'p>(
        &'p self,
        attacks: &'p [AttackIdx; 1],
        conditions: &'p [u16],
    ) -> BuildPoint<'p> {
        BuildPoint {
            attacks,
            sv: std::slice::from_ref(&self.sv),
            elements: std::slice::from_ref(&self.el),
            coeffs: std::slice::from_ref(&self.coeffs),
            mech: std::slice::from_ref(&self.mech),
            conditions,
        }
    }
}

/// One firing root of a unit: its attack position, its schedule up to the horizon and the attack position of each of
/// its child links (`ResolvedAttack.firing.sched.children`).
#[derive(Debug, Clone)]
pub struct FiringPlan {
    /// The position of the firing attack in [`UnitPrep::attacks`].
    pub pos: usize,
    /// The schedule (06 E-6.11; 07), identical for EV and MC; shared (T15c: the optimizer kernel's workspace caches
    /// one per schedule input and lends it to every unit it prepares).
    pub sched: std::sync::Arc<Schedule>,
    /// Per child link: the attack's position.
    pub link_pos: SmallVec<[usize; 4]>,
}

/// One evaluation unit prepared for the window walk (08 §4.1, §9).
#[derive(Debug, Clone)]
pub struct UnitPrep<'a> {
    /// The engine.
    pub engine: Engine<'a>,
    /// The compiled scenario.
    pub cs: &'a CompiledScenario,
    /// The build's condition ids.
    pub conditions: SmallVec<[u16; 4]>,
    /// Every attack the unit evaluates or fires.
    pub attacks: Vec<UnitAttack>,
    /// The firing roots.
    pub firing: Vec<FiringPlan>,
}

/// What a proc event of the window walk consists of (08 §4.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    /// Shot `shot` of firing root `firing`: the root's instances when it is a member, with its zero-delay member
    /// children.
    Shot {
        /// Index into [`UnitPrep::firing`].
        firing: usize,
        /// Index into its schedule's shots.
        shot: usize,
    },
    /// The delayed instances of child link `link` of shot `shot` at grid time `t` (one event per distinct time;
    /// lingering ticks one per tick), or the zero-delay instances of a member child whose root is not a member.
    Child {
        /// Index into [`UnitPrep::firing`].
        firing: usize,
        /// Index into its schedule's shots.
        shot: usize,
        /// The child link.
        link: usize,
    },
}

/// One proc event of the walk with its order key (08 §4.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkEvent {
    /// t̂ (µs).
    pub t: i64,
    /// The time in seconds (the schedule's value).
    pub time: f64,
    /// (firing attack index, shot index, child attack index + 1 or 0).
    pub key: (u8, u32, u32),
    /// What it holds.
    pub kind: EventKind,
}

impl<'a> UnitPrep<'a> {
    /// Prepares the unit `members` (one timeline) of the compiled build `cb`: the members resolved at their mean, the
    /// firing roots (a member that is no other attack's child; a child-only member brings its root, 06 E-6.23) and
    /// their schedules up to the horizon (`EngineError::ScheduleTooLong` beyond the event bound, engine.md §15).
    pub fn new(
        engine: Engine<'a>,
        cs: &'a CompiledScenario,
        cb: &CompiledBuild,
        members: &[AttackIdx],
    ) -> Result<UnitPrep<'a>, EngineError> {
        let mut u = UnitPrep {
            engine,
            cs,
            conditions: cb.conditions.clone(),
            attacks: Vec::new(),
            firing: Vec::new(),
        };
        for a in members {
            let p = u.pos_of(cb, *a);
            u.attacks[p].member = true;
        }
        let mut roots: SmallVec<[AttackIdx; 2]> = SmallVec::new();
        for a in members {
            let r = root_of(&engine, cs, cb, *a);
            if !roots.contains(&r) {
                roots.push(r);
            }
        }
        for r in roots {
            let pos = u.pos_of(cb, r);
            let ra = u.attacks[pos].ra;
            let sched = engine.try_schedule(cs, &ra, cs.horizon)?;
            let si = &ra.firing.sched;
            let mut link_pos = SmallVec::new();
            for l in si.children.iter().take(usize::from(si.n_children)) {
                link_pos.push(u.pos_of(cb, l.attack));
            }
            u.firing.push(FiringPlan {
                pos,
                sched: std::sync::Arc::new(sched),
                link_pos,
            });
        }
        Ok(u)
    }

    /// A unit over attacks resolved by the caller (unit tests): `attacks` with their member flags, one firing root per
    /// `(position, schedule)`.
    pub fn assemble(
        engine: Engine<'a>,
        cs: &'a CompiledScenario,
        conditions: &[u16],
        attacks: Vec<UnitAttack>,
        firing: Vec<(usize, Schedule)>,
    ) -> UnitPrep<'a> {
        let shared = firing
            .into_iter()
            .map(|(p, s)| (p, std::sync::Arc::new(s)))
            .collect();
        UnitPrep::assemble_shared(engine, cs, conditions, attacks, shared)
    }

    /// [`UnitPrep::assemble`] over shared schedules (T15c: the optimizer kernel's cached schedules, no copy).
    pub fn assemble_shared(
        engine: Engine<'a>,
        cs: &'a CompiledScenario,
        conditions: &[u16],
        attacks: Vec<UnitAttack>,
        firing: Vec<(usize, std::sync::Arc<Schedule>)>,
    ) -> UnitPrep<'a> {
        let mut u = UnitPrep {
            engine,
            cs,
            conditions: conditions.iter().copied().collect(),
            attacks,
            firing: Vec::new(),
        };
        for (pos, sched) in firing {
            let ra = u.attacks[pos].ra;
            let si = &ra.firing.sched;
            let link_pos = si
                .children
                .iter()
                .take(usize::from(si.n_children))
                .map(|l| {
                    u.attacks
                        .iter()
                        .position(|a| a.attack == l.attack)
                        .unwrap_or(usize::MAX)
                })
                .collect();
            u.firing.push(FiringPlan {
                pos,
                sched,
                link_pos,
            });
        }
        u
    }

    fn pos_of(&mut self, cb: &CompiledBuild, a: AttackIdx) -> usize {
        if let Some(p) = self.attacks.iter().position(|x| x.attack == a) {
            return p;
        }
        let ua = unit_attack(&self.engine, self.cs, cb, a, &self.conditions);
        self.attacks.push(ua);
        self.attacks.len() - 1
    }

    /// The evaluation context of the attack at `pos` (its dynamic terms, the build's conditions).
    pub fn cx(&self, pos: usize) -> EvalCtx<'_> {
        EvalCtx {
            stage: StageCtx::new(&self.engine.bundle().rules, self.cs.profile),
            cs: self.cs,
            coeffs: &self.attacks[pos].coeffs,
            conditions: &self.conditions,
        }
    }

    /// The child links of firing root `f`.
    pub fn links(&self, f: usize) -> &[ChildLink] {
        let ra = &self.attacks[self.firing[f].pos].ra;
        let si = &ra.firing.sched;
        &si.children[..usize::from(si.n_children).min(si.children.len())]
    }

    /// The expected instances of child link `link` per shot `shot` of firing root `f` (06 E-6.24 in the evaluators:
    /// `ev::kernel::child_instances` with the root's E[p] = MS·n_k for a projectile parent), times the child's T-41
    /// fraction, and the parent's for a headshot-only child (it exists only for parent instances that hit), on `view`
    /// (the stun gate reads `og_present`).
    pub fn child_n(&self, f: usize, shot: &ShotRec, link: usize, view: View) -> f64 {
        let root = &self.attacks[self.firing[f].pos].ra;
        let links = self.links(f);
        let Some(l) = links.get(link) else {
            return 0.0;
        };
        let pellets = root.ms.max(0.0) * shot.pellets.max(0.0);
        let head = root.part.direct.headshot;
        let stunnable = !self
            .cs
            .enemy
            .flags
            .contains(wfd_model::EnemyFlags::CC_IMMUNE)
            && view != View::Overguard;
        let n = crate::ev::kernel::child_instances(links, link, pellets, head, stunnable);
        let pos = self.firing[f].link_pos.get(link).copied();
        let f_child = pos
            .and_then(|p| self.attacks.get(p))
            .map_or(1.0, |a| a.ra.hit_fraction.clamp(0.0, 1.0));
        let f_parent = if l.needs_head {
            root.hit_fraction.clamp(0.0, 1.0)
        } else {
            1.0
        };
        n * f_child * f_parent * shot.weight.max(0.0)
    }

    /// The proc events of the unit in the order of 08 §4.3, with landing times up to `t_end` (grid): each shot of a
    /// firing root whose instances or zero-delay member children exist, and each delayed member child time.
    pub fn events(&self, t_end: i64) -> Vec<WalkEvent> {
        let mut out = Vec::new();
        for (f, fp) in self.firing.iter().enumerate() {
            let root = &self.attacks[fp.pos];
            let a_fire = root.attack.0;
            let links = self.links(f);
            for (i, s) in fp.sched.shots.iter().enumerate() {
                // Shots of another attack in the schedule (volley members, reload-triggered attacks) are fired by the
                // root's schedule; their own attack must be a member.
                let own_member = self
                    .attacks
                    .iter()
                    .any(|a| a.attack == s.attack && a.member);
                let t = grid(s.hit);
                let mut zero_children = false;
                for c in fp.sched.children.iter().filter(|c| c.parent as usize == i) {
                    let Some(link) = link_index(links, c.attack, s.attack) else {
                        continue;
                    };
                    let member = fp
                        .link_pos
                        .get(link)
                        .and_then(|p| self.attacks.get(*p))
                        .is_some_and(|a| a.member);
                    if !member {
                        continue;
                    }
                    for (q, tc) in c.times.iter().enumerate() {
                        let g = grid(*tc);
                        if g > t_end {
                            continue;
                        }
                        if g == t && own_member {
                            zero_children = true;
                            continue;
                        }
                        let _ = q;
                        out.push(WalkEvent {
                            t: g,
                            time: *tc,
                            key: (a_fire, s.index, u32::from(c.attack.0) + 1),
                            kind: EventKind::Child {
                                firing: f,
                                shot: i,
                                link,
                            },
                        });
                    }
                }
                if (own_member || zero_children) && t <= t_end {
                    out.push(WalkEvent {
                        t,
                        time: s.hit,
                        key: (a_fire, s.index, 0),
                        kind: EventKind::Shot { firing: f, shot: i },
                    });
                }
            }
        }
        out.sort_by(|a, b| a.t.cmp(&b.t).then(a.key.cmp(&b.key)));
        // One event per (time, link) of a lingering or multi-time child: duplicate entries at one time merge.
        out.dedup_by(|b, a| a.t == b.t && a.key == b.key && a.kind == b.kind);
        out
    }

    /// The zero-delay member children of shot `shot` of firing root `f` (links whose child time equals the shot's hit
    /// time).
    pub fn zero_delay_links(&self, f: usize, shot: usize) -> SmallVec<[usize; 4]> {
        let fp = &self.firing[f];
        let s = &fp.sched.shots[shot];
        let t = grid(s.hit);
        let links = self.links(f);
        let mut out = SmallVec::new();
        for c in fp
            .sched
            .children
            .iter()
            .filter(|c| c.parent as usize == shot)
        {
            let Some(link) = link_index(links, c.attack, s.attack) else {
                continue;
            };
            let member = fp
                .link_pos
                .get(link)
                .and_then(|p| self.attacks.get(*p))
                .is_some_and(|a| a.member);
            if member && c.times.iter().any(|x| grid(*x) == t) && !out.contains(&link) {
                out.push(link);
            }
        }
        out
    }

    /// Number of instance times of link `link` at grid time `t` for shot `shot` (lingering ticks at one time count
    /// once each).
    pub fn child_times_at(&self, f: usize, shot: usize, link: usize, t: i64) -> usize {
        let fp = &self.firing[f];
        let links = self.links(f);
        let s = &fp.sched.shots[shot];
        fp.sched
            .children
            .iter()
            .filter(|c| {
                c.parent as usize == shot && link_index(links, c.attack, s.attack) == Some(link)
            })
            .map(|c| c.times.iter().filter(|x| grid(**x) == t).count())
            .sum()
    }

    /// The member child slots of shot `shot` of firing root `f` (06 E-6.24, §9.3, E-6.25): `(link, delay after the shot's
    /// hit (s), expected instances at that time)` per link and distinct child time (a lingering child one per tick
    /// time; [`UnitPrep::child_n`] times the instance times at that grid time), in link and time order. The steady
    /// evaluation places them on every shot of the period (08 E-8.13; R-T15a-12 (b)).
    pub fn child_slots(
        &self,
        f: usize,
        shot: usize,
        view: View,
    ) -> SmallVec<[(usize, f64, f64); 4]> {
        let fp = &self.firing[f];
        let Some(s) = fp.sched.shots.get(shot) else {
            return SmallVec::new();
        };
        let t = grid(s.hit);
        let links = self.links(f);
        let mut out: SmallVec<[(usize, f64, f64); 4]> = SmallVec::new();
        for c in fp
            .sched
            .children
            .iter()
            .filter(|c| c.parent as usize == shot)
        {
            let Some(link) = link_index(links, c.attack, s.attack) else {
                continue;
            };
            let member = fp
                .link_pos
                .get(link)
                .and_then(|p| self.attacks.get(*p))
                .is_some_and(|a| a.member);
            if !member {
                continue;
            }
            for tc in &c.times {
                let g = grid(*tc);
                let delay = (g - t) as f64 / crate::spec_constants::TIME_GRID_PER_S;
                if out.iter().any(|(l, d, _)| *l == link && grid(*d) == g - t) {
                    continue;
                }
                let times = self.child_times_at(f, shot, link, g).max(1) as f64;
                out.push((link, delay.max(0.0), self.child_n(f, s, link, view) * times));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        out
    }

    /// The attack source of the attack at `pos` on `point` (engine.md §7.4: gate splits and the evaluator's dynamic
    /// terms by re-resolution).
    pub fn source<'p>(&'p self, pos: usize, point: &'p BuildPoint<'p>) -> AttackSource<'p> {
        AttackSource {
            engine: &self.engine,
            cs: self.cs,
            x: point,
            attack: self.attacks[pos].attack,
        }
    }
}

/// The link of `links` for a child record of attack `child` under a shot of attack `parent` (the link whose root is
/// that attack, else the first link of the child attack; as `mc::sim::Prepared::new`).
fn link_index(links: &[ChildLink], child: AttackIdx, parent: AttackIdx) -> Option<usize> {
    links
        .iter()
        .position(|l| l.attack == child && l.root == parent)
        .or_else(|| links.iter().position(|l| l.attack == child))
}

/// The attack of the build that fires `a` (06 E-6.23: the attack whose child links name it), else `a` itself.
fn root_of(engine: &Engine, cs: &CompiledScenario, cb: &CompiledBuild, a: AttackIdx) -> AttackIdx {
    for x in &cb.attacks {
        if *x == a {
            continue;
        }
        let ra = engine.resolve(cs, cb, *x);
        let si = &ra.firing.sched;
        if si
            .children
            .iter()
            .take(usize::from(si.n_children))
            .any(|l| l.attack == a)
        {
            return *x;
        }
    }
    a
}

/// One attack with the compiled build's entries for it (bare when the build does not hold it), resolved at its mean.
fn unit_attack(
    engine: &Engine,
    cs: &CompiledScenario,
    cb: &CompiledBuild,
    a: AttackIdx,
    conditions: &[u16],
) -> UnitAttack {
    let k = cb.position(a);
    let sv = k
        .and_then(|k| cb.sv.get(k))
        .copied()
        .unwrap_or(StatVec::ZERO);
    let el: ElemOutcome = k
        .and_then(|k| cb.elements.get(k))
        .cloned()
        .unwrap_or_default();
    let coeffs: SmallVec<[Coeff; 4]> = k
        .and_then(|k| cb.coeffs.get(k))
        .cloned()
        .unwrap_or_default();
    let mech: MechSet = k
        .and_then(|k| cb.mechanics.get(k))
        .cloned()
        .unwrap_or_default();
    let attacks = [a];
    let x = BuildPoint {
        attacks: &attacks,
        sv: std::slice::from_ref(&sv),
        elements: std::slice::from_ref(&el),
        coeffs: std::slice::from_ref(&coeffs),
        mech: std::slice::from_ref(&mech),
        conditions,
    };
    let ra: ResolvedAttack = engine.resolve_point(cs, &x, a, GateAssign::Mean);
    let mechs = crate::mechanics::instances(engine.bundle(), cs, &mech, &ra);
    UnitAttack {
        attack: a,
        sv,
        el,
        coeffs,
        mech,
        ra,
        mechs,
        member: false,
    }
}

/// The members of `unit` evaluated together (one timeline) or apart (T-22 off: one per member, 08 E-8.23).
pub fn timelines(unit: &EvalUnit) -> SmallVec<[SmallVec<[AttackIdx; 3]>; 3]> {
    if unit.combined || unit.attacks.len() <= 1 {
        let mut v = SmallVec::new();
        v.push(unit.attacks.clone());
        v
    } else {
        unit.attacks
            .iter()
            .map(|a| {
                let mut s = SmallVec::new();
                s.push(*a);
                s
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Engine::ev (engine.md §1, §7.7; R-T15a-5)

/// `Engine::ev` (engine.md §1, §7): per requested view the window walk of 08 E-8.12 (`WindowExact`, or T15c's
/// `WindowFast` when requested), the steady metrics of E-8.13/E-8.14 with their Heat window means
/// `H_burst`, `H_sust` (E-8.8 on the uninterrupted and the real schedule at the steady per-event values), the hit
/// metrics of 08 §10 with the Heat credit, `per_shot` and `per_magazine` (08 §8.5), the steady stack statistics and
/// crit-tier distribution (08 §8.3, §8.4), and the curves of 08 §8.1-§8.4. A unit with T-22 off and several members is
/// walked member by member and summed (08 E-8.23). The layered view carries the EV TTK of E-8.21 (T15c, `ev::ttk`). Errors
/// (a schedule over the event bound) go to [`crate::ev::opt_kernel::Workspace::fail`]; the result is then empty.
pub fn evaluate(
    engine: &Engine,
    cs: &CompiledScenario,
    unit: &EvalUnit,
    req: &crate::ev::EvRequest,
    ws: &mut crate::ev::opt_kernel::Workspace,
) -> wfd_model::api::EvOut {
    use crate::ev::window_exact::{WindowOut, WindowReq, window_exact};
    let mut out = wfd_model::api::EvOut {
        views: SmallVec::new(),
    };
    let mut preps: Vec<UnitPrep> = Vec::new();
    for members in timelines(unit) {
        match UnitPrep::new(*engine, cs, req.build, &members) {
            Ok(p) => preps.push(p),
            Err(e) => {
                ws.fail(e);
                return out;
            }
        }
    }
    for view in req.views {
        let mut win = WindowOut::default();
        for (k, p) in preps.iter().enumerate() {
            let wreq = WindowReq {
                view: *view,
                t_win: cs.window,
                bin_s: req.series_bin_s,
                keep: false,
            };
            // T15c: `WindowFast` (engine.md §7.2) where requested; `Steady` reads as the exact walk.
            let w = match req.fidelity {
                crate::ev::opt_kernel::Fidelity::WindowFast => {
                    crate::ev::window_fast::window_fast(p, &wreq, ws)
                }
                _ => window_exact(p, &wreq, ws),
            };
            if k == 0 {
                win = w;
            } else {
                win.add(&w);
            }
        }
        let steady = preps.iter().map(|p| steady_metrics(p, *view, ws)).fold(
            None,
            |acc: Option<SteadyMetrics>, s| match (acc, s) {
                (None, s) => s,
                (Some(a), None) => Some(a),
                (Some(a), Some(b)) => Some(a.plus(&b)),
            },
        );
        let mut ve = view_ev(engine, cs, &preps, &win, steady.as_ref(), *view);
        // T15c: the EV TTK of E-8.21 on the layered view, for a single attack or a T-22 combined unit (08 §10: no group
        // TTK exists for a T-22-off sum).
        if *view == View::Layered && preps.len() == 1 {
            let fid = match req.fidelity {
                crate::ev::opt_kernel::Fidelity::WindowFast => {
                    crate::ev::opt_kernel::Fidelity::WindowFast
                }
                _ => crate::ev::opt_kernel::Fidelity::WindowExact,
            };
            ve.ttk = Some(crate::ev::ttk::ev_ttk(&preps[0], false, fid, ws).to_dto());
        }
        out.views.push((*view, ve));
    }
    out
}

/// The steady metrics of one prepared unit on one view (08 E-8.14, §8.3-§8.5, §10).
#[derive(Debug, Clone, PartialEq)]
pub struct SteadyMetrics {
    /// `dps_burst` with H_burst.
    pub burst: f64,
    /// `dps_sustained` with H_sust.
    pub sustained: f64,
    /// `dmg_per_shot` (08 §8.5).
    pub per_shot: f64,
    /// `dmg_per_mag`; `None` for N_mag = ∞.
    pub per_mag: Option<f64>,
    /// `hit_infight` (08 §10).
    pub hit_infight: Option<f64>,
    /// Per status: E[n_s], P(n_s ≥ 1), P(n_s = cap) at the arrival of the period's hits (08 §8.3).
    pub stacks: Vec<wfd_model::api::StackStat>,
    /// E[n] at the arrival (08 §8.3).
    pub distinct: f64,
    /// The steady crit-tier distribution (08 §8.4).
    pub tiers: [f64; wfd_model::N_TIER_BINS],
    /// The bypass-type part (B_SH, 05 E-5.15) of `sustained`: the direct DPS in the proportions of the period's direct
    /// types, the DoT of the statuses whose tick type is in B_SH and the Heat term when Heat is (08 E-8.21 d_BP).
    /// Addition of T15c.
    pub sustained_bypass: f64,
}

impl SteadyMetrics {
    fn plus(&self, o: &SteadyMetrics) -> SteadyMetrics {
        SteadyMetrics {
            burst: self.burst + o.burst,
            sustained: self.sustained + o.sustained,
            per_shot: self.per_shot + o.per_shot,
            per_mag: match (self.per_mag, o.per_mag) {
                (Some(a), Some(b)) => Some(a + b),
                _ => None,
            },
            hit_infight: match (self.hit_infight, o.hit_infight) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            },
            stacks: self.stacks.clone(),
            distinct: self.distinct,
            tiers: self.tiers,
            sustained_bypass: self.sustained_bypass + o.sustained_bypass,
        }
    }
}

/// The steady metrics of one prepared unit on one view (08 E-8.13, E-8.14, §8.3-§8.5, §10): the period of its firing
/// attack (its own, or its root's for a child-only unit with T-22 off, 08 §9) with the unit's member children, the
/// zero-delay ones in the shots' events and the delayed ones as events of their own at the parent's rate with their
/// own arrival state (R-T15a-12 (b)); a child-only unit has no instances of the root (E-8.14 child unit: "D_per
/// holds only the child's own instances"). `dps_burst` and `dps_sustained` are the unit's totals with H_burst and
/// H_sust; `per_shot` per parent shot (08 §8.5), `per_mag` with the Kohm pellet mean.
pub fn steady_metrics(
    p: &UnitPrep,
    view: View,
    ws: &mut crate::ev::opt_kernel::Workspace,
) -> Option<SteadyMetrics> {
    use crate::ev::steady::{DelayedChild, UnitKids, steady_build_unit_with};
    let mpos = p.attacks.iter().position(|a| a.member)?;
    // The unit's firing root: the member's own plan, else (a child-only unit) its root's.
    let f = p
        .firing
        .iter()
        .position(|x| x.pos == mpos)
        .or_else(|| (!p.firing.is_empty()).then_some(0))?;
    let fp = &p.firing[f];
    let pos = fp.pos;
    let ua = &p.attacks[pos];
    if ua.ra.firing.gauge_gated {
        return None;
    }
    let root_member = ua.member;
    fp.sched.shots.first()?;
    let cx = p.cx(pos);
    let attacks = [ua.attack];
    let point = ua.point(&attacks, &p.conditions);
    let src = p.source(pos, &point);
    let view_s = if view == View::Layered {
        View::Armor
    } else {
        view
    };
    // The member children of the first shot with their delays (06 E-6.24, §9.3; lingering ticks one per time).
    let slots = p.child_slots(f, 0, view_s);
    let ctxs: SmallVec<[EvalCtx; 4]> = slots
        .iter()
        .map(|(l, _, _)| p.cx(fp.link_pos[*l]))
        .collect();
    let unit_of = |k: usize| crate::ev::kernel::ChildUnit {
        cx: ctxs[k],
        ra: &p.attacks[fp.link_pos[slots[k].0]].ra,
        mechs: &p.attacks[fp.link_pos[slots[k].0]].mechs,
        n: slots[k].2,
    };
    let mut zero: SmallVec<[crate::ev::kernel::ChildUnit; 2]> = SmallVec::new();
    let mut delayed: SmallVec<[DelayedChild; 4]> = SmallVec::new();
    for (k, (_, delay, _)) in slots.iter().enumerate() {
        if *delay <= 0.0 && root_member {
            zero.push(unit_of(k));
        } else {
            delayed.push(DelayedChild {
                unit: unit_of(k),
                delay: delay.max(0.0),
            });
        }
    }
    let kids = UnitKids {
        zero: &zero,
        delayed: &delayed,
        root_member,
    };
    // T15c: the unit's own mean resolution and mechanics (what `steady_build_unit` would resolve again).
    let mut st = steady_build_unit_with(&cx, src, &ua.ra, &ua.mechs, view_s, kids, ws)?;
    // 08 E-8.14: a unit's metric is its total, its children's steady DPS included; then E-8.14's Heat window means:
    // E-8.8 on the uninterrupted (burst) and the real (sustained) schedule at the steady per-event values.
    let total = |v: &mut crate::ev::steady::SteadyView, sustained: bool| {
        let c: f64 = v.children.iter().sum::<f64>() + v.delayed.iter().sum::<f64>();
        v.dps += c;
        if v.heat_pending {
            let h = crate::ev::window_exact::steady_heat(p, pos, v, view_s, sustained);
            v.with_heat(h);
        }
    };
    total(&mut st.burst, false);
    total(&mut st.sustained, true);
    if let Some(k) = st.kohm_eta.as_mut() {
        total(k, false);
    }
    let melee = ua.ra.melee.is_some();
    let hits = st.burst.slots.max(1) as f64;
    let per_shot_of = |v: &crate::ev::steady::SteadyView| -> f64 {
        if melee {
            v.dps * v.t_per / hits
        } else if st.cycle.efr > 0.0 {
            v.dps / st.cycle.efr
        } else {
            0.0
        }
    };
    let per_shot = per_shot_of(&st.burst);
    let n_mag = st.cycle.shots_per_mag;
    // 08 §8.5: the Kohm family's magazine counts the shots of the steady walked magazine, in which the pellet count
    // spools up: N_mag·dmg_per_shot_η.
    let per_shot_mag = st.kohm_eta.as_ref().map_or(per_shot, per_shot_of);
    let per_mag = (n_mag.is_finite() && n_mag > 0.0 && !melee).then_some(per_shot_mag * n_mag);
    let hit_infight = if root_member {
        crate::ev::hit::hit_infight(&st.burst).map(|h| h.value)
    } else {
        // A child-only unit: its expected damage per parent hit at the steady state.
        Some(per_shot)
    };
    // 08 §8.3: the arrival states of the unit's events (its shots', else its children's), averaged.
    let arr = if st.burst.arrivals.is_empty() {
        &st.burst.child_arrivals
    } else {
        &st.burst.arrivals
    };
    let unit_events: Vec<&crate::ev::kernel::EventEv> = st
        .burst
        .events
        .iter()
        .chain(st.burst.child_events.iter().map(|(_, _, _, e)| e))
        .collect();
    let mut stacks = Vec::new();
    let k = arr.len().max(1) as f64;
    for s in wfd_model::StatusType::ALL {
        let i = s.index();
        let any = arr.iter().any(|a| a.state.presence(*s) > 0.0)
            || unit_events.iter().any(|e| e.eta[i] > 0.0);
        if !any {
            continue;
        }
        let mean = arr.iter().map(|a| a.state.live[i].mean()).sum::<f64>() / k;
        let p_any = arr.iter().map(|a| a.state.presence(*s)).sum::<f64>() / k;
        let p_cap = arr.iter().map(|a| a.state.live[i].p_cap()).sum::<f64>() / k;
        stacks.push(wfd_model::api::StackStat {
            status: *s,
            mean,
            p_any,
            p_cap,
        });
    }
    let distinct = arr
        .iter()
        .map(|a| {
            wfd_model::StatusType::ALL
                .iter()
                .filter(|s| **s != wfd_model::StatusType::LIF)
                .map(|s| {
                    if a.state.live[s.index()].n_ext >= 1 {
                        1.0
                    } else if *s == wfd_model::StatusType::KND {
                        1.0 - (1.0 - a.state.presence(*s))
                            * (1.0 - a.state.presence(wfd_model::StatusType::LIF))
                    } else {
                        a.state.presence(*s)
                    }
                })
                .sum::<f64>()
        })
        .sum::<f64>()
        / k;
    let mut tw = 0.0;
    let mut tiers = [0.0; wfd_model::N_TIER_BINS];
    for e in &unit_events {
        tw += e.tier_w;
        for (a, b) in tiers.iter_mut().zip(e.tiers) {
            *a += b;
        }
    }
    let sustained_bypass = bypass_part(&st.sustained, p.cs.enemy.shield_bypass);
    Some(SteadyMetrics {
        sustained_bypass,
        burst: st.burst.dps,
        sustained: st.sustained.dps,
        per_shot,
        per_mag,
        hit_infight,
        stacks,
        distinct,
        tiers: crate::ev::series::crit_tiers(&tiers, tw),
    })
}

/// The bypass-type part (B_SH) of a steady view's DPS (08 E-8.21 d_BP): its direct DPS (children's included) in the
/// proportions of its events' direct types, the DoT of the statuses whose tick type is in B_SH, the Heat term when
/// Heat is in B_SH.
fn bypass_part(v: &crate::ev::steady::SteadyView, bypass: wfd_model::DamageTypeSet) -> f64 {
    let mut types = [0.0; wfd_model::N_DT];
    for e in &v.events {
        for (a, b) in types.iter_mut().zip(e.per_type) {
            *a += b;
        }
    }
    let total: f64 = types.iter().sum();
    let share = if total > 0.0 {
        bypass.iter_types().map(|t| types[t.index()]).sum::<f64>() / total
    } else {
        0.0
    };
    let dot: f64 = wfd_model::StatusType::ALL
        .iter()
        .filter(|s| {
            **s != wfd_model::StatusType::HEA && bypass.has(crate::ev::kernel::tick_type(**s))
        })
        .map(|s| v.dps_dot[s.index()])
        .sum();
    let heat = if bypass.has(wfd_model::DamageType::HEA) {
        v.h
    } else {
        0.0
    };
    let direct = v.dps - v.dps_dot.iter().sum::<f64>() - v.h;
    share * direct.max(0.0) + dot + heat
}

/// The `ViewEv` of one view from the window walk and the steady metrics.
fn view_ev(
    engine: &Engine,
    cs: &CompiledScenario,
    preps: &[UnitPrep],
    win: &crate::ev::window_exact::WindowOut,
    steady: Option<&SteadyMetrics>,
    view: View,
) -> wfd_model::api::ViewEv {
    use std::collections::BTreeMap;
    let t_win = cs.window;
    let inv = if t_win > 0.0 { 1.0 / t_win } else { 0.0 };
    let mut per_type = BTreeMap::new();
    for t in wfd_model::DamageType::ALL {
        let x = win.per_type[t.index()];
        if x != 0.0 {
            per_type.insert(*t, x * inv);
        }
    }
    let mut per_source: Vec<wfd_model::api::SourceDps> = Vec::new();
    for (a, s, v) in &win.per_source {
        let id = source_id(engine, cs, preps, *a, *s);
        match per_source.iter_mut().find(|x| x.source == id) {
            Some(x) => x.dps += v * inv,
            None => per_source.push(wfd_model::api::SourceDps {
                source: id,
                dps: v * inv,
            }),
        }
    }
    let uptime = win
        .uptime
        .iter()
        .map(|(s, u, m)| wfd_model::api::StatusSeries {
            status: *s,
            uptime: u.clone(),
            mean_stacks: m.clone(),
        })
        .collect();
    let first = preps.first();
    // 08 E-8.23: a T-22-off group's output is the sum over its members' units.
    let hit_fresh: f64 = preps.iter().map(|p| hit_fresh_unit(p, view)).sum();
    let (ammo, gauge) = match first {
        Some(p) => {
            let pos = p.attacks.iter().position(|a| a.member).unwrap_or(0);
            let ammo = p.firing.iter().find(|f| f.pos == pos).map_or(0.0, |f| {
                crate::ev::hit::ammo_window(&f.sched, p.attacks[pos].attack, t_win)
            });
            (ammo, p.attacks[pos].ra.firing.gauge_gated)
        }
        None => (0.0, false),
    };
    wfd_model::api::ViewEv {
        dps_burst: steady.map(|s| s.burst),
        dps_sustained: steady.map(|s| s.sustained),
        dps_window: win.dps_window,
        per_shot: steady.map(|s| s.per_shot),
        per_magazine: steady.and_then(|s| s.per_mag),
        per_type,
        per_source,
        stacks: steady.map(|s| s.stacks.clone()).unwrap_or_default(),
        distinct_mean: steady.map_or(0.0, |s| s.distinct),
        crit_tiers: win.crit_tiers,
        crit_tiers_steady: steady.map(|s| s.tiers),
        series: win.series.clone(),
        uptime,
        pending_dot: win.pending,
        ttk: None,
        hit_fresh,
        form_duration_s: None,
        per_use: gauge.then_some(hit_fresh),
        hit_infight: steady.and_then(|s| s.hit_infight),
        ammo_window: ammo,
    }
}

/// `hit_fresh[v]` of a prepared unit (08 §10): the first shot of its first member on the fresh target with its
/// zero-delay member children and the credited DoT of their procs (`ev::hit::hit_fresh_unit`), plus the Heat pulses
/// of its procs alone (E-8.8 on that one event).
pub fn hit_fresh_unit(p: &UnitPrep, view: View) -> f64 {
    let Some(pos) = p.attacks.iter().position(|a| a.member) else {
        return 0.0;
    };
    let Some(f) = p.firing.iter().position(|x| x.pos == pos) else {
        return hit_fresh_children(p, view);
    };
    let fp = &p.firing[f];
    let Some(shot) = fp.sched.shots.first() else {
        return 0.0;
    };
    let cx = p.cx(pos);
    let ua = &p.attacks[pos];
    let links = p.zero_delay_links(f, 0);
    let ctxs: SmallVec<[EvalCtx; 2]> = links.iter().map(|l| p.cx(fp.link_pos[*l])).collect();
    let units: SmallVec<[crate::ev::kernel::ChildUnit; 2]> = links
        .iter()
        .zip(&ctxs)
        .map(|(l, ccx)| crate::ev::kernel::ChildUnit {
            cx: *ccx,
            ra: &p.attacks[fp.link_pos[*l]].ra,
            mechs: &p.attacks[fp.link_pos[*l]].mechs,
            n: p.child_n(f, shot, *l, view),
        })
        .collect();
    let mut shot0 = *shot;
    shot0.hit = 0.0;
    shot0.fire = 0.0;
    let h = crate::ev::hit::hit_fresh_unit(&cx, &ua.ra, &ua.mechs, &units, &shot0, view);
    let mut v = h.value;
    if h.heat_pending {
        v += crate::ev::window_exact::fresh_heat(&cx, ua, &units, &shot0, view);
    }
    v
}

/// `hit_fresh[v]` of a child-only unit (T-22 off, 08 §9: "a child is never evaluated without its parent's schedule"):
/// the child instances of the root's first shot, each child time an event on the fresh target (`ev::kernel::child_event`,
/// the instances of the unit's own attacks only, 08 §4.1), plus the credited DoT and Heat of their procs alone.
fn hit_fresh_children(p: &UnitPrep, view: View) -> f64 {
    let Some(fp) = p.firing.first() else {
        return 0.0;
    };
    let Some(s0) = fp.sched.shots.first() else {
        return 0.0;
    };
    let mut v = 0.0;
    for (l, _, n) in p.child_slots(0, 0, view) {
        let cp = fp.link_pos[l];
        let ua = &p.attacks[cp];
        let cx = p.cx(cp);
        let shot = ShotRec {
            attack: ua.attack,
            hit: 0.0,
            fire: 0.0,
            pellets: 1.0,
            ..*s0
        };
        let fresh = crate::ev::kernel::EvState::fresh(&ua.ra, view);
        let ev = crate::ev::kernel::child_event(&cx, &ua.mechs, &ua.ra, &shot, &fresh, view, n);
        let h = crate::ev::hit::hit_fresh_event(&cx, &ua.ra, &ev, view);
        v += h.value;
        if h.heat_pending {
            v += crate::ev::window_exact::fresh_heat_event(&cx, &ua.ra, &ev, view);
        }
    }
    v
}

/// The source id of a breakdown entry (08 §8.2; as `mc::passes::source_id`).
fn source_id(
    engine: &Engine,
    cs: &CompiledScenario,
    preps: &[UnitPrep],
    attack: AttackIdx,
    s: crate::outputs::SourceKind,
) -> Box<str> {
    use crate::outputs::SourceKind as K;
    match s {
        K::Direct(t) => format!("direct.{t}").into(),
        K::Dot(st) => format!("dot.{st}").into(),
        K::Heat => "heat".into(),
        K::Blast => "blast".into(),
        K::Duplicate => "duplicate".into(),
        K::MagneticBreak => "magnetic_break".into(),
        K::Child(a) => {
            let slug = cs
                .weapon
                .weapon
                .attacks
                .get(a.idx())
                .map_or_else(|| a.0.to_string(), |x| x.key.slug.to_string());
            format!("child.{slug}").into()
        }
        K::ExtraHit(i) | K::FlatOnProc(i) => {
            let key = preps
                .iter()
                .flat_map(|p| p.attacks.iter())
                .find(|a| a.attack == attack)
                .and_then(|a| a.mech.insts.get(usize::from(i)))
                .map(|m| crate::mechanics::effect_key(engine.bundle(), cs, m.source));
            match key {
                Some(k) => format!("xh.{}", k.as_str()).into(),
                None => format!("xh.{i}").into(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ev::kernel::tests::{Fixture, close};
    use crate::ev::opt_kernel::{Fidelity, Workspace};

    fn ev_of(f: &Fixture, views: &[View]) -> wfd_model::api::EvOut {
        let engine = Engine::new(f.gd.bundle());
        let unit = EvalUnit {
            attacks: smallvec::smallvec![f.cb.attacks[0]],
            combined: false,
        };
        let req = crate::ev::EvRequest {
            build: &f.cb,
            fidelity: Fidelity::WindowExact,
            views,
            series_bin_s: 1.0,
            breakdown: true,
        };
        let mut ws = Workspace::new();
        let out = engine.ev(&f.cs, &unit, &req, &mut ws);
        assert!(ws.check().is_ok());
        out
    }

    #[test]
    fn tv_08_20_braton_prime_window() {
        // The Braton Prime build of 00 §3.8, Lancer level 100 SP, body hits, t_win 20 (225 shots, two reloads):
        // dps_window[armor] 22,443.1508993, [health] 31,805.8211013; direct 21,239.2716649 and 30,601.9418669; Slash DoT
        // landed in the window 1,203.8792344 (per second).
        let f = Fixture::braton();
        assert!((f.cs.window - 20.0).abs() < 1e-12);
        let out = ev_of(&f, &[View::Armor, View::Health]);
        let armor = &out.views[0].1;
        let health = &out.views[1].1;
        let dot = |v: &wfd_model::api::ViewEv| -> f64 {
            v.per_source
                .iter()
                .filter(|s| s.source.starts_with("dot."))
                .map(|s| s.dps)
                .sum()
        };
        assert!(
            close(armor.dps_window, 22443.1508993, 1e-9),
            "{}",
            armor.dps_window
        );
        assert!(
            close(health.dps_window, 31805.8211013, 1e-9),
            "{}",
            health.dps_window
        );
        assert!(close(dot(armor), 1203.8792344, 1e-9), "{}", dot(armor));
        assert!(close(dot(health), 1203.8792344, 1e-9), "{}", dot(health));
        assert!(close(armor.dps_window - dot(armor), 21239.2716649, 1e-9));
        assert!(close(health.dps_window - dot(health), 30601.9418669, 1e-9));
    }

    #[test]
    fn engine_ev_reports_steady_and_window_metrics() {
        // TV-08-11 through Engine::ev: dps_burst[armor] 34,225.9046006, dps_sustained[armor] 23,299.1977560,
        // dmg_per_shot[armor] 2,232.9008743, dmg_per_mag[armor] 167,467.5655694.
        let f = Fixture::braton();
        let out = ev_of(&f, &[View::Armor]);
        let v = &out.views[0].1;
        assert!(
            close(v.dps_burst.unwrap(), 34225.9046006, 1e-9),
            "{:?}",
            v.dps_burst
        );
        assert!(
            close(v.dps_sustained.unwrap(), 23299.1977560, 1e-9),
            "{:?}",
            v.dps_sustained
        );
        assert!(
            close(v.per_shot.unwrap(), 2232.9008743, 1e-9),
            "{:?}",
            v.per_shot
        );
        assert!(
            close(v.per_magazine.unwrap(), 167467.5655694, 1e-9),
            "{:?}",
            v.per_magazine
        );
        assert_eq!(v.series.len(), 20);
        let sum: f64 = v.series.iter().sum::<f64>() / 20.0;
        assert!(close(sum, v.dps_window, 1e-12));
        assert!(v.pending_dot > 0.0);
        assert!(v.hit_fresh > 0.0 && v.hit_infight.is_some());
        assert!(close(v.ammo_window, 225.0, 1e-12), "{}", v.ammo_window);
        let tiers: f64 = v.crit_tiers.iter().sum();
        assert!(close(tiers, 1.0, 1e-12));
        assert!(!v.uptime.is_empty());
    }

    /// The first event of the Mecha Empowered scenario of `resolve::tests_l3` (Nikana Prime, a level-1 target, the
    /// Mecha buff) on the fixture bundle with the buff's effect changed by `f`, under T-02 `mode` and a user uptime u:
    /// its direct damage and the summed weapon-side base of its Slash DoT registrations.
    fn mecha_first_event(
        mode: &str,
        u: Option<f64>,
        f: impl FnOnce(&mut wfd_model::EffectDef),
    ) -> (f64, f64) {
        let gd = crate::resolve::tests::game_data();
        let mut b = gd.bundle().clone();
        let it = b
            .items
            .iter_mut()
            .find(|i| i.unique_name.as_str() == "wfd:buff/mecha_empowered")
            .expect("Mecha buff");
        f(&mut it.effects[0]);
        let input: wfd_model::CalcInput = serde_json::from_value(serde_json::json!({
            "v": 1,
            "build": { "weapon": 1400, "slots": [] },
            "scenario": {
                "enemy": { "enemy": 9001, "level": 1 },
                "buffs": [{ "buff": 3613 }],
                "conditions": { "mode": mode }
            }
        }))
        .expect("input");
        let (mut r, _) = gd.resolve(&input).expect("resolves");
        if let Some(u) = u {
            r.scenario.conditions.overrides.insert(
                wfd_model::EffectKey("wfd:buff/mecha_empowered#e0".into()),
                wfd_model::CondOverride::Uptime { u, stacks: None },
            );
        }
        let e = Engine::new(&b);
        let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
        let cb = e.compile_build(&cs, &r.build).expect("L2");
        // One shot record (the Nikana's melee schedule needs combo data the fixture lacks; the factors do not depend
        // on it).
        let mut ua = unit_attack(&e, &cs, &cb, cb.attacks[0], &cb.conditions);
        ua.member = true;
        let shot = crate::ev::kernel::tests::shot_at(ua.attack, 0, 0.0);
        let sched = crate::schedule::Schedule {
            shots: vec![shot],
            ..crate::schedule::Schedule::default()
        };
        let p = UnitPrep::assemble(e, &cs, &cb.conditions, vec![ua], vec![(0, sched)]);
        let mut ws = Workspace::new();
        let w = crate::ev::window_exact::window_exact(
            &p,
            &crate::ev::window_exact::WindowReq {
                view: View::Health,
                t_win: cs.window,
                bin_s: 1.0,
                keep: true,
            },
            &mut ws,
        );
        let ev = &w.events[0].ev;
        let dot: f64 = ev
            .dots
            .iter()
            .filter(|d| d.status == wfd_model::StatusType::SLA)
            .map(|d| d.base)
            .sum();
        (ev.direct, dot)
    }

    #[test]
    fn m_tick_and_a_class_u_switch_in_every_mode() {
        // 03 §9.4, ruling 2 on T15a and T16: M_tick(τ) of a `dot = "twice"` group multiplies the tick, the "+1"
        // included, in the state of the seed. A Slash registration's base is `n·X·(S·G + a)·M_tick`: from the plain event
        // (factor 1) and the T-02-governed Vauban form under all_max (v = 0.25 pinned on: G = M = 1.25, the second dip
        // the evaluators missed before the carrier) the seed part S_x and the "+1" part a_x follow; every other case is
        // then predicted. The class (u) buff's own uptime (`when = always`, u = 0.30, v = 1.50) is a switch in every
        // T-02 mode (08 E-8.9 step 4c, A-12; TV-08-33 (d)), split by the evaluator under all_max and none too: direct
        // 1.45 and seed × tick 0.3·2.5² + 0.7 = 2.575 on the seed part (linearized it would be 1.45² = 2.1025). The
        // Vauban form under simulated: 1.075 and 1.16875; under none 1 and 1 (TV-08-33 (f), TV-04-41).
        use wfd_model::{Cond, TargetPred, ValueExpr};
        let (d0, t0) = mecha_first_event("none", None, |e| e.value = ValueExpr::Const(0.0));
        assert!(
            d0 > 0.0 && t0 > 0.0,
            "the Nikana event has Slash DoT: {d0} {t0}"
        );
        let vauban = |e: &mut wfd_model::EffectDef| {
            e.value = ValueExpr::Const(0.25);
            e.when = Cond::Target(TargetPred::Incapacitated);
        };
        let (dv, tv) = mecha_first_event("all_max", Some(0.3), vauban);
        assert!(close(dv / d0, 1.25, 1e-9), "all_max direct {}", dv / d0);
        // tv = 1.5625·S_x + 1.25·a_x, t0 = S_x + a_x.
        let s_x = (tv - 1.25 * t0) / 0.3125;
        let a_x = t0 - s_x;
        assert!(s_x > 0.0 && a_x > 0.0, "{s_x} {a_x}");
        let mix = |p: f64, g: f64| p * (g * g * s_x + g * a_x) + (1.0 - p) * t0;
        for mode in ["all_max", "none", "simulated"] {
            let (d, t) = mecha_first_event(mode, Some(0.3), |e| e.when = Cond::Always);
            assert!(close(d / d0, 1.45, 1e-9), "{mode} direct {}", d / d0);
            assert!(
                close(t, mix(0.3, 2.5), 1e-9),
                "{mode} dot {t} {}",
                mix(0.3, 2.5)
            );
            // On the seed part the factor is the vector's 2.575.
            let seed_part = 0.3 * 2.5 * 2.5 + 0.7;
            assert!(close(seed_part, 2.575, 1e-15));
        }
        for (mode, direct, p) in [("simulated", 1.075, 0.3), ("none", 1.0, 0.0)] {
            let (d, t) = mecha_first_event(mode, Some(0.3), vauban);
            assert!(close(d / d0, direct, 1e-9), "{mode} direct {}", d / d0);
            assert!(close(t, mix(p, 1.25), 1e-9), "{mode} dot {t}");
        }
        assert!(close(0.3 * 1.25 * 1.25 + 0.7, 1.16875, 1e-15));
    }

    #[test]
    fn tv_00_01_step_10_state_b() {
        // 00 §3.8 step 10, state B (10 COR and 5 PUN on the Lancer at their caps, armor view): direct burst 32,219.10,
        // Slash DoT by Little's law 2,152.50, dps_burst 34,371.60, dps_sustained (× ρ) 23,879.07. Through the prepared
        // unit: the state held by T-43 external stacks (03 §6.3: own procs fill no slot of a capped status), so every
        // arrival of the steady period and every event of the window walk is state B.
        let f = Fixture::braton();
        let e = Engine::new(f.gd.bundle());
        let mut cs = f.cs.clone();
        cs.external[wfd_model::StatusType::COR.index()] = 10;
        cs.external[wfd_model::StatusType::PUN.index()] = 5;
        let p = UnitPrep::new(e, &cs, &f.cb, &[f.cb.attacks[0]]).expect("unit");
        let mut ws = Workspace::new();
        let m = steady_metrics(&p, View::Armor, &mut ws).expect("steady");
        assert!((m.burst - 34371.60).abs() < 5e-3, "{}", m.burst);
        assert!((m.sustained - 23879.07).abs() < 5e-3, "{}", m.sustained);
        // The window walk's first event at state B: E[damage per pellet] 1106.3037 (step 9), × EFR the direct burst.
        let w = crate::ev::window_exact::window_exact(
            &p,
            &crate::ev::window_exact::WindowReq {
                view: View::Armor,
                t_win: cs.window,
                bin_s: 1.0,
                keep: true,
            },
            &mut ws,
        );
        let direct = w.events[0].ev.direct * p.attacks[0].ra.firing.efr;
        assert!((direct - 32219.10).abs() < 5e-3, "{direct}");
        assert!((w.events[0].ev.direct / 1.9 - 1106.3037).abs() < 5e-5);
    }

    #[test]
    fn steady_with_zero_delay_children() {
        // R-T15a-12 (b), zero-delay part: a synthetic child (the attack itself, 1.5 instances per shot) on the root's
        // period: its instances follow the pellets (08 §4.2) and their Corrosive and Puncture procs join the status
        // timeline, so the parent's own steady direct DPS rises (it is not the parent alone), while the child unit's
        // steady DPS is reported apart: about 1.5/1.9 of the parent's per-pellet damage per shot.
        let f = Fixture::braton();
        let cx = f.cx();
        let e = Engine::new(f.gd.bundle());
        let x = f.cb.point();
        let src = crate::ev::steady::AttackSource {
            engine: &e,
            cs: &f.cs,
            x: &x,
            attack: f.cb.attacks[0],
        };
        let mut ws = Workspace::new();
        let plain =
            crate::ev::steady::steady_build(&cx, src, View::Armor, &mut ws).expect("steady");
        let mechs = f.mechs();
        let child = crate::ev::kernel::ChildUnit {
            cx,
            ra: &f.ra,
            mechs: &mechs,
            n: 1.5,
        };
        let with =
            crate::ev::steady::steady_build_children(&cx, src, View::Armor, &[child], &mut ws)
                .expect("steady");
        assert_eq!(with.burst.children.len(), 1);
        assert!(with.burst.dps_direct > plain.burst.dps_direct);
        let ratio = with.burst.children[0] / with.burst.dps;
        assert!(ratio > 0.6 && ratio < 1.0, "{ratio}");
        assert!(with.sustained.children[0] > 0.0);
        assert!(with.sustained.children[0] <= with.burst.children[0] + 1e-9);
    }

    /// The Braton family with a synthetic child: the attack itself as attack 9, one instance per shot `delay` s after
    /// each shot's hit (06 E-6.24, §9.3), the root a member or not (T-22 off: a child-only unit).
    fn family<'a>(f: &'a Fixture, e: Engine<'a>, delay: f64, root_member: bool) -> UnitPrep<'a> {
        let root = f.cb.attacks[0];
        let mut p = UnitPrep::new(e, &f.cs, &f.cb, &[root]).expect("unit");
        p.attacks[0].member = root_member;
        let ca = AttackIdx(9);
        let mut child = p.attacks[0].clone();
        child.attack = ca;
        child.ra.attack = ca;
        child.ra.roles = child.ra.roles.union(wfd_model::AttackRoles::CHILD);
        child.member = true;
        p.attacks.push(child);
        let link = ChildLink {
            attack: ca,
            root,
            per_projectile: false,
            split: 1.0,
            delay,
            ..ChildLink::default()
        };
        p.attacks[0].ra.firing.sched.children[0] = link;
        p.attacks[0].ra.firing.sched.n_children = 1;
        p.firing[0].link_pos = smallvec::smallvec![1];
        let hits: Vec<f64> = p.firing[0].sched.shots.iter().map(|s| s.hit).collect();
        std::sync::Arc::make_mut(&mut p.firing[0].sched).children = hits
            .iter()
            .enumerate()
            .map(|(i, h)| crate::schedule::ChildHits {
                parent: i as u32,
                attack: ca,
                count: 1.0,
                headshot_gate: false,
                stun_gate: false,
                times: smallvec::smallvec![h + delay],
            })
            .collect();
        p
    }

    #[test]
    fn delayed_children_in_the_steady_metrics() {
        // R-T15a-12 (b) (ruling 3 on T15a and T16): a delayed child (0.3 s) is in the steady period as an event of its
        // own at the parent's rate with its own arrival state; the combined unit's dps_burst holds it (about 1/1.9 of
        // the parent's per shot more), as the zero-delay child does (within 5 %: the arrival states differ a little).
        let f = Fixture::braton();
        let e = Engine::new(f.gd.bundle());
        let mut ws = Workspace::new();
        let root_only = UnitPrep::new(e, &f.cs, &f.cb, &[f.cb.attacks[0]]).expect("unit");
        let r = steady_metrics(&root_only, View::Armor, &mut ws).expect("root");
        let delayed =
            steady_metrics(&family(&f, e, 0.3, true), View::Armor, &mut ws).expect("delayed");
        let zero = steady_metrics(&family(&f, e, 0.0, true), View::Armor, &mut ws).expect("zero");
        assert!(
            delayed.burst > 1.3 * r.burst,
            "{} {}",
            delayed.burst,
            r.burst
        );
        assert!(delayed.sustained > 1.3 * r.sustained);
        assert!(
            (delayed.burst / zero.burst - 1.0).abs() < 0.05,
            "{} {}",
            delayed.burst,
            zero.burst
        );
        assert!(delayed.per_shot > r.per_shot);
        // The window walk holds the same family: the delayed events' damage is the child's (`child.9`).
        let w = crate::ev::window_exact::window_exact(
            &family(&f, e, 0.3, true),
            &crate::ev::window_exact::WindowReq {
                view: View::Armor,
                t_win: f.cs.window,
                bin_s: 1.0,
                keep: false,
            },
            &mut ws,
        );
        let child: f64 = w
            .per_source
            .iter()
            .filter(|(a, k, _)| {
                *a == AttackIdx(9) && matches!(k, crate::outputs::SourceKind::Child(_))
            })
            .map(|x| x.2)
            .sum();
        assert!(child > 0.0);
        assert!(ws.check().is_ok());
    }

    #[test]
    fn child_only_unit_has_its_own_steady_metrics() {
        // 08 E-8.14 child unit (T-22 off), §9: T_per and ρ of the parent's firing attack, D_per only the child's own
        // instances: steady DPS, per-shot damage and hit_fresh of the child alone, positive and below the combined
        // unit's; with zero-delay children too (the child events at the root's hit times).
        let f = Fixture::braton();
        let e = Engine::new(f.gd.bundle());
        let mut ws = Workspace::new();
        for delay in [0.0, 0.3] {
            let child = family(&f, e, delay, false);
            let c = steady_metrics(&child, View::Armor, &mut ws).expect("child unit");
            let both =
                steady_metrics(&family(&f, e, delay, true), View::Armor, &mut ws).expect("both");
            assert!(
                c.burst > 0.0 && c.burst < both.burst,
                "{delay}: {} {}",
                c.burst,
                both.burst
            );
            assert!(c.sustained > 0.0 && c.sustained <= c.burst + 1e-9);
            assert!(c.per_shot > 0.0 && c.hit_infight.is_some());
            assert!(!c.stacks.is_empty());
            assert!(hit_fresh_unit(&child, View::Armor) > 0.0);
        }
        assert!(ws.check().is_ok());
    }
}
