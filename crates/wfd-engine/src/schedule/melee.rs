//! Melee schedule generator (07 E-7.30) for one [`MeleePlan`] (07 §8.1): strikes from the resolved combo tables
//! (E-7.0b), timing from AS, W and T_sw (07 §5), the expected-path combo count c̄ with gains, expiry, Power Spike
//! decay, heavy spend and Initial Combo regeneration (07 §6), heavy hit lists H_j (E-7.40), 9-C spawned attacks,
//! Melee Duplicate and wave insertion order (07 §8.4), the records of 07 §8.2 and the steady quantities of E-7.37.
//! Owner: T08b.
//!
//! **Hit records.** One [`ShotRec`] per instance with its [`MeleeHit`]: light, slide, aerial and wall strikes of the
//! plan's attack; heavy strikes of the synthesized heavy (`HeavyDef.attack`, H_j); 9-C and wave instances of
//! `Ranged` entries and heavy triggers (`MeleeData.triggers`, after their parent, 07 §8.4); slam parts (`Slam`
//! entries: kind `SlamPart`, weight 0, no damage, gain or procs, 07 §7.1); slams, heavy slams, glaive throws,
//! Volatile explosions (weight p_vol) and detonations; `cycle` and `data` instances. Records are in time order
//! (instances of one time in emission order). `MeleeHit.m` is the combo multiplier the instance's damage takes (07
//! §7.4, EC-07-01): M_h on heavy strikes, heavy slams, glaive heavy detonations and `heavy_combo` 9-C instances of a
//! heavy, and 1 on every other instance (normal attacks are not multiplied); the Lifted duration of 03 §8.9 reads
//! M(c̄⁻) of `ShotRec.combo` (or `m` on heavies). `MeleeHit.heavy` is h on the strikes of heavy h and on the
//! instances it spawns, 0 elsewhere. Data attacks carry their `ForcedProcs` in `StatusResolved.forced`, so their
//! `MeleeHit.forced` holds only the stance entry's procs (gunblade shots and waves) or nothing.
//!
//! **Combo path.** The expected-path count c̄ (07 §6.9) starts at E-7.31's c(0); every gain enters with its
//! expectation `p_gain·(g + p_acc·[g > 0])` per gain event (per pellet for gunblade shots, whose pellet count is the
//! data multishot of the shot's attack: the schedule sees no other attack's resolution, so T-26 custom multishot does
//! not enter c̄); Relentless Combination events (E-7.13b) at the instance and at each Slash tick (`03` E-3.1: N_SLA
//! from the plan attack's SD, first tick 1 s after) with `π_i·p_RC·(1 + p_acc)·p_gain`, where π_i is the instance's
//! expected Slash procs from the plan attack's static terms (`StatusResolved.sc·w_SLA + forced_SLA` plus the
//! strike's forced Bleeds; combo-scaled status chance and the Slash-proc mechanics of 02 are not folded in, an
//! approximation of the EV path recorded in CONTRACTS.md T08b); external gains at `combo_gain_ext`. Expiry, Power
//! Spike steps and the end of a regeneration are applied in time order before a hit at the same grid time (CD-14).
//!
//! Not modelled here (CONTRACTS.md T08b): flight times at T-27 d > 0 (the schedule sees no distance; hit = fire),
//! timing buffs inside a phase (AS is constant over the run), Melee Duplicate copies and extra hits (derived by the
//! mechanics, 04 §6), Desert Wind's zero slam gain and the Hysteria opening heavy (no data field names them), and the
//! run-length `segments` (T08a's `segment::segments` fills them).

use std::collections::HashMap;

use wfd_model::{
    Attack, AttackIdx, AttackRoles, Bundle, Combo, ComboType, MeleeClass, MeleeTables,
    MeleeTriggerRow, MeleeTriggerSource, N_ST, StatusType, StrikeType, ThrowKind, TriggerCount,
    TriggerScaling,
};

use crate::StageCtx;
use crate::compile::CompiledScenario;
use crate::compile::melee::{MeleePlan, PlanKind};
use crate::error::EngineError;
use crate::resolve::ResolvedAttack;
use crate::resolve::melee::{
    MeleeResolved, attack_speed, combo_mult, combo_mult_bonus, expected_gain, strike_gain,
};
use crate::schedule::{
    CycleStats, MAX_SCHEDULE_EVENTS, MeleeHit, MeleeKind, Schedule, ShotFlags, ShotRec,
};
use crate::spec_constants::{
    ARITH_EPS, DOT_BASE_TICKS, MELEE_KEY_UNIT, MELEE_STEADY_MAX_CYCLES, MELEE_STEADY_MAX_TIME,
    TENNOKAI_CHANCE, TIME_GRID_PER_S,
};

/// Heavy and combo records of 07 §8.2.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeleeTrack {
    /// One record per heavy attack.
    pub heavies: Vec<HeavyRec>,
    /// Every expected-path change of the combo count.
    pub combo: Vec<ComboRec>,
}

/// A heavy attack (07 §8.2 `heavy` record); also written for heavy slams and glaive heavy detonations, which spend
/// the combo the same way (E-7.16), with `h` = 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeavyRec {
    /// Input time (s).
    pub input: f64,
    /// Execution time (s).
    pub exec: f64,
    /// Heavy index h ∈ {1, 2}; 0 for a heavy slam or a glaive detonation.
    pub h: u8,
    /// Tennokai heavy.
    pub tennokai: bool,
    /// c̄⁻ before the heavy.
    pub combo_before: f64,
    /// c̄⁺ after the heavy.
    pub combo_after: f64,
    /// M_h, the combo multiplier the heavy uses.
    pub m_h: f64,
}

/// One expected-path change of the combo count (07 §8.2 `combo` record).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComboRec {
    /// Time (s).
    pub t: f64,
    /// Kind of change.
    pub kind: ComboChange,
    /// c̄ after the change.
    pub combo: f64,
    /// M before the change.
    pub m_old: f64,
    /// M after the change.
    pub m_new: f64,
}

/// Kinds of combo changes (07 §8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComboChange {
    /// Gain from a hit.
    Gain,
    /// Timer expiry (E-7.14).
    Expiry,
    /// Power Spike decay step (E-7.14).
    Decay,
    /// Heavy spend (E-7.16).
    Spend,
    /// Initial Combo regeneration starts (E-7.15).
    RegenStart,
    /// Initial Combo regeneration ends.
    RegenEnd,
    /// Tier increase.
    Tier,
}

/// Hit records of one `glaive_cycle` cycle at most: the throw hit, the Volatile explosion and the detonation (E-7.36).
const THROW_CYCLE_RECORDS: u8 = 3;

/// The grid time τ̂ = round_half_even(τ·10^6) µs of every time test (CD-14, 08 E-8.0a).
fn grid(t: f64) -> i64 {
    if t.is_finite() {
        (t * TIME_GRID_PER_S).round_ties_even() as i64
    } else if t > 0.0 {
        i64::MAX
    } else {
        i64::MIN
    }
}

/// The later of two times on the grid (E-7.30 `full_regen` and `heavy_slam_loop` maxima).
fn grid_max(a: f64, b: f64) -> f64 {
    if grid(b) > grid(a) { b } else { a }
}

/// A count rounded to 1e-9 for the E-7.37 state key.
fn key_count(c: f64) -> i64 {
    (c / MELEE_KEY_UNIT).round() as i64
}

/// The E-7.37 state key: (c̄⁻, h, phase (u, e, regeneration deficit, timer remaining, pending RC events)).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct StateKey {
    c: i64,
    h: u8,
    u: u8,
    e: u8,
    deficit: Option<i64>,
    timer: Option<i64>,
    rc: Vec<(i64, i64)>,
}

/// Records of the E-7.37 periodic rule.
#[derive(Debug, Default)]
struct KeyRecorder {
    seen: HashMap<StateKey, f64>,
    cycles: u32,
    period: Option<(f64, f64)>,
}

/// The attacks a plan emits besides its own, found by role in the weapon's attack list.
#[derive(Debug, Clone, Copy, Default)]
struct Attacks {
    /// The attack of light, slide, aerial and wall strikes (the plan's own Normal Attack or its source).
    light: Option<AttackIdx>,
    /// The synthesized slide attack, when the weapon has one (slide strikes are its instances).
    slide: Option<AttackIdx>,
    slam: Option<AttackIdx>,
    heavy_slam: Option<AttackIdx>,
    throw_charged: Option<AttackIdx>,
    throw_quick: Option<AttackIdx>,
    det_charged: Option<AttackIdx>,
    det_quick: Option<AttackIdx>,
    bounce_charged: Option<AttackIdx>,
    bounce_quick: Option<AttackIdx>,
}

fn find_attacks(attacks: &[Attack], own: AttackIdx) -> Attacks {
    use wfd_model::Synthesized;
    let idx = |i: usize| u8::try_from(i).ok().map(AttackIdx);
    let find = |pred: &dyn Fn(&Attack) -> bool| -> Option<AttackIdx> {
        if attacks.get(own.idx()).is_some_and(pred) {
            return Some(own);
        }
        attacks.iter().position(pred).and_then(idx)
    };
    let r = |a: &Attack, yes: AttackRoles, no: AttackRoles| {
        a.roles.contains(yes) && !a.roles.intersects(no)
    };
    let own_atk = attacks.get(own.idx());
    let light = match own_atk.and_then(|a| a.synthesized.as_ref()) {
        Some(Synthesized::HeavyFrom { normal })
        | Some(Synthesized::SlideFrom { normal })
        | Some(Synthesized::LightWavesFrom { normal }) => Some(*normal),
        _ => find(&|a: &Attack| {
            a.synthesized.is_none()
                && a.parent.is_none()
                && r(a, AttackRoles::NORMAL, AttackRoles::empty())
        }),
    };
    let throw_charged = find(&|a: &Attack| {
        r(
            a,
            AttackRoles::THROWN | AttackRoles::CHARGED,
            AttackRoles::EXPLOSION,
        )
    });
    let throw_quick = find(&|a: &Attack| {
        r(
            a,
            AttackRoles::THROWN,
            AttackRoles::CHARGED | AttackRoles::EXPLOSION,
        )
    });
    // The explosions of a throw: its children (`Attack.parent`), the heavy one the recall detonation, the other the
    // Volatile bounce explosion; without a parent link, by roles.
    let explosion = |throw: Option<AttackIdx>, heavy: bool, charged: bool| -> Option<AttackIdx> {
        let is = |a: &Attack| {
            a.roles.contains(AttackRoles::EXPLOSION)
                && a.roles.contains(AttackRoles::HEAVY) == heavy
        };
        let child = throw.and_then(|t| {
            attacks
                .iter()
                .position(|a| a.parent == Some(t) && is(a))
                .and_then(idx)
        });
        child.or_else(|| {
            attacks
                .iter()
                .position(|a| {
                    is(a) && a.parent.is_none() && a.roles.contains(AttackRoles::CHARGED) == charged
                })
                .and_then(idx)
        })
    };
    Attacks {
        light: light.or(Some(own)),
        slide: find(&|a: &Attack| matches!(a.synthesized, Some(Synthesized::SlideFrom { .. }))),
        slam: find(&|a: &Attack| r(a, AttackRoles::SLAM, AttackRoles::HEAVY_SLAM)),
        heavy_slam: find(&|a: &Attack| r(a, AttackRoles::HEAVY_SLAM, AttackRoles::empty())),
        throw_charged,
        throw_quick,
        det_charged: explosion(throw_charged, true, true),
        det_quick: explosion(throw_quick, true, false),
        bounce_charged: explosion(throw_charged, false, true),
        bounce_quick: explosion(throw_quick, false, false),
    }
}

/// The light-type kind of a combo's strikes (07 §7.1).
fn light_kind(combo: ComboType) -> MeleeKind {
    match combo {
        ComboType::Slide => MeleeKind::Slide,
        ComboType::Aerial => MeleeKind::Aerial,
        ComboType::Wall => MeleeKind::Wall,
        _ => MeleeKind::Light,
    }
}

/// Forced procs per status of a proc list (07 §7.7).
fn forced_of(procs: &[StatusType]) -> [f64; N_ST] {
    let mut f = [0.0; N_ST];
    for p in procs {
        f[p.index()] += 1.0;
    }
    f
}

/// S^phys of a strike in `MeleeHit.s_phys` order (IMP, PUN, SLA) from `Strike.phys` (SLA, IMP, PUN).
fn s_phys_of(phys: &[f64; 3]) -> [f64; 3] {
    [phys[1], phys[2], phys[0]]
}

/// The phase of a light run: where it stops (E-7.30 `build_spend`, `tennokai`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stop {
    Never,
    AtMult(f64),
    Tennokai(u32),
}

/// What the generator reads of the plan's resolved attack (`ResolvedAttack`): the attack, its melee stats and the
/// static Slash terms of E-7.13b.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MeleeInputs {
    /// The plan's attack.
    pub(crate) attack: AttackIdx,
    /// Its melee stats.
    pub(crate) m: MeleeResolved,
    /// Expected Slash procs of an instance without forced stance procs: SC·w_SLA + φ_SLA of the attack.
    pub(crate) slash: f64,
    /// SD + SD_SLA of the attack (the Slash tick count of 03 E-3.1).
    pub(crate) slash_sd: f64,
}

impl MeleeInputs {
    /// The inputs of a resolved attack; `None` without melee stats.
    pub(crate) fn of(ra: &ResolvedAttack) -> Option<MeleeInputs> {
        let s = StatusType::SLA.index();
        let st = &ra.status;
        Some(MeleeInputs {
            attack: ra.attack,
            m: ra.melee?,
            slash: st.sc * st.w[s] + st.forced[s],
            slash_sd: st.sd + st.sd_type[s],
        })
    }
}

/// The E-7.30 generator state.
struct Gen<'a> {
    inp: MeleeInputs,
    m: MeleeResolved,
    plan: &'a MeleePlan,
    t: &'a MeleeTables<'a>,
    atk: Attacks,
    horizon: i64,
    // combo state (07 §6.1)
    c: f64,
    now: f64,
    timer: Option<f64>,
    regen: bool,
    rc: Vec<(f64, f64)>,
    // Tennokai (E-7.17) and Melee Animosity (07 §7.5)
    tk_count: u32,
    tk_window: Option<f64>,
    inputs_since_heavy: u32,
    input_counted: bool,
    h: u8,
    // output
    shots: Vec<ShotRec>,
    track: super::MeleeTrack,
    counters: Vec<u32>,
    keys: Option<KeyRecorder>,
}

impl<'a> Gen<'a> {
    fn new(inp: MeleeInputs, plan: &'a MeleePlan, t: &'a MeleeTables<'a>, horizon: f64) -> Self {
        let m = inp.m;
        // E-7.31: c(0) = IC, or max(IC, k_tier·(M_start − 1)) with T-09; the timer is not running.
        let ic = m.initial_combo;
        let c0 = match plan.m_start {
            Some(ms) => ic.max(m.k_tier * (ms - 1.0)),
            None => ic,
        };
        Gen {
            inp,
            m,
            plan,
            t,
            atk: find_attacks(t.attacks, inp.attack),
            horizon: grid(horizon),
            c: c0,
            now: 0.0,
            timer: None,
            regen: false,
            rc: Vec::new(),
            tk_count: 0,
            tk_window: None,
            inputs_since_heavy: 0,
            input_counted: false,
            h: 1,
            shots: Vec::new(),
            track: super::MeleeTrack::default(),
            counters: Vec::new(),
            keys: None,
        }
    }

    // ---- combo count (07 §6) ----

    fn mult(&self, c: f64) -> f64 {
        combo_mult(c, self.m.k_tier, self.m.m_cap)
    }

    fn mult_bonus(&self, c: f64) -> f64 {
        combo_mult_bonus(c, self.m.k_tier, self.m.m_cap, self.m.m_bcap)
    }

    /// M_b of the default row of E-7.18 at the current count: the ability combo (E-7.44), T-10, or M_b(c̄⁻).
    fn mb_default(&self) -> f64 {
        if let Some(mab) = self.m.m_ab {
            mab.min(self.m.m_bcap)
        } else if let Some(v) = self.plan.light_combo_fixed {
            v.min(self.m.m_bcap)
        } else {
            self.mult_bonus(self.c)
        }
    }

    /// D_cb is defined (E-7.12): gains happen and heavies start a timer.
    fn duration_defined(&self) -> bool {
        self.m.combo_dur > 0.0
    }

    fn record(&mut self, t: f64, kind: ComboChange, m_old: f64) {
        let m_new = self.mult(self.c);
        self.track.combo.push(ComboRec {
            t,
            kind,
            combo: self.c,
            m_old,
            m_new,
        });
    }

    /// Tier records of a linear rise of the count at `rate` from `t0` (07 §6.9).
    fn tiers_on_ramp(&mut self, t0: f64, c0: f64, c1: f64, rate: f64) {
        let (k, cap) = (self.m.k_tier, self.m.m_cap);
        let mut m = self.mult(c0);
        while m < cap {
            let bound = m * k;
            if bound > c1 || rate <= 0.0 {
                break;
            }
            let t = t0 + (bound - c0) / rate;
            self.track.combo.push(ComboRec {
                t,
                kind: ComboChange::Tier,
                combo: bound,
                m_old: m,
                m_new: m + 1.0,
            });
            m += 1.0;
        }
    }

    /// Regeneration (E-7.15) and external gains (E-7.13) from `now` to `to`.
    fn flow(&mut self, to: f64) {
        if to <= self.now {
            return;
        }
        let mut t0 = self.now;
        let ext = self.m.combo_gain_ext;
        let ic = self.m.initial_combo;
        if self.regen {
            if self.c < ic {
                let rate = self.m.ic_regen + ext;
                let t_end = t0 + (ic - self.c) / rate;
                if t_end <= to {
                    let c0 = self.c;
                    self.tiers_on_ramp(t0, c0, ic, rate);
                    self.c = ic;
                    self.regen = false;
                    self.record(t_end, ComboChange::RegenEnd, self.mult(c0));
                    t0 = t_end;
                } else {
                    let c0 = self.c;
                    let c1 = c0 + rate * (to - t0);
                    self.tiers_on_ramp(t0, c0, c1, rate);
                    self.c = c1;
                    self.now = to;
                    return;
                }
            } else {
                self.regen = false;
            }
        }
        if ext > 0.0 {
            let c0 = self.c;
            let c1 = c0 + ext * (to - t0);
            self.tiers_on_ramp(t0, c0, c1, ext);
            self.c = c1;
        }
        self.now = to;
    }

    /// One gain event of `amount` expected points at `t` (E-7.13, E-7.14: it refreshes the timer).
    fn gain(&mut self, t: f64, amount: f64) {
        if amount <= 0.0 || !self.duration_defined() {
            return;
        }
        let m_old = self.mult(self.c);
        self.c += amount;
        self.record(t, ComboChange::Gain, m_old);
        let m_new = self.mult(self.c);
        if m_new > m_old {
            self.track.combo.push(ComboRec {
                t,
                kind: ComboChange::Tier,
                combo: self.c,
                m_old,
                m_new,
            });
        }
        self.timer = self.m.combo_dur.is_finite().then_some(t + self.m.combo_dur);
    }

    /// Timer expiry at `t` (E-7.14): without Power Spike the count above IC drops to IC; with it, by δ_PS while above
    /// IC, the timer restarting; at or below IC nothing changes (a running regeneration continues, OQ-728).
    fn expire(&mut self, t: f64) {
        let ic = self.m.initial_combo;
        let m_old = self.mult(self.c);
        self.timer = None;
        if self.c <= ic {
            return;
        }
        if self.m.power_spike > 0.0 {
            self.c = (self.c - self.m.power_spike).max(ic);
            self.record(t, ComboChange::Decay, m_old);
            if self.c > ic {
                self.timer = Some(t + self.m.combo_dur);
            }
        } else {
            self.c = ic;
            self.record(t, ComboChange::Expiry, m_old);
        }
    }

    /// E-7.30 `advance(c̄, τ)`: expiries, Power Spike steps, Relentless Combination events, regeneration and
    /// external gains in time order up to τ (events at τ's grid time included, expiry first).
    fn advance(&mut self, to: f64) {
        let gt = grid(to);
        loop {
            let te = self.timer.filter(|x| grid(*x) <= gt);
            let tr = self.rc.first().map(|e| e.0).filter(|x| grid(*x) <= gt);
            match (te, tr) {
                (Some(x), r) if r.is_none_or(|r| grid(x) <= grid(r)) => {
                    self.flow(x.max(self.now));
                    self.expire(x);
                }
                (_, Some(r)) => {
                    let (when, amount) = self.rc.remove(0);
                    self.flow(r.max(self.now));
                    self.gain(when, amount);
                }
                _ => break,
            }
        }
        self.flow(to);
    }

    /// Queues the Relentless Combination events of an instance at `t` with π expected Slash procs (E-7.13b).
    fn queue_rc(&mut self, t: f64, pi: f64) {
        let m = &self.m;
        if m.p_rc <= 0.0 || pi <= 0.0 || !self.duration_defined() {
            return;
        }
        let per = pi * m.p_rc * (1.0 + m.p_acc) * m.p_gain;
        if per <= 0.0 {
            return;
        }
        let sd = self.inp.slash_sd;
        let ticks = (DOT_BASE_TICKS * (1.0 + sd) + ARITH_EPS).floor().max(0.0) as u32;
        // The application event (after the instance) and one per tick at τ + 1 + m (03 E-3.1, 03 §4.1 first tick
        // at 1 s, interval 1 s). An instance later than the cursor (a heavy's later strikes) queues its application.
        if grid(t) <= grid(self.now) {
            self.gain(t, per);
        } else {
            self.push_rc(t, per);
        }
        for k in 0..ticks {
            self.push_rc(t + 1.0 + f64::from(k), per);
        }
    }

    /// A pending Relentless Combination event, in time order (events of one grid time in insertion order).
    fn push_rc(&mut self, when: f64, per: f64) {
        let pos = self.rc.partition_point(|e| grid(e.0) <= grid(when));
        self.rc.insert(pos, (when, per));
    }

    /// π_i of E-7.13b from the plan attack's static status terms and the strike's forced Slash procs.
    fn slash_procs(&self, forced: &[f64; N_ST]) -> f64 {
        self.inp.slash + forced[StatusType::SLA.index()]
    }

    // ---- Tennokai (E-7.17) ----

    /// A qualifying event at `t`: every n_tk-th one opens a window.
    fn tk_event(&mut self, t: f64) {
        let n = self.m.tennokai_every;
        if n == 0 {
            return;
        }
        self.tk_count += 1;
        if self.tk_count >= n {
            self.tk_count = 0;
            self.tk_window = Some(t);
        }
    }

    /// Whether a heavy executed at `exec` uses the open window (τ_ex ≤ t_event + T_tk on the grid).
    fn in_window(&self, exec: f64) -> bool {
        self.tk_window
            .is_some_and(|te| grid(exec) <= grid(te + self.m.tennokai_window))
    }

    // ---- E-7.37 keys ----

    /// Records the state key at τ; `true` when the run must stop (a repeated key or the cycle bound).
    fn key(&mut self, tau: f64) -> bool {
        let Some(rec) = self.keys.as_mut() else {
            return false;
        };
        let deficit = (self.regen && self.c < self.m.initial_combo)
            .then(|| key_count(self.m.initial_combo - self.c));
        let timer = self.timer.map(|x| grid(x) - grid(tau));
        let rc = self
            .rc
            .iter()
            .map(|(w, a)| (grid(*w) - grid(tau), key_count(*a)))
            .collect();
        let k = StateKey {
            c: key_count(self.c),
            h: self.h,
            u: 0,
            e: 0,
            deficit,
            timer,
            rc,
        };
        if let Some(first) = rec.seen.get(&k) {
            rec.period = Some((*first, tau));
            return true;
        }
        rec.seen.insert(k, tau);
        rec.cycles += 1;
        rec.cycles > MELEE_STEADY_MAX_CYCLES
    }

    // ---- emission ----

    fn past_horizon(&self, t: f64) -> bool {
        grid(t) > self.horizon
    }

    #[allow(clippy::too_many_arguments)]
    fn emit(
        &mut self,
        attack: AttackIdx,
        input_t: f64,
        t: f64,
        flags: ShotFlags,
        strike_mult: f64,
        weight: f64,
        hit: MeleeHit,
    ) {
        let a = attack.idx();
        if self.counters.len() <= a {
            self.counters.resize(a + 1, 0);
        }
        let index = self.counters[a];
        self.counters[a] += 1;
        self.shots.push(ShotRec {
            attack,
            index,
            cycle_start: input_t,
            fire: t,
            hit: t,
            mag: 0,
            mag_index: 0,
            ammo_before: 0.0,
            ammo_after: 0.0,
            cost: 0.0,
            flags: flags.union(ShotFlags::MELEE_HIT),
            burst: 0,
            burst_pos: 0,
            spool_index: 0,
            rate: 0.0,
            pellets: 1.0,
            peacemaker_burst: 0,
            ramp: 1.0,
            strike_mult,
            combo: self.c,
            weight,
            melee: Some(hit),
        });
    }

    fn hit(&self, kind: MeleeKind) -> MeleeHit {
        MeleeHit {
            kind,
            input: 0,
            strike: 0,
            s_phys: [0.0; 3],
            forced: [0.0; N_ST],
            r_in: 1.0,
            heavy: 0,
            m: 1.0,
            m_b: self.mb_default(),
            gain: 0.0,
            gain_extra: 0.0,
            n_anim: self.n_anim(),
            n_thr: 0,
            gunblade_pellets: false,
        }
    }

    fn n_anim(&self) -> u8 {
        u8::try_from(self.inputs_since_heavy.min(10)).unwrap_or(10)
    }

    /// Applies the expected gain of an instance with base points `g` per gain event over `events` events (pellets),
    /// sets its `gain` and `gain_extra`, and queues its Relentless Combination events.
    fn apply_gain(&mut self, t: f64, g: f64, events: f64, forced: [f64; N_ST]) -> (f64, f64) {
        let (p_acc, p_gain) = (self.m.p_acc, self.m.p_gain);
        let e = if self.duration_defined() {
            events * expected_gain(g, p_acc, p_gain)
        } else {
            0.0
        };
        self.gain(t, e);
        let pi = self.slash_procs(&forced);
        let before = self.c;
        self.queue_rc(t, pi);
        let rc_now = self.c - before;
        (g, e + rc_now - g * events)
    }

    /// The 9-C rows of the weapon matching a trigger.
    fn rows(&self, pred: impl Fn(&MeleeTriggerSource) -> bool) -> Vec<&'a MeleeTriggerRow> {
        let t: &'a MeleeTables<'a> = self.t;
        t.data
            .map(|d| d.triggers.iter().filter(|r| pred(&r.trigger)).collect())
            .unwrap_or_default()
    }

    fn row_count(row: &MeleeTriggerRow) -> u32 {
        match row.count {
            TriggerCount::Fixed(n) => u32::from(n),
            TriggerCount::Hits | TriggerCount::Multishot => 1,
        }
    }

    fn is_gunblade_row(&self, row: &MeleeTriggerRow) -> bool {
        row.scaling == TriggerScaling::Scaled
            && self.t.data.is_some_and(|d| d.class == MeleeClass::Gunblade)
    }

    fn data_multishot(&self, a: AttackIdx) -> f64 {
        self.t
            .attacks
            .get(a.idx())
            .map_or(1.0, |x| x.multishot.max(0.0))
    }

    /// r_in of a wave or 9-C instance: 1 when a 04 catalogue row resolves to its attack (E-7.21, E-7.43), else the
    /// input's.
    fn spawn_r_in(&self, a: AttackIdx, row: &MeleeTriggerRow, input_r: f64) -> f64 {
        let has_row = self
            .t
            .attacks
            .get(a.idx())
            .is_some_and(|x| x.co.row.is_some());
        if row.scaling == TriggerScaling::Wave && has_row {
            1.0
        } else {
            input_r
        }
    }

    /// Emits the instances of a light-phase strike (07 §7.1, §8.4); returns its Tennokai qualifying events.
    #[allow(clippy::too_many_arguments)]
    fn emit_strike(
        &mut self,
        combo: &'a Combo,
        e: usize,
        t: f64,
        input_t: f64,
        input_start: bool,
    ) -> u32 {
        let s = &combo.strikes[e];
        let kind = light_kind(combo.kind);
        let start = if input_start {
            ShotFlags::INPUT_START
        } else {
            ShotFlags::default()
        };
        let r_in = self.t.co_ratio(combo.kind, s.input);
        let light_attack = if kind == MeleeKind::Slide {
            self.atk.slide.or(self.atk.light)
        } else {
            self.atk.light
        };
        let Some(light_attack) = light_attack else {
            return 0;
        };
        let mut events = 0;
        let base_hit = |g: &Self| {
            let mut h = g.hit(kind);
            h.input = s.input;
            h.strike = u8::try_from(e).unwrap_or(u8::MAX);
            h.r_in = r_in;
            h
        };
        match s.ty {
            StrikeType::Slam => {
                // A slam part: no single-target damage, gain or procs; it keeps its strike slot (07 §7.1, OQ-710).
                let mut h = base_hit(self);
                h.kind = MeleeKind::SlamPart;
                self.emit(light_attack, input_t, t, start, s.mult, 0.0, h);
                let n = self.shots.len() - 1;
                self.shots[n].flags = ShotFlags(self.shots[n].flags.0 & !ShotFlags::MELEE_HIT.0);
            }
            StrikeType::Ranged => {
                let combo_kind = combo.kind;
                let rows = self.rows(|tr| match tr {
                    MeleeTriggerSource::ComboRanged { combo, input } => {
                        *combo == combo_kind && input.is_none_or(|u| u == s.input)
                    }
                    MeleeTriggerSource::Slide => combo_kind == ComboType::Slide,
                    MeleeTriggerSource::Heavy { .. } => false,
                });
                let mut first = true;
                let mut gained = false;
                for row in rows {
                    let Some(a) = row.attack_idx else {
                        continue;
                    };
                    let gunblade = self.is_gunblade_row(row);
                    let wave = row.scaling == TriggerScaling::Wave;
                    let sm = match row.scaling {
                        TriggerScaling::AsData => 1.0,
                        TriggerScaling::Scaled | TriggerScaling::Wave => s.mult,
                    };
                    for _ in 0..Self::row_count(row) {
                        let mut h = base_hit(self);
                        h.kind = MeleeKind::Ranged;
                        h.r_in = self.spawn_r_in(a, row, r_in);
                        if gunblade || wave {
                            h.s_phys = s_phys_of(&s.phys);
                            h.forced = forced_of(&s.procs);
                        }
                        h.gunblade_pellets = gunblade;
                        let flags = if first { start } else { ShotFlags::default() }
                            .union(ShotFlags::STEALTH_OK);
                        let forced = h.forced;
                        self.emit(a, input_t, t, flags, sm, 1.0, h);
                        let n = self.shots.len() - 1;
                        // E-7.13: 1 per pellet for a gunblade shot; the entry's stance gain once per strike else.
                        let (g, events_n) = if gunblade {
                            (1.0, self.data_multishot(a))
                        } else if !gained {
                            (strike_gain(s.mult), 1.0)
                        } else {
                            (0.0, 1.0)
                        };
                        gained = true;
                        let (g, extra) = self.apply_gain(t, g, events_n, forced);
                        if let Some(mh) = self.shots[n].melee.as_mut() {
                            mh.gain = g;
                            mh.gain_extra = extra;
                        }
                        // E-7.17: every gunblade shot and every wave counts; other projectiles count with the input.
                        if gunblade || wave {
                            events += 1;
                        } else if !self.input_counted {
                            self.input_counted = true;
                            events += 1;
                        }
                        first = false;
                    }
                }
            }
            _ => {
                let mut h = base_hit(self);
                h.s_phys = s_phys_of(&s.phys);
                h.forced = forced_of(&s.procs);
                let mut flags = start
                    .union(ShotFlags::STEALTH_OK)
                    .union(ShotFlags::MELEE_CONTACT);
                if kind == MeleeKind::Slide {
                    flags = flags.union(ShotFlags::SLIDE);
                }
                let forced = h.forced;
                self.emit(light_attack, input_t, t, flags, s.mult, 1.0, h);
                let n = self.shots.len() - 1;
                let (g, extra) = self.apply_gain(t, strike_gain(s.mult), 1.0, forced);
                if let Some(mh) = self.shots[n].melee.as_mut() {
                    mh.gain = g;
                    mh.gain_extra = extra;
                }
                if !self.input_counted {
                    self.input_counted = true;
                    events += 1;
                }
                // Slide-trigger waves on direct slide strikes (E-7.43: one wave per slide strike, its Dmg).
                if kind == MeleeKind::Slide {
                    let rows = self.rows(|tr| matches!(tr, MeleeTriggerSource::Slide));
                    for row in rows
                        .into_iter()
                        .filter(|r| r.scaling == TriggerScaling::Wave)
                    {
                        let Some(a) = row.attack_idx else {
                            continue;
                        };
                        for _ in 0..Self::row_count(row) {
                            let mut h = base_hit(self);
                            h.kind = MeleeKind::Ranged;
                            h.r_in = self.spawn_r_in(a, row, r_in);
                            h.s_phys = s_phys_of(&s.phys);
                            self.emit(a, input_t, t, ShotFlags::STEALTH_OK, s.mult, 1.0, h);
                            let n = self.shots.len() - 1;
                            let (g, extra) =
                                self.apply_gain(t, strike_gain(s.mult), 1.0, [0.0; N_ST]);
                            if let Some(mh) = self.shots[n].melee.as_mut() {
                                mh.gain = g;
                                mh.gain_extra = extra;
                            }
                            events += 1;
                        }
                    }
                }
            }
        }
        events
    }

    /// The light combo of the plan with its D_K (E-7.3), when E-7.0b gives one.
    fn light_combo(&self) -> Option<(&'a Combo, f64)> {
        let t: &'a MeleeTables<'a> = self.t;
        let c = t.combo(self.plan.combo)?;
        let d = t.duration(self.plan.combo)?;
        (!c.strikes.is_empty() && d.secs > 0.0).then_some((c, d.secs))
    }

    /// E-7.30 LIGHT PHASE from `t0`; returns the next strike slot when the phase stops, `None` at the end of the run.
    fn light_phase(&mut self, t0: f64, stop: Stop) -> Option<f64> {
        let Some((combo, dk)) = self.light_combo() else {
            // No light combo (E-7.0b): the plan runs as `cycle_loop` (07 §8.1).
            self.cycle_loop(t0);
            return None;
        };
        let n = combo.strikes.len();
        let mut tau = t0;
        let mut k: usize = 0;
        let mut phase_events: u32 = 0;
        let mut stop_input: Option<u8> = None;
        let mut input_t = t0;
        let record_loops = !matches!(self.plan.kind, PlanKind::BuildSpend | PlanKind::Tennokai);
        loop {
            if self.past_horizon(tau) {
                return None;
            }
            let e = k % n;
            let s = &combo.strikes[e];
            self.advance(tau);
            if e == 0 && record_loops && self.key(tau) {
                return None;
            }
            let input_start = e == 0 || combo.strikes[e - 1].input != s.input;
            if input_start {
                self.inputs_since_heavy += 1;
                self.input_counted = false;
                input_t = tau;
            }
            let ev = self.emit_strike(combo, e, tau, input_t, input_start);
            for _ in 0..ev {
                self.tk_event(tau);
                phase_events += 1;
                if matches!(stop, Stop::Tennokai(nt) if phase_events == nt) {
                    stop_input = Some(s.input);
                }
            }
            let next = tau + dk / (self.m.attack_speed * n as f64);
            let input_ends = e + 1 == n || combo.strikes[e + 1].input != s.input;
            match stop {
                Stop::AtMult(mt) if self.mult(self.c) >= mt => return Some(next),
                Stop::Tennokai(_) if stop_input.is_some() && input_ends => return Some(next),
                _ => {}
            }
            tau = next;
            k += 1;
        }
    }

    /// E-7.30 HEAVY STEP at input time `tau_in`; returns τ_next, `None` at the end of the run.
    fn heavy(&mut self, tau_in: f64) -> Option<f64> {
        let t: &'a MeleeTables<'a> = self.t;
        let hd = t.heavy?;
        let tk = self.in_window(tau_in + self.m.wind_up_tk);
        let wu = if tk {
            self.m.wind_up_tk
        } else {
            self.m.wind_up
        };
        let tau_ex = tau_in + wu;
        if self.past_horizon(tau_ex) {
            return None;
        }
        self.advance(tau_in);
        // The timer does not run during the wind-up (E-7.14).
        if let Some(x) = self.timer {
            self.timer = Some(x + wu);
        }
        self.advance(tau_ex);
        if self.key(tau_ex) {
            return None;
        }
        let c_minus = self.c;
        let m_h = self.mult(c_minus);
        let m_b = self.mult_bonus(c_minus);
        let n_anim = self.n_anim();
        let h = self.h;
        let list = if hd.hits[usize::from(h - 1)].is_empty() {
            &hd.hits[0]
        } else {
            &hd.hits[usize::from(h - 1)]
        };
        let swing = self.m.swing / self.m.attack_speed;
        let n_h = list.len().max(1) as f64;
        let r_in = t.co_ratio(ComboType::Heavy, h - 1);
        let tk_flag = if tk {
            ShotFlags::TENNOKAI
        } else {
            ShotFlags::default()
        };
        let heavy_rows = self.rows(|tr| match tr {
            MeleeTriggerSource::Heavy { h: hh } => hh.is_none_or(|x| x == h),
            _ => false,
        });
        let base = |g: &Self, kind: MeleeKind| {
            let mut x = g.hit(kind);
            x.input = h - 1;
            x.heavy = h;
            x.m_b = m_b;
            x.n_anim = n_anim;
            x.r_in = r_in;
            x
        };
        let mut unspawned: Vec<&MeleeTriggerRow> = heavy_rows
            .iter()
            .copied()
            .filter(|r| {
                !list
                    .iter()
                    .any(|s| s.spawns.is_some() && s.spawns == r.attack_idx)
            })
            .collect();
        let mut rc_after: Vec<(f64, f64)> = Vec::new();
        for (j, hs) in list.iter().enumerate() {
            let tj = tau_ex + j as f64 * swing / n_h;
            let start = if j == 0 {
                ShotFlags::INPUT_START
            } else {
                ShotFlags::default()
            };
            if let Some(a) = hs.spawns {
                // A Ranged heavy entry: its 9-C attack instead of a strike (E-7.40 rule 1, 07 §9.7).
                let row = heavy_rows.iter().copied().find(|r| r.attack_idx == Some(a));
                self.emit_heavy_spawn(
                    a,
                    row,
                    hs.mult,
                    &hs.procs,
                    tau_in,
                    tj,
                    start.union(tk_flag),
                    &base,
                );
            } else {
                let mut x = base(self, MeleeKind::Heavy);
                x.strike = u8::try_from(j).unwrap_or(u8::MAX);
                x.forced = forced_of(&hs.procs);
                x.m = m_h;
                let flags = start
                    .union(tk_flag)
                    .union(ShotFlags::HEAVY)
                    .union(ShotFlags::STEALTH_OK)
                    .union(ShotFlags::MELEE_CONTACT);
                self.emit(hd.attack, tau_in, tj, flags, hs.mult, 1.0, x);
                // The strike's Slash procs apply after the execution's spend (E-7.16 at τ_ex, then the hit).
                rc_after.push((tj, self.slash_procs(&x.forced)));
            }
            if j == 0 {
                // Heavy-trigger rows no strike spawns (exalted heavy waves): after the first strike (07 §8.4).
                for row in std::mem::take(&mut unspawned) {
                    if let Some(a) = row.attack_idx {
                        self.emit_heavy_spawn(
                            a,
                            Some(row),
                            hs.mult,
                            &[],
                            tau_in,
                            tj,
                            tk_flag,
                            &base,
                        );
                    }
                }
            }
        }
        // E-7.16: spend (none for a Tennokai heavy), timer, regeneration.
        let c_plus = if tk {
            c_minus
        } else {
            self.m.heavy_eff * c_minus
        };
        self.spend(tau_ex, c_plus);
        for (tj, pi) in rc_after {
            self.queue_rc(tj, pi);
        }
        self.track.heavies.push(super::HeavyRec {
            input: tau_in,
            exec: tau_ex,
            h,
            tennokai: tk,
            combo_before: c_minus,
            combo_after: c_plus,
            m_h,
        });
        if tk {
            self.tk_window = None;
        }
        self.h = 3 - h;
        self.inputs_since_heavy = 0;
        let mut next = match self.plan.heavy_cancel {
            Some(t_dmg) => tau_ex + t_dmg / self.m.attack_speed,
            None => tau_ex + swing,
        };
        if self.plan.kind == PlanKind::HeavyLoop
            && self.plan.policy == wfd_model::HeavyPolicy::FullRegen
        {
            let wait = (self.m.initial_combo - c_plus).max(0.0) / self.m.ic_regen;
            next = grid_max(next, tau_ex + wait - self.m.wind_up);
        }
        Some(next)
    }

    /// A 9-C or wave instance spawned by a heavy (07 §9.7: `heavy_combo` × M_h, `heavy_bonus` the `heavy` flag;
    /// default `heavy_combo` yes, `heavy_bonus` no).
    #[allow(clippy::too_many_arguments)]
    fn emit_heavy_spawn(
        &mut self,
        a: AttackIdx,
        row: Option<&MeleeTriggerRow>,
        mult: f64,
        procs: &[StatusType],
        tau_in: f64,
        t: f64,
        flags: ShotFlags,
        base: &dyn Fn(&Self, MeleeKind) -> MeleeHit,
    ) {
        let (count, scaling, heavy_combo, heavy_bonus) = match row {
            Some(r) => (Self::row_count(r), r.scaling, r.heavy_combo, r.heavy_bonus),
            None => (1, TriggerScaling::AsData, true, false),
        };
        let gunblade = row.is_some_and(|r| self.is_gunblade_row(r));
        let m_h = self.mult(self.c);
        for i in 0..count {
            let mut x = base(self, MeleeKind::Ranged);
            x.forced = forced_of(procs);
            x.m = if heavy_combo { m_h } else { 1.0 };
            x.gunblade_pellets = gunblade;
            if let Some(r) = row {
                x.r_in = self.spawn_r_in(a, r, x.r_in);
            }
            let mut f = flags.union(ShotFlags::STEALTH_OK);
            if i > 0 {
                f = ShotFlags(f.0 & !ShotFlags::INPUT_START.0);
            }
            if heavy_bonus {
                f = f.union(ShotFlags::HEAVY);
            }
            let sm = match scaling {
                TriggerScaling::AsData => 1.0,
                TriggerScaling::Scaled | TriggerScaling::Wave => mult,
            };
            self.emit(a, tau_in, t, f, sm, 1.0, x);
        }
    }

    /// E-7.16 at `t`: the count becomes `c_plus`, the timer restarts, regeneration starts below IC.
    fn spend(&mut self, t: f64, c_plus: f64) {
        let m_old = self.mult(self.c);
        if (c_plus - self.c).abs() > 0.0 {
            self.c = c_plus;
            self.record(t, ComboChange::Spend, m_old);
        }
        self.timer = (self.duration_defined() && self.m.combo_dur.is_finite())
            .then_some(t + self.m.combo_dur);
        if self.c < self.m.initial_combo {
            self.regen = true;
            self.record(t, ComboChange::RegenStart, self.mult(self.c));
        }
    }

    /// `cycle_loop` from `t0`: one 100 % strike every T_cyc = 1/AS on the attack's data fire rate (07 §8.1).
    fn cycle_loop(&mut self, t0: f64) {
        let Some(a) = self.atk.light else {
            return;
        };
        let fr = self
            .t
            .attacks
            .get(a.idx())
            .map(|x| x.fire.rate)
            .filter(|r| r.is_finite() && *r > 0.0)
            .or(self.t.data.map(|d| d.fr_base))
            .unwrap_or(1.0);
        let t_cyc = self
            .plan
            .t_cyc
            .unwrap_or_else(|| 1.0 / attack_speed(fr, self.m.as_bonus));
        if grid(t_cyc) <= 0 {
            return;
        }
        let mut tau = t0;
        loop {
            if self.past_horizon(tau) {
                return;
            }
            self.advance(tau);
            if self.key(tau) {
                return;
            }
            self.inputs_since_heavy += 1;
            let mut x = self.hit(MeleeKind::Cycle);
            x.gain = 1.0;
            let flags = ShotFlags::INPUT_START
                .union(ShotFlags::STEALTH_OK)
                .union(ShotFlags::MELEE_CONTACT);
            self.emit(a, tau, tau, flags, 1.0, 1.0, x);
            let n = self.shots.len() - 1;
            let (g, extra) = self.apply_gain(tau, strike_gain(1.0), 1.0, [0.0; N_ST]);
            if let Some(mh) = self.shots[n].melee.as_mut() {
                mh.gain = g;
                mh.gain_extra = extra;
            }
            self.tk_event(tau);
            tau += t_cyc;
        }
    }

    /// `data_attack_loop`: one instance of the plan's attack every T_cyc (user, else 1 / data FireRate); no gain,
    /// no M, no spending, no Tennokai or Animosity (07 §8.1).
    fn data_loop(&mut self) {
        let a = self.inp.attack;
        let fr = self
            .t
            .attacks
            .get(a.idx())
            .map(|x| x.fire.rate)
            .filter(|r| r.is_finite() && *r > 0.0)
            .unwrap_or(1.0);
        let t_cyc = self.plan.t_cyc.unwrap_or(1.0 / fr);
        if grid(t_cyc) <= 0 {
            return;
        }
        let mut tau = 0.0;
        loop {
            if self.past_horizon(tau) {
                return;
            }
            self.advance(tau);
            if self.key(tau) {
                return;
            }
            let x = self.hit(MeleeKind::Data);
            self.emit(a, tau, tau, ShotFlags::STEALTH_OK, 1.0, 1.0, x);
            tau += t_cyc;
        }
    }

    /// `slam_loop`: slams at 0, T_slam, 2·T_slam … each gaining 1 (07 §8.1, E-7.32).
    fn slam_loop(&mut self) {
        let Some(a) = self.atk.slam.filter(|_| grid(self.plan.t_slam) > 0) else {
            return;
        };
        let mut tau = 0.0;
        loop {
            if self.past_horizon(tau) {
                return;
            }
            self.advance(tau);
            if self.key(tau) {
                return;
            }
            let mut x = self.hit(MeleeKind::Slam);
            x.n_anim = 0;
            let flags = ShotFlags::INPUT_START
                .union(ShotFlags::SLAM)
                .union(ShotFlags::RADIAL)
                .union(ShotFlags::STEALTH_OK)
                .union(ShotFlags::MELEE_CONTACT);
            self.emit(a, tau, tau, flags, 1.0, 1.0, x);
            let n = self.shots.len() - 1;
            let (g, extra) = self.apply_gain(tau, 1.0, 1.0, [0.0; N_ST]);
            if let Some(mh) = self.shots[n].melee.as_mut() {
                mh.gain = g;
                mh.gain_extra = extra;
            }
            tau += self.plan.t_slam;
        }
    }

    /// `heavy_slam_loop`: heavy slams at τ_0 = 0, τ_{k+1} = max(τ_k + T_slam, τ_k + max(0, IC − c̄⁺_k)/ρ_IC), each
    /// spending per E-7.16 with no wind-up (07 E-7.30, E-7.32).
    fn heavy_slam_loop(&mut self) {
        let Some(a) = self.atk.heavy_slam.filter(|_| grid(self.plan.t_slam) > 0) else {
            return;
        };
        let mut tau = 0.0;
        loop {
            if self.past_horizon(tau) {
                return;
            }
            self.advance(tau);
            if self.key(tau) {
                return;
            }
            let tk = self.in_window(tau);
            let c_minus = self.c;
            let m_h = self.mult(c_minus);
            let mut x = self.hit(MeleeKind::HeavySlam);
            x.m = m_h;
            x.m_b = self.mult_bonus(c_minus);
            let mut flags = ShotFlags::INPUT_START
                .union(ShotFlags::SLAM)
                .union(ShotFlags::RADIAL)
                .union(ShotFlags::HEAVY)
                .union(ShotFlags::STEALTH_OK)
                .union(ShotFlags::MELEE_CONTACT);
            if tk {
                flags = flags.union(ShotFlags::TENNOKAI);
            }
            self.emit(a, tau, tau, flags, 1.0, 1.0, x);
            let c_plus = if tk {
                c_minus
            } else {
                self.m.heavy_eff_slam * c_minus
            };
            self.spend(tau, c_plus);
            self.track.heavies.push(super::HeavyRec {
                input: tau,
                exec: tau,
                h: 0,
                tennokai: tk,
                combo_before: c_minus,
                combo_after: c_plus,
                m_h,
            });
            if tk {
                self.tk_window = None;
            }
            self.inputs_since_heavy = 0;
            let wait = (self.m.initial_combo - c_plus).max(0.0) / self.m.ic_regen;
            tau = grid_max(tau + self.plan.t_slam, tau + wait);
        }
    }

    /// `glaive_cycle` (07 E-7.36, E-7.6): charge, release and throw hit, Volatile explosion, heavy detonation.
    fn glaive_cycle(&mut self) {
        let charged = self.plan.throw == ThrowKind::Charged;
        let (throw, det, bounce) = if charged {
            (
                self.atk.throw_charged,
                self.atk.det_charged,
                self.atk.bounce_charged,
            )
        } else {
            (
                self.atk.throw_quick,
                self.atk.det_quick,
                self.atk.bounce_quick,
            )
        };
        let Some(throw) = throw else {
            return;
        };
        let data = self.t.attacks.get(throw.idx());
        let charge = data.and_then(|a| a.fire.charge_time).unwrap_or(0.0);
        let rate = data
            .map(|a| a.fire.rate)
            .filter(|r| r.is_finite() && *r > 0.0);
        let mut tau = 0.0;
        let mut n: u32 = 0;
        loop {
            // E-7.6: CT_g = ChargeTime / (1 + ΣWU), with s_tk = 0 inside a Tennokai window (E-7.4).
            let ct = if !charged {
                0.0
            } else if self.in_window(tau) {
                charge
            } else {
                crate::resolve::melee::wind_up(charge, self.m.wind_up_speed - 1.0)
            };
            let release = tau + ct;
            if self.past_horizon(release) {
                return;
            }
            self.advance(tau);
            if charged {
                // The charge pauses the combo timer like a wind-up (E-7.14, E-7.36).
                if let Some(x) = self.timer {
                    self.timer = Some(x + ct);
                }
            }
            self.advance(release);
            if charged && self.duration_defined() && self.m.combo_dur.is_finite() {
                // The release refreshes the timer like a heavy execution (no spending).
                self.timer = Some(release + self.m.combo_dur);
            }
            n += 1;
            // Throw hit: gain 1, n_thr, anim_read (07 §9.4).
            let mut x = self.hit(MeleeKind::Thrown);
            x.n_thr = u8::try_from(n).unwrap_or(u8::MAX);
            let flags = ShotFlags::INPUT_START
                .union(ShotFlags::STEALTH_OK)
                .union(ShotFlags::ANIM_READ);
            self.emit(throw, tau, release, flags, 1.0, 1.0, x);
            let i = self.shots.len() - 1;
            let (g, extra) = self.apply_gain(release, 1.0, 1.0, [0.0; N_ST]);
            if let Some(mh) = self.shots[i].melee.as_mut() {
                mh.gain = g;
                mh.gain_extra = extra;
            }
            self.tk_event(release);
            // Volatile explosion after the throw's gain, weight p_vol, no M, no spending (E-7.36).
            if let Some(b) = bounce.filter(|_| self.m.p_vol > 0.0) {
                let x = self.hit(MeleeKind::Explosion);
                let flags = ShotFlags::RADIAL
                    .union(ShotFlags::STEALTH_OK)
                    .union(ShotFlags::ANIM_READ);
                self.emit(b, tau, release, flags, 1.0, self.m.p_vol, x);
            }
            // Heavy detonation: M_h with c⁻ including the throw's gain, then spend (E-7.16; none in a window).
            let mut c_plus = self.c;
            if let Some(d) = det {
                if self.key(release) {
                    return;
                }
                let tk = self.in_window(release);
                let c_minus = self.c;
                let m_h = self.mult(c_minus);
                let mut x = self.hit(MeleeKind::Explosion);
                x.m = m_h;
                x.m_b = self.mult_bonus(c_minus);
                let mut flags = ShotFlags::RADIAL
                    .union(ShotFlags::HEAVY)
                    .union(ShotFlags::STEALTH_OK);
                if tk {
                    flags = flags.union(ShotFlags::TENNOKAI);
                }
                self.emit(d, tau, release, flags, 1.0, 1.0, x);
                c_plus = if tk {
                    c_minus
                } else {
                    self.m.heavy_eff * c_minus
                };
                self.spend(release, c_plus);
                self.track.heavies.push(super::HeavyRec {
                    input: tau,
                    exec: release,
                    h: 0,
                    tennokai: tk,
                    combo_before: c_minus,
                    combo_after: c_plus,
                    m_h,
                });
                if tk {
                    self.tk_window = None;
                }
                self.inputs_since_heavy = 0;
            }
            let next = if charged {
                release + (self.m.initial_combo - c_plus).max(0.0) / self.m.ic_regen
            } else {
                tau + rate.map_or(f64::INFINITY, |r| 1.0 / r)
            };
            // A zero cycle never ends (the event bound rejects it); stop rather than loop.
            if !next.is_finite() || grid(next) <= grid(tau) {
                return;
            }
            tau = next;
        }
    }

    /// Runs the plan (E-7.30).
    fn run(&mut self) {
        match self.plan.kind {
            PlanKind::LightLoop | PlanKind::SlideLoop => {
                self.light_phase(0.0, Stop::Never);
            }
            PlanKind::CycleLoop => self.cycle_loop(0.0),
            PlanKind::DataAttackLoop => self.data_loop(),
            PlanKind::SlamLoop => self.slam_loop(),
            PlanKind::HeavySlamLoop => self.heavy_slam_loop(),
            PlanKind::GlaiveCycle => self.glaive_cycle(),
            PlanKind::HeavyLoop => {
                let mut tau = 0.0;
                while let Some(next) = self.heavy(tau) {
                    // A zero period never ends (the event bound rejects it); stop rather than loop.
                    if grid(next) <= grid(tau) {
                        break;
                    }
                    tau = next;
                }
            }
            PlanKind::BuildSpend | PlanKind::Tennokai => {
                let stop = if self.plan.kind == PlanKind::BuildSpend {
                    Stop::AtMult(self.plan.k)
                } else {
                    let n = if self.m.tennokai_every > 0 {
                        self.m.tennokai_every
                    } else {
                        (1.0 / TENNOKAI_CHANCE - ARITH_EPS).ceil() as u32
                    };
                    Stop::Tennokai(n)
                };
                let mut t0 = 0.0;
                while let Some(slot) = self.light_phase(t0, stop) {
                    if self.t.heavy.is_none() {
                        // No heavy (07 E-7.40): the light loop continues.
                        t0 = slot;
                        continue;
                    }
                    match self.heavy(slot) {
                        Some(next) => t0 = next,
                        None => break,
                    }
                }
            }
        }
    }

    /// The schedule of the run.
    fn finish(mut self) -> (Schedule, Option<KeyRecorder>) {
        self.shots.sort_by(|a, b| a.fire.total_cmp(&b.fire));
        self.track.combo.sort_by(|a, b| a.t.total_cmp(&b.t));
        let cycle = self.cycle_stats();
        let keys = self.keys.take();
        (
            Schedule {
                shots: self.shots,
                melee: Some(self.track),
                cycle,
                ..Schedule::default()
            },
            keys,
        )
    }

    /// The nominal cycle of the plan (07 E-7.37): T_loop and hits per second of one loop or action.
    fn cycle_stats(&self) -> CycleStats {
        let as_ = self.m.attack_speed;
        let (t_loop, hits) = match self.plan.kind {
            PlanKind::LightLoop
            | PlanKind::SlideLoop
            | PlanKind::BuildSpend
            | PlanKind::Tennokai => match self.light_combo() {
                Some((c, d)) => (
                    d / as_,
                    c.strikes
                        .iter()
                        .filter(|s| s.ty != StrikeType::Slam)
                        .count() as f64,
                ),
                None => (1.0 / as_, 1.0),
            },
            PlanKind::CycleLoop => (self.plan.t_cyc.unwrap_or(1.0 / as_), 1.0),
            PlanKind::DataAttackLoop => (self.plan.t_cyc.unwrap_or(0.0), 1.0),
            PlanKind::HeavyLoop => (
                self.m.wind_up + self.m.swing / as_,
                self.t.heavy.map_or(0.0, |h| h.hits[0].len() as f64),
            ),
            PlanKind::SlamLoop | PlanKind::HeavySlamLoop => (self.plan.t_slam, 1.0),
            PlanKind::GlaiveCycle => (0.0, 0.0),
        };
        CycleStats {
            efr: if t_loop > 0.0 && t_loop.is_finite() {
                hits / t_loop
            } else {
                0.0
            },
            shots_per_mag: 0.0,
            duty: 1.0,
            t_mag: 0.0,
            t_rel: 0.0,
            t_loop: if t_loop.is_finite() { t_loop } else { 0.0 },
        }
    }
}

/// 07 E-7.30: the schedule of melee attack `ra` under `plan` with the resolved `tables` up to `horizon`. The start
/// count is E-7.31's c(0) = IC, or max(IC, k_tier·(M_start − 1)) when `plan.m_start` is set (T-09), with IC and
/// k_tier from `ra.melee` (contract review ENG-14); `plan.light_combo_fixed` (T-10) fixes M_b of the light-type
/// instances while the count still evolves (E-7.31, E-7.18). Every hit record carries its `ShotRec::melee` fields
/// (07 §8.2). The caller has checked `event_bound`. T08b.
///
/// A plan attack without melee stats (`ra.melee` is `None`) gives an empty schedule. A light-type plan whose combo
/// E-7.0b does not give runs as `cycle_loop` (07 §8.1); a heavy plan of a weapon without a heavy attack has no heavy
/// (07 E-7.40; `build_spend` and `tennokai` keep their light loop).
pub fn melee_schedule(
    ctx: &StageCtx,
    ra: &ResolvedAttack,
    plan: &MeleePlan,
    tables: &MeleeTables,
    horizon: f64,
) -> Schedule {
    let _ = ctx;
    match MeleeInputs::of(ra) {
        Some(inp) => schedule_inputs(inp, plan, tables, horizon),
        None => Schedule {
            melee: Some(MeleeTrack::default()),
            ..Schedule::default()
        },
    }
}

/// [`melee_schedule`] on the generator's inputs.
pub(crate) fn schedule_inputs(
    inp: MeleeInputs,
    plan: &MeleePlan,
    tables: &MeleeTables,
    horizon: f64,
) -> Schedule {
    let mut g = Gen::new(inp, plan, tables, horizon);
    g.run();
    g.finish().0
}

/// The steady quantities of 07 E-7.37 for one plan (T15a's `dps_burst`, `dps_sustained` = `dps_burst`, melee has no
/// reload). Addition (T08b).
#[derive(Debug, Clone, PartialEq)]
pub struct MeleeSteady {
    /// The closed form: the steady M_b of a light-type plan (`light_loop`, `slide_loop`, `cycle_loop`,
    /// `data_attack_loop`) when it applies: min(M_bcap, M_cap) when D_cb is defined, p_gain > 0, a strike gains and
    /// gap_max < D_cb; M_b(IC) without any gain; min(V, M_bcap) with T-10 (min(M_ab, M_bcap) on the ability-combo
    /// weapons). `None` = the periodic rule.
    pub closed_mb: Option<f64>,
    /// The period [τ_first, τ_repeat) of the periodic rule (the first state key equal to an earlier one, recorded at
    /// every heavy execution, or at every loop start of a plan without heavies); for the closed form one loop
    /// [0, T_loop). `None` when no key repeated within 1000 heavies or loops or 3600 s: `dps_burst` is then the
    /// damage of the last 60 s of the run.
    pub period: Option<(f64, f64)>,
    /// The run from the fresh state with the steady stats: up to τ_repeat (records before it), or to the bound;
    /// one loop for the closed form.
    pub schedule: Schedule,
}

/// 07 E-7.37: the closed form or the periodic rule for `plan`. Addition (T08b).
pub fn melee_steady(
    ctx: &StageCtx,
    ra: &ResolvedAttack,
    plan: &MeleePlan,
    tables: &MeleeTables,
) -> MeleeSteady {
    match MeleeInputs::of(ra) {
        Some(inp) => steady_inputs(inp, plan, tables),
        None => MeleeSteady {
            closed_mb: None,
            period: None,
            schedule: melee_schedule(ctx, ra, plan, tables, 0.0),
        },
    }
}

/// [`melee_steady`] on the generator's inputs.
pub(crate) fn steady_inputs(
    inp: MeleeInputs,
    plan: &MeleePlan,
    tables: &MeleeTables,
) -> MeleeSteady {
    if let Some((mb, t_loop)) = closed_form(inp.attack, &inp.m, plan, tables) {
        let mut one = schedule_inputs(inp, plan, tables, t_loop);
        one.shots.retain(|s| grid(s.fire) < grid(t_loop));
        return MeleeSteady {
            closed_mb: Some(mb),
            period: Some((0.0, t_loop)),
            schedule: one,
        };
    }
    let mut g = Gen::new(inp, plan, tables, MELEE_STEADY_MAX_TIME);
    g.keys = Some(KeyRecorder::default());
    g.run();
    let (mut schedule, keys) = g.finish();
    let period = keys.and_then(|k| k.period);
    if let Some((_, rep)) = period {
        schedule.shots.retain(|s| grid(s.fire) < grid(rep));
    }
    MeleeSteady {
        closed_mb: None,
        period,
        schedule,
    }
}

/// The E-7.37 closed form of a light-type plan: (steady M_b, T_loop), or `None` for the periodic rule.
fn closed_form(
    attack: AttackIdx,
    m: &MeleeResolved,
    plan: &MeleePlan,
    t: &MeleeTables,
) -> Option<(f64, f64)> {
    let as_ = m.attack_speed;
    // (strike times within the loop and their expected gains, T_loop)
    let (gains, t_loop): (Vec<(f64, f64)>, f64) = match plan.kind {
        PlanKind::LightLoop | PlanKind::SlideLoop => {
            let (Some(c), Some(d)) = (t.combo(plan.combo), t.duration(plan.combo)) else {
                return closed_cycle(attack, m, plan, t);
            };
            if c.strikes.is_empty() {
                return None;
            }
            let tl = d.secs / as_;
            let dt = tl / c.strikes.len() as f64;
            let probe_attacks = find_attacks(t.attacks, attack);
            let mut v = Vec::new();
            for (k, s) in c.strikes.iter().enumerate() {
                let g = match s.ty {
                    StrikeType::Slam => 0.0,
                    StrikeType::Ranged => ranged_gain(t, c.kind, s, &probe_attacks, m),
                    _ => expected_gain(strike_gain(s.mult), m.p_acc, m.p_gain),
                };
                v.push((k as f64 * dt, g));
            }
            (v, tl)
        }
        PlanKind::CycleLoop => return closed_cycle(attack, m, plan, t),
        PlanKind::DataAttackLoop => {
            let fr = t
                .attacks
                .get(attack.idx())
                .map(|x| x.fire.rate)
                .filter(|r| r.is_finite() && *r > 0.0)
                .unwrap_or(1.0);
            (vec![(0.0, 0.0)], plan.t_cyc.unwrap_or(1.0 / fr))
        }
        _ => return None,
    };
    closed_from(m, plan, &gains, t_loop)
}

fn closed_cycle(
    attack: AttackIdx,
    m: &MeleeResolved,
    plan: &MeleePlan,
    t: &MeleeTables,
) -> Option<(f64, f64)> {
    let a = find_attacks(t.attacks, attack).light.unwrap_or(attack);
    let fr = t
        .attacks
        .get(a.idx())
        .map(|x| x.fire.rate)
        .filter(|r| r.is_finite() && *r > 0.0)
        .or(t.data.map(|d| d.fr_base))
        .unwrap_or(1.0);
    let t_cyc = plan
        .t_cyc
        .unwrap_or_else(|| 1.0 / attack_speed(fr, m.as_bonus));
    let g = expected_gain(strike_gain(1.0), m.p_acc, m.p_gain);
    closed_from(m, plan, &[(0.0, g)], t_cyc)
}

fn closed_from(
    m: &MeleeResolved,
    plan: &MeleePlan,
    gains: &[(f64, f64)],
    t_loop: f64,
) -> Option<(f64, f64)> {
    if let Some(mab) = m.m_ab {
        return Some((mab.min(m.m_bcap), t_loop));
    }
    if let Some(v) = plan.light_combo_fixed {
        return Some((v.min(m.m_bcap), t_loop));
    }
    let gaining: Vec<f64> = gains
        .iter()
        .filter(|(_, g)| *g > 0.0)
        .map(|(t, _)| *t)
        .collect();
    if m.combo_dur <= 0.0 || m.p_gain <= 0.0 || gaining.is_empty() {
        let mb = combo_mult_bonus(m.initial_combo, m.k_tier, m.m_cap, m.m_bcap);
        return Some((mb, t_loop));
    }
    // gap_max: the largest cyclic gap between consecutive gaining strikes (one gaining strike: T_loop).
    let mut gap = 0.0_f64;
    for w in gaining.windows(2) {
        gap = gap.max(w[1] - w[0]);
    }
    let wrap = t_loop - gaining[gaining.len() - 1] + gaining[0];
    gap = gap.max(wrap);
    (grid(gap) < grid(m.combo_dur)).then_some((m.m_bcap.min(m.m_cap), t_loop))
}

/// The expected gain of a Ranged strike for the closed form (gunblade pellets, waves and 9-C rows, E-7.13).
fn ranged_gain(
    t: &MeleeTables,
    combo: ComboType,
    s: &wfd_model::Strike,
    _atk: &Attacks,
    m: &MeleeResolved,
) -> f64 {
    let Some(d) = t.data else {
        return 0.0;
    };
    let mut total = 0.0;
    for row in d.triggers.iter().filter(|r| match &r.trigger {
        MeleeTriggerSource::ComboRanged { combo: c, input } => {
            *c == combo && input.is_none_or(|u| u == s.input)
        }
        MeleeTriggerSource::Slide => combo == ComboType::Slide,
        MeleeTriggerSource::Heavy { .. } => false,
    }) {
        let Some(a) = row.attack_idx else {
            continue;
        };
        if row.scaling == TriggerScaling::Scaled && d.class == MeleeClass::Gunblade {
            let ms = t.attacks.get(a.idx()).map_or(1.0, |x| x.multishot);
            total += ms * expected_gain(1.0, m.p_acc, m.p_gain);
        } else if total == 0.0 {
            total += expected_gain(strike_gain(s.mult), m.p_acc, m.p_gain);
        }
    }
    total
}

/// The melee part of `schedule::event_bound` (engine.md §15; contract review ENG-16, ENG-R3): an upper bound of the
/// instances the schedule of `plan` holds up to `horizon`, from the strikes (and their 9-C and wave instances) per
/// loop over T_loop, the heavy strikes per heavy over WU + T_sw/AS, or one action per T_slam, T_cyc or glaive cycle;
/// `EngineError::ScheduleTooLong` beyond [`MAX_SCHEDULE_EVENTS`] or for a zero period; `EngineError::MissingData`
/// when the plan needs a duration E-7.3 or E-7.5 could not form (`MeleeTables.durations`, `heavy_swing`).
/// `schedule::event_bound` returns this when its `plan` and `tables` are `Some` (CONTRACTS.md T08b). Addition
/// (T08b).
pub fn melee_event_bound(
    ra: &ResolvedAttack,
    plan: &MeleePlan,
    tables: &MeleeTables,
    horizon: f64,
) -> Result<u64, EngineError> {
    match MeleeInputs::of(ra) {
        Some(inp) => event_bound_inputs(inp, plan, tables, horizon),
        None => Ok(0),
    }
}

/// [`melee_event_bound`] on the generator's inputs.
pub(crate) fn event_bound_inputs(
    inp: MeleeInputs,
    plan: &MeleePlan,
    tables: &MeleeTables,
    horizon: f64,
) -> Result<u64, EngineError> {
    let m = inp.m;
    let t = tables;
    let h = horizon.max(0.0);
    let as_ = m.attack_speed;
    let atk = find_attacks(t.attacks, inp.attack);
    let row_total = |rows: &mut dyn Iterator<Item = &MeleeTriggerRow>| -> f64 {
        rows.map(|r| f64::from(Gen::row_count(r))).sum::<f64>()
    };
    let triggers: &[MeleeTriggerRow] = t.data.map_or(&[], |d| d.triggers.as_slice());
    let heavy_per = || -> f64 {
        t.heavy.map_or(0.0, |hd| {
            let n = hd.hits[0].len().max(hd.hits[1].len()) as f64;
            let rows = row_total(
                &mut triggers
                    .iter()
                    .filter(|r| matches!(r.trigger, MeleeTriggerSource::Heavy { .. })),
            );
            n * (1.0 + rows)
        })
    };
    let heavy_period = || -> Result<f64, EngineError> {
        if !m.swing.is_finite() {
            return Err(EngineError::MissingData {
                what: "heavy swing time T_sw (07 E-7.5)".into(),
            });
        }
        Ok(match plan.heavy_cancel {
            Some(t_dmg) => m.wind_up + t_dmg / as_,
            None => m.wind_up + m.swing / as_,
        })
    };
    let cycle = |per: f64, period: f64| -> f64 {
        if per <= 0.0 {
            0.0
        } else if period > 0.0 {
            ((h / period).floor() + 1.0) * per
        } else {
            f64::INFINITY
        }
    };
    let light = || -> Result<f64, EngineError> {
        match t.combo(plan.combo) {
            Some(c) if !c.strikes.is_empty() => {
                let d = t
                    .duration(plan.combo)
                    .ok_or_else(|| EngineError::MissingData {
                        what: "combo duration D_K (07 E-7.3)".into(),
                    })?;
                let n = c.strikes.len() as f64;
                let spawned: f64 = c
                    .strikes
                    .iter()
                    .map(|s| {
                        let mut it = triggers.iter().filter(|r| match &r.trigger {
                            MeleeTriggerSource::ComboRanged { combo, .. } => {
                                *combo == c.kind && s.ty == StrikeType::Ranged
                            }
                            MeleeTriggerSource::Slide => c.kind == ComboType::Slide,
                            MeleeTriggerSource::Heavy { .. } => false,
                        });
                        row_total(&mut it)
                    })
                    .sum();
                let dt = d.secs / (as_ * n);
                Ok(cycle(1.0 + spawned / n, dt))
            }
            _ => {
                let fr = atk
                    .light
                    .and_then(|a| t.attacks.get(a.idx()))
                    .map(|x| x.fire.rate)
                    .filter(|r| r.is_finite() && *r > 0.0)
                    .or(t.data.map(|d| d.fr_base))
                    .unwrap_or(1.0);
                Ok(cycle(
                    1.0,
                    plan.t_cyc.unwrap_or(1.0 / attack_speed(fr, m.as_bonus)),
                ))
            }
        }
    };
    let total = match plan.kind {
        PlanKind::LightLoop | PlanKind::SlideLoop => light()?,
        PlanKind::BuildSpend | PlanKind::Tennokai => {
            let l = light()?;
            if t.heavy.is_some() {
                // At most one heavy per light strike.
                heavy_period()?;
                l * (1.0 + heavy_per())
            } else {
                l
            }
        }
        PlanKind::HeavyLoop => {
            if t.heavy.is_none() {
                0.0
            } else {
                cycle(heavy_per(), heavy_period()?)
            }
        }
        PlanKind::CycleLoop => {
            let fr = atk
                .light
                .and_then(|a| t.attacks.get(a.idx()))
                .map(|x| x.fire.rate)
                .filter(|r| r.is_finite() && *r > 0.0)
                .or(t.data.map(|d| d.fr_base))
                .unwrap_or(1.0);
            cycle(
                1.0,
                plan.t_cyc.unwrap_or(1.0 / attack_speed(fr, m.as_bonus)),
            )
        }
        PlanKind::DataAttackLoop => {
            let fr = t
                .attacks
                .get(inp.attack.idx())
                .map(|x| x.fire.rate)
                .filter(|r| r.is_finite() && *r > 0.0)
                .unwrap_or(1.0);
            cycle(1.0, plan.t_cyc.unwrap_or(1.0 / fr))
        }
        PlanKind::SlamLoop | PlanKind::HeavySlamLoop => cycle(1.0, plan.t_slam),
        PlanKind::GlaiveCycle => {
            let charged = plan.throw == ThrowKind::Charged;
            let throw = if charged {
                atk.throw_charged
            } else {
                atk.throw_quick
            };
            match throw.and_then(|a| t.attacks.get(a.idx())) {
                None => 0.0,
                Some(x) => {
                    let period = if charged {
                        let ct = x.fire.charge_time.unwrap_or(0.0);
                        crate::resolve::melee::wind_up(ct, m.wind_up_speed - 1.0).min(ct)
                    } else {
                        1.0 / x.fire.rate
                    };
                    // Throw hit, Volatile explosion and detonation per cycle.
                    cycle(f64::from(THROW_CYCLE_RECORDS), period)
                }
            }
        }
    };
    if !total.is_finite() || total > MAX_SCHEDULE_EVENTS as f64 {
        let shots = if total.is_finite() {
            total as u64
        } else {
            u64::MAX
        };
        return Err(EngineError::ScheduleTooLong { shots });
    }
    Ok(total.ceil() as u64)
}

/// The melee part of `Engine::schedule` and `Engine::try_schedule` (engine.md §5; CONTRACTS.md T08b): the plan of
/// `ra.attack` in `cs.melee.plans`, the tables `cs.melee.tables` over the bundle with the assembled weapon's melee
/// data, [`melee_event_bound`] then [`melee_schedule`]. `EngineError::MissingData` when the scenario has no melee
/// part, no melee data or no plan for the attack. Addition (T08b).
pub fn melee_schedule_for(
    b: &Bundle,
    ctx: &StageCtx,
    cs: &CompiledScenario,
    ra: &ResolvedAttack,
    horizon: f64,
) -> Result<Schedule, EngineError> {
    let missing = |what: &str| EngineError::MissingData { what: what.into() };
    let cm = cs
        .melee
        .as_ref()
        .ok_or_else(|| missing("melee part of the compiled scenario"))?;
    let md = cs
        .weapon
        .weapon
        .melee
        .as_ref()
        .ok_or_else(|| missing("melee data of the weapon"))?;
    let plan = cm
        .plan(ra.attack)
        .ok_or_else(|| missing("melee plan of the attack"))?;
    let tables = cm.tables.tables(b, md);
    melee_event_bound(ra, plan, &tables, horizon)?;
    Ok(melee_schedule(ctx, ra, plan, &tables, horizon))
}

#[cfg(test)]
// Exact comparisons are intended: the expected values are the spec's exact numbers or the same f64 operations.
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::compile::melee::test_fixture::{mini_bundle, weapon_by_slug};
    use crate::compile::melee::{MeleePlan, resolve_combo_tables};
    use wfd_model::{
        ComboSource, ComboTable, ComboTableId, HeavyPolicy, HeavyStrike, MeleeTriggerRow, NameKey,
        StanceId, Strike, Weapon,
    };

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    /// Melee stats with every field at a neutral value (AS 1, WU 0.5, T_sw 1.95, D_cb 5, IC 0, η 0).
    fn mr() -> MeleeResolved {
        MeleeResolved {
            attack_speed: 1.0,
            wind_up: 0.5,
            swing: 1.95,
            combo_dur: 5.0,
            initial_combo: 0.0,
            heavy_eff: 0.0,
            ic_regen: 40.0,
            k_tier: 20.0,
            m_cap: 12.0,
            m_bcap: 12.0,
            p_gain: 1.0,
            p_acc: 0.0,
            p_rc: 0.0,
            tennokai_chance: 0.0,
            tennokai_window: 2.0,
            tennokai_every: 0,
            wind_up_tk: 0.5,
            power_spike: 0.0,
            combo_gain_ext: 0.0,
            heavy_eff_slam: 0.0,
            stealth_sdb: None,
            m_ab: None,
            finisher: None,
            as_bonus: 0.0,
            wind_up_speed: 1.0,
            p_vol: 0.0,
        }
    }

    fn inputs(a: u8, m: MeleeResolved) -> MeleeInputs {
        MeleeInputs {
            attack: AttackIdx(a),
            m,
            slash: 0.0,
            slash_sd: 0.0,
        }
    }

    fn plan(kind: PlanKind, combo: ComboType) -> MeleePlan {
        MeleePlan::new(kind, combo, 12.0)
    }

    fn run(a: u8, m: MeleeResolved, p: &MeleePlan, t: &MeleeTables, h: f64) -> Schedule {
        schedule_inputs(inputs(a, m), p, t, h)
    }

    fn heavies(s: &Schedule) -> Vec<HeavyRec> {
        s.melee
            .as_ref()
            .map(|m| m.heavies.clone())
            .unwrap_or_default()
    }

    fn kind(r: &ShotRec) -> MeleeKind {
        r.melee.map(|m| m.kind).expect("melee hit")
    }

    fn light_shots(s: &Schedule) -> Vec<&ShotRec> {
        s.shots
            .iter()
            .filter(|r| kind(r) == MeleeKind::Light)
            .collect()
    }

    /// The count after the last record (c̄⁻ + its expected gain), for runs without later changes.
    fn count_after(s: &Schedule) -> f64 {
        s.melee
            .as_ref()
            .and_then(|m| m.combo.last())
            .map_or(0.0, |c| c.combo)
    }

    /// Guiding Light at FR 65/60 with ΣAS (TV-07-01).
    fn nikana_m(as_sum: f64) -> MeleeResolved {
        MeleeResolved {
            attack_speed: 65.0 / 60.0 * (1.0 + as_sum),
            ..mr()
        }
    }

    #[test]
    fn melee_tv_07_02_light_loop_combo_ramp() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let p = plan(PlanKind::LightLoop, ComboType::Neutral);
        for (as_sum, n, c20, m20, firsts, t_avg, s_avg) in [
            (
                0.0,
                67,
                159.0,
                8.0,
                vec![2.4, 4.8, 7.2, 17.4],
                4.55,
                4.462687,
            ),
            (
                1.45,
                164,
                389.0,
                12.0,
                vec![0.979592, 1.959184, 2.938776, 7.102041, 11.265306],
                8.644898,
                8.591463,
            ),
        ] {
            let s = run(0, nikana_m(as_sum), &p, &t, 20.0);
            let lights = light_shots(&s);
            assert_eq!(lights.len(), n);
            assert_eq!(lights[0].fire, 0.0, "first strike at t = 0");
            let c = count_after(&s);
            assert_eq!(c, c20);
            assert_eq!(combo_mult(c, 20.0, 12.0), m20);
            // First time M ≥ 2, 3, 4, 8, 12 (the tier records).
            let tiers: Vec<(f64, f64)> = s
                .melee
                .as_ref()
                .map(|m| {
                    m.combo
                        .iter()
                        .filter(|r| r.kind == ComboChange::Tier)
                        .map(|r| (r.m_new, r.t))
                        .collect()
                })
                .unwrap_or_default();
            for (k, want) in [2.0, 3.0, 4.0, 8.0, 12.0].iter().zip(firsts.iter()) {
                let got = tiers.iter().find(|(m, _)| m >= k).map(|(_, t)| *t);
                assert!(close(got.expect("tier"), *want, 1e-6), "M ≥ {k}");
            }
            // Time-average M (held after each strike until the next, until 20 s after the last) and strike-average
            // M_b(c⁻).
            let mut acc = 0.0;
            for (i, r) in lights.iter().enumerate() {
                let g = r.melee.map_or(0.0, |m| m.gain);
                let until = lights.get(i + 1).map_or(20.0, |n| n.fire);
                acc += combo_mult(r.combo + g, 20.0, 12.0) * (until - r.fire);
            }
            assert!(close(acc / 20.0, t_avg, 1e-6), "{}", acc / 20.0);
            let mb: f64 = lights.iter().map(|r| r.melee.map_or(0.0, |m| m.m_b)).sum();
            assert!(close(mb / n as f64, s_avg, 1e-6));
            // Blood Rush check (CC0 0.28, True Steel 1.20, Blood Rush 0.40).
            let cc: f64 = lights
                .iter()
                .map(|r| 0.28 * (1.0 + 1.2 + 0.4 * (r.melee.map_or(1.0, |m| m.m_b) - 1.0)))
                .sum::<f64>()
                / n as f64;
            let want = if as_sum == 0.0 { 1.003821 } else { 1.466244 };
            assert!(close(cc, want, 1e-6), "{cc}");
            // Light strikes: no combo multiplier on damage, INPUT_START on the first strike of each input.
            assert!(lights.iter().all(|r| r.melee.is_some_and(|m| m.m == 1.0)));
            let starts = lights
                .iter()
                .take(8)
                .filter(|r| r.flags.contains(ShotFlags::INPUT_START))
                .count();
            assert_eq!(starts, 5);
        }
    }

    #[test]
    fn melee_tv_07_08_stance_strike_with_a_physical_bonus() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let s = run(
            0,
            nikana_m(0.0),
            &plan(PlanKind::LightLoop, ComboType::Neutral),
            &t,
            2.0,
        );
        // Guiding Light 1: S = 3, S^phys_SLA = 1.0 (MeleeHit order IMP, PUN, SLA); strike 3: S = 2, no bonus.
        let h0 = s.shots[0].melee.expect("hit");
        assert_eq!((s.shots[0].strike_mult, h0.s_phys), (3.0, [0.0, 0.0, 1.0]));
        let h2 = s.shots[2].melee.expect("hit");
        assert_eq!((s.shots[2].strike_mult, h2.s_phys), (2.0, [0.0; 3]));
        // The vector's arithmetic: Nikana Prime IMP 9.9, PUN 9.9, SLA 178.2, A = 1.65, P_SLA = 0.90.
        for (sm, phys, q_want, w_want, sum) in [
            (
                3.0,
                1.0,
                [2.0, 2.0, 109.0],
                [98.38125, 98.38125, 5361.778125],
                5558.540625,
            ),
            (
                2.0,
                0.0,
                [2.0, 2.0, 55.0],
                [65.5875, 65.5875, 1803.65625],
                1934.83125,
            ),
        ] {
            let r: [f64; 3] = [0.05, 0.05, 0.9 * 1.9 * (1.0 + phys)];
            let q: Vec<f64> = r.iter().map(|x| (x * 32.0 + 0.5).floor()).collect();
            assert_eq!(q, q_want);
            let y = sm * 198.0 * 2.65;
            let wt: Vec<f64> = q.iter().map(|q| y * q / 32.0).collect();
            for (a, b) in wt.iter().zip(w_want.iter()) {
                assert!(close(*a, *b, 1e-12));
            }
            assert!(close(wt.iter().sum::<f64>(), sum, 1e-12));
        }
    }

    /// TV-07-05 inputs: FR 48/60, WU 0.75, T_sw 1.95, D_cb 2.5, IC 140, η 0.5, T-09 12×.
    fn tv05_m(as_sum: f64, eta: f64) -> MeleeResolved {
        MeleeResolved {
            attack_speed: 0.8 * (1.0 + as_sum),
            wind_up: 0.75,
            wind_up_tk: 0.75,
            swing: 1.95,
            combo_dur: 2.5,
            initial_combo: 140.0,
            heavy_eff: eta,
            ..mr()
        }
    }

    fn heavy_plan(policy: HeavyPolicy) -> MeleePlan {
        MeleePlan {
            policy,
            m_start: Some(12.0),
            ..plan(PlanKind::HeavyLoop, ComboType::Neutral)
        }
    }

    #[test]
    fn melee_tv_07_05_heavy_loop() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let check = |m, policy, want: &[(f64, f64, f64)], n: usize, sum_m: f64| {
            let s = run(3, m, &heavy_plan(policy), &t, 20.0);
            let hs = heavies(&s);
            assert_eq!(hs.len(), n, "{policy:?}");
            assert_eq!(hs.iter().map(|h| h.m_h).sum::<f64>(), sum_m);
            for (h, (ex, c, mh)) in hs.iter().zip(want) {
                assert!(close(h.exec, *ex, 1e-6), "{} vs {ex}", h.exec);
                assert!(close(h.combo_before, *c, 1e-6), "{} vs {c}", h.combo_before);
                assert_eq!(h.m_h, *mh);
            }
            s
        };
        for policy in [HeavyPolicy::FullRegen, HeavyPolicy::BackToBack] {
            let s = check(
                tv05_m(0.55, 0.5),
                policy,
                &[
                    (0.75, 220.0, 12.0),
                    (3.072581, 140.0, 8.0),
                    (5.395161, 140.0, 8.0),
                    (7.717742, 140.0, 8.0),
                ],
                9,
                76.0,
            );
            assert!(close(heavies(&s)[8].exec, 19.330645, 1e-6));
        }
        let s = check(
            tv05_m(2.0, 0.5),
            HeavyPolicy::FullRegen,
            &[
                (0.75, 220.0, 12.0),
                (2.3125, 140.0, 8.0),
                (4.0625, 140.0, 8.0),
                (5.8125, 140.0, 8.0),
            ],
            12,
            100.0,
        );
        assert!(close(heavies(&s)[11].exec, 19.8125, 1e-9));
        let s = check(
            tv05_m(2.0, 0.5),
            HeavyPolicy::BackToBack,
            &[
                (0.75, 220.0, 12.0),
                (2.3125, 140.0, 8.0),
                (3.875, 132.5, 7.0),
                (5.4375, 128.75, 7.0),
            ],
            13,
            97.0,
        );
        let last = heavies(&s)[12];
        assert!(close(last.exec, 19.5, 1e-9));
        assert!(close(last.combo_before, 125.0073242, 1e-9));
        check(
            tv05_m(0.55, 0.9),
            HeavyPolicy::BackToBack,
            &[
                (0.75, 220.0, 12.0),
                (3.072581, 198.0, 10.0),
                (5.395161, 178.2, 9.0),
                (7.717742, 160.38, 9.0),
                (10.040323, 144.342, 8.0),
                (12.362903, 140.0, 8.0),
            ],
            9,
            80.0,
        );
        // The heavy strikes: kind heavy, H_j = 5 (Nikana), M_h on damage, the heavy flag, alternating h, n_anim 0.
        let s = run(
            3,
            tv05_m(0.55, 0.5),
            &heavy_plan(HeavyPolicy::FullRegen),
            &t,
            20.0,
        );
        let r = &s.shots[0];
        let hit = r.melee.expect("hit");
        assert_eq!(r.attack, AttackIdx(3));
        assert_eq!(
            (hit.kind, hit.heavy, hit.m, hit.m_b),
            (MeleeKind::Heavy, 1, 12.0, 12.0)
        );
        assert_eq!(r.strike_mult, 5.0);
        assert!(r.flags.contains(ShotFlags::HEAVY) && r.flags.contains(ShotFlags::MELEE_CONTACT));
        assert_eq!(s.shots[1].melee.map(|m| m.heavy), Some(2));
        assert_eq!(hit.gain, 0.0);
        assert_eq!(hit.forced[StatusType::SLA.index()], 1.0);
    }

    #[test]
    fn melee_tv_07_06_power_spike_and_idle_expiry() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let p = plan(PlanKind::LightLoop, ComboType::Neutral);
        for (d_cb, zero_at) in [(5.0, 220.0), (17.0, 748.0)] {
            let m = MeleeResolved {
                power_spike: 5.0,
                combo_dur: d_cb,
                ..mr()
            };
            let mut g = Gen::new(inputs(0, m), &p, &t, 1e4);
            // c = 220 after a gain at t = 0 that started the timer.
            g.c = 220.0;
            g.timer = Some(d_cb);
            if d_cb == 5.0 {
                for (at, c) in [(4.99, 220.0), (5.0, 215.0), (100.0, 120.0), (219.99, 5.0)] {
                    g.advance(at);
                    assert_eq!(g.c, c, "at {at}");
                }
            }
            g.advance(zero_at - 0.01);
            assert_eq!(g.c, 5.0);
            g.advance(zero_at);
            assert_eq!(g.c, 0.0, "0 at {zero_at} s (44 expiries)");
            assert_eq!(g.timer, None);
        }
        // Without that gain (a T-09 start count and no action) the timer never starts.
        let p9 = MeleePlan {
            m_start: Some(12.0),
            ..p
        };
        let mut g = Gen::new(inputs(0, mr()), &p9, &t, 1e4);
        g.advance(1000.0);
        assert_eq!(g.c, 220.0);
    }

    #[test]
    fn melee_tv_07_13_build_and_spend() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let p = MeleePlan {
            k: 12.0,
            ..plan(PlanKind::BuildSpend, ComboType::Neutral)
        };
        let s = run(0, nikana_m(1.45), &p, &t, 20.0);
        let hs = heavies(&s);
        assert_eq!(hs.len(), 1);
        let h = hs[0];
        assert!(close(h.input, 11.387755, 1e-6));
        assert!(close(h.exec, 11.887755, 1e-6));
        assert_eq!((h.combo_before, h.m_h), (220.0, 12.0));
        let heavy_hit = s
            .shots
            .iter()
            .find(|r| kind(r) == MeleeKind::Heavy)
            .and_then(|r| r.melee)
            .expect("heavy strike");
        assert_eq!(heavy_hit.n_anim, 10, "59 light inputs");
        let lights = light_shots(&s);
        assert_eq!(lights.len(), 154);
        assert!(
            close(lights[93].fire, 12.622449, 1e-6),
            "light restarts at input 1"
        );
        assert_eq!(lights[93].melee.map(|m| m.input), Some(0));
        assert_eq!(lights.iter().map(|r| r.strike_mult).sum::<f64>(), 364.0);
        assert_eq!(count_after(&s), 144.0);
    }

    #[test]
    fn melee_tv_07_14_tennokai_plan() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let m = MeleeResolved {
            tennokai_every: 4,
            ..nikana_m(1.45)
        };
        let s = run(
            0,
            m,
            &plan(PlanKind::Tennokai, ComboType::Neutral),
            &t,
            20.0,
        );
        let hs = heavies(&s);
        let want = [
            (1.234694, 13.0, 1.0),
            (3.204082, 26.0, 2.0),
            (5.173469, 39.0, 2.0),
            (7.142857, 52.0, 3.0),
            (9.112245, 65.0, 4.0),
            (11.081633, 78.0, 4.0),
            (13.051020, 91.0, 5.0),
            (15.020408, 104.0, 6.0),
            (16.989796, 117.0, 6.0),
            (18.959184, 130.0, 7.0),
        ];
        assert_eq!(hs.len(), want.len());
        for (h, (ex, c, mh)) in hs.iter().zip(want) {
            assert!(close(h.exec, ex, 1e-6));
            assert!(close(h.combo_before, c, 1e-9));
            assert_eq!(h.m_h, mh);
            assert!(h.tennokai, "inside the window: no spending");
            assert_eq!(h.combo_after, h.combo_before);
        }
        assert!(close(hs[0].input, 0.734694, 1e-6));
        assert_eq!(light_shots(&s).len(), 63);
        assert!(close(count_after(&s), 137.0, 1e-9));
        let tk = s
            .shots
            .iter()
            .filter(|r| kind(r) == MeleeKind::Heavy)
            .all(|r| r.flags.contains(ShotFlags::TENNOKAI));
        assert!(tk);
    }

    #[test]
    fn melee_tv_07_19_slam_and_heavy_slam() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        // slam_loop: one slam per T_slam, gain +1, no spending, no combo multiplier.
        let s = run(
            1,
            mr(),
            &plan(PlanKind::SlamLoop, ComboType::Neutral),
            &t,
            2.5,
        );
        assert_eq!(s.shots.len(), 3);
        let r = &s.shots[1];
        assert_eq!(
            (r.fire, r.attack, kind(r)),
            (1.0, AttackIdx(1), MeleeKind::Slam)
        );
        assert!(r.flags.contains(ShotFlags::SLAM) && r.flags.contains(ShotFlags::RADIAL));
        assert_eq!(r.melee.map(|m| (m.m, m.gain)), Some((1.0, 1.0)));
        assert_eq!(count_after(&s), 3.0);
        // heavy_slam_loop at c⁻ = 220: M_h = 12, spending with η, no wind-up.
        let p = MeleePlan {
            m_start: Some(12.0),
            ..plan(PlanKind::HeavySlamLoop, ComboType::Neutral)
        };
        let m = MeleeResolved {
            heavy_eff_slam: 0.5,
            initial_combo: 140.0,
            ..mr()
        };
        let s = run(2, m, &p, &t, 3.0);
        let hs = heavies(&s);
        assert_eq!(
            (hs[0].exec, hs[0].combo_before, hs[0].m_h),
            (0.0, 220.0, 12.0)
        );
        assert_eq!(hs[0].combo_after, 110.0);
        // τ_1 = max(0 + 1, 0 + 30/40) = 1; c⁻ = 140 (8×).
        assert_eq!((hs[1].exec, hs[1].m_h), (1.0, 8.0));
        let r = &s.shots[0];
        assert!(r.flags.contains(ShotFlags::HEAVY) && r.flags.contains(ShotFlags::SLAM));
        assert_eq!(
            r.melee.map(|m| (m.kind, m.m, m.gain)),
            Some((MeleeKind::HeavySlam, 12.0, 0.0))
        );
        // The vector's arithmetic (540 Impact slam, 810 Blast heavy slam; PPP 1.65, Killing Blow 1.20 on the heavy
        // slam, M_slam 3; CC 0.40 with True Steel doubled; Q(2.5) × 1.9).
        assert!(close(540.0 * 2.65 * 3.0, 4293.0, 1e-12));
        let y = 810.0 * 3.85;
        assert!(close(y * 3.0 * 12.0, 112266.0, 1e-12));
        let q = f64::from((320.0_f32 * 32.0) / 4095.0);
        let cdm = q * 1.9;
        let ec = 1.0 + 1.36 * (cdm - 1.0);
        assert!(close(ec, 6.1015777645, 1e-9));
        assert!(close(y * 36.0 * ec, 684999.7293, 1e-9));
        assert!(close((810.0 + 30.0) * 3.85 * 36.0, 116424.0, 1e-12));
        assert!(close((810.0 + 90.0) * 3.85 * 36.0, 124740.0, 1e-12));
    }

    /// The glaive with a `Charged Throw Bounce Explosion` attack added (the fixture has none).
    fn glaive_bundle() -> (Bundle, Weapon) {
        let mut b = mini_bundle();
        let mut w = weapon_by_slug(&b, "LightGlaiveWeapon").clone();
        let mut bounce = w.attacks[3].clone();
        bounce.roles = AttackRoles::RADIAL | AttackRoles::EXPLOSION | AttackRoles::CHARGED;
        bounce.key.idx = 6;
        bounce.name = NameKey("bounce".into());
        w.attacks.push(bounce);
        let i = w.id.idx();
        b.weapons[i] = w.clone();
        (b, w)
    }

    #[test]
    fn melee_tv_07_20_glaive_cycle() {
        let (b, w) = glaive_bundle();
        let t = resolve_combo_tables(&b, &w, None);
        let p = plan(PlanKind::GlaiveCycle, ComboType::Neutral);
        // Killing Blow ΣWU 0.60: CT_g = 1.192 / 1.6 = 0.745 s.
        let m = MeleeResolved {
            wind_up_speed: 1.6,
            ..mr()
        };
        let s = run(2, m, &p, &t, 20.0);
        let hs = heavies(&s);
        assert_eq!(hs.len(), 26);
        for (k, h) in hs.iter().enumerate() {
            assert!(close(h.exec, 0.745 * (k + 1) as f64, 1e-9));
            assert_eq!((h.combo_before, h.m_h), (1.0, 1.0));
        }
        let throws: Vec<u8> = s
            .shots
            .iter()
            .filter(|r| kind(r) == MeleeKind::Thrown)
            .map(|r| r.melee.map_or(0, |m| m.n_thr))
            .collect();
        assert_eq!(throws, (1..=26).collect::<Vec<u8>>());
        // IC 140: the regeneration wait 3.5 s; each detonation sees 140 + 1 = 141 (8×).
        let m = MeleeResolved {
            wind_up_speed: 1.6,
            initial_combo: 140.0,
            ..mr()
        };
        let hs = heavies(&run(2, m, &p, &t, 20.0));
        let execs: Vec<f64> = hs.iter().map(|h| h.exec).collect();
        for (a, b) in execs.iter().zip([0.745, 4.99, 9.235, 13.48, 17.725]) {
            assert!(close(*a, b, 1e-9));
        }
        assert_eq!(execs.len(), 5);
        assert!(hs.iter().all(|h| h.combo_before == 141.0 && h.m_h == 8.0));
        // Volatile Rebound rank 1: one bounce explosion with weight 0.5 per throw, after the hit, before the
        // detonation; no M, no spending.
        let m = MeleeResolved {
            wind_up_speed: 1.6,
            p_vol: 0.5,
            ..mr()
        };
        let s = run(2, m, &p, &t, 1.0);
        let k: Vec<(MeleeKind, f64, f64)> = s
            .shots
            .iter()
            .map(|r| (kind(r), r.weight, r.melee.map_or(0.0, |m| m.m)))
            .collect();
        assert_eq!(
            k,
            [
                (MeleeKind::Thrown, 1.0, 1.0),
                (MeleeKind::Explosion, 0.5, 1.0),
                (MeleeKind::Explosion, 1.0, 1.0)
            ]
        );
        assert_eq!(s.shots[1].attack, AttackIdx(6));
        assert!(s.shots[0].flags.contains(ShotFlags::ANIM_READ));
        assert!(s.shots[2].flags.contains(ShotFlags::HEAVY));
    }

    #[test]
    fn melee_tv_07_21_exalted_fixed_stance_and_a_missing_light_combo() {
        // An exalted weapon (class Exalted Weapon) on the fixture's stance table: its FromWeapon combos are accepted.
        let mut b = mini_bundle();
        let mut w = weapon_by_slug(&b, "PrimeNikana").clone();
        {
            let md = w.melee.as_mut().expect("melee");
            md.class = MeleeClass::ExaltedWeapon;
            md.fixed_stance = Some(StanceId(0));
            md.stanceless = ComboTableId(0);
        }
        b.weapons[w.id.idx()] = w.clone();
        let t = resolve_combo_tables(&b, &w, None);
        let heavy = t.combo(ComboType::Heavy).expect("heavy");
        assert!(
            std::ptr::eq(heavy, &b.combo_tables[0].combos[9]),
            "the stance's FromWeapon copy"
        );
        assert!(std::ptr::eq(
            t.combo(ComboType::Neutral).expect("neutral"),
            &b.combo_tables[0].combos[0]
        ));
        // Exalted stances read every column from their own row (Blind Justice: Neutral 0.58, no Heavy cell: 1.0).
        assert_eq!(t.co_ratio(ComboType::Neutral, 0), 0.58);
        assert_eq!(t.co_ratio(ComboType::Heavy, 0), 1.0);
        let own = crate::compile::melee::resolve_combo_refs(&b, &w, None);
        assert_eq!(
            own.co_rows[ComboType::Heavy.index()],
            own.co_rows[ComboType::Neutral.index()]
        );
        assert!(own.co_rows[ComboType::Slide.index()].is_some());
        // A weapon whose stanceless table has no Neutral (Bayonet): the light loop runs as cycle_loop at 1/AS.
        let mut b = mini_bundle();
        b.combo_tables[1].combos.remove(0);
        let w = weapon_by_slug(&b, "PrimeNikana").clone();
        let t = resolve_combo_tables(&b, &w, None);
        assert!(t.combo(ComboType::Neutral).is_none());
        let m = MeleeResolved {
            as_bonus: 0.25,
            ..mr()
        };
        let s = run(
            0,
            m,
            &plan(PlanKind::LightLoop, ComboType::Neutral),
            &t,
            3.0,
        );
        // FR 1.08 (the attack's data) × 1.25 = 1.35/s.
        assert!(s.shots.iter().all(|r| kind(r) == MeleeKind::Cycle));
        assert!(close(s.shots[1].fire, 1.0 / 1.35, 1e-12));
        assert_eq!(s.shots.len(), 5);
    }

    /// A gunblade: Nikana Prime made a gunblade with a `Ranged Attack` (80 Blast × MS 10), the stanceless Gunblade
    /// Neutral of TV-07-09 ([100 % Ranged], [200 % × 2], [100 % Ranged × 2], D 2.5 s), heavies of two and one
    /// 400 % shots (TV-07-23), and the 9-C rows of the shots.
    fn gunblade_bundle() -> (Bundle, Weapon) {
        let mut b = mini_bundle();
        let mut w = weapon_by_slug(&b, "PrimeNikana").clone();
        let mut ra = w.attacks[0].clone();
        ra.roles = AttackRoles::empty();
        ra.multishot = 10.0;
        ra.key.idx = 4;
        ra.name = NameKey("ranged".into());
        w.attacks.push(ra);
        let strike = |input: u8, entry: u8, mult: f64, ty: StrikeType| Strike {
            input,
            entry,
            mult,
            ty,
            phys: [0.0; 3],
            procs: Default::default(),
            cc: Default::default(),
            status_mult: 1.0,
        };
        let mut table: ComboTable = b.combo_tables[1].clone();
        table.id = ComboTableId(u16::try_from(b.combo_tables.len()).expect("id"));
        table.source = ComboSource::Stanceless(MeleeClass::Gunblade);
        table.combos[0].duration = Some(2.5);
        table.combos[0].n_inputs = 3;
        table.combos[0].strikes = vec![
            strike(0, 0, 1.0, StrikeType::Ranged),
            strike(1, 0, 2.0, StrikeType::Plain),
            strike(1, 0, 2.0, StrikeType::Plain),
            strike(2, 0, 1.0, StrikeType::Ranged),
            strike(2, 0, 1.0, StrikeType::Ranged),
        ];
        b.combo_tables.push(table.clone());
        let row = |trigger: MeleeTriggerSource| MeleeTriggerRow {
            weapons: Vec::new(),
            trigger,
            attack: "Ranged Attack".into(),
            attack_idx: Some(AttackIdx(4)),
            count: TriggerCount::Hits,
            scaling: TriggerScaling::Scaled,
            heavy_combo: true,
            heavy_bonus: true,
            source: "test".into(),
        };
        {
            let md = w.melee.as_mut().expect("melee");
            md.class = MeleeClass::Gunblade;
            md.stanceless = table.id;
            md.triggers = [
                row(MeleeTriggerSource::ComboRanged {
                    combo: ComboType::Neutral,
                    input: None,
                }),
                row(MeleeTriggerSource::Heavy { h: None }),
            ]
            .into_iter()
            .collect();
            let shot = HeavyStrike {
                mult: 4.0,
                procs: Default::default(),
                cc: Default::default(),
                spawns: Some(AttackIdx(4)),
            };
            let heavy = md.heavy.as_mut().expect("heavy");
            heavy.hits = [
                [shot.clone(), shot.clone()].into_iter().collect(),
                [shot].into_iter().collect(),
            ];
        }
        b.weapons[w.id.idx()] = w.clone();
        (b, w)
    }

    #[test]
    fn melee_tv_07_09_gunblade_loop() {
        let (b, w) = gunblade_bundle();
        let t = resolve_combo_tables(&b, &w, None);
        let m = MeleeResolved {
            attack_speed: 55.0 / 60.0,
            tennokai_every: 4,
            ..mr()
        };
        let t_loop = 2.5 / (55.0 / 60.0);
        assert!(close(t_loop, 2.7272727, 1e-7));
        let p = plan(PlanKind::LightLoop, ComboType::Neutral);
        let mut g = Gen::new(inputs(0, m), &p, &t, t_loop - 1e-3);
        g.run();
        // Per loop: 3 shots of the Ranged Attack (s_j = 1, the pellet rule) and 2 melee strikes of 200 %.
        let shots: Vec<&ShotRec> = g
            .shots
            .iter()
            .filter(|r| kind(r) == MeleeKind::Ranged)
            .collect();
        assert_eq!(shots.len(), 3);
        assert!(
            shots
                .iter()
                .all(|r| r.attack == AttackIdx(4) && r.strike_mult == 1.0)
        );
        assert!(
            shots
                .iter()
                .all(|r| r.melee.is_some_and(|m| m.gunblade_pellets && m.gain == 1.0))
        );
        assert_eq!(light_shots_g(&g.shots), 2);
        // Combo gain per loop: 30 pellets + 2 + 2 = 34.
        assert_eq!(g.c, 34.0);
        // Tennokai events per loop: input 1's shot, input 2, two shots of input 3 = 4: a window opened at the last.
        assert!(close(
            g.tk_window.expect("window"),
            4.0 * t_loop / 5.0,
            1e-12
        ));
        // Per-loop damage: 3 × 800 + 2 × 410.75 = 3221.5 HP, 1181.2167 HP/s.
        let per = 3.0 * 80.0 * 10.0 + 2.0 * 2.0 * 212.0 * 31.0 / 32.0;
        assert!(close(per, 3221.5, 1e-12));
        assert!(close(per / t_loop, 1181.2167, 1e-7));
    }

    fn light_shots_g(shots: &[ShotRec]) -> usize {
        shots.iter().filter(|r| kind(r) == MeleeKind::Light).count()
    }

    #[test]
    fn melee_tv_07_23_gunblade_heavy_shots() {
        let (b, w) = gunblade_bundle();
        let t = resolve_combo_tables(&b, &w, None);
        let p = MeleePlan {
            m_start: Some(12.0),
            ..plan(PlanKind::HeavyLoop, ComboType::Neutral)
        };
        let s = run(3, mr(), &p, &t, 0.6);
        // Heavy 1 = 2 shots at 400 % (s_j = 4), × M_h, hitscan: the heavy flag; no gain; no melee strike.
        assert_eq!(s.shots.len(), 2);
        for r in &s.shots {
            let h = r.melee.expect("hit");
            assert_eq!((r.attack, r.strike_mult), (AttackIdx(4), 4.0));
            assert_eq!(
                (h.kind, h.m, h.heavy, h.gain),
                (MeleeKind::Ranged, 12.0, 1, 0.0)
            );
            assert!(h.gunblade_pellets && r.flags.contains(ShotFlags::HEAVY));
        }
        // The vector: per pellet Y = 320 × 2.2 = 704, × 12 = 8,448; CC 0.24 × 3.40; Q(2.2) code 282.
        let q = f64::from((282.0_f32 * 32.0) / 4095.0);
        assert!(close(q, 2.2036631107, 1e-9));
        let ec = 1.0 + 0.816 * (q - 1.0);
        assert!(close(ec, 1.9821890984, 1e-9));
        assert!(close(8448.0 * ec * 20.0, 334910.6701, 1e-9));
        let ec = 1.0 + 0.528 * (q - 1.0);
        assert!(close(3840.0 * ec * 20.0, 125609.0206, 1e-9));
    }

    #[test]
    fn melee_tv_07_24_blood_rush_reads_the_count_before_consumption() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let p = MeleePlan {
            k: 12.0,
            m_start: Some(12.0),
            ..plan(PlanKind::BuildSpend, ComboType::Neutral)
        };
        let s = run(0, nikana_m(0.0), &p, &t, 3.0);
        let heavy = s
            .shots
            .iter()
            .find(|r| kind(r) == MeleeKind::Heavy)
            .expect("heavy");
        assert!(heavy.combo >= 220.0);
        assert_eq!(heavy.melee.map(|m| m.m_b), Some(12.0));
        let next = s
            .shots
            .iter()
            .find(|r| kind(r) == MeleeKind::Light && r.fire > heavy.fire)
            .expect("next light strike");
        assert_eq!((next.combo, next.melee.map(|m| m.m_b)), (0.0, Some(1.0)));
        let cc = |mb: f64, ts: f64| 0.28 * (1.0 + ts + 0.4 * (mb - 1.0));
        assert!(close(cc(12.0, 2.4), 2.184, 1e-12));
        assert!(close(cc(1.0, 2.4), 0.952, 1e-12));
        assert!(close(cc(1.0, 1.2), 0.616, 1e-12));
    }

    #[test]
    fn melee_tv_07_25_relentless_combination_events() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let p = plan(PlanKind::LightLoop, ComboType::Neutral);
        for (p_rc, p_gain, total) in [(1.0, 1.0, 5.04), (0.25, 1.0, 1.26), (1.0, 0.439, 2.21256)] {
            let m = MeleeResolved {
                p_rc,
                p_acc: 0.2,
                p_gain,
                ..mr()
            };
            let mut g = Gen::new(inputs(0, m), &p, &t, 10.0);
            g.queue_rc(0.0, 0.6);
            g.advance(5.99);
            assert!(g.c < total);
            g.advance(6.0);
            assert!(close(g.c, total, 1e-12), "{} vs {total}", g.c);
            assert!(g.rc.is_empty());
        }
        // A heavy's Slash procs count after its spend: η = 0 from 220, then the application event 0.72.
        let m = MeleeResolved {
            p_rc: 1.0,
            p_acc: 0.2,
            ..mr()
        };
        let mut inp = inputs(3, m);
        inp.slash = 0.6;
        let p = MeleePlan {
            m_start: Some(12.0),
            ..plan(PlanKind::HeavyLoop, ComboType::Neutral)
        };
        let mut g = Gen::new(inp, &p, &t, 10.0);
        g.heavy(0.0).expect("heavy");
        // The fixture heavy forces one Slash proc: π = 0.6 + 1.
        assert!(close(g.c, 1.6 * 1.2, 1e-12), "{}", g.c);
        assert_eq!(g.rc.len(), 6);
    }

    #[test]
    fn melee_tv_07_27_expiry_during_regeneration() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let m = MeleeResolved {
            initial_combo: 220.0,
            heavy_eff: 0.0,
            ..tv05_m(0.55, 0.0)
        };
        let p = heavy_plan(HeavyPolicy::FullRegen);
        let mut g = Gen::new(inputs(3, m), &p, &t, 20.0);
        g.heavy(0.0).expect("first heavy");
        assert_eq!(g.timer, Some(3.25));
        for (at, c) in [(3.0, 90.0), (3.25, 100.0), (3.5, 110.0), (6.25, 220.0)] {
            g.advance(at);
            assert!(close(g.c, c, 1e-9), "c({at}) = {}", g.c);
        }
        let hs = heavies(&run(3, m, &p, &t, 20.0));
        let ex: Vec<f64> = hs.iter().map(|h| h.exec).collect();
        assert_eq!(ex, [0.75, 6.25, 11.75, 17.25]);
        assert!(hs.iter().all(|h| h.combo_before == 220.0 && h.m_h == 12.0));
        let hs = heavies(&run(3, m, &heavy_plan(HeavyPolicy::BackToBack), &t, 20.0));
        assert_eq!(hs.len(), 9);
        assert_eq!(hs.iter().map(|h| h.m_h).sum::<f64>(), 52.0);
        assert!(
            hs[1..]
                .iter()
                .all(|h| close(h.combo_before, 92.903226, 1e-6) && h.m_h == 5.0)
        );
    }

    #[test]
    fn melee_tv_07_28_steady_state_of_a_heavy_plan() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let m = tv05_m(2.0, 0.5);
        let p = heavy_plan(HeavyPolicy::BackToBack);
        let st = steady_inputs(inputs(3, m), &p, &t);
        assert_eq!(st.closed_mb, None);
        let (first, rep) = st.period.expect("period");
        assert!(close(first, 57.0, 1e-9) && close(rep, 60.125, 1e-9));
        assert!(close(rep - first, 3.125, 1e-9));
        let hs = heavies(&st.schedule);
        // Heavies 37 (h = 1) and 38 (h = 2), both 7×; c̄⁻ of heavy n ≥ 2 is 125 + 15·2^−(n−2).
        let in_period: Vec<&HeavyRec> = hs
            .iter()
            .filter(|h| h.exec >= first - 1e-9 && h.exec < rep)
            .collect();
        assert_eq!(in_period.len(), 2);
        assert_eq!((in_period[0].h, in_period[1].h), (1, 2));
        assert!(in_period.iter().all(|h| h.m_h == 7.0));
        for (n, h) in hs.iter().enumerate().skip(1).take(10) {
            let want = 125.0 + 15.0 * 2f64.powi(-(n as i32 - 1));
            assert!(close(h.combo_before, want, 1e-12));
        }
        // The timer remaining at every execution from heavy 2 on is 1.6875 s on the grid.
        let mut g = Gen::new(inputs(3, m), &p, &t, 20.0);
        let mut tau = 0.0;
        for k in 0..5 {
            let ex = tau + m.wind_up;
            tau = g.heavy(tau).expect("heavy");
            if k >= 1 {
                // `heavy` refreshed the timer at ex; before that it held ex + 1.6875 (frozen during the wind-up).
                assert_eq!(grid(g.timer.expect("timer")) - grid(ex), 2_500_000);
            }
        }
        let mut g = Gen::new(inputs(3, m), &p, &t, 20.0);
        g.keys = Some(KeyRecorder::default());
        let mut tau = 0.0;
        for _ in 0..3 {
            tau = g.heavy(tau).expect("heavy");
        }
        let rec = g.keys.as_ref().expect("keys");
        let timers: Vec<Option<i64>> = {
            let mut v: Vec<(&StateKey, &f64)> = rec.seen.iter().collect();
            v.sort_by(|a, b| a.1.total_cmp(b.1));
            v.iter().map(|(k, _)| k.timer).collect()
        };
        assert_eq!(timers, [None, Some(1_687_500), Some(1_687_500)]);
        // dps_burst with TV-07-03's expected damage per heavy at M = 7.
        let per = 6237.0 * 7.0 * 6.1015777645;
        assert!(close(per, 266388.7836, 1e-9));
        assert!(close(2.0 * per / 3.125, 170488.8215, 1e-9));
    }

    /// The stanceless Hammer Neutral of TV-07-31 on the fixture's stanceless Nikana table: [400 % Slam],
    /// [300 % Sweep, 300 % Slam], [400 % Slam], D_K = 2.5094318 s.
    fn hammer_tables(b: &mut Bundle) {
        let s = |input, entry, mult, ty| Strike {
            input,
            entry,
            mult,
            ty,
            phys: [0.0; 3],
            procs: Default::default(),
            cc: Default::default(),
            status_mult: 1.0,
        };
        let c = &mut b.combo_tables[1].combos[0];
        c.duration = Some(2.5094318);
        c.n_inputs = 3;
        c.strikes = vec![
            s(0, 0, 4.0, StrikeType::Slam),
            s(1, 0, 3.0, StrikeType::Sweep),
            s(1, 1, 3.0, StrikeType::Slam),
            s(2, 0, 4.0, StrikeType::Slam),
        ];
    }

    #[test]
    fn melee_tv_07_31_light_loop_steady_state_with_sparse_gains() {
        let mut b = mini_bundle();
        hammer_tables(&mut b);
        let w = weapon_by_slug(&b, "PrimeNikana").clone();
        let t = resolve_combo_tables(&b, &w, None);
        let p = plan(PlanKind::LightLoop, ComboType::Neutral);
        let m = |as_: f64, d_cb: f64| MeleeResolved {
            attack_speed: as_,
            combo_dur: d_cb,
            ..mr()
        };
        // AS 0.8, D_cb 2.5 (Corrupt Charge): gap_max = T_loop ≥ D_cb, so the periodic rule.
        let st = steady_inputs(inputs(0, m(0.8, 2.5)), &p, &t);
        assert_eq!(st.closed_mb, None);
        let t_loop = 2.5094318 / 0.8;
        assert!(close(t_loop, 3.1367898, 1e-7));
        let (first, rep) = st.period.expect("period");
        assert!(
            close(first, t_loop, 1e-9),
            "the key repeats from the second loop start"
        );
        assert!(close(rep - first, t_loop, 1e-9));
        let period: Vec<&ShotRec> = st
            .schedule
            .shots
            .iter()
            .filter(|r| r.fire >= first - 1e-9)
            .collect();
        assert!(period.iter().all(|r| r.melee.is_some_and(|m| m.m_b == 1.0)));
        // Only the Sweep gains (3 points); the Slam parts carry no damage weight.
        let gaining: Vec<f64> = period
            .iter()
            .map(|r| r.melee.map_or(0.0, |m| m.gain))
            .filter(|g| *g > 0.0)
            .collect();
        assert_eq!(gaining, [3.0]);
        assert_eq!(period.iter().filter(|r| r.weight == 0.0).count(), 3);
        // D_cb 5: the closed form, steady M_b = 12; AS 1.28: T_loop 1.9604936 < 2.5, closed form.
        assert_eq!(
            steady_inputs(inputs(0, m(0.8, 5.0)), &p, &t).closed_mb,
            Some(12.0)
        );
        assert!(close(2.5094318 / 1.28, 1.9604936, 1e-7));
        assert_eq!(
            steady_inputs(inputs(0, m(1.28, 2.5)), &p, &t).closed_mb,
            Some(12.0)
        );
        // The 74th gain (at 229.770 s) reaches 222.
        let s = run(0, m(0.8, 5.0), &p, &t, 230.0);
        let gains: Vec<&ShotRec> = s
            .shots
            .iter()
            .filter(|r| r.melee.is_some_and(|m| m.gain > 0.0))
            .collect();
        assert!(close(gains[73].fire, 229.770, 1e-5));
        assert_eq!(gains[73].combo + 3.0, 222.0);
        // T-10 fixes the steady M_b; no gain at all gives M_b(IC).
        let p10 = MeleePlan {
            light_combo_fixed: Some(6.0),
            ..p
        };
        assert_eq!(
            steady_inputs(inputs(0, m(0.8, 2.5)), &p10, &t).closed_mb,
            Some(6.0)
        );
        let none = MeleeResolved {
            p_gain: 0.0,
            initial_combo: 45.0,
            ..m(0.8, 2.5)
        };
        assert_eq!(steady_inputs(inputs(0, none), &p, &t).closed_mb, Some(3.0));
    }

    #[test]
    fn melee_tv_07_03_heavy_damage_inputs() {
        // Fragor Prime Hammer heavy 1: H = 6 at c⁻ in [140, 160): M_h = 8, the heavy flag for the crit doubling.
        let mut b = mini_bundle();
        let mut w = weapon_by_slug(&b, "PrimeNikana").clone();
        if let Some(h) = w.melee.as_mut().and_then(|m| m.heavy.as_mut()) {
            for list in h.hits.iter_mut() {
                for s in list.iter_mut() {
                    s.mult = 6.0;
                }
            }
        }
        b.weapons[w.id.idx()] = w.clone();
        let t = resolve_combo_tables(&b, &w, None);
        let m = MeleeResolved {
            initial_combo: 140.0,
            ..mr()
        };
        let s = run(
            3,
            m,
            &plan(PlanKind::HeavyLoop, ComboType::Neutral),
            &t,
            1.0,
        );
        let r = &s.shots[0];
        assert_eq!((r.strike_mult, r.melee.map(|m| m.m)), (6.0, Some(8.0)));
        assert!(r.flags.contains(ShotFlags::HEAVY));
        // The vector: Y = 6 × 270 × 3.85 = 6237 per M; 49,896 at M = 8; CC 1.36; E[damage] 304,444.3241.
        let (base, b_ref) = crate::resolve::melee::melee_instance_base(
            &{
                let mut v = [0.0; wfd_model::N_DT];
                v[0] = 189.0;
                v[1] = 40.5;
                v[2] = 40.5;
                v
            },
            &[0.0; wfd_model::N_DT],
            270.0,
            6.0,
            true,
        );
        assert_eq!(b_ref, 1620.0);
        let y = base.iter().sum::<f64>() * 3.85;
        assert!(close(y, 6237.0, 1e-12));
        assert!(close(y * 8.0, 49896.0, 1e-12));
        let q = f64::from((320.0_f32 * 32.0) / 4095.0);
        let ec = 1.0 + 1.36 * (q * 1.9 - 1.0);
        assert!(close(y * 8.0 * ec, 304444.3241, 1e-9));
        assert!(close(y * 12.0 * ec, 456666.4862, 1e-9));
    }

    #[test]
    fn melee_plan_slide_loop() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        // Blind Justice's own Slide: 4 strikes over 0.91 s, the Lifted proc on the third.
        let p = plan(PlanKind::SlideLoop, ComboType::Slide);
        let s = run(0, mr(), &p, &t, 0.9);
        assert_eq!(s.shots.len(), 4);
        assert!(
            s.shots
                .iter()
                .all(|r| kind(r) == MeleeKind::Slide && r.flags.contains(ShotFlags::SLIDE))
        );
        assert!(close(s.shots[1].fire, 0.91 / 4.0, 1e-12));
        assert_eq!(
            s.shots[2].melee.map(|m| m.forced[StatusType::LIF.index()]),
            Some(1.0)
        );
        assert!(close(s.cycle.t_loop, 0.91, 1e-12));
    }

    #[test]
    fn melee_plan_cycle_loop_and_data_attack_loop() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "AHBoltace");
        let t = resolve_combo_tables(&b, w, None);
        // cycle_loop: one 100 % strike every 1/AS of the Normal Attack's FireRate (1.08), gain 1.
        let s = run(
            0,
            mr(),
            &plan(PlanKind::CycleLoop, ComboType::Neutral),
            &t,
            2.0,
        );
        assert_eq!(s.shots.len(), 3);
        assert!(close(s.shots[1].fire, 1.0 / 1.08, 1e-12));
        assert_eq!(
            s.shots[0].melee.map(|m| (m.kind, m.gain)),
            Some((MeleeKind::Cycle, 1.0))
        );
        assert_eq!(count_after(&s), 3.0);
        // data_attack_loop of the Stormpath slide attack: every 1 / FireRate, no gain, no M.
        let s = run(
            1,
            mr(),
            &plan(PlanKind::DataAttackLoop, ComboType::Neutral),
            &t,
            2.0,
        );
        assert_eq!(s.shots.len(), 3);
        assert!(s.shots.iter().all(|r| {
            r.attack == AttackIdx(1)
                && r.melee
                    .is_some_and(|m| m.kind == MeleeKind::Data && m.gain == 0.0 && m.m == 1.0)
        }));
        assert!(s.melee.as_ref().is_some_and(|m| m.combo.is_empty()));
        // A user T_cyc.
        let p = MeleePlan {
            t_cyc: Some(0.5),
            ..plan(PlanKind::DataAttackLoop, ComboType::Neutral)
        };
        assert_eq!(run(1, mr(), &p, &t, 2.0).shots.len(), 5);
    }

    #[test]
    fn melee_event_bound_counts_and_rejects() {
        let b = mini_bundle();
        let w = weapon_by_slug(&b, "PrimeNikana");
        let t = resolve_combo_tables(&b, w, Some(StanceId(0)));
        let m = nikana_m(1.45);
        let p = plan(PlanKind::LightLoop, ComboType::Neutral);
        let n = event_bound_inputs(inputs(0, m), &p, &t, 20.0).expect("bound");
        let s = run(0, m, &p, &t, 20.0);
        assert!(n >= s.shots.len() as u64 && n < 2 * s.shots.len() as u64 + 16);
        // A zero period is too long (never an endless loop).
        let p0 = MeleePlan {
            t_slam: 0.0,
            ..plan(PlanKind::SlamLoop, ComboType::Neutral)
        };
        assert!(matches!(
            event_bound_inputs(inputs(1, m), &p0, &t, 20.0),
            Err(EngineError::ScheduleTooLong { .. })
        ));
        // A horizon × rate over 10^7.
        assert!(matches!(
            event_bound_inputs(inputs(0, m), &p, &t, 1e7),
            Err(EngineError::ScheduleTooLong { .. })
        ));
        // A heavy plan without T_sw (the fixture's heavy combos have no Duration): missing data.
        let mh = MeleeResolved {
            swing: f64::INFINITY,
            ..m
        };
        assert!(matches!(
            event_bound_inputs(
                inputs(3, mh),
                &plan(PlanKind::HeavyLoop, ComboType::Neutral),
                &t,
                20.0
            ),
            Err(EngineError::MissingData { .. })
        ));
        let hs = event_bound_inputs(inputs(3, m), &heavy_plan(HeavyPolicy::BackToBack), &t, 20.0)
            .expect("bound");
        assert!(
            hs >= heavies(&run(3, m, &heavy_plan(HeavyPolicy::BackToBack), &t, 20.0)).len() as u64
        );
    }
}
