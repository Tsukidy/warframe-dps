Status: reviewed (spec)

# Damage-calculation spec, part 06: ranged firing model

This document defines how a ranged attack turns its stats into a timed sequence of shots, hits, reloads and
time-dependent multipliers. Both evaluators of `00-overview.md` section 4 consume the same deterministic schedule
defined here (overview 4.1: "the schedule never depends on random draws"). It follows the template of overview 0.4.

Related documents: `00-overview.md` (notation, master formulas, register, toggles), `01-damage-composition.md`
(base vector, progenitor, Incarnon flat, kitgun base damage consumer), `02-crit-status-multishot.md` (pellet counts,
beam merge CD-10, body-part rules, Kohm status division), `03-status-effects.md` (DoT, Napalm proc details),
`04-conditional-bonuses-and-buffs.md` (`G`, `G_F` membership, CO ratios of child projectiles, buff catalogue and
trigger model), `05-enemies.md`, `07-melee.md` (melee schedule), `08-evaluation-and-outputs.md` (how the schedule is
walked), `09-build-rules.md` (legality, e.g. Synth Charge magazine requirement, Cannonade trigger requirement).

Contents:

- [1. Scope and stages](#1-scope-and-stages)
- [2. Inputs](#2-inputs)
- [3. Outputs and symbols added](#3-outputs-and-symbols-added)
- [4. Data model: wiki module fields and normalisation](#4-data-model-wiki-module-fields-and-normalisation)
- [5. Modded timing stats](#5-modded-timing-stats)
- [6. The schedule generator](#6-the-schedule-generator)
- [7. Time-dependent multipliers](#7-time-dependent-multipliers)
- [8. Distance: falloff and range](#8-distance-falloff-and-range)
- [9. Parent and child attacks](#9-parent-and-child-attacks)
- [10. Steady-state quantities: EFR, shots per magazine, duty](#10-steady-state-quantities-efr-shots-per-magazine-duty)
- [11. Weapon families](#11-weapon-families)
- [12. Worked examples](#12-worked-examples)
- [13. Edge cases](#13-edge-cases)
- [14. Inspiration differences](#14-inspiration-differences)
- [15. Open questions](#15-open-questions)
- [16. Test vectors](#16-test-vectors)
- [17. Review notes](#17-review-notes)

Citation keys are those of overview 0.2. `F:weapon` = `research/findings/wiki-weapon-mechanics.md`. Wiki pages are
cited as `W:<Page>` with line numbers of the cached raw copy in `research/external/cache/wiki/` where given.
`M:Weapons.lua` and `M:StatObject.lua` are `research/external/cache/wiki-modules/raw/Weapons.lua` and
`.../StatObject.lua` (fetched 2026-11-23). `D:<weapon>` is a record of `Module:Weapons/data/*` as converted in
`research/external/cache/poc/out/` (data, 2026-11).

---

## 1. Scope and stages

**Owns** (overview 7.1, row `06`): the ranged shot-schedule generator used by both evaluators; fire rate (bow ×2,
semi-auto cap, Cannonade lock, floor); burst; charge (including partial charges); beams (ticks, ammo, ramp); spool
(including Kohm pellets); shotguns (pellet timing and falloff only); AoE and falloff (Φ(d), progenitor falloff,
Incarnon-flat exception, radial headshot rule); parent and child attacks; magazine, ammo cost, ammo efficiency,
infinite ammo; reload (standard, per shell, battery, magazine-1, Vectis, Epitaph); first/last-shot schedule; sniper
combo (count, multiplier, decay); kitgun assembly; arch-guns; exalted ranged weapons; companion weapons; Incarnon form
(magazine, switch time); duty ρ per class.

**Not owned**: crit, status and multishot math (`02`; this document only says *when* a shot happens and how many
base pellets a Kohm-family shot has), CO ratios of child projectiles and the bucket of each multiplier (`04`), DoT
math including Nightwatch Napalm tick damage (`03`), melee timing (`07`), how the evaluators walk the schedule (`08`).

**Stages.** No stage of overview 3.1 is owned outright. This document supplies: the falloff factor Φ inside `G_F`
(ST-4); the timing-driven members of `G` (ST-5): beam ramp, sniper combo, first/last-shot flags, Peacemaker damage
ramp; kitgun base stats to ST-1; the `aoe_radial` flag that selects the radial branch of E-7 (ST-6: the body part's
P and h, `Part = P_body·(1 − ΣBP)·M_son`, 9.6); the number of child damage instances per parent shot (9.2; `02`
applies no multishot to a child); and the schedule consumed by `08`.

---

## 2. Inputs

| Symbol / input | Owner | Use here |
|---|---|---|
| weapon and attack records (section 4) | data pipeline (`docs/data/`) | base timing stats |
| `sum_ms`, `ms`, pellet count rule E-10 | `02` | child counts (9.2), sniper combo count (7.2), Munitions Grit cost |
| `progenitor_frac`, `base_listed[t]`, `incarnon_flat`, `str_base_mult` | `01` | Φ_eff weighting (8.3) |
| buff catalogue: fire-rate, reload, magazine, ammo-efficiency, charge, radius, projectile-speed bonuses and their condition class | `04` | sums of 5.1-5.7, ΣPS and ΣRadius (8.1) |
| zoom-level selection of a weapon (`04` §5.12, D-406: default highest under `all_max`) | `04` | zoom fire-rate change (5.1), zoom-only children (9.1) |
| hit location T-03; target stun capability (Demolishers, overguarded units) | overview 6, `05` | headshot-only children (9.2) |
| conditions toggle T-02, distance T-27, sniper combo T-12, fight window T-01, TTK horizon `t_ttk_max` | overview 6, 4 | schedule horizon, falloff, sniper combo |
| behaviour fields BP-15 `hits_on_target`, BP-16 `burst_or_direct`, BP-20 `gauge_fill`, BP-21 `aim_state`, BP-22 `trigger_use`, BP-23 `beam_ramp_start`, BP-27 `incarnon_use` | `10` §2.2 (automatic values `10` §3.4) | Boar's beams (7.1), arming distance (8.2), gauge records (4.3, 6.7), aim state (5.9), spool state (7.3, 7.4), beam ramp (7.1), Incarnon cycle (4.1, 6.6) |

---

## 3. Outputs and symbols added

Overview symbols used with their overview meaning: `fire_rate` FR, `eff_fire_rate` EFR, `charge_time` CT,
`burst_count` BC, `burst_delay` BD, `magazine` Mag, `ammo_cost` cost, `ammo_eff` AE, `shots_per_mag` N_mag, `t_mag`
T_mag, `t_reload` T_rel, `duty` ρ, `distance` d, `falloff(d)` Φ(d), `sniper_combo_mult` M_snp.

**Symbols added** (overview 0.3 requires a domain prefix):

| ID | Symbol | Unit | Meaning |
|---|---|---|---|
| `fire_rate_base` | FR0 | 1/s | data `FireRate` of the attack; always a finite number (4.1) |
| `fire_no_gap` | – | bool | data `CalcIgnoresFireRate` (Lanka only): the 1/FR term after a shot is 0 on the CHARGE attacks of the weapon (4.1, 5.8, 6.4); FR itself keeps its number |
| `charge_fixed`, `burst_fixed` | – | bool | hand records (4.3): fire-rate bonuses do not change CT (E-6.4) or BD (E-6.5) |
| `aim_state` | – | enum | `follows_t38`, `aimed`, `hip`: field BP-21 of a firing attack; its children follow it (5.9) |
| `fire_sum` | ΣFR | bonus | fire-rate bucket after the bow weighting (E-6.1) |
| `fire_mult` | ΠM_fr | factor | product of the static multiplicative fire-rate factors from the `04` catalogue; it excludes the Peacemaker fire-rate ramp (applied only by E-6.19) and the spool curve (E-6.17) |
| `fire_rate_trig` | FR_trig | 1/s | fire rate after the semi-auto cap (E-6.3) |
| `fire_semi_cap` | FR_cap | 1/s | semi-auto cap, 10 unless overridden |
| `fire_locked` | lock | bool | a Cannonade mod is installed |
| `charge_time_base`, `burst_delay_base` | CT0, BD0 | s | data `ChargeTime`, `BurstDelay` |
| `burst_count_cur` | BC_cur | count | shots of the current burst: BC for BURST, the shots the magazine can pay for MAG_BURST (E-6.11) |
| `mag_base`, `mag_sum`, `mag_flat` | Mag0, ΣMag, Mag+ | rounds, bonus, rounds | data `Magazine`, percent bucket, flat additions |
| `ammo_cost_base`, `ammo_cost_eff` | cost0, c | rounds | data `AmmoCost` (default 1), cost per shot after AE |
| `ammo_cmp_eff` | AE_cmp | bonus | ammo efficiency of Primary Compression (E-6.31), a member of ΣAE |
| `ammo_live` | a | rounds | live magazine content (may be negative: ammo debt) |
| `ammo_left` | a_left | rounds | value of `ammo_live` after the shot that ends a magazine (input of E-6.9) |
| `reload_base`, `reload_sum` | R0, RS | s, bonus | data `Reload` (attack field first), reload-speed bucket |
| `reload_style` | – | enum | `magazine`, `by_round`, `regenerate` (data `ReloadStyle`, absent = `magazine`; 5.7) |
| `reload_rech_delay`, `reload_rech_rate` | δ_rech, ρ_rech | s, rounds/s | battery delay (data `ReloadDelayEmpty`, else `ReloadDelay`) and `ReloadRate` |
| `reload_rech_delay0`, `reload_rech_delay_mod` | δ0, δ_rech' | s | battery delay before and after reload-speed bonuses (E-6.9) |
| `reload_n_load`, `reload_n_regen` | n_load, n_regen | rounds | shells loaded per per-shell reload; rounds regenerated per battery recharge (E-6.9) |
| `reload_empty_fixed` | T_e | s | hand record (4.3): the whole reload from empty takes this time (Haalvu 2 s, E-6.9) |
| `reload_shell_t`, `reload_startend_t` | t_sh, t_se | s | per-shell reload split (hand-authored) |
| `reload_lead` | δ_rel | s | time from the last shot of a magazine to the start of its reload (E-6.10) |
| `reload_from_empty` | from_empty | bool | the reload starts with `a_left ≤ 1e-9` (HUD counter 0) |
| `t_cycle` | T_cyc | s | magazine cycle: T_mag + T_rel |
| `throw_retrieve_t` | T_ret | s | speargun retrieval time after a throw (data attack `Reload`, 6.4) |
| `spool_shots`, `spool_start`, `spool_step`, `spool_end` | S_sp, s_sp, Δ_sp, s_end | count, fraction, fraction, fraction | spool cadence; Δ_sp < 0 with a lower bound s_end is a falling curve (E-6.17) |
| `kohm_pellets` | n_k | count | innate pellets of the k-th shot of a Kohm-family attack |
| `ramp_start` | s_rmp | fraction | low value of the beam ramp: field BP-23 (E-6.15) |
| `ramp_printed` | ω | 0 or 1 | 0 if s_rmp is a value printed on the weapon page, read as the level of the first tick; 1 if s_rmp is the start of the ramp and the first tick lies one interval into it (E-6.15) |
| `ramp_time` | t_rmp | s | time from s_rmp to 1 (0.6; Basmu 0.5) |
| `ramp_level` | L | fraction | level of a tick |
| `ramp_onos` | M_ons | factor | damage ramp of the Onos form's held beam (E-6.32; member of `G`) |
| `snp_min`, `snp_reset`, `snp_count` | C_min, D_snp, c_snp | count, s, count | sniper combo minimum, reset time, counter |
| `pm_burst`, `pm_dmg_mult` | b_pm, M_pm | count, factor | Peacemaker burst index and damage ramp (E-6.19; member of `G`, `04`) |
| `falloff_start`, `falloff_end`, `falloff_red` | d_s, d_e, r_f | m, m, fraction | data `Falloff` |
| `falloff_ps_sum`, `falloff_radius_sum` | ΣPS, ΣRadius | bonus | projectile-speed and radius bonuses, summed over the `04` catalogue entries of those kinds (8.1, 8.5) |
| `falloff_prog`, `falloff_eff` | Φ_v, Φ_eff | factor | progenitor falloff, effective falloff factor in `G_F` |
| `falloff_cmp` | k_cmp | factor | 0.2 while Primary Compression shrinks the radius of the attack, else 1 (E-6.20) |
| `arming_distance` | d_arm | m | a projectile that hits nearer than this does not explode (E-6.33); absent = 0 |
| `aoe_dist` | d_aoe | m | distance of the target from an AoE epicentre (0 for the directly hit target) |
| `aoe_radial` | – | bool | damage instance of a radial (AoE) attack: E-7's radial branch (body part's P and h, `P_body·(1 − ΣBP)·M_son`; `radial_parent_part` attacks use the parent instance's part, 9.6), no head/weak-point triggers (9.6); the `is_radial` flag of `08`'s event record |
| `child_count`, `child_needs_head` | n_child, – | count, bool | child damage instances per parent shot (E-6.24); the child exists only on headshots (9.2) |
| `inc_charges`, `inc_switch_t` | Mag_inc, T_sw | rounds, s | Incarnon form magazine (`IncarnonCharges`) and switch time |
| `inc_gauge_gain`, `inc_gauge_hit` | g_inc, – | rounds, enum | form rounds gained per counting hit of the normal form (`IncarnonChargeGain`) and which hits count: `weak_point` or `direct` (4.1) |
| `gauge_size`, `gauge_per_hit`, `gauge_per_wp`, `gauge_per_s`, `gauge_per_kill` | – | gauge units | record of a gauge-gated attack (4.3, 6.7) |
| `attack_dmg_factor` | – | factor | true damage of an attack relative to its module value (4.3); absent = 1 |
| `chamber_first_bonus`, `chamber_last_bonus` | b_first, b_last | bonus | value of the first-shot (Primed/Charged Chamber) and last-shot (Synth Charge) bonuses, from `04` (10.4) |
| `ramp_eff`, `first_mean`, `snp_mean` | η_rmp, η_1st, η_snp | factor | steady-state means of time-dependent multipliers (10.4) |
| `pel_mean` | η_pel | factor | Kohm family: mean base pellets per shot of a steady magazine divided by P_max (10.4; sustained only) |
| `seq_rate` | – | 1/s | DUPLEX: trigger sequences per second, = FR_trig; each sequence fires two shots (4.2, E-6.12) |

Outputs: the schedule (6.1), the per-hit time-dependent factors of section 7, Φ_eff (8.3), EFR, N_mag, T_cyc, ρ and the
steady means of section 10, kitgun assembled stats (11.1).

---

## 4. Data model: wiki module fields and normalisation

### 4.1 Field map

The data source is `Module:Weapons/data/<slot>` (`DS:wiki` §3). The data build pins one revision per slot (AC-23). The
tables of 4.2 and 4.3 and the data values that sections 4, 5, 7 and 8 quote with a revision were checked against these:

| Slot | Module | Revision | Edited |
|---|---|---|---|
| primary | `Module:Weapons/data/primary` | 2839253 | 2026-12-29 |
| secondary | `Module:Weapons/data/secondary` | 2839254 | 2026-12-29 |
| arch-gun | `Module:Weapons/data/archwing` | 2839256 | 2026-12-29 |
| robotic | `Module:Weapons/data/companion` | 2839257 | 2026-12-29 |
| kitgun structure | `Module:Weapons/data/modular` | 2838304 | 2026-12-26 |
| kitgun parts | `Module:Modular/data` | 2826491 | 2026-12-02 |
| calculation code | `Module:Weapons` | 2827738 | 2026-12-08 |

A newer revision is taken over only together with a new check of the tables of 4.2, 4.3 and 9.1. `D:<weapon>` in these
sections means the record at the pinned revision. An attack inherits every field it does
not define from its weapon: the wiki builds the attack view with `getStruct2(weapon, attack)`, whose `__index` returns
`attack[i] or weapon[i]` (`M:StatObject.lua` L367-371; used by `M:Weapons.lua` L67-74). The engine MUST use the same
rule (attack field first).

| Wiki field (level) | Engine symbol / rule | Section |
|---|---|---|
| `Trigger` (weapon, attack) | normalised trigger class (4.2) | 4.2, 6 |
| `FireRate` (attack) | FR0, a finite number. `math.huge` no longer occurs; the build rejects it | 5.1 |
| `CalcIgnoresFireRate` (weapon; Lanka only) | `fire_no_gap`: the 1/FR term is 0 on the weapon's CHARGE attacks, so a cycle is CT alone. FR0 = 1 stays for everything that needs a number (Internal Bleeding, EC-06-67). Without this key the generic charge rule would give 0.5 instead of 1 shot per second (AC-24) | 5.8, 6.4 |
| `CalcIgnoresReload` (weapon; Epitaph, Epitaph Prime) | no-reload weapon: infinite-ammo state, displayed magazine 1. It replaces the hand list of no-reload weapons | 5.5, 5.6, 6.4 |
| `ChargeTime` (attack) | CT0; absent = 0 (`M:Weapons.lua` default L155) | 5.3 |
| `BurstCount`, `BurstDelay` (attack) | BC (absent = 1, `M:Weapons.lua` L476), BD0 (absent = 0) | 5.4, 6.4 |
| `BurstReloadDelay` (attack, 8 attacks) | reload lead after a magazine burst (UNVERIFIED meaning, OQ-606) | 5.8 |
| `AmmoCost` (attack) | cost0; absent = 1 for firing attacks (`M:Weapons.lua` L498-500 comment); children ignore it; `AmmoCost = 0` is resolved per attack (5.6 table); a hand record wins where the weapon page contradicts it (Enkaus, 5.6) | 5.6 |
| `Magazine`, `Reload` (weapon; `Reload` also attack, 18 attacks) | Mag0, R0 (attack value first) | 5.5, 5.7 |
| `ReloadStyle`, `ReloadDelay`, `ReloadDelayEmpty`, `ReloadRate` (weapon; `ReloadDelay` and `ReloadRate` also on one attack, Tenet Plinx "Alt-Fire") | reload style, δ_rech, ρ_rech; `ReloadDelayEmpty` on five weapons (5.7); non-battery `ReloadDelay = 0` = no reload delay | 5.7, 5.8 |
| `Spool` (weapon) | S_sp | 7.3 |
| `SniperComboMin`, `SniperComboReset` (weapon) | C_min, D_snp | 7.2 |
| `Multishot` (attack; absent = 1) | MS0 (`02`); Kohm-family n_k (7.4) | 7.4, 9.2 |
| `ShotType` (`Hit-Scan`, `Projectile`, `AoE`, `DoT`; `Thrown` on melee) | radial flag, range limit, flight time; an inherited HELD class needs `Hit-Scan` (4.2) | 4.2, 8, 9 |
| `AttackIndex`, `AttackParentIndex` | parent/child links (9.1) | 9 |
| `Falloff = {StartRange, EndRange, Reduction}` | d_s, d_e, r_f; on AoE attacks the radial falloff (`DS:wiki` §3); an absent or zero `Reduction`: 8.1 | 8 |
| `Range` | hitscan or beam limit, AoE radius (`M:Weapons.lua` L360-363: hitscan default 300 m); ignored on `Projectile` attacks (EC-06-82) | 8.4 |
| `ShotSpeed` | projectile speed for flight time (8.5) | 8.5 |
| `ExplosionDelay`, `EffectDuration` | child delay and lingering duration (9.3, 9.4). `EmbedDelay` no longer exists: it was renamed `ExplosionDelay` (Stahlta, Tenet Plinx, Hate) | 9 |
| `IncarnonCharges` (attack) | Mag_inc; one of the form-attack tests of E-6.14 | 6.6 |
| `IncarnonChargeGain` (weapon, 68 weapons) | g_inc: form rounds gained per counting hit; see below | 6.6 |
| – (hand record, 4.3) | `arming_distance` d_arm (8.2); `attack_dmg_factor`, the damage of the attack relative to the module value (6.7); `charge_fixed`, `burst_fixed`; the gauge record; `aim_state` (5.9) | 5 to 8 |
| `Class`, `Slot`, `CompatibilityTags` (`BEAM`, `BATTERY`, `POWER_WEAPON`, `SENTINEL_WEAPON`), `Traits`, `AmmoMax` (∞ on robotic) | class rules (bow, exalted, companion, archgun) | 11 |
| `Zoom` (16 weapons) | zoom levels; the active level is `04`'s selection (§5.12, D-406); its crit and headshot changes are `04`'s, its fire-rate change enters ΣFR (5.1), and it gates zoom-only children (9.1) | 5.1, 9.1 |
| `PunchThrough`, `Accuracy`, `MinSpread`, `MaxSpread`, `IsSilent` | not used (single target; all pellets hit) | 13 |
| `Modular/data` `KitgunPrimary`/`KitgunSecondary` (`Chamber`, `Grip`, `Loader`) | kitgun assembly (11.1); the attack list of a split chamber: see below | 11.1 |

`Modular/data/kitgun` pre-expanded combos MUST NOT be used: they lack fields the parts carry (for example
`Tombfinger-Splat-Tremor` has no `ChargeTime` although the chamber has `ChargeTime[Tremor] = 1.4`; checked on the
cached JSON), and they predate the last parts edit (`DS:wiki` §3).

**Incarnon gauge fill** (AC-162). The normal form fills the gauge; each counting hit adds g_inc form rounds, so a full
gauge takes `ceil(Mag_inc / g_inc)` hits (formula and full-cycle metric BP-27: 6.6). Check against the pages: Vectis
45 / 10 → 5, Onos 350 / 30 → 12, Laetum 216 / 18 → 12, Phenmor 408 / 34 → 12, Felarx 60 / 2 → 30.

- Gorgon, Gorgon Wraith and Prisma Gorgon hold the rounded value 0.66, which would give 31 hits. The pipeline stores
  **2/3**: ceil(20 / (2/3)) = 30, as `W:Gorgon_Incarnon_Genesis` §Overview (rev 2827243) says (R2-IN-11).
- Which hits count: `weak_point` by default. `direct` for Torid, Angstrum and Stug (`W:Torid_Incarnon_Genesis` rev
  2814394, `W:Angstrum_Incarnon_Genesis` rev 2814454, `W:Stug_Incarnon_Genesis` rev 2817682, each §Overview).
- Two weapons need a hand value: Stug has no `IncarnonChargeGain` (4 rounds per charge, one charge per direct hit: 30
  hits for 120 rounds; a blob that explodes on the enemy it sticks to gives one more charge; same page), and Miter has
  a gain of 5 but no `IncarnonCharges` (hand table of 4.3: 20).

**Kitgun chambers with an explosion** (AC-09). The parts data hold one damage map per chamber and grip, but Sporelacer
and Tombfinger deal a direct hit and an explosion. Their assembled record therefore needs a list of attacks instead of
one attack. The structure (names, parent links, shot types, radii, radial falloff) comes from
`Module:Weapons/data/modular`, whose damage values are all 0; the damage comes per grip from the hand record. Fields
of such a chamber record:

| Field | Content |
|---|---|
| `attacks[]` | per attack: `AttackName`, `AttackParentIndex`, `ShotType`, `Range`, `Falloff`, `ForcedProcs`, `Multishot` |
| `damage[attack][grip]` | per-type map of this attack for each grip; the direct hit and the explosion are separate maps |
| `FireRate[grip]` | one fire rate per grip, as in the parts data (Tombfinger secondary 2.17 to 4.5, Sporelacer primary 3 to 5.67); every attack of the chamber takes the value of the chosen grip (FR0 of E-6.30) |
| `variant` | Tombfinger (Primary) only: `quick` or `charged`. Each variant is a firing attack with the same direct hit and its own explosion; `charged` has CT0 = `ChargeTime[grip]`, `quick` has no `ChargeTime` (CT0 = 0 by the rule for absent fields) |

Attack lists: Sporelacer (Primary) "Normal Attack" and "Explosion"; Sporelacer (Secondary) the same plus "Bomblet
Impact" and "Bomblet Explosion"; Tombfinger (Secondary) "Normal Attack" and "Explosion"; Tombfinger (Primary) "Normal
Attack", "Quick Shot Explosion" and "Charged Shot Explosion". The parts data hold one crit chance, crit multiplier and
status chance per chamber and one fire rate per grip (`FireRate[grip]`, `Module:Modular/data` rev 2826491); every
attack of the chamber takes them. The values and the split rule are E-6.30's (11.1).

One parent link is not taken from the module: at rev 2838304 Sporelacer (Secondary) "Bomblet Impact" has the
"Explosion" as its parent. Its CO contribution is relative to the direct hit (57 / 9 = 6.3333, `04` §2.14 row 137), so
the record sets its parent to "Normal Attack" (4.3, AC-23).

**Gilded kitguns only** (AC-198). The kitgun model assumes a gilded weapon. An ungilded kitgun scales base damage mods
and CO from the gilded base value (PB22 Primaries r110, Secondaries r13, readings of February 2022); this case has no
input and is not modelled.

### 4.2 Trigger normalisation

The trigger of an attack is `attack.Trigger` if present, else it is derived from `weapon.Trigger` by the steps below.
The ranged modules hold 32 distinct weapon strings at the pinned revisions (4.1), many of them compound (`"Auto /
Charge"`, `"Semi-Auto / Mag Burst"`). Normalisation:

| Data string | Class | Schedule rule |
|---|---|---|
| `Auto` | AUTO | constant rate (6.4) |
| `Semi-Auto`, `Semi` (now only inside compound weapon strings) | SEMI | constant rate with the semi cap (5.2) |
| `Duplex` | DUPLEX | two shots per trigger sequence (press and release, release gap 0), sequences at FR_trig with the semi cap (E-6.3, E-6.12); overview OQ-012 decision: `W:Fire_Rate` L8 "fire rate increases the cap on how quickly each two-shot sequence can be initiated (while the interval between the shots in a sequence remains completely voluntary)" beats `W:Damage/Calculation` L476 by overview 1.4 rule 3 (D-608); release gap 0 UNVERIFIED |
| `Burst` | BURST | burst (6.4) |
| `Auto-Burst` | BURST | identical to BURST under continuous fire (`W:Trigger_Type` L17) |
| `Mag Burst` | MAG_BURST | BC = shots the magazine can pay (`W:Damage/Calculation` L499; `W:Trigger_Type` L19) |
| `Held` | HELD | beam ticks (6.4, 7.1) |
| `Charge` | CHARGE | charge (6.4) |
| `Auto-Charge`, `Charged Auto` | CHARGE | tap = full charge; CT from data (0 if absent) (`W:Trigger_Type` L55) |
| `Auto-Spool` | SPOOL | spool (7.3) |
| `Active` | SEMI | the projectile is assumed detonated on impact (Decision: no source gives a detonation delay; `W:Trigger_Type` L21) |
| `DoT` | – | lingering child (9.4) |

A compound weapon string has n ≥ 2 components separated by `/` (Kuva Hind and Tiberon Prime `Burst / Semi / Auto` have
three). The class of a firing attack is resolved in this order; the first step that answers wins:

1. hand-authored trigger override (table below), which wins even over the attack's own `Trigger`;
2. the attack's own `Trigger` (table above);
3. the attack has a `ChargeTime` → CHARGE, whatever the weapon string says. This stands before the weapon string on
   purpose: the alternate fire of Larkspur and Larkspur Prime (space and atmosphere) has `ChargeTime` 0.5 under the
   weapon string `Held` and is a charged grenade (`W:Larkspur` §Characteristics, rev 2817548: "Alternate Fire charges
   and releases an energy grenade"), not a beam: 0.667 shots/s, Prime 1.0, and no ramp (AC-71, TV-06-47);
4. a weapon string without `/` applies directly, except that an **inherited** `Held` gives HELD only to an attack with
   `ShotType = Hit-Scan`. Any other attack under it has no class: it needs a hand entry or section 9.5, and the build
   fails without one. At the pinned revisions these are Lizzie's four waves (4.3) and the reload grenades of
   Catabolyst and Coda Catabolyst (9.5). An attack whose **own** `Trigger` is `Held` is HELD whatever its `ShotType`
   (Onos "Incarnon Form Held Damage");
5. the attack has `BurstCount > 1` or `BurstDelay` → BURST, or MAG_BURST if the weapon string contains `Mag Burst` and
   `BurstCount` is absent;
6. name keyword: the attack name contains `Semi` → SEMI; else `Auto` → AUTO; `Burst` → BURST; `Charge` → CHARGE;
   `Held` → HELD; a keyword counts only if its class is one of the weapon string's components;
7. position: the components not yet claimed by another firing attack of the weapon (steps 1 to 6) are
   given in string order to the remaining firing attacks in `AttackIndex` order; a surplus attack takes the last
   component.

At the pinned revisions 32 attacks that had no `Trigger` of their own in 2026-11 (revisions 2824271, 2820918, 2822807
and 2820921) carry one, so steps 5 and 6 decide no attack and step 7 decides two, Stug "Blob Embed" and "Incarnon Form
Blob Embed" (neither has a `ChargeTime`, so the class does not change their timing). The steps stay for new weapons.

An Incarnon form attack (6.6) without its own `Trigger` that inherits `Auto-Spool` is AUTO (Decision: no source gives
a spooling form of these weapons; Soma and Soma Prime "Incarnon Form"; OQ-624). The one form with a changing rate,
Phenmor's, slows down and is AUTO with the falling curve of 7.3. Every compound resolution by steps 5 to 7 MUST be
written to the data-build report (Decision: the wiki has no field linking trigger components to attacks).

Hand-authored trigger overrides (they win over the data, 4.3):

| Weapon, attack | Data (pinned) | Override | Source |
|---|---|---|---|
| Athodai, Athodai Prime "Alt-Fire" | `Burst`, no `BurstCount` (BC = 1) | MAG_BURST with BD0 = 1/FR0 (1/12 s), no `BurstReloadDelay` | "ejects all of the remaining ammunition in the magazine in a single burst" (`W:Athodai` L13, L46); BD0 = 1/FR0 is a Decision (no `BurstDelay` field; UNVERIFIED, OQ-606) |
| Paracyst "Infested Harpoon" | `Burst`, `ChargeTime` 0.25 | CHARGE, CT0 0.25 | "listed as burst fire, despite actually being a charge firing mode" (`W:Paracyst` L49) |
| Vulcax "Impact" | `Charge` (weapon), no `ChargeTime` | CHARGE, CT0 1.0 | `W:Fire_Rate` §Fire Rate and Charge Time, robotic list ("Vulcax (1.00 sec)") |
| Lizzie "Viral Wave", "Magnetic Wave", "Cold Wave", "Corrosive Wave" | `Held` (weapon), `Projectile` | ability-triggered: scheduled like a gauge-gated attack (4.3, 6.7) | "While aiming, casting abilities fires a Viral (1), Magnetic (2), Cold (3), or Corrosive (4) sonic projectile" (`W:Lizzie` §Characteristics, rev 2837409) |

**Now in the data, no override.** The data build checks these values and fails when they change:

| Weapon, attack | Data (pinned) | Page |
|---|---|---|
| Cestra "Normal Attack" | `Auto-Spool` (weapon), `Spool` 6 → SPOOL | `W:Cestra` §Characteristics (rev 2817265); D-609 |
| Coda Bubonico "Auto" | `Auto-Spool`, `Spool` 7 → SPOOL (AC-80) | "Requires a spool-up of 7 shots" (`W:Coda_Bubonico` §Characteristics, rev 2822434) |

Their start value and step are in no module field; they stand in the cadence table of 7.3. The plain Bubonico has no
spool.

### 4.3 Hand-authored tables the data pipeline must supply

Fields the engine needs that no module carries (`DS:wiki` §10, `F:weapon` §4.3, §6, §9.2):

| Table | Content | Source |
|---|---|---|
| spool cadence | `s_sp`, `Δ_sp`, `s_end` per spooling weapon, Phenmor's falling curve included | weapon pages, table in 7.3 |
| Kohm family | `P_max` (12 or 5), cost rule, pellet spool length | `W:Kohm`, `W:Kohmak` (7.4) |
| beam ramp | s_rmp (BP-23), ω and t_rmp per weapon | weapon pages, table in 7.1 |
| Onos beam | 1 → 2.5 over the charge time, replaces the beam ramp | `W:Onos` (E-6.32) |
| per-shell reload | t_se, t_sh for `ByRound` weapons | weapon pages (5.7) |
| reload from empty | Haalvu T_e = 2 s | `W:Haalvu` (5.7) |
| semi-cap overrides | Komorex ≈ 8 | `W:Komorex` (5.2) |
| bow doubling | effect lines whose card says "(x2 for Bows)"; bow list beyond the Class test (Artemis Bow, Artemis Bow Prime) | `Module:Mods/data` descriptions (5.1), 11.3 |
| fixed or missing charge time | `charge_fixed`: Phantasma "Plasma Bomb Impact" (its Prime is not named by the page); Aeolak "Alt-Fire". Missing in the data: Vulcax CT0 1.0 | `W:Fire_Rate`, `W:Aeolak` (5.3), 4.2 |
| fixed burst delay | `burst_fixed`: Burst Laser; Prisma Burst Laser and Burst Laser Prime by analogy (UNVERIFIED) | `W:Burst_Laser` (5.4) |
| ammo cost | Enkaus "Alt-Fire" 15 (data 1); the resolutions of `AmmoCost = 0` | 5.6 |
| exalted ammo mode | infinite, magazine or battery (11.3) | `W:Exalted_Weapon` L8, `W:Razorwing` L38 |
| parent overrides that stay | the cluster contacts of Phantasma, Phantasma Prime, Kuva Bramma, Kulstar, Zarr and Kuva Zarr, Sporelacer (Secondary) "Bomblet Impact" (parent "Normal Attack"), and Stug "Incarnon Form Bounce Explosion": the data now links them to an explosion, but the rules on CO need the nearest non-AoE ancestor (AC-23; register, reconciliation note on AC-23). Komorex, Zymos, Paracyst and the Quanta cubes still have no link. Battacor, Onos and Stug "Blob Explosion" are right in the data now: check only | 9.1 |
| trigger overrides, headshot-only children | 4.2, 9.2 | data-build report |
| `radial_parent_part` and `torso_only` attack flags (Zymos "Headshot Explosion"; Regulators) | `02` §4.10 records, read here by 9.6 and 7.5 | `02` §4.10 |
| `aim_state` (BP-21) | the attacks that exist only aimed or only from the hip | table in 5.9 |
| `arming_distance` | Acceltra, Acceltra Prime 7 m | `W:Acceltra`, `W:Acceltra_Prime` (8.2) |
| reload-triggered attacks | Catabolyst family | 9.5 |
| whole-magazine attacks | Tenet Tetra "Grenade Impact", Tenet Plinx "Alt-Fire" | 6.4 |
| gauge-gated and ability-triggered attacks | records below | 6.7 |
| damage factor per attack | list below | 6.7 |
| returning projectiles | speargun throws (Ferrox, Tenet Ferrox, Javlok, Scourge, Scourge Prime, Afentis, Afentis Prime); Cedo glaive | 6.4 |
| hits missing in the data | the contact hit of the Ferrox and Tenet Ferrox throw, below | 9.2 |
| volley groups | Arbucep and Arbucep (Atmosphere) "1st Attack" ... "6th Attack" | 6.8 |
| Incarnon gauge and form magazine | Miter "Incarnon Form": Mag_inc 20; Stug "Incarnon Form Blob Embed": Mag_inc 120, g_inc 4; the three Gorgons g_inc 2/3; `inc_gauge_hit = direct` for Torid, Angstrum, Stug | `W:Miter_Incarnon_Genesis` L21, `W:Stug_Incarnon_Genesis` L22 (6.6); 4.1 |
| sniper combo exclusions | Arca Scisco, Knell (reset only, no minimum) | 7.2 |

**Gauge records** (AC-73). The rule that reads them is E-6.14a (6.7); the fill is field BP-20. Sizes and rates are in
the units of the page: Noctua and Grimoire count seconds, the others hits, charges or kills. "Per hit" means a hit of
the weapon's primary fire.

Magazine cost of these attacks: **0** for Vondar, the Trumna pair, Sepulcrum, Mausolon and Cortege (their pages say that
the attack uses no ammo), for Morgha and Higasa (data `AmmoCost` 0) and for Battacor (no `AmmoCost` in the data; its page
names only the charges as the cost). Noctua, Grimoire and Glory have no magazine. **Lizzie's waves cost 2 each** (page and
data agree). **Nunchasa's alternate fire costs 1**: that is the data `AmmoCost`, and the page says nothing about ammo.

| Weapon, attack | Size | Per second | Per hit | Per weak-point hit | Per kill | BP-20 | Source |
|---|---|---|---|---|---|---|---|
| Noctua "Active Attack" | 60 | 1 | 1 | 1 | – | `computed` | `W:Noctua_(Weapon)` §Characteristics (rev 2827788); an ammo pickup counts 10, not modelled |
| Grimoire "Active Attack" | 45 | 1 | 1, every multishot projectile | 1 | – | `computed` | `W:Grimoire` §Characteristics (rev 2838947); its explosions and extra hits do not count |
| Nunchasa "Alt-Fire" | 5 | – | 0.5, multishot counts | 1 | – | `computed` | `W:Nunchasa` §Characteristics (rev 2825420); procs of Blast count too |
| Vondar "Alternate Fire" | 18 | – | 1 | 1 | – | `computed`, level `guess` | `W:Vondar` §Characteristics (rev 2838130): "Requires 18 primary fire hits", "Does not use ammo" (the data `AmmoCost` 1 is wrong). Whether each of the 6 projectiles of a shot counts as a hit is UNVERIFIED (IGT-65) |
| Glory "Alternate Fire" | – | – | – | – | – | `single_use`, level `guess` | detonates Judgments, which each shot applies with 10 % chance (`W:Glory` §Characteristics, rev 2783428); no fill model |
| Lizzie "Viral Wave", "Magnetic Wave", "Cold Wave", "Corrosive Wave" | – | – | – | – | – | `single_use` | one wave per ability cast while aiming; "Cost 2 ammo to fire" (`W:Lizzie` §Characteristics, rev 2837409); further casts by T-42 |
| Trumna, Trumna Prime "Grenade Impact"; Sepulcrum "Lock-On Mode"; Mausolon "Charged Shot Laser", Morgha "Charged Shot", Cortege "Grenade Impact" (space and atmosphere) | 5 | – | – | – | 1 | `single_use` | "Requires 5 primary fire kills to charge a gauge" on each weapon page (revs 2832653, 2777545, 2825371, 2817559, 2817557, 2817549) |
| Higasa "Charged Shot" | 10 | – | – | – | 1 | `single_use` | a kill fills 10 % (`W:Higasa` §Characteristics, rev 2831405); blocked attacks fill it too, not modelled |
| Battacor "Secondary Fire" | 3 | – | – | – | 1 | `single_use` | up to 3 charges; fires from 1 charge on, damage × charges (`W:Battacor` §Characteristics, §Notes, rev 2814677; `04` §5.12) |

**Damage factor per attack** (`attack_dmg_factor`, AC-195). These gauge-fed attacks deal five times the damage of the
module. The factor scales the base damage of the attack, contact and explosion alike, so CO ratios do not change; 6.7
applies it.

| Attack | Factor | Evidence |
|---|---|---|
| Trumna "Grenade Impact" | 5 | reading of February 2022: 500 unmodded against 100 in the module (PB22 Primaries r114) |
| Trumna Prime "Grenade Impact" | 5 | verdict (WF r213: "it's 500 contact damage") |
| Trumna, Trumna Prime "Grenade Bounce AoE" | 5, flagged, alternative 1 | WF r213 for the Prime ("5x higher than arsenal says"); that the module holds the arsenal's number is assumed |
| Mausolon "Charged Shot Laser", "Charged Shot Explosion"; Cortege "Grenade Impact", "Radial Attack"; Morgha "Charged Shot", "Charged Shot Explosion"; each also in the (Atmosphere) record | 5, flagged, alternative 1 | verdicts (WF r465, r448, r467); that the module holds the arsenal's number is assumed (SH-T2) |

The factor of the Tenet Plinx alternate fire depends on the magazine and is `04` §3.2's.

**Contact hit of the Ferrox throws** (AC-191). A throw makes two direct hits on the enemy it strikes, and the module
lists only "Spear Throw" (Impact 35, Puncture 5, Slash 10). The contact hit is added by hand as a child of "Spear
Throw":

| Record | Damage | Crit, status | Evidence |
|---|---|---|---|
| Ferrox "Spear Throw Contact" | 150: Impact 105, Puncture 22.5, Slash 22.5 | those of "Spear Throw" (`inferred`, flagged) | readings of April 2023 (PB23 Primaries r53); WF r15 |
| Tenet Ferrox "Spear Throw Contact" | 200: Impact 140, Puncture 30, Slash 30, plus the progenitor bonus | those of "Spear Throw" (`inferred`, flagged) | readings of April 2023 (PB23 Primaries r55); WF r17 |

How the child is produced is 9.2; its CO row is `04` §2.14's.

**Precedence (Decision).** A hand-authored entry overrides every generic data rule of this document: trigger
resolution (4.2), parent links (E-6.23), data values that a weapon page contradicts, the `AmmoCost` default and the
`AmmoCost = 0` rule (5.6), the Class tests for bows (5.1, 5.5, E-6.10, E-6.26) and the whole-magazine and
Incarnon-form tests (6.4, 6.6). Between generic rules, the Incarnon form rules of 6.6 override the bow rules and the
whole-magazine rule.

**Build check.** Every hand entry that replaces a data value records the value it replaces. The data build fails when
the data at the pinned revision differs from that recorded value, or when the data already holds the value of the hand
entry. So a wiki correction shows up as a build error and the tables of this section shrink with it (AC-23).

---

## 5. Modded timing stats

All bonuses are summed over every source of their bucket (mods, arcanes, buffs, rivens, Incarnon perks, custom stat
T-26) as catalogued by `04`. Conditional sources follow T-02, with the timing rule of 5.9.

**Uncatalogued conditional lines.** The importer of this document's buckets (fire rate, charge rate, burst delay,
magazine, ammo efficiency, reload, infinite ammo, ΣPS, ΣRadius, beam length) applies `04` §5.3's data-build rule: a
`Module:Mods/data` or PE `levelStats` line whose wording carries a trigger or condition ("On …", "When …", "While …",
"If …", "after …", "for N s", "Stacks up to", "per <event>", "Reloading …" and the other trigger words listed there)
enters a bucket only through a `04` catalogue entry (§5.2, §5.3, §5.4, §5.12); without one it is excluded from every
bucket, never applied as unconditional, and listed in the data-build report. Unconditional lines enter by `04` §5.1.

### 5.1 Fire rate

```text
E-6.1  Fire-rate bucket
       ΣFR = Σ_sources w_src · b_src
       w_src = 2  if the weapon counts as a bow for fire rate (Slot = "Primary" and Class = "Bow" or "Crossbow",
                  or the hand-authored bow list of 4.3: Artemis Bow, Artemis Bow Prime) and the source line
                  carries "(x2 for Bows)" (fire-rate mod cards, riven "Fire Rate (x2 bows)")
       w_src = 1  otherwise (arcanes, abilities, every other weapon)
       the active zoom level's fire-rate change (Komorex 3.5×: −0.75) is one more source with w = 1
       lock (Cannonade installed): ΣFR := 0 and ΠM_fr := 1 for every attack of the weapon
E-6.2  Modded fire rate
       FR = max(0.05, FR0 · (1 + ΣFR) · ΠM_fr)          (also for Lanka, whose shots do not wait 1/FR: 4.1, 5.8)
       ΠM_fr holds static factors only; the Peacemaker fire-rate ramp is applied once, by E-6.19
```

Sources: linear scaling `W:Fire_Rate` L5-6, `W:Damage/Calculation` §Modded Stats (`F:weapon` §1.1); floor 0.05
`W:Fire_Rate` L334; bow ×2 `W:Speed_Trigger` (Bow column, "660 % for Bows"), `Module:Mods/data` description lines
5968, 10731 and others (`F:weapon` §1.5); Arcane Acceleration "Does not double its bonus for bows"
(`W:Arcane_Acceleration` L39); lock `W:Fire_Rate` L329 ("preventing any changes ... positive or negative"),
`W:Semi-Rifle_Cannonade` §Notes (U36). **Crossbows** (AC-77): the pages of all five primary crossbows say "Counts as a
bow in regards to fire rate mods, doubling the fire rate bonus" (§Characteristics of `W:Attica` rev 2825410,
`W:Nagantaka` rev 2825411, `W:Nagantaka_Prime` rev 2825412, `W:Zhuge` rev 2825408, `W:Zhuge_Prime` rev 2825409). A
statement about the weapon beats the general remark that crossbows "behave more similarly to rifles" (`W:Bow`,
introduction, rev 2838915; overview 1.4 (b)). No page cites a measurement (IGT-70 is a check). Only the doubled bonus
carries over: the magazine and nock rules of bows (5.5, 5.8, 6.4, E-6.26) stay limited to Class `Bow` and the hand
list, because crossbows have real magazines. The Ballistica family is Class `Crossbow` in the secondary slot and keeps
w = 1; pistol mods carry no "(x2 for Bows)". Example: Attica (FR0 3.67) with Speed Trigger fires 8.074 instead of
5.872 shots per second (TV-06-48). Additivity of non-mod sources with mods: UNVERIFIED per source (`F:weapon` §1.1);
Decision: additive, except factors the `04` catalogue marks multiplicative. The Peacemaker ramp is "multiplied against
other modifiers to fire rate" (`W:Peacemaker` L31-32), so it multiplies FR, but it is time-dependent and therefore
applied in E-6.19, not in ΠM_fr (TV-06-14 applies it once). The zoom level is `04`'s selection (§5.12, D-406; default
highest under `all_max`, none under `none`); the Komorex 3.5× fire-rate penalty is "−75 % Fire Rate" in the data
`Zoom` field (`D:Komorex`) and enters ΣFR additively (Decision, UNVERIFIED as with the other zoom bonuses,
`W:Sniper_Rifle` L74-80). The user sets the zoom level with T-38 (overview 6.1, adopted from OQ-619 (d)).

### 5.2 Semi-auto cap

```text
E-6.3  FR_trig = min(FR, FR_cap)   for trigger class SEMI (incl. Active) and DUPLEX (the cap limits the rate of
                                   two-shot sequences)
       FR_trig = FR                for every other class
       FR_cap  = 10 (default), per-weapon override (Komorex 8.0)
```

Source: `W:Fire_Rate` L8 ("Semi-Auto weapons are capped at 10 rounds per second"); `W:Komorex` §Notes (≈ 8.0, measured
at 60 FPS). Value UNVERIFIED (overview OQ-012). Decision: the cap applies only to SEMI-class attacks and to the
sequence rate of DUPLEX attacks (`W:Fire_Rate` L8 treats Duplex sequences "likewise" to semi-auto shots; that the
value 10 also bounds Duplex sequences is UNVERIFIED); BURST (bursts per second) and CHARGE attacks are not capped,
since no source states a cap for them. The accessibility option "Fire
Manual Trigger Weapons Continuously" makes Semi and Burst triggers fire like automatics and "does not apply to Duplex
or Charge trigger types" (`W:Trigger_Type` L26). The cached page does not say whether it changes the achievable rate;
`F:weapon` §1.2 states that it does not, citing a U38.5 fix that is not on the cached page: UNVERIFIED (OQ-012). The
engine models no accessibility option (the cap applies either way).

### 5.3 Charge time

```text
E-6.4  CT = CT0 / max(0.1, 1 + ΣFR)        (ceiling 10 · CT0; lock gives CT = CT0)
       charge_fixed (hand list 4.3: Phantasma, Aeolak "Alt-Fire"): CT = CT0; the 1/FR term of the cycle still
         follows the fire rate
```

Source: `W:Fire_Rate` L21-29 (charge time = base / (1 + bonus); "cannot go above 10 times the base charge time
(achieved by having at least −90 % fire rate bonus)"), Phantasma "(not affected by mods)" `W:Fire_Rate` §Fire Rate and
Charge Time (rev 2839208), Aeolak "Charge time is not affected by fire rate mods" (`W:Aeolak` §Characteristics, rev
2813572; AC-159). These are record data without a control (TV-06-49). Bows use the bow-weighted ΣFR of E-6.1
(`F:weapon` §1.5 worked example: Paris 0.5 s with Speed Trigger → 0.5 / 2.2 = 0.227 s). ΠM_fr does not enter CT
(Decision: no source; the only multiplicative factors catalogued act on automatic weapons).

### 5.4 Burst delay

```text
E-6.5  BD = BD0 / (1 + max(0, ΣFR))      (lock gives BD = BD0)
       burst_fixed (hand list 4.3: Burst Laser, Prisma Burst Laser, Burst Laser Prime): BD = BD0; the gap 1/FR
         between bursts still follows the fire rate
```

Source: `W:Fire_Rate` §Mechanics (fire rate "affects both the speed of the burst as well as the time between bursts")
and §Fire Rate and Burst Weapons L172-187 (L187: "Burst Delay is not affected by net negative Fire Rate bonuses"); the
displayed formula uses the unmodded delay, so the division is UNVERIFIED numerically (overview D-080, OQ-014).

Burst Laser: "Actual fire rate of this weapon is not affected by fire rate mods. Instead, these mods affect delay
between bursts" (`W:Burst_Laser` §Notes, rev 2682842; AC-159). Read as: BD stays 0.4 s and only 1/FR shrinks, 2.466
instead of 3.273 shots/s at +60 % (TV-06-49). That the Prisma and Prime variants behave alike is an analogy
(UNVERIFIED, OQ-632). Record data, no control.

### 5.5 Magazine

```text
E-6.6  Mag = max(1, floor(Mag0 · (1 + ΣMag) + 0.5 + 1e-9) + Mag+)
       Bows (Class Bow or the bow list of 4.3; not crossbows) and weapons with CalcIgnoresReload (Epitaph, Epitaph
       Prime): Mag = 1, magazine bonuses ignored (displayed value; the latter are scheduled without ammo, 6.4)
       Incarnon form attacks (6.6, these rules win over the bow rule): Mag = Mag_inc, bonuses ignored
       Kitguns: Mag0 = chamber.Magazine[loader.Magazine]   (11.1)
```

Sources: rounding "to the nearest whole number" (`W:Magazine_Warp`, `W:Slip_Magazine`, `W:Tainted_Mag`,
`W:Burdened_Magazine`, `W:Wildfire`, `W:Depleted_Reload` notes) against "rounded up" (`W:Ammo_Stock` L45-46); every
example satisfies both, so nearest-half-up is chosen (the majority of the pages) and
marked UNVERIFIED (OQ-601). Minimum 1: `W:Depleted_Reload` L29. Percent first, flat after: `W:Calculating_Bonuses`
L76-77 (Viper × (1 + Slip Magazine) + Stinging Truth). Incarnon "Increase Base Magazine Capacity by +X" perks are
treated as Mag+ (after the percent product) (Decision, UNVERIFIED: the word "Base" suggests before; OQ-602). Bows and
Epitaph: `W:Ammo` L23, `W:Bow` L12 and U38.5 fix. Incarnon form: `W:Lex_Incarnon_Genesis` L21, `W:Braton_Incarnon_Genesis`
L22. The 1e-9 guards f64 products such as 45 × 1.3 = 58.49999… (Decision).

### 5.6 Ammo cost, ammo efficiency, infinite ammo

```text
E-6.7  AE = min(0.75, ΣAE)                    (no lower bound; Incarnon form: AE = 0)
       ΣAE includes AE_cmp of E-6.31 while Primary Compression is active
       c  = cost0 · (1 − AE)                  (per shot; per tick for beams)
       infinite-ammo state active: c = 0. Infinite states: exalted weapons marked infinite in 11.3 (data
         Magazine = 0, after kitgun assembly for kitgun chambers, 11.1); weapons with CalcIgnoresReload (Epitaph,
         Epitaph Prime; 4.1, 6.4); an infinite-ammo buff that
         is on (5.9); data AmmoCost = 0 only as resolved by the table below
       Munitions Grit / Plentiful Mayhem (multishot costs ammo): normal form c unchanged (the extra rounds come from
         the reserve, unlimited here, EC-06-35); Incarnon form c = cost0 · MS / MS0 (expected value; UNVERIFIED)
E-6.8  can_fire(a, c) = (c = 0)  or  (a > 1e-9  and  ceil(a − 1e-9) ≥ c − 1e-9)
       after a shot: a := a − c   (a may become negative: ammo debt)
E-6.31 Primary Compression, ammo efficiency:   AE_cmp = (0.030 + 0.005 · r) · 0.8 · R_read
       r = arcane rank 0 to 5;  R_read = the radius in m that the arcane reads for this firing attack (`04` §3.1: for
         a direct hit the modded radius of its explosion child);  0.8 · R_read = the metres of radius lost
       applies while the arcane is active (aiming, 5.9) to every firing attack that has such a radius, also where
         the damage bonus is 0 ("Bugged", "Doesn't Work", arch-guns)
       AE_cmp = 0  on HELD attacks, on attacks without a radius, and in the Incarnon form (AE = 0 there)
```

Sources: AE formula, debt, HUD ceiling and the "between 0 and 1 rounds up and allows another shot" rule `W:Ammo`
L201-219 (Vectis +25 % worked example, reproduced in TV-06-05); cap 0.75 since Hotfix 44.1.3 (`W:Ammo` L222, `F:mods`
§11 patch table); "Ammo efficiency and infinite ammo buffs do not affect ... transformed Incarnon weapons" (`W:Ammo`
L222); infinite-ammo sources list `W:Ammo` L222-244, Arcane Pistoleer since 44.1.3 (`F:addmul` §5). Beams cost the
data `AmmoCost` per tick: 0.5 on most held attacks, 1 on others (Atomos, Enkaus, Lizzie, Verglas, the alternate fires
of Basmu and Panthera, the Incarnon beams); the old "unless they are Flamethrowers" note (U22.13.3,
`W:Continuous_Weapon` L145) is contradicted by current data (Ignis 0.5) and ignored.

Primary Compression (AC-07, `W:Primary_Compression` §Effect and §Notes, rev 2838583): "Ammo Efficiency per Meter" +3.0
% at rank 0 to +5.5 % at rank 5; "a loss of 6.5 meters of radius gives ... +35.75% Ammo Efficiency with a Rank 5
arcane"; "Ammo Efficiency is always granted based on radius lost, regardless of how the damage bonus functions. This
includes Archguns"; "Does not work on Continuous Weapons or beam attacks with an AoE component". The damage bonus, the
table of attacks and R_read are `04` §3.1's. Example: Acceltra at rank 5 reads 4.0 m, AE_cmp = 0.176, cost 0.824
(TV-06-55).

Munitions Grit: "Multishot consumes ammo directly from Capacity ... Affects both modes. In the case of Incarnon Form,
it pulls directly from its magazine" (`W:Braton_Incarnon_Genesis` L63-72, icon
"MultishotCostsAmmoTakenFromPoolNotClip"); Plentiful Mayhem has the same wording on Torid (`W:Torid_Incarnon_Genesis`
L58-67) and Miter (`W:Miter_Incarnon_Genesis` L55-58). The expected-cost form for the Incarnon form keeps the schedule
free of random draws (overview 4.1); MC uses the same expected-cost schedule, and its drawn pellet count changes only
the damage (Decision, UNVERIFIED, OQ-605).

Mag-1 weapons with `AmmoCost` 1 (every bow, Vectis, Tonkor, Exergis, Knell, Vulcax; Epitaph excepted, 6.4) use E-6.7 and E-6.8
unchanged: ammo efficiency creates ammo debt on them exactly as in the Vectis example of `W:Ammo` L210-215 (TV-06-05).

**Where the weapon page and the module disagree** (AC-160). These are data values, not toggles:

| Attack | Page | Module (pinned) | Value used |
|---|---|---|---|
| Enkaus "Alt-Fire" | "consumes 15 ammo" (`W:Enkaus` §Characteristics, rev 2813154) | 1 | **15**, hand record (4.3); settled |
| Bubonico, Coda Bubonico "Burst" | "Each shot in the burst consumes 3 rounds (9 rounds per burst)" (`W:Bubonico` §Notes, rev 2830444; `W:Coda_Bubonico` §Notes, rev 2822434) | 3 with `BurstCount` 3 | **3 per shot**; settled, page and module agree under the per-shot reading |
| Kuva Nukor "Normal Attack" | "Consumes 0.5 ammo per tick of damage" (`W:Kuva_Nukor` §Characteristics, rev 2785512) | 0.5; until 2026-12-29 it was 1 | **0.5** per tick. The register flagged it because page and module contradicted each other and nothing dated them. Module revision 2839254 (2026-12-29) removed the contradiction, with the edit comment "Tested: Kuva Nukor uses 0.5 ammo per tick, a full magazine lasts about 15 s": a dated test, so no flag (overview 1.4) |

A full Kuva Nukor magazine lasts 15.4 s of fire (7.7 s at cost 1; TV-06-50).

**Data `AmmoCost = 0` on a weapon with a magazine.** The data uses 0 for attacks that do not draw from the magazine.
Each is resolved by the hand table (4.3), not by the infinite-ammo rule:

| Attack | Resolution | Source |
|---|---|---|
| Sepulcrum "Lock-On Mode", Higasa "Charged Shot", Mausolon and Mausolon (Atmosphere) "Charged Shot Laser", Morgha and Morgha (Atmosphere) "Charged Shot", Cortege and Cortege (Atmosphere) "Grenade Impact" | gauge-gated (6.7, records in 4.3): no ammo, one use per full kill gauge | gauge filled by primary-fire kills on every page (`W:Sepulcrum` L17-18, `W:Higasa` L11-14, `W:Mausolon` L17-20, `W:Morgha` L15-17, L30, `W:Cortege` L19-23, L38); "Does not use ammo" / "Consumes no ammo" stated for Sepulcrum (L16), Mausolon (L32) and Cortege (L22); for Higasa and Morgha only the data `AmmoCost = 0` says so |
| Cedo, Cedo Prime "Alt-Fire Glaive" | returning projectile (6.4): no ammo; one glaive in flight; returns after "approximately five seconds or 11 bounces" | `W:Cedo` L48, L67 (value marked "needs testing" on the page: UNVERIFIED) |
| Regulators, Regulators Prime | infinite (exalted, Magazine 0) | 11.3 |

The old U33 patch note "[Sepulcrum alt-fire] uses the entire magazine in one shot" (`W:Synth_Charge` L49-51) is
superseded by the current weapon page (overview 1.4: per-weapon page, more recent); Sepulcrum is therefore not a
whole-magazine attack (D-611).

**Ceiling rule and its source conflict (D-606).** Read literally, `W:Ammo` L208 ("If the amount of ammo remaining in the
magazine is ever between 0 and 1, it will be rounded up to 1 and allow for another shot, even if the current ammo cost
is higher than the true amount of ammo remaining") allows a shot whenever `0 < a < 1`, for any cost: the Kohmak would
fire a 26th shot from 0.667 rounds at cost 1.67. The per-weapon notes say otherwise: "25 shots, with one round left"
(`W:Kohmak` L41) and "If it ... doesn't have enough ammo to fire the next shot, it will attempt to reload even if the
magazine still has ammo in it" (`W:Kohm` L29); `W:Kuva_Hek` L36-40 agrees for cost 4 ("A reload is triggered when
attempting to fire when consumption exceeds current magazine capacity"). By overview 1.4 the per-weapon pages with a
numeric example win over the general prose, so E-6.8 uses the ceiling form: it reproduces L208 for `c ≤ 1` (Vectis) and
the Kohmak note for `c > 1` (TV-06-09). UNVERIFIED (OQ-605).

`AmmoCost` of a BURST attack is per shot (Burston: `AmmoCost = 1`, `Magazine = 45`, 15 bursts per magazine, `F:weapon`
§2). Bubonico "Burst" (`BurstCount = 3`, `AmmoCost = 3`) costs 9 rounds per burst, so a magazine of 27 holds 3 bursts,
as its page says (table above; this closes the Bubonico part of OQ-605). `M:Weapons.lua` `CalcDamage` (L541-591)
treats `ShotsPerMag` as inputs per magazine and multiplies by `BurstCount`, which overcounts Burston by ×3; it is not
used as a reference (`F:weapon` §9.4).

### 5.7 Reload time

```text
E-6.9  magazine style:   T_rel = R0 / (1 + RS)
       by_round style:   T_rel = (t_se + t_sh · n_load) / (1 + RS)
                         n_load = Mag − max(0, floor(a_left + 1e-9))
       regenerate style: T_rel = δ_rech' + n_regen / ρ_rech
                         δ_rech' = max(min(δ0, 0.5), δ0 / (1 + RS))    (Shedu: δ_rech' = δ0)
                         δ0 = ReloadDelayEmpty if from_empty (a_left ≤ 1e-9), else ReloadDelay
                              (fallback: the other one; attack fields before weapon fields, 4.1)
                         from_empty and a hand record T_e (Haalvu, 4.3): T_rel = T_e instead, not scaled by RS
                         n_regen = Mag − a_left   (ammo debt included: the battery regenerates from a_left to a
                              full magazine, and E-6.11 then sets a := Mag)
       style: data ReloadStyle; absent ReloadStyle with the data tag BATTERY and ReloadRate present → regenerate
         (Dex Pixia, 11.3)
       guard: 1 + RS is clamped to ≥ 0.05 (Decision; no source covers RS ≤ −0.95)
```

Sources: `W:Reload` L29-35 (Braton 2.0 / 1.3 = 1.54 s; Tainted Mag 2.0 / 0.7), per shell L45-49 (Strun 0.75 + 0.5 × 6
= 3.75 s; Corinth 1.2 + 0.22 × 5 = 2.3 s, `F:weapon` §9.2), battery `W:Reload` L52-58 (L53 "Reload speed bonuses only
affect the Recharge Delay", L54 "Recharge Delay for battery weapons cannot go below 0.5s") and `W:Battery_Weapon` L1,
L6 ("Reload Speed bonuses only affect the recharge delay"), `ReloadDelayEmpty` fallback `M:Weapons.lua` L378. Battery
debt: no source; regenerating to a full magazine is the physical reading of "replenish over time" (`W:Battery_Weapon`
L1) and keeps every battery magazine identical (TV-06-20); Decision, UNVERIFIED (OQ-608). The floor is read as
"reload-speed bonuses cannot push the delay below 0.5 s; a base below 0.5 s stays" (Decision, UNVERIFIED: the
empty-magazine delays of Imperator Vandal (0.25 s) and Phaedra (0.25 s) would otherwise be raised unmodded; OQ-608).

**Delay from empty** (AC-81). `ReloadDelayEmpty` stands in the data on five weapons: Basmu 2 s (else 0.2), Shedu 1
(0.4), Imperator Vandal 0.25 (0.15), Bubonico and Coda Bubonico 0.1 (1.5). The last two agree with their pages ("If
the magazine is completely emptied, the reload delay is shortened to 0.1 seconds", `W:Bubonico` §Characteristics and
§Notes, rev 2830444; `W:Coda_Bubonico` likewise, rev 2822434); the data build checks them. Under continuous fire every
recharge of the Bubonico's automatic fire starts from empty: T_rel = 0.1 + 27/9 = 3.1 s, not 4.5 s (TV-06-51). Haalvu:
"If ammo is fully depleted, the weapon will enter a reload animation of 2 seconds" (`W:Haalvu` §Characteristics, rev
2829570), against 0.5 + 150/300 = 1.0 s in the data. The 2 s replace the recharge and reload speed does not change
them (Decision, UNVERIFIED: the page does not say whether they include it, OQ-631).

**Tenet Plinx alternate fire** (AC-198): the delay after it is **2 s** (`W:Tenet_Plinx` §Characteristics, rev 2805127:
"Reload delay of 2 seconds after using the alternate fire"; the attack's own `ReloadDelay` 2). Flagged, alternative 3
s: the WFCD list says 3 in a note without a reading (WF r345), which does not beat a page sentence that names the
attack (OQ-635).

**Kitguns:** R0 is the loader's value of a gilded weapon; ungilded kitguns are not modelled (4.1, AC-198).

Shedu: U30.7 "Fixed Reload Speed Mods affecting the Shedu's ammo regeneration delay" (`W:Battery_Weapon` L68),
contradicting the general rule; kept as a per-weapon exception (UNVERIFIED, OQ-608). Per-shell split: only the data
total `Reload` exists; when the split is unknown, t_se = 0 and t_sh = R0 / Mag0 (Decision, UNVERIFIED). The engine
reloads a full magazine every time (reload interruption is out of scope, `W:Reload` L45).

### 5.8 Reload lead (delay between the last shot and the reload)

```text
E-6.10 δ_rel = 0                     no-delay weapons: Mag = 1 (modded), or data ReloadDelay = 0 on a
                                     non-battery weapon (Vectis, Vectis Prime, Exergis), or a bow (4.3 bow test)
       δ_rel = BurstReloadDelay      after a MAG_BURST that emptied the magazine, when the field exists (UNVERIFIED)
       δ_rel = 0                     CHARGE attacks of a weapon with CalcIgnoresFireRate (Lanka): no 1/FR term after
                                     a shot, neither before the next charge nor before the reload (4.1)
       δ_rel = 1 / r                 otherwise: the reload starts when the next cycle would have begun after a
                                     completed shot or burst. r is the rate after the last shot (E-6.11): FR_trig,
                                     the spool rate r_k, the Peacemaker rate, and for BURST and MAG_BURST the
                                     between-burst rate FR, also when the magazine ends inside a burst (partial last
                                     burst: the lead is 1/FR, never BD); DUPLEX: the sequence rate FR_trig, also
                                     after a partial sequence
       T-40 on (timed reload, overview 6.1): the 1/r lead of the row above becomes 0 on a weapon whose reload style
                                     is not regenerate (battery leads cannot be skipped, `W:Reload` L6);
                                     BurstReloadDelay is kept (Decision, UNVERIFIED)
       Incarnon form rules (6.6) win over the bow rule: a form never reloads
```

Sources: "a short Reload Delay equal to the reciprocal of the weapon's Fire Rate ... cannot be avoided on Battery
Weapons" (`W:Reload` L6); "Weapons that have a Magazine Size of 1 will not have Reload Delay" (`W:Reload` L13,
gallery: bows, Exergis, Epitaph, Vectis); Vectis and Vectis Prime "reload instantly after the last shot"
(`W:Fire_Rate` L17; `W:Damage/Calculation` L545 "one (1) should be subtracted from the denominator"); data
`ReloadDelay = 0` on exactly Exergis, Vectis, Vectis Prime among non-battery weapons (checked on the cached data).
`W:Damage/Calculation` applies the "−1" only to Vectis; the decision "no delay for every magazine-1 weapon" is
overview OQ-015's (UNVERIFIED, Tonkor test). Lanka: "does not have a delay between charged shots" (`W:Fire_Rate` §Fire
Rate and Charge Time, rev 2839208); the module now says so with `CalcIgnoresFireRate = true`, and `Module:Weapons`
(rev 2827738, `InterShotTime`) returns 0 for it, for the last shot of a magazine too (magazine time = shots × CT).
`BurstReloadDelay` exists on 8 attacks (Nagantaka 0.2, Cyanex 0.21, Pandero 0.24, Tenet Diplos 0.1, ...) and is unused
by `M:Weapons.lua` (`F:weapon` §2); its reading here is a Decision (OQ-606). The partial-burst rule follows L6's
"reciprocal of the weapon's Fire Rate" (the burst delay is not the fire rate); TV-06-02(b) and E-6.28 use it.

`W:Reload` L6 also says the delay "can be averted by pressing the reload key as soon as the weapon's magazine is about to
run out" (not on batteries). By default (T-40 off) the engine models continuous fire with the trigger held, so the
lead is always paid (Decision); T-40 on models the timed reload press and removes the lead on non-battery weapons
(overview T-40, adopted from OQ-619 (e)).

### 5.9 Timing stats under conditional buffs

Timing stats (FR, FR_trig, CT, BD, T_rel, Mag, c) change the schedule, and overview 4.1 requires a schedule free of
random draws. Rule (Decision):

- `all_max` and `none` (T-02): the buff is on (at max stacks) or off for the whole schedule.
- `simulated`, deterministic own-event triggers of this attack (on reload, on reload from empty, first shot, last
  shot): the buff is switched on by the schedule event and stays on for its catalogued duration. The generator
  re-evaluates the timing stats from the set of active buffs at fixed points:
  - the interval after shot i (1/r and BD) uses the buffs active at its fire time s_i;
  - the charge time of a cycle uses the buffs active at its cycle start τ;
  - T_rel uses the buffs active at reload start, **including** buffs triggered by that reload start (Ready
    Retaliation, "On Reload From Empty: +100% Reload Speed", `W:Lex_Incarnon_Genesis` L78-80, would have no effect
    otherwise);
  - a duration triggered "on reload" starts at reload start (Spring-Loaded Chamber, Pressurized Magazine, Repeater
    Clip: +75 / +90 / +105 % fire rate for 9 s "on reload", `F:mods` §6.2 table);
  - Mag uses the buffs active at reload end (refill) and at t = 0.
  These evaluation points are Decisions (UNVERIFIED; no source states them).
- Aiming is a player state, not an event. The engine reads field **BP-21** (`aim_state`) of the firing attack first,
  and T-38 only where BP-21 follows it (AC-91):

  | BP-21 | Aiming is | Meaning |
  |---|---|---|
  | `aimed` | on, whatever T-38 says | the mode exists only while aiming |
  | `hip` | off, whatever T-38 says | the mode exists only from the hip, or cannot be aimed |
  | `follows_t38` (default) | the value of T-38 (overview 6.1), on by default | every other attack |

  Aiming on: `while_aiming` buffs apply (the same assumption as the sniper combo, 7.2, and as `04`'s default zoom
  level). Aiming off: `while_aiming` buffs are off for the whole schedule, effects that need hip fire are on, no zoom
  level is active (no zoom fire-rate change, 5.1; no zoom-only children, 9.1) and the sniper combo is not built (7.2).
  Children take the state of their firing attack. Attacks whose state is fixed (hand list, record data):

  | Attack | BP-21 | Source |
  |---|---|---|
  | Kuva Quartakk "Burst-Fire While Aiming"; "Full-Auto" | `aimed`; `hip` | `W:Kuva_Quartakk` §Characteristics (rev 2789958) |
  | Quatz "Burst"; "Auto" | `aimed`; `hip` | `W:Quatz` §Characteristics (rev 2795343) |
  | Tenet Diplos "Lock-on Mode"; "Normal Attack" | `aimed`; `hip` | `W:Tenet_Diplos` §Characteristics (rev 2816325) |
  | Lizzie "Viral Wave", "Magnetic Wave", "Cold Wave", "Corrosive Wave" | `aimed` | `W:Lizzie` §Characteristics (rev 2837409) |
  | Pandero, Pandero Prime "Alt-Fire" | `hip` | "Aiming will be disabled for the duration of the burst" (`W:Pandero` §Notes, rev 2796638; `W:Pandero_Prime` §Notes, rev 2784085) |
  | Tenet Detron "Burst Shot" | `hip` | the same sentence (`W:Tenet_Detron` §Notes, rev 2796822) |
  | Athodai, Athodai Prime "Alt-Fire" | `hip` | "Prevents zoom" (`W:Athodai` §Characteristics, rev 2822615; `W:Athodai_Prime` §Characteristics, rev 2822616) |
  | Vasto, Vasto Prime "Incarnon Form" | `hip` | "cannot Zoom" (`W:Vasto_Incarnon_Genesis` §Evolutions, rev 2822051) |

  A player who starts the automatic fire of Kuva Quartakk, Quatz or Tenet Diplos from the hip and then aims keeps the
  automatic mode (their §Notes), and for the Diplos the page says that this grants "the bonuses of aiming" (§Tips). A
  user models this trick by setting BP-21 of that attack to `aimed`. The effects themselves, for example the hip-fire
  ammo efficiency of the AX-52, are `04`'s (§5.12).
- `simulated`, random triggers (on crit, on proc, on headshot, on headshot kill: Arcane Acceleration, Arcane Velocity,
  Arcane Tempo, Arcane Momentum, Shotgun Vendetta; infinite ammo from Athodai and Akmagnus/Magnus Prime passives,
  Brain Storm, Skull Shots, `W:Ammo` L226-243) and external triggers: a constant uptime u from the class-(c) user
  input of overview 6.2 (default max, u = 1), applied by effect kind:
  - a numeric bonus (fire rate, reload speed, magazine, ammo efficiency, charge rate) enters its bucket as u × its max
    value;
  - an infinite-ammo state enters as the expected cost c × (1 − u) per shot (and the first/last flags follow the HUD
    counter of that expected cost, E-6.13);
  - any other effect (for example "disables the alternate fire") is on when u = 1 and off otherwise.

  This keeps the schedule identical in both evaluators. Overview 6.2 adopted this rule for timing-stat effects
  (OQ-621 closed): its class (b) row sends random triggers of timing stats to the class (c) uptime input u_e.

TV-06-34 shows Spring-Loaded Chamber in the three T-02 modes.

---

## 6. The schedule generator

### 6.1 Output

For one **firing attack** (an attack that is not a child, 9.1) and a horizon `H = max(t_win, t_ttk_max)` (overview
4.1, 4.2), the generator emits, in time order:

| Record | Fields |
|---|---|
| shot | index i; cycle start τ_i (charge start or fire time); fire time s_i; hit time h_i (8.5); magazine number and index in magazine; ammo before and after; cost c_i; flags `first`, `last` (6.5), `after_reload`; burst number and position (DUPLEX: sequence number, press or release); spool index k and rate r_k; Kohm base pellets n_k; Peacemaker burst b_pm; ramp level L_i (7.1) |
| reload | start, end, `from_empty` (a_left ≤ 1e-9, i.e. HUD counter 0; a reload forced by `can_fire` = false with ammo left, as on the Kohm, is not from empty), ammo before |
| sniper decay | time of each −1 decay (7.2), computed from hit times |
| child hits | per shot and child attack: count n_child (E-6.24), headshot gate, hit times (9) |

The schedule is deterministic (no random draw is used) and identical for EV and MC (overview 4.1). Quantities that
depend on random pellet counts (sniper combo count, Munitions Grit) are handled in 7.2 and 5.6.

### 6.2 Algorithm

```text
E-6.11 Schedule generator (times in s, accumulated in f64 as written; every time test on the grid of overview CD-14)
  state: τ = 0 (next cycle start), a = Mag (Mag_inc for an Incarnon form, ∞ in an infinite-ammo state),
         k = 0 (spool/Kohm index), j = 0 (position inside the current burst or Duplex sequence), mag_no = 1
  timing stats (FR_trig, CT, BD, T_rel, Mag, c) are re-evaluated from the active buffs at the points of 5.9
  loop:
    c   = cost of the next shot (E-6.7; Kohm: E-6.18; whole-magazine attack: c = a, 6.4; with a refund or
          instant-reload perk: the net cost c_net of E-6.37)
    if class MAG_BURST and j = 0: BC_cur = number of shots the magazine can pay now (E-6.8 applied repeatedly)
    s   = τ + CT                      if class CHARGE (CT = 0 when absent)
        = τ                           otherwise
    if ŝ > Ĥ: stop
    emit shot(s);  a := a − c
    r   = rate after this shot: FR_trig (constant classes, the between-burst rate of BURST/MAG_BURST and the
          sequence rate of DUPLEX), spool rate r_k (E-6.17), Peacemaker rate (E-6.19)
    k := k + 1
    next cycle start τ' =
        s + BD                        if class BURST/MAG_BURST and j + 1 < BC_cur   (j := j + 1)
        s                             if class DUPLEX and j = 0 (release shot, gap 0)  (j := 1)
        s + 1/r                       otherwise (j := 0); 1/r = 0 on CHARGE attacks of a weapon with
                                      CalcIgnoresFireRate (Lanka)
    if can_fire(a, cost of the next shot) (E-6.8) and the attack is not whole-magazine:  τ := τ'; continue
    -- magazine end (τ' is discarded: the lead never uses BD, E-6.10)
    mark the shot `last`; j := 0
    if the attack is an Incarnon form (6.6): stop
    reload_start = s + δ_rel          (E-6.10)
    if grid(reload_start) > Ĥ: stop
    a_left := a
    reload_end = reload_start + T_rel (E-6.9 with a_left; from_empty = a_left ≤ 1e-9)
    emit reload(reload_start, reload_end, from_empty)
    a := Mag + min(0, a_left)         magazine and by_round styles (debt carried; leftovers refilled to Mag)
    a := Mag                          regenerate style (the debt was paid by n_regen, E-6.9)
    k := 0; mag_no += 1                       (spool and Kohm pellets reset: 7.3, 7.4)
    τ := max(reload_end, s + 1/r)             bows: τ := reload_end; 1/r and s of the magazine's last shot
  BC_cur = BC for BURST
  grid: x̂ = grid(x) = round_half_even(x·10^6) (integer µs, `08` E-8.0a) for every schedule time x and every
        duration of this document (D_snp, buff durations of 5.9, H, t_win); each test "x ≤ y", "x > y",
        "x = y" on times reads x̂ ≤ ŷ, x̂ > ŷ, x̂ = ŷ; the emitted records carry the f64 times, which `08` converts
        the same way
  1e-9 elsewhere in this document is not a time tolerance: it guards ammo and magazine arithmetic (E-6.6, E-6.8,
        from_empty, the HUD counter of E-6.13, the repetition test of E-6.28)
```

**Time model (overview CD-14, `08` E-8.0a).** The generator accumulates times in f64 exactly as written (`τ' = s +
1/r`), so its outputs are unchanged, but every time test it or the rest of this document makes compares grid values:
the horizon tests above, the window test of 6.3, the sniper-combo decay test of E-6.16, the duration windows of the
5.9 buffs, the hit-time and child-time window tests of 8.5, 9.3 and 9.4, and the gauge-use spacing of E-6.14a. Times
that are equal in exact arithmetic therefore compare equal in the generator and in both evaluators, which read the same
grid values (at 10 shots/s the 61st fire time is 5.999999999999995 in f64 and 6,000,000 µs on the grid; TV-06-44).
Arithmetic on times (intervals, the beam ramp E-6.15, the Peacemaker ramp E-6.19) stays in f64.

The shot that ends a magazine is the shot after which `can_fire` is false. The reload of a magazine that is not empty
(Kohm with too little ammo) uses the non-empty variants of E-6.9. Shots fired after the horizon are not generated; a
reload whose start is past the horizon is not emitted (Decision). Gauge-gated attacks (6.7), returning projectiles
(6.4), reload-triggered attacks (9.5), volley groups (6.8), the Onos form and the Stug (6.6) use the variants stated in
their sections.

**Whole shots** (AC-171). A shot is fired whole or not at all. Rounds that do not pay for another shot never become one: the
reload only tops the magazine up to Mag. "The number of shots in the magazine will be equal to either the Floor or the
Ceiling of this value" (`W:Ammo` §Ammo Efficiency, rev 2839222); "Attempting to Alternate Fire with 49 ammo or less will
cause the weapon to pause briefly, then reload" at a cost of 50 (`W:Quellor` §Notes, rev 2791906). Every count of shots
per magazine is therefore read from this walk (E-6.27), not from Mag / c.

**Fire-rate cap across the reload** (Decision, UNVERIFIED, OQ-638). A weapon without a reload lead (E-6.10) whose reload
is shorter than 1/FR would otherwise shoot faster than its fire rate, and `dps_sustained` would exceed `dps_burst`:
Vectis with more than +50 % reload speed, reload below 0.667 s. So the next shot waits for whichever ends later. On every
weapon with a lead of 1/r the rule changes nothing. Bows are exempt because their cycle is the nock (E-6.26), and the
Lanka has 1/r = 0. No source treats a reload this short:

- For the cap: the game describes fire rate as the "Maximum number of projectiles that can be launched per second"
  (`W:Fire_Rate`, in-game description, rev 2839208). By analogy only: "Fixed weapons with 1 bullet in their magazine (such
  as Vectis) bypassing the Fire Rate limit if equipped with a max rank Arcane Pistoleer" (Hotfix 30.9, `W:Vectis`, patch
  history, rev 2827263). That fix concerns shots that cost no ammo (the arcane then gave up to +102 % ammo efficiency,
  `W:Arcane_Pistoleer`, patch history, rev 2837766), so no reload lies between them; it does not mention short reloads.
- Against it: the printed formulas have no cap. `W:Fire_Rate` §Sustained Fire Rate, Magazine Size / ((Magazine Size −
  1)/Fire Rate + Reload Time), gives 1/Reload Time for a magazine of 1, and `W:Damage/Calculation` (rev 2839192) gives
  the Vectis the same (10.3). Both are general formulas without a test of this case.

### 6.3 Window boundary

A shot belongs to the window when its fire time satisfies `ŝ_i ≤ t̂_win` on the grid of E-6.11 (closed interval,
overview 4.1 "landed in [0, t_win]"; this is `08` E-8.0a's reading of "τ ≤ t_win + ε"). Damage counts toward
`dps_window` when its hit time (8.5, 9.3) satisfies `ĥ ≤ t̂_win`. The first shot of a non-charge attack is at t = 0; of
a charge attack at t = CT (fresh state, overview 4.1).

### 6.4 Rules per trigger class

```text
E-6.12 per-class timing (cycle start τ, fire time s)
  AUTO, SEMI (incl. Active), HELD:
       s_i = τ_i ;  τ_{i+1} = s_i + 1/FR_trig
  DUPLEX (Tigris, Sancti Tigris, Tigris Prime, Zylok, Zylok Prime; `W:Trigger_Type` L20):
       sequence m at τ_m: press shot and release shot both at s = τ_m (release gap 0, UNVERIFIED);
       τ_{m+1} = τ_m + 1/FR_trig ;  EFR = 2·FR_trig
       a magazine that ends after the press shot (odd number of affordable shots) ends with that shot; its reload lead
       is 1/FR_trig (E-6.10)
  BURST, MAG_BURST (incl. Auto-Burst, instant bursts BD = 0):
       inside a burst  s_{m+1} = s_m + BD ;  after the burst's last shot  τ = s + 1/FR
       EFR_burst = BC / (1/FR + (BC − 1)·BD)
       a magazine that is not a multiple of BC ends with a partial burst of the remaining shots; its reload lead is
       1/FR (E-6.10)
       MAG_BURST: one burst per magazine (BC_cur = the shots the magazine can pay), then the lead BurstReloadDelay
       if the attack has it, else 1/FR
  CHARGE (incl. Auto-Charge, Charged Auto, bows, Lanka):
       s_i = τ_i + CT ;  τ_{i+1} = s_i + 1/FR      (Lanka: CalcIgnoresFireRate, so τ_{i+1} = s_i)
       every shot pays its charge, including the first shot after a reload
  SPOOL: as AUTO with the rate r_k of E-6.17 (7.3)
  Weapons with CalcIgnoresReload (Epitaph, Epitaph Prime): scheduled as an infinite-ammo state (c = 0, no reload);
       Mag = 1 is only the displayed value (E-6.6); shots as SEMI (uncharged) or CHARGE (charged); every shot carries
       `first` (HUD counter 0 = Mag − 1 after each shot, as on the other Mag-1 weapons) and none carries `last`
       (UNVERIFIED, OQ-614)
  Whole-magazine attacks (hand list only, 4.3: Tenet Tetra "Grenade Impact", Tenet Plinx "Alt-Fire"):
       c = a (the shot spends the whole current magazine), one shot per magazine, then reload with lead 1/FR
       (E-6.10) and the attack's own T_rel (attack-level Reload or battery fields first, 4.1)
       Tenet Plinx: fires only from a full magazine (a = Mag), so every shot waits for the complete recharge;
         damage factor Mag, the modded magazine, on impact and explosion (`04` §3.2)
  Returning projectiles (hand list, 4.3: speargun throws, Cedo glaive):
       one projectile in flight; s_{i+1} = s_i + T_ret, with no 1/FR lead and no charge
       speargun throws: T_ret = R0 / (1 + RS) with R0 = the weapon's Reload, not the attack's; every throw is followed
         by a reload to a full magazine, so N_mag = 1 and a = Mag at every throw
         cost: Javlok the whole magazine (damage factor 1 + 0.20·Mag on "Spear Throw Explosion", `04` §3.2);
         Ferrox, Scourge, Scourge Prime, Afentis, Afentis Prime 1 round; Tenet Ferrox 0
         ammo efficiency changes neither cost nor damage
       Cedo glaive: no cost; T_ret = 5 s, not scaled by RS
       a field that the projectile leaves behind (Ferrox "Attraction Field") is a lingering child (9.4), not a HELD
         attack: no beam ramp, no beam merge; it runs on its own clock and does not delay the next throw
  Reload-triggered attacks: see 9.5; gauge-gated attacks: 6.7; volley groups: 6.8
```

Sources: burst formula and "no delay after last shot in burst" `W:Fire_Rate` L172-200 (L183 "There will not be a Burst
Delay at the end of burst"), `M:Weapons.lua` L215-218, `W:Damage/Calculation` L494-499; instant bursts are separate
shots (`W:Trigger_Type` list; `F:status` edge 9 "boost later shots of an Instant Burst", CD-04); partial last burst
`W:Burston_Prime` notes via `F:weapon` §2; Duplex `W:Trigger_Type` L20 ("shoots one round when pressing the fire button,
and shoots another round when releasing the fire button"), `W:Fire_Rate` L8 (fire rate caps "how quickly each two-shot
sequence can be initiated"), overview OQ-012 (D-608; the two shots of a sequence are separate shots at the same time,
ordered by index, CD-04; TV-06-31); charge EFR `W:Damage/Calculation` L483-488 and `W:Fire_Rate` L31-52 (three cases:
charge weapons, bows, Lanka); Lanka `CalcIgnoresFireRate = true` with `FireRate` 1 (`D:Lanka`, 4.1; AC-24); Epitaph
`CalcIgnoresReload = true` (4.1) and `W:Damage/Calculation` L546 (EFR UNVERIFIED, `F:weapon` §5.3, OQ-614); Tenet Tetra
"Total damage is now based on ammo in mag on fire" (U32, `F:weapon` §8.2); Tenet Plinx alt-fire "the entire magazine
being dispelled in one shot" (`W:Synth_Charge` L58-60), "Alt-fire will only fire if the magazine is full" and "must
fully recharge for every shot" (`W:Tenet_Plinx` §Notes, §Characteristics, rev 2805127; AC-75). Its recharge delay of 2 s
is flagged (5.7, OQ-635). Bows need no special timing rule: with Mag = 1 and δ_rel = 0, E-6.11 gives the cycle `CT +
T_rel` of `W:Fire_Rate` L39-45 (TV-06-04).

Whole-magazine detection is by hand list only (Decision). A test `cost0 ≥ Mag0` would catch every Mag-1 attack with
cost 1 (bows, Vectis, Tonkor, Exergis, Knell, Epitaph, Vulcax) and remove their ammo debt under ammo efficiency, which
contradicts `W:Ammo` L210-215; even `cost0 ≥ Mag0 > 1` catches Kuva Hek "Alt-Fire" (cost 4, Mag 4), which is an ordinary
cost-4 shot: "Alt fire cannot be used if there are less than 4 rounds", two alt-fires per magazine with doubled
magazine (`W:Kuva_Hek` L10, L36-46, TV-06-42). The data build MUST report every attack with `cost0 ≥ Mag0 > 1` that is
not in the list (current data: Kuva Hek "Alt-Fire": ordinary; Onos "Incarnon Form Charge Attack": form attack, 6.6;
Azima "Turret Expiry" (`AmmoCost` 75 = Mag): not scheduled, flagged unsupported because the deployed turret's own fire
is not in the data (Decision)).

Returning projectiles: "Spearguns have a unique Alternate Fire where the weapon is thrown like a spear. Reload keybind
will retrieve the weapon back into your hand" (`W:Speargun` L11, U32 notes L30-32). What a throw costs stands on the
weapon pages (AC-83): Javlok "consumes the entire magazine, then reloads the weapon", and the explosion counts the
rounds "remaining in the magazine when thrown" (`W:Javlok` §Characteristics, §Notes, rev 2823944); "consumes 1 ammo,
then reloads the weapon" (§Characteristics of `W:Ferrox` rev 2813180, `W:Scourge` rev 2839326, `W:Scourge_Prime` rev
2838866, `W:Afentis` rev 2837262, `W:Afentis_Prime` rev 2837263); Tenet Ferrox "consumes no ammo. Afterwards, a reload
cycle must complete before it can fire or be thrown again" (`W:Tenet_Ferrox` §Characteristics, rev 2825576). The
`W:Scourge` page contradicts itself: its §Notes say "Throwing the weapon does not cost ammo". The value 1 follows the
register; the cycle does not depend on it, because every throw ends in a full reload. "Alt-fire is not affected by Ammo
Efficiency" is stated for the Javlok; on the others the cost never limits the cycle.

*Cycle of a throw.* The data give throws their own `Reload` (Javlok, Scourge, Scourge Prime 0.6; Ferrox, Tenet Ferrox
2.0), but "the separate reload time for the alt-fire does nothing" (`W:Javlok` §Trivia, rev 2823944; `W:Scourge` §Trivia,
rev 2839326). So T_ret is the weapon's reload: Javlok 1.9 s, Ferrox, Tenet Ferrox, Afentis and Afentis Prime 1.8 s,
Scourge 2.5 s, Scourge Prime 2.2 s. Medium confidence for the Javlok, low for the others; the Scourge Prime, the Ferrox
pair and the Afentis pair follow by analogy. That reload speed scales the time, that nothing is lost between throw and
reload, and the Cedo glaive's 5 s return ("Only one glaive ... can be active at a time, and takes approximately five
seconds or 11 bounces to return", `W:Cedo` L67) are Decisions, UNVERIFIED (OQ-626).

The Tenet Plinx page is only weak support: its alternate fire "is the only weapon to currently have a unique reload time
on its alternative fire mode. Spearguns previously listed separate reload times for their throwing attacks"
(`W:Tenet_Plinx` §Trivia, rev 2805127). Read literally, this also denies the own `Reload` of Tenet Tetra "Grenade
Impact" (1.8, weapon 2.2), Nagantaka and Nagantaka Prime "Burst Shot" (2.0, weapon 2.3), Kuva Kraken "Alt-Fire" (2.0,
weapon 1.5) and Zenith "Semi-Auto Mode" (1.4, weapon 1.6). The engine keeps these data values (4.1, TV-06-21). For the
Tetra its page agrees: the grenade "reloads slightly faster than the automatic fire" (`W:Tenet_Tetra`, introduction, rev
2789961). For the Zenith the 1.4 s may only be the animation that deploying the disc triggers, "slightly shorter than
the normal one" (`W:Zenith` §Notes, rev 2821893). All but the Tetra's are UNVERIFIED (OQ-626).

*Fields.* "Only one spear can be deployed at a time. Throwing the spear again will remove existing spears" (`W:Ferrox`
§Characteristics): how many fields can be active, and their exceptions, is 9.4's rule (AC-82). Multishot does not affect
the throw (`02`, `W:Multishot` §Spearguns); it does affect the number of Cedo glaives (`W:Cedo` L49), which `02` handles
as pellets of the shot.

Partial charges: the data models quick shots as separate attacks with their own `ChargeTime` and damage (Lanka
"Partially Charged Shot" CT 0.33, Opticor "Quick Shot", Paris "Uncharged Shot") (`F:weapon` §3.3). The engine evaluates
each as its own attack; it does not interpolate damage between charge levels (Decision, UNVERIFIED whether damage is
continuous; `F:weapon` open question 12, here OQ-607). The release threshold of partial-quickshot weapons (Lanka
33 %, Opticor 40 %) is then irrelevant because the data attack already fixes CT. Bow charge scaling is a damage factor
in `G_F` (overview 3.1a); its value is in the data attack damage (charged vs uncharged), so the factor is 1 for every
data attack (Decision).

### 6.5 First-shot and last-shot flags

```text
E-6.13 first(i) = (HUD counter after shot i) = Mag − 1,   HUD counter = max(0, ceil(a_after − 1e-9))
       last(i)  = shot i ends its magazine (E-6.11)
       the HUD rule holds in every state: an infinite-ammo state (c = 0) freezes the counter, so a state that is on
       from the fresh state (counter Mag) never sets `first`, and a state that begins with the counter at Mag − 1
       sets `first` on every shot while it lasts (`W:Primed_Chamber` L41); Epitaph is the exception: `first` on every
       shot (6.4)
       never set: Incarnon form attacks, robotic (companion) weapons and the Vulklok for Primed/Charged Chamber,
       Vadarya Prime lightning strikes for Primed Chamber; `last` never set on HELD attacks, on whole-magazine
       attacks, on speargun throws and gauge-gated attacks (Decision), on Epitaph, in infinite-ammo states (no
       magazine end)
       reload-triggered attacks (9.5) carry `last` = true (Synth Charge applies to the Catabolyst reload grenade)
```

Sources: Primed Chamber "as long as the magazine counter is at Max Magazine − 1 after a shot is fired" (Vulkar with
Energized Munitions: shots 4-7) and "doesn't apply if the mag remains completely full after the shot" (`W:Primed_Chamber`
L39-41; L41 "Wait to trigger any 100% ammo efficiency effects until a single shot has been consumed from the magazine,
since the buff doesn't apply if the mag remains completely full after the shot"); Charged Chamber same, not on sentinel
weapons (`W:Charged_Chamber`, `W:Sentinel`); Primed Chamber "Does not work on the Vulklok" and "on lightning strikes of
the Vadarya Prime" (`W:Primed_Chamber` L55-56, listed as bugs, modelled as current behaviour); Synth Charge final shot,
no effect on continuous weapons except the Catabolyst reload grenade, none on Incarnon forms, none on whole-magazine
alt-fires (`W:Synth_Charge` L29-60); Vectis Incarnon fix "benefitting from Primed Chamber on every shot"
(`W:Primed_Chamber` L67-68, U43.5; also `W:Incarnon` L527): Decision no first-shot flag in any Incarnon form
(UNVERIFIED, OQ-612). Values of the bonuses and their bucket are `04`'s; overview 6.2 makes first/last flags follow the
schedule in every T-02 mode. Synth Charge carry-over passives (Dual Toxocyst Frenzy and Akmagnus Prime Chamber Cascade
"buffing all subsequent 'free' shots", Fusilai alt-fire with the last three knives, Cantare reload recall,
`W:Synth_Charge` L32-38) need weapon-passive state that the schedule does not track: not modelled; the `last` flag is
set only on the shot that ends the magazine (Decision, EC-06-77).

### 6.6 Incarnon form

```text
E-6.14 Incarnon form attack: a firing attack (not a child, 9.1) that has data IncarnonCharges > 0, or whose
       name starts with "Incarnon Form", or that the hand table lists
       Mag_inc = its own IncarnonCharges; else the IncarnonCharges of a sibling form attack of the same weapon
         (Onos "Incarnon Form Charge Attack": 350 from "Incarnon Form Held Damage"); else the hand table (Miter: 20;
         Stug: 120)
       form attacks of one weapon share that one form magazine; each is still evaluated on its own (CD-12) from a
         full form magazine, except on the Onos, whose two attacks run in one cycle (E-6.34)
       Mag = Mag_inc (no magazine bonus, no AE, no infinite ammo), c = cost0 (data AmmoCost, default 1;
         Munitions Grit / Plentiful Mayhem: E-6.7)
       precedence: these rules override the bow rules (Mag = 1, δ_rel = 0, EFR = 1/(CT + T_rel)) and the
         whole-magazine rule; inherited weapon fields (4.1): SniperComboMin yes (7.2), Spool and an Auto-Spool
         trigger no (4.2)
       rate: constant, with one exception: Phenmor's form slows down while the trigger is held (falling curve of
         E-6.17, spool state by BP-22; 7.3)
       bow forms (Paris, Mk1-Paris, Paris Prime, Dread "Incarnon Form Charged Shot"): CHARGE with
         s_i = τ_i + CT, τ_{i+1} = s_i + 1/FR (form data FireRate); no nock time (UNVERIFIED, OQ-624)
       window start: in form with a full form magazine, at t = 0 (switch animation not counted, T-39 off)
       when can_fire is false: the form ends; no reload; the attack's schedule ends. dps_window still divides by
         t_win, so the rest of the window counts as zero damage (Decision); the outputs also report the form
         duration and the damage per form magazine
       T_form = fire time of the form's last shot + 1/r (from the start of the form)
       T_sw = T_rel of the weapon's normal form (E-6.9)
       field BP-27 (`incarnon_use`): `form_only` (default) = everything above; `full_cycle` = E-6.35
       T-39 on (overview 6.1, adopted from OQ-619 (a); it acts on `form_only` alone): the form's schedule starts at
         τ = T_sw (the switch into the form), and the reported form duration adds T_sw for the switch out; the
         form's own shots are otherwise unchanged. dps_sustained: one activation lasts T_form plus the two
         switches, so ρ = T_form / (T_form + 2·T_sw) instead of 1 (E-6.29; Decision, UNVERIFIED); dps_burst is
         unchanged
```

Sources: `W:Braton_Incarnon_Genesis` L18-23 and `W:Lex_Incarnon_Genesis` L18-22 ("Mode switching ... has an animation
equal to the weapon's reload speed", "uses a separate magazine", "not affected by mods", "not affected by Ammo
Efficiency", "Once all ammunition is expended, the Lex reverts to its normal form"); `W:Damage/Calculation` L522-527
("use Max Incarnon Charge. Ammo Cost is 1 per shot"); `W:Ammo` L222; `W:Incarnon` L184 (gauge refilled by weak-point
hits, manual exit wastes charges, exiting refills the normal magazine). How the gauge fills: E-6.35. Form detection: the
data marks most forms with `IncarnonCharges`, but Miter "Incarnon Form", Stug "Incarnon Form Blob Embed" and Onos
"Incarnon Form Charge Attack" lack it (`D:Miter`, `D:Stug`, `D:Onos`; checked over all cached weapons); without the name
test, Onos would use the weapon magazine 20 against a cost of 50 and Miter and Stug the weapon magazine, ammo efficiency
and reloads. Miter form magazine "each charge producing 5 rounds to a maximum of 20" (`W:Miter_Incarnon_Genesis` L21);
Stug "a maximum of 120" (`W:Stug_Incarnon_Genesis` L22); Onos form "a unique 'magazine' ... to a maximum of 350"
(`W:Onos` L15, L41). The in-form bow cadence has no source: the hidden bow fire rate of the form data (Paris 1.0, Dread
1.5) is used as for other charge weapons rather than the nock time `CT + T_rel`, because a form never reloads (Decision,
UNVERIFIED, OQ-624; TV-06-36). Fresh state "full magazine (or Incarnon charge magazine)" is overview 4.1. Discrepancy
D-601.

**Onos: beam and charged shot in one cycle** (AC-79). The held beam is the charging phase of the charged shot, and both
draw on the 350 rounds of the form:

```text
E-6.34 Onos form, trigger held from t = 0:
       T_chg = 1/FR of "Incarnon Form Charge Attack" (4 s unmodded);  K = FR_beam · T_chg = 2 · 4 = 8 at any fire rate
         (fire rate shortens tick interval and charge alike, E-6.32, OQ-616)
       charged shot m = 1, 2, ... at t_m = m · T_chg;  t_0 = 0
       beam ticks at t_m + k/FR_beam with the ramp M_ons(k/FR_beam) of E-6.32:
         k = 0 .. K − 1 after the trigger press (m = 0);  k = 1 .. K − 1 after each charged shot, which takes the
         place of the tick at t_m
       cost: 1 round per tick; min(50, a) for the charged shot, which has full damage for every a > 0
       the form ends when a = 0
       one form, unmodded: 50 ticks and 6 charged shots in T_form = 28 s;  mean of M_ons over the ticks 1.735
```

Sources: "Once fully charged, the Arm Cannon releases a powerful Heat shot"; "Onos consumes 1 round per tick of damage,
then 50 rounds upon releasing the Heat beam. The charged beam will deal full damage even if there is less than 50 charges
remaining"; "Resets after releasing the trigger or firing a charged shot" (`W:Onos` §Evolutions, rev 2816914). The charge
time of 4 s is UNVERIFIED (E-6.32, OQ-616), and so is that the next charge begins with the shot itself (Decision: it
follows from "resets after ... firing a charged shot" and gives the data rate of 0.25 charged shots per second). Each
attack is reported on its own from this schedule (CD-12) and the group summed (overview 4.5); neither can be fired
without the other (TV-06-35).

**Gauge fill and full cycle** (AC-162, field BP-27). The gauge gain g_inc and which hits count are 4.1's:

```text
E-6.35 g' = g_inc · 1.5  with a perk "Headshots Build +50% more Incarnon Transmutation charge" (Felarx "Incarnon
                         Catalyst"; Phenmor, Laetum, Onos "Incarnon Efficiency"),  else g_inc
       h_fill = ceil(Mag_inc / g' − 1e-9)                         hits that fill an empty gauge
       n_c    = expected counting hits per shot of the normal form: E[p_i] · f_a (T-41); children do not count
                `weak_point`: 0 unless T-03 selects a part with the headshot or weak-point flag
                Stug: 1 per shot whatever the multishot, plus 1 per detonation (E-6.36)
       N_fill = ceil(h_fill / n_c − 1e-9) shots;  T_fill = hit time of the last of them, on the schedule E-6.11 of the
                normal form from a full magazine
       BP-27 = full_cycle:
         T_full = T_fill + T_sw + T_form + T_sw                    (always with both switches; T-39 is not read)
         dps_sustained[v] = (N_fill·D_n[v] + Σ_a N_a·D_a[v]) / T_full
             D = dmg_per_shot of `08` §8.5, children included: D_n of the normal form's primary fire, D_a and N_a
                 = N_mag of each form attack a
         reported beside it: the form-only dps_sustained, h_fill, T_fill, T_full
         dps_burst, the window metrics and TTK stay those of form_only with T-39 off
         n_c = 0: the gauge never fills; the metric is "not available" with the reason
```

- **Numbers.** Vectis 5 hits, Gorgon 30 (with the gain 2/3), Onos, Laetum and Phenmor 12, Felarx 30; with the perk Felarx
  20, the other three 8, as their pages say (`W:Felarx` rev 2826718, `W:Laetum` rev 2838051, `W:Phenmor` rev 2823078,
  `W:Onos` rev 2816914, each §Evolutions; R2-IN-11). The Onos page gives the perk as "75 charge, up from 50"; the module
  gain 30 gives 45 and the same 8 hits.
- "Individual Multishot bullets can build charges" (`W:Onos` §Overview; the same on the other pages). "Swapping to and
  from Incarnon Form will fully reload the normal form's magazine", so each fill starts with a full magazine.
- Decisions, UNVERIFIED: the switch follows the last hit at once, without a 1/FR lead; the player waits for the full
  gauge, although the form can be entered earlier; steady damage per shot is used in both parts.

**Stug: stacking blobs** (AC-88). Shots at one spot do not make separate blobs; they add stacks to one blob, which
detonates once:

```text
E-6.36 one blob per target with σ stacks, σ_max = 10 (normal form), 5 (Incarnon form); life 1.5 s
       hit of shot i at h_i:  p_i = pellets of the shot (overview E-10; EV: the expected value MS); no extra blobs
          no live blob: a new blob embeds with σ := p_i;   live blob: σ := σ + p_i;   last-stack time t_l := h_i
          σ ≥ σ_max: the blob detonates at h_i with σ := σ_max (the excess is lost; the next hit embeds a new blob)
       otherwise it detonates at t_l + 1.5
       embed damage: ticks at embedding time + 0, 1, 2, ... s while the blob lives, a stack that lands at the same time
          counted first; none at the time of the detonation
              Y_tick = σ · B_embed + X
       detonation:  Y_det = σ · B_expl + X  (normal form);   B_expl + X  (Incarnon form)
       B_embed, B_expl: base damage of the data attacks (4 and 75; form 50 and 200);  X = flat base damage, once per
          tick and once per detonation (BP-06 `once`, `01` §4.6), before all damage multipliers
       every tick and every detonation is one damage instance: one crit roll, one status roll
       Incarnon form: a detonation with σ stacks releases 2, 2, 3, 4, 5 secondary projectiles for σ = 1 .. 5; each
          explodes on up to 3 bounces ("Incarnon Form Bounce Explosion"); how many hit the target is 9.2's
```

Sources: "Blobs can be stacked by consecutively shooting one spot, refreshing the blob duration with each new stack added.
After reaching 10 stacks or the lifespan running out, the blob will detonate and deal 75 - 750 damage"; "Multishot will not
shoot additional blobs, but will instead shoot blobs with an equivalent amount of extra stacks ... reaching max stacks after
only 5 consecutive shots" at +100 %; "blobs deal 4 - 36 damage ..., once immediately upon the blob embedding and then again
every second. Damage scales with the number of blob stacks" (`W:Stug` §Characteristics, rev 2817283); stacks up to 5, the
secondary projectiles, and the flat bonus "only applied once to the embed DoT and explosion, regardless of the number of
stacks": 179 to 211 and 250 to 925 with +175 (`W:Stug_Incarnon_Genesis` §Evolutions, rev 2817682). The ranges fit the
rule: a blob that lives has at most 9 stacks (36 = 9 · 4; form 200 = 4 · 50).

- **Explosion of the form.** The same note prints ranges for the other three values, but for this one only "from 200 to
  375". It is therefore not multiplied by the stacks. UNVERIFIED, alternative σ · 200, because the page also says that
  stacks increase "their damage and explosion range" (OQ-639).
- **Charged alternate fire.** No data attack exists; it is a hand record: "charges up a fully (10) stacked blob over 2
  seconds, at the cost of 10 ammo" (`W:Stug`). CHARGE with CT0 2.0, FR0 4, c = 10; the blob has 10 stacks when it lands,
  so it detonates at once for 750 without an embed tick. `W:Fire_Rate` lists 3.00 s: the weapon page is the default, the
  value is flagged (OQ-639). With the Incarnon adapter installed this attack does not exist (`09` E-9.60; R2-IN-13).
- **Decisions, UNVERIFIED** (OQ-639): stacks above the maximum are lost; the EV evaluator adds the expected number of
  pellets per shot, MC the drawn number.
- **Which spot.** All shots are assumed to hit the same spot (Decision, after the register: one stack counter per target).
  The page also describes the other way of playing: "Incarnon charge can be built faster by spreading out shots rather than
  stacking blobs in one spot. This will allow every shot to grant 2 charges; 1 from the direct hit and 1 from the
  explosion", the latter "only if the blob is attached to an enemy" (`W:Stug_Incarnon_Genesis` §Overview, rev 2817682). So
  blobs at different spots do stay separate; the passage does not say whether it means spots on one enemy or several
  enemies. The choice matters twice (TV-06-62): separate blobs fill the gauge with 15 shots instead of 28, and with the
  +175 perk ten of them deal 6,080 against 1,510 for one stacked blob, because X counts once per blob. Without flat damage
  it hardly matters. Flagged, alternative separate blobs (OQ-639).

**Perks that refund ammo or reload by chance** (AC-162, R2-IN-08). No random draw may enter the schedule (overview 4.1),
so the expected number of shots per magazine is put into the cost per shot. Both effects act on the normal form only:

```text
E-6.37 refund of w rounds with chance p on a hit (Strun "Galvanic Reload": w = 1, p = 0.40)
          c_net = c − u · p · w
       instant reload with chance p (Furis "Executioner's Fortune" 0.10 per headshot; Phenmor "Executioner's Fortune"
       0.20 per headshot kill; Lato "Exact Penance" 0.50 per kill)
          q     = chance that a shot refills the magazine
                = 1 − E[(1 − p)^n]   n = headshots of the shot (= p_i · f_a with T-03 = head, else 0)      Furis
                = p · u              u = share of the shots that kill (Phenmor: with a headshot)     Phenmor, Lato
          N     = Mag / c  (shots of a full magazine)
          N_ir  = ((1 − q)^(−N) − 1) / q                          expected shots until N shots in a row bring no refill
          c_net = Mag / N_ir   (q = 0: c;  q = 1: 0)
       E-6.11 uses c_net for the test can_fire and for a := a − c_net
       u by T-02 mode; an uptime that the user enters for the effect wins in every mode (`10` E-10.2):
                              all_max   simulated         none
          Strun                  1      u_e, default 1     0     (1 = the target always carries an Electricity status)
          Phenmor, Lato          0      u_e, default 0     0     (overrides 5.9, see below)
          Furis                no u: n follows from T-03 and T-41;  T-02 = none: q = 0
```

**Kills count 0 until the user enters them** (Decision). This overrides 5.9, which switches effects "on headshot kill" on
under `all_max` and gives them u = 1 by default under `simulated`. That suits a buff that lasts some seconds after a kill.
Here u is not the uptime of a buff but the share of the shots that kill, and u = 1 would mean that every shot kills: the
Lato (Mag 15, q = 0.5) would fire 65,534 shots per magazine instead of 15. Kills are external events that the schedule
does not model (as in 6.7).

Sources: Strun "On hitting a target affected with Electricity status, 40% chance to restore 1 round into magazine from ammo
pool", from any source, "only ... once per enemy hit per shot" (so the pellets do not matter), not in the Incarnon form
(`W:Strun_Incarnon_Genesis` §Evolutions, rev 2837494); Furis "On Headshot: 10% chance for Instant Reload"
(`W:Furis_Incarnon_Genesis`, rev 2814461); Phenmor "On Headshot kill: 20% chance to instant Reload", "Does not affect
Incarnon Form" (`W:Phenmor`, rev 2823078); Lato "On Kill: 50% chance for Instant Reload", also by status kills, not in the
form (`W:Lato_Incarnon_Genesis`, rev 2814464). An instant reload skips the animation (`W:Reload` §Instant Reload, rev
2839209). N_ir is the expected length of a run of independent trials; with a constant rate the long-run share ρ is exact.
Decisions, UNVERIFIED (OQ-640): every headshot of a multishot shot rolls on its own; the Furis perk does nothing in the
form; an instant reload is no reload event for "on reload" effects; first- and last-shot flags follow the counter of
c_net, as for expected costs in 5.9. The rule serves any effect of this kind that `04` supplies.

### 6.7 Gauge-gated attacks

Attacks that need a filled gauge instead of, or besides, ammo. The records (size and what fills it) and the magazine cost
stand in 4.3. Two groups:

- **filled by kills:** Trumna and Trumna Prime "Grenade Impact" ("Does not use ammo", "Requires 5 primary fire kills to
  charge a gauge and cannot fire without a full gauge", `W:Trumna` §Notes, rev 2832653), the alternate fires of Sepulcrum,
  Mausolon, Morgha, Cortege and Higasa, and Battacor "Secondary Fire" (up to 3 charges; "Damage multiplier of the charges
  is equal to the amount of charges stored", "All charges are used up when the beam fires", `W:Battacor` §Notes, rev
  2814677);
- **filled by the player's own hits or by time** (AC-73): Noctua, Grimoire, Nunchasa and Vondar.

Glory's alternate fire (detonates Judgments) and Lizzie's four waves (one per ability cast) are gated by other events and
follow the same schedule without a fill model. Without the records these attacks would run as continuous fire.

```text
E-6.14a gauge-gated attack, record {size, per_s, per_hit, per_wp, per_kill} (4.3)
        magazine cost as in 4.3: 0, except 2 for each of Lizzie's waves and 1 for Nunchasa's alternate fire; it does not
          limit the uses, because the primary fire reloads in between (Decision); Mausolon needs some ammo in the
          magazine although it uses none (`W:Mausolon` §Notes): always true here
        fresh state: one full gauge (Battacor: 3 charges; overview 4.1)
        window schedule: first use at its first possible time s_0 (t = 0, or CT for a charge attack); further uses at
          s_m = s_0 + m · T_use, m = 1, 2, ..., while ŝ_m ≤ Ĥ, each with a full gauge (even spacing: Decision)
        T_use by field BP-20 (`gauge_fill`; automatic value in 4.3):
          single_use   no further use                                  (kills and casts are external events)
          manual       60 / u  with u = T-42 uses per minute, u > 0     (a T-42 above 0 selects `manual` for every
                       gauge-gated attack whose BP-20 the user has not set)
          computed     max(T_own, size / (per_s + g_hit · H))
                       T_own = cycle of this attack itself: CT + T_rel on a bow (Nunchasa; E-6.26), else CT + 1/FR
                       H     = hits per second of the weapon's primary fire = n_hit · EFR · ρ of that attack (E-6.26,
                               E-6.29), n_hit = E[p_i] · f_a, explosions and extra hits not counted; Vondar: 6 per
                               shot (6.8)
                       g_hit = per_wp if T-03 selects a part with the headshot or weak-point flag, else per_hit
        dps_burst, dps_sustained: not produced for any value (`08` E-8.14); the outputs report damage per use and uses
          per minute (60 / T_use) and flag the attack "gauge-gated"
        Battacor: damage × stored charges (3 from the fresh state) is a weapon passive, `04` §5.12 (AC-08)
```

`computed` assumes that the primary fire runs all the time; the moments that the use itself takes from it are not
subtracted (Decision, UNVERIFIED; this overrates the uses: Nunchasa with weak-point hits needs 2.1 s per use against 6 s
of filling, Vondar 0.75 s against 2.9 s). Vondar and Glory carry the evidence level `guess`: for Vondar no page says
whether each of the six projectiles counts as one of the "18 primary fire hits" (`W:Vondar` §Characteristics, rev
2838130). The rule counts each projectile, so three full hits fill the gauge; the alternative is one per shot (T_use
17.3 s instead of 2.9 s, TV-06-59; IGT-65, OQ-641). Even spacing and the use of the sustained rate are modelling choices
(UNVERIFIED). Children of these attacks follow 9.2.

**True damage of the gauge-fed alternate fires** (AC-195). Some of these attacks hit for five times their listed damage.
The field `attack_dmg_factor` (4.3; absent = 1) multiplies every component of the attack's module damage:

```text
E-6.38 B_t(attack) = attack_dmg_factor · B_t(module)     before ST-1, so every bonus works on the true value
       5 for the contact and the explosion of the alternate fires of Trumna, Trumna Prime, Mausolon, Cortege and Morgha,
       the arch-guns in both records (space and atmosphere)
```

Contact and explosion scale alike, so no CO ratio changes (`04` §2.14, §3.2). Evidence, per value: Trumna's contact is a
reading of February 2022 (500 unmodded, 3,445 = 500 · 2.65 · 2.6 with the sheet's mods; PB22 Primaries r114), Trumna
Prime's a verdict ("Despite what UI says, it's 500 contact damage", WF r213). Both explosions, and Mausolon (WF r465),
Cortege (WF r448) and Morgha (WF r467: "Contact and AOE do 5x listed damage"), are verdicts that speak of the arsenal's
number; that the module holds the same number is assumed, so the factor is flagged with the alternative 1 (SH-T2,
OQ-642). It is one sourced value per attack and has no control. The factor of the Tenet Plinx alternate fire depends on
the magazine and is `04` §3.2's.

### 6.8 Volley groups

Arbucep and Arbucep (Atmosphere) "simultaneously fire six homing rockets" (`W:Arbucep` intro, rev 2817545). The data hold
the rockets as six firing attacks "1st Attack" ... "6th Attack", each with a radial child and no `AmmoCost` (`D:Arbucep`).

```text
E-6.14b volley group (hand list, 4.3): one schedule for the group (trigger and FireRate of the first member);
          each trigger pull fires one instance of every member at the same time
        cost per pull = Σ of the members' costs (default 1 each: 6 rounds) (Decision, UNVERIFIED, OQ-627)
        children: one per member rocket (multishot does not add rockets)
        multishot: every member carries the data flag `ms_as_damage` (E-6.39)
        outputs: each member is also reported on its own (CD-12) and the group is reported summed (overview 4.5,
          parent and child attacks summed)
```

**Multishot as damage** (AC-145, AC-90). On three weapon records multishot does not add projectiles but raises the damage:
"Multishot increases weapon damage instead of creating additional projectiles", "Damage bonus is multiplicative to other
sources of damage" (`W:Arbucep` §Characteristics); "Multishot increases the weapon's damage rather than increasing
projectile count" (`W:Vondar` §Characteristics, rev 2838130).

```text
E-6.39 ms_as_damage = true (data flag, weapon level: Arbucep, Arbucep (Atmosphere), Vondar)
       number of projectiles = data Multishot MS0 (Arbucep 1 per rocket, Vondar 6 in both fire modes); no multishot
         draw, `ms_applies` = false (`02` E-2.1)
       damage factor MS / MS0 in G on every hit of the weapon, explosions included, with MS = the full modded multishot
         (`02` E-2.1 as if the flag were not set), conditional sources at their current value included
```

The factor holds "sources of dynamic multishot, namely Primary Blight, Primary Frostbite, and Primary Overcharge" since
Update 45 (`W:Update_45:_Tau`, rev 2839353: "Fixed Arbucep's passive not working with ..."), so it is not limited to
unconditional mods. The number of status rolls stays that of the unmodded projectiles. That explosions take the factor
("weapon damage"), and that a fractional multishot enters as it is instead of being rolled, are Decisions, UNVERIFIED
(OQ-643).

**Weapons of Update 45** (AC-90):

| Weapon | Schedule |
|---|---|
| Vondar "Primary" | SEMI, FR0 1.33, 6 projectiles at once, cost 6 per shot, magazine 72, reload 2.5 s: 12 shots per magazine (TV-06-60). One attack, no volley group; `ms_as_damage` |
| Vondar "Alternate Fire" | gauge-gated (6.7), no ammo; 6 projectiles, each homing "for 3 additional hits" (how many hit one target: 9.2, BP-15) |
| Corecracker | the ordinary rules: SEMI and MAG_BURST with `BurstReloadDelay` 1, magazine 8, reload 2 s, projectiles (TV-06-60). "The alt-fire's actual burst size is equal to the weapon's current magazine capacity" (`W:Corecracker`, rev 2839423). An exalted weapon with `Magazine` > 0 and `Reload` > 0 uses both: 11.3 |
| Rauta Prime | the ordinary SEMI rules (FR0 0.8, 10 pellets, magazine 8, reload 1.2 s); its limit on combo points per shot is `07`'s |

TV-06-41 gives the schedule of the Arbucep.

---

## 7. Time-dependent multipliers

These factors are members of `G` (beam ramp, sniper combo, first/last shot, Peacemaker ramp) or of the fire rate; `04`
owns their bucket placement, this section their values over time.

### 7.1 Beam damage ramp (HELD attacks)

```text
E-6.15 Ramp state U (one per target), U = s_rmp on a fresh target;  s_rmp = field BP-23, ω and t_rmp from the table below
       step per tick          q = (1 − s_rmp) / (t_rmp · FR)
       tick i at h_i has the level   L_i = min(1, U + ω · q)       and is multiplied by L_i
       hitting interval of tick i: [h_i, h_i + 1/FR];  at its end   U := min(1, U + q)
       idle time g between the end of one hitting interval and the next tick:
           U := max(s_rmp, U − (1 − s_rmp) · max(0, g − 0.8) / 2.0)
       from a fresh start, k = tick index:
           ω = 0  s_rmp is printed on the weapon page and is the level of the first tick:
                  L_k = min(1, s_rmp + (1 − s_rmp) · k / (t_rmp · FR))
           ω = 1  no printed value of its own; s_rmp = 0.20 is the start of the ramp and the first tick lies one
                  interval into it:
                  L_k = min(1, s_rmp + (1 − s_rmp) · (k + 1) / (t_rmp · FR))
```

| Weapon (all its HELD attacks except Onos' form) | s_rmp | ω | t_rmp | First tick, unmodded |
|---|---|---|---|---|
| Phantasma, Phantasma Prime | 0.15 | 0 | 0.6 | 0.15 |
| Flux Rifle, Gammacor, Spectra, Spectra Vandal | 0.25 | 0 | 0.6 | 0.25 |
| Amprex, Cycron, Tenet Cycron, Glaxion Vandal, Nukor, Quanta, Quanta Vandal, Tenet Quanta, Synoid Gammacor | 0.30 | 0 | 0.6 | 0.30 |
| Cortege | 0.33 | 0 | 0.6 | 0.33 |
| Atomos, Ignis, Ignis Wraith | 0.35 | 0 | 0.6 | 0.35 |
| Embolist | 0.45 | 0 | 0.6 | 0.45 |
| Convectrix "Normal Attack"; "Alt-Fire" | 0.60; 0.80 | 0 | 0.6 | 0.60; 0.80 |
| Phage | 0.70 | 0 | 0.6 | 0.70 |
| **Kuva Nukor** | 0.20 | 1 | 0.6 | 0.3333 (exception, see below) |
| Basmu "Held" | 0.20 | 1 | 0.5 | 0.3333 |
| every other held beam: Catabolyst, Coda Catabolyst, Synapse, Coda Synapse, Glaxion, Tenet Glaxion, Larkspur, Larkspur Prime, Ocucor (pages that print the general 20 %); Enkaus, Lizzie, Panthera pair "Alt-Fire", Verglas pair, Artax, Tazicor, Gaze, Vermisplicer, the Boar, Furis and Torid forms (pages without a value) | 0.20 | 1 | 0.6 | 0.3111 at 12 ticks per second |

**General rule.** "Initial damage starts at a lower percentage, and ramps up to 100% of its damage over 0.6 seconds of
hitting a target. 0.8 seconds after the weapon stops hitting a target, the damage decays back to its initial point
over 2 seconds. For most weapons, this lower percentage is 20%" (`W:Continuous_Weapon` §Characteristics, rev 2839259).
The ramp is per target since U22.13.4 (same page, patch history). The time of Basmu is "0.5 seconds" (`W:Basmu`
§Notes, rev 2826423).

**First tick, tested.** With the general 20 % the first tick is not at 0.20 but one tick interval into the ramp:

- Kuva Nukor, 2026-12-29: "The first hit already deals more than that: 12 of 34 damage with an unmodded Kuva Nukor,
  which fits one tick into the ramp-up" (`W:Continuous_Weapon` §Characteristics, rev 2839259, edit comment "tested").
  This is close, not exact: a shown 12 of 33.6 means 34.2 % to 37.2 %, and the rule gives 33.3 %, that is 11.2, shown
  as 11. The full tick 33.6 = 21 × 1.6 assumes a progenitor bonus of 60 % (R3-QA-08, R3-OQ-10).
- Klamora Prism: "first tick is at 31.111....%" (WF r496); 0.2 + 0.8 / (0.6 · 12) = 0.31111 (R3-AMP-12).

The Klamora reading fits a linear ramp from 20 % exactly. The Kuva Nukor reading rules out a first hit at 20 % or 30 %
itself (7 or 10 of 34).

**Printed values** (rulings R-F and R-H, AC-78). The pages of 21 weapons print a low value other than 20 % ("Damage
ramps up from 35% to 100% over 0.6 seconds when firing", `W:Ignis` §Characteristics, rev 2824604; table 3.B of the
ranged audit, all 21 re-read on 2026-12-30). They beat the older U22.14 patch note. The printed value is the level of
the **first tick**: nothing is added for k = 0, because on 12 of the 21 weapons it lies within 0.02 of what the ramp
formula gives for the first tick (Embolist with the patch note's start of 0.30), so adding an interval would count the
same effect twice. That is an inference (IGT-77 can check it; OQ-629). Two readings of ours belong to it:

- A page that prints 20 % repeats the general value, which the tested sentence shows to be the start of the ramp and
  not the first tick; such a weapon has ω = 1.
- Convectrix and Phage are not among the 21 (their value did not change), but their pages print a value of their own
  (60 % and 80 %, 70 %), so they get ω = 0 like the others. UNVERIFIED: these numbers are also the ramp starts of the
  U22.14 patch note; with ω = 1 the first ticks would be 0.6556, 0.8208 and 0.7417.

**Kuva Nukor, the one exception.** Its page prints 30 % (`W:Kuva_Nukor` §Characteristics, rev 2785512), which would
show 10 of 34 on the first hit. The dated reading (12 of 34) beats the printed value (R-G): s_rmp 0.20 with ω = 1
gives 11.2 of 33.6, the nearest of the candidates (0.30 with ω = 0 gives 10.1, 0.30 with ω = 1 gives 14.0; R3-QA-08,
R3-OQ-10). Alternative: 0.30 with ω = 0.

**Field BP-23.** E-6.15 reads s_rmp from BP-23 (`beam_ramp_start`); its automatic value is the table's. ω and t_rmp
are record data without a control: when the user changes BP-23, the weapon keeps its ω.

Not settled: *when* the first tick falls. "Damage ticks are instantaneous upon holding trigger" (`W:Continuous_Weapon`
§Characteristics) stands against "after ~0.11s of firing" (WF r496). The schedule keeps the first tick at t = 0 (6.4);
only its level is tested (OQ-629). Size of the choice, for the 20 weapons that use their page value: against the ramp
formula (0.20, ω = 1) the page value with ω = 0 lowers the mean level of the unmodded ticks in the first 0.6 s
by 2.0 % (Embolist) to 18.2 % (Phantasma), and that of a 20 s window of continuous fire by less than 0.5 %.

The ramp scales the additive CO term too (`F:addmul` §1.6: "beam ramp-up is included"), which
follows from its membership in `G` (overview 3.3). Decision: the ramp also multiplies the AoE child of a HELD attack
(no source; OQ-616).

**Which attacks ramp.** Trigger class HELD (4.2): held weapons, the alternate fires of Convectrix and Panthera, Basmu
"Held" and the held Incarnon forms (Furis, Torid, Boar). Not: Tenet Flux Rifle (`Auto` in the data); reload-triggered
attacks (9.5); the alternate fire of Larkspur and Larkspur Prime, which is a charged grenade, and Lizzie's four waves,
which are ability-triggered projectiles (AC-71, 4.2); Onos' form, which has the ramp below.

**Onos "Incarnon Form Held Damage"** (AC-79). This held beam is the charging phase of the form's charge attack, and
its damage rises from 100 % to 250 %:

```text
E-6.32 M_ons(t) = min(2.5, 1 + 1.5 · t / T_chg)       t = time since the trigger was pressed or since the last charged shot
       T_chg = 1 / FR of "Incarnon Form Charge Attack"  (data FireRate 0.25: 4 s; UNVERIFIED)
       the tick due at t = T_chg is replaced by the charged shot, so the last beam tick is the one before it
       reset to t = 0 when the trigger is released or the charged shot is fired; no idle time, no decay
       M_ons replaces L of E-6.15 for this attack (BP-23 is not read) and is a member of G in its place
```

Sources: "Beam damage scales linearly up to 2.5x damage. Resets after releasing the trigger or firing a charged shot"
(`W:Onos` §Evolutions, rev 2816914). There is no separate 20 % start: the WFCD list says "starting at 100% and ending
at 250% (though it never actually ticks at 250% warm.)" (WF r269), and a reputable sheet beats a silent page
(R3-OQ-10). The qualifier fits a charged shot that takes the place of the tick at T_chg: at 2 ticks per second and
T_chg = 4 s the last beam tick falls at 3.5 s, so the highest level that ticks is 2.3125. As long as fire rate
shortens the tick interval and T_chg alike (OQ-616), that level does not change with it. The page gives no charge
time; 4 s follows from the data `FireRate` of the charge attack and stays flagged (IGT-68, OQ-616), as does whether
fire-rate bonuses shorten it. The cycle of beam ticks and charged shot, with its ammo, is 6.6's.

**Boar's form** (AC-179) is a held beam that "can fire up to 3 beams that automatically target enemies"
(`W:Boar_Incarnon_Genesis` §Evolutions, rev 2834840); the data have one beam with multishot 1. How many beams hit a
lone target is field BP-15 (`hits_on_target`): **1** on a lone target, maximum 3, flagged (`02` §4.1; test R2-T8). All
beams on one target share its ramp state.

### 7.2 Sniper combo

```text
E-6.16 Applies to attacks of weapons with data SniperComboMin (C_min) (15 weapons); D_snp = SniperComboReset (2 s; Lanka 6 s)
       counter c_snp starts at 0 (fresh state)
       before each shot i (hit time h_i): apply decays: for every m ≥ 1 with ĥ_prev + m·D̂_snp ≤ ĥ_i (grid, E-6.11):
           c := max(0, c − 1)   (h_prev = hit time of the previous counted shot)
       then c := c + p_i       (p_i = projectiles of shot i that hit: all of them by default; radial children and DoT
                                do not count)
       T-41 hit fraction f < 1 (overview 6.1): each projectile hits independently with probability f, p_i = the
           hits; a shot with p_i = 0 is a miss: c := max(0, c − 1) ("reduced by 1 ... if the player misses a shot",
           `W:Sniper_Rifle` L37) (Decision, UNVERIFIED)
       aiming off (5.9: BP-21, else T-38): the counter is not built and M_snp = 1 ("Building combo and benefiting from its multiplier
           requires being scoped in", `W:Sniper_Rifle` L40)
       M_snp(c) = 1                     if c < C_min
                = 1.5 + 0.5 · m*        otherwise, m* = max{ m ≥ 0 : C_min · 3^m ≤ c }   (integer arithmetic)
       every damage instance of shot i (all pellets, its children, its DoT seeds) uses M_snp(c after shot i)
       T-12 set: M_snp := T-12 value for every shot
```

Sources: `W:Sniper_Rifle` L14-41 (milestones `Min × 3^(2M − 3)`, `M = 1.5 + 0.5·floor(log3(count/Min))`, each
multishot projectile counts, AoE and DoT do not count, scoped requirement, −1 per miss and −1 when the duration runs
out, 2 s and Lanka 6 s), U22 changes L183-186 ("1 combo count removed at a time when duration runs out"), Lanka
"immediate 1.5× total damage bonus on the first hit if ... a 2nd shot ... lands" (`W:Lanka` L46: the counter includes
the shot's own projectiles), "combo stack for every bullet in your shot regardless of whether that bullet causes
damage" (`W:Lanka` L143-144), max count 2^32 − 1 (`W:Sniper_Rifle` L173, irrelevant), DoT inherits the combo
(`F:status` §3.1, `F:addmul` §2, `W:Damage_over_Time` via overview E-13 seed containing G). Harkonar Scope adds to
D_snp (`04` catalogue). Decisions, UNVERIFIED (OQ-607): the decay repeats every D_snp of idle time; the multiplier
also applies to the shot's radial children; the player is always scoped; Incarnon form attacks inherit
`SniperComboMin` and `SniperComboReset` (4.1, 6.6). Weapons with `SniperComboReset` but no `SniperComboMin` (Arca
Scisco, Knell) have no damage multiplier here: their counters are weapon passives, whose rows `04` §5.12 holds
(AC-08).

**EV evaluation.** p_i = floor(MS) + Bernoulli(frac(MS)) per shot (E-10). The EV evaluator MUST propagate the exact
probability mass function of c over the shot sequence (shift by floor(MS), mix with probability frac(MS), apply each
decay as a shift by −1 clamped at 0). The pellet count of a shot and its M_snp are correlated (more pellets raise the
counter of the same shot), so the expected multiplier per pellet of shot i is the pellet-weighted value

```text
E-6.16a  M̄_snp,i = Σ_c Σ_p P(c_prev = c) · P(p_i = p) · p · M_snp(c + p)  /  MS
         (expected damage of shot i = MS · E[damage per pellet without M_snp] · M̄_snp,i)
         DoT seeds of shot i, and children with one instance per parent projectile (E-6.24), use the same M̄_snp,i
         children with a count independent of p_i (hitscan parents: one per shot) use the unweighted
           E[M_snp,i] = Σ_c Σ_p P(c_prev = c) · P(p_i = p) · M_snp(c + p)
         (Decision: the weighting follows the instance count)
```

which follows from E-6.16 and the independence of the pellet draw from the earlier history (TV-06-08 lists both the
unconditional `E[M_snp]` and `M̄_snp`). MC samples p_i with the shot's multishot draw of `02`. With T-41 f < 1, P(p_i = p)
is the pmf of the hits (the pellet pmf thinned binomially by f; p = 0 applies the miss decrement), `/ MS` becomes
`/ (f·MS)`, and MC draws one hit per projectile after the multishot draw.

### 7.3 Auto-spool fire rate

```text
E-6.17 rising curve  (Δ_sp ≥ 0):  r_k = FR · min(1, s_sp + k · Δ_sp)
       falling curve (Δ_sp < 0):  r_k = FR · max(s_end, s_sp + k · Δ_sp)
       k = spool state of the shot (k = 0 is the first shot);  interval after the shot = 1 / r_k
       reset: at every reload (k := 0) (Decision)
       fallback when Δ_sp is unknown: Δ_sp = (1 − s_sp) / (S_sp − 1)
       spool state at each shot: field BP-22 (`trigger_use`)
         hold (default)            k = shots since the last reset
         short bursts of N shots   k = (shots since the last reset) mod N, for Phenmor's form and the Kohm family (7.4)
```

| Weapon | S_sp (data `Spool`) | s_sp | Δ_sp | Source (weapon page § Characteristics via `F:weapon` §6) |
|---|---|---|---|---|
| Gorgon | 9 | 0.20 | 0.10667 | Gorgon |
| Gorgon Wraith | 6 | 0.20 | 0.16 | Gorgon Wraith |
| Prisma Gorgon | 7 | 0.20 | 0.1333 | Prisma Gorgon |
| Soma | 6 | 0.25 | 0.15 | Soma |
| Soma Prime | 4 | 0.25 | 0.30 | Soma Prime |
| Supra | 5 | 0.10 | 0.225 | Supra |
| Supra Vandal | 4 | 0.40 | 0.20 | Supra Vandal |
| Tenora, Tenora Prime | 9 | 0.40 | 0.075 | Tenora |
| Aksomati | 6 | 0.25 | 0.15 | Aksomati |
| Aksomati Prime | 11 | – | fallback | no page values (UNVERIFIED) |
| Cestra | 6 | 0.60 | 0.08 | `W:Cestra` §Characteristics, rev 2817265 ("spool-up of 6 shots ... starts at 60% ... increases by 8% per shot"; 0.6 + 5·0.08 = 1.0); D-609 |
| Coda Bubonico "Auto" | 7 | 0.30 | 0.1167 | `W:Coda_Bubonico` §Characteristics, rev 2822434 ("spool-up of 7 shots ... starts at 30% ... increases by 11.67% per shot"); AC-80, TV-06-54. The plain Bubonico does not spool |
| Secura Dual Cestra | 5 | 0.60 | 0.08 | page says 5 shots but 0.6 + 4·0.08 = 0.92 (UNVERIFIED) |
| Kohmak | 4 | 0.20 | 0.32 | `W:Kohmak` L27 |
| Twin Kohmak | 11 | 0.20 | 0.08 | Twin Kohmak |
| Kohm, Kuva Kohm | 5 | FR0(single)/FR0(full) ≈ 0.2 | fallback ≈ 0.2 | data ratio (7.4); `W:Kuva_Kohm` §Characteristics, rev 2789971 confirms both for the family: "Fire rate starts at 20% ... and increase by 20% per shot" |
| Grattler | 4 | 0.40 | 0.20 | Grattler |
| Phaedra | 11 | 0.50 | 0.05 | Phaedra |
| Imperator Vandal | 16 | 0.5333 | 0.0311 | Imperator Vandal |
| Deth Machine Rifle, Deth Machine Rifle Prime | – | – | – | `Auto-Spool` without `Spool` field: treated as AUTO at full rate (Decision) |
| Phenmor "Incarnon Form" | falls over 51 shots | 1.00 | −0.008 | s_end 0.60; `W:Phenmor` §Evolutions, rev 2823078 (below) |

Sources: `F:weapon` §6 table and consistency check; fire-rate bonuses scale the whole curve (`W:Fire_Rate` L5, "also
affects Spool-up Time"); Kuva Grattler "no longer auto-spool" (data trigger `Auto`).

**Phenmor's form slows down** (AC-76): "Incarnon Form's fire rates spools down from 100% to 60% over 51 shots as the
trigger is held. Spool resets once the player stops firing" (`W:Phenmor` §Evolutions, rev 2823078). So
`r_k = FR · max(0.60, 1 − 0.40 · k / 50)`: the 51st shot (k = 50) is the first at 60 %. Held for 20 s it fires 172 shots instead
of 267 (TV-06-53). The end values and the count are the page's; the linear shape is ours (UNVERIFIED, OQ-630; IGT-69
is a check). Its data `Trigger` is `Auto`; the curve is a hand record. With BP-22 = short bursts of N shots the state
returns to 100 % at the start of every burst; the pause that this takes is not given and is taken as the ordinary
interval 1/r (Decision, UNVERIFIED, OQ-630).

The other Incarnon forms do not spool even when they inherit the weapon's `Auto-Spool` trigger and `Spool` field
(Soma, Soma Prime "Incarnon Form": 4.2, 6.6; Decision, OQ-624). UNVERIFIED (overview D-079, OQ-603): interval after
shot k uses r_k rather than r_{k+1}; reset at reload (no source; "burst firing maintains spool-up" `W:Gorgon` shows
that short pauses do not reset a rising spool, which is why BP-22 does not act on these weapons). Full-rate EFR = FR
(`W:Damage/Calculation` L477 assumes fully spooled) is used by `dps_burst`; `dps_sustained` walks the per-magazine
spool-up (overview 4.1; 10.2-10.3).

### 7.4 Kohm family (spooling pellets)

```text
E-6.18 Kohm, Kuva Kohm (P_max = 12), Kohmak, Twin Kohmak (P_max = 5) are ONE spooling attack:
       base pellets   n_k  = min(P_max, 1 + k)           (k as in E-6.17, reset at reload; reads BP-22)
       base multishot MS0_k = n_k                         (multishot bonuses scale it, `02` E-10)
       listed status  SC0_k = SC0(single) / n_k           (division owned by `02`)
       fire rate      r_k from E-6.17 with FR = data FireRate of "Fully Spooled", s_sp = FR0(single)/FR0(full)
       ammo cost      c_k = max(1, n_k / 3) · (1 − AE)
       damage per pellet: the data per-pellet map (identical in both data attacks)
```

Sources: `W:Kohm` L8, L25-30 ("each consecutive shot adds an additional pellet, up to a maximum of twelve", "At full
spool it shoots 12 pellets and uses 4 ammo per shot", "66 shots ... spending 244 rounds", status "divided between the
pellets"); `W:Kohmak` L21-28, L40-41 ("4 and 5 rounds before reaching optimal fire rate and multishot", "starts at 20
% ... increases by 32 % per shot", "1.6667 (5/3) ammo per shot at maximum spool", "25 shots, with one round left",
"its maximum of 40 shots" unspooled); data `D:Kohm`, `D:Kohmak` (Single Pellet vs Fully Spooled: same per-pellet
damage, SC 0.75 → 0.0625 = 0.75/12, 0.69 → 0.138 = 0.69/5, cost 1 → 4 and 1 → 1.67). The cost rule `max(1, n/3)` is
inferred: it reproduces the Kohmak magazine note exactly (25 shots, 0.667 left) and the Kohm note's 66 shots, but
gives 243 rounds spent instead of the page's 244 (`n/3` would give 26 Kohmak shots). UNVERIFIED (OQ-604). The engine
evaluates the Kohm family as this one spooling attack; the data attacks "Single Pellet" and "Fully Spooled" are not
evaluated on their own (their fields feed E-6.18). That the two data records are the two ends of one spooling attack
is our reading of the pages; whether the game treats them so is an open question about the game (OQ-636).

With BP-22 = short bursts of N shots, k starts again at 0 with every burst. N = 1 models tapping: every shot is
unspooled, with one pellet, cost 1 and the starting fire rate, so a Kohmak fires "its maximum of 40 shots" per
magazine (`W:Kohmak` §Notes, rev 2790019); for the Twin Kohmak the page says that a tap fires "a single, unspooled
shot even when fully spooled", but goes on: "this may be unintended as rapidly tapping the fire button seems to fire
spooled shots instead" (`W:Twin_Kohmak` §Notes, rev 2789992). So N = 1 may hold only for slow taps. How long a pause
resets the pellets is not given; the interval 1/r_k is kept (Decision, UNVERIFIED, OQ-636).

### 7.5 Peacemaker (Regulators)

```text
E-6.19 rate at shot i:   r_i = FR · (0.25 + 0.75 · min(1, s_i / 3.5))     (s_i since the cast; FR from E-6.2)
       interval after shot i = 1 / r_i ; infinite ammo; no reload
       burst index     b_pm(i) = floor(i / 2) + 1
       damage factor   M_pm(i) = 1 + 1.5 · min(b_pm, 20) / 20     (member of G, `04`)
```

Source: `W:Peacemaker` L24-35 ("fires in bursts of 2 shots", "+7.5 % per burst ... up to +150 %", "The first burst
receives ... +7.5 %", fire rate "ramping up from 25 % to 100 % over 3.5 seconds when firing", "multiplied against
other modifiers to fire rate", resets after 2 s without firing). The fire-rate ramp is applied here only (FR from E-6.2
excludes it, 5.1). Linear-in-time ramp and the pairing of shots into bursts are UNVERIFIED (OQ-615). Base damage 50 and
the Strength-scaled innate bonus are `01`/`04`. "Peacemaker targets the enemy's torso" (`W:Peacemaker` L84): T-03 does
not apply to it (body hit always; rule owned by `02`).

---

## 8. Distance: falloff and range

### 8.1 Falloff curve

```text
E-6.20 Φ(d) = 1                                    d ≤ d_s
            = 1 − r_f · (d − d_s) / (d_e − d_s)    d_s < d < d_e
            = 1 − r_f                              d > d_s and d ≥ d_e
       attacks without Falloff: Φ = 1
       falloff unknown: Reduction absent, or Reduction = 0 on a non-AoE attack with EndRange > StartRange:
         Φ = 1 at every distance; the outputs flag it "falloff unknown" when T-27 > d_s. Φ_v of E-6.21 needs no
         Reduction and still uses StartRange and EndRange
       non-AoE attacks: d = distance (T-27, default 0); d_s, d_e × (1 + ΣPS) (projectile-speed bonuses)
       AoE attacks: d = d_aoe; d_e × (1 + ΣRadius) × k_cmp
         k_cmp = 0.2 while Primary Compression is active (aiming, 5.9) and reduces the radius of this attack
                 (`04` §3.1), else 1
```

Sources: `W:Damage_Falloff` L4-22 (200 damage, 10-30 m, 80 % → 120 at 20 m; minimum from 75 % Bronco to 6.25 %
Redeemer, L7), snipers 400-600 m to 50 % (`W:Damage_Falloff` L8; data, e.g. `D:Rubico`), projectile speed modifies
falloff ranges of weapons with falloff and leaves hitscan weapons without falloff and beam range untouched (L27-31),
AoE falloff "can only be increased by mods that increase the explosion radius" (L33-34; `W:Area_of_Effect` L18), data
semantics `DS:wiki` §3. ΣPS and ΣRadius are summed over the `04` catalogue entries of those kinds (Symbols added). The
proportional scaling of both distances by projectile speed is UNVERIFIED (OQ-609). Since U27.2.2 radial reductions are
per weapon (data) (`W:Area_of_Effect` L370-374). When d_e ≤ d_s the middle line is empty; nothing is divided by zero.

**Falloff unknown** (AC-163). At the pinned revisions (4.1) four attacks have ranges but no `Reduction`: the space
records of Corvas "Charged Shot", Grattler and Kuva Grattler "Projectile Impact" and Kuva Ayanga "Grenade Impact". On
non-AoE attacks a `Reduction` of 0 with a real range is a placeholder: Vondar "Primary" (20 to 30 m), Sweeper (200 to
300 m), Sweeper Prime (20 to 30 m) and Mutalist Quanta "Infested Orb" (0 to 2 m, a radius). The zeros of the kitgun
Sporelacer in `Module:Weapons/data/modular` are superseded by the parts data (0.922 primary, 0.90 secondary). On AoE
attacks 0 is a value like any other. That such an attack has no falloff is a default for missing data (UNVERIFIED,
OQ-637). It concerns Φ only: the progenitor bonus of Kuva Grattler and Kuva Ayanga falls off over their data range
whatever the `Reduction` is (8.3).

**Page against module on Incarnon forms** (AC-180). Two differences matter on one target; both take the page value,
flagged, because no test dates either side (test R2-T7, OQ-634):

| Attack | Page (used) | Module (alternative) | Source |
|---|---|---|---|
| Furis, Mk1-Furis "Incarnon Form" | falloff "from 100% to 80% from 10m to 16m": r_f 0.20 | r_f 0.48 (Furis), 0.2167 (Mk1-Furis) | `W:Furis_Incarnon_Genesis` §Evolutions (rev 2814461) |
| Despair "Incarnon Form Radial Attack" | 150 Heat, 4.9 m | 160 Heat, 4 m | `W:Despair_Incarnon_Genesis` §Evolutions (rev 2814459) |

At 16 m the Furis form deals 80 %, not 52 % (TV-06-56). Gammacor's blast keeps the module value (660, Synoid 800),
because the page's own patch list agrees with it, and Praedos follows its own page. The other differences go to the
data report (table 4.2 of the round-two Incarnon catalogue).

**Primary Compression** (AC-183). The arcane multiplies the radius by 0.2 (`W:Primary_Compression` §Effect, rev
2838583). That the end of the radial falloff shrinks with the radius is our reading (UNVERIFIED, flagged, no control;
OQ-633). It does nothing while the explosion is centred on the target (8.2). Half a metre away the explosion of
Stahlta's alternate fire (7.2 m, r_f 0.7) keeps 75.7 % instead of 95.1 % (TV-06-56).

### 8.2 The single-target AoE distance

The target is the directly hit enemy, so every AoE child produced by a hit on it has `d_aoe = 0` and Φ = 1 (Decision,
from overview CD-11 single target). Radial reduction values matter only for the multi-target mode of overview 1.3;
they are kept in data. For the same reason the smaller falloff range under Primary Compression (k_cmp, 8.1) changes
nothing here. Standalone AoE firing attacks (Balefire Charger, Glory, Neutralizer Cryo Grenade, Stug "Blob Embed",
Talons, Propa Scaffold) also use d_aoe = 0.

**Arming distance** (AC-182). The explosion of some projectiles needs a minimum flight:

```text
E-6.33 arming_distance d_arm (record data, 4.3): Acceltra, Acceltra Prime 7 m; every other attack 0
       the explosion children of the attack exist  if T-27 = 0 or T-27 ≥ d_arm
       they do not exist                           if 0 < T-27 < d_arm;  the direct hit stays
       T-27 = 0 means "no distance given" for this rule; projectile speed does not change d_arm
```

Sources: rockets "have a minimum arming distance of 7 meters, meaning that they will not explode if they make contact
with objects or enemies within that range"; "Arming distance is unaffected by Projectile Speed" (`W:Acceltra` §Notes,
rev 2774017; `W:Acceltra_Prime` §Notes, rev 2789297). Akarius has none (its patch note removed it, R2-CS-04). Field
BP-16 (`burst_or_direct`) shows the outcome: `direct_only` when 0 < T-27 < 7 m, else `both`; a user can set it for a
point-blank shot. The child count that reads this rule is E-6.24 (9.2).

### 8.3 Effective falloff factor with progenitor and Incarnon flat

```text
E-6.21 Φ_v(d)  = 1 (d ≤ d_s);  1 − (d − d_s)/(d_e − d_s) (d_s < d < d_e);  0 (d ≥ d_e);  1 if no Falloff
       Φ_eff(d) = ( Σ_t B0_t · m_str · Φ(d)  +  Σ_t V_t · Φ_v(d)  +  X ) / B'          (B' as E-1)
       Φ_eff enters G_F (ST-4) as the "range falloff" factor; the composition q_t is unchanged
```

Sources: progenitor "uses the weapon's falloff range but always scales linearly from 100 % to 0 %, regardless of what
the weapon's falloff damage scaling is" (Kuva/Tenet/Coda rendered pages, `F:core` §3.2); "Incarnon Genesis Base Damage
increases from evolutions ignore damage falloff" (`W:Damage_Falloff` L92, listed under Bugs); additive CO ignores falloff
(`W:Damage_Falloff` L91; it follows from G_F, overview E-11). Decision, UNVERIFIED (OQ-609): falloff is applied as one
scalar on the total (the three components keep the composition of distance 0); the alternative (per-component
falloff before composition) changes q_t with distance and has no source. Progenitor falloff on a weapon without a data
falloff range: none (Decision).

### 8.4 Range limits

Hitscan attacks (`Hit-Scan`, HELD) deal no damage when d exceeds `Range` (data; hitscan default 300 m, snipers 1000 m,
beams their beam length): `W:Damage_Falloff` L25 (U22), `M:Weapons.lua` L360-363. Projectile attacks have no limit
here; a data `Range` on a `Projectile` attack is ignored (EC-06-82). Beam-length bonuses (Sinister Reach) extend HELD ranges per the `04` catalogue. A shot out of range is still
scheduled and spends ammo but produces no damage instance (Decision).

### 8.5 Hit time

```text
E-6.22 h_i = s_i + d / v_proj    for ShotType Projectile with ShotSpeed v_proj > 0 and d > 0
       h_i = s_i                 otherwise (hitscan, beams, d = 0)
       v_proj = ShotSpeed · (1 + ΣPS)
```

Decision, UNVERIFIED (OQ-618): straight flight at constant speed (no gravity, no acceleration); no source gives
flight-time rules. With the default d = 0 every hit is at its fire time.

---

## 9. Parent and child attacks

### 9.1 Resolving links

```text
E-6.23 parent(a) = the hand-authored override                                       if one exists (table below)
                 = attack with AttackIndex = a.AttackParentIndex                     if the field exists
                 = nearest earlier attack b with b.ShotType ≠ AoE                   if a.ShotType = AoE, a has no
                   AmmoCost and such a b exists (child; flagged in the data-build report)
                 = none (a is a firing attack)                                       otherwise, including an AoE
                   attack with no earlier non-AoE attack (Glory, Balefire Charger, Talons, Propa Scaffold, Stug
                   "Blob Embed")
       data-build check: every child whose name does not start with its parent's name stem (the parent name
       without "Impact", "Shot", "Projectile", "Attack"), and every non-AoE attack without AmmoCost or
       AttackParentIndex after the first attack, is listed for review
```

Sources: `AttackParentIndex` links an explosion to its impact and is "used inconsistently" (`DS:wiki` §3, §11; Ack &
Brunt vs Nikana Prime). Checked on the cached data: Opticor "Charged Shot AoE", Braton/Burston "Incarnon Form AoE"/"Radial
Attack", Zylok "Incarnon Form Radial Attack", Javlok and Morgha explosions, Zarr "Cannon Mode Cluster Bomb Explosion"
carry no `AttackParentIndex`; the third rule links them to the preceding direct attack. A fallback to the "nearest
earlier AoE with AmmoCost" was considered and rejected: it would make Balefire Charger "Charged Shot" a child of
"Uncharged Shot". Bubonico "Radial Attack" has both a parent and an `AmmoCost` (3); the parent link wins and the
child's `AmmoCost` is ignored (Decision).

Hand-authored parent overrides (each checked on the cached data, `D:<weapon>`):

| Weapon: child | Data | Parent (override) | Reason |
|---|---|---|---|
| Komorex: "3.5x Zoom Radial Attack" | no `ShotType`, no parent | "Normal Attack"; exists only at the 3.5× zoom level (5.1, `04` D-406) | zoom-only explosion (`W:Sniper_Rifle` L74-80) |
| Phantasma, Phantasma Prime: "Cluster Bombs Impact" | Projectile, no parent | "Plasma Bomb Impact" | bomblets from the plasma bomb |
| Kuva Bramma: "Cluster Bomb Contact" | Projectile, no parent | "Charged Shot" | "split into 3 smaller bomblets" (`W:Kuva_Bramma` L8) |
| Kulstar: "Cluster Bombs" | Projectile, no parent | "Rocket Impact" | cluster bomblets of the rocket |
| Zarr, Kuva Zarr: "Cannon Mode Cluster Bomb Contact" | Projectile, no parent | "Cannon Mode Projectile" | cluster bomblets of the cannonball |
| Zymos: "Homing Spore Contact" | Projectile, no parent | "Headshot Explosion" (headshot-only, 9.2) | spores scatter from the headshot explosion (`W:Zymos` L13) |
| Paracyst: "Infested Harpoon Contact" | no `ShotType`, `EffectDuration` 5 | "Infested Harpoon"; lingering (9.4) | harpoon DoT "lingers for 4 seconds, dealing 5 ticks" (`W:Paracyst` L36) |
| Battacor: "Secondary Fire AoE" | parent 1 ("Normal Attack") | "Secondary Fire" | the alt-fire beam explodes on impact (`W:Battacor` L10, L29) |
| Onos: "Incarnon Form Charge Radial Attack" | parent 2 ("Incarnon Form Held Damage") | "Incarnon Form Charge Attack" | name |
| Stug: "Blob Explosion" | AoE, no parent, `ExplosionDelay` 1.5 | "Blob Embed" | the embedded blob explodes |
| Stug: "Incarnon Form Blob Explosion", "Incarnon Form Bounce Explosion" | AoE, no parent | "Incarnon Form Blob Embed" | as above |
| Quanta, Quanta Vandal, Tenet Quanta: "Cube (shot by player)" | no `ShotType`, no parent | not scheduled (flagged unsupported) | Decision: the data give no timing for the cube and its mechanics are not researched (UNVERIFIED) |

Each child is a separate attack with its own base damage, crit, status and falloff (`F:weapon` §10.1; overview 2.3,
CD-12). Child attacks are never scheduled on their own; their hits are generated by their parent's shots.

### 9.2 Children per parent shot

```text
E-6.24 n_child(a) = n_inst(parent(a)) · f(a)          child damage instances per shot of the firing attack
       n_inst(firing attack) = 1                       parent ShotType Hit-Scan or HELD (hitscan explosions, beam
                                                       AoE: not multiplied by multishot)
                             = p_i                     parent ShotType Projectile (one per parent projectile)
       n_inst(child) = n_child(child)                  (grandchildren hang off every instance of their parent)
       f(a) = m_a   if the child's data Multishot m_a > 1 and no child between a and the firing attack has applied
                    its own data Multishot (the cluster split, applied once per chain)
            = 1     otherwise (multishot bonuses never scale f)
       headshot-only children (child_needs_head, hand table): n_child = 0 unless the parent instance hits a part with
         the headshot flag (T-03 = head, or `part(<name>)` of such a part; `05` §4.3) and, for Zymos, the target can be
         stunned: `05` field `cc_immune` false and no overguard (`og_present` false in the view or pass, `03` E-3.2)
       every child instance is one damage instance: `02` applies no multishot to a child (`ms_applies` = false,
         MS0 := 1), since its count is already n_child
       T-41 hit fraction f_a (overview 6.1, per attack): each damage instance of attack a hits with probability f_a
         (EV: instance counts × f_a; MC: one draw per instance); the counts above are not thinned by the parent's
         fraction, except that headshot-only children exist only for parent instances that hit (Decision, UNVERIFIED)
```

Worked counts (TV-06-27): Kuva Bramma arrow → 1 "Radial Attack", 3 "Cluster Bomb Contact" (m = 3, first in chain),
3 "Cluster Bomb Explosion" (m = 3 but the chain already split: 1 per contact); Phantasma "Plasma Bomb Impact" → 5
"Cluster Bombs Impact" → 5 "Cluster Bombs Explosion" (m = 1); Kulstar rocket → 3 bombs → 3 explosions; Zarr cannonball →
6 contacts → 6 explosions; Kuva Zarr 3 → 3; Zymos headshot → 1 "Headshot Explosion" → 6 spore contacts → 6 spore
explosions. Each count is multiplied by p_i of a projectile firing attack.

Sources: hitscan explosions are not multiplied by multishot (Opticor bug note, Trumna, and the CO table's "AoE does not
scale off multishot" for Ambassador alt, Braton/Burston Incarnon, Ferrox, Tenet Ferrox, Glaxion Vandal, Opticor Vandal:
`F:weapon` §10.1); beam AoE unaffected by multishot (`W:Multishot` §Continuous Weapons via `F:weapon` §4.2); launchers
create a rocket per multishot ("difficult to see additional rockets generated by Multishot", `W:Ogris`) with an explosion
each (implied, UNVERIFIED); Nightwatch Napalm "Each additional rocket spawned by Multishot will spawn an overlapping copy
of the blaze" (`W:Nightwatch_Napalm`, cached 2026-11-23). Cluster counts: "split into 3 smaller bomblets ... which
explode in a 3.5 meter radius" (`W:Kuva_Bramma` L8: 3 explosions, not 9); the data carry the split count on the
contact and, inconsistently, either the same count (Kuva Bramma, Kuva Zarr, Zarr, Zymos: 3/3, 3/3, 6/6, 6/6) or 1
(Phantasma 5/1, Kulstar 3/1) on the explosion (`D:<weapon>`, checked); the once-per-chain rule gives the page's count in
both conventions. Zymos: "Headshots stun targets for 1.1 second ... before exploding for 953 Toxin damage ... then
scattering 6 spores" (`W:Zymos` L13), "if an enemy cannot be 'stunned' (Demolisher, enemies with Overguard) then the
spores will never spawn" (L33); the data "Headshot Explosion" (`ExplosionDelay` 1.1) carries no headshot condition.
Headshot-only children (hand table): Zymos "Headshot Explosion" and, through it, "Homing Spore Contact" and "Homing Spore
Explosion"; Vectis, Vectis Prime "Incarnon Form Headshot AoE" (name; `D:Vectis`). The cluster rule and the headshot gate
are Decisions (UNVERIFIED, OQ-610, OQ-625). In EV, `p_i` enters linearly (E[p] = MS) and a headshot-only child is
counted with the T-03 setting; in MC each parent projectile spawns its children.

### 9.3 Child timing

`h_child = h_parent + ExplosionDelay` (or `EmbedDelay`), data, default 0 (Lenz bubble 1.3 s, Gorgon Incarnon 1.1 s,
Multron 1.5 s, Stug blobs 1.5 s; list from the cached data). The child counts for `dps_window` only if `h_child ≤
t_win`. Status timing CD-04 applies to the child as a separate instance at its own time.

### 9.4 Lingering effects

Children with `EffectDuration` D_e > 0 (Torid/Pox poison clouds, Mutalist Cernos toxin cloud, Tysis/Stinger DoT,
Cryotra field, Ferrox attraction field, Paracyst harpoon contact) and the Nightwatch Napalm blaze:

```text
E-6.25 ticks at h_spawn + m / FR_child,  m = 0 .. ceil(D_e · FR_child) − 1     (first tick immediate)
       FR_child = data FireRate of the child; FireRate 0 or absent (Tysis, Coda Tysis "Corrosive DoT") → 1 tick/s
       each spawned effect ticks independently on the single target
       Nightwatch Napalm (Ogris, Kuva Ogris; mod on the explosion attack): FR_child = 1, D_e = mod rank duration
       (6 s at max rank): 6 ticks at h, h+1, ..., h+5 per rocket; tick damage and its 3 s Heat procs: `03`
```

Source for Napalm: `W:Nightwatch_Napalm` (cached 2026-11-23): "It ticks 6 times, once per second, with the first tick
occurring immediately", "does not suffer from falloff", "cannot deal critical hits", fixed 68 % Heat chance lasting
3 s, base 150 Heat per tick. Generic lingering effects: first-tick timing, tick rate = data `FireRate` of the child, the
1 tick/s fallback for `FireRate` 0 (Tysis: 2 ticks over `EffectDuration` 2) and independent stacking on one target are
UNVERIFIED (OQ-611). Paracyst agrees with the rule: data D_e 5, FireRate 1 → 5 ticks, page "lingers for 4 seconds,
dealing 5 ticks" (`W:Paracyst` L36; ticks at 0 ... 4 s). Attacks whose `ShotType` is `DoT` without
`EffectDuration`, and Alternox/Simulor singularity attacks, are not scheduled (flagged as unsupported) (Decision).

### 9.5 Reload-triggered attacks

Attacks listed as reload-triggered (Catabolyst and Coda Catabolyst "Partial Reload ..." and "Reload From Empty ...",
`D:Catabolyst`) fire one instance at each reload start of the weapon's primary attack schedule: "Reload From Empty" when
the reload is `from_empty`, "Partial Reload" otherwise; their children follow 9.2-9.3. Under continuous fire every
reload is from empty. Synth Charge applies to the reload grenade (`W:Synth_Charge` L35). Discrepancy D-605. Steady
rate: one instance per magazine cycle of the primary attack, so EFR = 1/T_cyc(primary) and ρ = 1;
`dps_burst` = `dps_sustained` for these attacks (Decision, 10.2).

### 9.6 Radial headshot rule

Every damage instance of an AoE attack (child or standalone) has `aoe_radial = true`: T-03 does not apply and E-7 takes
its radial branch, `Part = P_body·(1 − ΣBP)·M_son` with the body part's P and h (overview E-7, `02` E-2.10: the body
part of `05` §4.3, no ΣWP, ΣHS or M_hsu, a weak spot only from a spot on the body part or a torso spot per T-32); the
instance cannot trigger headshot or weak-point conditions and does not count for the sniper combo. The parent
projectile keeps its own body-part rules.

Sources: U32 "Radial damage no longer gains extra headshot damage or triggers headshot conditions ... Explosive
projectiles themselves can still land headshots" (`W:Area_of_Effect` L345-347, L20-21); "AoE damage also cannot
headshot" (`W:Damage/Calculation` L437); body values on radial hits ("AOE weapons will not benefit from the 3x headshot
multiplier ... Body hits with AOE weapons will still benefit from the 2x body part multiplier and 2x critical damage
bonus", `W:Eidolon_Teralyst` L77, via `05` §4.3). Owner of E-7: `02`.

Exception (Decision, UNVERIFIED, OQ-625): the Zymos "Headshot Explosion" "will almost always be affected by headshot
and headcrit bonuses, receiving double damage in addition to double critical multiplier" (`W:Zymos` L34). It carries
`02`'s attack flag `radial_parent_part` (`02` §4.10, E-2.10; set on this attack only, not on its spore children):
`02` evaluates it on its parent instance's part record (P, h, `tier_add`, `crit_disabled`, `status_ok` of the part the
parent projectile hit, which is a head part because the child exists only after a headshot, 9.2), and it stays radial
for every other purpose: `aoe_radial = true`, no ΣWP, ΣHS, M_hsu or other headshot and weak-point bonuses, no headshot
or weak-point triggers, no sniper-combo count, ΣBP and spots as for any radial instance. Other headshot-only children
(Vectis "Incarnon Form Headshot AoE") follow the general rule.

---

## 10. Steady-state quantities: EFR, shots per magazine, duty

`dps_burst` and `dps_sustained` (overview 4.1) need per-attack rates without walking a window.

### 10.1 Effective fire rate (burst rate)

```text
E-6.26 EFR = FR_trig                                   AUTO, SEMI, HELD; SPOOL at full rate (rising curves; Kohm
                                                        family: E-6.18 at full spool)
           = 2 · FR_trig                                DUPLEX (two shots per sequence, 4.2)
           = BC / (1/FR + (BC − 1) · BD)                BURST (MAG_BURST: BC = N_mag, `W:Damage/Calculation` L499)
           = 1 / (CT + 1/FR)                            CHARGE; Incarnon bow forms (6.6)
           = 1 / CT                                     CHARGE attacks of a weapon with CalcIgnoresFireRate (Lanka)
           = 1 / (CT + T_rel)                           bows (4.3 bow test) and exalted bows (11.3), not in Incarnon
                                                        form: the nock is part of the cycle. With ammo efficiency
                                                        several shots share a nock: EFR = N_mag / T_cyc of the walk
           = N_mag / T_form                             Incarnon forms without a constant rate: Phenmor (falling
                                                        curve, BP-22) and both attacks of the Onos (E-6.34); N_mag =
                                                        shots or ticks of the attack in one form
           = 1 / T_ret                                  returning projectiles (6.4)
           = FR_trig of the group (volleys per second)  volley groups (6.8); per member the same rate
           = 1 / T_cyc(primary attack)                  reload-triggered attacks (9.5)
           = Peacemaker: FR (full ramp)
       gauge-gated attacks (6.7): no EFR (steady metrics not produced)
```

Sources: `W:Damage/Calculation` L444-499, `W:Fire_Rate` L31-52, L172-187. Bows are the only magazine class whose EFR
contains the reload, as on the wiki; for every other class EFR is the in-magazine rate and the reload enters through
ρ. The returning-projectile, volley, reload-triggered and gauge-gated rows follow from 6.4-6.8 and 9.5 (Decisions).
Lanka: "does not have a delay between charged shots" (`W:Fire_Rate` §Fire Rate and Charge Time, rev 2839208); with the
data `FireRate` of 1 the general charge formula would give half its rate (AC-24, TV-06-22). Phenmor's and the Onos' forms
have no steady rate, so the mean over one form is used (Decision); for Phenmor 408 / 49.526461 = 8.238021 shots per
second, not 13.33 (TV-06-53).

### 10.2 Shots per magazine and cycle time

```text
E-6.27 N_mag = mean number of shots per magazine of the walked schedule E-6.11, always   (∞ for c = 0)
       shortcut: N_mag = Mag / c when that is a whole number (constant c); a walk gives the same
       Kohm family: the walked steady magazine (the cost changes with the spool step, E-6.18)
       Incarnon forms: the shots of the walked form; the form is the cycle, T_cyc = T_form
E-6.28 T_cyc = long-run mean of (reload_end − first cycle start of the magazine), from the schedule E-6.11
       closed forms (every magazine fires the same number N of shots, constant rate r; [no delay] = no reload lead):
         AUTO/SEMI/HELD: T_cyc = N/r + max(T_rel − [no delay]/r, 0)
         DUPLEX:         T_cyc = ceil(N/2)/FR_trig + max(T_rel − [no delay]/FR_trig, 0)
         CHARGE:         T_cyc = N·(CT + 1/FR) + max(T_rel − [no delay]/FR, 0);  Lanka N·CT + T_rel;
                         bows N·CT + (N − 1)/FR + T_rel
         BURST:          T_cyc = floor(N/BC)·P + [rem > 0]·((rem − 1)·BD + 1/FR) + T_rel,  P = (BC − 1)·BD + 1/FR,
                         rem = N − BC·floor(N/BC)
         MAG_BURST:      T_cyc = (N − 1)·BD + δ_rel + T_rel   (δ_rel = BurstReloadDelay if present, else 1/FR; no
                         1/FR gap inside the cycle, since the burst is the whole magazine)
         whole-magazine: T_cyc = CT + 1/FR + T_rel, N_mag = 1
       T_mag = T_cyc − T_rel
       class-specific steady states:
         SPOOL (with the Kohm family): no closed form; T_cyc is the cycle of the steady walked magazine of E-6.11
           (spool from k = 0 after each reload, E-6.17), magazine 1 when every magazine is identical, else the
           E-6.28 simulation below (overview 4.1 `dps_sustained`; TV-06-06, TV-06-45)
         Kohm family: dps_burst at full spool (n = P_max, c = max(1, P_max/3)·(1 − AE), EFR at the full rate);
           dps_sustained from the steady walked magazine (N_mag of E-6.27, its T_cyc, η_pel of 10.4); the shown
           attack is the one spooling attack (7.4)
         reload-triggered attacks: N_mag = 1 instance per primary cycle; T_cyc = T_cyc(primary); ρ = 1
         volley groups: N_mag = volleys of the walk with c = Σ member costs; T_cyc as AUTO/SEMI with that N
         returning projectiles: N_mag = 1, T_cyc = T_ret, ρ = 1
         gauge-gated attacks: none (6.7)
```

**Why not Mag / c** (AC-171). A shot is fired whole (6.2), so a cost that does not divide the magazine leaves rounds over
that never become a shot. Stahlta's alternate fire with Primary Compression costs 13.664 of 40 rounds: the quotient says
2.93 shots, the magazine gives 2, and the quotient over the walked T_cyc would give a shooting share of 1.194, that is
more damage per second with reloads than without. `W:Damage/Calculation` §Number of Shots Per Magazine (rev 2839192)
prints the quotient; it is an average, and `W:Ammo` says that the real count is the floor or the ceiling of it.

With ammo debt the number of shots alternates between floor and ceil of Mag / c (`W:Ammo` L217-220); the engine MUST then
compute N_mag and T_cyc from the schedule by running E-6.11 (with H = ∞) until the post-reload ammo repeats within 1e-9
or 10,000 magazines have been simulated, and average shots and time over the simulated magazines. For c ≤ 1 with a
magazine or per-shell reload the debt is carried on, so the mean comes out as Mag / c (Vectis 4/3, TV-06-05); a battery
pays its debt while it recharges and fires the ceiling every time (Basmu 33, TV-06-20). For MAG_BURST, E-6.29 gives
ρ = N/(EFR·T_cyc), so `dps_sustained` = N × (damage per shot) / T_cyc whatever EFR is (Pandero alt: TV-06-17).

### 10.3 Duty

```text
E-6.29 ρ = (shots per second over full magazine cycles) / EFR = N_mag / (EFR · T_cyc)
       ρ = 1 for: infinite-ammo attacks, Incarnon form attacks (one activation, no reload; T-39 off, 6.6), bows (not
       in Incarnon form), Epitaph, Peacemaker, returning projectiles, reload-triggered attacks
       SPOOL and Kohm family: N_mag and T_cyc of the steady walked magazine, EFR at the full rate (10.2)
       check: 0 < ρ ≤ 1 + 1e-9 for every attack with steady metrics
```

**The check** (AC-171). ρ is a share of time, and direct damage per second with reloads cannot exceed that without. A
value above 1 means that N_mag, T_cyc and EFR do not come from the same schedule: the engine MUST report it as an error
and never clamp it. With N_mag from the walk and the fire-rate cap of 6.2 it holds for every magazine-fed attack of the
three gun modules (AUTO, BURST, MAG_BURST, DUPLEX and CHARGE, with several values of fire rate, magazine, ammo
efficiency and reload speed); the same test with Mag / c breaks it.

For constant-rate attacks with a reload delay, E-6.29 reduces to the overview's `T_mag / (T_mag + T_rel)`; for Vectis
it reduces to `N / (N − 1 + max(1, FR·T_rel))` (`W:Damage/Calculation` L539-545, which has no cap; 6.2). Spool weapons
(overview 4.1 `dps_sustained`, adopted from OQ-620): EFR keeps the full rate (it is the `dps_burst` rate, "spool full",
overview 4.2), while N_mag and T_cyc come from the walked steady magazine with its spool-up, so ρ = N_mag / (EFR·T_cyc)
carries the spool-up loss of every magazine (Gorgon: 0.590903 instead of 0.631579 at full rate, TV-06-06). The spool
reset at reload is UNVERIFIED (OQ-603). Battery: T_rel is δ_rech' plus the regeneration time; the unavoidable 1/FR lead
before the recharge is the last interval inside T_mag (TV-06-10). T-39 on: Incarnon form attacks use the ρ of 6.6
instead of 1. BP-27 = `full_cycle` replaces `dps_sustained` of a form by the cycle figure of E-6.35.

### 10.4 Steady means of time-dependent multipliers

Overview 4.1 and 4.2 bind the steady metrics: `dps_burst` with "beam ramp full, spool full", `dps_sustained` with the
per-magazine spool-up (10.3) and the steady-magazine beam-ramp mean η_rmp, both with combo and conditional stacks at
their steady values and the sniper combo at the window mean of E-6.16a (adopted from OQ-620). For each schedule-driven
factor the steady value is:

| Factor | `dps_burst` | `dps_sustained` |
|---|---|---|
| beam ramp | 1 (overview 4.2) | η_rmp = mean of L (E-6.15) over the ticks of a steady magazine: magazine 2 onward (magazine 1 starts from the fresh ramp), the mean over the magazines simulated by E-6.28 when they differ (TV-06-07) |
| Onos form M_ons (E-6.32) | mean over the ticks of one form (1.735 unmodded, E-6.34): the ramp starts again after every charged shot, so it has no "full" state | same |
| spool rate | full rate (EFR, 10.1); Phenmor's falling curve: the mean rate of one form (10.1) | through ρ (10.3); Phenmor: same as burst, ρ = 1 |
| Kohm pellets η_pel | 1 (n = P_max) | mean of n_k / P_max over the shots of the steady walked magazine (TV-06-45) |
| first/last-shot η_1st | `1 + b_first · (first shots per magazine)/N_mag` (and `1 + b_last · (last shots per magazine)/N_mag` for last) | same |
| sniper combo η_snp | pellet-weighted mean of M̄_snp,i (E-6.16a) over the shots of the window schedule [0, t_win] | same |
| Peacemaker M_pm | 2.5 | 2.5 |

What the sustained means scale (Decision, UNVERIFIED as a metric choice, overview 4.1):

- η_rmp multiplies every damage quantity that carries the beam's `G` factor: the direct tick damage, the seed part of
  each DoT proc created by those ticks (overview E-13; the "+1" is not scaled), extra hits and the AoE child of the
  held attack (OQ-616). It does not scale proc rates λ_s (the ramp scales damage, not status chance).
- η_pel multiplies every per-pellet quantity of a shot (direct damage, extra hits, procs from flat status-chance
  additions and per-pellet forced procs) except the procs from the listed status chance, which `02` divides by n_k
  (E-6.18) so that their expected number per shot does not depend on the spool step; the damage of one proc is not
  scaled (a pellet's seed is the same at every step).

b_first and b_last are the bonus values of `04` (Primed Chamber, Charged Chamber, Synth Charge). The first/last mean
follows `F:weapon` §16 (`1 + b/N`; Vectis gets the bonus on every shot, `W:Primed_Chamber` L44); the overview does not
fix it (Decision). The sniper combo has no steady value (the counter grows without bound under continuous hits), so
the window mean is used (overview 4.2; UNVERIFIED as a metric choice; T-12 replaces it).

---

## 11. Weapon families

### 11.1 Kitguns

```text
E-6.30 chamber c, grip g, loader l (Module:Modular/data KitgunPrimary or KitgunSecondary by grip slot):
       base damage   = c.Damage[g]                (per-type map; grips are a vector offset, U28.0.5)
       FR0           = c.FireRate[g]
       CT0           = c.ChargeTime[g]            (Tombfinger primary)
       Range         = c.Range[g]                 (Gaze, Vermisplicer: the grip sets beam range, not fire rate)
       CC0, CDM0, SC0 = c.X + l.X                 (additive offsets)
       Mag0          = c.Magazine[l.Magazine]     (tier name)
       R0            = l.Reload
       trigger, AmmoCost, Multishot, ShotType, Falloff, ForcedProcs = chamber values (per slot)
       Pax Charge (arcane, `04`): reload_style := regenerate with δ0 = R0 (rate from the `04` catalogue)
       the chamber records' Magazine = 0 is a placeholder replaced by Mag0 above; E-6.7's Magazine = 0
       infinite-ammo test applies to the assembled weapon only
```

Sources: `F:weapon` §11 (assembly pattern, Catchmoon + Arcroid CC 0.21 + 0.03 = 0.24 checked against the expanded
table), `DS:wiki` §3 (parts structure, 0 mismatches for damage and fire rate over 1200 combos), `W:Kitgun` L26 (beam
grips set range), L144 (Pax Charge: "the base recharge delay is equal to base reload speed"), U28.0.5 grip vector note.
Historical per-chamber loader exceptions (Thunderdrum on Catchmoon, `F:weapon` §11) are absent from current parts data;
the additive model is used (UNVERIFIED, OQ-617). The parts data hold one attack per chamber; whether Sporelacer and
Tombfinger should be split into a direct attack and a radial child is unknown (D-604, OQ-617). Secondary semi kitguns
can equip Cannonade since U37 (`W:Kitgun` L175; legality `09`).

### 11.2 Arch-guns

Archwing (space) and atmospheric (Gravimag) modes are separate data records ("X" and "X (Atmosphere)"); the user picks
one. Archwing entries are batteries (`ReloadStyle = Regenerate`) with falloff; atmospheric entries use a magazine and
reserve and mostly lack falloff (`F:weapon` §12, `W:Archgun`; Corvas Archwing `Regenerate` vs Corvas (Atmosphere)
`Reload = 2`, checked). All rules of sections 5-10 apply unchanged. Arcane and CO restrictions are `04`/`09`'s.

### 11.3 Exalted ranged weapons

| Weapon | Ammo model (Decision unless sourced) | Timing |
|---|---|---|
| Regulators (Peacemaker) | infinite (data `Magazine = 0`, `AmmoCost = 0`) | 7.5 |
| Balefire Charger | infinite; data `AmmoCost = 100` is energy/shield cost | CHARGE: `1/(CT + 1/FR)` (`W:Fire_Rate` general case) |
| Glory, Noctua | infinite (`Magazine = 0`) | data trigger |
| Dex Pixia, Dex Pixia Prime | battery (regenerate style via the BATTERY tag, E-6.9): Mag 60, delay 0.25 s (data; the page says 0.3 s, D-610), 50 rounds/s | AUTO; ρ ≈ 0.877 (TV-06-39) |
| Lizzie | infinite (its 275 "Backbeat ammo" is refilled by abilities, out of scope; UNVERIFIED) | HELD with ramp |
| Artemis Bow (Prime) | infinite energy (15 per shot, `W:Artemis_Bow` L24); Mag 1 nock cycle kept; a bow by the hand list of 4.3 (data Class "Exalted Weapon") | bow cycle `CT + T_rel` (UNVERIFIED) |
| Neutralizer (Cyte-09) | magazine 12, reload 2.25 (the one exalted weapon that "uses both", `W:Exalted_Weapon` L8) | SEMI |

"These weapons do not utilize ammunition and instead consume energy (with the exception of Cyte-09's Neutralize which
uses both)" (`W:Exalted_Weapon` L8). Energy is out of scope (overview 1.3), so energy costs never stop the schedule.
Dex Pixia is a second exception: "Does not use ammo pickups; ammo regenerates over time ... 0.3-second delay ...
Regenerates 50 ammo per second" (`W:Dex_Pixia` L15-17; `W:Razorwing` L38 "60 round magazine ... regenerate 50 shots per
second after a 0.3 second delay"); the data carry the battery fields (`ReloadDelay` 0.25, `ReloadRate` 50, tag
`BATTERY`) without `ReloadStyle`. Treating it as infinite would overstate its sustained DPS by about 14 %.
Artemis Bow charge speed "is affected by fire rate mods" (`W:Artemis_Bow` L29); whether the bow ×2 applies is
UNVERIFIED (OQ-613; Decision w = 2 since it takes Bow mods, `F:mods` §4). Strength scaling of exalted base damage is
`01` (E-1 `m_str`).

### 11.4 Companion (robotic) weapons

Robotic weapons use their own data records (`Weapons/data/companion`, same schema, `AmmoMax = ∞`) and the rules of
sections 5-10 unchanged: the schedule is the continuous-fire upper bound because AI target acquisition and pauses are
not documented (`F:weapon` §15, overview 1.2 "theoretical upper bound"). Charged Chamber and Primed Chamber give no
first-shot flag on robotic weapons (`W:Charged_Chamber`, `W:Primed_Chamber` L55).

---

## 12. Worked examples

1. **Braton Prime with Speed Trigger** (overview 3.8 step 2): FR = 9.58 × 1.60 = 15.328; magazine 75; T_rel = 2.15. Shots
   at i/15.328; the 75th at 4.82777 s; reload 4.89301 → 7.04301 (δ_rel = 1/15.328); ρ = 4.89301 / 7.04301 = 0.694733,
   identical to the overview. Full numbers in TV-06-01.
2. **Opticor**, +60 % fire rate: CT = 2/1.6 = 1.25 s, FR = 1.6: shots at 1.25, 3.125, 5.0, 6.875, 8.75; reload 9.375 →
   11.375; next charge ends at 12.625. EFR = 1/(1.25 + 0.625) = 0.53333, ρ = 9.375/11.375 = 0.824176 (`F:weapon` §3.2
   gives 0.824). TV-06-03.
3. **Falloff with progenitor and flat**: B0 = 100 Impact with falloff 10-30 m to 20 % (r_f = 0.8), valence 60 % (V = 60),
   Incarnon flat X = 20, d = 20 m: Φ = 0.6, Φ_v = 0.5, Φ_eff = (60 + 30 + 20)/180 = 0.611111. TV-06-11.

---

## 13. Edge cases

Every exception, weapon-specific behaviour and quirk from the findings files that touches the firing model. "Out of
scope" rows name the owner or the reason.

| ID | Rule | Source |
|---|---|---|
| EC-06-01 | Burst delay shrinks with positive ΣFR only; negative ΣFR leaves BD0 (E-6.5). | `W:Fire_Rate` L187; `F:weapon` edge 1 |
| EC-06-02 | Bow ×2 applies only to sources whose card says "(x2 for Bows)"; Arcane Acceleration is not doubled. Primary crossbows (Attica, Nagantaka, Nagantaka Prime, Zhuge, Zhuge Prime) are doubled too, but keep their real magazine; the Ballistica family (secondary) is not (5.1, TV-06-48). | `W:Arcane_Acceleration` L39; §Characteristics of `W:Attica` (rev 2825410) and the four other crossbow pages (5.1); AC-77 |
| EC-06-03 | Semi cap 10/s (Komorex ≈ 8); Duplex fires two shots (press and release, gap 0) per sequence, sequences at the capped rate (E-6.3, E-6.12; `W:Damage/Calculation` L476's per-shot reading is the old decision, D-608, TV-06-31). | `W:Fire_Rate` L8; `W:Trigger_Type` L20; `W:Komorex`; OQ-012 |
| EC-06-04 | Cannonade locks FR, CT, BD and spool curve to base, ignoring negative bonuses (zoom penalty, Critical Delay, Vile Precision); applies to every attack incl. Latron/Vectis Incarnon forms. | `W:Fire_Rate` L329-331; `W:Semi-Rifle_Cannonade` |
| EC-06-05 | FR floor 0.05/s; CT ceiling 10 × CT0. | `W:Fire_Rate` L29, L334 |
| EC-06-06 | Lanka: `CalcIgnoresFireRate = true`, so no delay between charged shots (EFR = 1/CT) and δ_rel = 0. The data `FireRate` is 1 (it was ∞ until 2026-12-08) and is used only where a number is needed (EC-06-67). | `W:Fire_Rate` §Fire Rate and Charge Time (rev 2839208); `D:Lanka` (rev 2839253); 4.1; AC-24 |
| EC-06-07 | Bows: Mag 1 fixed, cycle `CT + T_rel`, no reload delay, rifle reload mods apply. | `W:Bow` L10-12; `W:Reload` L13, L109 |
| EC-06-08 | Epitaph: no reload (draws from reserve); scheduled as an infinite-ammo state (c = 0) with displayed Mag 1; `first` on every shot, no `last`; EFR UNVERIFIED. | `W:Damage/Calculation` L546; 6.4 |
| EC-06-09 | Vectis, Vectis Prime, Exergis (data `ReloadDelay = 0`) and every Mag-1 weapon (Tonkor, Knell, Vulcax): no reload delay. | `W:Reload` L13; `W:Fire_Rate` L17; OQ-015 |
| EC-06-10 | Sniper combo counts every projectile of a shot that hits; AoE and DoT do not count; a shot that misses entirely (T-41) removes 1; not built with aiming off (5.9). | `W:Sniper_Rifle` L37-41 |
| EC-06-11 | Lanka combo duration 6 s; Harkonar Scope extends it (`04`). | `W:Sniper_Rifle` L37 |
| EC-06-12 | Lanka with 2 projectiles reaches 1.5× on the first shot (counter includes the shot). | `W:Lanka` L46 |
| EC-06-13 | Lanka and Komorex zoom bonuses are exceptions to additive zoom stacking (crit, `02`); the active zoom level is `04`'s selection (D-406); Komorex 3.5× zoom: −75 % fire rate enters ΣFR, the "3.5x Zoom Radial Attack" exists only at that level, +3 m radius irrelevant at d_aoe = 0 (TV-06-32). | `W:Sniper_Rifle` L12, L74-80 |
| EC-06-14 | Beams: one tick per 1/FR, data AmmoCost (0.5) per tick, multishot merge per CD-10 (`02`). | `W:Continuous_Weapon` L17-18 |
| EC-06-15 | Beam ramp: low value per weapon (7.1) → 1 over 0.6 s (Basmu 0.5 s), decay after 0.8 s idle over 2 s; reloads longer than 0.8 s cost ramp (E-6.15). | `W:Continuous_Weapon` L19-20 |
| EC-06-16 | Beam ramp per weapon (table in 7.1): a value printed on the weapon page is the level of the first tick (0.15 Phantasma to 0.80 Convectrix alternate fire); a beam without one starts at 0.20 and its first tick lies one interval into the ramp; Kuva Nukor follows the formula and not its printed 30 % (dated reading); Basmu ramps over 0.5 s. | 7.1; `W:Continuous_Weapon` §Characteristics (rev 2839259); rulings R-F, R-G, R-H; AC-78 |
| EC-06-17 | Beam AoE and hitscan explosions are one instance per parent shot (not multishot-scaled); launcher projectiles explode per projectile (E-6.24). | `F:weapon` §4.2, §10.1 |
| EC-06-18 | Tenet Flux Rifle is Auto (no ramp, no beam merge) despite its name; Basmu alt-fire is Held with ramp. | `F:weapon` §4.3; `D:Tenet Flux Rifle` |
| EC-06-19 | Kohm family: pellets spool 1 → P_max, per-pellet status divided by pellets (`02`), cost `max(1, n/3)` (UNVERIFIED), reload when the next shot cannot be paid. | `W:Kohm` L8-30; `W:Kohmak` L21-41 |
| EC-06-20 | Spool: fire-rate bonuses scale the curve; Kuva Grattler has no spool; Deth Machine Rifle has `Auto-Spool` but no `Spool` field (treated as Auto). | `W:Fire_Rate` L5; data |
| EC-06-21 | Secura Dual Cestra page cadence inconsistent (5 shots vs 0.6 + 4·0.08 = 0.92). | `F:weapon` §6 |
| EC-06-22 | Instant bursts (BD = 0: Quartakk, Kuva Quartakk, Quatz, Akjagara, Sepulcrum, Morgha) are BC separate shots at the same time, ordered by index (CD-04). | `F:weapon` §2; `F:status` edge 9 |
| EC-06-23 | Partial last burst: remaining shots fire as a shorter burst (Burston Prime). | `F:weapon` §2 |
| EC-06-24 | Mag Burst (Pandero, Nagantaka, Cyanex, Kuva Kraken, Tenet Detron, Corecracker; Athodai alt through the trigger override of 4.2, data `Burst` without `BurstCount`): BC = shots the magazine can pay; `BurstReloadDelay` read as the reload lead, else 1/FR (UNVERIFIED). | `W:Damage/Calculation` L499; `F:weapon` §2; `W:Athodai` L13, L46 |
| EC-06-25 | Tenet Diplos "Lock-on Mode" is `Burst` with no `BurstCount` (BC = 1 default; lock count unknown). | data; `M:Weapons.lua` L476 |
| EC-06-26 | AmmoCost per shot on burst attacks (Bubonico 3, Haalvu 1.5): per-shot reading. Settled for both Bubonicos by their pages ("3 rounds (9 rounds per burst)"); UNVERIFIED for the Haalvu. | 5.6; `W:Bubonico` §Notes (rev 2830444); AC-160 |
| EC-06-27 | Whole-magazine attacks, hand list only (Tenet Tetra "Grenade Impact" cost 80 with its own `Reload` 1.8; Tenet Plinx "Alt-Fire" cost 10 with its own battery fields, T_rel 2.5, fires only from a full magazine): one shot per magazine; damage scaling with ammo is `04`'s (Plinx × Mag on impact and explosion, `04` §3.2); no Synth Charge. Sepulcrum alt is gauge-gated, not whole-magazine (D-611). Mag-1 cost-1 attacks are ordinary (6.4). | `F:weapon` §8.2; `W:Synth_Charge` L49-60; `W:Tenet_Plinx` §Notes (rev 2805127); `W:Sepulcrum` L16; AC-75 |
| EC-06-28 | Magazine: nearest rounding (UNVERIFIED vs ceil), minimum 1, percent before flat; bows, Epitaph and Incarnon forms ignore magazine bonuses. | 5.5 |
| EC-06-29 | Ammo efficiency cap 0.75 (Hotfix 44.1.3); infinite-ammo sources separate; neither affects Incarnon forms; ammo debt carried across reloads. | `W:Ammo` L201-222 |
| EC-06-30 | Arcane Pistoleer grants infinite ammo since 44.1.3 (was ammo efficiency). | `F:addmul` §5 |
| EC-06-31 | Per-shell reload (Strun family, Corinth, Felarx, Zarr, Kuva Zarr): magazine bonuses lengthen the reload (Tactical Pump beats Ammo Stock). | `W:Reload` L45-49, L206 |
| EC-06-32 | Battery: reload speed affects only the delay, delay floor 0.5 s, empty vs non-empty delay (Basmu 2/0.2, Shedu 1/0.4, Imperator Vandal 0.25/0.15, Bubonico and Coda Bubonico 0.1/1.5), Haalvu 2 s for the whole reload from empty (UNVERIFIED whether that includes the recharge, OQ-631), Shedu delay unaffected by reload speed (U30.7), the 1/FR lead cannot be skipped, batteries cannot regenerate between shots; ammo debt is regenerated (n_regen = Mag − a_left). | `W:Reload` L6, L53-54; `W:Battery_Weapon` L1, L6, L68-69; `W:Bubonico` (rev 2830444), `W:Coda_Bubonico` (rev 2822434), `W:Haalvu` (rev 2829570) §Characteristics; E-6.9; AC-81 |
| EC-06-33 | Cycron "delay halved when the mag is not empty" (U20.4): superseded by data `ReloadDelay` only; unused under continuous fire (always empty). | `W:Battery_Weapon` L75 |
| EC-06-34 | Every reload in the schedule is a full reload; reload interruption, holster reload (Tactical Reload, Synth set, Ferrox/Javlok/Scourge 33 %/s), instant reload (Blood Forge, Charm) and speargun refill while thrown are out of scope (not continuous fire). | `W:Reload` L45, L146-170; `F:weapon` §7, §9.5 |
| EC-06-35 | Reserve ammo is unlimited (AmmoMax ignored; Kuva Bramma holds only 5 arrows); lifetime damage is not an output. | Decision; `W:Damage/Calculation` L771 |
| EC-06-36 | AoE damage uses the body part (E-7 radial branch: body P and h, no head multiplier) and triggers no headshot conditions since U32; the projectile itself can headshot; Zymos "Headshot Explosion" takes its parent's part (`radial_parent_part`, 9.6). | `W:Area_of_Effect` L20-21, L345-347; `W:Eidolon_Teralyst` L77; `W:Zymos` L34 |
| EC-06-37 | Direct hit and AoE are separate instances with separate stats; CO not on AoE except the directly hit target of hitscan explosions (`04`); Synth Charge affects AoE. | `W:Damage/Calculation` L395-409; `W:Synth_Charge` L31 |
| EC-06-38 | Some radii cannot be modded (Trumna vs Firestorm): irrelevant at d_aoe = 0. | `F:weapon` §10.1 |
| EC-06-39 | Primary Compression is a separate multiplier on projectile AoE and additive on hitscan AoE: bucket `04` §3.1; Napalm blaze ignores it. Its ammo efficiency (+5.5 % per metre of radius lost at rank 5) enters ΣAE on every attack with a radius, also where the damage bonus is 0 (Trumna pair, Shedu, Bubonico pair alternate fire, "Doesn't Work" rows, arch-guns), but not on beams (E-6.31). Whether the radial falloff shrinks with the radius is UNVERIFIED (8.1, OQ-633). | `F:addmul` §5; `W:Nightwatch_Napalm`; `W:Primary_Compression` §Notes (rev 2838583); AC-07, AC-183 |
| EC-06-40 | Range falloff: shotguns and others per data; snipers 400-600 m to 50 %; hitscan limit 300 m, snipers 1000 m, beams their range. | `W:Damage_Falloff` L8, L25, L27-31 |
| EC-06-41 | Projectile-speed bonuses scale falloff ranges of weapons with falloff; hitscan weapons without falloff and beam ranges ignore them; AoE falloff grows only with radius bonuses. | `W:Damage_Falloff` L27-31, L33-34 |
| EC-06-42 | Progenitor bonus falls off linearly 100 % → 0 % over the weapon's falloff range; Incarnon flat base damage ignores falloff (bug); additive CO ignores falloff (bug). | `F:core` §3.2; `W:Damage_Falloff` L91-92 |
| EC-06-43 | Partial charges are separate data attacks (Lanka 33 %, Opticor 40 % minimum, bows); bow quick shots share crit/status with charged shots since U25.7 (data), Epitaph does not. | `F:weapon` §3.3; `W:Bow` L83 |
| EC-06-44 | Autocharge weapons (Javlok, Stahlta/Battacor/Tenora/Tenet Plinx/Ambassador/Aeolak alt, Vadarya Prime) use data CT; Angstrum charge time scales with magazine size (hand-authored per-attack CT, UNVERIFIED). | `W:Trigger_Type` L55-59; `W:Fire_Rate` charge list |
| EC-06-45 | Phantasma charge time is not affected by mods. Its alt-fire charge "consumes a set 11 ammo per second" up to the full magazine, and "charge time is based on magazine size"; the engine evaluates the data attack (CT 1, cost 2) as is (Decision, UNVERIFIED: charge-dependent damage and cost not modelled, OQ-607). | `W:Fire_Rate` charge list; `W:Phantasma` L60-75; `W:Trigger_Type` L37 |
| EC-06-46 | Every charged shot, including the first after a reload, pays its full charge. | `W:Damage/Calculation` L483-488 |
| EC-06-47 | Primed and Charged Chamber: first shot = HUD counter Mag − 1 after the shot (AE shifts which shots qualify); stack additively (`04`); no effect on robotic weapons, Vulklok; Vectis gets it every shot; no flag in Incarnon forms (UNVERIFIED). | `W:Primed_Chamber` L34-68 |
| EC-06-48 | Synth Charge: last shot of a real magazine; equip rule base magazine ≥ 6 with Kulstar exception (`09`); still works if the magazine is reduced below 6; not on beams except the Catabolyst reload grenade, not on Incarnon forms, not on whole-magazine shots. | `W:Synth_Charge` L27-60 |
| EC-06-49 | Torid Incarnon "+3 multishot on last shot in magazine" and "on reload from empty" perks (Ready Retaliation +100 % reload speed, which shortens the reload that triggers it, 5.9): driven by the `last` flag and `from_empty` reloads (values `04`). | `F:weapon` §16; `W:Lex_Incarnon_Genesis` L78-80; `W:Torid_Incarnon_Genesis` L51-54, L80 |
| EC-06-50 | Primary Plated Round: bonus scaled by fraction reloaded; always a full reload here. | `F:weapon` §9.5 |
| EC-06-51 | Incarnon form: own magazine (IncarnonCharges, or the sibling's, or the hand table: Miter 20, Stug 120), detected also by the "Incarnon Form" name prefix; no mods, no AE, no infinite ammo, no reload, ends when empty (the rest of the window counts zero); switch animation = reload time, counted with T-39 on or in the full cycle (BP-27); exiting refills the normal magazine; magazine perks apply only to the normal form; the Onos fires beam and charged shot in one cycle from the shared 350 rounds (EC-06-98); form rules beat bow rules. | 6.6; `W:Onos` L41; `W:Miter_Incarnon_Genesis` L21; `W:Stug_Incarnon_Genesis` L22 |
| EC-06-52 | Braton "Munitions Grit", Torid and Miter "Plentiful Mayhem": multishot projectiles consume ammo from the reserve in normal form (magazine cost unchanged; reserve unlimited) and from the form magazine in Incarnon form, where the schedule uses the expected cost `c = cost0 · MS / MS0` per shot (Decision, UNVERIFIED; TV-06-38). | `W:Braton_Incarnon_Genesis` L63-72; `W:Torid_Incarnon_Genesis` L58-67; `W:Miter_Incarnon_Genesis` L55-58 |
| EC-06-53 | Cannonade on Incarnon weapons only if both modes are Semi (Latron, Vectis); Synth Charge no effect on Incarnon forms. | `F:weapon` §13 (legality `09`) |
| EC-06-54 | Exalted weapons: energy instead of ammo, except Neutralizer and Corecracker, which use both; three Strength-scaling models (`01`); Peacemaker FR and damage ramps (7.5); Artemis Bow nock cycle and charge affected by fire rate. | 11.3 |
| EC-06-55 | Arch-guns: Archwing and atmospheric records differ; Archwing guns are batteries; archguns are neither primary nor secondary for arcanes (`04`, `09`). | 11.2 |
| EC-06-56 | Kitguns: grip damage per chamber as a vector, loader CC/CD/SC additive, magazine tier per chamber, beam grips set range, Tombfinger primary grip sets CT, Pax Charge makes a battery. | 11.1 |
| EC-06-57 | Kitgun pre-expanded table is stale (missing `ChargeTime`); assemble from parts. | 4.1 |
| EC-06-58 | Robotic weapons: AI not modelled (upper bound); unlimited reserve; Burst Laser reload 0.01 s; set-mod counting `09`. | 11.4 |
| EC-06-59 | Compound triggers resolved per attack (4.2); attack fields override weapon fields (getStruct2). | 4.1-4.2 |
| EC-06-60 | Data gaps: missing `ShotType` (14 ranged attacks, among them the grenades of the Trumna pair and Cortege, Hind "Semi-Auto Mode" and Pandero Prime "Alt-Fire") or `Multishot` (13 ranged attacks, default 1) in the three gun modules at the pinned revisions (4.1). The old typos `Hitscan` (Zylok Incarnon) and `Ammocost` (Coda Bassocyst) are fixed there. | modules of 4.1, counted on 2026-12-30 |
| EC-06-61 | Active-trigger launchers (Penta, Castanas, Talons, Aegrit, Simulor) assumed detonated on impact. | 4.2 |
| EC-06-62 | Delayed explosions (ExplosionDelay, EmbedDelay) land later than their parent (9.3); lingering clouds tick per 9.4 (UNVERIFIED); Napalm blaze 6 ticks from t = 0 per rocket. | 9.3-9.4 |
| EC-06-63 | Reload-triggered attacks (Catabolyst) fire once per reload (9.5). | `W:Synth_Charge` L35 |
| EC-06-64 | Beam chains, punch-through and ricochet extra targets are multi-target (out of scope, overview 1.3); chains use no ammo. | `W:Continuous_Weapon` L27-36 (chains use no ammo: L36) |
| EC-06-65 | Spearguns: multishot does not affect the throw (`02`). Every throw is followed by a full reload, so throws cycle at the weapon's reload time, not at the attack's own `Reload`, with no 1/FR lead (UNVERIFIED except for the Javlok, OQ-626; TV-06-37). Cost: Javlok the whole magazine, and its explosion gains 20 % per round (`04` §3.2); Ferrox, both Scourges and both Afentis 1 round (the §Notes of `W:Scourge` say none, which changes nothing in the cycle); Tenet Ferrox none. The field a Ferrox leaves is a lingering child, not a held attack. | 6.4; `W:Javlok` (rev 2823944), `W:Ferrox` (rev 2813180), `W:Tenet_Ferrox` (rev 2825576) §Characteristics; `W:Multishot` §Spearguns; AC-83, AC-82 |
| EC-06-66 | Shotgun status per pellet since U27.2 (`02`); all shotguns have falloff (data); pellets all hit by default (no spread data); T-41 sets a per-attack hit fraction (E-6.24). | `F:weapon` §7; overview T-41 |
| EC-06-67 | Internal Bleeding's "fire rate < 2.5" test uses the attack's modded FR from E-6.2; bows use their hidden fire rate, not the bow cycle (`02` owns the rule). Sources disagree for Cinta: the Internal Bleeding notes give 1.5 (`F:addmul` §8), data `FireRate` 0.667 (1.0 most bows, Kuva Bramma and Nataruk 0.667 in both); the data value is supplied, flagged for `02`. | `F:addmul` §8; `D:Cinta` |
| EC-06-68 | Accessibility auto-fire option: Semi and Burst fire like automatics; it does not apply to Duplex or Charge; whether it changes the achievable rate is not stated on the page (UNVERIFIED); not modelled. | `W:Trigger_Type` L26; `F:weapon` §1.2 |
| EC-06-69 | Old pages are stale: `W:Reload` Viper example (reload 1.1 vs data 0.7), Continuous Weapon U22.13.3 "10 % over 0.8 s" (superseded by U22.14). | `F:weapon` §9.4; `W:Continuous_Weapon` L122-145 |
| EC-06-70 | Kuva Ogris/Ogris Nightwatch Napalm blaze: one per rocket, no falloff, no crit, ticks immediately and every second (9.4); damage `03`. | `W:Nightwatch_Napalm` |
| EC-06-71 | Status effect Heat 3 s on Napalm, Cold field, Toxin clouds: proc values `03`. | `03` |
| EC-06-72 | Conditional timing buffs (Arcane Acceleration on crit, Spring-Loaded Chamber on reload) follow 5.9. | 5.9 |
| EC-06-73 | Glory, Balefire Charger, Neutralizer Cryo Grenade, Talons, Propa Scaffold and Stug "Blob Embed" are standalone AoE firing attacks (no earlier non-AoE attack, E-6.23); Stug's explosions are children of the embeds (override); radial rules apply. Stug's shots at one spot stack in one blob that detonates once, at 10 stacks (form 5) or 1.5 s after the last one; multishot adds stacks, not blobs; flat base damage counts once per detonation and per embed tick (BP-06 `once`); the charged alternate fire is a hand record and does not exist with the Incarnon adapter installed. | 9.1, 9.6; E-6.36; `W:Stug` §Characteristics (rev 2817283); AC-88 |
| EC-06-74 | Dex Pixia carries battery fields without `ReloadStyle`: battery via the BATTERY tag (delay 0.25 data vs 0.3 page, D-610). Lizzie carries a 275 magazine: treated as infinite (UNVERIFIED). | 11.3; `W:Dex_Pixia` L15-17 |
| EC-06-75 | Gauge-gated attacks: one use from a full gauge, no steady DPS, flagged (6.7). Filled by kills (Trumna pair, Battacor, Higasa, Sepulcrum, Mausolon, Morgha, Cortege): further uses only from T-42. Filled by own hits or time (Noctua, Grimoire, Nunchasa, Vondar): further uses at the computed rate (BP-20). Glory and Lizzie's waves: one use, more by T-42. No magazine cost except Lizzie's waves (2) and Nunchasa (1). | 4.3, E-6.14a; AC-73 |
| EC-06-76 | Arbucep fires its six rockets as one volley; multishot raises damage instead of adding rockets, dynamic sources such as Primary Blight included (since Update 45). Vondar has the same multishot rule on its six projectiles (6.8). | `W:Arbucep` §Characteristics (rev 2817545); `W:Vondar` (rev 2838130); `W:Update_45:_Tau` (rev 2839353); AC-145, AC-90 |
| EC-06-77 | Synth Charge carry-over passives (Dual Toxocyst Frenzy, Akmagnus Prime Chamber Cascade, Fusilai last three knives, Cantare reload recall) are not modelled; `last` marks only the shot that ends the magazine. | `W:Synth_Charge` L32-38 |
| EC-06-78 | An infinite-ammo state that begins with the HUD counter at Mag − 1 gives `first` (Primed Chamber) on every shot; one active from the fresh state gives none (E-6.13). | `W:Primed_Chamber` L39-41 |
| EC-06-79 | Primed Chamber does not work on Vadarya Prime lightning strikes or on the Vulklok (bugs modelled as current behaviour). | `W:Primed_Chamber` L55-56 |
| EC-06-80 | Vulcax has a 1.0 s charge on the wiki but no `ChargeTime` in data: hand-authored CT0 1.0 (4.2). | `W:Fire_Rate` L118 |
| EC-06-81 | The 1/FR reload lead can be skipped by a timed reload press on non-battery weapons; the engine pays it unless T-40 is on (E-6.10). | `W:Reload` L6 |
| EC-06-82 | `Range` on `Projectile` attacks is ignored: the field mixes travel limits (Arca Plasmor 30 m, Ballistica Incarnon Form 80 m) with radii (Castanas "Mid-Flight Detonation" 3.6 m) (Decision, UNVERIFIED, OQ-618). | data (`D:<weapon>`, 48 attacks checked) |
| EC-06-83 | Peacemaker always targets the torso: T-03 does not apply (`02`). | `W:Peacemaker` L84 |
| EC-06-84 | Athodai alt-fire "will not function under the effects of any ammo efficiency or infinite ammo buff": with such a source active the alt-fire is evaluated with AE := 0 and no infinite state, and the build is flagged (Decision, UNVERIFIED). | `W:Athodai` L49 |
| EC-06-85 | Kuva Hek alt-fire costs 4 rounds and cannot fire with fewer than 4 (ordinary cost-4 attack, not whole-magazine); with ammo efficiency it fires while `ceil(a) ≥ c` (E-6.8; TV-06-42). | `W:Kuva_Hek` L10, L36-46 |
| EC-06-86 | Zymos headshots: stun 1.1 s, 953 Toxin explosion with headshot and headcrit bonuses, 6 homing spores; spores never spawn on targets that cannot be stunned; children gated by T-03 = head (9.2, 9.6). | `W:Zymos` L13, L33-34 |
| EC-06-87 | Cedo alt-fire glaive: no ammo, one glaive (set) in flight, return ≈ 5 s (returning projectile, 6.4; UNVERIFIED value). | `W:Cedo` L48-49, L67 |
| EC-06-88 | Quanta-family "Cube (shot by player)" and Azima "Turret Expiry" are not scheduled (flagged unsupported). | 9.1, 6.4 |
| EC-06-89 | T-22 "combine attack effects" groups of firing attacks: each firing attack keeps its own schedule (as if fired alone, no shared magazine); only the target status timeline is shared (CD-12) (Decision, OQ-628). The interface MUST say so: "Each fire mode is calculated as if fired alone." Rounds that one mode leaves over (Stahlta with Primary Compression: 12.67 of 40 after two charged shots) are not spent on the other. A mixed fire pattern would be a later feature. | overview T-22, CD-12; AC-188 |
| EC-06-90 | Larkspur and Larkspur Prime alternate fire is a charged grenade (CT 0.5) under the weapon string `Held`: CHARGE, no ramp. Lizzie's four waves are ability-triggered projectiles, not beams. | 4.2, 4.3; `W:Larkspur` (rev 2817548), `W:Lizzie` (rev 2837409) §Characteristics; AC-71 |
| EC-06-91 | Phenmor's form spools down from 100 % to 60 % over 51 shots; short bursts avoid it (BP-22). The linear shape is UNVERIFIED (OQ-630). | 7.3; `W:Phenmor` §Evolutions (rev 2823078); AC-76 |
| EC-06-92 | Onos' held beam rises from 100 % towards 250 % during the charge (the highest tick is 231.25 %) and has no ordinary beam ramp (E-6.32); the charge time of 4 s is UNVERIFIED (OQ-616). | 7.1; `W:Onos` §Evolutions (rev 2816914); WF r269; AC-79 |
| EC-06-93 | Fire modes that exist only aimed or only from the hip ignore T-38 (BP-21): no `while_aiming` buff on, for example, the automatic fire of Quatz or the burst of Pandero. | table in 5.9; AC-91 |
| EC-06-94 | Fire rate changes neither the charge time of Phantasma and Aeolak "Alt-Fire" nor the burst delay of the Burst Laser family (its Prisma and Prime variants UNVERIFIED, OQ-632); the 1/FR gap still shrinks. | 5.3, 5.4; `W:Aeolak` (rev 2813572) §Characteristics, `W:Burst_Laser` (rev 2682842) §Notes; AC-159 |
| EC-06-95 | Rockets of the Acceltra pair do not explode when they hit nearer than 7 m; at T-27 = 0 (no distance given) they do. | E-6.33; `W:Acceltra` (rev 2774017), `W:Acceltra_Prime` (rev 2789297) §Notes; AC-182 |
| EC-06-96 | Falloff ranges without a `Reduction`, or with a zero placeholder on a non-AoE attack: no falloff, flagged beyond the start range; the progenitor bonus still falls off over that range (E-6.21). | 8.1, 8.3; AC-163 |
| EC-06-97 | Shots per magazine are whole: rounds that do not pay for another shot never become one, since the reload only tops the magazine up (Stahlta with Primary Compression 2 shots, not 2.93; EFV-5 Jupiter "Buckshot" 4, not 4.33). ρ above 1 is an error, not a result. | 6.2, E-6.27, E-6.29; `W:Ammo` §Ammo Efficiency (rev 2839222), `W:Quellor` §Notes (rev 2791906); AC-171 |
| EC-06-98 | Onos form: 8 beam ticks, then the charged shot in place of the ninth; after it 7 ticks per charge. One form of 350 rounds gives 50 ticks and 6 charged shots in 28 s; a charged shot has full damage with fewer than 50 rounds left. | E-6.34; `W:Onos` §Evolutions (rev 2816914); AC-79 |
| EC-06-99 | Instant reload and ammo refund by chance (Furis, Phenmor, Lato, Strun evolution III) lower the expected cost per shot; kills count 0 in every T-02 mode until the user enters them, against the general default of 5.9; nothing of it in the Incarnon form. | E-6.37; AC-162; R2-IN-08 |
| EC-06-100 | A no-lead weapon whose reload is shorter than 1/FR (Vectis above +50 % reload speed) still keeps its fire rate (Decision, UNVERIFIED, OQ-638). | 6.2 |
| EC-06-101 | The alternate fires of Trumna, Trumna Prime, Mausolon, Cortege and Morgha deal five times their module damage, contact and explosion; settled for the contact of the two Trumnas, flagged for the rest (alternative 1). | E-6.38; 4.3; AC-195 |
| EC-06-102 | Incarnon full cycle (BP-27): the gauge fills by weak-point hits, so with body hits (T-03 = body) the metric is not available except on Torid, Angstrum and Stug, which fill by direct hits. | E-6.35; AC-162 |

---

## 14. Inspiration differences

Decisions of this document that a game source supports: the rows of the overview register owned (wholly or partly) by
`06`, followed by new rows. The column "Inspiration behaviour" is history; no decision rests on it (parity with the
inspiration is out of scope since 2026-12-28). In the Toggle column "User (...)" names a setting or behaviour field that
changes the behaviour, "—" means that none does.

| ID | Topic | Inspiration behaviour | Game behaviour (source) | Engine | Toggle |
|---|---|---|---|---|---|
| D-066 | Sniper combo | fixed multiplier, 1.5 when the option is off (JS L10326-10330) | counter per projectile hit, milestones ×3, −1 decays (`W:Sniper_Rifle` L14-41) | E-6.16 simulated; T-12 fixes M | User (T-12) |
| D-074 | Nightwatch Napalm (06 part: timing) | credited at the hit, truncated by `min(6, floor(T − i/(N/T)))` from the hit index (JS L10772-10774) | 6 ticks from the explosion, once per second, first immediate, one blaze per rocket (`W:Nightwatch_Napalm`) | E-6.25 tick schedule; damage `03` (150 Heat per tick; the page calls the in-game description outdated) | — |
| D-075 | Bow cycle | `1/(CT + reload)` per shot plus a magazine reload after every shot: interval `CT + 2·reload` (JS L12290-12293, L12333-12349) | `CT + Reload` (`W:Fire_Rate` L39-45) | E-6.11 with Mag 1, δ_rel = 0 (TV-06-04) | — |
| D-076 | Charge weapons (incl. Balefire Charger by name) | `1/(CT + reload)` per shot, only shot 0 pays the charge, magazine reloads on top (JS L12290-12296, L12351) | `1/(CT + 1/FR)`; Lanka `1/CT` (`CalcIgnoresFireRate`); charge after every reload (`W:Fire_Rate` §Fire Rate and Charge Time, rev 2839208) | E-6.12 (TV-06-03, TV-06-22) | — |
| D-077 | Semi-auto cap | none; `trigger` not read (`I:agg` §2.3) | 10/s, Komorex ≈ 8 (`W:Fire_Rate` L8) | E-6.3, UNVERIFIED value | — |
| D-078 | Beam ramp | not modelled (`I:agg` §2.3) | rises to 100 % over 0.6 s, decays after 0.8 s idle over 2 s (`W:Continuous_Weapon` §Characteristics, rev 2839259); 21 weapon pages print their own low value (AC-78) | E-6.15: a value printed on the weapon page is the level of the first tick; a beam without one starts at 0.20 with its first tick one interval into the ramp (7.1). A page that prints the general 20 % counts as printing none. Convectrix and Phage, whose own values are not among the 21, are read the same way (UNVERIFIED, OQ-629) | User (BP-23) |
| D-079 | Spool, Kohm family | no spool code (JS L12251-12406) | spool cadence per weapon; Kohm pellets spool (weapon pages, 7.3, 7.4) | E-6.17, E-6.18; whether the Kohm family is one spooling attack is OQ-636, the reset at the reload OQ-603 | User (BP-22) |
| D-080 | Burst delay | `BD/(1 + speed)·(1 + speed_mult)`, negative speed also divides (JS L8941-8952) | `BD/(1 + max(0, ΣFR))` (`W:Fire_Rate` L187) | E-6.5 | — |
| D-082 | Battery and per-shell reload | battery recharge uses the AE-inflated magazine; reload mods divide the battery delay only (as in game) and `reloadRate` mods divide the rate; no 0.5 s delay floor; per-shell reloaders use the flat modded `Reload` (`base/(1 + reload mods)`), so magazine bonuses do not lengthen their reload (JS L9019-9041, L12278-12287; `I:stat` Q21) | `δ/(1 + RS) + Mag/Rate`, delay floor 0.5 s (read as limiting reductions only, OQ-608); per shell `(t_se + t_sh·Mag)/(1 + RS)` (`W:Reload` L45-58) | E-6.9; the overview row carries both corrections (OQ-622 closed) | — |
| D-083 | Ammo cost and efficiency | 0.5 per shot for every attack of a BEAM-tagged weapon or `isBeam` attack (e.g. Furis Incarnon Form, data AmmoCost 1: 560 instead of 280 ticks) (JS L12264-12278) | per-attack `AmmoCost`; AE cap 0.75; debt rule; whole shots (`W:Ammo` §Ammo Efficiency, rev 2839222) | E-6.7, E-6.8, E-6.27 | — |
| D-084 | First/last-shot marks | groups of `perMag` shots by index, also for infinite magazines (JS L12182-12196) | HUD-counter rule for the first shot; last shot of a real magazine; Synth equip rule on base magazine ≥ 6 (`W:Primed_Chamber` L39-41, `W:Synth_Charge` L27) | E-6.13 | — |
| D-085 | Damage falloff | display only (JS L7841-7842) | applied by distance; progenitor 100 % → 0 %; Incarnon flat exempt (`W:Damage_Falloff`) | E-6.20, E-6.21 at T-27 | User (T-27) |
| D-601 | Incarnon form magazine | the form magazine (`incMagazineSize`) is "reloaded" with the weapon's reload time when spent and firing continues (JS L12264-12266, L12333-12349) | the form ends when its ammunition is spent; charges must be re-earned by weak-point hits (`W:Braton_Incarnon_Genesis` L21, `W:Lex_Incarnon_Genesis` L20) | E-6.14: the schedule ends; the full cycle with the refill of the gauge is E-6.35 | User (BP-27, T-39) |
| D-602 | Reload lead of no-delay weapons | every reload starts 1/Ca after the last shot, also for Vectis, Vectis Prime, Exergis, Tonkor (Vectis interval 1/FR + R = 1.667 s) (JS L12381, L12333-12344) | no reload delay for Mag-1 weapons and Vectis/Vectis Prime (`W:Reload` L13, `W:Fire_Rate` L17) | E-6.10 (TV-06-05) | — |
| D-603 | Fire-rate floor, charge-time ceiling, magazine assembly | FR clamped at 0 (JS L8930-8931); no 10× charge-time ceiling (JS L8973-8982); magazine `round((base + baseMag)·(1 + Σ) + add)` without a minimum (JS L9007-9018) | FR ≥ 0.05, CT ≤ 10·CT0 (`W:Fire_Rate` L29, L334); magazine ≥ 1, flat after percent (`W:Depleted_Reload`, `W:Calculating_Bonuses` L76-77) | E-6.2, E-6.4, E-6.6 | — |
| D-604 | Kitgun assembly | loader `crit_mult` +1 for every Sporelacer chamber, both slots (JS L14559-14560); primary Sporelacer split into "Normal Attack" Impact and "Explosion" Toxin (JS L5594-5600) | parts data: Sporelacer CDM0 3 (secondary) and 2 (primary), one attack with both types (`Module:Modular/data`) | wiki parts data (UNVERIFIED which is the game, OQ-617) | — |
| D-605 | Reload-triggered attacks | Catabolyst "Partial Reload" and "Reload From Empty" attacks simulated as 12/s streams with the weapon magazine and 0.5 ammo each (`I:agg` §7.5) | one grenade per reload (`W:Synth_Charge` L35 "reload grenade") | 9.5 | — |
| D-606 | Ammo cost above the remaining ammo (wiki vs wiki) | AE as a magazine multiplier: `perMag = floor(Mag/((1 − AE)·cost))`, reload when `ammo < cost`, no debt (JS L12264-12298, `I:agg` §2.1-2.3) | `W:Ammo` L208 read literally: any `0 < a < 1` allows one more shot whatever the cost; per-weapon notes: Kohmak "25 shots, with one round left" (`W:Kohmak` L41), Kohm reloads "even if the magazine still has ammo in it" (`W:Kohm` L29), Kuva Hek reloads "when consumption exceeds current magazine capacity" (`W:Kuva_Hek` L40) | ceiling rule E-6.8 (per-weapon numeric examples beat general prose, overview 1.4); UNVERIFIED (OQ-605) | — |
| D-607 | Whole-magazine attacks | `ammoCost == "all"`: one shot per reload cycle, fire rate and lead ignored, charge paid only by shot 0 (shots at 0, R, 2R, ...) (JS L12264-12278, L12299-12321, L12381; `I:agg` §2.2-2.3) | one shot spends the magazine, then the reload (`F:weapon` §8.2, `W:Synth_Charge` L58-60; Tenet Plinx only from a full magazine, `W:Tenet_Plinx` §Notes, rev 2805127); lead 1/FR (`W:Reload` L6, UNVERIFIED for these attacks) | E-6.12: cycle CT + 1/FR + T_rel (TV-06-21) | — |
| D-608 | Duplex cadence (wiki vs wiki) | no trigger read; per-shot arsenal fire rate (`I:agg` §2.3) | `W:Fire_Rate` L8: fire rate caps how fast "each two-shot sequence can be initiated", the release shot is voluntary; `W:Damage/Calculation` L476: "assume the player is able to achieve the modded Fire Rate" per shot | two shots (press and release, release gap 0, UNVERIFIED) per 1/FR_trig sequence: overview OQ-012 decision, the per-mechanic page `W:Fire_Rate` beats the DPS-formula assumption by overview 1.4 rule 3 (E-6.12; TV-06-31: Tigris Prime cycle 2.3 s, per-shot reading 2.8 s) | — |
| D-609 | Cestra spool | no spool code (D-079) | spool 6 shots from 60 % by 8 % (`W:Cestra` §Characteristics, rev 2817265) | page and module agree since the module has `Auto-Spool` and `Spool` 6 (4.2); start value and step from the page (7.3, TV-06-40) | — |
| D-610 | Dex Pixia ammo (data vs page) | not checked (weapon JSON served remotely) | battery, 60 rounds, 0.3 s delay, 50/s (`W:Dex_Pixia` L15-17, `W:Razorwing` L38); data delay 0.25 s | battery with the data delay 0.25 s (data module is the executable source; the 0.05 s difference changes ρ by 0.004); UNVERIFIED | — |
| D-611 | Gauge-gated alt-fires; Sepulcrum alt (wiki vs wiki) | no gauge model (JS L12264-12278) | alt-fire uses no ammo and needs a full kill gauge (`W:Trumna` L46-51, `W:Sepulcrum` L16-18 and others, 5.6); the U33 note "uses the entire magazine in one shot" (`W:Synth_Charge` L49-51) is older | gauge-gated (6.7, records in 4.3); the current weapon page wins over the old patch note (overview 1.4) | User (BP-20, T-42) |

---

## 15. Open questions

Overview questions owned here, restated with the evidence that would settle them, then new ones.

| ID | Question | Current decision | Evidence that would settle it |
|---|---|---|---|
| OQ-012 | Semi-auto cap value (frame-rate dependent?); Duplex cadence (Tigris) and release gap; does the semi cap bound Duplex sequences; does the accessibility auto-fire option change the achievable rate | 10/s; Duplex: two shots (press and release, release gap 0, UNVERIFIED) per 1/FR_trig sequence, capped like semi shots (overview decision, adopted from this document's proposal; D-608, E-6.12, TV-06-31); the accessibility option not modelled | frame-timed fire-rate measurement at high FR with the auto-fire accessibility option; Tigris FR 2, Mag 2: 2 shots per 0.5 s or per 1 s; minimum press-release gap |
| OQ-013 | Beam ramp shape, hitting-interval convention, current per-weapon starts | **Closed** (rulings R-F, R-G, R-H; AC-78): linear; the page value is the level of the first tick, a beam without one follows the formula from 0.20 with the first tick one interval into the ramp, Kuva Nukor included (7.1). What stays open is OQ-629 | IGT-77, a check only |
| OQ-014 | Burst delay divided by (1 + ΣFR) | yes, positive ΣFR only | Burston with Speed Trigger: measured cadence 14.91 vs 12.15 shots/s |
| OQ-015 | Mag-1 weapons other than Vectis: reload delay 1/FR? | none | Tonkor cycle time (1.7 s vs 2.02 s) |
| OQ-601 | Magazine rounding: nearest or ceil? | nearest half up | Tigris (Mag 2) with a +20 % magazine bonus: 2 or 3 rounds |
| OQ-602 | Incarnon "+X Base Magazine Capacity": before or after percent bonuses? | after | Furis with Extended Volley (+25) and Slip Magazine (+30 %): 71 or 78 |
| OQ-603 | Spool interval after shot k (r_k or r_{k+1}); spool reset on reload or after idle time. (Closed parts, AC-80: the Kohm step of 20 % per shot, `W:Kuva_Kohm` §Characteristics rev 2789971; the spool of Coda Bubonico, `W:Coda_Bubonico` §Characteristics rev 2822434) | r_k; reset on reload | high-speed capture of Gorgon's first 9 shots and of the first shots after a reload |
| OQ-604 | Kohm-family pellet progression and ammo cost per spool step; Kohm and Kuva Kohm fire-rate step | n = 1 + k; cost `max(1, n/3)`; step 0.2 | Kohm magazine counter after each of the first 12 shots (page: 66 shots, 244 rounds vs 243 here) |
| OQ-605 | Ammo-cost rule when cost > 1 and ammo < cost (D-606: `W:Ammo` L208 literal vs Kohm/Kohmak/Kuva Hek notes); Munitions Grit / Plentiful Mayhem form cost (expected vs drawn pellets). (Closed part, AC-160: Bubonico pays 3 rounds per shot, 9 per burst, `W:Bubonico` §Notes rev 2830444) | ceil rule; expected `cost0·MS/MS0` in the schedule | Kohm reload point; Kohmak 26th shot or not; Braton Incarnon form shots per form with +20 % multishot (166 expected) |
| OQ-606 | Meaning of `BurstReloadDelay`; Tenet Diplos lock-on burst count; Athodai alt-fire shot spacing | reload lead after a magazine burst; BC = 1; BD0 = 1/FR0 = 1/12 s | Pandero alt-fire: time from the last burst shot to the reload animation; Athodai alt-fire duration for a 24-round magazine |
| OQ-607 | Sniper combo: counter includes the current shot; decay repeats every D_snp; multiplier on radial children; scoped assumption; Incarnon form inheritance; partial-charge damage interpolation; Phantasma alt-fire charge (11 rounds/s, magazine-dependent charge time and damage) | yes; yes; yes; scoped; inherits; no interpolation; data attack as is | Rubico with Split Chamber: combo shown on the first shot; idle 6 s then shoot (count −1 or −3); Komorex explosion damage at 2× combo; Lanka partial charges at 50 % vs 33 % charge; Phantasma alt-fire damage at 1 s and full-magazine charge |
| OQ-608 | Battery delay floor for bases below 0.5 s; Shedu reload-speed exception; ammo debt on batteries; Dex Pixia delay (0.25 data, 0.3 page) | floor only limits mod reductions; Shedu unaffected; debt regenerated (n_regen = Mag − a_left, refill to Mag); data 0.25 | Imperator Vandal unmodded recharge delay; Shedu delay with Fast Hands; Basmu with 35 % ammo efficiency: magazine counter after the recharge and recharge time (2.51 s vs 2.5 s); Dex Pixia recharge timing |
| OQ-609 | Falloff: projectile-speed scaling of ranges; scalar vs per-component progenitor and flat falloff; progenitor falloff without data range | proportional; scalar Φ_eff; none | Kuva Hek at 25 m with and without Terminal Velocity, per-type numbers |
| OQ-610 | One explosion per launcher projectile; cluster child counts and multishot | one per projectile; data count applied once per chain, unmodded (E-6.24) | Ogris with Split Chamber-type mods on one target: number of explosion damage numbers per shot |
| OQ-611 | Lingering effects: first tick time, tick rate, stacking of overlapping clouds on one target; tick rate of children with `FireRate` 0 (Tysis, Coda Tysis) | first tick immediate, data FireRate, independent; 1 tick/s | Torid poison cloud ticks on a dummy with 1 vs 3 overlapping clouds |
| OQ-612 | Incarnon form: Primed Chamber on form shots; switch time when the form ends | none; not counted | Vectis Incarnon form with Primed Chamber: first form shot damage |
| OQ-613 | Bow ×2: Artemis Bow, abilities (Wisp, Gauss, Harrow); bows with ammo efficiency (several shots per nock?); uncharged bow cycle = reload. (Closed part, AC-77: primary crossbows are doubled, by five weapon pages, 5.1; IGT-70 is a check) | Class Bow and Crossbow in the primary slot plus the hand bow list (Artemis Bow, Artemis Bow Prime); ammo debt rule applies (E-6.8, 6.4); yes | Artemis Bow charge time with Speed Trigger; Paris with an ammo-efficiency buff |
| OQ-614 | Epitaph EFR and first/last flags; Lizzie ammo. (Closed part, AC-24: that Epitaph and Epitaph Prime never reload, `CalcIgnoresReload` in the data and `W:Epitaph` §Characteristics rev 2818327 "No magazine; does not need to reload") | `1/(CT + 1/FR)` charged, FR uncharged; `first` on every shot, no `last`; Lizzie infinite | Epitaph shot cadence; Lizzie sustained firing over 40 s |
| OQ-615 | Peacemaker fire-rate ramp shape and burst pairing | linear in time; 2 shots per burst | shot timestamps over the first 4 s of Peacemaker |
| OQ-616 | Beam ramp on the AoE child of a held attack; charge time of the Onos form, whether fire rate shortens it, and whether the next charge begins with the charged shot itself. (Closed part, AC-79: Onos' held beam has no ordinary ramp and no 20 % start, it rises from 100 % to 250 %, `W:Onos` §Evolutions rev 2816914 and WF r269) | applies; 4 s = 1 / data `FireRate`, shortened by fire rate like any charge (E-6.32); yes, 4 s from one charged shot to the next (E-6.34) | Glaxion Vandal or Ignis Wraith first-tick radial damage; IGT-68: time between the first beam tick and the charged shot of Onos, with and without Lethal Torrent, and from that shot to the next one; charged shots per full form (6 here) |
| OQ-617 | Kitgun loader offsets universally additive; Sporelacer/Tombfinger direct and radial split; Pax Charge recharge rate | additive; single attack; `04` value | assembled kitgun arsenal stats per loader; Sporelacer damage numbers on hit and burst |
| OQ-618 | Projectile flight time model; meaning of `Range` on projectile attacks (travel limit or radius) | straight line at ShotSpeed; ignored | only matters for d > 0 near the window end; Arca Plasmor damage at 35 m; low priority |
| OQ-619 | (Closed 2026-11-24: the overview adopted all five options.) (a) Incarnon switch time → T-39 (6.6); (b) pellet hit fraction → T-41 (E-6.24, E-6.16); (c) aiming and (d) zoom level → T-38 (5.9, 7.2, 9.1); (e) timed reload → T-40 (E-6.10) | toggles with the overview defaults: T-38 aiming on and the `04` zoom default, T-39 off, T-40 off, T-41 = 1 | — (user-facing choices); the rules of each option above are Decisions, UNVERIFIED |
| OQ-620 | (Closed 2026-11-24: overview 4.1 and 4.2 adopted the proposal.) `dps_sustained` with the per-magazine spool-up (ρ and T_cyc from the walked schedule) and the steady-magazine beam-ramp mean η_rmp (damage only, not proc rates); the sniper combo at the window mean of E-6.16a | 10.2-10.4; the Kohm pellet mean η_pel follows from the same rule (10.4) | the metric is a modelling choice (UNVERIFIED); the game facts behind it are OQ-013 and OQ-603 |
| OQ-621 | (Closed 2026-11-24: overview 6.2 adopted the rule.) Timing buffs under `simulated`: deterministic schedule triggers follow the schedule; random and external triggers use the class (c) uptime u_e | 5.9 (numeric bonus × u, infinite ammo as expected cost c·(1 − u)) | — (the fixed-point alternative is `04` OQ-432) |
| OQ-622 | (Closed 2026-11-24, D-082.) Per-shell reloads grow with the magazine; reload-speed bonuses cannot push the battery delay below 0.5 s | E-6.9; what stays open is OQ-608 | — |
| OQ-623 | (Closed 2026-11-24: overview 4.1 fresh state "full kill gauge" and T-42 adopted.) Gauge-gated attacks: fresh-state gauge and a usage rate | first use from a full gauge; further uses by BP-20: computed from own hits (Noctua, Grimoire, Nunchasa, Vondar), at 60/u s from T-42, or none (E-6.14a, even spacing a Decision); no steady metrics | game: kills per gauge are on the weapon pages (5 for most, Higasa 10 % per kill) |
| OQ-624 | Incarnon form inheritance and bow forms: do forms inherit `Spool`/Auto-Spool (Soma), and is the in-form bow cadence `CT + 1/FR` or `CT + nock time` | no spool in forms; `CT + 1/FR` (Paris form 1.8 s per shot) | Soma Incarnon form shot timing; Paris Incarnon form: time of the 20th shot (35.0 s, or 28.35 s with the 0.65 s nock) |
| OQ-625 | Headshot-only children and the Zymos radial exception: gating by T-03 and target stun capability; head multiplier and headcrit on the Zymos explosion, and whether ΣHS (Deadhead, Target Acquired) also applies | 9.2 (gate: a head part hit, `05` `cc_immune` false, no overguard); 9.6 (`02` flag `radial_parent_part`: the parent's head part P and h, no ΣHS) | Zymos headshot on a Lancer and on an overguarded Eximus: explosion and spore damage numbers |
| OQ-626 | Returning projectiles: speargun throw cycle (weapon reload or the attack's own `Reload`; scaled by reload speed?), Cedo glaive return time; do the alternate fires of Nagantaka, Nagantaka Prime, Kuva Kraken and Zenith use their own `Reload`, which `W:Tenet_Plinx` §Trivia denies | T_ret = weapon Reload/(1 + RS), by §Trivia of `W:Javlok` and `W:Scourge`, the others by analogy (6.4); alternative: the attack values 2.0 s (both Ferrox) and 0.6 s (both Scourges); Cedo 5 s; the four alternate fires: yes, the data values | time from throw to throw of Javlok (1.9 or 0.6 s), Ferrox (1.8 or 2.0 s) and Scourge (2.5 or 0.6 s), with and without Fast Hands; Cedo glaive return timing; reload after the Nagantaka's burst (2.0 or 2.3 s) and the Kuva Kraken's (2.0 or 1.5 s) |
| OQ-627 | Arbucep volley: ammo per trigger pull (6 or 1) | 6 (one per rocket) | Arbucep magazine counter after one volley |
| OQ-628 | T-22 groups of two firing attacks of one weapon: shared magazine and alternation | independent schedules; the interface says that each fire mode is calculated as if fired alone (EC-06-89, AC-188) | a product decision, not a game fact: a mixed fire pattern (for example two charged shots, then automatic fire) would be a later feature |
| OQ-629 | Beam ramp, what is left of OQ-013: does a printed value mean the first tick on every beam (inferred), also on Convectrix and Phage, whose printed values equal the ramp starts of the U22.14 note; when does the first tick fall (t = 0 by `W:Continuous_Weapon`, about 0.11 s by WF r496) | yes; ω = 0 for both; t = 0 | IGT-77 (first number of Ignis Wraith and Embolist against the plateau), extended by Convectrix (0.60 or 0.656) and Phage (0.70 or 0.742); film of the first tick of a slow beam (Embolist, 8 ticks/s) |
| OQ-630 | Phenmor's falling spool: shape between 100 % and 60 %, and the pause that resets it | linear; the ordinary interval 1/r between bursts | IGT-69: rounds used in 10 s of held fire (about 92 if linear); the same with bursts of 10 shots |
| OQ-631 | Haalvu emptied: do the 2 s of the reload animation replace the recharge or come before it; does reload speed shorten them | replace; no | time from the last shot of a full magazine to a full battery, with and without a reload-speed mod (2.0 s, 2.5 s or 3.0 s) |
| OQ-632 | Burst Laser family: do Prisma Burst Laser and Burst Laser Prime keep their burst delay under fire-rate mods, as the plain Burst Laser does | yes, by analogy | film one burst of each with a +60 % fire-rate mod: delay 0.3 s and 0.2 s, or shorter |
| OQ-633 | Primary Compression: does the end of the radial falloff shrink with the radius | yes, factor 0.2 (k_cmp, E-6.20) | Stahlta alternate fire, second enemy 0.5 m from the impact, aimed: 75.7 % or 95.1 % of the explosion |
| OQ-634 | Furis form falloff (page to 80 %, module to 52 %, Mk1 78.3 %) and Despair form blast (page 150 and 4.9 m, module 160 and 4 m) | the page values, flagged | R2-T7 for Furis; Despair form without mods: blast number 150 or 160 |
| OQ-635 | Tenet Plinx: recharge delay after the alternate fire, 2 s (page and module) or 3 s (WF r345, a note without a reading) | 2 s | time from the alternate shot to the first regenerated round |
| OQ-636 | Kohm family: does the game treat the weapon as one attack whose pellets and fire rate spool together, so that the data records "Single Pellet" and "Fully Spooled" are its two ends (E-6.18). Does rapid tapping keep the pellets spooled, as `W:Twin_Kohmak` §Notes suspects, and how long a pause resets them | yes; every tap is unspooled, at the interval 1/r_k | Kohm fired from rest: pellet count and magazine counter of each of the first 12 shots (as for OQ-604), then single taps from a spooled state, slow and as fast as possible |
| OQ-637 | Real falloff of the attacks whose data have ranges but no `Reduction` (Corvas, Grattler, Kuva Grattler, Kuva Ayanga in space; Vondar, Sweeper, Sweeper Prime) | none, flagged beyond the start range | damage at the end range against point-blank; Vondar at 30 m is part of IGT-65 |
| OQ-638 | Weapon without a reload lead whose reload is shorter than 1/FR: does the next shot wait for the fire rate | yes (6.2) | Vectis with +80 % reload speed or more: 20 shots in 12.7 s (0.667 s each) or 10.6 s (0.556 s) |
| OQ-639 | Stug: does the form's explosion grow with the stacks; are stacks above the maximum lost; charge time of the alternate fire (2 s `W:Stug`, 3 s `W:Fire_Rate`); can separate blobs be kept on one enemy (`W:Stug_Incarnon_Genesis` §Overview, rev 2817682, recommends "spreading out shots rather than stacking blobs in one spot" for 2 charges per shot, but does not say whether on one enemy or several) | no (200 per detonation, alternative 200 per stack); lost; 2 s; one blob, alternative separate blobs (E-6.36) | form without mods: number of the detonation after 1 and after 5 shots; normal form with +90 % multishot: shots until the detonation; time per charged shot; ten shots spread over one large enemy: one detonation or ten |
| OQ-640 | Refund and instant-reload perks: does every headshot of a multishot shot roll; does the Furis perk work in the Incarnon form; does an instant reload trigger "on reload" effects | yes; no; no (E-6.37) | Furis with Executioner's Fortune, headshots only: shots until the first real reload (mean 390 without multishot, about 8,400 with +100 % if each projectile rolls); the same in the form |
| OQ-641 | Computed gauges: does each projectile of the Vondar count as a hit; how much of the filling time does the use itself take | yes, 3 full hits (level `guess`, alternative 18); not subtracted (E-6.14a) | IGT-65: trigger pulls until the gauge is full; Noctua: uses in 5 minutes of continuous fire |
| OQ-642 | Factor 5 of the gauge-fed alternate fires: true for the explosions and for Mausolon, Cortege and Morgha relative to the module value | 5, flagged, alternative 1 (E-6.38); Trumna's contact is settled by a reading, Trumna Prime's by a verdict | SH-T2: no mods, one shot, contact and explosion read separately |
| OQ-643 | Multishot as damage (Arbucep, Vondar): do the explosions take the factor; is a fractional multishot used as it is | yes; yes (E-6.39) | Arbucep with a +60 % and a +90 % multishot mod: contact and explosion numbers against the unmodded ones, constant or varying from shot to shot |

---

## 16. Test vectors

Times in seconds. "Count" = shots with fire time ŝ ≤ t̂_win on the grid of E-6.11. Computed with python3 (reference scheduler in the
author's scratchpad implementing E-6.8, E-6.9, E-6.10, E-6.11 as revised, E-6.12, E-6.14, E-6.15, E-6.16, E-6.17,
E-6.18 and the 5.9 evaluation points; f64, repeated addition of intervals; TV-06-01 to TV-06-16 were recomputed with
it and are unchanged except for the added fourth reload of TV-06-02(a)). On 2026-12-30 every vector that walks a schedule
was computed again with a second scheduler written from the equations as they now stand, and the printed values were
reproduced: TV-06-01 to -10, -12, -14, -15, -17 to -26, -28 to -31, -34 to -45, -47, -49 to -51, -53 to -55 and -57 to
-64. The other ten (TV-06-11, -13, -16, -27, -32, -33, -46, -48, -52, -56) hold no walked magazine and were not run again.
Tolerances for golden tests: times 1e-6 s, ratios 1e-9 relative. All with d = 0, T-02 irrelevant (no conditional sources)
unless stated.

**TV-06-01 Auto (Braton Prime, Speed Trigger).** FR0 9.58, ΣFR 0.60, Mag 75, c 1, R0 2.15, RS 0, AUTO, t_win 20.
FR = 15.328. Shot 75 (index 74) at 4.827766; reloads [4.893006, 7.043006], [11.936013, 14.086013], [18.979019,
21.129019]; first shot of magazine 2 at 7.043006; last shot ≤ 20 at 18.913779; count 225. EFR = 15.328, T_mag =
4.893006, ρ = 0.694733 (matches overview 3.8).

**TV-06-02 Burst (Burston, Speed Trigger; partial burst).** FR0 5, BD0 0.061, BC 3, ΣFR 0.60, R0 2.0.
(a) Mag 45: FR 8, BD 0.038125, EFR = 14.906832 (unmodded 9.316770); first 7 shots 0, 0.038125, 0.07625, 0.20125,
0.239375, 0.2775, 0.4025; reloads [3.01875, 5.01875], [8.0375, 10.0375], [13.05625, 15.05625], [18.075, 20.075]; count
180; T_mag 3.01875, ρ = 0.601494.
(b) Magazine Warp ΣMag 0.30: Mag = floor(58.5 + 0.5) = 59 → 19 full bursts + 2 shots; magazine 1 ends with shots at
3.6225, 3.660625, 3.69875, 3.82375, 3.861875 (last, partial burst of 2); reload [3.986875, 5.986875] (lead 1/FR = 0.125
after the partial burst, E-6.10; a BD lead would start it at 3.9 and give count 213); reloads 2 and 3 [9.97375,
11.97375], [15.960625, 17.960625]; count 208; T_mag 3.986875, ρ = 59 / (14.906832 × 5.986875) = 0.661099.

**TV-06-03 Charge (Opticor).** FR0 1, CT0 2, Mag 5, R0 2.
(a) Unmodded: shots 2, 5, 8, 11, 14, 19; reload [15, 17]; count 6.
(b) ΣFR 0.60: CT 1.25, FR 1.6, EFR 0.533333; shots 1.25, 3.125, 5.0, 6.875, 8.75, 12.625, 14.5, 16.375, 18.25; reload
[9.375, 11.375]; count 9; ρ = 0.824176.

**TV-06-04 Bow (Paris, Speed Trigger ×2).** CT0 0.5, R0 0.65, Mag 1, Class Bow, ΣFR from Speed Trigger 0.60 with w = 2.
CT = 0.5 / 2.2 = 0.227273 (rifle weighting would give 0.3125); cycle 0.877273; EFR = 1.139896; shots 0.227273,
1.104545, 1.981818, ...; count 23; ρ = 1. With Arcane Acceleration (+0.90, w = 1) added: CT = 0.5 / 3.1 = 0.161290.
Unmodded with 25 % ammo efficiency (c 0.75, FR0 1): 4 shots per 3 nocks, N_mag 4/3, T_cyc 1.65, EFR = N_mag / T_cyc =
0.808081 (E-6.26; 0.869565 without ammo efficiency), ρ = 1.

**TV-06-05 Vectis (no reload delay; ammo debt; first-shot flags).** FR0 1.5, Mag 1, R0 1.0, data `ReloadDelay = 0`, SEMI.
(a) AE 0: shots 0, 1, 2, 3, ... (cycle = R0); count 21 (shot at exactly 20.0 included); every shot has `first`; ρ =
1/(1.5 × 1.0) = 0.666667.
(b) AE 0.25 (c = 0.75): shots (time, ammo after, first, last): (0, 0.25, no, no), (0.666667, −0.5, yes, yes),
(1.666667, −0.25, yes, yes), (2.666667, 0.0, yes, yes), (3.666667, 0.25, no, no), (4.333333, −0.5, yes, yes), ...;
reload starts 0.666667, 1.666667, 2.666667, 4.333333, 5.333333, 6.333333; 4 shots per 3 magazines (`W:Ammo` L210-215);
count 23. Steady: N_mag = 4/3 (= Mag / c, because the debt is carried on), T_cyc 1.222222, ρ = 0.727273.

**TV-06-06 Spool (Gorgon).** FR0 12.5, s_sp 0.2, Δ_sp 0.10667, Mag 90, R0 4.2. First 10 shots 0, 0.4, 0.660867,
0.854412, 1.008255, 1.135912, 1.245, 1.340236, 1.424741, 1.504741 (sum of the first 8 intervals 1.424741); reload
[7.984741, 12.184741]; count 178; EFR 12.5 (`dps_burst`, full spool); `dps_sustained` ρ from the walked magazine
(10.3) = 90 / (12.5 × 12.184741) = **0.590903** (every magazine is identical: spool reset at reload, no debt). Reference
only: the full-rate cycle 7.2 + 4.2 would give 0.631579 (the rule before OQ-620 was adopted).

**TV-06-07 Beam ramp with a printed value (Amprex).** FR0 12, Mag 100, c 0.5 (N = 200), R0 2.6, HELD, s_rmp 0.30 with
ω = 0 (E-6.15). Ramp of the first 10 ticks 0.3, 0.397222, 0.494444, 0.591667, 0.688889, 0.786111, 0.883333, 0.980556,
1, 1; reload [16.666667, 19.266667]; after it U = 1 − 0.7 × (2.6 − 0.8)/2 = 0.37; magazine-2 ticks 0.37, 0.467222,
0.564444, 0.661667, 0.758889, 0.856111, 0.953333, 1, 1; mean L magazine 1 = 0.985611, magazine 2 = magazine 3 =
**η_rmp = 0.988158** (`dps_sustained`, 10.4; `dps_burst` uses 1); ticks ≤ 20: 209 with Σ L = 203.753889; ρ = 0.865052.

**TV-06-08 Sniper combo (Rubico).** FR0 2.67, Mag 5, R0 2.4, C_min 1, D_snp 2.0, SEMI. Shots 0, 0.374532, 0.749064,
1.123596, 1.498127, 4.272659, 4.647191, 5.021723, 5.396255, 5.770787, 8.545318, 8.919850; count 25; reload gap 2.774532 ≥
2 gives one decay per reload.
(a) MS 1: counter after each shot 1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 9, 10; M_snp 1.5, 1.5, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
2.0, 2.5, 2.5, 2.5.
(b) MS 1.9 (EV, exact pmf): E[c] 1.9, 3.8, 5.7, 7.6, 9.5, 10.4, 12.3, ...; unconditional E[M_snp] 1.5, 1.995, 2.0,
2.0, 2.459270, 2.492075, 2.499912, 2.5, 2.5, 2.5, 2.5, 2.5; pellet-weighted M̄_snp (E-6.16a) of the first 6 shots 1.5,
1.997368, 2.0, 2.0, 2.466176, 2.493802; η_snp over the 25 window shots = 2.605233 (the unweighted shot mean of
E[M_snp] is 2.604149).
(c) Lanka (C_min 2), first shot with MS 1.9: E[M_snp] = 0.1 × 1 + 0.9 × 1.5 = 1.45.

**TV-06-09 Kohmak (spooling pellets, cost > 1).** Fully Spooled FR0 5, s_sp 0.2, Δ_sp 0.32, P_max 5, Mag 40, R0 2.0.
Magazine 1: 25 shots, 0.666667 rounds left (HUD 1), as `W:Kohmak` L41; base pellets of the first 6 shots 1, 2, 3, 4, 5,
5; times 0, 1.0, 1.384615, 1.622711, 1.822711, 2.022711; reload [6.022711, 8.022711] (not empty: 0.667 < 1.667).
Kohm (P_max 12, Mag 245, FR0 3.67, s_sp 0.199809, Δ_sp 0.200048): 66 shots, 243 rounds spent.

**TV-06-10 Battery (Flux Rifle).** FR0 12, c 0.5, Mag 50, `ReloadDelay` 1, `ReloadRate` 40, RS 0.30. δ_rech' = 0.769231,
T_rel = 0.769231 + 1.25 = 2.019231; reload [8.333333, 10.352564] (lead 1/12); count 200; ρ = 0.804954 (`F:weapon` §9.3:
0.805). Magazine 80, RS 0: T_rel 3.0, ρ = 0.816327.

**TV-06-11 Falloff.** (a) B0 100 (all one type), falloff 10-30 m, r_f 0.8, v 0.6 (V = 60), X 20, d 20: Φ = 0.6, Φ_v =
0.5, Φ_eff = 0.611111. (b) Catchmoon secondary chamber falloff 8-16 m, r_f 0.9375, d 12: Φ = 0.53125. (c) Rubico
400-600 m, r_f 0.5, d 500: Φ = 0.75. (d) Same as (a) with ΣPS 0.5 (ranges 15-45 m), d 20: Φ = 0.866667.
(e) Multi-target reference only: Tonkor explosion 650, radius 7 m, r_f 0.7, d_aoe 3.5: 422.5; at the edge 195
(`F:weapon` §10.2).

**TV-06-12 Window boundary and slow fire.** FR0 0.3, Mag 5, R0 1, SEMI. t_win 20: shots 0, 3.333333, 6.666667,
10.0, 13.333333, 17.666667 (reload [16.666667, 17.666667]); count 6. t_win 1: count 1.

**TV-06-13 Modded stats.** (a) SEMI FR0 8.0, ΣFR 0.6: FR 12.8, FR_trig 10. (b) FR0 1.0, ΣFR −0.99: FR 0.05. (c) CT0 1.0,
ΣFR −0.95: CT 10.0. (d) Burston ΣFR −0.20: FR 4.0, BD 0.061. (e) Cannonade on FR0 4.17 with ΣFR 0.6: FR 4.17.
(f) Magazine: 45 × 1.3 → 59; 2 × 1.2 → 2 (ceil would give 3, OQ-601); 2 × 0.4 → 1; 1 × 0.4 → 1 (minimum);
35 × 1.3 + 25 flat → 71 (78 if the flat were added before the percent, OQ-602).

**TV-06-14 Peacemaker.** FR 14.8, no other bonuses. Shots 0, 0.27027, 0.489706, 0.680071, 0.850813, 1.007104, ...; 32
shots before 3.5 s, first full-rate shot index 32 at 3.523650; count in 20 s: 276. M_pm: shots 0-1 1.075, shots 2-3
1.15, shot 38 onward 2.5.

**TV-06-15 Incarnon form.** Lex Incarnon Form FR0 0.67, Mag_inc 20, SEMI: shots k/0.67, k = 0..19; count in 20 s = 14;
last form shot at 28.358209; with t_win 60 the schedule ends after 20 shots (D-601). Furis Incarnon Form (HELD, FR0 12,
Mag_inc 280, data AmmoCost 1): last tick at 23.25 s.

**TV-06-16 Kitgun assembly.** Secondary Catchmoon + Gibber + Arcroid: base Heat 119, Impact 41; FR0 3.17; CC0 0.24; CDM0
2.0; SC0 0.24; Mag0 9 (tier Med); R0 1.5; trigger Semi-Auto; falloff 8-16 m to 6.25 %. Primary Tombfinger + Splat +
Tremor: Impact 69, Radiation 47, FR0 2.13, CT0 1.4, CC0 0.38, CDM0 2.3, SC0 0.16, Mag0 23, R0 1.7, trigger Charge
(the pre-expanded record lacks CT0, EC-06-57).

**TV-06-17 Mag Burst (Pandero alt-fire; Tenet Detron).** Pandero "Alt-Fire": FR0 4.17, BD0 0.1, `BurstReloadDelay`
0.24, Mag 8, R0 1.0, unmodded. Shots 0, 0.1, ..., 0.7 (one burst of 8), reload [0.94, 1.94], next burst at 1.94; second
reload [2.88, 3.88]; count 87. Steady: EFR = 8 / (1/4.17 + 7 × 0.1) = 8.512376, T_cyc = 0.7 + 0.24 + 1.0 = 1.94,
ρ = 0.484437. Tenet Detron "Burst Shot" (no `BurstReloadDelay`): FR0 2, BD0 0.12, Mag 6, R0 1.0: shots 0 ... 0.6,
reload [1.1, 2.1] (lead 1/FR = 0.5); second reload [3.2, 4.2]; count 60; EFR 5.454545, T_cyc 2.1, ρ = 0.52381.

**TV-06-18 Instant burst (Sepulcrum "Primary-Fire").** FR0 1.83, BC 2, BD0 0, Mag 90, R0 4.0. Shots in pairs at
k/1.83 with equal times (0, 0, 0.546448, 0.546448, 1.092896, ...), ammo after each shot 89, 88, 87, ...; the 45th burst
at 24.043716 ends the magazine (reload [24.590164, 28.590164]); count 74 (37 bursts).

**TV-06-19 Per-shell reload (Strun).** Mag0 6, +60 % magazine → 9.6 → 10; t_se 0.75, t_sh 0.5; Tactical Pump RS 0.30;
FR0 2.5, SEMI. T_rel = (0.75 + 0.5 × 10) / 1.3 = 4.423077 (`F:weapon` §9.2: 4.42; unmodded 3.75 = data `Reload`).
Shots k/2.5, k = 0..9; reloads [4.0, 8.423077], [12.423077, 16.846154]; count 28.

**TV-06-20 Battery: empty, non-empty, debt (Basmu "Auto").** FR0 12, Mag 21, `ReloadDelayEmpty` 2, `ReloadDelay` 0.2,
`ReloadRate` 42. (a) From empty, RS 0: T_rel = 2 + 21/42 = 2.5 (= data `Reload`); RS 0.30: 2/1.3 + 0.5 = 2.038462.
(b) Synthetic cost 2 (to force a non-empty reload), RS 0.30: 10 shots, a_left 1, not from empty; δ_rech' =
max(min(0.2, 0.5), 0.2/1.3) = 0.2 (the floor keeps a base below 0.5); T_rel = 0.2 + 20/42 = 0.676190; reloads
[0.833333, 1.509524], [2.342857, 3.019048]; count 135. (c) AE 0.35 (c 0.65), RS 0: 33 shots per magazine, a_left
−0.45, n_regen 21.45, T_rel 2.510714; reloads [2.75, 5.260714], [8.010714, 10.521429], [13.271429, 15.782143]; every
magazine identical (refill to 21); count 132.

**TV-06-21 Whole-magazine attacks.** (a) Tenet Tetra "Grenade Impact": SEMI, FR0 1.33, cost = a (80), attack `Reload`
1.8. Shots 0, 2.55188, 5.103759, 7.655639, 10.207519, 12.759398, 15.311278, 17.863158; first reload [0.75188, 2.55188];
count 8; T_cyc = 1/1.33 + 1.8 = 2.55188. (b) Tenet Plinx "Alt-Fire": CHARGE CT0 0.8, FR0 1, Mag 10, attack battery fields
`ReloadDelay` 2, `ReloadRate` 20: T_rel = 2 + 10/20 = 2.5 (= attack `Reload` 2.5); shots 0.8, 5.1, 9.4, 13.7, 18.0;
first reload [1.8, 4.3]; count 5; T_cyc 4.3. Damage without mods (factor Mag = 10, `04` §3.2): 100 × 10 = **1,000**
Impact on contact and **1,000** Radiation in the explosion, 465.116279 per second. With a modded magazine of 16: T_rel
2.8, T_cyc 4.6, **1,600** each, 695.652174 per second.

**TV-06-22 Lanka "Charged Shot".** CT0 1.0, FR0 1 with `CalcIgnoresFireRate`, Mag 10, R0 2.0. Shots 1, 2, ..., 10, 13,
14, ..., 20; reload [10.0, 12.0] (no 1/FR term, δ_rel = 0); count 18; EFR = 1/CT = 1, T_cyc 12, ρ = 0.833333. With ΣFR
0.60: CT 0.625, shots 0.625, 1.25, 1.875, ..., reload [6.25, 8.25], count 25, EFR 1.6, ρ = 0.757576. An engine that
ignores the key would fire at 1, 3, 5, ... (count 10). Sniper combo (C_min 2, D_snp 6): the longest idle gap under
continuous fire is 3 s < 6 s, so the counter never decays.

**TV-06-23 Epitaph (no reload).** "Charged Shot" CT0 0.36, FR0 1.5: shots 0.36 + k × 1.026667 (0.36, 1.386667,
2.413333, ...), last ≤ 20 at 19.866667, count 20, EFR = 1/(0.36 + 0.666667) = 0.974026, ρ = 1, every shot `first`.
"Uncharged Direct Hit" SEMI FR0 1.5: count 31.

**TV-06-24 Infinite ammo from the fresh state.** Lex FR0 1.08, Mag 6, Arcane Pistoleer active from t = 0 (`all_max`):
c = 0, shots k/1.08, no reload, last ≤ 20 at 19.444444, count 22; HUD counter stays 6, so no shot is `first`
(E-6.13; EC-06-78 for a state that starts at counter 5).

**TV-06-25 Child delay at the window edge (Lenz).** Bow: CT0 1.2, R0 0.6, Mag 1, δ_rel 0: shots 1.2 + 1.8k, last ≤ 20
at 19.2, count 11. "Initial Blast" (delay 0): 11 instances in the window. "Bubble Collapse" (`ExplosionDelay` 1.3):
instances at s + 1.3; the last at 20.5 > 20, so 10 count for `dps_window` (the 11th is pending).

**TV-06-26 Lingering effects.** (a) Torid "Grenade Impact" SEMI FR0 1.5, Mag 5, R0 1.7: shots 0, 0.666667, 1.333333,
2.0, 2.666667, 5.033333, 5.7, ...; count 20. "Poison Cloud" D_e 10, FireRate 1: 10 ticks per grenade at h + m,
m = 0..9; 200 ticks spawned by the 20 shots, 165 land ≤ 20. (b) Kuva Ogris "Rocket Impact" SEMI FR0 1.5, Mag 3, R0 2.1
with Nightwatch Napalm: shots 0, 0.666667, 1.333333, 4.1, 4.766667, ...; count 15; 6 blaze ticks per rocket at h + m,
m = 0..5: 82 land ≤ 20, 8 pending. (c) Tysis "Corrosive DoT" (FireRate 0, D_e 2): 2 ticks at h and h + 1 (fallback).

**TV-06-27 Child counts (E-6.24).** Kuva Bramma, per arrow: "Radial Attack" 1, "Cluster Bomb Contact" 3, "Cluster Bomb
Explosion" 3 (a per-link reading of the data Multishot would give 9); with E[p] = MS = 1.6: 1.6, 4.8, 4.8 per shot.
Phantasma "Plasma Bomb Impact" → 5 "Cluster Bombs Impact" → 5 "Cluster Bombs Explosion". Kulstar rocket → 3 → 3.
Zarr cannonball → 6 contacts → 6 explosions (the explosion has no parent field; E-6.23 rule 3 links it to the contact).
Opticor "Charged Shot AoE": 1 per shot whatever MS. Zymos with T-03 = body: 0 "Headshot Explosion", 0 spores; T-03 =
head on a stunnable target: 1 explosion at h + 1.1, 6 spore contacts, 6 spore explosions per projectile; on an
overguarded target: 1 explosion, 0 spores.

**TV-06-28 Beam ramp across a short reload.** HELD FR0 12, Mag 20, c 0.5 (40 ticks), no printed value: s_rmp 0.20, ω =
1, t_rmp 0.6. Magazine 1: 0.311111, 0.422222, 0.533333, 0.644444, 0.755556, 0.866667, 0.977778, 1, .... T_rel 0.5:
reload [3.333333, 3.833333], idle 0.5 ≤ 0.8, magazine 2 starts at L = 1. T_rel 1.3: reload [3.333333, 4.633333], idle
1.3, U = 1 − 0.8 × 0.5 / 2 = 0.8, first tick 0.8 + 0.111111 = 0.911111, then 1.

**TV-06-29 Sniper combo decay over a long reload.** Rubico FR0 2.67, Mag 5, R0 2.4 with RS −0.4 (T_rel 4.0), C_min 1,
D_snp 2, MS 1: shots 0, 0.374532, 0.749064, 1.123596, 1.498127, 5.872659, 6.247191, ...; idle before shot 6 =
4.374532 ≥ 2 × D_snp, two decays: counter 1, 2, 3, 4, 5, 4, 5, 6, ... and M_snp 1.5, 1.5, 2.0, 2.0, 2.0, 2.0, 2.0, ....
With T-12 = 3.0: M_snp = 3.0 on every shot.

**TV-06-30 Kohm shot times.** As TV-06-09 (Kohm data): first 13 shots 0, 1.363698, 2.045141, 2.499346, 2.839966,
3.112445, 3.384925, 3.657404, 3.929884, 4.202363, 4.474843, 4.747322, 5.019802 (full rate from the interval after shot
4: 1/3.67 = 0.272480); base pellets 1, 2, ..., 12, 12; costs 1, 1, 1, 1.333333, 1.666667, 2, 2.333333, 2.666667, 3,
3.333333, 3.666667, 4, 4. `dps_burst` (10.2): 12 pellets, c 4, EFR 3.67. `dps_sustained`: the walked magazine of
TV-06-09 (66 shots, η_pel 11/12; TV-06-45).

**TV-06-31 Duplex (Tigris Prime, both readings).** FR0 2, Mag 2, R0 1.8, unmodded. Engine (DUPLEX, overview OQ-012,
`W:Fire_Rate` L8, D-608; release gap 0): shots 0, 0, reload [0.5, 2.3], next 2.3, 2.3; count **18**; EFR 4, T_cyc 2.3,
ρ 0.217391, sustained **0.869565** shots/s. The other reading (per-shot rate, `W:Damage/Calculation`, D-608): shots 0, 0.5,
reload [1.0, 2.8], next shots 2.8, 3.3; count 15; EFR 2, T_cyc 2.8, ρ 0.357143, sustained 0.714286 shots/s (the engine
is +21.7 %). Odd magazine (synthetic Mag 3, FR0 2, R0 1.0, DUPLEX): shots 0, 0, 0.5 (press shot only), reload [1.0,
2.0], then 2.0, 2.0, 2.5; T_cyc = ceil(3/2)/2 + 1.0 = 2.0 (E-6.28).

**TV-06-32 Semi cap override and zoom fire rate (Komorex).** FR0 5, ΣFR 1.0: FR 10, FR_trig = min(10, 8) = 8. At the
3.5× zoom level (zoom source −0.75): ΣFR 0.25, FR 6.25, FR_trig 6.25; "3.5x Zoom Radial Attack" 1 per projectile; at
2× zoom (or `none`): 0.

**TV-06-33 Flight time and range.** Kuva Ogris rocket `ShotSpeed` 60 at d = 30 m: h = s + 0.5; with ΣPS 0.5:
h = s + 0.333333. Braton Prime (hitscan, default range 300 m) at d = 350 m: shots scheduled and ammo spent, no damage.
Rubico (`Range` 1000) at d = 500 m: damage with Φ = 0.75 (TV-06-11(c)).

**TV-06-34 Spring-Loaded Chamber (+0.75 fire rate for 9 s on reload) on Braton Prime.** FR0 9.58, Mag 75, R0 2.15,
t_win 20. `none`: reloads [7.82881, 9.97881], [17.80762, 19.95762]; count 151. `all_max` (FR 16.765 throughout):
reloads [4.473606, 6.623606], [11.097211, 13.247211], [17.720817, 19.870817]; count 228. `simulated` (5.9: on from
each reload start for 9 s, interval after shot i at the rate active at s_i, always aiming): magazine 1 at FR 9.58,
75th shot at 7.724426, reload [7.82881, 9.97881]; magazine 2 at 16.765, 75th shot at 14.392768, reload [14.452416,
16.602416] (lead 1/16.765, buff renewed at 14.452416); count 207.

**TV-06-35 Onos Incarnon form, one cycle (E-6.34).** Mag_inc 350, beam FireRate 2 and cost 1, charged shot FireRate 0.25
(T_chg 4 s) and cost 50; the weapon Mag 20 is not used. Charged shots at 4, 8, 12, 16, 20, 24 (6 per form); beam ticks at
0, 0.5, ..., 3.5 (8), then 4.5, ..., 7.5 (7) and so on; 7 rounds are left after the sixth shot and give the ticks 24.5 to
27.5. One form: 50 ticks, 50 + 6 × 50 = 350 rounds, T_form 28.0 s; Σ M_ons = 86.75, mean **1.735**; EFR 1.785714 ticks
and 0.214286 charged shots per second, ρ 1. In 20 s: 36 ticks and 5 charged shots. At +25 % fire rate: the same 50 ticks
and 6 shots in 22.4 s, the first shot at 3.2 s.

**TV-06-36 Bow Incarnon form (Paris "Incarnon Form Charged Shot").** CT0 0.8, FireRate 1, Mag_inc 20, cost 1: shots 0.8,
2.6, 4.4, ..., the 20th at 35.0; count 11 in 20 s; no reload (form rules beat the bow rules; OQ-624).

**TV-06-37 Speargun throws.** T_ret = weapon `Reload`, RS 0. Ferrox "Spear Throw" (R0 1.8): throws at 0, 1.8, 3.6, ...,
count 12 in 20 s. Javlok (R0 1.9): 0, 1.9, 3.8, ..., count 11; "Spear Throw Explosion" with the full magazine of 6: 300 ×
(1 + 0.2 × 6) = **660**, with a magazine of 10 **900**. Javlok with RS 0.30: T_ret 1.461538, count 14. N_mag 1, ρ 1.

**TV-06-38 Munitions Grit.** Braton Prime "Incarnon Form": Mag_inc 200, FR0 5.67, MS0 1, MS 1.2 (perk +20 %): c = 1.2,
166 shots (0.8 rounds left, ceil 1 < 1.2), last at 29.100529; count 114 in 20 s. Normal form: c stays 1 (extra rounds
from the reserve): 75 shots per magazine, as TV-06-01 without Speed Trigger.

**TV-06-39 Dex Pixia (battery).** FR0 5.83, Mag 60, delay 0.25 (data), rate 50: T_rel 1.45; reload [10.291595,
11.741595]; count 109; ρ = (60/5.83) / (60/5.83 + 1.45) = 0.876507 (with the page's 0.3 s: 0.872791).

**TV-06-40 Cestra spool (override).** FR0 8.33, s_sp 0.6, Δ_sp 0.08, Mag 60, R0 2.0: shots 0, 0.20008, 0.376621,
0.534579, 0.677493, 0.80798, 0.928028, 1.048076 (full rate from the interval after shot 5); reloads [7.410621,
9.410621], [16.821243, 18.821243]; count 129.

**TV-06-41 Arbucep volley.** Group FR0 1.5, Mag 36, cost 6 per volley, battery `ReloadDelay` 1, `ReloadRate` 50:
T_rel = 1 + 36/50 = 1.72 (= data `Reload`); volleys at 0, 0.666667, ..., 3.333333 (6 per magazine), reload [4.0, 5.72];
count 23 volleys = 138 rockets and 138 radial children in 20 s.

**TV-06-42 Kuva Hek alt-fire (cost 4).** FR0 1.17, R0 1.9. Mag 4: one shot per magazine, shots 0, 2.754701, 5.509402,
...; count 8. Mag 8 (Primed Ammo Stock): shots 0, 0.854701, reload [1.709402, 3.609402], next 3.609402, 4.464103;
count 12 (a whole-magazine reading would give 8).

**TV-06-43 Gauge-gated attack (Trumna "Grenade Impact").** Filled by kills, BP-20 `single_use`. One shot at t = 0 in every
window (fresh full gauge); its "Grenade Bounce AoE" child 1 instance; `dps_burst` and `dps_sustained` not produced. With
T-42 u = 6 uses per minute: uses at 0, 10, 20 s, so 3 in a 20 s window (the use at exactly 20 counts on the grid).
Damage without mods with `attack_dmg_factor` 5 (E-6.38): contact 100 × 5 = **500** Impact; explosion 1,000 × 5 = 5,000
Heat (flagged, alternative 1,000). With +165 % base damage and a CO factor of 2.6: 500 × 2.65 × 2.6 = **3,445**, the
reading PB22 Primaries r114.

**TV-06-44 Time grid (E-6.11, overview CD-14).** AUTO FR 10, Mag 1000, t_win 6: the 61st shot (index 60) accumulates to
5.999999999999995 in f64; its grid value is 6,000,000 µs = t̂_win, so it is in the window (count **61**) and compares
equal to any event at exactly 6 s (a stack applied at 0 with D = 6 expires at the same grid time, `03` TV-03-18(c)).
Rubico gap of TV-06-08: 1/2.67 + 2.4 = 2.7745318352059924 s → 2,774,532 µs ≥ D̂_snp = 2,000,000: one decay.

**TV-06-45 Kohm family sustained (E-6.18, 10.2-10.4).** Kohmak (FR0 5 full, s_sp 0.2, Δ_sp 0.32, P_max 5, Mag 40,
R0 2.0, AE 0): steady walked magazine = magazine 1 (refilled to 40, spool reset): 25 shots, base pellets 1, 2, 3, 4
and 21 × 5, mean 4.6, **η_pel = 0.92**; T_cyc 8.022711; ρ = 25 / (5 × 8.022711) = **0.623231**; sustained base pellets per
second 115 / 8.022711 = 14.334307. Reference only: the old full-spool rule (N_mag 24, T_cyc 24/5 + 2.0 = 6.8) gave
ρ 0.705882 and 17.647059 pellets/s. Kohm (TV-06-09 data): 66 shots, pellets 1 ... 12 and 54 × 12 (726 in all), mean 11,
**η_pel = 0.916667**, N_mag 66.

**TV-06-46 First ticks of a beam (E-6.15).** Fresh target, unmodded, ticks k = 0, 1, 2, 3. ω = 1: Kuva Nukor (FR0 10,
s_rmp 0.20) 0.333333, 0.466667, 0.6, 0.733333, so a full tick of 33.6 shows 11.2 first; Klamora Prism (FR0 12)
0.311111, 0.422222, 0.533333, 0.644444; Basmu "Held" (FR0 12, t_rmp 0.5) 0.333333, 0.466667, 0.6, 0.733333. ω = 0:
Phantasma (FR0 12, 0.15) 0.15, 0.268056, 0.386111, 0.504167; Ignis Wraith (FR0 8, 0.35) 0.35, 0.485417, 0.620833,
0.75625; Embolist (FR0 8, 0.45) 0.45, 0.564583, 0.679167, 0.79375; Convectrix "Alt-Fire" (FR0 16, 0.80) 0.8, 0.820833,
0.841667, 0.8625.

**TV-06-47 Charge attack under a `Held` weapon (Larkspur "Alt-Fire Projectile Impact").** Class CHARGE by 4.2 step 3:
CT0 0.5, FR0 1, c 10, Mag 100, battery `ReloadDelay` 2.5, `ReloadRate` 50. EFR = 1/(0.5 + 1) = 0.666667; shots 0.5,
2.0, 3.5, ..., 14.0; T_rel 2.5 + 100/50 = 4.5; reload [15.0, 19.5]; next shot 20.0; count 11; ρ = 0.769231; no ramp.
Larkspur Prime (FR0 2): EFR 1.0, shots 0.5, 1.5, ..., 9.5, reload [10.0, 14.5], count 16, ρ = 0.689655.

**TV-06-48 Crossbow fire rate (Attica, Speed Trigger).** FR0 3.67, ΣFR = 2 × 0.60 = 1.2 (E-6.1): FR 8.074 (w = 1 would
give 5.872). Mag 20: the magazine is the data value, not 1.

**TV-06-49 Timings that fire rate does not change.** ΣFR 0.60. (a) Aeolak "Alt-Fire" (`charge_fixed`): CT 0.3, FR 2.4,
EFR = 1/(0.3 + 1/2.4) = 1.395349; Mag 40, c 10, R0 2: shots 0.3, 1.016667, 1.733333, 2.45, reload [2.866667,
4.866667], next 5.166667; count 17. (A scaled CT would give 1.655172 and 20.) (b) Burst Laser (`burst_fixed`): BC 3,
BD 0.4, FR 2.4: EFR = 3/(1/2.4 + 2 × 0.4) = 2.465753 shots/s (a scaled BD of 0.25 would give 3.272727).

**TV-06-50 Ammo costs.** Kuva Nukor: FR0 10, Mag 77, c 0.5, R0 2.0: 154 ticks, reload [15.4, 17.4], count 181, ρ =
0.885057 (cost 1: 77 ticks, reload [7.7, 9.7], ρ 0.793814). Enkaus "Alt-Fire": SEMI FR0 2, Mag 60, c 15, R0 2.2: 4
shots 0, 0.5, 1.0, 1.5, reload [2.0, 4.2], count 20.

**TV-06-51 Recharge from empty.** (a) Bubonico "Auto": FR0 3.83, Mag 27, c 1, `ReloadDelayEmpty` 0.1, `ReloadRate` 9:
T_rel 3.1, reloads [7.049608, 10.149608], [17.199217, 20.299217]; T_cyc 10.149608, count 54, ρ = 0.694569 (delay 1.5:
T_cyc 11.549608). RS 0.30 leaves the delay at 0.1 (a base below 0.5 s stays). (b) Bubonico "Burst": FR0 5, BC 3, BD
0.23, c 3: 9 shots (3 bursts) per magazine at 0, 0.23, 0.46, 0.66, 0.89, 1.12, 1.32, 1.55, 1.78, reload [1.98, 5.08],
count 36. (c) Haalvu "Normal Attack": FR0 13, Mag 150, T_e 2.0: reload [11.538462, 13.538462], count 235, ρ =
0.852273.

**TV-06-52 Onos held beam (E-6.32).** Ticks at 2/s from the trigger press, T_chg 4 s: M_ons = 1, 1.1875, 1.375,
1.5625, 1.75, 1.9375, 2.125, 2.3125 at t = 0, 0.5, ..., 3.5. At t = 4 the charged shot takes the place of the tick; no
tick has 2.5.

**TV-06-53 Falling spool (Phenmor "Incarnon Form").** FR0 13.33, Mag_inc 408, c 1, s_sp 1, Δ_sp −0.008, s_end 0.60.
Shots 0, 0.075019, 0.150642, 0.226881, ...; the 51st shot (k = 50, rate 7.998) at 4.765270; count in 20 s: 172 (267 at
a constant rate). Shot 408 at 49.401429; with its interval the form lasts 49.526461 s (30.607652 s at a constant
rate). BP-22 = bursts of 10: one burst takes 0.778645 s, count 257. EFR of the form (E-6.26) = 408 / 49.526461 = 8.238021;
ρ = 1, with T-39 on 0.898415 (T_sw 2.8).

**TV-06-54 Coda Bubonico spool.** FR0 5.33, s_sp 0.30, Δ_sp 0.1167, Mag 36, `ReloadDelayEmpty` 0.1, `ReloadRate` 9.
Shots 0, 0.625391, 1.075636, 1.427375, 1.715972, 1.960648, 2.173005, 2.360622 (full rate from the interval after shot
k = 6); reload [7.801522, 11.901522] (6.754221 at a constant rate); second reload [19.703045, 23.803045]; count 72; ρ
= 0.567509.

**TV-06-55 Ammo efficiency of Primary Compression (E-6.31).** Acceltra (R_read 4.0 m), rank 5: AE_cmp = 0.055 × 0.8 ×
4.0 = 0.176, c 0.824. FR0 12, Mag 48, R0 2.0: magazine 1 holds 59 shots (a_left −0.616), reload [4.916667, 6.916667],
magazine 2 holds 58; count 175 (169 without the arcane). Rank 0: AE_cmp 0.096. With Primed Firestorm (5.76 m) at rank
5: 0.25344. On a 6 m explosion: 0.264.

**TV-06-56 Falloff cases.** (a) Furis form at 16 m, r_f 0.20 from 10 to 16 m: Φ 0.8; at 13 m 0.9 (module r_f 0.48:
0.52 and 0.76; Mk1-Furis 0.2167: 0.7833 at 16 m). (b) Stahlta explosion 7.2 m, r_f 0.7, d_aoe 0.5: Φ 0.951389; with
Primary Compression d_e = 1.44 m, Φ 0.756944. (c) Grattler space record (1000 to 2000 m, no `Reduction`) at 1500 m: Φ
1, flagged; the same record of Kuva Grattler has Φ_v 0.5 for its progenitor bonus (E-6.21). (d) Acceltra: explosion
children per rocket 1 at T-27 = 0, 0 at 5 m, 1 at 7 m.

**TV-06-57 Shots per magazine (E-6.27, E-6.29; AC-171).** CHARGE attacks whose cost does not divide the magazine; "quotient"
is Mag / c with the same T_cyc, the rule before AC-171:

| Attack | c | Mag | EFR | N_mag | T_cyc | ρ | Quotient: N, ρ |
|---|---|---|---|---|---|---|---|
| Stahlta "Alt-Fire" (CT0 1.6, FR0 0.667, R0 1.4) | 20 | 40 | 0.322659 | 2 | 7.598501 | 0.815753 | 2, 0.815753 |
| the same, Primary Compression rank 5 (R_read 7.2 m, AE 0.3168) | 13.664 | 40 | 0.322659 | **2** | 7.598501 | **0.815753** | 2.9274, 1.194018 |
| the same, Magazine Warp | 20 | 52 | 0.322659 | **2** | 7.598501 | **0.815753** | 2.6, 1.060479 |
| EFV-5 Jupiter "Buckshot" (CT0 1, FR0 7.8334, R0 2.5) | 15 | 65 | 0.886793 | **4** | 7.010634 | **0.643399** | 4.333333, 0.697015 |
| Quellor "Alt-Fire" (CT0 1.2, FR0 1, R0 4), Magazine Warp | 50 | 390 | 0.454545 | **7** | 19.4 | **0.793814** | 7.8, 0.884536 |

Stahlta, all three rows: shots 1.6, 4.69925, reload [6.198501, 7.598501], 9.198501, 12.297751, ...; count 6 in 20 s. Rounds
left at each reload: 0, 12.672, 12, 5 and 40.

**TV-06-58 Fire-rate cap across the reload (6.2).** Vectis (FR0 1.5, Mag 1, R0 1.0, no lead) with RS 0.80: reload [0,
0.555556], but the next shot at 0.666667: shots 0, 0.666667, 1.333333, 2.0, ...; count 31; N_mag 1, T_cyc 0.666667, ρ = 1.
Without the cap ρ would be 1.2. With RS 0.30 (reload 0.769231) the cap does nothing: ρ = 0.866667.

**TV-06-59 Computed gauges (E-6.14a, BP-20 `computed`).** Primary fire as in the data, unmodded, body hits.

| Weapon | Fill rate | T_use | Uses per minute | Uses in 20 s |
|---|---|---|---|---|
| Noctua (size 60; 1 per s, 1 per hit; 1.5 shots/s) | 1 + 1.5 = 2.5 | 24 s | 2.5 | 1 (t = 0) |
| Noctua with multishot 2 | 1 + 3 = 4 | 15 s | 4 | 2 |
| Grimoire (size 45, otherwise the same) | 2.5 | 18 s | 3.333333 | 2 |
| Nunchasa (size 5; 0.5 per hit; bow 1/(0.6 + 0.6) = 0.833333 shots/s) | 0.416667 | 12 s | 5 | 2 (1.5, 13.5) |
| Nunchasa, weak-point hits (1 per hit) | 0.833333 | 6 s | 10 | 4 |
| Vondar (size 18; 6 hits per shot; EFR 1.33, ρ 0.783034) | 6.248613 | 2.880639 s | 20.828711 | 7 |
| Vondar if a shot counted once | 1.041436 | 17.283835 s | 3.471452 | 2 |

**TV-06-60 Vondar and Corecracker (6.8).** Vondar "Primary": c 6, Mag 72: 12 shots at 0, 0.75188, 1.503759, ..., reload
[9.022556, 11.522556], count 24, ρ = 0.783034. With +90 % from a mod and +80 % from a conditional source: 6 projectiles as
before, damage factor 1 + 1.7 = **2.7** on each. Corecracker "Normal Attack": reload [4.363716, 6.363716], count 26, ρ =
0.685718; "Alt-Fire" (BD0 0.1, `BurstReloadDelay` 1): shots 0, 0.1, ..., 0.7, reload [1.7, 3.7], count 48, EFR 8.510656, ρ =
0.254054.

**TV-06-61 Arbucep multishot (E-6.39).** +100 % from a mod and +60 % from Primary Blight's stacks (illustrative): one
volley stays six rockets and six explosions for 6 rounds; factor **2.6** on each: "1st Attack" 16 → 41.6 Blast, its
explosion 114 → 296.4.

**TV-06-62 Stug (E-6.36).** FR0 4, Mag 20, R0 2.0, all shots at one spot, base damage without mods.
(a) MS 1: blobs detonate at 2.25 and 4.75 with 10 stacks, **750** each; embed ticks at 0, 1, 2 with 1, 5, 9 stacks: 4, 20,
36, and the same from 2.5; 1,620 per magazine; reload [5.0, 7.0]. (b) With X = 175: detonations **925**, ticks 179, 195,
211; 3,020 per magazine. One stacked blob of 10 shots gives 1,510, ten separate blobs 10 × (250 + 2 × 179) = 6,080.
(c) MS 2: 5 shots per blob: detonations at 1.0, 2.25, 3.5, 4.75; one tick of 8 per blob; 3,032 per magazine. (d) MS 1.5
(EV): 7 shots reach 10.5, counted as 10: detonations at 1.5 and 3.25; the last 6 shots give 9 stacks, which detonate at
6.25 (4.75 + 1.5) for 675. (e) Incarnon form, 120 rounds: 24 detonations at 1.0, 2.25, ..., 29.75 with 5 stacks, 200 each
(375 with X = 175; alternative reading 1,000 and 1,175), one tick of 50 (225) per blob, 5 secondary projectiles each.
(f) Charged alternate fire (CT0 2.0, c 10): 2.0, 4.25, reload [4.5, 6.5], 8.5, ...; count 6, 750 each. (g) Gauge: 1 charge
per hit and 1 per detonation reach 30 charges with the 28th shot, at 8.75 s. Alternative, separate blobs (OQ-639): 2
charges per shot, so 15 shots; the last at 3.5 s, its detonation at 5.0 s.

**TV-06-63 Incarnon full cycle (E-6.35, Phenmor).** Normal form SEMI FR0 3, Mag 30, R0 2.8, MS 1, T-03 = head; Mag_inc 408,
g_inc 34: h_fill = 12, N_fill 12, T_fill 3.666667; T_sw 2.8; T_form 49.526461: T_full = **58.793127** s, 84.2385 % of it in
the form; `dps_sustained` = (12·D_n + 408·D_form) / 58.793127. With "Incarnon Efficiency" (g' 51): 8 hits, T_fill 2.333333,
T_full 57.459794. Hits to fill of other weapons: Vectis 5, Gorgon 30, Felarx 30 (with the perk 20), Laetum 12 (8), Onos 12
(8). T-03 = body: not available.

**TV-06-64 Refund and instant reload (E-6.37).** (a) Strun "Galvanic Reload", target with Electricity: c_net = 1 − 0.4 =
0.6; Mag 6: 10 shots per magazine instead of 6, reload [4.0, 7.75], count 30, ρ = 0.516129 instead of 0.390244. (b) Furis
"Executioner's Fortune", Mag 35, headshots, MS 1: q = 0.1, N_ir = (0.9^(−35) − 1)/0.1 = 389.495756, c_net 0.08986, ρ =
0.965303 instead of 0.714286. MS 1.6: q = 1 − 0.9 × 0.94 = 0.154, N_ir 2,255.631355. Body hits: q = 0, c_net 1.
(c) Lato "Exact Penance", Mag 15, 10 % of the shots kill: q = 0.05, N_ir 23.16939; no kills entered: 15 in every T-02
mode (u = 1, the default of 5.9, would give q = 0.5 and N_ir 65,534).

---

## 17. Review notes

Two verifier reports were checked against the cached sources; every issue was applied, some in a different form than
proposed. Where a proposed fix was not taken as written:

- Whole-magazine test `cost0 ≥ Mag0 > 1` (proposed alternative): not adopted; it misclassifies Kuva Hek "Alt-Fire",
  an ordinary cost-4 shot (`W:Kuva_Hek` L36-40); the hand list is used, with a data-build report of the test.
- Sepulcrum "Lock-On Mode" precedence (proposed: whole-magazine list beats AmmoCost 0): not adopted; the current page
  says the alt-fire uses no ammo and needs a kill gauge (`W:Sepulcrum` L16-18), so it is gauge-gated (D-611).
- Parent fallback "link an orphan AoE to the nearest earlier AoE with AmmoCost": not adopted; it would make Balefire
  Charger "Charged Shot" a child of "Uncharged Shot"; orphan AoE attacks are firing attacks, Stug's explosions use
  overrides.
- Random-trigger effects as "deterministic on/off windows" (alternative): not adopted; constant uptime by effect kind
  (5.9) keeps one schedule for EV and MC.
- Duplex: the overview decision (per-shot FR, OQ-012) is kept, because a topic document cannot change it; the
  precedence-based switch is a proposal (OQ-012, D-608) with both readings in TV-06-31. (Superseded in the follow-up
  round below: the overview adopted the switch.)
- Pax Charge kitgun test vector: not added; its recharge rate is a `04` catalogue value not yet fixed.

Follow-up round (2026-11-24), applying what the other documents' revisions asked of this one:

- Radial Part rule (overview E-7, `02` E-2.10): `aoe_radial` now selects E-7's radial branch (body part's P and h,
  `P_body·(1 − ΣBP)·M_son`) instead of `Part = 1` (§1, §3, 9.6, EC-06-36).
- Zymos (`02` §4.10, OQ-625): 9.6 describes the exception as `02`'s attack flag `radial_parent_part` (parent instance's
  part record; radial otherwise, no ΣHS), as `02` E-2.10 does; the stun gate of E-6.24 reads `05`'s new `cc_immune`
  field instead of a flag that did not exist.
- Duplex (overview OQ-012, D-608): new class DUPLEX, two shots per capped sequence (4.2, E-6.3, E-6.10, E-6.11,
  E-6.12, E-6.26, E-6.28, TV-06-31); the register row is now `Compat` because the engine no longer matches the
  inspiration's per-shot rate.
- Sustained metrics (overview 4.1, 4.2; OQ-620 closed): spool weapons use the walked magazine for N_mag, T_cyc and ρ;
  beams use η_rmp; the Kohm family adds η_pel, which the overview's spool rule implies because its pellet count spools
  too (10.2-10.4, TV-06-06, TV-06-07, TV-06-30, new TV-06-45, all recomputed with python3).
- Time grid (overview CD-14, `08` E-8.0a, `03` request): E-6.11 and every time test of this document compare grid
  values; ε = 1e-9 remains only in ammo and magazine arithmetic, which is not a time test (new TV-06-44).
- Uncatalogued conditional lines (`04` §5.3): adopted for this document's buckets (section 5 lead).
- Overview toggles adopted from OQ-619 and OQ-623 (T-38 to T-42) are wired into 5.8, 5.9, 6.6, 6.7, 7.2 and E-6.24;
  OQ-619 to OQ-623 are closed.
