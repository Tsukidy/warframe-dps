//! Firing stats (06 §5, §10): fire rate and its locks, charge time, bursts, magazine, ammo cost and efficiency, reload,
//! duty, beam ramp, spool, gauge-gated attacks (E-6.14a with T-42), effective fire rate; and the
//! [`ScheduleInputs`], every other per-attack input of the ranged schedule generator (06 E-6.11 and the variants it
//! names), because `ranged_schedule(ctx, ra, horizon)` reads no bundle. Owner: T08a.

use smallvec::SmallVec;
use wfd_model::{
    Attack, AttackIdx, AttackRoles, Falloff, KohmSpec, ReloadSpec, ShotType, Spool, StatKey,
    Trigger, Weapon, WeaponClass, WeaponSlot, WeaponTraits,
};

use crate::StageCtx;
use crate::assemble::AssembledWeapon;
use crate::spec_constants::{
    AMMO_EFF_CAP, ARITH_EPS, BATTERY_DELAY_FLOOR, BEAM_RAMP_START_DEFAULT, BEAM_RAMP_TIME_DEFAULT,
    CHARGE_DIVISOR_FLOOR, FIRE_RATE_FLOOR, KOHM_COST_DIVISOR, RELOAD_DIVISOR_FLOOR,
    SEMI_CAP_DEFAULT,
};
use crate::stats::StatVecF;

/// Largest number of child links of one firing attack (06 §9.1-§9.4). The longest chains of the data have three
/// links (Kuva Bramma, Zymos), a volley member one; a firing attack with more is a data error that the data build
/// reports (06 E-6.23 data-build check).
pub const MAX_CHILD_LINKS: usize = 8;

/// Largest number of members of one volley group (06 E-6.14b; the largest group of the data has six, Arbucep's
/// `1st Attack` … `6th Attack`); a group with more is a data error that the data build reports.
pub const MAX_VOLLEY_MEMBERS: usize = 8;

/// Largest number of own-event timing buffs of 06 §5.9 on one attack (Spring-Loaded Chamber family, Ready
/// Retaliation, …); a build with more is rejected at L2 (`compile_build`: `EngineError::UnsupportedMechanic` naming
/// the extra effect).
pub const MAX_TIMING_BUFFS: usize = 8;

/// Firing stats of one attack (06 §5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiringResolved {
    /// Trigger class (06 §4.2).
    pub trigger: Trigger,
    /// FR after mods and locks (06 §5.1, E-6.2).
    pub fire_rate: f64,
    /// FR_trig after the semi-auto cap (06 E-6.3). Addition to engine.md §4 (CONTRACTS.md T02a).
    pub fire_rate_trig: f64,
    /// Effective fire rate EFR (06 §10).
    pub efr: f64,
    /// Charge time CT (06 §5.3); 0 for attacks without charge.
    pub charge_time: f64,
    /// Shots per burst (1 without bursts).
    pub burst_count: u16,
    /// Delay between the shots of a burst (s).
    pub burst_delay: f64,
    /// Magazine N_mag (06 §5.5); `f64::INFINITY` without a magazine.
    pub magazine: f64,
    /// Ammo cost per shot (06 §5.6).
    pub ammo_cost: f64,
    /// Ammo efficiency AE (clamped, 06 §5.6).
    pub ammo_eff: f64,
    /// Reload time T_rel (06 §5.7) of a reload from empty with the static stats; the schedule recomputes it per
    /// reload from [`ScheduleInputs::reload`] (the by_round and regenerate styles depend on a_left, E-6.9).
    pub reload_time: f64,
    /// Magazine time T_mag (06 §10).
    pub t_mag: f64,
    /// Duty ρ = T_mag / (T_mag + T_rel) (06 §10).
    pub duty: f64,
    /// Beam ramp time (s; 0 = none).
    pub ramp_time: f64,
    /// Spool shots (0 = none, 06 §5.2).
    pub spool_shots: u32,
    /// Gauge-gated attack (06 §6.7, E-6.14a: no magazine cost, no steady metrics).
    pub gauge_gated: bool,
    /// T-42 gauge uses per minute u (set at L3 from the scenario; 0 = the first use only).
    pub gauge_uses_per_min: f64,
    /// Every other input of the ranged schedule generator. Addition to engine.md §4-§5 (CONTRACTS.md T02a).
    pub sched: ScheduleInputs,
}

/// The per-attack inputs of 06 E-6.11 and of the variants it names (06 §5.5-§5.9, §6.4-§6.8, §7, §8.4-§8.5, §9),
/// besides the resolved values of [`FiringResolved`]: `ranged_schedule(ctx, ra, horizon)` receives no bundle, so
/// everything it reads is here (fixed size, `Copy`).
///
/// Who fills what: [`firing_stats`] (T08a) fills the fields that come from the attack and weapon data and the stat
/// vector; L3 (`Engine::resolve`, T13) then sets the fields that come from the scenario's toggles (marked "L3, T-xx",
/// like `FiringResolved::gauge_uses_per_min`) and from the compiled build ([`ScheduleInputs::timing_buffs`]). The
/// roles in `ResolvedAttack.roles` mark the variants (`WHOLE_MAGAZINE`, `RETURNING`, `RELOAD_TRIGGERED`,
/// `GAUGE_GATED`, `INCARNON_FORM`), and `ResolvedAttack.hit_fraction` carries T-41.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduleInputs {
    /// Unmodded timing data and the static bucket sums, from which the generator re-evaluates FR, FR_trig, CT, BD,
    /// Mag, AE, c and T_rel at the points of 06 §5.9 while a timing buff is on.
    pub timing: TimingBase,
    /// 06 §5.9 own-event buffs of timing stats under `simulated` (on reload, on reload from empty, first shot, last
    /// shot), `timing_buffs[..n_timing_buffs]`, in canonical (item, effect) order. Filled at L3 from the compiled
    /// build's class (b) coefficients on timing slots; empty under `all_max` and `none` (their values are then in the
    /// static sums) and as returned by [`firing_stats`].
    pub timing_buffs: [TimingBuff; MAX_TIMING_BUFFS],
    /// Number of live entries of `timing_buffs`.
    pub n_timing_buffs: u8,
    /// Expected cost factor of an infinite-ammo state (06 §5.6, §5.9): 0 while the state is always on (exalted
    /// infinite weapons, Epitaph, a buff on under `all_max`), `1 − u` for a random or external trigger with uptime
    /// u (the first and last flags then follow the HUD counter of that expected cost, E-6.13), 1 otherwise.
    pub cost_factor: f64,
    /// Reload model (06 E-6.9) and reload lead (06 E-6.10).
    pub reload: ReloadInputs,
    /// Incarnon form (06 E-6.14); `None` for every other attack.
    pub form: Option<FormInputs>,
    /// Returning projectile (06 §6.4, role `RETURNING`): retrieval time T_ret, s_{i+1} = s_i + T_ret, no cost, no
    /// charge, no 1/FR lead; `None` otherwise.
    pub t_ret: Option<f64>,
    /// Volley group (06 E-6.14b); `None` outside a group. Every member carries the group's inputs (its steady
    /// values are the group's, "per member the same rate", E-6.26), but only the lead is scheduled: the lead's
    /// schedule holds the records of every member, and a non-lead member's own `ranged_schedule` is empty, as a
    /// reload-triggered attack's is (CONTRACTS.md "T08a").
    pub volley: Option<VolleyInputs>,
    /// Reload-triggered attacks fired at each reload start of this attack's schedule (06 §9.5); their child links
    /// are in `children` (root = the triggered attack), so this schedule emits their children too.
    pub on_reload: ReloadTriggered,
    /// Beam ramp start s_rmp (06 E-6.15; 0.2 default, per-weapon values); the ramp time is
    /// [`FiringResolved::ramp_time`].
    pub ramp_start: f64,
    /// Auto-spool (06 E-6.17); `None` without a spool. The spool shot count is [`FiringResolved::spool_shots`].
    pub spool: Option<SpoolInputs>,
    /// Kohm family pellet cap P_max (06 E-6.18; 12 or 5): n_k = min(P_max, 1 + k), c_k = max(1, n_k/3)·(1 − AE);
    /// 0 for every other attack.
    pub kohm_max_pellets: u8,
    /// Peacemaker (06 E-6.19); `None` otherwise.
    pub peacemaker: Option<PeacemakerInputs>,
    /// Sniper combo (06 E-6.16, E-6.16a); `None` for weapons without `SniperComboMin`.
    pub sniper: Option<SniperInputs>,
    /// Flight time h_i − s_i = d / v_proj with v_proj = ShotSpeed·(1 + ΣPS) at the T-27 distance d (06 E-6.22); 0
    /// for hitscan attacks, beams and d = 0. L3, T-27.
    pub flight_time: f64,
    /// A hitscan or beam attack beyond its `Range` at the T-27 distance (06 §8.4): still scheduled and spending ammo,
    /// no damage instance. L3, T-27.
    pub out_of_range: bool,
    /// Child links (06 E-6.23-E-6.25), `children[..n_children]`, every link after its parent link: the links of the
    /// firing attack (or of every volley member) and of the reload-triggered attacks of `on_reload` (06 §9.5).
    /// Zoom-only children whose zoom level is not active (T-38) are left out at L3 with
    /// [`ScheduleInputs::retain_children`].
    pub children: [ChildLink; MAX_CHILD_LINKS],
    /// Number of live entries of `children`.
    pub n_children: u8,
    /// Which shots carry the `first` flag (06 E-6.13): the HUD-counter rule, never (Incarnon forms, robotic
    /// weapons, the Vulklok, Vadarya Prime lightning strikes) or every shot (Epitaph, 06 §6.4). Addition of T08a
    /// (CONTRACTS.md "T08a"): the exceptions of E-6.13 are weapon facts that `ranged_schedule` cannot see.
    pub first_mark: FirstMark,
    /// The 06 §4.3 bow test (Class `Bow` or `WeaponTraits::BOW`), not in Incarnon form: EFR = 1/(CT + T_rel) and
    /// ρ = 1 (06 E-6.26, E-6.29). Addition of T08a (CONTRACTS.md "T08a").
    pub bow: bool,
}

/// The `first`-flag rule of a schedule (06 E-6.13). Addition of T08a.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FirstMark {
    /// `first(i)` = the HUD counter after shot i is Mag − 1, HUD counter = max(0, ceil(a_after − 1e-9)); an
    /// infinite-ammo state freezes the counter.
    #[default]
    Hud,
    /// Never set: Incarnon form attacks, robotic (companion) weapons and the Vulklok, Vadarya Prime lightning strikes.
    Never,
    /// Set on every shot: Epitaph (HUD counter 0 = Mag − 1 after each shot, 06 §6.4; UNVERIFIED, OQ-614).
    EveryShot,
}

/// Unmodded timing data and static bucket sums (06 E-6.1-E-6.9), the inputs of the re-evaluation at the points of
/// 06 §5.9.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimingBase {
    /// FR0, the data `FireRate` (`f64::INFINITY` for `math.huge`).
    pub fr0: f64,
    /// ΠM_fr, the static multiplicative fire-rate factors (06 §3); 1 under the lock.
    pub fire_mult: f64,
    /// FR_cap of SEMI (incl. Active) and DUPLEX (06 E-6.3); `f64::INFINITY` for the other classes.
    pub semi_cap: f64,
    /// Cannonade lock (06 E-6.1): ΣFR := 0 and ΠM_fr := 1, buff deltas included; CT = CT0, BD = BD0.
    pub fire_locked: bool,
    /// CT0 (s; 0 without charge).
    pub ct0: f64,
    /// Charge time not affected by mods (Phantasma, 06 E-6.4).
    pub charge_fixed: bool,
    /// BD0 (s).
    pub bd0: f64,
    /// Mag0 (rounds; kitguns: the assembled chamber value).
    pub mag0: f64,
    /// Magazine bonuses ignored: bows and Epitaph (Mag = 1) and Incarnon forms (Mag = Mag_inc), 06 E-6.6.
    pub mag_fixed: bool,
    /// cost0, the data `AmmoCost` (default 1).
    pub cost0: f64,
    /// The static bucket sums (every source active for the whole schedule).
    pub sums: TimingSums,
}

/// Bucket sums of the timing stats (06 E-6.1, E-6.4, E-6.6, E-6.7, E-6.9), static or as a buff's delta.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimingSums {
    /// ΣFR with the bow weighting (06 E-6.1) and the zoom level's change.
    pub fire: f64,
    /// Charge-rate bonus (`charge_rate`, 06 §5.3).
    pub charge: f64,
    /// ΣMag (fraction).
    pub magazine: f64,
    /// Mag+ (rounds).
    pub magazine_flat: f64,
    /// RS, the reload-speed bucket.
    pub reload: f64,
    /// ΣAE before the 0.75 clamp of E-6.7.
    pub ammo_eff: f64,
}

/// One 06 §5.9 timing buff: switched on by a schedule event of this attack, on for its duration.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimingBuff {
    /// The schedule event that switches it on.
    pub trigger: TimingTrigger,
    /// Duration (s); `f64::INFINITY` = until the magazine ends.
    pub duration: f64,
    /// Its additions to the timing sums while on (at max stacks).
    pub add: TimingSums,
}

/// The schedule events of 06 §5.9 that switch a timing buff on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TimingTrigger {
    /// On reload: starts at reload start and counts for the T_rel of that reload (Spring-Loaded Chamber family).
    #[default]
    Reload,
    /// On a reload from empty (a_left ≤ ε), including the T_rel of that reload (Ready Retaliation).
    ReloadFromEmpty,
    /// The first-shot mark of E-6.13.
    FirstShot,
    /// The last-shot mark of E-6.13.
    LastShot,
}

/// Reload model (06 E-6.9) and reload lead (06 E-6.10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReloadInputs {
    /// Reload style and its data.
    pub style: ReloadStyleInputs,
    /// δ_rel = 0 by data: data `ReloadDelay = 0` on a non-battery weapon (Vectis, Vectis Prime, Exergis) or a bow
    /// (06 E-6.10). A modded Mag = 1 also gives 0; the generator tests the evaluated Mag itself.
    pub no_lead: bool,
    /// `BurstReloadDelay`: the lead after a MAG_BURST that emptied the magazine (06 E-6.10); `None` without it.
    pub burst_reload_delay: Option<f64>,
    /// T-40 timed reload: the 1/r lead becomes 0 unless the style is regenerate (06 E-6.10). L3, T-40.
    pub timed_reload: bool,
}

/// Reload style (06 E-6.9; data `ReloadStyle`, absent = magazine, BATTERY with `ReloadRate` = regenerate).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReloadStyleInputs {
    /// Whole-magazine reload: T_rel = R0 / (1 + RS), 1 + RS clamped to ≥ 0.05.
    Magazine {
        /// R0 (s): the attack-level `Reload` when present, else the weapon's.
        r0: f64,
    },
    /// Per-shell reload: T_rel = (t_se + t_sh·n_load) / (1 + RS), n_load = Mag − max(0, floor(a_left + ε)).
    ByRound {
        /// t_se, the start and end time (s; 0 when the split is unknown).
        t_se: f64,
        /// t_sh, the time per shell (s; R0 / Mag0 when the split is unknown).
        t_sh: f64,
    },
    /// Battery: T_rel = δ_rech' + n_regen / ρ_rech, δ_rech' = max(min(δ0, 0.5), δ0 / (1 + RS)) with δ0 the empty or
    /// the normal delay, n_regen = Mag − a_left.
    Regenerate {
        /// δ0 after a shot with ammo left (`ReloadDelay`, falling back to the empty delay).
        delay: f64,
        /// δ0 from empty (`ReloadDelayEmpty`, falling back to the normal delay).
        delay_empty: f64,
        /// ρ_rech (rounds/s).
        rate: f64,
        /// Reload speed scales the delay (false for the Shedu exception: δ_rech' = δ0).
        rs_scales_delay: bool,
    },
    /// No reload (Epitaph, exalted infinite weapons, Incarnon forms).
    None,
}

/// Incarnon form (06 E-6.14): a separate magazine, no AE, no reload; the schedule ends when `can_fire` fails.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormInputs {
    /// Mag_inc, the shared form magazine.
    pub mag: f64,
    /// T_sw = T_rel of the weapon's normal form (E-6.9).
    pub t_sw: f64,
    /// T-39: the form's schedule starts at τ = T_sw. L3, T-39.
    pub switch_counted: bool,
}

/// Volley group (06 E-6.14b): one schedule for the group, each pull fires one instance of every member at the same
/// time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolleyInputs {
    /// The first member, whose trigger and fire rate time the group.
    pub lead: AttackIdx,
    /// Number of members.
    pub members: u8,
    /// The members in data order, `attacks[..members]` (`attacks[0]` = `lead`): the schedule emits one shot record
    /// per member and pull, anchored (member, i, j) (08 E-8.0), with each member's children. Addition, contract review
    /// ENG-20.
    pub attacks: [AttackIdx; MAX_VOLLEY_MEMBERS],
    /// Cost per pull: the sum of the members' costs.
    pub cost_per_pull: f64,
}

/// Reload-triggered attacks of a primary attack (06 §9.5): one instance at each reload start, "Reload From Empty" for
/// a reload from empty, "Partial Reload" otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReloadTriggered {
    /// The attack fired at a reload from empty.
    pub from_empty: Option<AttackIdx>,
    /// The attack fired at a partial reload.
    pub partial: Option<AttackIdx>,
}

/// Auto-spool cadence (06 E-6.17): r_k = FR·min(1, s_sp + k·Δ_sp), reset at every reload.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpoolInputs {
    /// s_sp (Kohm family: FR0(single) / FR0(full)).
    pub start: f64,
    /// Δ_sp, with the fallback (1 − s_sp)/(S_sp − 1) applied.
    pub step: f64,
}

/// Peacemaker (06 E-6.19): r_i = FR·(s_0 + (1 − s_0)·min(1, s_i / t_r)), b_pm(i) = floor(i / burst) + 1,
/// M_pm = 1 + step·min(b_pm, max_bursts); infinite ammo, no reload.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeacemakerInputs {
    /// Fire-rate ramp start s_0 (0.25).
    pub ramp_start: f64,
    /// Fire-rate ramp duration t_r (3.5 s).
    pub ramp_time: f64,
    /// Shots per burst (2).
    pub burst: u8,
    /// Damage added per burst (0.075).
    pub step: f64,
    /// Bursts after which the damage ramp stops (20).
    pub max_bursts: u8,
}

/// Sniper combo (06 E-6.16): the counter decays by 1 every D_snp of idle time; M_snp(c) from C_min.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SniperInputs {
    /// C_min (`SniperComboMin`).
    pub min: u32,
    /// D_snp = `SniperComboReset` + the `sniper_combo_dur` additions (s; Harkonar Scope).
    pub reset: f64,
    /// T-12: M_snp fixed for every shot; `None` = simulated. L3, T-12.
    pub fixed: Option<f64>,
    /// T-38 aiming: off → the counter is not built and M_snp = 1. L3, T-38.
    pub aiming: bool,
}

/// One child link (06 E-6.23-E-6.25): a child attack hanging off every instance of its parent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ChildLink {
    /// The child attack.
    pub attack: AttackIdx,
    /// Index of the parent link in `children`; `None` = the firing attack itself (a volley member, see `member`).
    pub parent: Option<u8>,
    /// With `parent = None` in a volley group: the index into `VolleyInputs::attacks` of the member whose instances
    /// the link hangs off; 0 otherwise. Addition, contract review ENG-20.
    pub member: u8,
    /// The firing-level attack at the root of the link's chain: with `parent = None` the attack whose shot records
    /// the link hangs off (the firing attack, a volley member, or a reload-triggered attack of
    /// `ScheduleInputs::on_reload`, 06 §9.5). Addition of T08a (CONTRACTS.md "T08a").
    pub root: AttackIdx,
    /// n_inst of a firing parent per shot (06 E-6.24): `true` = one per parent projectile (ShotType Projectile, p_i),
    /// `false` = one per shot (Hit-Scan or HELD). A grandchild hangs off every instance of its parent link.
    pub per_projectile: bool,
    /// f(a): the child's data multishot when it is the first split of its chain, else 1 (06 E-6.24).
    pub split: f64,
    /// child_needs_head (hand table, role `HEADSHOT_ONLY`), inherited through the chain: exists only for firing
    /// instances that hit a part with the headshot flag (06 §9.2: Zymos "Headshot Explosion" and, through it, its
    /// spores; with T-41 only for instances that hit). The gate tests the root instance's part.
    pub needs_head: bool,
    /// The child also needs a stunnable target (role `STUN_GATED`, inherited through the chain: Zymos "Headshot
    /// Explosion" and its spores; 05 `cc_immune` false and `og_present` false, 06 §9.2).
    pub needs_stun: bool,
    /// h_child − h_parent: data `ExplosionDelay` or `EmbedDelay` (s, 06 §9.3; 0 default).
    pub delay: f64,
    /// Lingering effect (06 E-6.25): ticks at h_spawn + m / rate, m = 0 .. ceil(D_e·rate) − 1; `None` = one instance
    /// at h_parent + delay.
    pub lingering: Option<LingerInputs>,
}

/// A lingering child's ticks (06 E-6.25).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LingerInputs {
    /// D_e, the data `EffectDuration` (s; Nightwatch Napalm: the mod rank's duration).
    pub duration: f64,
    /// FR_child, ticks per second (data `FireRate`; 1 when it is 0 or absent).
    pub rate: f64,
}

/// The timing stats of 06 §5 at one evaluation point of 06 §5.9: the static sums of [`TimingBase`] plus the sums of
/// the timing buffs active there ([`TimingBase::eval`]). Addition of T08a (CONTRACTS.md "T08a").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimingValues {
    /// FR (06 E-6.2; `f64::INFINITY` for FR0 = ∞).
    pub fire_rate: f64,
    /// FR_trig (06 E-6.3).
    pub fire_rate_trig: f64,
    /// CT (06 E-6.4; 0 without charge).
    pub charge_time: f64,
    /// BD (06 E-6.5).
    pub burst_delay: f64,
    /// Mag (06 E-6.6); `f64::INFINITY` without a magazine.
    pub magazine: f64,
    /// AE (06 E-6.7; 0 in an Incarnon form).
    pub ammo_eff: f64,
    /// RS, the reload-speed bucket (06 E-6.9).
    pub reload_speed: f64,
}

impl TimingSums {
    /// The bucket-wise sum of two sets of sums (static sums plus the deltas of the active buffs, 06 §5.9).
    pub fn plus(&self, o: &TimingSums) -> TimingSums {
        TimingSums {
            fire: self.fire + o.fire,
            charge: self.charge + o.charge,
            magazine: self.magazine + o.magazine,
            magazine_flat: self.magazine_flat + o.magazine_flat,
            reload: self.reload + o.reload,
            ammo_eff: self.ammo_eff + o.ammo_eff,
        }
    }

    /// The bucket-wise positive parts (the largest sums any set of active buffs can reach, for bounds).
    pub fn positive(&self) -> TimingSums {
        TimingSums {
            fire: self.fire.max(0.0),
            charge: self.charge.max(0.0),
            magazine: self.magazine.max(0.0),
            magazine_flat: self.magazine_flat.max(0.0),
            reload: self.reload.max(0.0),
            ammo_eff: self.ammo_eff.max(0.0),
        }
    }
}

impl TimingBase {
    /// 06 E-6.1-E-6.7 at one evaluation point: the static sums plus `add`, the sums of the timing buffs active there
    /// (06 §5.9; zero outside `simulated`). `form`: an Incarnon form attack (06 E-6.14: AE = 0; its magazine is
    /// `mag0` with `mag_fixed`).
    ///
    /// The charge-rate bucket (`charge_rate`, 06 §5.3) joins ΣFR in the divisor of E-6.4: E-6.4 names only ΣFR, and
    /// the bucket's only catalogued sources ("Fire/Charge Rate", 04 §5.4 Archgun Ace) state a charge speed for charge
    /// weapons (Decision, UNVERIFIED; CONTRACTS.md "T08a").
    pub fn eval(&self, add: &TimingSums, form: bool) -> TimingValues {
        let s = self.sums.plus(add);
        // E-6.1: the Cannonade lock zeroes ΣFR (buff deltas included) and ΠM_fr.
        let (fire, mult) = if self.fire_locked {
            (0.0, 1.0)
        } else {
            (s.fire, self.fire_mult)
        };
        // E-6.2 (FR0 = ∞ gives FR = ∞).
        let fire_rate = if self.fr0.is_infinite() {
            f64::INFINITY
        } else {
            (self.fr0 * (1.0 + fire) * mult).max(FIRE_RATE_FLOOR)
        };
        // E-6.3
        let fire_rate_trig = fire_rate.min(self.semi_cap);
        // E-6.4: CT = CT0 / max(0.1, 1 + ΣFR); the lock and the fixed-CT exceptions give CT0.
        let charge_time = if self.ct0 <= 0.0 {
            0.0
        } else if self.fire_locked || self.charge_fixed {
            self.ct0
        } else {
            self.ct0 / (1.0 + fire + s.charge).max(CHARGE_DIVISOR_FLOOR)
        };
        // E-6.5: only positive ΣFR shortens BD; the lock gives BD0.
        let burst_delay = if self.fire_locked {
            self.bd0
        } else {
            self.bd0 / (1.0 + fire.max(0.0))
        };
        // E-6.6 (the one implementation, shared with `modded_magazine`, T06 request 9).
        let magazine = magazine_equation(self.mag0, self.mag_fixed, s.magazine, s.magazine_flat);
        // E-6.7: AE = min(0.75, ΣAE), no lower bound; 0 in an Incarnon form.
        let ammo_eff = if form {
            0.0
        } else {
            s.ammo_eff.min(AMMO_EFF_CAP)
        };
        TimingValues {
            fire_rate,
            fire_rate_trig,
            charge_time,
            burst_delay,
            magazine,
            ammo_eff,
            reload_speed: s.reload,
        }
    }
}

impl ReloadStyleInputs {
    /// 06 E-6.9: T_rel of a reload that starts with `a_left` rounds left (`from_empty` = a_left ≤ 1e-9, the HUD
    /// counter 0) into a magazine of `mag` rounds at reload speed `rs`; 0 for [`ReloadStyleInputs::None`].
    pub fn reload_time(&self, a_left: f64, from_empty: bool, mag: f64, rs: f64) -> f64 {
        // Guard: 1 + RS clamped to ≥ 0.05 (Decision).
        let div = (1.0 + rs).max(RELOAD_DIVISOR_FLOOR);
        match *self {
            ReloadStyleInputs::Magazine { r0 } => r0 / div,
            ReloadStyleInputs::ByRound { t_se, t_sh } => {
                let n_load = mag - (a_left + ARITH_EPS).floor().max(0.0);
                (t_se + t_sh * n_load) / div
            }
            ReloadStyleInputs::Regenerate {
                delay,
                delay_empty,
                rate,
                rs_scales_delay,
            } => {
                let d0 = if from_empty { delay_empty } else { delay };
                // δ_rech' = max(min(δ0, 0.5), δ0 / (1 + RS)); the Shedu exception keeps δ0.
                let d = if rs_scales_delay {
                    d0.min(BATTERY_DELAY_FLOOR).max(d0 / div)
                } else {
                    d0
                };
                // n_regen = Mag − a_left (ammo debt included).
                let n_regen = mag - a_left;
                d + if rate > 0.0 { n_regen / rate } else { 0.0 }
            }
            ReloadStyleInputs::None => 0.0,
        }
    }
}

impl ScheduleInputs {
    /// Keeps the child links for which `keep` holds and drops the others with every link below them, renumbering
    /// the `parent` indices (every link stays after its parent link). L3 uses it for the zoom-only children whose
    /// zoom level is not active (06 §9.1, T-38; TV-06-32). Addition of T08a (CONTRACTS.md "T08a").
    pub fn retain_children(&mut self, keep: impl Fn(&ChildLink) -> bool) {
        let n = usize::from(self.n_children).min(MAX_CHILD_LINKS);
        let mut new_index: [Option<u8>; MAX_CHILD_LINKS] = [None; MAX_CHILD_LINKS];
        let mut out = [ChildLink::default(); MAX_CHILD_LINKS];
        let mut m = 0usize;
        for i in 0..n {
            let mut link = self.children[i];
            let parent_kept = match link.parent {
                None => Some(None),
                Some(p) => new_index.get(usize::from(p)).copied().flatten().map(Some),
            };
            let (Some(parent), true) = (parent_kept, keep(&link)) else {
                continue;
            };
            link.parent = parent;
            out[m] = link;
            new_index[i] = u8::try_from(m).ok();
            m += 1;
        }
        self.children = out;
        self.n_children = u8::try_from(m).unwrap_or(u8::MAX);
    }
}

/// 06 §5: firing stats of `atk` on the assembled weapon with the stat vector `sv`, with the data-derived
/// [`ScheduleInputs`] (the scenario-derived fields and `timing_buffs` are set at L3). T08a.
///
/// `atk` is an attack of `w.weapon` (matched by `Attack.key`). The derived steady values `efr`, `t_mag`, `duty` (06
/// §10) are those of the returned inputs ([`crate::schedule::ranged::steady_cycle`]); L3 recomputes them with the same
/// function after it has set the scenario fields (T-39 form switch, T-40 timed reload, the timing buffs, the cost
/// factor of an uptime u), because they change the walked cycle. Rows of the 00 §5 register whose code path this
/// attack takes are recorded with `TraceSink::touch_row`.
///
/// `sv` carries the bucket sums as L1 lowered them: ΣFR (`StatKey::FireRate`) already holds the bow weighting of
/// E-6.1 (w_src = 2 for the sources whose card says "(x2 for Bows)", a `ScopeFactor` of the effect, applied by the
/// lowering, T06) and the active zoom level's change, so `firing_stats` applies no bow factor itself (TV-06-04 feeds
/// the weighted sum).
///
/// A bow keeps its Mag-1 nock cycle when the weapon is marked infinite (06 §11.3: Artemis Bow "infinite energy …
/// Mag 1 nock cycle kept"; E-6.26 "exalted bows … the nock is part of the cycle"): Mag 1, the weapon's reload
/// style, and cost0 = 1 per arrow, because an exalted bow's data `AmmoCost` is its energy cost and energy is out of
/// scope (06 §11.3; overview 1.3). The marking then makes no infinite-ammo state (Decision, UNVERIFIED;
/// CONTRACTS.md "T08a" R3).
///
/// The T08a-R2 data fields (CONTRACTS.md "T18"): `Battery.rs_scales_delay` (the Shedu delay exception),
/// `FireSpec.reload_delay_zero` (data `ReloadDelay = 0` on a non-battery weapon, Vectis Prime), `Attack.battery`
/// (attack-level battery fields, Tenet Plinx "Alt-Fire") and `FireSpec.no_first_flag` (the Vadarya Prime strike
/// exception of E-6.13). The registry rows of T19 (CONTRACTS.md "T19"): `fire_mult` is ΠM_fr of E-6.2 and
/// `multishot_ammo` gives the Munitions Grit form cost `cost0·MS/MS0` of E-6.7 in Incarnon form (TV-06-38).
pub fn firing_stats(
    ctx: &StageCtx,
    atk: &Attack,
    w: &AssembledWeapon,
    sv: &StatVecF,
) -> FiringResolved {
    let weapon = &w.weapon;
    let idx = attack_index(weapon, atk);
    let roles = atk.roles;
    let fire = &atk.fire;
    // 06 §4.3 bow test, E-6.6, E-6.7, §6.4, §11.3, E-6.14 ([`AmmoClass`], shared with [`modded_magazine`]).
    let ammo = AmmoClass::of(weapon, atk);
    let AmmoClass {
        form,
        bow,
        nock_bow,
        infinite_weapon,
        no_reload_list,
    } = ammo;
    let gauge = roles.contains(AttackRoles::GAUGE_GATED) || fire.gauge.is_some();
    let returning = roles.contains(AttackRoles::RETURNING);
    let whole_mag = roles.contains(AttackRoles::WHOLE_MAGAZINE);

    // 06 §4.2, §6.6, §7.3, §7.4: forms neither spool nor take a spooling trigger.
    let kohm = if form { None } else { fire.kohm.as_ref() };
    let spool_data = if form { None } else { fire.spool.as_ref() };
    let spool = spool_inputs(fire.trigger, kohm, spool_data);
    let trigger = match fire.trigger {
        Trigger::Active => Trigger::Semi,
        Trigger::AutoBurst => Trigger::Burst,
        Trigger::AutoSpool if spool.is_none() => Trigger::Auto,
        _ if spool.is_some() => Trigger::AutoSpool,
        t => t,
    };

    let sums = TimingSums {
        fire: sv.get(StatKey::FireRate),
        charge: sv.get(StatKey::ChargeRate),
        magazine: sv.get(StatKey::Magazine),
        magazine_flat: sv.get(StatKey::MagazineFlat),
        reload: sv.get(StatKey::ReloadSpeed),
        ammo_eff: sv.get(StatKey::AmmoEff),
    };
    let locked = sv.get(StatKey::LockFireRate) != 0.0;

    // E-6.6 and E-6.14: the magazine and whether its bonuses apply.
    let (mag0, mag_fixed) = ammo.magazine_base(weapon, atk);

    let semi_cap = match trigger {
        Trigger::Semi | Trigger::Duplex => fire.semi_cap.unwrap_or(SEMI_CAP_DEFAULT),
        _ => f64::INFINITY,
    };
    let fr0 = if fire.rate > 0.0 {
        fire.rate
    } else {
        fire.held.as_ref().map_or(fire.rate, |h| h.tick_rate)
    };
    let (burst_count, bd0) = fire
        .burst
        .as_ref()
        .map_or((1, 0.0), |b| (b.count.max(1), b.delay));
    let timing = TimingBase {
        fr0,
        // ΠM_fr of 06 E-6.2: the registry row `fire_mult` (a `sum_factor` row, so the slot already reads 1 + Σx;
        // CONTRACTS.md "T19", T08a-R2 (h)).
        fire_mult: sv.get(StatKey::FireMult),
        semi_cap,
        fire_locked: locked,
        ct0: fire.charge_time.unwrap_or(0.0),
        charge_fixed: fire.charge_fixed,
        bd0,
        mag0,
        mag_fixed,
        // An exalted bow's data AmmoCost is energy (06 §11.3): one arrow of its Mag-1 nock magazine per shot.
        cost0: if nock_bow {
            1.0
        } else if form && sv.get(StatKey::MultishotAmmo) != 0.0 && atk.multishot > 0.0 {
            // 06 E-6.7, EC-06-52 (Munitions Grit, Plentiful Mayhem): in Incarnon form multishot costs ammo from the
            // form magazine, the expected cost0·MS/MS0 per shot (TV-06-38; row `multishot_ammo`, CONTRACTS.md "T19",
            // T08a-R2 (f)). The normal form keeps cost0 (the extra rounds come from the reserve).
            let ms = crate::resolve::multishot(
                atk.multishot,
                sv.get(StatKey::MultishotBaseAdd),
                sv.get(StatKey::Multishot),
                sv.get(StatKey::LockMultishot) != 0.0,
            );
            atk.ammo_cost * ms / atk.multishot
        } else {
            atk.ammo_cost
        },
        sums,
    };
    let tv = timing.eval(&TimingSums::default(), form);

    // 06 E-6.7, §5.9: the expected cost factor of an infinite-ammo state; the `infinite_ammo` row read as its uptime
    // (the `any` aggregate gives 1 when a source is on). Forms take no infinite ammo (06 E-6.14).
    let cost_factor = if infinite_weapon || no_reload_list {
        0.0
    } else if form {
        1.0
    } else {
        1.0 - sv.get(StatKey::InfiniteAmmo).clamp(0.0, 1.0)
    };

    let style = if form || infinite_weapon || no_reload_list || returning || gauge {
        ReloadStyleInputs::None
    } else {
        reload_style(weapon, atk.reload_override, atk.battery.as_ref())
    };
    let reload = ReloadInputs {
        style,
        // 06 E-6.10: data `ReloadDelay = 0` on a non-battery weapon (T08a-R2 (a), `FireSpec.reload_delay_zero`).
        no_lead: bow || fire.reload_delay_zero,
        burst_reload_delay: if trigger == Trigger::MagBurst {
            fire.burst_reload_delay
        } else {
            None
        },
        timed_reload: false,
    };

    let form_in = form.then(|| FormInputs {
        mag: mag0,
        t_sw: normal_form_reload(weapon, &timing),
        switch_counted: false,
    });
    // 06 §6.4: T_ret is the attack-level `Reload`: the data value of a speargun throw (scaled by reload speed), the
    // hand-table 5 s of the Cedo glaive (written into `reload_override` by the pipeline, 06 §4.3; not scaled). A
    // returning attack without one is a data error the data build reports; the fallbacks (the weapon's reload time,
    // else 1/FR) only keep the schedule finite (Decision, UNVERIFIED; CONTRACTS.md "T08a").
    let t_ret = returning.then(|| {
        let base = atk.reload_override.unwrap_or_else(|| match weapon.reload {
            ReloadSpec::Standard { time } => time,
            _ => 1.0 / tv.fire_rate,
        });
        if roles.contains(AttackRoles::SPEARGUN_THROW) {
            base / (1.0 + tv.reload_speed).max(RELOAD_DIVISOR_FLOOR)
        } else {
            base
        }
    });
    let volley = volley_inputs(weapon, idx);
    let on_reload = reload_triggered(weapon, atk);
    let held = trigger == Trigger::Held;
    let (ramp_start, ramp_time) = if held {
        fire.held
            .as_ref()
            .map_or((BEAM_RAMP_START_DEFAULT, BEAM_RAMP_TIME_DEFAULT), |h| {
                (h.ramp_start, h.ramp_time)
            })
    } else {
        (1.0, 0.0)
    };
    let peacemaker = fire.peacemaker.as_ref().map(|p| PeacemakerInputs {
        ramp_start: p.ramp_start,
        ramp_time: p.ramp_time,
        burst: p.burst,
        step: p.step,
        max_bursts: p.max_bursts,
    });
    let sniper = atk.sniper_combo.as_ref().and_then(|sc| {
        sc.min.map(|min| SniperInputs {
            min: min.round().max(0.0) as u32,
            reset: sc.reset + sv.get(StatKey::SniperComboDur),
            fixed: None,
            aiming: true,
        })
    });
    // The roots of the child links: the firing attack (or every volley member) and the reload-triggered attacks this
    // schedule fires (06 §9.5: "their children follow 9.2-9.3").
    let mut roots: SmallVec<[AttackIdx; MAX_VOLLEY_MEMBERS]> = match &volley {
        Some(v) => v.attacks[..v.members as usize].iter().copied().collect(),
        None => std::iter::once(idx).collect(),
    };
    let n_members = roots.len();
    roots.extend(on_reload.from_empty);
    roots.extend(on_reload.partial);
    let (children, n_children) = child_links(weapon, &roots, n_members);
    // 06 E-6.13 exceptions.
    let first_mark = if no_reload_list {
        FirstMark::EveryShot
    } else if form
        || fire.no_first_flag
        || weapon.slot == WeaponSlot::Companion
        || weapon.class == WeaponClass::CompanionWeapon
    {
        FirstMark::Never
    } else {
        FirstMark::Hud
    };

    let sched = ScheduleInputs {
        timing,
        timing_buffs: [TimingBuff::default(); MAX_TIMING_BUFFS],
        n_timing_buffs: 0,
        cost_factor,
        reload,
        form: form_in,
        t_ret,
        volley,
        on_reload,
        ramp_start,
        spool,
        kohm_max_pellets: kohm.map_or(0, |k| k.max_pellets),
        peacemaker,
        sniper,
        flight_time: 0.0,
        out_of_range: false,
        children,
        n_children,
        first_mark,
        bow,
    };

    // Static per-shot cost (06 E-6.7; Kohm at full spool, E-6.18; a volley pull, E-6.14b; whole magazine, 6.4, with
    // the expected cost of an infinite-ammo uptime, 5.9).
    let keep = (1.0 - tv.ammo_eff) * cost_factor;
    let ammo_cost = if returning || gauge {
        0.0
    } else if whole_mag {
        tv.magazine * cost_factor
    } else if let Some(k) = kohm {
        (f64::from(k.max_pellets) / KOHM_COST_DIVISOR).max(1.0) * keep
    } else if let Some(v) = &volley {
        v.cost_per_pull * keep
    } else {
        timing.cost0 * keep
    };

    let mut out = FiringResolved {
        trigger,
        fire_rate: tv.fire_rate,
        fire_rate_trig: tv.fire_rate_trig,
        efr: 0.0,
        charge_time: tv.charge_time,
        burst_count,
        burst_delay: tv.burst_delay,
        magazine: tv.magazine,
        ammo_cost,
        ammo_eff: tv.ammo_eff,
        reload_time: style.reload_time(0.0, true, tv.magazine, tv.reload_speed),
        t_mag: 0.0,
        duty: 0.0,
        ramp_time,
        spool_shots: spool_data.and_then(|s| s.shots).map_or(0, u32::from),
        gauge_gated: gauge,
        gauge_uses_per_min: 0.0,
        sched,
    };
    touch_rows(ctx, &out, roles, weapon);
    let steady = crate::schedule::ranged::steady_cycle(ctx, idx, roles, &out);
    out.efr = steady.cycle.efr;
    out.t_mag = steady.cycle.t_mag;
    out.duty = steady.cycle.duty;
    out
}

/// 06 E-6.20: the falloff factor Φ(d) of an attack with falloff record `fo` at distance `d` (non-AoE: the T-27
/// distance with d_s and d_e scaled by 1 + ΣPS `ps`; AoE: the epicentre distance d_aoe with d_e scaled by 1 + ΣRadius
/// `radius`). 1 without a falloff record. Addition of T08a (CONTRACTS.md "T08a"): L3 (T13) puts it into G_F.
pub fn falloff(fo: Option<&Falloff>, d: f64, aoe: bool, ps: f64, radius: f64) -> f64 {
    let Some(fo) = fo else {
        return 1.0;
    };
    let r_f = 1.0 - fo.min_factor;
    1.0 - r_f * falloff_ramp(fo, d, aoe, ps, radius)
}

/// 06 E-6.21: the progenitor falloff Φ_v(d), linear from 100 % at d_s to 0 % at d_e over the attack's falloff range
/// (scaled as in [`falloff`]); 1 without a falloff record. Addition of T08a.
pub fn falloff_progenitor(fo: Option<&Falloff>, d: f64, aoe: bool, ps: f64, radius: f64) -> f64 {
    match fo {
        Some(fo) => 1.0 - falloff_ramp(fo, d, aoe, ps, radius),
        None => 1.0,
    }
}

/// 06 E-6.21: Φ_eff = (Σ_t B0_t·m_str·Φ + Σ_t V_t·Φ_v + X) / B' with B' = Σ B0_t·m_str + Σ V_t + X (01 E-1): the
/// "range falloff" factor of G_F, one scalar on the total (the composition q_t is unchanged; OQ-609). `b0_str` =
/// Σ_t B0_t·m_str, `v` = Σ_t V_t (progenitor), `x` = the Incarnon flat X (exempt from falloff). Addition of T08a.
pub fn falloff_eff(b0_str: f64, v: f64, x: f64, phi: f64, phi_v: f64) -> f64 {
    let total = b0_str + v + x;
    if total == 0.0 {
        return phi;
    }
    (b0_str * phi + v * phi_v + x) / total
}

/// The position of d inside the (scaled) falloff range: 0 at or before d_s, 1 at or beyond d_e.
fn falloff_ramp(fo: &Falloff, d: f64, aoe: bool, ps: f64, radius: f64) -> f64 {
    let (start, end) = if aoe {
        (fo.start, fo.end * (1.0 + radius))
    } else {
        (fo.start * (1.0 + ps), fo.end * (1.0 + ps))
    };
    if d <= start {
        0.0
    } else if d >= end {
        1.0
    } else {
        (d - start) / (end - start)
    }
}

/// 06 E-6.22: the flight time h_i − s_i = d / v_proj, v_proj = ShotSpeed·(1 + ΣPS), for a `Projectile` attack with a
/// positive `ShotSpeed` at distance d > 0; 0 otherwise (hitscan, beams, d = 0). Straight flight at constant speed
/// (Decision, UNVERIFIED, OQ-618). Addition of T08a: L3 sets `ScheduleInputs::flight_time` from it (T-27).
pub fn flight_time(shot: ShotType, speed: Option<f64>, ps: f64, d: f64) -> f64 {
    match (shot, speed) {
        (ShotType::Projectile, Some(v)) if v > 0.0 && d > 0.0 => d / (v * (1.0 + ps)),
        _ => 0.0,
    }
}

/// 06 §8.4: a hitscan or beam attack (`Hit-Scan`, HELD) beyond its `Range` at distance d deals no damage; the shot
/// is still scheduled and spends ammo. A `Range` on a `Projectile` attack is ignored (EC-06-82). `range` is the
/// attack's `Attack.range` with the beam-length bonuses of 04; `None` means no limit. The hitscan default of 06 §8.4
/// (`M:Weapons.lua` L360-363: a `Hit-Scan` attack without `Range` has 300 m) is a data default, so the pipeline
/// writes it into `Attack.range` (T18; CONTRACTS.md "T08a"), as it writes the other module defaults (06 §4.1).
/// Addition of T08a: L3 sets `ScheduleInputs::out_of_range` from it (T-27).
pub fn out_of_range(shot: ShotType, trigger: Trigger, range: Option<f64>, d: f64) -> bool {
    let limited = matches!(shot, ShotType::HitScan | ShotType::Beam) || trigger == Trigger::Held;
    limited && shot != ShotType::Projectile && range.is_some_and(|r| d > r)
}

/// The index of `atk` in the weapon's attack list (by key; the key's index when no attack matches).
fn attack_index(weapon: &Weapon, atk: &Attack) -> AttackIdx {
    let i = weapon
        .attacks
        .iter()
        .position(|a| a.key == atk.key)
        .unwrap_or(usize::from(atk.key.idx));
    AttackIdx(u8::try_from(i).unwrap_or(u8::MAX))
}

/// 06 E-6.17, E-6.18: the spool cadence of an Auto-Spool attack or a Kohm-family attack, with the fallback step
/// `(1 − s_sp)/(S_sp − 1)`; `None` when the data give no cadence (Deth Machine Rifle: AUTO at full rate).
fn spool_inputs(
    trigger: Trigger,
    kohm: Option<&KohmSpec>,
    spool: Option<&Spool>,
) -> Option<SpoolInputs> {
    let start = match (kohm, spool) {
        (Some(k), _) => k.start_frac,
        (None, Some(s)) if trigger == Trigger::AutoSpool => s.start_frac,
        _ => return None,
    };
    let step = spool.and_then(|s| s.step).or_else(|| {
        spool
            .and_then(|s| s.shots)
            .filter(|&n| n > 1)
            .map(|n| (1.0 - start) / (f64::from(n) - 1.0))
    })?;
    Some(SpoolInputs { start, step })
}

/// The ammo class facts of an attack (06 §4.3 bow test, E-6.6, E-6.7, §6.4, §11.3, E-6.14) that decide its magazine,
/// its cost and its reload: one definition for [`firing_stats`] and [`modded_magazine`] (T06 request 9, CONTRACTS.md
/// "Wave-1 follow-up fixes (engine)").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AmmoClass {
    /// An Incarnon form attack (06 E-6.14; its rules win over the bow rules, 06 §6.6).
    form: bool,
    /// The 06 §4.3 bow test (Class `Bow` or `WeaponTraits::BOW`), not in Incarnon form.
    bow: bool,
    /// A bow marked infinite: keeps its Mag-1 nock cycle (06 §11.3, E-6.26; see [`firing_stats`]).
    nock_bow: bool,
    /// No magazine: melee, data Magazine = 0 (after assembly) or marked infinite (06 E-6.7, §11.3).
    infinite_weapon: bool,
    /// Epitaph-style weapons: a displayed magazine and no reload (06 §6.4).
    no_reload_list: bool,
}

impl AmmoClass {
    fn of(weapon: &Weapon, atk: &Attack) -> AmmoClass {
        let form = atk.roles.contains(AttackRoles::INCARNON_FORM);
        let bow = !form
            && (weapon.class == WeaponClass::Bow || weapon.traits.contains(WeaponTraits::BOW));
        let melee = atk.fire.trigger == Trigger::Melee;
        let marked_infinite = weapon.traits.contains(WeaponTraits::INFINITE_AMMO)
            || weapon
                .magazine
                .as_ref()
                .is_none_or(|m| m.infinite || m.size <= 0.0);
        let nock_bow = bow && !melee && marked_infinite;
        let infinite_weapon = melee || (marked_infinite && !nock_bow);
        let no_reload_list = !form && !infinite_weapon && matches!(weapon.reload, ReloadSpec::None);
        AmmoClass {
            form,
            bow,
            nock_bow,
            infinite_weapon,
            no_reload_list,
        }
    }

    /// 06 E-6.6 and E-6.14: Mag0 and whether the magazine bonuses are ignored. An Incarnon form attack has Mag_inc
    /// ([`form_magazine`]); a weapon without a magazine ∞; bows and Epitaph 1; every other attack the weapon's
    /// (assembled) magazine with the bonuses (`Attack.magazine_override` is the Incarnon form charges, weapon.rs, and
    /// is read on form attacks only).
    fn magazine_base(&self, weapon: &Weapon, atk: &Attack) -> (f64, bool) {
        if self.form {
            (form_magazine(weapon, atk), true)
        } else if self.infinite_weapon {
            (f64::INFINITY, true)
        } else if self.bow || self.no_reload_list {
            (1.0, true)
        } else {
            (
                weapon.magazine.as_ref().map_or(f64::INFINITY, |m| m.size),
                false,
            )
        }
    }
}

/// 06 E-6.6 on the magazine data: `Mag = max(1, floor(Mag0·(1 + ΣMag) + 0.5 + 1e-9) + Mag+)` (nearest rounding with
/// the 1e-9 guard, percent before flat, minimum 1), or Mag0 itself when the bonuses are ignored (`fixed`: bows,
/// Epitaph, Incarnon forms) or Mag0 is not finite (no magazine). The equation behind [`modded_magazine`] and
/// [`TimingBase::eval`] (T06 request 9).
fn magazine_equation(mag0: f64, fixed: bool, pct: f64, flat: f64) -> f64 {
    if fixed || !mag0.is_finite() {
        mag0
    } else {
        ((mag0 * (1.0 + pct) + 0.5 + ARITH_EPS).floor() + flat).max(1.0)
    }
}

/// 06 E-6.6 with E-6.14: the modded magazine of attack `atk` of the (assembled) weapon `weapon` at the magazine sums
/// ΣMag `pct` and Mag+ `flat`, `f64::INFINITY` for a weapon without a magazine. The one E-6.6 function of the engine
/// (T06 request 9, ruling "2026-12-01 · Manager · Rulings on wave 1"): `compile/build.rs` (the L2 `Per::Resolved`
/// magazine) calls it, and [`firing_stats`] and [`TimingBase::eval`] apply the same base (the private `AmmoClass`:
/// Mag_inc on Incarnon form attacks with the fallback of E-6.14, ∞ without a magazine, 1 on bows and Epitaph, else the
/// weapon's magazine; `Attack.magazine_override` is read on form attacks only) and the same equation (the private
/// `magazine_equation`). `TimingBase::eval` re-evaluates the equation at every point of 06 §5.9 from the base that
/// `firing_stats` stored, because the `Copy` schedule inputs hold no weapon. Pure. Addition (CONTRACTS.md "Wave-1
/// follow-up fixes (engine)").
pub fn modded_magazine(weapon: &Weapon, atk: &Attack, pct: f64, flat: f64) -> f64 {
    let (mag0, fixed) = AmmoClass::of(weapon, atk).magazine_base(weapon, atk);
    magazine_equation(mag0, fixed, pct, flat)
}

/// 06 E-6.14: Mag_inc of a form attack: its own `IncarnonCharges`, else a sibling form attack's, else the weapon
/// magazine (the hand table of 06 §4.3 is data: the pipeline writes Miter's 20 and Stug's 120 into
/// `magazine_override`).
fn form_magazine(weapon: &Weapon, atk: &Attack) -> f64 {
    atk.magazine_override
        .or_else(|| {
            weapon
                .attacks
                .iter()
                .filter(|a| a.roles.contains(AttackRoles::INCARNON_FORM))
                .find_map(|a| a.magazine_override)
        })
        .or_else(|| weapon.magazine.as_ref().map(|m| m.size))
        .unwrap_or(f64::INFINITY)
}

/// 06 E-6.9: the reload style of a magazine-fed attack (attack-level `Reload` or battery fields first, 06 §4.1).
fn reload_style(
    weapon: &Weapon,
    reload_override: Option<f64>,
    attack_battery: Option<&wfd_model::Battery>,
) -> ReloadStyleInputs {
    if let Some(r0) = reload_override {
        return ReloadStyleInputs::Magazine { r0 };
    }
    // Attack-level battery fields (T08a-R2 (c), `Attack.battery`: Tenet Plinx "Alt-Fire") before the weapon's.
    let battery =
        attack_battery.or_else(|| weapon.magazine.as_ref().and_then(|m| m.battery.as_ref()));
    match (&weapon.reload, battery) {
        (ReloadSpec::None, _) => ReloadStyleInputs::None,
        // `ReloadDelayEmpty` falls back to `ReloadDelay` and back (06 E-6.9, `M:Weapons.lua` L378).
        (_, Some(b)) => ReloadStyleInputs::Regenerate {
            delay: if b.delay > 0.0 {
                b.delay
            } else {
                b.delay_empty
            },
            delay_empty: if b.delay_empty > 0.0 {
                b.delay_empty
            } else {
                b.delay
            },
            rate: b.rate,
            // The Shedu exception (T08a-R2 (b), `Battery.rs_scales_delay`).
            rs_scales_delay: b.rs_scales_delay,
        },
        (ReloadSpec::Standard { time }, None) => ReloadStyleInputs::Magazine { r0: *time },
        (
            ReloadSpec::PerShell {
                start_end,
                per_shell,
            },
            None,
        ) => ReloadStyleInputs::ByRound {
            t_se: *start_end,
            t_sh: *per_shell,
        },
        // A regenerating magazine without battery fields is a data error the data build reports.
        (ReloadSpec::Regenerate, None) => ReloadStyleInputs::None,
    }
}

/// 06 E-6.14: T_sw, the reload time of the weapon's normal form (E-6.9 from empty, the weapon's magazine with the
/// static bonuses).
fn normal_form_reload(weapon: &Weapon, timing: &TimingBase) -> f64 {
    let normal = TimingBase {
        mag0: weapon.magazine.as_ref().map_or(f64::INFINITY, |m| m.size),
        mag_fixed: false,
        ..*timing
    };
    let tv = normal.eval(&TimingSums::default(), false);
    reload_style(weapon, None, None).reload_time(0.0, true, tv.magazine, tv.reload_speed)
}

/// 06 E-6.14b: the volley group `idx` belongs to.
fn volley_inputs(weapon: &Weapon, idx: AttackIdx) -> Option<VolleyInputs> {
    let g = weapon
        .groups
        .iter()
        .find(|g| g.volley && g.members.contains(&idx))?;
    let n = g.members.len().min(MAX_VOLLEY_MEMBERS);
    let mut attacks = [AttackIdx::default(); MAX_VOLLEY_MEMBERS];
    attacks[..n].copy_from_slice(&g.members[..n]);
    // Cost per pull = Σ of the members' costs (Decision, UNVERIFIED, OQ-627).
    let cost_per_pull = g.members[..n]
        .iter()
        .map(|m| weapon.attacks.get(m.idx()).map_or(1.0, |a| a.ammo_cost))
        .sum();
    Some(VolleyInputs {
        lead: attacks[0],
        members: u8::try_from(n).unwrap_or(u8::MAX),
        attacks,
        cost_per_pull,
    })
}

/// 06 §9.5: the reload-triggered attacks fired at the reloads of the weapon's primary attack (role `NORMAL`): the one
/// with role `RELOAD_FROM_EMPTY` at a reload from empty, the other at a partial reload.
fn reload_triggered(weapon: &Weapon, atk: &Attack) -> ReloadTriggered {
    let mut out = ReloadTriggered::default();
    let primary = atk.roles.contains(AttackRoles::NORMAL)
        && !atk.roles.contains(AttackRoles::RELOAD_TRIGGERED)
        && atk.parent.is_none();
    if !primary {
        return out;
    }
    for (i, a) in weapon.attacks.iter().enumerate() {
        if !a.roles.contains(AttackRoles::RELOAD_TRIGGERED) || a.parent.is_some() {
            continue;
        }
        let Ok(i) = u8::try_from(i) else { continue };
        if a.roles.contains(AttackRoles::RELOAD_FROM_EMPTY) {
            out.from_empty = Some(AttackIdx(i));
        } else {
            out.partial = Some(AttackIdx(i));
        }
    }
    out
}

/// One entry of the breadth-first walk of [`child_links`].
struct LinkWalk {
    /// The parent attack.
    attack: usize,
    /// Its link (`None` for a root).
    link: Option<u8>,
    /// Volley member of the chain.
    member: u8,
    /// The root attack of the chain.
    root: AttackIdx,
    /// A link of the chain has applied its data multishot (06 E-6.24).
    split_done: bool,
    /// Headshot gate of the chain so far (06 §9.2: inherited by the children of a gated child).
    needs_head: bool,
    /// Stun gate of the chain so far (`AttackRoles::STUN_GATED`, inherited the same way).
    needs_stun: bool,
}

/// 06 E-6.23-E-6.25: the child links hanging off the firing-level attacks `roots` (the first `n_members` are the
/// firing attack or the volley members, member index = position; the rest are reload-triggered attacks, 06 §9.5),
/// breadth first so that every link comes after its parent link. The headshot and stun gates of a link are those of
/// its child or of any link above it (06 §9.2; `AttackRoles::STUN_GATED`: "its own children inherit the gate").
fn child_links(
    weapon: &Weapon,
    roots: &[AttackIdx],
    n_members: usize,
) -> ([ChildLink; MAX_CHILD_LINKS], u8) {
    let mut links = [ChildLink::default(); MAX_CHILD_LINKS];
    let mut n = 0usize;
    let mut seen = vec![false; weapon.attacks.len()];
    let mut queue: std::collections::VecDeque<LinkWalk> = roots
        .iter()
        .enumerate()
        .map(|(m, r)| LinkWalk {
            attack: r.idx(),
            link: None,
            member: if m < n_members {
                u8::try_from(m).unwrap_or(u8::MAX)
            } else {
                0
            },
            root: *r,
            split_done: false,
            needs_head: false,
            needs_stun: false,
        })
        .collect();
    for r in roots {
        if let Some(s) = seen.get_mut(r.idx()) {
            *s = true;
        }
    }
    while let Some(w) = queue.pop_front() {
        let (p, plink, member, split_done) = (w.attack, w.link, w.member, w.split_done);
        for (ci, c) in weapon.attacks.iter().enumerate() {
            if c.parent.map(AttackIdx::idx) != Some(p) || seen[ci] {
                continue;
            }
            // More links than MAX_CHILD_LINKS is a data error the data build reports (06 E-6.23).
            if n == MAX_CHILD_LINKS {
                return (links, n as u8);
            }
            seen[ci] = true;
            let parent = &weapon.attacks[p];
            // f(a): the first data multishot of the chain (the cluster split, E-6.24).
            let split = if !split_done && c.multishot > 1.0 {
                c.multishot
            } else {
                1.0
            };
            let per_projectile = plink.is_none()
                && matches!(parent.shot, ShotType::Projectile | ShotType::Thrown)
                && parent.fire.trigger != Trigger::Held;
            let needs_head = w.needs_head || c.roles.contains(AttackRoles::HEADSHOT_ONLY);
            let needs_stun = w.needs_stun || c.roles.contains(AttackRoles::STUN_GATED);
            links[n] = ChildLink {
                attack: AttackIdx(u8::try_from(ci).unwrap_or(u8::MAX)),
                parent: plink,
                member,
                root: w.root,
                per_projectile,
                split,
                needs_head,
                needs_stun,
                delay: c.explosion_delay.or(c.embed_delay).unwrap_or(0.0),
                lingering: c.lingering.as_ref().map(|l| LingerInputs {
                    duration: l.effect_duration,
                    rate: if l.tick_rate > 0.0 { l.tick_rate } else { 1.0 },
                }),
            };
            queue.push_back(LinkWalk {
                attack: ci,
                link: Some(n as u8),
                member,
                root: w.root,
                split_done: split_done || split > 1.0,
                needs_head,
                needs_stun,
            });
            n += 1;
        }
    }
    (links, n as u8)
}

/// Records the rows of the 00 §5 register whose code path `f` takes (engine.md §10 `touched_rows`), flag or not.
fn touch_rows(ctx: &StageCtx, f: &FiringResolved, roles: AttackRoles, weapon: &Weapon) {
    let s = &f.sched;
    let t = &s.timing;
    let touch = |cond: bool, row: &'static str| {
        if cond {
            ctx.trace.touch_row(row);
        }
    };
    let charge = f.trigger == Trigger::Charge;
    let burst = matches!(f.trigger, Trigger::Burst | Trigger::MagBurst);
    touch(s.sniper.is_some(), "D-066");
    touch(s.bow, "D-075");
    touch(charge && !s.bow, "D-076");
    touch(f.fire_rate > t.semi_cap, "D-077");
    touch(f.trigger == Trigger::Held, "D-078");
    touch(s.spool.is_some(), "D-079");
    // D-080: the inspiration's BD/(1 + speed)·(1 + speed_mult) equals E-6.5 for ΣFR ≥ 0 without multiplicative
    // factors; it differs only for a negative ΣFR or ΠM_fr ≠ 1.
    touch(
        burst && t.bd0 > 0.0 && (t.sums.fire < 0.0 || (t.fire_mult - 1.0).abs() > ARITH_EPS),
        "D-080",
    );
    touch(
        matches!(
            s.reload.style,
            ReloadStyleInputs::Regenerate { .. } | ReloadStyleInputs::ByRound { .. }
        ),
        "D-082",
    );
    let beam = weapon.traits.contains(WeaponTraits::BEAM) || roles.contains(AttackRoles::BEAM);
    touch(
        f.ammo_eff != 0.0 || (beam && (t.cost0 - 0.5).abs() > ARITH_EPS),
        "D-083",
    );
    touch(s.form.is_some(), "D-601");
    touch(
        !s.bow && f.magazine.is_finite() && (f.magazine <= 1.0 || s.reload.no_lead),
        "D-602",
    );
    let fr_floor = t.fr0.is_finite()
        && !t.fire_locked
        && t.fr0 * (1.0 + t.sums.fire) * t.fire_mult < FIRE_RATE_FLOOR;
    let ct_ceiling = t.ct0 > 0.0 && 1.0 + t.sums.fire + t.sums.charge < CHARGE_DIVISOR_FLOOR;
    let mag_rule = !t.mag_fixed && (t.sums.magazine_flat != 0.0 || f.magazine <= 1.0);
    touch(fr_floor || ct_ceiling || mag_rule, "D-603");
    touch(
        roles.contains(AttackRoles::RELOAD_TRIGGERED)
            || s.on_reload.from_empty.is_some()
            || s.on_reload.partial.is_some(),
        "D-605",
    );
    let per_shot = if f.ammo_cost > 0.0 {
        f.magazine / f.ammo_cost
    } else {
        0.0
    };
    touch(
        per_shot.is_finite() && (per_shot - per_shot.round()).abs() > ARITH_EPS,
        "D-606",
    );
    touch(roles.contains(AttackRoles::WHOLE_MAGAZINE), "D-607");
    touch(f.trigger == Trigger::Duplex, "D-608");
    touch(f.gauge_gated, "D-611");
}

#[cfg(test)]
pub(crate) mod testkit {
    //! Fixture weapons, stat vectors and contexts for the 06 tests (the mini fixture of T03, read through serde).

    use std::sync::OnceLock;

    use smallvec::SmallVec;
    use wfd_model::{CompatFlags, N_STATS, Rules, StatKey, Weapon, WeaponId};

    use super::{FiringResolved, firing_stats};
    use crate::StageCtx;
    use crate::assemble::AssembledWeapon;
    use crate::stats::StatVecF;

    /// Fixture keys (`Weapon.key`) of `data/fixtures/mini/weapons/*.json`.
    pub const RIFLE: u32 = 1204;
    pub const BEAM: u32 = 1208;
    pub const SNIPER: u32 = 1210;
    pub const SPOOL: u32 = 1211;
    pub const BOW_CHILDREN: u32 = 1212;
    pub const LAUNCHER_CLOUD: u32 = 1213;
    pub const BOW: u32 = 1206;
    pub const PISTOL_FORM: u32 = 1300;
    pub const EXALTED: u32 = 1500;

    fn rules() -> &'static Rules {
        static RULES: OnceLock<Rules> = OnceLock::new();
        RULES.get_or_init(crate::test_support::mini_rules)
    }

    /// A stage context with the given compatibility flags.
    pub fn ctx(flags: CompatFlags) -> StageCtx<'static> {
        StageCtx::new(rules(), flags)
    }

    /// The fixture weapon with stable key `key`.
    pub fn fixture(key: u32) -> Weapon {
        let files = [
            include_str!("../../../../data/fixtures/mini/weapons/primary.json"),
            include_str!("../../../../data/fixtures/mini/weapons/secondary.json"),
            include_str!("../../../../data/fixtures/mini/weapons/exalted.json"),
        ];
        for src in files {
            let ws: Vec<Weapon> = serde_json::from_str(src).expect("fixture weapons deserialize");
            if let Some(w) = ws.into_iter().find(|w| w.key.0 == key) {
                return w;
            }
        }
        panic!("no fixture weapon {key}")
    }

    /// A stat vector with the given slots set (every other slot 0, except the neutral factor 1 of `fire_mult`, a
    /// `sum→(1+x)` row that `StatVec::to_f64` reads as 1 + x; CONTRACTS.md "T19").
    pub fn sv(entries: &[(StatKey, f64)]) -> StatVecF {
        let mut v = StatVecF([0.0; N_STATS]);
        v.0[StatKey::FireMult.index()] = 1.0;
        for (k, x) in entries {
            v.0[k.index()] = *x;
        }
        v
    }

    /// The weapon as assembled at L0 (no parts, no progenitor, m_str 1).
    pub fn assembled(w: &Weapon) -> AssembledWeapon {
        AssembledWeapon {
            id: WeaponId(0),
            weapon: w.clone(),
            progenitor: None,
            m_str: SmallVec::new(),
        }
    }

    /// `firing_stats` of attack `i` of `w` in the game profile.
    pub fn firing(w: &Weapon, i: usize, sv: &StatVecF) -> FiringResolved {
        firing_stats(&ctx(CompatFlags::empty()), &w.attacks[i], &assembled(w), sv)
    }

    /// `|a − b| ≤ 1e-6·max(1, |b|)`: the spec's six-digit rounding (06 §16: times 1e-6 s).
    pub fn close(a: f64, b: f64) {
        assert!(
            (a - b).abs() <= 1e-6 * b.abs().max(1.0),
            "{a} differs from {b}"
        );
    }
}

#[cfg(test)]
mod tests {
    use wfd_model::{
        AttackGroup, Battery, Burst, CompatFlags, Falloff, KohmSpec, ReloadSpec, ShotType, Spool,
        StatKey, Trigger, WeaponClass, WeaponSlot,
    };

    use super::testkit::*;
    use super::*;

    #[test]
    fn schedule_inputs_are_fixed_size_copy() {
        // `ranged_schedule(ctx, ra, horizon)` reads them from the `Copy` ResolvedAttack (engine.md §4).
        fn assert_copy<T: Copy + Send + Sync>() {}
        assert_copy::<ScheduleInputs>();
        assert_copy::<FiringResolved>();
        let links = [ChildLink::default(); MAX_CHILD_LINKS];
        assert!(links.iter().all(|l| l.parent.is_none()));
        let buffs = [TimingBuff::default(); MAX_TIMING_BUFFS];
        assert!(buffs.iter().all(|b| b.trigger == TimingTrigger::Reload));
    }

    #[test]
    fn tv_00_01_step2_braton_prime_speed_trigger() {
        // 00 §3.8 step 2 (TV-06-01): FR = 9.58 × 1.60 = 15.328, T_mag = 4.8930, T_rel = 2.15, ρ = 0.694733.
        let w = fixture(RIFLE);
        let f = firing(&w, 0, &sv(&[(StatKey::FireRate, 0.60)]));
        assert_eq!(f.trigger, Trigger::Auto);
        close(f.fire_rate, 15.328);
        close(f.fire_rate_trig, 15.328);
        close(f.efr, 15.328);
        close(f.magazine, 75.0);
        close(f.ammo_cost, 1.0);
        close(f.reload_time, 2.15);
        close(f.t_mag, 4.893006);
        assert!((f.t_mag - 4.8930).abs() < 5e-5);
        close(f.duty, 0.694733);
        assert_eq!(f.sched.first_mark, FirstMark::Hud);
        assert!(!f.sched.bow);
    }

    /// The registry rows of T19 (CONTRACTS.md "T19"): ΠM_fr (`fire_mult`, 06 E-6.2: FR = FR0·(1 + ΣFR)·ΠM_fr, 1
    /// under the Cannonade lock) and the Munitions Grit form cost (`multishot_ammo`, 06 E-6.7, TV-06-38: c =
    /// cost0·MS/MS0 = 1.2 with +20 % multishot in Incarnon form; the normal form keeps cost0).
    #[test]
    fn t19_fire_mult_and_multishot_ammo_rows() {
        let w = fixture(RIFLE);
        let f = firing(
            &w,
            0,
            &sv(&[(StatKey::FireRate, 0.60), (StatKey::FireMult, 1.5)]),
        );
        close(f.fire_rate, 9.58 * 1.6 * 1.5);
        let f = firing(
            &w,
            0,
            &sv(&[
                (StatKey::FireRate, 0.60),
                (StatKey::FireMult, 1.5),
                (StatKey::LockFireRate, 1.0),
            ]),
        );
        close(f.fire_rate, 9.58);
        let form = fixture(PISTOL_FORM);
        let munitions = [(StatKey::Multishot, 0.2), (StatKey::MultishotAmmo, 1.0)];
        let f = firing(&form, 1, &sv(&munitions));
        close(f.ammo_cost, form.attacks[1].ammo_cost * 1.2);
        let f = firing(&form, 1, &sv(&[(StatKey::Multishot, 0.2)]));
        close(f.ammo_cost, form.attacks[1].ammo_cost);
        let f = firing(&form, 0, &sv(&munitions));
        close(f.ammo_cost, form.attacks[0].ammo_cost);
    }

    #[test]
    fn tv_06_13_modded_stats() {
        // (a) SEMI FR0 8.0, ΣFR 0.6: FR 12.8, FR_trig 10 (E-6.2, E-6.3).
        let mut w = fixture(RIFLE);
        w.attacks[0].fire.trigger = Trigger::Semi;
        w.attacks[0].fire.rate = 8.0;
        let f = firing(&w, 0, &sv(&[(StatKey::FireRate, 0.6)]));
        close(f.fire_rate, 12.8);
        close(f.fire_rate_trig, 10.0);
        close(f.efr, 10.0);
        // (b) FR0 1.0, ΣFR −0.99: FR 0.05 (floor).
        w.attacks[0].fire.rate = 1.0;
        let f = firing(&w, 0, &sv(&[(StatKey::FireRate, -0.99)]));
        close(f.fire_rate, 0.05);
        // (c) CT0 1.0, ΣFR −0.95: CT 10.0 (ceiling 10·CT0).
        w.attacks[0].fire.trigger = Trigger::Charge;
        w.attacks[0].fire.charge_time = Some(1.0);
        let f = firing(&w, 0, &sv(&[(StatKey::FireRate, -0.95)]));
        close(f.charge_time, 10.0);
        // (d) Burston ΣFR −0.20: FR 4.0, BD 0.061 (only positive ΣFR shortens BD).
        let mut b = fixture(RIFLE);
        b.attacks[0].fire.trigger = Trigger::Burst;
        b.attacks[0].fire.rate = 5.0;
        b.attacks[0].fire.burst = Some(Burst {
            count: 3,
            delay: 0.061,
        });
        let f = firing(&b, 0, &sv(&[(StatKey::FireRate, -0.20)]));
        close(f.fire_rate, 4.0);
        close(f.burst_delay, 0.061);
        // (e) Cannonade on FR0 4.17 with ΣFR 0.6: FR 4.17.
        let mut c = fixture(RIFLE);
        c.attacks[0].fire.trigger = Trigger::Semi;
        c.attacks[0].fire.rate = 4.17;
        let f = firing(
            &c,
            0,
            &sv(&[(StatKey::FireRate, 0.6), (StatKey::LockFireRate, 1.0)]),
        );
        close(f.fire_rate, 4.17);
        // (f) Magazine: 45 × 1.3 → 59; 2 × 1.2 → 2; 2 × 0.4 → 1; 1 × 0.4 → 1; 35 × 1.3 + 25 → 71 (E-6.6).
        let mag = |mag0: f64, pct: f64, flat: f64| {
            let t = TimingBase {
                mag0,
                sums: TimingSums {
                    magazine: pct,
                    magazine_flat: flat,
                    ..TimingSums::default()
                },
                ..f.sched.timing
            };
            t.eval(&TimingSums::default(), false).magazine
        };
        close(mag(45.0, 0.3, 0.0), 59.0);
        close(mag(2.0, 0.2, 0.0), 2.0);
        close(mag(2.0, -0.6, 0.0), 1.0);
        close(mag(1.0, -0.6, 0.0), 1.0);
        close(mag(35.0, 0.3, 25.0), 71.0);
    }

    #[test]
    fn tv_06_32_semi_cap_override_and_zoom_fire_rate() {
        // Komorex FR0 5, ΣFR 1.0: FR 10, FR_trig = min(10, 8) = 8; at the 3.5× zoom (−0.75): FR 6.25, FR_trig 6.25.
        let mut w = fixture(SNIPER);
        w.attacks[0].fire.rate = 5.0;
        w.attacks[0].fire.semi_cap = Some(8.0);
        let f = firing(&w, 0, &sv(&[(StatKey::FireRate, 1.0)]));
        close(f.fire_rate, 10.0);
        close(f.fire_rate_trig, 8.0);
        let f = firing(&w, 0, &sv(&[(StatKey::FireRate, 0.25)]));
        close(f.fire_rate, 6.25);
        close(f.fire_rate_trig, 6.25);
    }

    /// T06 request 9 (ruling "2026-12-01 · Manager · Rulings on wave 1"): the L2 magazine of `compile/build.rs` and the
    /// schedule's (`firing_stats` through `TimingBase::eval`) are one E-6.6 function with firing.rs semantics, on the
    /// fixture Incarnon weapon (Furis: Mag 35; "Incarnon Form" Mag_inc 280). A second form attack without its own
    /// charges takes its sibling's (06 E-6.14), and a `magazine_override` on the normal attack is not read: the two
    /// points where the former copy in build.rs differed.
    #[test]
    fn modded_magazine_is_one_function_for_l2_and_the_schedule() {
        use crate::stats::{StatVec, to_fixed};
        let w = fixture(PISTOL_FORM);
        let mut w2 = w.clone();
        let mut extra = w.attacks[1].clone();
        extra.key.idx = 2;
        extra.magazine_override = None;
        w2.attacks.push(extra);
        w2.attacks[0].magazine_override = Some(99.0);
        for weapon in [&w, &w2] {
            for (pct, flat) in [(0.0, 0.0), (0.3, 0.0), (-0.6, 0.0), (0.3, 25.0)] {
                let mut l2_sv = StatVec::ZERO;
                l2_sv.0[StatKey::Magazine.index()] = to_fixed(pct);
                l2_sv.0[StatKey::MagazineFlat.index()] = to_fixed(flat);
                let stage_sv = sv(&[(StatKey::Magazine, pct), (StatKey::MagazineFlat, flat)]);
                for (i, atk) in weapon.attacks.iter().enumerate() {
                    // Bit for bit: the same function on the same sums.
                    let sched = firing(weapon, i, &stage_sv).magazine.to_bits();
                    assert_eq!(
                        modded_magazine(weapon, atk, pct, flat).to_bits(),
                        sched,
                        "attack {i}"
                    );
                    assert_eq!(
                        crate::compile::build::magazine(weapon, atk, &l2_sv).map(f64::to_bits),
                        Some(sched),
                        "attack {i}"
                    );
                }
            }
        }
        // E-6.6: 35 × 1.3 = 45.5 → 46, + 25 → 71 (the override 99 is not read); the forms keep Mag_inc 280.
        close(modded_magazine(&w2, &w2.attacks[0], 0.3, 25.0), 71.0);
        close(modded_magazine(&w2, &w2.attacks[1], 0.3, 25.0), 280.0);
        close(modded_magazine(&w2, &w2.attacks[2], 0.3, 25.0), 280.0);
    }

    #[test]
    fn tv_06_04_bow_charge_time_with_bow_weighting() {
        // Paris: Speed Trigger 0.60 × 2 for bows (applied at lowering): CT = 0.5 / 2.2 = 0.227273; rifle weighting
        // would give 0.3125; with Arcane Acceleration (+0.90, w = 1): CT = 0.5 / 3.1 = 0.161290. Cycle CT + T_rel,
        // EFR 1.139896, ρ = 1, no reload lead (E-6.10).
        let w = fixture(BOW);
        let f = firing(&w, 1, &sv(&[(StatKey::FireRate, 1.2)]));
        assert_eq!(f.trigger, Trigger::Charge);
        assert!(f.sched.bow && f.sched.reload.no_lead);
        close(f.charge_time, 0.227273);
        close(f.magazine, 1.0);
        close(f.efr, 1.139896);
        close(f.duty, 1.0);
        let f = firing(&w, 1, &sv(&[(StatKey::FireRate, 0.6)]));
        close(f.charge_time, 0.3125);
        let f = firing(&w, 1, &sv(&[(StatKey::FireRate, 1.2 + 0.9)]));
        close(f.charge_time, 0.161290);
        // Magazine bonuses are ignored on bows (E-6.6).
        let f = firing(&w, 1, &sv(&[(StatKey::Magazine, 1.0)]));
        close(f.magazine, 1.0);
    }

    #[test]
    fn tv_06_19_20_10_reload_styles() {
        // TV-06-19 per shell: (0.75 + 0.5 × 10) / 1.3 = 4.423077; unmodded 3.75.
        let st = ReloadStyleInputs::ByRound {
            t_se: 0.75,
            t_sh: 0.5,
        };
        close(st.reload_time(0.0, true, 10.0, 0.30), 4.423077);
        close(st.reload_time(0.0, true, 6.0, 0.0), 3.75);
        // TV-06-20 battery (Basmu): from empty 2 + 21/42 = 2.5; RS 0.30: 2/1.3 + 0.5 = 2.038462; non-empty with
        // a_left 1: 0.2 + 20/42 = 0.676190 (the floor keeps a base below 0.5); debt a_left −0.45: 2.510714.
        let bat = ReloadStyleInputs::Regenerate {
            delay: 0.2,
            delay_empty: 2.0,
            rate: 42.0,
            rs_scales_delay: true,
        };
        close(bat.reload_time(0.0, true, 21.0, 0.0), 2.5);
        close(bat.reload_time(0.0, true, 21.0, 0.30), 2.038462);
        close(bat.reload_time(1.0, false, 21.0, 0.30), 0.676190);
        close(bat.reload_time(-0.45, true, 21.0, 0.0), 2.510714);
        // TV-06-10 (Flux Rifle): δ' = max(min(1, 0.5), 1/1.3) = 0.769231, T_rel = 0.769231 + 50/40 = 2.019231; Mag 80,
        // RS 0: 3.0. The Shedu exception keeps δ0.
        let flux = ReloadStyleInputs::Regenerate {
            delay: 1.0,
            delay_empty: 1.0,
            rate: 40.0,
            rs_scales_delay: true,
        };
        close(flux.reload_time(0.0, true, 50.0, 0.30), 2.019231);
        close(flux.reload_time(0.0, true, 80.0, 0.0), 3.0);
        let shedu = ReloadStyleInputs::Regenerate {
            delay: 1.0,
            delay_empty: 1.0,
            rate: 40.0,
            rs_scales_delay: false,
        };
        close(shedu.reload_time(0.0, true, 50.0, 0.30), 2.25);
        // Magazine style and the 0.05 guard of 1 + RS.
        let m = ReloadStyleInputs::Magazine { r0: 2.0 };
        close(m.reload_time(0.0, true, 45.0, 0.3), 2.0 / 1.3);
        close(m.reload_time(0.0, true, 45.0, -2.0), 40.0);
        close(
            ReloadStyleInputs::None.reload_time(0.0, true, 1.0, 0.0),
            0.0,
        );
    }

    #[test]
    fn reload_style_from_weapon_data() {
        // Battery fields → regenerate with the delay fallback; per shell → by_round; attack-level Reload first.
        let mut w = fixture(RIFLE);
        w.magazine.as_mut().unwrap().battery = Some(Battery {
            delay: 0.25,
            delay_empty: 0.0,
            rate: 50.0,
            rs_scales_delay: true,
        });
        w.reload = ReloadSpec::Regenerate;
        let f = firing(&w, 0, &sv(&[]));
        assert!(matches!(
            f.sched.reload.style,
            ReloadStyleInputs::Regenerate { delay, delay_empty, .. }
                if (delay - 0.25).abs() < 1e-12 && (delay_empty - 0.25).abs() < 1e-12
        ));
        close(f.reload_time, 0.25 + 75.0 / 50.0);
        let mut p = fixture(RIFLE);
        p.reload = ReloadSpec::PerShell {
            start_end: 0.75,
            per_shell: 0.5,
        };
        let f = firing(&p, 0, &sv(&[]));
        close(f.reload_time, 0.75 + 0.5 * 75.0);
        let mut o = fixture(RIFLE);
        o.attacks[0].reload_override = Some(1.8);
        close(firing(&o, 0, &sv(&[])).reload_time, 1.8);
    }

    /// The T08a-R2 data fields (CONTRACTS.md "T18"): attack-level battery fields, the Shedu delay exception, data
    /// `ReloadDelay = 0` and the Vadarya Prime `first` exception.
    #[test]
    fn t08a_r2_data_fields_reach_the_schedule_inputs() {
        let mut w = fixture(RIFLE);
        w.attacks[0].battery = Some(Battery {
            delay: 0.5,
            delay_empty: 1.0,
            rate: 10.0,
            rs_scales_delay: false,
        });
        let f = firing(&w, 0, &sv(&[]));
        assert!(matches!(
            f.sched.reload.style,
            ReloadStyleInputs::Regenerate { rate, rs_scales_delay: false, .. } if (rate - 10.0).abs() < 1e-12
        ));
        let mut w = fixture(RIFLE);
        assert!(!firing(&w, 0, &sv(&[])).sched.reload.no_lead);
        w.attacks[0].fire.reload_delay_zero = true;
        w.attacks[0].fire.no_first_flag = true;
        let f = firing(&w, 0, &sv(&[]));
        assert!(f.sched.reload.no_lead);
        assert_eq!(f.sched.first_mark, FirstMark::Never);
    }

    #[test]
    fn tv_06_11_falloff() {
        let fo = |start: f64, end: f64, r_f: f64| Falloff {
            start,
            end,
            min_factor: 1.0 - r_f,
        };
        // (a) 10-30 m to 20 % at d 20: Φ = 0.6, Φ_v = 0.5, Φ_eff = (60 + 30 + 20)/180 = 0.611111.
        let a = fo(10.0, 30.0, 0.8);
        let phi = falloff(Some(&a), 20.0, false, 0.0, 0.0);
        let phi_v = falloff_progenitor(Some(&a), 20.0, false, 0.0, 0.0);
        close(phi, 0.6);
        close(phi_v, 0.5);
        close(falloff_eff(100.0, 60.0, 20.0, phi, phi_v), 0.611111);
        // (b) Catchmoon 8-16 m, r_f 0.9375, d 12: 0.53125. (c) Rubico 400-600 m, r_f 0.5, d 500: 0.75.
        close(
            falloff(Some(&fo(8.0, 16.0, 0.9375)), 12.0, false, 0.0, 0.0),
            0.53125,
        );
        close(
            falloff(Some(&fo(400.0, 600.0, 0.5)), 500.0, false, 0.0, 0.0),
            0.75,
        );
        // (d) ΣPS 0.5 scales the ranges to 15-45 m: Φ(20) = 0.866667.
        close(falloff(Some(&a), 20.0, false, 0.5, 0.0), 0.866667);
        // (e) multi-target reference: Tonkor 650, radius 7 m, r_f 0.7: 422.5 at 3.5 m, 195 at the edge.
        let t = fo(0.0, 7.0, 0.7);
        close(650.0 * falloff(Some(&t), 3.5, true, 0.0, 0.0), 422.5);
        close(650.0 * falloff(Some(&t), 7.0, true, 0.0, 0.0), 195.0);
        // Radius bonuses scale only d_e of an AoE; no falloff record: 1.
        close(falloff(Some(&t), 7.0, true, 0.0, 1.0), 0.65);
        close(falloff(None, 100.0, false, 0.0, 0.0), 1.0);
        close(falloff_progenitor(None, 100.0, false, 0.0, 0.0), 1.0);
    }

    #[test]
    fn tv_06_33_flight_time_and_range() {
        // Kuva Ogris rocket ShotSpeed 60 at d 30: h = s + 0.5; ΣPS 0.5: s + 0.333333 (E-6.22).
        close(
            flight_time(ShotType::Projectile, Some(60.0), 0.0, 30.0),
            0.5,
        );
        close(
            flight_time(ShotType::Projectile, Some(60.0), 0.5, 30.0),
            0.333333,
        );
        close(flight_time(ShotType::HitScan, Some(60.0), 0.0, 30.0), 0.0);
        close(flight_time(ShotType::Projectile, Some(60.0), 0.0, 0.0), 0.0);
        // Braton Prime (hitscan, 300 m) at 350 m: out of range; Rubico (Range 1000) at 500 m: in range; a Range on a
        // Projectile attack is ignored (EC-06-82); HELD beams use their range.
        assert!(out_of_range(
            ShotType::HitScan,
            Trigger::Auto,
            Some(300.0),
            350.0
        ));
        assert!(!out_of_range(
            ShotType::HitScan,
            Trigger::Semi,
            Some(1000.0),
            500.0
        ));
        assert!(!out_of_range(
            ShotType::Projectile,
            Trigger::Auto,
            Some(30.0),
            35.0
        ));
        assert!(out_of_range(
            ShotType::HitScan,
            Trigger::Held,
            Some(18.0),
            20.0
        ));
    }

    #[test]
    fn tv_06_27_child_links_and_counts() {
        // Kuva Bramma: arrow → "Radial Attack" 1, "Cluster Bomb Contact" 3 (first split of the chain), "Cluster Bomb
        // Explosion" 3 per arrow = 1 per contact (the chain already split). Each count × p_i of the projectile arrow.
        let mut w = fixture(BOW_CHILDREN);
        let mut contact = w.attacks[1].clone();
        contact.key.idx = 3;
        contact.key.slug = "contact".into();
        contact.parent = Some(AttackIdx(0));
        contact.multishot = 3.0;
        contact.shot = ShotType::Projectile;
        let mut explosion = w.attacks[1].clone();
        explosion.key.idx = 4;
        explosion.key.slug = "explosion".into();
        explosion.parent = Some(AttackIdx(3));
        explosion.multishot = 3.0;
        w.attacks.push(contact);
        w.attacks.push(explosion);
        let f = firing(&w, 0, &sv(&[]));
        let links = &f.sched.children[..usize::from(f.sched.n_children)];
        assert_eq!(links.len(), 4);
        let by_attack = |a: u8| links.iter().position(|l| l.attack == AttackIdx(a)).unwrap();
        let (blast, bubble, contact, explosion) =
            (by_attack(1), by_attack(2), by_attack(3), by_attack(4));
        assert!(links[blast].parent.is_none() && links[blast].per_projectile);
        close(links[blast].split, 1.0);
        close(links[bubble].delay, 1.3);
        close(links[contact].split, 3.0);
        assert_eq!(links[explosion].parent, Some(contact as u8));
        assert!(!links[explosion].per_projectile);
        close(links[explosion].split, 1.0);
        assert!(contact < explosion, "every link after its parent link");
        // A hitscan parent: one instance per shot ("Charged Shot AoE": 1 per shot whatever MS).
        let mut h = fixture(BOW_CHILDREN);
        h.attacks[0].shot = ShotType::HitScan;
        let f = firing(&h, 0, &sv(&[]));
        assert!(!f.sched.children[0].per_projectile);
        // Lingering child (Torid "Poison Cloud" D_e 10, FireRate 1) and the FireRate 0 fallback (Tysis).
        let mut t = fixture(LAUNCHER_CLOUD);
        let f = firing(&t, 0, &sv(&[]));
        let l = f.sched.children[0].lingering.unwrap();
        close(l.duration, 10.0);
        close(l.rate, 1.0);
        t.attacks[1].lingering.as_mut().unwrap().tick_rate = 0.0;
        t.attacks[1].lingering.as_mut().unwrap().effect_duration = 2.0;
        let f = firing(&t, 0, &sv(&[]));
        close(f.sched.children[0].lingering.unwrap().rate, 1.0);
    }

    #[test]
    fn incarnon_form_inputs_and_sibling_magazine() {
        // TV-06-35: Onos "Incarnon Form Charge Attack" takes Mag_inc 350 from the sibling form attack; no AE, no
        // magazine bonus, no reload, no `first` (E-6.13, E-6.14). T_sw = T_rel of the normal form.
        let mut w = fixture(PISTOL_FORM);
        w.attacks[1].magazine_override = Some(350.0);
        let mut charge = w.attacks[1].clone();
        charge.key.idx = 2;
        charge.key.slug = "form_charge".into();
        charge.magazine_override = None;
        charge.ammo_cost = 50.0;
        charge.fire.trigger = Trigger::Charge;
        charge.fire.rate = 0.25;
        charge.fire.held = None;
        w.attacks.push(charge);
        let f = firing(
            &w,
            2,
            &sv(&[(StatKey::AmmoEff, 0.5), (StatKey::Magazine, 1.0)]),
        );
        close(f.magazine, 350.0);
        close(f.ammo_eff, 0.0);
        close(f.ammo_cost, 50.0);
        assert!(matches!(f.sched.reload.style, ReloadStyleInputs::None));
        assert_eq!(f.sched.first_mark, FirstMark::Never);
        let form = f.sched.form.unwrap();
        close(form.mag, 350.0);
        // Normal form: Mag 35 × (1 + 1.0) = 70, reload 1.4 s.
        close(form.t_sw, 1.4);
        close(f.duty, 1.0);
        close(f.efr, 0.25);
    }

    #[test]
    fn spool_kohm_and_trigger_normalisation() {
        // Gorgon: Auto-Spool with the data cadence (E-6.17).
        let f = firing(&fixture(SPOOL), 0, &sv(&[]));
        assert_eq!(f.trigger, Trigger::AutoSpool);
        let sp = f.sched.spool.unwrap();
        close(sp.start, 0.2);
        close(sp.step, 0.10667);
        assert_eq!(f.spool_shots, 9);
        // Fallback step (1 − s_sp)/(S_sp − 1); Auto-Spool without a cadence is AUTO (Deth Machine Rifle).
        let mut w = fixture(SPOOL);
        w.attacks[0].fire.spool = Some(Spool {
            shots: Some(5),
            start_frac: 0.2,
            step: None,
        });
        close(firing(&w, 0, &sv(&[])).sched.spool.unwrap().step, 0.2);
        w.attacks[0].fire.spool = None;
        let f = firing(&w, 0, &sv(&[]));
        assert_eq!(f.trigger, Trigger::Auto);
        assert!(f.sched.spool.is_none());
        // Kohm family: P_max and the full-spool cost max(1, P_max/3)·(1 − AE) (E-6.18, dps_burst).
        let mut k = fixture(SPOOL);
        k.attacks[0].fire.kohm = Some(KohmSpec {
            max_pellets: 12,
            start_frac: 0.199809,
        });
        k.attacks[0].fire.spool = Some(Spool {
            shots: Some(5),
            start_frac: 0.199809,
            step: Some(0.200048),
        });
        let f = firing(&k, 0, &sv(&[]));
        assert_eq!(f.sched.kohm_max_pellets, 12);
        close(f.ammo_cost, 4.0);
        // Active → SEMI, Auto-Burst → BURST.
        let mut a = fixture(RIFLE);
        a.attacks[0].fire.trigger = Trigger::Active;
        assert_eq!(firing(&a, 0, &sv(&[])).trigger, Trigger::Semi);
        a.attacks[0].fire.trigger = Trigger::AutoBurst;
        assert_eq!(firing(&a, 0, &sv(&[])).trigger, Trigger::Burst);
    }

    #[test]
    fn infinite_no_reload_and_robotic_marks() {
        // Exalted infinite weapon: cost factor 0, no magazine, no reload, ρ = 1 (E-6.7, E-6.29).
        let f = firing(&fixture(EXALTED), 0, &sv(&[]));
        close(f.sched.cost_factor, 0.0);
        assert!(f.magazine.is_infinite());
        assert!(matches!(f.sched.reload.style, ReloadStyleInputs::None));
        close(f.duty, 1.0);
        close(f.efr, 1.67);
        // Epitaph-style no-reload weapon: displayed Mag 1, no ammo, `first` on every shot (06 §6.4).
        let mut e = fixture(RIFLE);
        e.reload = ReloadSpec::None;
        e.magazine.as_mut().unwrap().size = 1.0;
        let f = firing(&e, 0, &sv(&[]));
        assert_eq!(f.sched.first_mark, FirstMark::EveryShot);
        close(f.sched.cost_factor, 0.0);
        close(f.magazine, 1.0);
        // Infinite-ammo source (Arcane Pistoleer under all_max): cost factor 0 on a magazine weapon.
        let f = firing(&fixture(RIFLE), 0, &sv(&[(StatKey::InfiniteAmmo, 1.0)]));
        close(f.sched.cost_factor, 0.0);
        close(f.magazine, 75.0);
        // Robotic weapons never set `first` (E-6.13).
        let mut r = fixture(RIFLE);
        r.slot = WeaponSlot::Companion;
        r.class = WeaponClass::CompanionWeapon;
        assert_eq!(firing(&r, 0, &sv(&[])).sched.first_mark, FirstMark::Never);
        // AE above the cap: min(0.75, ΣAE).
        close(
            firing(&fixture(RIFLE), 0, &sv(&[(StatKey::AmmoEff, 0.9)])).ammo_eff,
            0.75,
        );
    }

    #[test]
    fn volley_and_reload_triggered_inputs() {
        // Arbucep-like volley group of three members, each with a radial child (06 E-6.14b; ENG-20).
        let mut w = fixture(BOW_CHILDREN);
        w.attacks.truncate(1);
        w.groups.clear();
        for i in 1..3u8 {
            let mut m = w.attacks[0].clone();
            m.key.idx = i;
            m.key.slug = format!("member_{i}").into();
            w.attacks.push(m);
        }
        for i in 0..3u8 {
            let mut c = fixture(BOW_CHILDREN).attacks[1].clone();
            c.key.idx = 3 + i;
            c.key.slug = format!("radial_{i}").into();
            c.parent = Some(AttackIdx(i));
            w.attacks.push(c);
        }
        w.groups.push(AttackGroup {
            members: [AttackIdx(0), AttackIdx(1), AttackIdx(2)]
                .into_iter()
                .collect(),
            combinable: false,
            summed: true,
            volley: true,
        });
        let f = firing(&w, 0, &sv(&[]));
        let v = f.sched.volley.unwrap();
        assert_eq!(v.members, 3);
        assert_eq!(v.lead, AttackIdx(0));
        assert_eq!(&v.attacks[..3], &[AttackIdx(0), AttackIdx(1), AttackIdx(2)]);
        close(v.cost_per_pull, 3.0);
        let links = &f.sched.children[..usize::from(f.sched.n_children)];
        assert_eq!(links.len(), 3);
        for (m, l) in links.iter().enumerate() {
            assert_eq!(l.member as usize, m);
            assert_eq!(l.root, AttackIdx(m as u8));
            assert_eq!(l.attack, AttackIdx(3 + m as u8));
            assert!(l.parent.is_none());
        }
        // Reload-triggered attacks of the primary (06 §9.5): "Reload From Empty" by its role RELOAD_FROM_EMPTY, the
        // other at partial reloads, whatever the attack keys say; their child links hang off them (root).
        let mut r = fixture(RIFLE);
        for (i, slug, roles) in [
            (1u8, "partial_grenade", AttackRoles::RELOAD_TRIGGERED),
            (
                2,
                "grenade",
                AttackRoles::RELOAD_TRIGGERED | AttackRoles::RELOAD_FROM_EMPTY,
            ),
        ] {
            let mut a = r.attacks[0].clone();
            a.key.idx = i;
            a.key.slug = slug.into();
            a.roles = roles;
            r.attacks.push(a);
        }
        let mut c = fixture(BOW_CHILDREN).attacks[1].clone();
        c.key.idx = 3;
        c.parent = Some(AttackIdx(2));
        r.attacks.push(c);
        let f = firing(&r, 0, &sv(&[]));
        assert_eq!(f.sched.on_reload.from_empty, Some(AttackIdx(2)));
        assert_eq!(f.sched.on_reload.partial, Some(AttackIdx(1)));
        assert_eq!(f.sched.n_children, 1);
        let l = f.sched.children[0];
        assert_eq!(
            (l.attack, l.root, l.parent),
            (AttackIdx(3), AttackIdx(2), None)
        );
        let f = firing(&r, 1, &sv(&[]));
        assert_eq!(f.sched.on_reload, ReloadTriggered::default());
    }

    #[test]
    fn returning_and_gauge_inputs() {
        // TV-06-37: speargun throw T_ret = attack Reload / (1 + RS); no cost, no reload (06 §6.4).
        let mut w = fixture(RIFLE);
        w.attacks[0].roles = AttackRoles::RETURNING | AttackRoles::SPEARGUN_THROW;
        w.attacks[0].reload_override = Some(2.0);
        let f = firing(&w, 0, &sv(&[]));
        close(f.sched.t_ret.unwrap(), 2.0);
        close(f.ammo_cost, 0.0);
        close(f.efr, 0.5);
        close(f.duty, 1.0);
        close(
            firing(&w, 0, &sv(&[(StatKey::ReloadSpeed, 1.0)]))
                .sched
                .t_ret
                .unwrap(),
            1.0,
        );
        // The Cedo glaive keeps its time.
        w.attacks[0].roles = AttackRoles::RETURNING;
        w.attacks[0].reload_override = Some(5.0);
        close(
            firing(&w, 0, &sv(&[(StatKey::ReloadSpeed, 1.0)]))
                .sched
                .t_ret
                .unwrap(),
            5.0,
        );
        // TV-06-43: gauge-gated attack, no steady metrics.
        let mut g = fixture(RIFLE);
        g.attacks[0].roles = AttackRoles::GAUGE_GATED;
        let f = firing(&g, 0, &sv(&[]));
        assert!(f.gauge_gated);
        close(f.efr, 0.0);
        close(f.duty, 0.0);
    }

    #[test]
    fn touched_rows_follow_the_code_paths() {
        use std::sync::Mutex;
        struct Rows(Mutex<Vec<&'static str>>);
        impl crate::TraceSink for Rows {
            fn enabled(&self) -> bool {
                true
            }
            fn record(&self, _entry: crate::trace::TraceEntry) {}
            fn touch_row(&self, row: &'static str) {
                self.0.lock().unwrap().push(row);
            }
        }
        let rows = Rows(Mutex::new(Vec::new()));
        let rules = crate::test_support::mini_rules();
        let ctx = crate::StageCtx::traced(&rules, CompatFlags::empty(), &rows);
        let w = fixture(BOW);
        let _ = firing_stats(&ctx, &w.attacks[1], &assembled(&w), &sv(&[]));
        assert!(rows.0.lock().unwrap().contains(&"D-075"));
        rows.0.lock().unwrap().clear();
        let w = fixture(BEAM);
        let _ = firing_stats(&ctx, &w.attacks[0], &assembled(&w), &sv(&[]));
        assert!(rows.0.lock().unwrap().contains(&"D-078"));
        assert!(!rows.0.lock().unwrap().contains(&"D-075"));
        rows.0.lock().unwrap().clear();
        let w = fixture(RIFLE);
        let _ = firing_stats(&ctx, &w.attacks[0], &assembled(&w), &sv(&[]));
        assert!(
            rows.0.lock().unwrap().is_empty(),
            "{:?}",
            rows.0.lock().unwrap()
        );
        // D-080: a positive ΣFR shortens BD alike in both profiles; only a negative one differs (E-6.5).
        let mut b = fixture(RIFLE);
        b.attacks[0].fire.trigger = Trigger::Burst;
        b.attacks[0].fire.burst = Some(Burst {
            count: 3,
            delay: 0.061,
        });
        for (fire, touched) in [(0.6, false), (-0.2, true)] {
            rows.0.lock().unwrap().clear();
            let _ = firing_stats(
                &ctx,
                &b.attacks[0],
                &assembled(&b),
                &sv(&[(StatKey::FireRate, fire)]),
            );
            assert_eq!(rows.0.lock().unwrap().contains(&"D-080"), touched, "{fire}");
        }
    }

    #[test]
    fn infinite_bow_keeps_its_nock_cycle() {
        // 06 §11.3 (Artemis Bow: "Mag 1 nock cycle kept"), E-6.26 (exalted bows: EFR = 1/(CT + T_rel)). A bow marked
        // infinite (trait or Magazine 0) keeps Mag 1, its reload and one arrow per shot; its data AmmoCost is energy.
        let mut w = fixture(BOW);
        let plain = firing(&w, 1, &sv(&[]));
        w.traits |= WeaponTraits::INFINITE_AMMO;
        w.magazine.as_mut().unwrap().infinite = true;
        w.magazine.as_mut().unwrap().size = 0.0;
        w.attacks[1].ammo_cost = 15.0;
        let f = firing(&w, 1, &sv(&[]));
        assert!(f.sched.bow);
        close(f.magazine, 1.0);
        close(f.reload_time, 0.65);
        close(f.sched.timing.cost0, 1.0);
        close(f.ammo_cost, 1.0);
        close(f.sched.cost_factor, 1.0);
        close(f.efr, 1.0 / (0.5 + 0.65));
        close(f.efr, plain.efr);
        close(f.duty, 1.0);
        // A non-bow weapon marked infinite stays an infinite-ammo state.
        close(
            firing(&fixture(EXALTED), 0, &sv(&[])).sched.cost_factor,
            0.0,
        );
    }

    #[test]
    fn tv_06_27_zymos_gates_through_the_chain() {
        // Zymos: "Headshot Explosion" (HEADSHOT_ONLY, STUN_GATED, ExplosionDelay 1.1) → 6 "Homing Spore Contact"
        // (first split) → "Homing Spore Explosion" 1 per contact. The spores inherit both gates (06 §9.2, AttackRoles
        // STUN_GATED "its own children inherit the gate"), so T-03 = body gives 0 of each and an overguarded target
        // 1 explosion and 0 spores when the evaluators apply the gates (T15a, T16).
        let mut w = fixture(BOW_CHILDREN);
        w.attacks.truncate(1);
        let mut hx = fixture(BOW_CHILDREN).attacks[1].clone();
        hx.key.idx = 1;
        hx.roles = AttackRoles::RADIAL
            | AttackRoles::CHILD
            | AttackRoles::HEADSHOT_ONLY
            | AttackRoles::STUN_GATED
            | AttackRoles::RADIAL_PARENT_PART;
        hx.explosion_delay = Some(1.1);
        let mut contact = fixture(BOW_CHILDREN).attacks[1].clone();
        contact.key.idx = 2;
        contact.roles = AttackRoles::CHILD;
        contact.shot = ShotType::Projectile;
        contact.parent = Some(AttackIdx(1));
        contact.multishot = 6.0;
        let mut spore = fixture(BOW_CHILDREN).attacks[1].clone();
        spore.key.idx = 3;
        spore.parent = Some(AttackIdx(2));
        spore.multishot = 6.0;
        w.attacks.extend([hx, contact, spore]);
        let f = firing(&w, 0, &sv(&[]));
        let links = &f.sched.children[..usize::from(f.sched.n_children)];
        assert_eq!(links.len(), 3);
        let want = [
            (1u8, None, 1.0, 1.1),
            (2, Some(0u8), 6.0, 0.0),
            (3, Some(1), 1.0, 0.0),
        ];
        for (l, (a, parent, split, delay)) in links.iter().zip(want) {
            assert_eq!(
                (l.attack, l.parent, l.root),
                (AttackIdx(a), parent, AttackIdx(0))
            );
            close(l.split, split);
            close(l.delay, delay);
            assert!(l.needs_head && l.needs_stun, "{l:?}");
        }
        // A headshot-only child without the stun gate (Vectis "Incarnon Form Headshot AoE") passes no stun gate on.
        let mut v = w.clone();
        v.attacks[1].roles = AttackRoles::RADIAL | AttackRoles::CHILD | AttackRoles::HEADSHOT_ONLY;
        let f = firing(&v, 0, &sv(&[]));
        assert!(
            f.sched.children[..3]
                .iter()
                .all(|l| l.needs_head && !l.needs_stun)
        );
    }

    #[test]
    fn tv_06_32_zoom_only_child_and_retain_children() {
        // Komorex "3.5x Zoom Radial Attack": one per projectile at the 3.5× zoom; at 2× zoom (or `none`) L3 leaves it
        // out with `retain_children`, which also drops the links below it and renumbers the parents (06 §9.1, T-38).
        let mut w = fixture(BOW_CHILDREN);
        w.attacks[1].roles = AttackRoles::RADIAL | AttackRoles::CHILD | AttackRoles::ZOOM_ONLY;
        // A grandchild below the bubble (link 1), to see the renumbering.
        let mut below = fixture(BOW_CHILDREN).attacks[1].clone();
        below.key.idx = 3;
        below.parent = Some(AttackIdx(2));
        w.attacks.push(below);
        let f = firing(&w, 0, &sv(&[]));
        let kept = |s: &ScheduleInputs| -> Vec<(AttackIdx, Option<u8>)> {
            s.children[..usize::from(s.n_children)]
                .iter()
                .map(|l| (l.attack, l.parent))
                .collect()
        };
        assert_eq!(
            kept(&f.sched),
            [
                (AttackIdx(1), None),
                (AttackIdx(2), None),
                (AttackIdx(3), Some(1))
            ]
        );
        let zoom = f.sched.children[0];
        assert!(zoom.per_projectile);
        close(zoom.split, 1.0);
        let zoom_only = |l: &ChildLink| {
            w.attacks[l.attack.idx()]
                .roles
                .contains(AttackRoles::ZOOM_ONLY)
        };
        let mut s = f.sched;
        s.retain_children(|l| !zoom_only(l));
        assert_eq!(kept(&s), [(AttackIdx(2), None), (AttackIdx(3), Some(0))]);
        // Dropping a link drops the links below it.
        let mut s = f.sched;
        s.retain_children(|l| l.attack != AttackIdx(2));
        assert_eq!(kept(&s), [(AttackIdx(1), None)]);
    }
}
