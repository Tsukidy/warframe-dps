Status: reviewed (spec)

# Damage-calculation spec, part 04: conditional bonuses and buffs

This document owns the Condition-Overload family (the CO term of stage ST-4, its per-attack behaviour catalogue,
the CO base and ratio, the multipliers the additive CO form omits, `G_F`), the membership of the "other
multipliers" bucket `G` and its default rule, the condition model behind toggle T-02, the catalogue of every
non-mod-slot damage source (arcanes, ability buffs and Helminth values, target vulnerabilities, auras and Coaction
Drift, archon shards, focus, companion and squad buffs, set bonus effects), the conditional mods, extra hits (E-14)
including Melee Duplicate, stealth and finishers, the riven stat-to-bucket mapping and value formula, and the custom
stats of overview section 6.3. It defines **values, conditions and bucket placement**; the arithmetic of each bucket
belongs to the bucket owner named in [00-overview.md](00-overview.md) section 3.1a.

Related documents: [00-overview.md](00-overview.md) (master; notation, E-1 to E-15, register, toggles),
[01-damage-composition.md](01-damage-composition.md) (base vector, `A`, elements, faction, quantization),
[02-crit-status-multishot.md](02-crit-status-multishot.md) (crit, body part, status chance, proc rolls),
[03-status-effects.md](03-status-effects.md) (status effects, distinct-status count `n`, DoT tick E-13),
[05-enemies.md](05-enemies.md) (enemy side, vulnerability stage, armor strip E-15),
[06-ranged-firing-model.md](06-ranged-firing-model.md) (schedules, charge, falloff, first/last shot),
[07-melee.md](07-melee.md) (stances, combo, heavy attacks, stance CO ratio data),
[08-evaluation-and-outputs.md](08-evaluation-and-outputs.md) (EV and MC algorithms),
[09-build-rules.md](09-build-rules.md) (legality, slots, rank scaling, set counting, riven ranges).

Contents:

- [1. Scope, stages, inputs and outputs](#1-scope-stages-inputs-and-outputs)
- [2. The Condition-Overload family](#2-the-condition-overload-family)
- [3. Multiplier membership: G_F and G](#3-multiplier-membership-g_f-and-g)
- [4. Condition model (T-02)](#4-condition-model-t-02)
- [5. Effects catalogue](#5-effects-catalogue)
- [6. Extra hits (E-14) and Melee Duplicate](#6-extra-hits-e-14-and-melee-duplicate)
- [7. Stealth and finishers](#7-stealth-and-finishers)
- [8. Rivens: stat-to-bucket mapping and value formula](#8-rivens-stat-to-bucket-mapping-and-value-formula)
- [9. Set bonus effects](#9-set-bonus-effects)
- [10. Custom stats (overview 6.3)](#10-custom-stats-overview-63)
- [11. Worked examples](#11-worked-examples)
- [12. Edge cases](#12-edge-cases)
- [13. Inspiration differences](#13-inspiration-differences)
- [14. Open questions](#14-open-questions)
- [15. Test vectors](#15-test-vectors)
- [Review notes](#review-notes)

---

## 1. Scope, stages, inputs and outputs

### 1.1 Scope (overview section 7.1, row `04`)

Owns: CO family (sources, catalogue per attack with behaviour, ratio and exclusions, `G_F` membership, timing,
sequential-pellet counting rule (which earlier instances count, E-4.2), stance ratio formula, CO in DoT seeds); `G`
membership and the default rule; condition model (classes of T-02, triggers, stacks, durations, decay); Galvanized
and other conditional mods; weapon and warframe arcanes; ability buffs and Helminth values (Strength at the caster);
target vulnerabilities and debuff abilities (catalogue; stage math in `05`); auras and Coaction Drift; archon shards;
focus; companion and squad buffs; extra hits (E-14) including Melee Duplicate; stealth and finishers; riven
stat-to-bucket mapping and the riven value formula; set bonus effects; custom stats (6.3).

Not: legality of builds (`09`: slots, duplicates, Helminth slot restriction, riven legality and ranges, set counting,
rank scaling), the enemy-side formula (`05`: vulnerability stage, armor strip arithmetic), status-effect values and
the DoT tick formula (`03`), proc rolls and crit arithmetic (`02`), stance data tables (`07`), the EV expectation of
the CO counts n_j and n_COL,j (`08` E-8.10).

Stages: ST-4 (the CO term `C`, `co_behavior`, `co_ratio`, `G_F`), ST-5 (`G` membership; the melee-projectile
weapon-damage bucket), the stealth term inside `c_k` (E-12), E-14. Every other bucket receives **sources** from this
document and applies them with its owner's arithmetic.

### 1.2 Citation keys

As overview section 0.2. Additional keys: `M:Arcane` = wiki `Module:Arcane/data` (cached JSON
`research/external/cache/poc/out/Arcane_data.json`, read 2026-11-23). Pages fetched for this document and added to
`research/external/cache/wiki/`: `W:Kunai_Incarnon_Genesis` and `W:Phenmor` (2026-11-23); in review (2026-11-23):
`W:Prowl`, `W:Crystallize`, `W:Shroud_of_Dynar`, `W:Enraged`, `W:Champion's_Blessing`, `W:Smoke_Shadow`,
`W:Primal_Rage`, `W:Double_Tap`, `W:Deadly_Maneuvers`, `W:Maiming_Strike`, `W:Sea_Snares`, `W:Hakchum`,
`W:Splinter_Storm`, `W:Sentient_Wrath`, `W:Death's_Harvest`, `W:Webbed_Embrace`, `W:Firing_Line`,
`W:Secondary_Surge`, `W:Shadow_Haze`, `W:Ballistic_Bullseye`, `W:Hunter_Synergy`, `W:Merulina_Guardian`,
`W:Reinforced_Bond`, `W:Combo_Fury`, `W:Napalm_Grenades`, `W:Hunter's_Bonesaw`, `W:Dread_Incarnon_Genesis`,
`W:Gotva_Prime`, `W:Sagek_Prime`, `W:Polarize`; in the three-critic review (2026-11-24): the passive pages of Zephyr,
Nyx, Yareli, Styanax, Mesa, Dante and Banshee (`W:<Frame>/Abilities/Passive`, cached as
`<Frame>__Abilities__Passive.wiki`). `M:Mods` = wiki `Module:Mods/data` (cached JSON
`research/external/cache/poc/out/Mods_data.json`, field `Description`). `Module:Weapons/data` (cached `Weapons_data_*.json`) is the join key
of the CO catalogue (§2.14).

`rev n` behind a page name is the revision id of the wiki page as it was read (2026-12-28 to 2026-12-30, Hotfix
45.0.5.1). `WF`, `PB22` and `PB23` are the community sheets of overview section 0.2; `r` is the row.

### 1.3 Inputs

| Symbol | Owner | Use here |
|---|---|---|
| `base[t]`, `base_total` (B'), `base_ref` (B_ref), `incarnon_flat` (X) | `01` | Y (E-4.3); CO base |
| `sum_base_dmg` (A), `sum_faction` (F), `ratio_q[t]` (q_t) | `01` | Y; E-14 |
| `strength` (Str) | the build's Strength sources (T-33 `derive`, the default; §4.4, §5.14) or T-20 (T-33 `manual`) | exalted CO base exceptions, self-cast buffs |
| Strength mode, ally caster Strength, Strength at cast per snapshotting buff, self-cast Ability Duration Dur_e | T-33 | Str_e, Str_cast,e, Dur_e (§4.4) |
| state of the player, the target and the loadout (SI-01 to SI-06) | `10` §4.1 | conditions of classes (a) and (c) (§4.1, §4.3) |
| behaviour fields BP-03 (`compression_mode`), BP-04 (`compression_radius`), BP-09 (`damage_buckets`) | `10` §2.2, §3.4 | §3.1, §3.4 |
| caster of T-13 (Roar) | T-37 | `caster` field (§4.2, §4.4); T-14 … T-16 are always `self` |
| `n_distinct` (n) definition; `stacks[s]` (n_s); `stack_cap[s]` | `03` | C (E-4.1) |
| `proc_weight[s]` (w_s), `sc`, `ms`, `forced_procs[s]` (φ_s), `crit_tier` (k), `cd` (CDM), `part` | `02` | E-4.2, E-14, E-7.1 |
| `combo_mult` M(c), `stance_hit_mult` S_j, stance CO ratio r_in, heavy flags | `07` | E-4.6, conditions of class (b) |
| `falloff(d)` Φ, first/last-shot marks, shot schedule, parent links `parent(a)` (E-6.23) | `06` | G_F, G, condition events, §2.5 defaults |
| data attack names (`AttackName`, `ShotType`, `AttackParentIndex`) | data pipeline (`Module:Weapons/data`) | §2.14 join |
| target health fraction (layered pass), enemy faction, status immunities | `05`, `08` | class (a) conditions |
| toggles T-02 to T-19, T-26 | `00` §6 | everywhere |

### 1.4 Outputs and symbols added

Outputs: `sum_co` (C), `co_behavior`, `co_ratio` (ρ_co), `mult_final_omitted` (G_F), `mult_other` (G),
`extra_hit_frac` (p_xh), `stealth_bonus` (SDB), `vuln` sources (V), and the source lists of every other bucket.

Symbols added (prefixed by domain word as required by overview section 0.3):

| ID | Symbol | Unit | Meaning |
|---|---|---|---|
| `co_per_status` | b_co | bonus per status | Σ of per-status CO-family bonuses (CO mod, Galvanized, Cedo, Incarnon per-status perks, custom `base_per_status`) |
| `co_per_cold` | b_cold | bonus per Cold stack | Σ of per-Cold-stack bonuses (Secondary Shiver) |
| `co_cond_sum` | C_cond | bonus | Σ of CO-family bonuses gated by a target condition (Kunai, Dread low-health perks, Shattering Frost) |
| `co_ref` | – | enum `self`, `parent`, `uncharged`, `fixed` | what the catalogue's CO base refers to (§2.6) |
| `co_base_abs` | B_co^abs | HP | absolute CO base, not scaled by Str or progenitor (`co_ref = fixed`) |
| `co_base` | B_co | HP | CO base used by the adding form (E-4.3) |
| `co_omit` | – | set | per-attack multipliers that the CO term does not take (`combo`, `body part`, `stance`); their product is the factor O of overview E-11 |
| `co_dot_mode` | – | enum `seed`, `exclude`, `per_tick` | whether a DoT seeded by this attack carries the CO term (§2.13) |
| `level` | – | enum (`10` §3.2) | evidence level of the attack's CO behaviour and ratio: how the value is known (measured, reading, verdict, listed, rule, guess, conflict …); the flagged levels are marked in the UI |
| `co_stance_ratio` | r_in | factor | per stance input CO effectiveness (data from `07`) |
| `co_n_pellet[j]` | n_j | count | distinct statuses seen by instance j of a shot (pellet, merged tick, derived or child instance; E-4.2) |
| `damage_buckets` | – | enum `standard`, `two_bucket`, `single_bucket`, `universal_only`, `melee_only`, `no_base_mods` | field BP-09: weapon-damage bucket rule of an attack (§3.4); `mproj_mode` in §2 and in `01` is the same field |
| `mproj_melee_dmg` | A_m | bonus | melee-damage bucket of `two_bucket`, `single_bucket` and `melee_only` attacks (the members of A that apply to melee) |
| `mproj_weapon_dmg` | A_w | bonus | universal weapon-damage bucket of `two_bucket`, `single_bucket` and `universal_only` attacks |
| `compression_mode` | – | enum `multiplicative`, `additive`, `none` | field BP-03: where the bonus of Primary Compression enters (E-4.24) |
| `compression_radius` | R_read | m | field BP-04: the modded radius that Primary Compression reads (E-4.24) |
| `compression_bonus` | b_pc | bonus | damage bonus of Primary Compression (E-4.24) |
| `cond_uptime[e]` | u_e | fraction | user uptime of a class (c) or (u) effect (default 1) |
| `cond_stacks[e]` | m_e | count | live stacks of effect e |
| `cond_hits[e]`, `cond_resets[e]` | h_e, b_e | count | hit units and reset-event units since the last reset (Secondary Enervate, E-4.21) |
| `buff_dur[e]` | Dur_e | factor | Ability Duration of the caster of buff e (default 1.0) |
| `buff_str[e]` | Str_e | factor | Ability Strength of the caster of buff e (default: the build's Strength per T-33 for self-cast, 1.0 for squad) |
| `str_read[e]` | – | enum `snapshot`, `dynamic`, `unknown` | when buff e reads the Strength of its caster (§4.4) |
| `str_cast[e]` | Str_cast,e | factor | Strength at the cast of a `snapshot` buff or exalted weapon e, fixed for the window (E-4.10) |
| `stack_scope` | – | enum `weapon`, `loadout` | whether an effect that sits on several weapons keeps one stack count per weapon or one for all (§4.1) |
| `xh_type`, `xh_forced` | e_xh | DamageType, bool | type of an extra hit and whether its proc is forced; p_xh,e is the overview's `extra_hit_frac` for source e |
| `dup_chance` | p_dup | fraction | Melee Duplicate chance per tier-1 crit (rank r: 0.25 + 0.15 r) |
| `riven_value` | v | fraction | riven trait value (E-4.18) |
| `riven_coeff`, `riven_layout_mult`, `riven_quality` | b, L, W | –, factor, factor | riven formula terms |
| `vuln_mult[i]`, `vuln_add` | V_mult,i, ΣV_add | bonus | multiplicative and additive-group vulnerability entries (stage in `05`) |
| `fin_class_mult` | M_class | factor | finisher class multiplier (data `07`, E-4.17) |
| `fin_valence_mult` | M_valence | factor | 1; alternative 0.5 for weapons with a valence bonus, a bug that the wiki took to be fixed on 2026-12-29 (E-4.17) |
| `fin_ratio_q[t]` | q'_t | dimensionless | finisher composition with halved elemental and physical bonuses, quantized (E-4.17) |
| `aff_hit` | H_aff | HP | Melee Afflictions averaged seed (E-4.20) |
| `enervate_cc_mean` | CC̄_E | fraction | EV mean Secondary Enervate bonus (E-4.21) |

### 1.5 Value conventions

All values are fractions at **maximum rank** unless a column says otherwise; this document stores `x_max` and the
condition model of every effect. The per-rank value `x(r)` is `09` E-9.13 (default
`x(r) = x_max·(r + 1)/(R_max + 1)`, `F:mods` §3, §11), and the per-rank exceptions (affine rules, explicit tables,
rank-gated lines, for mods and arcanes alike) are `09`'s table X-RANK, the single owner of that list (OQ-925 of `09`).
Every effect that X-RANK names carries the matching `rank_rule` (§4.2) in the curated effects data; this document keeps
no exception list of its own. Values quoted below at another rank (Melee Duplicate `0.25 + 0.15·r`, Secondary
Enervate's `r + 1` big crits, Secondary Surge's cap `2.00 + 1.00·r`, Melee Doughty's `0.5 + 0.1·r`) restate X-RANK.
Proportional cases that only look special: Primary Frostbite's stack cap (40 procs) is the same at every rank, so only
the per-stack values scale; Arcane Bellicose's cap is `12·(r + 1)` % (proportional).

"× Str" means the listed value is multiplied by the **caster's** Ability Strength (§4.4). "UNVERIFIED" follows
overview section 0.1.

---

## 2. The Condition-Overload family

### 2.1 Sources

All entries are one internal effect: they add with each other into `C` (`W:Condition_Overload_(Mechanic)`
§Sources, "internally considered the same effect"; `F:addmul` §1.1). Condition class per §4.1.

| Source (slot) | Contribution to C | Stacks, duration | Class | Source |
|---|---|---|---|---|
| Condition Overload (melee mod) | `0.80 · n` | – | (a) | `W:Condition_Overload`; 1.20 → 0.80 in U30.5; exponential before U26 |
| Galvanized Aptitude (rifle) | `0.40 · m · n` | m ≤ 2 stacks on kill, 20 s, lose one stack per timeout | (a) × (c) | `W:Galvanized_Aptitude`, `F:mods` §6.1 |
| Galvanized Savvy (shotgun) | `0.40 · m · n` | m ≤ 2, 20 s | (a) × (c) | `W:Galvanized_Savvy` |
| Galvanized Shot (pistol) | `0.40 · m · n` | m ≤ **3**, **14 s** | (a) × (c) | `W:Galvanized_Shot` |
| Secondary Shiver (secondary arcane; also archgun bottom slot) | `0.45 · n_COL` | per Cold stack on the target, up to the Cold cap | (a) | `W:Secondary_Shiver`; `M:Arcane` |
| Shattering Frost (Koumei decree) | 0.80 / 1.60 / 2.40 by decree level | target "affected by Cold Status" (Decision: any live Cold stack; UNVERIFIED, OQ-402) | (a) | `W:Decree` lines 71-75 ("Deal +80/160/240% damage to enemies affected by Cold Status"; "Has the same behavior as Secondary Shiver"); the CO Mechanic source list (line 39) says "+80% vs Frozen, upgradeable to +240%" (alternative, OQ-402) |
| Cedo, Cedo Prime (weapon innate) | `0.60 · n` | – | (a) | `W:Cedo` §Notes |
| Dual Toxocyst Incarnon, Evo 2 "Carnage Reign" | `0.33 · n` while the player's maximum energy is ≥ 200 | – | (a) | CO Mechanic §Sources; the energy condition is not in the game's text: `W:Dual_Toxocyst_Incarnon_Genesis` §Evolutions (revision 2839231): "unlisted requirement of 'With Energy Max ≥ 200'" |
| Lato Incarnon, Evo 4 "Carnage Reign" | `0.40 · n` | – | (a) | idem |
| Latron Incarnon, Evo 2 "Swift Punishment" | `0.30 · n` while the player's sprint speed is ≥ 1.1 | – | (a) | CO Mechanic §Sources; `W:Latron_Incarnon_Genesis` §Evolutions (revision 2815036): the text says 1.2, "the effect only requires 1.1 or higher" |
| Angstrum / Despair / Zylok / Soma Incarnon "Fatal Affliction" | `0.40 · n` | – | (a) | CO Mechanic §Sources |
| Burston, Burston Prime Incarnon, Evo 4 "Fatal Affliction" | `0.40 · n` | – | (a) | `W:Burston_Incarnon_Genesis` §Evolutions (revision 2817705): "+40% Direct Damage per Status Type affecting the target"; missing in the CO page's source list |
| Sicarus, Sicarus Prime Incarnon, Evo 2 "Feigned Retreat" | 0.40 while target health < 50 % (plus flat X = 50 / 40) | – | (a) | `W:Sicarus_Incarnon_Genesis` §Evolutions (revision 2822006): "additive with mods such as Hornet Strike but does not take into account the Base Damage increase from this perk", which is the adding form of E-4.3; missing in the CO page's source list |
| Kunai / Mk1-Kunai Incarnon, Evo 2 "Swift Conclusion" | **2.00** while target health < 50 % (plus flat X = 70 / 80) | – | (a) | `W:Kunai_Incarnon_Genesis` (perk table: "+200 %"; "additive with Galvanized Shot in both forms"). The CO Mechanic source list says +100 %; the per-perk page wins (overview §1.4 rule 3) |
| Dread Incarnon, Evo 2 "Hitman's Opportunity" | 1.00 while target health < 50 % (plus flat X = 70) | – | (a) | CO Mechanic §Sources; `W:Dread_Incarnon_Genesis` (fetched 2026-11-23): "Increase Base Damage by +70", "+100% Damage to enemies below half Health", which "ignores the base damage increase from the same perk, the 2x damage from the charged shot (Primary Fire only) and Galvanized Aptitude's damage bonus" (consistent with an adding CO-family term on the charged shot, ρ_co = 0.5, flat excluded). On the `multiplying` Incarnon form (row 36) the same note conflicts with the general multiplying rule (flat included): §2.4 Decision `cond_flat_excluded`, OQ-442 |
| Custom stat `base_per_status` (T-26) | `x · n` | – | (a) | overview §6.3 |

Not in the family (ordinary bonuses in their own bucket, catalogued in §5): Galvanized Chamber, Diffusion, Hell,
Scope, Crosshairs, Acceleration, Steel, Elementalist, Reflex; Lavos Catalyze (exponential, radial, ability damage)
(`F:addmul` §1.1). Archguns receive only Secondary Shiver and Shattering Frost (`W:Condition_Overload_(Mechanic)`
§Archguns, "as of U43"; unchanged in revision 2838812 of 2026-12-27).

In the family but out of scope: "Cull the Weak" (+60 % per status type), a mod for the claws of beast companions
(`W:Cull_the_Weak`; `00` §1.2 covers robotic companion weapons only).

### 2.2 The sum C

```text
E-4.1  CO-family sum for one damage instance of attack a
  C      = b_co · n  +  b_cold · n_COL  +  C_cond
  b_co   = Σ per-status entries of §2.1 that apply to a's weapon        (0 on archguns)
  b_cold = 0.45 per equipped Secondary Shiver (rank 5)
  n      = distinct statuses on the target before this instance (definition 03; count source T-05)
  n_COL  = live Cold stacks on the target before this instance, 0 .. stack_cap[COL]; Cold procs of earlier pellets of
           the same shot count (the CO rule of §2.3, not the sibling-debuff rule of CD-04; Decision, UNVERIFIED, OQ-433)
  C_cond = Σ condition-gated entries (Swift Conclusion 2.00, Hitman's Opportunity 1.00, Feigned Retreat 0.40,
           Shattering Frost) whose condition holds before this instance
  Shattering Frost reading (Decision, OQ-402): one fixed term s_SF ∈ {0.80, 1.60, 2.40} while n_COL ≥ 1
           (alternatives: only while Frozen; s_SF per Cold stack like Secondary Shiver)
```

Per T-02 (§4.3):

| T-02 | n | n_COL | C_cond |
|---|---|---|---|
| `none` | – | – | C = 0 (every class (a) entry off) |
| `all_max` | per T-05 (`expected`: target state; `manual(N)`) | target state (expected in EV, live in MC) | every condition true |
| `simulated` | per T-05 | target state | condition from the target state; health thresholds only in the `layered` pass (§4.3) |

- `n_COL` always comes from the target state, per Cold stack (`W:Secondary_Shiver`; D-060).
- Galvanized stack count m follows the condition model (class (c) on-kill, default max under `all_max` and under
  `simulated` with default uptime; §4.3).
- `C` is a scalar per instance; it never changes the quantized composition `q_t` (overview E-11 note, OQ-002).
- n is the count of `03` E-3.12 over the 21 status types of `00` §2.2. Knockdown and Lifted exclude each other, so n is
  at most 20 (`W:Condition_Overload_(Mechanic)` §What Counts As A Status Effect; OQ-408, closed).

Source: `W:Condition_Overload_(Mechanic)` §Sources, §What Counts As A Status Effect; `W:Secondary_Shiver` §Notes
("Bonus is additive to damage per status type from Galvanized Shot").

### 2.3 Timing and sequential pellets

Rules (CD-04 applied to C; `F:addmul` §1.2):

1. A status applied by an instance does not count for that instance (nor for the DoT it seeds).
2. Pellets of one shot are **sequential**: pellet j sees the statuses applied by pellets 0 .. j − 1 of the same shot
   (`W:Galvanized_Aptitude` §Notes worked example `265 + 345 + 425 = 1035`). Gunblade pellets likewise
   (`W:Condition_Overload` §Notes). Pellets do **not** see each other's debuffs (CD-04).
3. Beams: one merged instance per tick (CD-10); n is read before the tick.
4. Melee Duplicate's copy is a later instance of the parent's shot (`03` §7.1 P4a, which owns the order): its CO
   count n and n_COL include the procs of the parent and of the parent's extra hits (rule 2 applied to derived
   instances), while every debuff it reads comes from σ_S, the target state before any proc of the shot (CD-04;
   E-4.15) (Decision, UNVERIFIED, OQ-419).
5. Extra hits do not recompute C: E-14 starts from the parent's finished damage, which already contains its CO term.
6. Before U31.1.6 multishot multiplied the CO bonus per pellet; fixed (`W:Galvanized_Shot` patch history). The
   engine has no per-pellet multiplication.

```text
E-4.2  CO counts of instance j of a shot S (the rule; MC reads it from the live state, 08 takes its expectation)
  before j  : the instances of S that precede j in the order of 03 §7.1 P4a: pellets 0 .. j − 1 (merged beam
              ticks, CD-10), each followed by its extra hits (E-4.13) and its Melee Duplicate copy (E-4.15); the
              radial and zero-delay child instances of S come after all pellets (03 OQ-334)
  n_j       = number of countable, non-immune status types s (definition and cap 03 E-3.12) that are present in σ_S
              (external statuses of T-06 / T-43 included) or delivered by at least one instance before j, from any
              source of 02 E-2.12 to E-2.17b (rolled, forced and stance procs, Impact-triggered procs, Hunter
              Munitions, Internal Bleeding, Hemorrhage, Magnetic Welt, Secondary Encumber on the instance it lands on
              (02 E-2.17), Debilitate, Cryogenic) and the procs of the extra hits of earlier instances, which land
              before the next pellet (a forced-proc extra hit's type e_xh; Xata's Whisper's rolled Void proc, E-4.14)
  n_COL,j   = min(cap_COL, n_COL(σ_S) + Cold procs delivered by the instances before j)          (Decision, OQ-433)
  random pellet count (n_pel = n or n + 1 with f = frac(MS)): pellet n exists with probability f; its procs and its
              CO term count only when it exists:  E[Σ_j C_j] = Σ_(j < n) E[C_j] + f·E[C_n]       (C is linear in n)
  EV        : the expectation of n_j and n_COL,j is 08 E-8.10, its sole owner (overview 7.2): per-instance proc
              probabilities A_s of 02 E-2.18 (the event's single Encumber proc lands on instance i with probability
              e_i of 02 E-2.17), the existence weights of the instances, the cap, and the distribution of the live
              Cold count together with the Cold procs of earlier instances; this document states no EV form
  MC        : reads n_j and n_COL,j from the live state per instance, in the order above
```

This document owns the rule (which earlier instances count); `08` E-8.10 is the single owner of its EV expectation,
for n_COL,j as well (the earlier Poisson form of the Cold term written here is withdrawn: `08` uses the E-8.3 form,
certain part plus a random part with the exact probability of zero, TV-08-31).
The pellet-0 attribution of Secondary Encumber that an earlier version of E-4.2 made (Decision) is withdrawn: `02`
owns per-instance proc expectations and puts the event's Encumber proc on instance i with probability e_i, and `08`
follows it (alignment requested in `08` OQ-810). TV-04-08 checks E-8.10 in the case without forced procs or Encumber,
where both forms agree.

### 2.4 The three behaviours (refines overview E-11)

```text
E-4.3  Base scalar Y of one instance of attack a (ST-4; overview E-11)
  Y0          = B'·max(0, 1 + A)                  (clamp 01 E-1.11; melee projectiles: the mproj_mode forms of
                                                   01 E-1.11 and §3.4, each factor clamped)
  none        : Y = Y0·G_F
  multiplying : Y = Y0·(O + ρ_co·C)·G_F           ρ_co = 1 on every multiplying row except the Tenet Agendus disks (0.2)
  adding      : Y = Y0·G_F·O + B_co·C
  then        : Y ← max(0, Y)
  B_co = B_co^abs                    if co_ref = fixed     (not scaled by Str, progenitor or flat)
       = ρ_co·B_ref                  otherwise             (B_ref includes the progenitor, excludes the Incarnon flat X)
  G_F  = Π of the members of §3.1 that apply to the instance
  O    = Π of the multipliers named in co_omit(a), 1 for an empty set. A multiplier in O is applied here only, not
         again in G_F, G or Part. The stance multiplier S_j is no factor of O: when co_omit names it, B'_j keeps it,
         and the CO part takes B_ref,j = B_ref and r_in = 1 in place of the values of E-4.6

  multiplying, flag cond_flat_excluded (Dread Incarnon form, row 36; Decision, UNVERIFIED, OQ-442):
                Y = [ B'·max(0, 1 + A)·(1 + C − C_x) + B_ref·max(0, 1 + A)·C_x ]·G_F,  then Y ← max(0, Y)
                C_x = the C_cond entries whose perk excludes the flat (Hitman's Opportunity 1.00 below 50 % health);
                every other CO-family entry keeps the general rule (B', flat included)
```

`B_co^abs` for the `fixed` rows is no exception to E-11: it names the catalogue ratio, and a fixed base is the
catalogue's statement that the ratio is relative to a constant (Noctua, Artemis Bow, Sporelacer).

**The Tenet Agendus disk (rows 165, 166; AC-67).** It is `multiplying` with ρ_co = 0.2 and `co_omit = {combo}`. The page
says of both rows "Also does not factor Melee Combo or Stance multipliers" (`W:Condition_Overload_(Mechanic)` §Melees,
revision 2838812), and the comment of edit 2838709 says that this is about the CO part; the disk itself is "affected
normally" by the combo (`W:Tenet_Agendus` §Tips). With the combo multiplier M(c) in O and G' for the rest of
G, `Y·G = B'·max(0, 1 + A)·G_F·G'·(M(c) + 0.2·C)`. The stance is not in `co_omit`: the 2880 of the data is 576 times the
heavy factor 5 (`W:Tenet_Agendus` §Characteristics, revision 2838708), and 0.2 = 1/5 already takes that factor out of the
CO part. Naming the stance as well would remove it twice. Which damage bonuses enter A here is §3.4 (TV-04-34, TV-04-49;
IGT-42 is a check only).

**Extra pellets of Tenet Detron "Normal Attack" (row 114; AC-64).** Pellets that multishot adds beyond the innate ten
(j ≥ 10) are pellets of the plain Detron: damage 40, crit chance 4 %, crit multiplier 1.5, status chance 9 % per pellet.
Their CO base stays Tenet Detron's own B_ref (26 plus progenitor), so the CO part is not weaker, it only looks like 26/40 =
65 % beside the larger base ("Condition Overload effects continue to scale off of Tenet's 26 damage rather than Detron's
40", `W:Tenet_Detron` §Bugs, revision 2796822). Pellets 0 to 9 and the alt-fire "Burst Shot" are normal. The progenitor
bonus also applies to the 40 (`WF` r320, a first-hand verdict without a number). The replacement is field BP-19 (`10` §2.2,
value `donor`; BP-18 selects the pellets), level `known_bug`, with the attack's own stats as the intended value (`10`
§3.3). E-4.3 itself has no term for it (TV-04-35; IGT-57 is a check only).

What the adding form omits from the CO term, exhaustively:

| Omitted | How the engine does it | Source |
|---|---|---|
| the base bucket A | CO term is `B_co·C`, no `(1 + A)` | CO Mechanic §Math ("omits +X% Damage in the recalculation") |
| every G_F member (§3.1) | G_F multiplies only the first term | idem, list of "ignored" multipliers |
| the Incarnon flat X | `B_ref` instead of `B'` | idem ("Base Damage increases from Incarnon Genesis Evolutions"); `W:Braton_Incarnon_Genesis` §Known Bugs |
| bow charge scaling | `ρ_co` from the uncharged (or partially charged) reference value (§2.7); the charge itself is in the data attack's damage (`06`), so no separate charge factor exists | CO Mechanic catalogue rows "only applies to base (uncharged) damage" |
| some stance multipliers on multi-hit inputs | r_in (E-4.6) | CO Mechanic §Stances |
| melee combo on `no_combo` attacks | `co_omit = {combo}`: M(c) is in O | catalogue rows Argo & Vel, Arum Spinosa, Quassus Prime; also on the `multiplying` Tenet Agendus disks |
| body part and stance multiplier on Innodem | `co_omit = {body part, stance}` | `W:Innodem` §Bugs (revision 2824288): the page's formula puts the location and stance multipliers on the damage term only, for projectiles and direct hits (AC-69) |

What the adding form does **not** omit: the elemental and physical composition `q_t` (stated by the melee formula
`Total = Base × [1 + DamageMods + CO × n] × (1 + ElementalMods)`, `W:Condition_Overload` §Notes, and consistent with
the Zhuge Prime quantization note, EC-04-16), faction `(1 + F)`, every `G` member (beam ramp-up included: the page
lists range falloff as omitted "but not Beam ramp-up"), body part, crit and the enemy side. For crit this is measured:
readings of April 2023 on critical hits equal (base part + CO part) × crit multiplier (`PB23` Primaries; AC-197):

| Reading | (base + CO) × crit | Read | If the crit left the CO part out |
|---|---|---|---|
| Daikyu "Charged Shot", r40 | 755 × (2.65 + 1.6) × 2 = 6,417.5 | 6,416 | 5,209.5 |
| Kuva Bramma arrow, r66 | 234 × 4.25 × 2.1 = 2,088.5 | 2,090 | 1,676.6 |
| Dread "Uncharged Shot", r47 | 213 × 4.25 × 2 = 1,810.5 | 1,808 | 1,469.7 |

The target's damage-type modifier multiplies the CO part too, because the unmodded number of each reading already
contains it. That faction, G and the body part do is the framing of every wiki example but is stated on no page
(Decision, UNVERIFIED, overview OQ-001, IGT-01); Innodem is the known exception for the body part.

Order of operations and rounding: composition is quantized first (E-3, CD-02), Y is computed in f64 without
rounding, then `W_t = q_t·Y·(1 + F)·G·Part·c_k` (E-12). `C` does not enter the quantization scale (OQ-002).
`(1 + A)` may be negative only through negative mods; the clamp of the base bucket belongs to `01`; the engine clamps
`Y ≥ 0` after adding the CO term (Decision, UNVERIFIED, `01` OQ-106; the only source is the inspiration, which clamps each
type at 0, JS L9414). With `1 + A` already clamped, this last step acts only on a negative custom stat.

Multiplying uses `B'` including the Incarnon flat, and `G_F` multiplies the whole product, so G_F and G are
mathematically interchangeable for `multiplying` and `none` attacks; the distinction matters only for `adding`. Two
weapons prove the flat: the Kunai pair (rows 123, 124: "CO-bonus DOES use base damage increase Evolution") and Ballistica
Prime (row 99: the module's 830 plus the +3 of Evolution II gives the row's 833, and its CO bonus at +100 % is 833 as
well; AC-181). Both are measurements of GunCO (Galvanized Shot) on the Incarnon form; they say nothing about a
conditional Incarnon perk on another weapon.

**Dread Incarnon form (Decision, UNVERIFIED, OQ-442).** `W:Dread_Incarnon_Genesis` (lines 48-52) says that Hitman's
Opportunity's "+100% Damage to enemies below half Health" "ignores the base damage increase from the same perk, the 2x
damage from the charged shot (Primary Fire only) and Galvanized Aptitude's damage bonus". The parenthesis limits only
the charged-shot clause to the normal form, so the flat clause also covers the Incarnon form, which the CO page lists as
`multiplying` (row 36, no note). The general multiplying rule (flat included, from the Kunai GunCO measurement) and the
perk note therefore disagree for this one perk on this one attack. Decision: on row 36 the Hitman's Opportunity term
multiplies `B_ref` (flat excluded) and stays additive with the other CO-family entries, which keep `B'` (flag
`cond_flat_excluded`, E-4.3). Alternatives (OQ-442): (i) the flat is excluded from the whole CO factor on row 36,
`Y = [B'(1 + A) + B_ref(1 + A)·C]·G_F`; (ii) the note covers only the normal form and the general rule applies
unchanged, `Y = B'(1 + A)(1 + C)·G_F`. TV-04-44 gives all three.

Sources: `W:Condition_Overload_(Mechanic)` §Application Behaviors, §Math (section comment "Mechanics below
confirmed as of 2025-11-03"); `F:addmul` §1.4-§1.7; `W:Longbow_Sharpshot` §Notes (`[(1 + Serration)(1 + Longbow
Sharpshot)] + Galvanized Aptitude`); `W:Eclipse` (adding CO not multiplied).

### 2.5 Per-attack data and the default rule

Every attack of every weapon carries `co_behavior`, `co_ratio` (ρ_co), `co_ref`, `co_base_abs`, `co_omit`,
`co_dot_mode`, `mproj_mode` and, for the behaviour and the ratio, an evidence level. The level is one of the fourteen of
`10` §3.2; it replaces the earlier bit `co_tested`.

The order of the sources is `10` §3.1: the user's override, a tested result or a wiki statement for this attack, one for
the weapon, the wiki's general rules, then our own inference. The rules for attacks without a row or record are in `10`
§3.4 and are not repeated here: W1 to W6 of the wiki, and R0, R2, R4, R4a, R6 and R7 of ours. This section adds only what
the CO family needs to read them.

- **The default is the wiki's, not our guess.** An unlisted primary or secondary attack is `adding` with ρ_co = 1,
  because the CO page says so: "Anything not listed should be assumed to be Additive with +100% bonus" (§Primaries,
  §Secondaries, revision 2838812). Its level is `wiki_assumed`: shown, not flagged (W6; AC-60). The same rule gives the
  ratio 1.0 to an unlisted hitscan explosion or embedded cloud; the ratio of the parent is the stored alternative. The
  page has the same sentence above its tables of melee, arch-gun, exalted and robotic weapons; for those attacks `10`
  §3.4 uses its rules R2 to R7, flagged where they are guesses.
- **"Projectiles multiply" is not a default.** In the readings of February 2022 and April 2023, 55 of the 190 direct
  projectile hits on which CO does something multiply (29 %) and 135 add (community sheets `PB22`, `PB23`). The UI may
  quote this share with its date.
- **Order.** The embedded cloud (W4) is tried before the explosion of a projectile (W2), because every cloud also fits
  W2; slams and other melee radials (R0) are tried before W3 and W4, which are for guns (AC-113).
- **Parent.** The parent of an attack is its nearest ancestor along `parent(a)` (`06` E-6.23) that is not an AoE attack.
  The data module links the contact hit of a cluster bomblet to the explosion that releases it (Kuva Bramma: contact 49 →
  "Radial Attack" 839 → "Charged Shot" 187); its CO parent is the projectile (187). Rules and rows with `co_ref = parent`
  read the parent this way (AC-23). On rows 28 and 137 the reference is not the parent's B_ref but the parent's own CO
  base: 205 for the charged Mutalist Cernos arrow (row 26, half of its 410) and 57 for the Sporelacer shot (row 136,
  `fixed`). Their ρ_co is taken from the row and never recomputed from the parent's damage.
- **Override.** The user sets behaviour and ratio per attack with fields BP-01 and BP-02 (`10` §2.2). A forced behaviour
  that differs from the automatic one is the plain form of E-4.3: ρ_co = 1 until the user changes it, `co_ref = self`, no
  fixed base, empty `co_omit`; `direct_target_only` stays.
- **Community sheets.** Their results enter as hand records (`10` §3.5) that the tasks T53 to T56 copy from
  `research/findings/round2-2026-12-community-sheets.md` §4.3 and §10. They are not copied into §2.14. A result that a
  sheet marks as second-hand sets no value.
- **Arch-guns** use the same rules, but `b_co = 0` (§2.1).
- **Partial and quick shots** are separate data attacks (`06`: Lanka "Partially Charged Shot", Cinta "Quick Shot"). One
  without a row or record follows W6 on its own damage (OQ-410, closed).

The ids D1 to D6 of the earlier default rules are retired. Other documents still cite them; each one now means:

| Old id | Attack kind | Rule in `10` §3.4 | Result |
|---|---|---|---|
| D1 | named in the `Data attack` column of §2.14 | W1 | the row, with its level |
| D2 | melee slam, heavy slam, glaive heavy-attack explosion, any radial melee explosion | R0 | `none` (`W:Condition_Overload` §Notes; `F:melee` §6) |
| D3 | explosion of a projectile (rocket, grenade, embedded explosion) | W2 | `none` |
| D4 | explosion of a hitscan shot | W3; ratio by W1, else W6 | `adding`, `direct_target_only`; without a row ρ_co = 1, alternative B_ref(parent)/B_ref(a) |
| D4a | beam AoE (no data attack of its own; Glaxion Vandal, row 45) | W3, its note on beams | `adding` on every target in the area |
| D5 | embedded cloud | W4; ratio by W1, else W6 | `adding` on the embedded enemy, `none` on others; without a row ρ_co = 1, alternative the parent's base. Ferrox and Tenet Ferrox "Attraction Field": `none` |
| D5a | child projectile of a projectile (cluster bomblets, child bombs) | W1 with a row, else W6 | with a row the parent's base (§2.8); without one ρ_co = 1, alternative the parent's base |
| D5b | AoE attack without a parent (`06` EC-06-73: Glory, Talons, Neutralizer grenade); lingering damage with `ShotType = DoT` (Tysis "Corrosive DoT", Cryotra "Cold Field") | R0 | `none`. Exception: the pulses of the Alternox pair ("Alt-Fire Damage over Time") are `adding` with ρ_co = 1 on their own 50, only on the enemy the orb sticks to. The module gives them no `ShotType`, only `Trigger = "DoT"`, so no rule finds them and they need a record (AC-69; reading of April 2023, `PB23` Primaries r9: 50 → 212) |
| D6 | everything else | W5 and W6 (primary, secondary); R2, R4, R4a, R6, R7 (arch-gun, exalted, robotic, melee) | `adding`, ρ_co = 1, except what R2 copies from a relative and what R6 guesses (`multiplying`) |

### 2.6 CO base reference

| `co_ref` | Meaning | ρ_co in the catalogue | Engine |
|---|---|---|---|
| `self` | CO scales off the attack's own base | `B_co / B_listed(a)` | `B_co = ρ_co·B_ref(a)` |
| `uncharged` | CO scales off the uncharged (or partially charged) value of the same attack | as listed (bows 0.5) | as `self` |
| `parent` | CO scales off the parent projectile or hitscan attack, the nearest ancestor that is not an AoE attack (§2.5): the child projectiles of §2.8, the hitscan explosions of §2.9 except the Incarnon radials, the Pox cloud, the Mutalist Cernos cloud spawned by the charged shot (`parent_variant`) | listed value of the named variant | for a row that covers several variants the pipeline recomputes `ρ_co = B_ref(parent of this variant)/B_ref(a of this variant)` |
| `fixed` | CO scales off a constant | – | `B_co = B_co^abs` (Noctua 200 / 2500 / 200, Artemis Bow 75 per arrow, Sporelacer secondary 57) |

Progenitor: B_ref includes the valence bonus V (fixed for hitscan and melee in U31.1.7, for projectiles in
U31.2/U31.5; "never broken on multiplicative cases", CO Mechanic patch history), so `ρ_co·B_ref` scales with it.
Strength: for exalted weapons whose base scales with Str (`m_str = Str`), B_ref already contains Str; the
`fixed` rows are exactly the documented cases where CO does **not** scale with Str. Incarnon flat: excluded from
`B_ref` (adding), included in `B'` (multiplying). The radials of the Braton, Burston and Zylok Incarnon forms (rows 11,
14, 148) are `self` with ρ_co = 1: the page's CO bonus (70, 13, 700) is the radial's own damage without the flat, and only
its listed damage (74, 55, 776) contains the flat (AC-65).

### 2.7 Bows and charge weapons

- Fully charged bows deal 2× their uncharged damage; adding-CO uses the uncharged value: ρ_co = 0.5 (Cernos family,
  Daikyu Prime, Paris family, Dread charged, Kuva Drakgoon charged) (catalogue).
- Two charged shots take CO on the **full** charged damage, ρ_co = 1.0, by dated readings. Later wiki texts that name no
  test say half, so both are `conflict`, flagged, with the alternative 0.5:
  - Daikyu "Charged Shot": 755 → 3,207 (`PB22` Primaries r28, February 2022; 755 × 4.25 = 3,208.8) and 755 → 6,416 on a
    critical hit (`PB23` Primaries r40, April 2023). Against it the checklist of the CO page (`/Testing`, revision
    2838568): "bonus only applies to uncharged (base) damage" (AC-61). Daikyu Prime keeps 0.5 by its row 32.
  - Opticor and Opticor Vandal "Charged Shot", the direct hit: 1,078 → 4,582 and 419 → 1,780 (`PB22` Hitscan r5, r6; ×
    4.25 = 4,581.5 and 1,780.8; half the base would read 3,719 on the Opticor). Against it both weapon pages: Galvanized
    Aptitude "scales from the quick shot damage even if using the charged shot" (`W:Opticor`, revision 2797828; AC-172,
    test T-6). The rows 56 and 57 of the charged explosion stay.
- Other references the page labels **uncharged** ("CO-bonus only applies to base (uncharged) damage" or "Uses
  uncharged damage value"): Evensong 325/500 = 0.65, Ballistica 0.25, Ballistica Prime 0.5, Rakta Ballistica 0.25.
  References the page labels **partially charged** ("only applies to base (partially charged) damage"): Lanka
  200/525 = 0.381, Miter 200/500 = 0.4. Drakgoon 400/700 = 0.5714 carries no note on the page (catalogue rows 33,
  37, 50, 51, 97, 98, 100).
- Charge level below full: partial and quick shots are separate data attacks with their own damage and charge time
  (`06` §5, "no interpolation", OQ-607), so the engine never scales a charged attack by a charge fraction. Bow charge
  scaling, a G_F member (§3.1), is therefore 1 for every data attack: the charge is already in the data attack's
  damage (`06`). Each catalogued charged attack keeps the reference of its row; each partial or quick shot has its own
  row or record or follows W6 on its own damage. Lanka's "Partially Charged Shot" confirms it: 200 → 850 = 200 × 4.25
  (`PB22` Primaries r55, `PB23` Primaries r69; OQ-410, closed).
- Uncharged bow shots are separate attacks and follow W6 (`adding`, ρ_co = 1; "Paris's Uncharged Shot" is the wiki's
  example of intended behaviour) unless a row says otherwise (Mutalist Cernos, row 25: `multiplying`).
- Charged `multiplying` projectiles (Cinta, Nataruk, Velocitus, Corvas Prime) carry the charge in
  their listed damage and multiply C fully. Corvas (atmosphere) charged hitscan "respects Charge damage increase"
  (adding, ρ_co = 1).
- Longbow Sharpshot (+3.00, next shot after a weak-point hit) is a G_F member; on an adding bow the CO term is
  neither multiplied by it nor by the bow's charge (`F:addmul` §1.8 example 8; the combination with ρ_co = 0.5 is
  not shown by `W:Longbow_Sharpshot`, UNVERIFIED).
- Artemis Bow: `fixed`, 75 per arrow, not scaled by Strength, and CO does not apply while Concentrated Arrow is
  equipped (catalogue; fixed in U36 to benefit from Galvanized Aptitude at all).

### 2.8 Child projectiles

Child projectiles that the wiki lists use the parent projectile's damage: Kulstar cluster bombs 75 → 200
(ρ_co = 2.6667; the table's "257 %" is an arithmetic slip, the absolute values are used, OQ-411), Sporelacer
(secondary) bomblet 9 → 57, Zarr child bomb 15 → 25, Kuva Zarr child bomb 15 → 50, Mutalist Cernos charged toxin
cloud 5 → 205 (uncharged arrow). The wiki's prose also names the Kuva Bramma cluster contact (behaviour #2) without a
table row; row 202 records it: data "Cluster Bomb Contact" 49 Impact, parent "Charged Shot" 187 Impact, ρ_co = 187/49 =
3.8163. A reading confirms the base of 187: 61 → 462 (`PB22` Primaries r45, February 2022; 61 × 2.65 + 187 × 1.6 = 460.9;
TV-04-31). Phantasma child bombs are `multiplying` at ratio 1 (rows 63, 64).

The parent is the nearest ancestor that is not an AoE attack (§2.5). The data module links each of these contact hits to
the explosion between them and the projectile (AUD-RG-03), so a ratio computed from the bare link would be wrong: 839/49
instead of 187/49 on the Kuva Bramma. A child projectile without a row or record takes ρ_co = 1 (W6), with the parent's
base as the alternative.

### 2.9 Hitscan AoE (hitscan explosions)

Ambassador alt-fire, Ferrox, Tenet Ferrox, Opticor, Opticor Vandal, Trumna, Mausolon main and alt: `adding` with
`co_ref = parent`, scaled from the hitscan damage. The Incarnon radials of the Braton, Burston and Zylok families (rows
11, 14, 148): `adding` with `co_ref = self`, ρ_co = 1, scaled from the radial's own damage without the Incarnon flat. On
Braton and Burston the two bases are equal in every variant (Braton Prime 70 and 70, Burston Prime 13 and 13). They differ
only on the Zylok pair, where the sources contradict each other: the row's bonus of 700 is the blast's own base, while the
WFCD list says that the blast "scales off 500 damage", the direct hit's (`WF` *How to test for CO values* r48 to r51;
`RA38` r213: 400 for the plain Zylok). The row stays, `conflict`, flagged; the alternative is the parent's base, ratio
0.667 (Zylok) and 0.714 (Zylok Prime) (AC-65; OQ-445, IGT-58).

On all of these the radial instance receives CO **only on the directly hit target** (`direct_target_only`; every row
carries the page note "Radial hit only receives CO bonus on target directly hit"), and the radial attack is not multiplied
by multishot (`06` owns the instance count). Every other target in the radius gets `none` (multi-target mode only). Beam
AoE (Glaxion Vandal, row 45) is different: the page lists "Beam AoE" among the forms that apply CO with no direct-target
clause and row 45 has no such note, so every target in a beam AoE gets the CO term (W3; it matters only in multi-target
mode, and the data has no separate beam-AoE attack). Where Primary Compression is additive on these attacks (§3.1), it
joins the base bucket and does not touch the CO term.

### 2.10 Attacks where CO does nothing

`none` rows: Coda Bassocyst alt-fire, Evensong charged radial, Proboscis Cernos radial and tendrils, Tenet Tetra
alt-fire AoE, Zhuge Prime embedded explosion, Akarius Prime detonation, Azima turret bullets, Balefire Charger uncharged
and charged, Castanas and Sancti Castanas detonations, Kompressa Prime radial, Sonicor impact and wave, Stug blob impact
and Incarnon form, Scyotid alt-fire grab, and the lightning strikes of Vadarya Prime; Latron Incarnon's AoE ("in any
way"); Ferrox embedded alt-fire (prose); Exodia Contagion embed DoT and explosion; Cryotra cloud; Arbucep 228-damage AoE.

Also `none` by a weapon page or a sheet (AC-68, AC-69, AC-191; levels and sources in the hand records of `10` §3.4):
Grimoire "Active Attack", Artemis Bow "Concentrated Arrow …", Mutalist Quanta "Infested Orb", Simulor and Synoid Simulor
"Orb Launch" (0 contact damage), the listed "Spear Throw" hit of Ferrox and Tenet Ferrox, and two flagged conflicts:
Vondar "Alternate Fire" and Scyotid's listed 40-damage hit (alternative `adding` 1.0 on both). Everything that rules W2
and R0 cover is `none` as well (§2.5). Two of these need no record, because their weapon pages say the same (AC-68):
Grimoire's radials (W2) and Vitrica Prime "Glass Explosion" (R0).

**Vadarya Prime (row 82; AC-62).** The row is about the lightning only: the page calls it "Primary Fire Lightning
Strikes", and the weapon page says under its lightning bullets "Damage is not affected by Galvanized Aptitude"
(`W:Vadarya_Prime` §Characteristics, revision 2827759). The data has no such attack; the row belongs to the hand-authored
child "Lightning Strike", which `06` defines (AC-84). The weapon's only data attack, "Normal Attack" (hitscan, 400), is
`adding` with ρ_co = 1, level `listed` (the checklist of the CO page: "Additive"; TV-04-51; IGT-04 is a check only).

### 2.11 Archguns

Only Secondary Shiver (archgun bottom arcane slot) and Shattering Frost apply (`W:Condition_Overload_(Mechanic)` §Archguns,
revision 2838812). Arcane class restrictions on archguns: §5.4.

**Two records per weapon (AC-63).** The data module has one record for Archwing missions ("Arbucep", the space record) and
one for ground missions ("Arbucep (Atmosphere)"). A row of §2.14 names one of them and applies to both: the build strips
" (Atmosphere)" from both names before it matches. It does so per attack, and only when both records give the attack the
same `ShotType` (missing in both counts as the same). Otherwise the row holds for the record it names and for no other.
In the module of 2026-12-29 (`Module:Weapons/data/archwing`, revision 2839256) the condition fails for the direct hits of seven
weapons, which are projectiles in space and hitscan in atmosphere: Corvas, Cyngas, Dual Decurion, Prisma Dual Decurions,
Imperator, Imperator Vandal and Phaedra. Only Corvas has rows, and it has one per record.

**Level.** The tests were made in atmosphere (`WF` r444: "Results for atmosphere mode unless stated otherwise"; the
checklist's heading is "Archgun (Atmosphere)"). The `level=` of an arch-gun row is therefore that of the atmosphere record. The
space record takes the same behaviour and ratio with the level `inferred`, flagged; the alternative is the other of `adding` and
`multiplying` (OQ-448). Corvas is the exception, because it was tested in space too: row 218 is a `verdict` for the space record.

| Behaviour | Attacks (row; `verdict` by the `WF` row, unless another level is given) |
|---|---|
| `multiplying` | Arbucep, all six projectiles (170; r445); Kuva Ayanga (171; r458); **Corvas in space**, both shots (218; r451, r452); Corvas Prime, both shots (173, 174; r453, r454); Grattler (176; `listed`, r456 "not officially tested"); Larkspur Prime alt-fire (177; r462); Mandonel uncharged (178; r463); Velocitus, both shots (182, 183; r468, r469) |
| `adding`, ρ_co = 1 | **Corvas in atmosphere**, both shots, on the full charged damage (172; r449, r450); **Cortege "Grenade Impact"** (219; r448); Fluctus (175; r455); Mandonel charged (179; `listed`) |
| `adding`, parent's base, directly hit target only (§2.9) | Mausolon "Auto Radial Attack", 2.5, and "Charged Shot Explosion", 0.33 (180, 181; r464, r465) |

- Cortege: the checklist's "alt-fire Multiplicative" has no tick, so the first-hand verdict decides.
- Mausolon: the checklist's "Multiplicative" is for the weapon, and the rows name the attacks. Both records give the same
  ratios (120/48 = 180/72; 1,000/3,000 = 1,500/4,500).
- The alternate fires of Mausolon and Cortege, contact and explosion, deal five times the module's damage (`06` §6.7, flagged);
  the CO ratios do not change.
- Every other arch-gun attack has no row. A `WF` result becomes a hand record of the data (T56); without one the rules of
  §2.5 decide, per record. Two cases multiply. Kuva Grattler (Atmosphere) "Projectile Impact" is a hand record, `verdict`
  (`WF` r457); it is the tested one of the pair, and r456 only extends its result to the plain Grattler. Its space record is
  `inferred`, as above. Larkspur "Alt-Fire Projectile Impact" copies Larkspur Prime (177) by R2, `inferred`: `WF` r460 is
  "not officially tested" and sets no value.

### 2.12 Melee: stances, heavy attacks, melee projectiles

```text
E-4.6  Stance hit j of input `in` (a consequence of 07 E-7.20 / E-7.20b with E-4.3)
  S_j (light-type strikes) and H_j (heavy strikes) are ST-1 base factors, never G members (07 E-7.20, E-7.20b;
  overview 2.4 `mult_other`, as adopted 2026-11-24): B'_j = S_j·B' (heavies: H_j·(B' − X) + X), B_ref,j = S_j·B_ref
  (heavies: H_j·B_ref); E-4.3 is evaluated with B' := B'_j and B_ref := B_ref,j, and the adding CO term carries r_in:
  adding      : Y_j = B'_j·max(0, 1 + A)·G_F·O + r_in·B_co,j·C     B_co,j = ρ_co·B_ref,j (fixed rows: B_co^abs)
                (X = 0, light strike, O = 1, not a `co_ref = fixed` row:
                 Y_j = B'·S_j·max(0, 1 + A)·G_F + r_in·S_j·ρ_co·B_ref·C)
  multiplying : Y_j = B'_j·max(0, 1 + A)·(O + ρ_co·C)·G_F                 (no r_in)
  none        : Y_j = B'_j·max(0, 1 + A)·G_F
  then        : Y_j ← max(0, Y_j)                                         (as E-4.3)
  r_in of a wave that a catalogue row covers (rows 188-189, Exalted Blade family): 1 (07 E-7.21, OQ-444)
```

- r_in is supplied by `07` E-7.21, the owner of the data and of its lookup (overview §7.2): the CO Mechanic §Stances
  table (63 stance rows, Butcher's Revelry … Hysteria; range 0.25 Fracturing Wind block to 2.33 Mountain's Edge heavy;
  Exalted Blade 1.22-1.30 on every tested input; High Noon and Bullet Dance 1.00 everywhere) as a fraction. The
  shared-combo columns (Slide, Wall, Aerial, Heavy, Finisher), which the page fills only on the first row of each
  class, apply to every stance of that class **and to stanceless weapons of the class** (a stanceless Dual Daggers
  heavy uses the class's 0.40); a shared column that is blank on the class's first row, other blank cells, the
  stance-specific combos of stanceless weapons and weapon-unique combos use 1.0 (Decision of `07`, UNVERIFIED, `07`
  OQ-716; this document follows it, and its earlier "blank cells and stanceless combos use 1.0" is withdrawn). The
  page's own footnotes keep it unverified: "Any blank cells means that those combos are untested or those combos do
  not exist for that stance" and "Stanceless combos not included" (cached lines 576-577); the shared-column reading
  rests on the heavy, slide, wall and aerial combos being the same for every stance of a class. TV-04-10 includes a
  stanceless Dual Daggers heavy.
- r_in applies to every hit of the input (Decision: the table gives one value per input; per-hit structure is not
  published; UNVERIFIED, OQ-401), except a wave that has its own catalogue row: an Exalted Blade family light or slide
  wave (`07` id `Light Waves`, row 188) takes r_in = 1, because the row is a separate measurement of the wave's CO
  bonus relative to the wave's own damage and multiplying it by the input's ratio would count the correction twice;
  a wave without a row (Desert Wind) takes the r_in of the input that emits it (`07` E-7.21, E-7.43; Decision,
  UNVERIFIED, OQ-444 and `07` OQ-741; TV-04-46). Row 189 (`Heavy Waves`) is `multiplying`, which takes no r_in.
- The heavy-attack multiplier H_j is a base factor (E-4.6); the combo multiplier M(c) (M_h on heavies), Slam Damage
  (M_slam) and the ability combo M_ab are `G` members (`07`); for attacks with `co_omit = {combo}` M(c) moves into
  O (E-4.3).
- CO applies to the thrown glaive (U28.0.6) but not to its radial explosion (`F:melee` §10); gunblade pellets are
  sequential (§2.3).
- Melee projectiles: §3.4.

### 2.13 CO in DoT seeds

```text
E-4.7  Seed of a DoT created by an instance of attack a (input to E-13, owner 03)
  seed = Y·(1 + F)·G                   co_dot_mode = seed (default): Y of E-4.3 with the same behaviour, C and G_F
  seed = Y|_(C = 0)·(1 + F)·G          co_dot_mode = exclude (Tysis "Does not affect DoT"; Stinger embedded DoT)
  per_tick: the attack's damage ticks are direct instances (Pox DoT cloud): each tick is evaluated with E-4.3 and
            the C of the target state at the tick
```

- CO is part of the modded base of procs, including Slash, on melee (`W:Condition_Overload` §Notes) and on guns
  (consequence of the same recalculation; the wiki states it for melee only).
- The seed uses the same Y as the hit, so G_F members stay out of the CO part of the seed on adding attacks
  (Decision; UNVERIFIED, OQ-403; `F:buffs` Q4).
- Radial Blast, Electricity and Gas procs carry the initial target's CO-boosted value to other targets
  (multi-target only).
- An extra hit's DoT uses the extra hit as seed (E-14), which already contains the parent's CO term.
- Lingering damage that the data stores as its own attack is an attack, not a `co_dot_mode` of its parent: Tysis
  "Corrosive DoT" (`ShotType = DoT`, child of "Normal Attack") is `none` by R0 (§2.5), which is the same result as row
  145's `no_dot_co`; Pox "Poison Cloud" (`ShotType = AoE`, child of "Spore Impact") is row 130, `adding` with
  `co_ref = parent` (ρ_co 2.5) and `per_tick`: each cloud tick on the embedded target is an instance evaluated with
  E-4.3 and the C of the target state at that tick. `co_dot_mode` applies only to status DoTs (E-13) seeded by an
  attack's hits.

### 2.14 Per-attack catalogue (ingestable)

Source of rows 1-201: `W:Condition_Overload_(Mechanic)` §Attack Catalog (community-tested, spreadsheet references on the
page). They were extracted from the revision of 2026-11-23 and compared by script with revision 2838812 of 2026-12-27. Its
205 rows are our 201 (it splits rows 147 and 187 in two) plus the two Corecracker rows 238 and 239. The page has not changed a
behaviour or a number since; it renamed its attacks after the data module, and the `Attack` column follows it (AC-115; the
melee rows 151 to 169 still have the older labels). Our values differ from the page on purpose on rows 11, 14, 121 and 148
(ratio), 197 (split of the ratio, below) and 68 and 69 (behaviour). Row 202 comes from the page's prose (§Application
Behaviors, behaviour #2), its base of 187 from a reading (§2.8).

170 of the page's 186 rows outside melee join the data correctly by weapon and label alone. The other 16 need the hand
map, which is the `Data attack` cell of rows 27, 28, 45, 82, 85, 94, 102, 140, 141, 170, 172, 186, 188, 189, 197 and 239.
Fifteen of them have a label that is not in the data. Row 140 is the trap: its label "Semi" is in the data but names another
hit there, an AoE of 40 (row 237), while the page's row is the unlisted grab of 320. An importer must consult the hand map
before it joins by name. Rows 58, 138 and 139 also cover data attacks that the page's label does not name.

Source of the corrected rows and of rows 203-249, which the page does not have, except 238 and 239. `level=` names the kind
of evidence. On `reading` rows, and on `conflict` rows that rest on a reading, `B listed` is the attack's damage in the
module and `B_co wiki` the CO base that the reading gives; `–` means that no source publishes a number. The readings were
made with +165 % damage and C = 1.6 on primaries, +220 % and C = 2.4 on secondaries, so an adding hit reads 4.25 (5.6) times
the unmodded number and a multiplying one 6.89 (10.88) times. "Checklist" is the page's `/Testing` subpage, revision 2838568.

- Rows 1, 222 (AC-69). Acceltra 35 → 134 (`PB22` and `PB23` Primaries r2), which gives a base of 26; `WF` r6 agrees.
  Acceltra Prime adds 100 % of its own 44 (`WF` r7).
- Rows 68, 69, 220, 221 (AC-69). Throw: Scourge 145 → 618, Scourge Prime 194 → 823 (`PB23` Primaries r115, r113; `PB22`
  r92 291 → 1,235; `WF` r21, r23), adding. The page says multiplying, in a row that came with an edit "Porting
  info" in 2023 and names no test; every list says that the throw adds. Primary fire: 70 → 482 and 80 → 551 (`PB23` r114,
  r112), multiplying, as both weapon pages say (`W:Scourge` rev 2839326, `W:Scourge_Prime` rev 2838866). IGT-03 is the
  control test. The warning about rows 68 and 69 under "Evidence flags" below is settled by this correction.
- Rows 72, 73. Stahlta 59 → 409 and 675 → 13,956, a critical hit (`PB23` Primaries r122, r123).
- Rows 203 to 214 (AC-61). Readings: Fulmin Prime 550 → 3,789 (`PB23` Primaries r57), Akarius 68 → 740 (`PB23` Secondaries
  r4). Verdicts: Coda Bubonico (`WF` r95, r96), Trumna Prime (r213), Epitaph Prime (r329, r328), Coda Catabolyst (r308), Onos
  (r268); the checklist ticks all of them. Latron Wraith and Mk1-Paris rest on the checklist ("Multiplicative on Incarnon"),
  Mk1-Paris also on `W:Paris_Incarnon_Genesis` rev 2814449.
- Rows 215 to 217 (AC-61, AC-172). Readings and the texts against them: §2.7. Alternative 0.5 (OQ-446).
- Rows 170 to 183, 218, 219 (AC-63): `WF` r445 to r469; §2.11.
- Rows 223 to 231 (AC-69). Readings (`PB23` Primaries): Alternox contact 52 → 219 (r8) and pulses 50 → 212 (r9), Javlok
  157 → 667 (r62), Nataruk 464 → 1,972 (r84), both Phantasmas 165 → 701 (r102, r104; 165 is the module's 15 times the 11
  rounds of a full charge). Verdicts: Alternox Prime (`WF` r27), Nunchasa (r130), Onos (r269). The pulses take CO "only when
  attached" (`WF` r25, r27), on their own damage: 50, on the Prime 70. The checklist's "Multiplicative" for these weapons is
  about their other attacks.
- Rows 232 to 235 (AC-69). Mutalist Quanta 10 → 27 (`PB23` Primaries r79; adding would read 43; the target takes
  10 of the module's 20). Gammacor pair `WF` r257, Lizzie r33, Simulor pair r192 and r193 ("No
  contact damage"; the module has 0).
- Row 236 (AC-69). The edit that added row 99 to the page says "ballistica incarnon is multico", and `WF` r242 and r245
  agree second-hand; the page's rule for unlisted attacks says adding (IGT-59, OQ-447).
- Rows 140, 237 (AC-69). The unlisted grab of 320 gets no CO on the page and in `WF` r302. On the listed hit of 40 the sources
  disagree: "Damage is not affected by mods" (`W:Scyotid` §Characteristics, rev 2823376) against 100 %, first-hand, in `WF`
  r301 (OQ-447).
- Rows 238 to 241 (AC-68). Corecracker: the page; `WF` r282, r283; `W:Corecracker_(Weapon)` §Known Bugs, rev 2839377, lists the
  multiplying alt-fire. Grimoire: `W:Grimoire` §Characteristics and §Bugs, rev 2838947; `WF` r331, r332. Its two radials are
  `none` by W2.
- Row 242 (AC-68). Checklist "No Effect"; `WF` r31; readings 244 → 646 (`PB23` Primaries r14, `PB22` r6). The headshot
  explosions are `none` by W2.
- Rows 243, 244 (AC-68). "Galvanized Savvy mod doesnt work on Alternate Fire" (`W:Vondar` §Notes, rev 2838130) against
  `WF` r216, 100 %, second-hand. The primary fire follows W6; its only report, `WF` r215, is second-hand too (IGT-60, OQ-447).
- Row 245 (AC-198). The augment's projectile "always deals 10 Impact on contact" and multiplies (`W:Vile_Discharge`
  rev 2804981); `WF` r325: "a base damage of ~10".
- Rows 246 to 249 (AC-191). The throw hits twice (`06` §4.3). Listed hit: 52 → 139, Tenet 81 → 214, no CO (`PB23` Primaries
  r52, r54). Contact hit, missing in the data: 145 → 618, Tenet 343 → 1,459 (r53, r55), adding, with the progenitor bonus.
- Kitgun rows 71, 77, 136, 137 and 144 (AC-09) are about the direct hit alone. Its explosion is a separate child and gets no CO
  (W2), hence `child_aoe=none`: Sporelacer's 127 is the grip's Impact without the 175 Toxin, Tombfinger's 38 its 30 Impact
  and 8 Radiation.
- Row 49 (AC-173): `extra_pellet_stats=donor` acts on Latron Prime only, whose extra projectiles use the plain Latron's record
  (`02` §4.1). On the Latron the donor is its own record.
- Row 99 (AC-181): 833 is the module's 830 plus the 3 of Evolution II, and the CO bonus is 833 too.
- Row 129 (AC-75): the module has 100. The 1000 is the value after the factor Mag_mod, 10 at the base magazine (§3.2).
- `note_dmg_factor_5` on rows 81, 181, 206 and 219 (AC-195): the attack deals five times the module's damage, by a reading on
  Trumna's contact hit (500 → 3,445, `PB22` Primaries r114), by a verdict on Trumna Prime's (`WF` r213), flagged with the
  alternative 1 on the others. `06` §6.7 owns the factor; the CO ratio does not change.

Columns:

- `#` stable row id (catalogue row, not a weapon id); `Class`; `Weapon(s)` and `Attack` exactly as the wiki names
  them (wiki spelling kept for traceability; row 172 corrects the wiki typo "Atomsphere"; rows 188-189 add Exalted
  Blade and Exalted Prime Blade to the wiki's Exalted Umbra Blade, see the "Exalted Blade family" paragraph before
  the table).
- `Data attack`: the exact `AttackName` of wiki `Module:Weapons/data` (cached `Weapons_data_*.json`) that the row
  applies to; this column, not the wiki attack name, is the join key. `=` means the wiki attack name is the data name.
  Several names separated by `;` mean the row applies to each of them. `Weapon: name` gives a name for one variant
  only, or a data weapon name that differs from the wiki name (Catchmoon, Sporelacer and Tombfinger kitguns are the
  data weapons `Catchmoon (Primary)`, `Sporelacer (Primary)`, `Tombfinger (Primary)`; the wiki's grip suffix
  "(Tremor)", "(Brash)" names the grip the page measured, and the row applies to that weapon with any grip,
  Decision). `(parent X)` names the parent the ratio refers to (06 E-6.23 resolves the link). `parent_variant X`
  (rows 27, 28): the row applies to child instances spawned by the parent attack X only; the Mutalist Cernos data has
  one "Toxin Cloud" attack, which is `multiplying` at ratio 1 when spawned by the uncharged shot and `adding` at ratio
  41 when spawned by the charged shot. `–` with flag `no_data_attack`: the data has no such attack (Glaxion Vandal
  beam AoE, Zenith disk bonk, Azima turret bullets, Scyotid grab, Vadarya Prime lightning, Destreza spectral rapiers,
  Noctua Wordwarden, Exalted Blade family waves, Exodia Contagion); the row is kept for an attack another document
  defines (`06` for the child "Lightning Strike" of row 82; `07` for waves, Exodia Contagion and stance-mapped
  projectiles, which carry the wiki attack name as their id: the wave ids `Light Waves` and `Heavy Waves` of `07`
  E-7.43) and is otherwise not modelled.
- Family rows: `A/B/Prime/Vandal/Mk1/Prisma`: the tokens `Mk1`, `Prime`, `Vandal`, `Prisma` expand to `Mk1-A`,
  `A Prime`, `A Vandal`, `Prisma A`; any other token is a full weapon name.
- `Behaviour`: `adding`, `multiplying`, `none`.
- `B listed`, `B_co wiki`: the page's unmodded damage and "CO damage bonus at +100 %" (HP). Incarnon rows show both
  values with and without the flat ("100 or 124"), or only the value with the flat: rows 11 (Braton Prime, 74 = 70 + 4),
  14 (Burston Prime, 55 = 13 + 42) and 148. The build compares `B listed` of an Incarnon row with the data attack's total
  base, with and without the flat of its Evolution II perk, and reports a row that fits neither. Row 148 fits neither and
  is reviewed: its 776 is the Prime's 700 plus the 76 of the plain Zylok, while the Prime's own flat is 30
  (`W:Zylok_Incarnon_Genesis`, revision 2814468).
- `ρ_co` = `B_co wiki / B listed` (first value for Incarnon rows; archgun rows give only the ratio). For Incarnon
  rows ρ_co = 1 relative to B_ref (the flat is excluded by E-4.3), whatever percentage the page prints. For `fixed` rows the
  engine ignores ρ_co.
  ρ_co is a ratio and is applied to the data attack's own B_ref. Where the page's `B listed` differs from the data
  attack's total base (pellet or arrow count: Drakgoon ×10, Cernos Prime ×3, Bubonico and Bronco Prime Incarnon ×7;
  heavy-attack multiplier: Stropha 2800 vs 700, Argo & Vel 600 vs 200; data revisions: Braton family, Tenet Agendus
  2880), the ratio is kept unchanged (Decision: the page measured the displayed damage, whose extra factor the engine
  carries in `G` or in the pellet count, so the ratio transfers); the data-build report lists every such row.
- `co_ref`, `B_co^abs`, `Flags`: §2.6; flags: `direct_target_only` (radial; CO only on the directly hit target),
  `flat_excluded` / `flat_included` (documentation of E-4.3), `co_omit=…` (the multipliers that the CO part of this
  attack does not take, E-4.3, joined by `+`: `combo`, `stance`, `body_part`; allowed on `adding` and on `multiplying`
  rows), `no_combo` (short for `co_omit=combo`), `extra_pellet_stats=donor` (the pellets that multishot adds use another
  weapon's record, field BP-19; the record is in `10` §2.2), `no_dot_co` / `no_embedded_dot_co`
  (`co_dot_mode = exclude`), `dot_recalc_per_tick`
  (`per_tick`), `wdmg_mode=…` (`mproj_mode`), `off_with=…` (CO is 0 while that augment is equipped),
  `swift_conclusion_in_C` (documentation: the page's note that Swift Conclusion's +200 % is additive with the CO
  term; the term itself comes from §2.1 and §5.12 for both Kunai variants, rows 123 and 124),
  `cond_flat_excluded` (E-4.3: Hitman's Opportunity multiplies B_ref on the multiplying Dread Incarnon form; OQ-442),
  `child_aoe=none` / `aoe_child=none` (the radial child is `none`),
  `mag_mult_in_G` (Tenet Plinx alt-fire magazine multiplier is a G member and multiplies CO), `no_data_attack`,
  `prose_row` (not in the page's table), `note_*` (no engine effect), `ui_5x_UNVERIFIED`, `table_pct_257_vs_267`
  (OQ-411), and the two evidence flags below.
- Evidence flags. `level=<level>` gives the level of `10` §3.2 of a row that differs from the default. Where `10` §3.4
  lists another value, it follows in parentheses: `level=conflict(alt=none)`. The value of `alt=` is a behaviour, a ratio,
  or `parent` (the parent's base, ratio computed per variant); a `known_bug` row has `intended=` in the same place.
  `tested=<yyyy-mm>` is the date of the test behind a value that comes from a reading.
- A row without `level=` is `measured`: the page publishes its numbers. `10` §3.1 lists the exceptions among today's rows.
  The arch-gun rows have a percentage but no numbers: `verdict` where the WFCD list has a first-hand row, else `listed`.
  Row 74 is `stated` for Steflos Prime. Row 202 is a `reading` of 2022-02.
  Rows 188 and 189 are `verdict` for Exalted Blade and Exalted Prime
  Blade. Rows 68 and 69 (Scourge throws) are wrong: the page copied them from a list, and readings say `adding`; the
  resolver must not read them before they are corrected (AC-69).

**Resolution rule (data pipeline).** The CO data of an attack come from three inputs: this table, the import of the page's
own table (`10` §3.6) and the hand records (`10` §3.5). They rank as in `10` §3.1:

1. This table is the reviewed one, but a newer page row wins over it: when the page's current row differs from the row
   here, the build uses the page's value and lists the difference in the data report, so that this table can follow.
   Exceptions are the rows that correct the page's mapping (82) or a printed total (11, 14, 148); they stay until a
   curator has looked.
2. A reading or a first-hand verdict for the attack beats a row that was copied or has no numbers. Only a newer page row
   whose edit says that it was tested replaces such a result.
3. Every row MUST resolve: each expanded variant name must be a data weapon and each `Data attack` name must be one of
   its `AttackName`s, unless the row carries `no_data_attack`. An unresolved row fails the data build; it never falls
   back to a rule of §2.5.
4. Two rows that resolve to the same data attack must agree on behaviour and ρ_co (rows 165 and 166 do) or carry
   `parent_variant`.
5. A `none` row may not resolve to a weapon's only firing attack unless a curator has reviewed it; otherwise the build
   fails (row 82 once did this to Vadarya Prime; AC-62).
6. Data attacks that no row and no hand record names follow the rules of §2.5, with the level those give.

A golden test asserts that all 249 rows resolve against the pinned data snapshot and that no data attack is matched by
two disagreeing rows.

Vulcax (row 197): the page measures normal attack plus AoE together (500 + 100 → 1000); the engine puts the whole CO
base on the hitscan normal attack (ρ_co = 2.0 of 500) and `none` on the AoE child, which reproduces the measured total
on the target (Decision). Arbucep (row 170): the six projectiles of the burst are the data attacks "1st Attack" …
"6th Attack"; their children "Nth Attack Radial Attack" (the 228-damage AoE) are `none` by W2. Stinger (row 196) is
`adding` at ratio 1 with its embedded DoT excluded (`co_dot_mode = exclude`).

Exalted Blade family (rows 188-189): the page's exalted table (cached lines 760-762, added in revision 2806085 of
2026-09-07) names "Light Waves" (250 → 500, Adding) and "Heavy Waves" (250 → 250, Multiplying) for Exalted Umbra Blade
only. Both rows list all three blades: the WFCD list has a first-hand row for each wave of each blade, light waves adding
200 % and heavy waves multiplying (`WF` r426 to r431, `verdict`; AC-196). The data agree: `Module:Weapons/data` gives
Exalted Blade, Exalted Prime Blade and Exalted Umbra Blade identical entries apart from name, image, internal path,
polarities and user (cached `Weapons_data_melee.lua` lines 5052-5262, compared line by line), the wiki lists the Prime and
Umbra blades as variants of Exalted Blade (`W:Exalted_Weapon` line 50), and `07` E-7.43 treats every exalted weapon name
as its data Family. The earlier alternative for Exalted Blade and Exalted Prime Blade, `adding` 1.0, is dropped; TV-04-46
still shows its numbers. The waves have no data attack: `07` synthesizes them with the ids `Light Waves` (light and slide
waves) and `Heavy Waves` (E-7.43), and the rows resolve to those instances. Desert Wind waves, which `07` also gives the
id `Light Waves`, are not on the rows. They have a hand record in `10` §3.4: `adding` 1.0 of the wave's own damage, not
times r_in, and `none` on the waves of the first heavy, slide and forward block (`verdict`, `WF` r432; AC-196).

| # | Class | Weapon(s) | Attack | Data attack | Behaviour | B listed | B_co wiki | ρ_co | co_ref | B_co^abs | Flags |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Primary | Acceltra | Rocket Impact | = | adding | 35 | 26 | 0.7429 | self | – | level=reading, tested=2023-04 |
| 2 | Primary | Aeolak | Normal Attack | = | multiplying | 60 | 60 | 1 | self | – | – |
| 3 | Primary | Aeolak | Alt-Fire | = | multiplying | 97 | 97 | 1 | self | – | – |
| 4 | Primary | Alternox | Normal Attack | = | multiplying | 62 | 62 | 1 | self | – | – |
| 5 | Primary | Alternox Prime | Normal Attack | = | multiplying | 75 | 75 | 1 | self | – | – |
| 6 | Primary | Ambassador | Charged AoE | Charged AoE (parent Charge) | adding | 800 | 600 | 0.75 | parent | – | direct_target_only |
| 7 | Primary | Arca Plasmor | Normal Attack | = | multiplying | 600 | 600 | 1 | self | – | – |
| 8 | Primary | Tenet Arca Plasmor | Normal Attack | = | multiplying | 760 | 760 | 1 | self | – | – |
| 9 | Primary | Basmu | Auto | = | multiplying | 39 | 39 | 1 | self | – | – |
| 10 | Primary | Battacor | Normal Attack | = | multiplying | 66 | 66 | 1 | self | – | – |
| 11 | Primary | Braton/Mk1/Prime/Vandal | Incarnon Form AoE | Incarnon Form AoE (parent Incarnon Form) | adding | 74 | 70 | 1 | self | – | direct_target_only, flat_excluded |
| 12 | Primary | Bubonico | Auto | = | multiplying | 287 | 287 | 1 | self | – | – |
| 13 | Primary | Bubonico | Burst | = | multiplying | 9 | 9 | 1 | self | – | – |
| 14 | Primary | Burston/Burston Prime | Incarnon Form Radial Attack | = | adding | 55 | 13 | 1 | self | – | direct_target_only, flat_excluded |
| 15 | Primary | Buzlok | Normal Attack | = | multiplying | 60 | 60 | 1 | self | – | – |
| 16 | Primary | Buzlok | Beacon | = | multiplying | 3 | 3 | 1 | self | – | – |
| 17 | Primary | Catchmoon (Primary) (Tremor) | Normal Attack | Catchmoon (Primary): Normal Attack | multiplying | 216 | 216 | 1 | self | – | – |
| 18 | Primary | Cedo/Cedo Prime | Alt-Fire Glaive | = | multiplying | 20 | 20 | 1 | self | – | – |
| 19 | Primary | Cernos | Charged Shot | = | adding | 380 | 190 | 0.5 | uncharged | – | – |
| 20 | Primary | Cernos Prime | Charged Horizontal/Vertical Shot | = | adding | 552 | 276 | 0.5 | uncharged | – | – |
| 21 | Primary | Coda Bassocyst | Normal Attack | = | multiplying | 808 | 808 | 1 | self | – | – |
| 22 | Primary | Coda Bassocyst | Alt-Fire | = | none | 303 | 0 | 0 | self | – | – |
| 23 | Primary | Coda Hema | Normal Attack | = | multiplying | 52 | 52 | 1 | self | – | – |
| 24 | Primary | Rakta Cernos | Charged Shot | = | adding | 470 | 235 | 0.5 | uncharged | – | – |
| 25 | Primary | Mutalist Cernos | Uncharged Shot | = | multiplying | 205 | 205 | 1 | self | – | – |
| 26 | Primary | Mutalist Cernos | Charged Shot | = | adding | 410 | 205 | 0.5 | uncharged | – | – |
| 27 | Primary | Mutalist Cernos | Uncharged AoE Toxin Cloud | Toxin Cloud, parent_variant Uncharged Shot | multiplying | 5 | 5 | 1 | self | – | – |
| 28 | Primary | Mutalist Cernos | Charged AoE Toxin Cloud | Toxin Cloud, parent_variant Charged Shot | adding | 5 | 205 | 41 | parent | – | – |
| 29 | Primary | Cinta | Quick Shot | = | multiplying | 450 | 450 | 1 | self | – | – |
| 30 | Primary | Cinta | Charged Shot | = | multiplying | 800 | 800 | 1 | self | – | – |
| 31 | Primary | Cinta | Perfect Shot | = | multiplying | 600 | 600 | 1 | self | – | – |
| 32 | Primary | Daikyu Prime | Charged Shot | = | adding | 750 | 375 | 0.5 | uncharged | – | – |
| 33 | Primary | Drakgoon | Charged Shot | = | adding | 700 | 400 | 0.5714 | uncharged | – | – |
| 34 | Primary | Kuva Drakgoon | Charged Shot | = | adding | 460 | 230 | 0.5 | uncharged | – | – |
| 35 | Primary | Dread | Charged Shot | = | adding | 336 | 168 | 0.5 | uncharged | – | – |
| 36 | Primary | Dread | Incarnon Form Charged Shot | = | multiplying | 400 | 400 | 1 | self | – | cond_flat_excluded |
| 37 | Primary | Evensong | Charged Shot | = | adding | 500 | 325 | 0.65 | uncharged | – | – |
| 38 | Primary | Evensong | Charged Radial Attack | = | none | 150 | 0 | 0 | self | – | – |
| 39 | Primary | Exergis | Normal Attack | = | multiplying | 1620 | 1620 | 1 | self | – | – |
| 40 | Primary | Felarx | Normal Attack | = | multiplying | 760 | 760 | 1 | self | – | – |
| 41 | Primary | Felarx | Incarnon Form | = | multiplying | 600 | 600 | 1 | self | – | – |
| 42 | Primary | Ferrox | Radial Attack | Radial Attack (parent Charged Shot) | adding | 100 | 350 | 3.5 | parent | – | direct_target_only |
| 43 | Primary | Tenet Ferrox | Radial Attack | Radial Attack (parent Charged Shot) | adding | 60 | 200 | 3.3333 | parent | – | direct_target_only |
| 44 | Primary | Fulmin | Semi-Auto Mode | = | multiplying | 500 | 500 | 1 | self | – | – |
| 45 | Primary | Glaxion Vandal | Normal Attack Hitscan AoE | – | adding | 29 | 29 | 1 | parent | – | no_data_attack |
| 46 | Primary | Harpak | Harpoon | = | multiplying | 100 | 100 | 1 | self | – | – |
| 47 | Primary | Hema | Normal Attack | = | multiplying | 47 | 47 | 1 | self | – | – |
| 48 | Primary | Javlok | Projectile Impact | = | multiplying | 160 | 160 | 1 | self | – | – |
| 49 | Primary | Latron/Latron Prime | Incarnon Form | = | multiplying | 50 | 50 | 1 | self | – | child_aoe=none, extra_pellet_stats=donor |
| 50 | Primary | Lanka | Charged Shot | = | adding | 525 | 200 | 0.381 | uncharged | – | – |
| 51 | Primary | Miter | Charged Shot | = | adding | 500 | 200 | 0.4 | uncharged | – | – |
| 52 | Primary | Miter | Incarnon Form | = | multiplying | 60 | 60 | 1 | self | – | – |
| 53 | Primary | Nataruk | Charged Shot | = | multiplying | 900 | 900 | 1 | self | – | – |
| 54 | Primary | Nataruk | Perfect Shot | = | multiplying | 900 | 900 | 1 | self | – | – |
| 55 | Primary | Nunchasa | Alt-Fire | = | multiplying | 1000 | 1000 | 1 | self | – | – |
| 56 | Primary | Opticor | Charged Shot AoE | Charged Shot AoE (parent Charged Shot) | adding | 400 | 1000 | 2.5 | parent | – | direct_target_only |
| 57 | Primary | Opticor Vandal | Charged Shot AoE | Charged Shot AoE (parent Charged Shot) | adding | 200 | 400 | 2 | parent | – | direct_target_only |
| 58 | Primary | Paracyst | Infested Harpoon | Infested Harpoon; Infested Harpoon Contact | multiplying | 15 | 15 | 1 | self | – | – |
| 59 | Primary | Paris | Charged Shot | = | adding | 320 | 160 | 0.5 | uncharged | – | – |
| 60 | Primary | Paris Prime | Charged Shot | = | adding | 360 | 180 | 0.5 | uncharged | – | – |
| 61 | Primary | Mk1-Paris | Charged Shot | = | adding | 230 | 115 | 0.5 | uncharged | – | – |
| 62 | Primary | Paris/Paris Prime | Incarnon Form Charged Shot | = | multiplying | 520 | 520 | 1 | self | – | – |
| 63 | Primary | Phantasma | Cluster Bombs Impact | = | multiplying | 3 | 3 | 1 | self | – | – |
| 64 | Primary | Phantasma Prime | Cluster Bombs Impact | = | multiplying | 3 | 3 | 1 | self | – | – |
| 65 | Primary | Proboscis Cernos | Charged Shot Explosion | = | none | 1003 | 0 | 0 | self | – | – |
| 66 | Primary | Proboscis Cernos | Appendages | = | none | 90 | 0 | 0 | self | – | – |
| 67 | Primary | Quellor | Alt-Fire | = | multiplying | 1400 | 1400 | 1 | self | – | – |
| 68 | Primary | Scourge | Spear Throw Impact | = | adding | 150 | 150 | 1 | self | – | level=reading, tested=2023-04 |
| 69 | Primary | Scourge Prime | Spear Throw | = | adding | 200 | 200 | 1 | self | – | level=reading, tested=2023-04 |
| 70 | Primary | Shedu | Normal Attack | = | multiplying | 71 | 71 | 1 | self | – | – |
| 71 | Primary | Sporelacer (Primary) (Tremor) | Normal Attack | Sporelacer (Primary): Normal Attack | multiplying | 127 | 127 | 1 | self | – | child_aoe=none |
| 72 | Primary | Stahlta | Auto | = | multiplying | 52 | 52 | 1 | self | – | level=reading, tested=2023-04 |
| 73 | Primary | Stahlta | Alt-Fire | = | multiplying | 600 | 600 | 1 | self | – | level=reading, tested=2023-04 |
| 74 | Primary | Steflos/Steflos Prime | Normal Attack | = | multiplying | 320 (Steflos; Steflos Prime has 480, never measured) | 320 | 1 | self | – | note_steflos_prime_stated |
| 75 | Primary | Tenet Envoy | Grenade Impact | = | multiplying | 100 | 100 | 1 | self | – | – |
| 76 | Primary | Tenet Tetra | Grenade AoE | = | none | 1000 | 0 | 0 | self | – | – |
| 77 | Primary | Tombfinger (Primary) (Brash) | Normal Attack | Tombfinger (Primary): Normal Attack | multiplying | 38 | 38 | 1 | self | – | child_aoe=none |
| 78 | Primary | Torid | Grenade Impact | = | multiplying | 100 | 100 | 1 | self | – | – |
| 79 | Primary | Torid | Poison Cloud | = | multiplying | 40 | 40 | 1 | self | – | – |
| 80 | Primary | Trumna | Auto AoE | Auto AoE (parent Auto) | adding | 50 | 82 | 1.64 | parent | – | direct_target_only |
| 81 | Primary | Trumna | Grenade Impact | = | multiplying | 100 | 100 | 1 | self | – | note_dmg_factor_5 |
| 82 | Primary | Vadarya Prime | Primary Fire Lightning Strikes | – (`06` child `Lightning Strike`) | none | 400 | 0 | 0 | self | – | no_data_attack |
| 83 | Primary | Zarr | Cannon Mode Cluster Bomb Contact | = | adding | 15 | 25 | 1.6667 | parent | – | – |
| 84 | Primary | Kuva Zarr | Cannon Mode Cluster Bomb Contact | = | adding | 15 | 50 | 3.3333 | parent | – | – |
| 85 | Primary | Zenith | Alt-fire Disk Bonk | – | multiplying | 10 | 10 | 1 | self | – | no_data_attack |
| 86 | Primary | Zhuge Prime | Arrow Impact | = | adding | 50 | 50 | 1 | self | – | note_quantized_48.4375 |
| 87 | Primary | Zhuge Prime | Arrow Explosion | = | none | 40 | 0 | 0 | self | – | – |
| 88 | Secondary | Acrid | Normal Attack | = | adding | 43 | 43 | 1 | self | – | – |
| 89 | Secondary | Akarius Prime | Rocket Impact | = | multiplying | 68 | 68 | 1 | self | – | – |
| 90 | Secondary | Akarius Prime | Rocket Detonation | = | none | 509 | 0 | 0 | self | – | – |
| 91 | Secondary | Atomos | Incarnon Form | = | adding | 100 or 124 (with Evolution II) | 100 | 1 | self | – | flat_excluded |
| 92 | Secondary | Aegrit | Direct Hit | = | multiplying | 9 | 9 | 1 | self | – | – |
| 93 | Secondary | Angstrum/Prisma Angstrum | Incarnon Form | = | multiplying | 30 | 30 | 1 | self | – | – |
| 94 | Secondary | Azima | Alt-Fire Turret Bullets | – | none | 20 | 0 | 0 | self | – | no_data_attack |
| 95 | Secondary | Balefire Charger | Uncharged Shot | = | none | 500 | 0 | 0 | self | – | – |
| 96 | Secondary | Balefire Charger | Charged Shot | = | none | 1000 | 0 | 0 | self | – | – |
| 97 | Secondary | Ballistica | Charged Shot | = | adding | 100 | 25 | 0.25 | uncharged | – | – |
| 98 | Secondary | Ballistica Prime | Charged Shot | = | adding | 76 | 38 | 0.5 | uncharged | – | – |
| 99 | Secondary | Ballistica Prime | Incarnon Form | = | multiplying | 833 | 833 | 1 | self | – | flat_included |
| 100 | Secondary | Rakta Ballistica | Charged Shot | = | adding | 300 | 75 | 0.25 | uncharged | – | – |
| 101 | Secondary | Bronco Prime | Incarnon Form | = | adding | 238 or 448 (with Evolution II Perk 1) | 238 | 1 | self | – | flat_excluded |
| 102 | Secondary | Castanas | Normal Attack | Mid-Flight Detonation; Embedded Detonation | none | 160 | 0 | 0 | self | – | – |
| 103 | Secondary | Sancti Castanas | Mid-Flight Detonation | = | none | 300 | 0 | 0 | self | – | – |
| 104 | Secondary | Sancti Castanas | Embedded Detonation | = | none | 300 | 0 | 0 | self | – | – |
| 105 | Secondary | Catabolyst | Partial Reload Impact | = | multiplying | 11 | 11 | 1 | self | – | – |
| 106 | Secondary | Catabolyst | Reload From Empty Impact | = | multiplying | 11 | 11 | 1 | self | – | – |
| 107 | Secondary | Catchmoon (Secondary) | Normal Attack | = | multiplying | 256 | 256 | 1 | self | – | – |
| 108 | Secondary | Cestra | Normal Attack | = | adding | 26 or 36 (with Evolution II) | 26 | 1 | self | – | flat_excluded |
| 109 | Secondary | Cestra | Incarnon Form | = | adding | 50 or 60 (with Evolution II) | 50 | 1 | self | – | flat_excluded |
| 110 | Secondary | Cyanex | Projectile Impact | = | multiplying | 50 | 50 | 1 | self | – | – |
| 111 | Secondary | Cyanex | Burst Mode | = | multiplying | 72 | 72 | 1 | self | – | – |
| 112 | Secondary | Despair | Incarnon Form | = | adding | 60 or 120 (with Evolution II Perk 2) | 60 | 1 | self | – | flat_excluded |
| 113 | Secondary | Mara Detron | Normal Attack | = | adding | 40 | 40 | 1 | self | – | – |
| 114 | Secondary | Tenet Detron | Normal Attack | = | adding | 26 | 26 | 1 | self | – | extra_pellet_stats=donor |
| 115 | Secondary | Tenet Detron | Burst Shot | = | adding | 26 | 26 | 1 | self | – | – |
| 116 | Secondary | Dual Toxocyst | Incarnon Form | = | adding | 75 or 135 (with Evolution II Perk 1) | 75 | 1 | self | – | flat_excluded |
| 117 | Secondary | Epitaph | Charged Shot | = | multiplying | 300 | 300 | 1 | self | – | – |
| 118 | Secondary | Epitaph | Uncharged Direct Hit | = | multiplying | 100 | 100 | 1 | self | – | – |
| 119 | Secondary | Furis | Incarnon Form | = | adding | 100 or 128 (with Evolution II) | 100 | 1 | self | – | flat_excluded |
| 120 | Secondary | Kompressa Prime | Explosion | = | none | 184 | 0 | 0 | self | – | – |
| 121 | Secondary | Kulstar | Cluster Bombs | = | adding | 75 | 200 | 2.6667 | parent | – | table_pct_257_vs_267 |
| 122 | Secondary | Kunai | Normal Attack | = | adding | 46 | 46 | 1 | self | – | – |
| 123 | Secondary | Kunai | Incarnon Form | = | multiplying | 40 | 40 | 1 | self | – | flat_included, swift_conclusion_in_C |
| 124 | Secondary | Mk1-Kunai | Incarnon Form | = | multiplying | 24 | 24 | 1 | self | – | flat_included, swift_conclusion_in_C |
| 125 | Secondary | Laetum | Normal Attack | = | adding | 160 | 160 | 1 | self | – | note_devouring_attrition_ok |
| 126 | Secondary | Laetum | Incarnon Form | = | adding | 100 | 100 | 1 | self | – | note_devouring_attrition_ok |
| 127 | Secondary | Lato Vandal | Incarnon Form | = | adding | 152 or 174 (with Evolution II Perk 1) | 152 | 1 | self | – | flat_excluded |
| 128 | Secondary | Lex Prime | Incarnon Form | = | adding | 1200 or 1220 (with Evolution II) | 1200 | 1 | self | – | flat_excluded |
| 129 | Secondary | Tenet Plinx | Alt-Fire | = | multiplying | 1000 (module 100 × base magazine 10) | 1000 | 1 | self | – | mag_mult_in_G |
| 130 | Secondary | Pox | Poison Cloud | Poison Cloud (parent Spore Impact) | adding | 20 | 50 | 2.5 | parent | – | dot_recalc_per_tick |
| 131 | Secondary | Seer | Normal Attack | = | multiplying | 101.01 | 101.01 | 1 | self | – | – |
| 132 | Secondary | Kuva Seer | Projectile Impact | = | multiplying | 131 | 131 | 1 | self | – | – |
| 133 | Secondary | Sepulcrum | Primary-Fire | = | multiplying | 48 | 48 | 1 | self | – | – |
| 134 | Secondary | Sepulcrum | Lock-On Mode | = | multiplying | 96 | 96 | 1 | self | – | – |
| 135 | Secondary | Sonicor | Projectile Impact | = | none | 150 | 0 | 0 | self | – | – |
| 136 | Secondary | Sporelacer (Secondary) | Normal Attack | = | adding | 90.5 | 57 | 0.6298 | fixed | 57 | child_aoe=none |
| 137 | Secondary | Sporelacer (Secondary) | Bomblet Impact | = | adding | 9 | 57 | 6.3333 | parent | – | child_aoe=none |
| 138 | Secondary | Stug | Blob Embed | Blob Embed; Blob Explosion | none | 4 | 0 | 0 | self | – | – |
| 139 | Secondary | Stug | Incarnon Form Blob Embed | Incarnon Form Blob Embed; Incarnon Form Blob Explosion; Incarnon Form Bounce Explosion | none | 50 | 0 | 0 | self | – | – |
| 140 | Secondary | Scyotid | Semi | – (the unlisted 320-damage grab) | none | 320 | 0 | 0 | self | – | no_data_attack |
| 141 | Secondary | Sonicor | Projectile Wave | Explosion | none | 150 | 0 | 0 | self | – | – |
| 142 | Secondary | Tenet Diplos | Lock-on Mode | = | multiplying | 28 | 28 | 1 | self | – | – |
| 143 | Secondary | Tenet Spirex | Slug Impact | = | multiplying | 120 | 120 | 1 | self | – | – |
| 144 | Secondary | Tombfinger (Secondary) | Normal Attack | = | multiplying | 18 | 18 | 1 | self | – | child_aoe=none |
| 145 | Secondary | Tysis | Normal Attack | = | adding | 49 | 49 | 1 | self | – | no_dot_co |
| 146 | Secondary | Vasto Prime | Incarnon Form | = | adding | 420 or 564 (with Evolution II Perk 2) | 420 | 1 | self | – | flat_excluded |
| 147 | Secondary | Zakti/Zakti Prime | Zakti: Dart Impact; Zakti Prime: Normal Attack | Zakti: Dart Impact; Zakti Prime: Normal Attack | multiplying | 30 | 30 | 1 | self | – | – |
| 148 | Secondary | Zylok/Zylok Prime | Incarnon Form Radial Attack | = | adding | 776 | 700 | 1 | self | – | direct_target_only, flat_excluded, level=conflict(alt=parent) |
| 149 | Secondary | Zylok Prime | Incarnon Form | = | adding | 500 or 530 (with Evolution II) | 500 | 1 | self | – | flat_excluded |
| 150 | Secondary | Zymos | Homing Spore Contact | = | multiplying | 23 | 23 | 1 | self | – | – |
| 151 | Melee | Argo & Vel | Thrown Glaive | Heavy Attack Glaive | adding | 600 | 200 | 0.3333 | self | – | no_combo |
| 152 | Melee | Corufell | Heavy Attack Projectile | Charged Projectile | multiplying | 1200 | 1200 | 1 | self | – | – |
| 153 | Melee | Destreza/Destreza Prime | Spectral Rapiers | – | adding | 765 | 1530 | 2 | self | – | no_data_attack |
| 154 | Melee | Edun | Heavy Attack Projectile | Polearm Throw | adding | 480 | 120 | 0.25 | self | – | – |
| 155 | Melee | Exodia Contagion | Aerial Projectile | – (07 defines the attack) | multiplying | 2x Zaw Base | 2x Zaw Base | 1 | self | – | wdmg_mode=two_bucket, no_data_attack |
| 156 | Melee | Innodem | Aerial Incarnon Projectile | Dagger Projectile | adding | 360 | 720 | 2 | self | – | – |
| 157 | Melee | Nepheri | Neutral Combo Fireball | Fireballs | multiplying | 131 | 131 | 1 | self | – | – |
| 158 | Melee | Arum Spinosa | Heavy Attack 1 Daggers | First Heavy Attack - Toxic Spines | adding | 175 | 35 | 0.2 | self | – | no_combo |
| 159 | Melee | Arum Spinosa | Heavy Attack 2 Daggers | Second Heavy Attack - Toxic Spines | adding | 175 | 18 | 0.1029 | self | – | no_combo |
| 160 | Melee | Quassus Prime | Heavy Attack 1 Daggers | First Heavy Attack - Ethereal Daggers | adding | 190 | 76 | 0.4 | self | – | no_combo |
| 161 | Melee | Quassus Prime | Heavy Attack 2 Daggers | Second Heavy Attack - Ethereal Daggers | adding | 380 | 76 | 0.2 | self | – | no_combo |
| 162 | Melee | Stropha | Heavy Attack Projectile | Ranged Attack | adding | 2800 | 700 | 0.25 | self | – | – |
| 163 | Melee | Syam | Heavy Attack Wave 1 | First Shockwave | multiplying | 500 | 500 | 1 | self | – | – |
| 164 | Melee | Syam | Heavy Attack Wave 2 | Second Shockwave | multiplying | 1500 | 1500 | 1 | self | – | – |
| 165 | Melee | Tenet Agendus | Heavy Attack Wave 1 | Energy Disk (rows 165, 166 agree) | multiplying | 2800 | 560 | 0.2 | self | – | no_combo |
| 166 | Melee | Tenet Agendus | Heavy Attack Wave 2 | Energy Disk (rows 165, 166 agree) | multiplying | 3600 | 720 | 0.2 | self | – | no_combo |
| 167 | Melee | Tenet Grigori | Energy Disk | = | multiplying | 4080 | 4080 | 1 | self | – | wdmg_mode=universal_only |
| 168 | Melee | Verdilac | Energy Wave | = | multiplying | 213 | 213 | 1 | self | – | – |
| 169 | Melee | Zenistar | Heavy Disc | Disc Impact | adding | 75 | 780 | 10.4 | self | – | – |
| 170 | Archgun | Arbucep | Direct Hit | 1st Attack … 6th Attack | multiplying | – | – | 1 | self | – | child_aoe=none, level=verdict |
| 171 | Archgun | Kuva Ayanga | Grenade Impact | = | multiplying | – | – | 1 | self | – | level=verdict |
| 172 | Archgun | Corvas (Atmosphere) | Normal attack | Corvas (Atmosphere): Uncharged Shot; Charged Shot | adding | – | – | 1 | self | – | level=verdict |
| 173 | Archgun | Corvas Prime | Uncharged Shot | = | multiplying | – | – | 1 | self | – | level=verdict |
| 174 | Archgun | Corvas Prime | Charged Shot | = | multiplying | – | – | 1 | self | – | level=verdict |
| 175 | Archgun | Fluctus | Normal Attack | = | adding | – | – | 1 | self | – | level=verdict |
| 176 | Archgun | Grattler | Projectile Impact | = | multiplying | – | – | 1 | self | – | level=listed |
| 177 | Archgun | Larkspur Prime | Alt-Fire Projectile Impact | = | multiplying | – | – | 1 | self | – | level=verdict |
| 178 | Archgun | Mandonel | Horizontal Spread | = | multiplying | – | – | 1 | self | – | level=verdict |
| 179 | Archgun | Mandonel | Charge | = | adding | – | – | 1 | self | – | level=listed |
| 180 | Archgun | Mausolon | Auto Radial Attack | Auto Radial Attack (parent Auto) | adding | – | – | 2.5 | parent | – | direct_target_only, level=verdict |
| 181 | Archgun | Mausolon | Charged Shot Explosion | Charged Shot Explosion (parent Charged Shot Laser) | adding | – | – | 0.33 | parent | – | direct_target_only, level=verdict, note_dmg_factor_5 |
| 182 | Archgun | Velocitus | Uncharged Shot | = | multiplying | – | – | 1 | self | – | level=verdict |
| 183 | Archgun | Velocitus | Charged Shot | = | multiplying | – | – | 1 | self | – | level=verdict |
| 184 | Exalted | Noctua | Normal Attack | = | adding | 250 | 200 | 0.8 | fixed | 200 | – |
| 185 | Exalted | Noctua | Active Attack | = | adding | 2750 | 2500 | 0.9091 | fixed | 2500 | – |
| 186 | Exalted | Noctua | Final Verse Wordwarden | – | adding | 125 | 200 | 1.6 | fixed | 200 | no_data_attack |
| 187 | Exalted | Artemis Bow | Base Uncharged Shot; Base Charged Shot | = | adding | 1680 | 525 | 0.3125 | fixed | 75 per arrow | off_with=Concentrated Arrow |
| 188 | Exalted | Exalted Blade/Exalted Prime Blade/Exalted Umbra Blade | Light Waves | – (`07` wave id `Light Waves`) | adding | 250 | 500 | 2 | self | – | no_data_attack, note_tested_umbra_only |
| 189 | Exalted | Exalted Blade/Exalted Prime Blade/Exalted Umbra Blade | Heavy Waves | – (`07` wave id `Heavy Waves`) | multiplying | 250 | 250 | 1 | self | – | no_data_attack, note_tested_umbra_only |
| 190 | Robotic | Burst Laser/Prisma Burst Laser/Burst Laser Prime | Normal Attack | = | multiplying | 25 | 25 | 1 | self | – | – |
| 191 | Robotic | Cryotra | Direct Hit | = | multiplying | 10 | 10 | 1 | self | – | child_aoe=none |
| 192 | Robotic | Helstrum | Normal Attack | = | multiplying | 9 | 9 | 1 | self | – | – |
| 193 | Robotic | Prime Laser Rifle | Normal Attack | = | multiplying | 55 | 55 | 1 | self | – | – |
| 194 | Robotic | Laser Rifle | Normal Attack | = | multiplying | 45 | 45 | 1 | self | – | – |
| 195 | Robotic | Multron | Projectile Impact | = | multiplying | 10 | 10 | 1 | self | – | – |
| 196 | Robotic | Stinger | Normal Attack | = | adding | 15 | 15 | 1 | self | – | no_embedded_dot_co |
| 197 | Robotic | Vulcax | Normal Attack + AoE | Impact | adding | 500 + 100 | 1000 | 2 | self | – | aoe_child=none |
| 198 | Robotic | Vulklok | Normal Attack | = | multiplying | 175 | 175 | 1 | self | – | – |
| 199 | Amp | Shwaak Prism | Normal Attack | = | multiplying | 3500 | 3500 | 1 | self | – | – |
| 200 | Amp | Phahd Scaffold | Direct Hit | = | multiplying | 3000 | 3000 | 1 | self | – | – |
| 201 | Amp | Shraksun Scaffold | Direct Hit | = | multiplying | 3000 | 3000 | 1 | self | – | – |
| 202 | Primary | Kuva Bramma | Cluster Bomb Contact | Cluster Bomb Contact (parent Charged Shot, the nearest ancestor that is not an AoE attack, §2.5) | adding | 49 | 187 (parent, computed) | 3.8163 | parent | – | prose_row, level=reading, tested=2022-02 |
| 203 | Primary | Coda Bubonico | Auto | = | multiplying | – | – | 1 | self | – | level=verdict |
| 204 | Primary | Coda Bubonico | Burst | = | multiplying | – | – | 1 | self | – | level=verdict |
| 205 | Primary | Fulmin Prime | Semi-Auto Mode | = | multiplying | 550 | 550 | 1 | self | – | level=reading, tested=2023-04 |
| 206 | Primary | Trumna Prime | Grenade Impact | = | multiplying | – | – | 1 | self | – | level=verdict, note_dmg_factor_5 |
| 207 | Secondary | Epitaph Prime | Charged Shot | = | multiplying | – | – | 1 | self | – | level=verdict |
| 208 | Secondary | Epitaph Prime | Uncharged Direct Hit | = | multiplying | – | – | 1 | self | – | level=verdict |
| 209 | Secondary | Akarius | Rocket Impact | = | multiplying | 68 | 68 | 1 | self | – | level=reading, tested=2023-04 |
| 210 | Secondary | Coda Catabolyst | Partial Reload Impact | = | multiplying | – | – | 1 | self | – | level=verdict |
| 211 | Secondary | Coda Catabolyst | Reload From Empty Impact | = | multiplying | – | – | 1 | self | – | level=verdict |
| 212 | Primary | Latron Wraith | Incarnon Form | = | multiplying | – | – | 1 | self | – | child_aoe=none, level=listed |
| 213 | Primary | Mk1-Paris | Incarnon Form Charged Shot | = | multiplying | – | – | 1 | self | – | level=listed |
| 214 | Secondary | Onos | Normal Attack | = | multiplying | – | – | 1 | self | – | level=verdict |
| 215 | Primary | Daikyu | Charged Shot | = | adding | 700 | 700 | 1 | self | – | level=conflict(alt=0.5), tested=2023-04 |
| 216 | Primary | Opticor | Charged Shot | = | adding | 1000 | 1000 | 1 | self | – | level=conflict(alt=0.5), tested=2022-02 |
| 217 | Primary | Opticor Vandal | Charged Shot | = | adding | 400 | 400 | 1 | self | – | level=conflict(alt=0.5), tested=2022-02 |
| 218 | Archgun | Corvas | Normal attack (space record) | Corvas: Uncharged Shot; Charged Shot | multiplying | – | – | 1 | self | – | level=verdict |
| 219 | Archgun | Cortege (Atmosphere) | Grenade Impact | = | adding | – | – | 1 | self | – | level=verdict, note_dmg_factor_5 |
| 220 | Primary | Scourge | Projectile Impact | = | multiplying | 70 | 70 | 1 | self | – | level=reading, tested=2023-04 |
| 221 | Primary | Scourge Prime | Projectile Impact | = | multiplying | 80 | 80 | 1 | self | – | level=reading, tested=2023-04 |
| 222 | Primary | Acceltra Prime | Rocket Impact | = | adding | – | – | 1 | self | – | level=verdict |
| 223 | Primary | Alternox | Alt-Fire Contact | = | adding | 50 | 50 | 1 | self | – | level=reading, tested=2023-04 |
| 224 | Primary | Alternox Prime | Alt-Fire Contact | = | adding | – | – | 1 | self | – | level=verdict |
| 225 | Primary | Alternox | Alt-Fire Damage over Time | = | adding | 50 | 50 | 1 | self | – | direct_target_only, level=reading, tested=2023-04 |
| 226 | Primary | Alternox Prime | Alt-Fire Damage over Time | = | adding | – | – | 1 | self | – | direct_target_only, level=verdict |
| 227 | Primary | Javlok | Spear Throw Impact | = | adding | 150 | 150 | 1 | self | – | level=reading, tested=2023-04 |
| 228 | Primary | Nataruk | Quick Shot | = | adding | 450 | 450 | 1 | self | – | level=reading, tested=2023-04 |
| 229 | Primary | Nunchasa | Charged Shot | = | adding | – | – | 1 | self | – | level=verdict |
| 230 | Primary | Phantasma/Phantasma Prime | Plasma Bomb Impact | = | adding | 165 (full charge; module 15) | 165 | 1 | self | – | level=reading, tested=2023-04 |
| 231 | Secondary | Onos | Incarnon Form Held Damage | = | adding | – | – | 1 | self | – | level=verdict |
| 232 | Primary | Mutalist Quanta | Infested Orb | = | none | 20 | 0 | 0 | self | – | level=reading, tested=2023-04 |
| 233 | Secondary | Gammacor/Synoid Gammacor | Incarnon Form | = | multiplying | – | – | 1 | self | – | level=verdict |
| 234 | Exalted | Lizzie | Waves | Viral Wave; Magnetic Wave; Cold Wave; Corrosive Wave | multiplying | – | – | 1 | self | – | level=verdict |
| 235 | Primary | Simulor/Synoid Simulor | Orb Launch | = | none | 0 | 0 | 0 | self | – | level=verdict |
| 236 | Secondary | Ballistica/Rakta Ballistica | Incarnon Form | = | multiplying | – | – | 1 | self | – | level=conflict(alt=adding) |
| 237 | Secondary | Scyotid | Semi (listed 40-damage hit) | Semi | none | – | 0 | 0 | self | – | level=conflict(alt=adding) |
| 238 | Exalted | Corecracker | Normal Attack | = | adding | 550 | 550 | 1 | self | – | – |
| 239 | Exalted | Corecracker | Alt-Fire Direct Hit | Alt-Fire | multiplying | 75 | 75 | 1 | self | – | level=known_bug(intended=adding) |
| 240 | Secondary | Grimoire | Normal Attack | = | adding | – | – | 1 | self | – | level=verdict |
| 241 | Secondary | Grimoire | Active Attack | = | none | – | 0 | 0 | self | – | level=verdict |
| 242 | Exalted | Artemis Bow | Concentrated Arrow (augment) | Concentrated Arrow Uncharged Shot; Concentrated Arrow Charged Shot | none | 240 | 0 | 0 | self | – | level=verdict |
| 243 | Primary | Vondar | Alternate Fire | = | none | – | 0 | 0 | self | – | level=conflict(alt=adding) |
| 244 | Primary | Vondar | Primary | = | adding | – | – | 1 | self | – | level=second_hand(alt=multiplying) |
| 245 | Secondary | Embolist | Vile Discharge projectile (augment) | – | multiplying | 10 | – | 1 | self | – | level=verdict, no_data_attack |
| 246 | Primary | Ferrox | Spear Throw | = | none | 50 | 0 | 0 | self | – | level=reading, tested=2023-04 |
| 247 | Primary | Tenet Ferrox | Spear Throw | = | none | 50 | 0 | 0 | self | – | level=reading, tested=2023-04 |
| 248 | Primary | Ferrox | Spear Throw Contact | – (`06` child `Spear Throw Contact`) | adding | 150 | 150 | 1 | self | – | no_data_attack, level=reading, tested=2023-04 |
| 249 | Primary | Tenet Ferrox | Spear Throw Contact | – (`06` child `Spear Throw Contact`) | adding | 200 | 200 | 1 | self | – | no_data_attack, level=reading, tested=2023-04 |

---

## 3. Multiplier membership: G_F and G

### 3.1 G_F: final multipliers omitted by the adding CO term

Each member is its own factor in `G_F` (E-4.3). On `multiplying` and `none` attacks the same factors multiply the
whole Y. List from `W:Condition_Overload_(Mechanic)` §Math ("Damage multipliers or effects that are ignored with
Additive Stacking CO-like bonuses"), values from the cited pages. The page's list also names Equinox's Duality and
Mirage's Hall of Mirrors. They are not members: Duality splits off "a Specter armed with the weapon" (`W:Duality`) and
Hall of Mirrors makes clones, so both change the damage of a specter or clone, not of the player's weapon.

| Member | Factor | Class (§4.1) | Applies to | Source |
|---|---|---|---|---|
| Mirage Eclipse (Solar) | `1 + 2.00·Str_e`; subsumed `1 + 0.30·Str_e`; T-14 with its value mode (§4.4) | (u) | all weapons of the caster; **twice** on `two_bucket` melee projectiles | `W:Eclipse` rev 2821503; `W:Helminth` rev 2836745 (subsumed "2% / 9% / 15% / 30%", since U35.5) |
| Garuda passive | `1 + min(1.00, 0.05·kills)`, decays 0.01 per 2 s after 5 s without a kill | (u) | weapons and melee; twice on `two_bucket` | `W:Garuda/Abilities/Passive`; `F:buffs` §1.14 |
| Nidus Parasitic Link (damage part) | `1 + 0.25·Str_N` (ranks 0.10 / 0.15 / 0.20 / 0.25) | (u) | Nidus and the linked ally | `W:Parasitic_Link` (example `100 × 1.5 + 100 × 0.8 = 230`) |
| Vauban Overdriver | `1 + 0.25·Str_e` | (u) | buffed ally | `W:Universal_Weapon_Bonuses` §Damage Multipliers |
| Excalibur Furious Javelin (augment) | `1 + 0.15·Str_e·N`, N = enemies hit by the Radial Javelin (user count, BI-06 of `10` §5.2); a recast replaces the old value, higher or lower | (u), 16 s × Dur_e | melee only, Exalted Blade and its waves included | `W:Furious_Javelin` §Notes rev 2821626 ("stacks multiplicatively with other sources of Melee Damage"; "Does not multiply with Condition Overload's bonus when additive"); TV-04-56 |
| Longbow Sharpshot | `1 + 3.00` on the next shot after a weak-point hit | (b) | bows | `W:Longbow_Sharpshot`; `M:Arcane` |
| Primary Compression, attacks with `compression_mode = multiplicative` | `1 + b_pc` (E-4.24) | (b) aiming | the explosion and the direct hit that made it (below) | `W:Primary_Compression` rev 2838583 (Acceltra 4.0 m → +320 %, Primed Firestorm 5.76 m → +460.8 %); CO Mechanic §Math ("Primary Compression on projectile weapons") |
| Extinguished Dragon Key | 0.25 | (u) | all | CO Mechanic §Math |
| Range falloff | Φ(d) (`06`); Φ_w of the Exalted Blade waves (`07` E-7.43) | – | attacks with falloff | idem ("but not Beam ramp-up") |
| Bow charge scaling | 1 for every data attack: charged and partial shots are separate data attacks whose damage already holds the charge (`06` §5, OQ-607) | – | charge attacks | idem ("Bow charging and more"); §2.7 |

The multipliers in an attack's `co_omit` set (M(c) on `no_combo` attacks: Argo & Vel throw, Arum Spinosa and Quassus
Prime heavy daggers, Tenet Agendus disk) are no members of G_F. They form the factor O of overview E-11, which leaves
out the CO term on `adding` and on `multiplying` attacks alike and is not applied again in G or Part.

**Primary Compression.** While aiming, the arcane shrinks the explosion radius to 0.2 of its modded value and pays for
each metre lost.

```text
E-4.24  Primary Compression at rank r, while aiming (W:Primary_Compression §Effect, §Notes, rev 2838583)
  b_pc = (0.50 + 0.10·r) · 0.8 · R_read              R_read = `compression_radius` (BP-04), 0.8 of it is lost
  compression_mode = multiplicative :  G_F gets the factor 1 + b_pc
                   = additive       :  A gets + b_pc
                   = none           :  no damage bonus
  ammo efficiency: ΣAE += (0.030 + 0.005·r) · 0.8 · R_mod     into `06` §5.6 (E-6.7), in every mode, never for beams
                                                     R_mod = modded explosion radius of the fired attack
```

- **Meaning of the page's table.** It has one row per attack: the bonus word gives the mode ("Additive" or "Adds",
  "Multiplicative" or "Multiplies"; "Doesn't Work" and "Bugged" give `none`), and "Base Radius" gives the radius that
  the arcane reads. "Compression Effectiveness" is **not** a factor of the bonus: it says how that radius compares with
  the one it "should" be. The bonus is always 80 % per metre read (rank 5); the row of Battacor (3.4 m, +208 %) is a page
  error, 3.4 m gives +272 %. This document keeps no list of attacks: the page import is the source (`10` §3.6, rule 6).
- **Mode of an attack** (BP-03): rules C1 to C5 of `10` §3.4. Every row of the table decides, tested or not: `verdict`
  for the rows that the WFCD list ticks as retested for Update 45 (named in
  `research/findings/round2-2026-12-community-sheets.md` §6.2; Stahlta alt-fire among them), else `listed`. An attack
  without a row follows its parent: the explosion of a projectile multiplies, that of a hitscan attack adds; beams,
  cluster bomblets and lingering clouds get nothing. A cell without an answer ("Untested", or "N/A" beside a bonus as on
  the Vectis Incarnon form) leaves the mode to the same parent rule (Decision, UNVERIFIED).
- **Known bugs.** Trumna and Trumna Prime (both fire modes), Shedu and the alt-fires of Bubonico and Coda Bubonico are
  `none`, level `known_bug`, and their radius does not shrink. The wiki's edits of 2026-12-21 (rev 2836597, 2836731)
  name a test and are newer than the sheet, where they still worked. The intended values are in `10` §3.3 (IGT-19).
- **Direct hits** (C5). A direct hit has no radius of its own. It reads the modded radius of its explosion child and
  takes the child's mode and level: the rows read "Primary Fire + AoE", and the keeper of the WFCD list writes that the
  bonus "applies to both the radial and the direct hit that generated the radial". A fire mode without an explosion
  child, such as Stahlta's automatic fire, gets nothing (CS-T09).
- **Radius read** (BP-04): the attack's own modded radius, except where the page names another one: Quanta 0.5 m (the
  cube, not the 6 m shot), Simulor 5.0 m whatever the orb count, Vectis Incarnon the embed radius of 0.1 m, Mausolon primary
  fire while aiming during the alt-fire 8.0 m. These are **base** radii: radius mods scale them like any other (the page's
  Primed Firestorm column is 1.44 times the base column: Quanta 0.72 m, +57.6 %; Simulor 7.2 m, +576 %; Vectis Incarnon
  0.144 m, +11.52 %). Sporothrix reads its own modded radius without the +4 m of Volatile Variant. TV-04-55; the records
  are in `10` §3.4.
- **CO.** On an `adding` attack the bonus does not reach the CO part, in either mode: as a member of G_F it is omitted,
  as a member of A it never multiplies it (CO Mechanic §Math; TV-04-15). On a `multiplying` attack such as Stahlta's
  charged shot both multiply.
- **Ammo efficiency** is "always granted based on radius lost, regardless of how the damage bonus functions", so also on
  the `none` rows and the bugged ones, at 0.055 per metre lost at rank 5. `06` owns the term.
- **Beams** get neither the bonus nor the efficiency: the arcane "does not work on Continuous Weapons or beam attacks
  with an AoE component".
- Arch-guns follow their rows. The page's older sentence that most of them gain no damage bonus is superseded by the
  rows and by the Update 45 fix (IGT-20). Thrown spearguns have no common rule: Javlok and Scourge throws multiply, Afentis
  and Ferrox throws get nothing.

### 3.2 G: every other weapon-side multiplier

`G` is the product of the factors below; each member is a separate factor (`W:Calculating_Bonuses` §Multiplicative
Stacking; `W:Universal_Weapon_Bonuses` §Damage Multipliers: "All sources are multiplicative to each other and to base
damage bonuses, unless stated otherwise"). On adding attacks G multiplies the CO term too (E-4.3).

| Member | Factor | Class | Value / timing owner | Source |
|---|---|---|---|---|
| Combo multiplier M(c) (M_h on heavies) (the stance hit multiplier S_j and the heavy-attack multiplier H_j are **not** members: ST-1 base factors, `07` E-7.20, E-7.20b, E-4.6) | data | – | `07` | `W:Melee` §Heavy Attack Damage; `F:melee` §3 |
| Ability combo (exalted, T-11) | data | – | `07` | overview T-11 |
| Sniper combo | `1.5 + 0.5·floor(log3(count/MinCombo))` | – | `06` | `W:Sniper_Rifle` |
| Primed Chamber + Charged Chamber (one factor, additive with each other) | `1 + 1.00·[PC] + 0.40·[CC]` on the first shot of a magazine | (b), schedule-driven also under `all_max` | `06` marks | `W:Primed_Chamber`, `W:Charged_Chamber` (Charged Chamber: no effect on sentinel weapons) |
| Synth Charge | `1 + 2.00` on the final shot of a magazine; requires base magazine ≥ 6; not beams (except Catabolyst reload grenade), not Incarnon forms, not whole-magazine alt-fires | (b), schedule-driven | `06` marks | `W:Synth_Charge`; `F:weapon` §16 |
| Beam ramp-up | 0.2 → 1 | – | `06` | CO Mechanic §Math |
| Lasting Purity | 1.6 while aiming | (b) | – | `F:core` §12 (`W:Calculating_Bonuses`) |
| Vauban passive | 1.25 vs incapacitated targets; also a second factor on DoT ticks that land while the target is incapacitated (`M_tick` of E-13, `03` §9.4) | (a) | – | `W:Vauban/Abilities/Passive` (example `… × 1.25 × 1.25`) |
| Ivara Navigator | up to `5·Str_e`, projectiles only (not hitscan), only on projectiles taken over in flight | (u) | – | `W:Universal_Weapon_Bonuses`; `W:Navigator` |
| Mecha Empowered (aura, Mecha set mark) | `1 + 1.50` per aura vs marked target; "applied each time damage is calculated": a second factor on DoT ticks (`M_tick` of E-13, `03` §9.4) | (c) mark uptime | §9 | `W:Mecha_Empowered`; D-041 |
| Dual Coda Torxica spores | 1.50 against an enemy with a spore, for damage of this weapon only; also a second factor 1.50 on DoT ticks that land while the spore lasts (`M_tick` of E-13, `03` §9.4), so a tick carries `1.5² = 2.25`; multiplicative with faction bonuses and with vulnerabilities; it is not a member of V (§5.7) | (c), 20 s from the kill of another enemy, uptime `u_e` | §4.3 (mixture) | `W:Dual_Coda_Torxica` §Notes rev 2810304 ("behaves like a faction damage mod as it is applied twice to status effects. It is however a unique modifier"); TV-04-57 |
| Melee Careen (melee arcane) | 2.5 vs Frozen targets (melee) | (a) | – | `M:Arcane` ("x2.50 Melee Damage against Frozen enemies"); D-068 |
| Devouring Attrition (Phenmor, Laetum: Incarnon form), Devastating Attrition (Felarx: both forms) | `1 + 20.00` with probability 0.50 on instances with k = 0 | (b) | MC: Bernoulli; EV: `1 + 0.5·20` = 11 on the k = 0 branch | `W:Phenmor` ("Damage bonus is multiplicative to base damage bonuses such as Serration"); `W:Felarx` rev 2826718 ("50% chance to deal +2000% damage on non-critical hits", multiplicative with Point Blank and Galvanized Savvy) |
| Braton Incarnon Evo II multishot-pellet damage | `1 + y` on multishot-generated shots only | (b) | perk table | `W:Braton_Incarnon_Genesis` lines 72-75 |
| Torid Incarnon Plentiful Mayhem | `1 + 0.60` on multishot-generated projectiles (normal form) | (b) | – | `F:mods` §9 (`W:Torid_Incarnon_Genesis`) |
| Secondary Surge | `1 + min(cap_r, Σ_casts 0.005·E_after)` on the next shot after one or more ability casts, all pellets of that shot; consumed on firing even on a miss; each cast adds to the stored bonus; separate per weapon; cap_r = 2.00 + 1.00·rank (7.00 at rank 5, ×8); E_after = energy left after each cast | (c) on ability cast; `consume_on = next_shot` | – | `W:Secondary_Surge` §Notes ("+0.5% damage per point of energy that remains after casting", "multiplicative to Hornet Strike", "applies to all additional pellets from multishot", "consumed on firing the weapon, even if it does not hit"); TV-04-24 |
| Peacemaker ramp | `1 + 1.5·min(n_b, 20)/20`, n_b = index of the current **burst** (bursts of 2 shots; the first burst has n_b = 1, so +0.075; the 20th and later bursts ×2.5) | – | `06` (E-6.19 `b_pm`) | `W:Peacemaker` lines 24-35 ("fires in bursts of 2 shots", "+7.5% per burst fired", "(1 + 150% · min(Burst Count, 20)/20)"); TV-04-20 |
| Slam Damage | `1 + Σ` (Seismic Wave 2.00, Nira's set 1.50 per piece, riven splice) on slams | – | `07` | `W:Melee` §Slam Damage |
| Finisher damage | `1 + Σ` finisher bonuses on finishers | – | §7 | `W:Covert_Lethality` |
| Spring-Loaded Broadhead (Daikyu augment) | `1 + 0.40` when the target distance d > 15 m (T-27), once | gate (distance, never assumed) | – | `Module:Mods/data` (cached `Mods_data.json`, MaxRank 5: "Increase damage by +40% if the target is over 15m away"); inspiration `multDAIKYUBroadhead: 0.4` (JS L235-239) agrees on the value; D-404 |
| Tenet Plinx "Alt-Fire" and its explosion: magazine | `Mag_mod`, the modded magazine (10 at the base magazine), relative to the module damage of 100 Impact and 100 Radiation; the attack fires only from a full magazine (`06` §6.4) | – | `06` | `W:Tenet_Plinx` rev 2805127 ("deals 100 Impact on contact and 100 Radiation on explosion, multiplied by the magazine capacity"; "Damage bonus is multiplicative to other damage buffs"); the 1000 of catalogue row 129 is the value after this factor; TV-04-57 |
| Javlok "Spear Throw Explosion": magazine | `1 + 0.20·Mag_mod`: the throw spends the whole magazine and counts the rounds left in it, a full one in the schedule (`06` §6.4); not on the impact of the throw | – | `06` | `W:Javlok` rev 2823944 (`300 × (1 + 6 × 20 %)`; "independent of other modifiers like Serration"); TV-04-57 |
| Double Tap (Latron augment) | `1 + 0.20·min(20, H − 1)` on every pellet of a shot, H = hits since the last reset **including** this shot's hitting pellets; reset (all stacks) after 2 s without a hit or when a shot misses. **Attack filter:** on "Incarnon Form" of the Latron line the factor reaches the explosion only, not the direct hit (`known_bug`; intended: both) | (b) on hit, `hit_unit = pellet`, `reset_on = miss` | – | `W:Double_Tap` §Bugs rev 2800533 ("Only the AoE benefits, not the direct damage"; it beats the general "affects Incarnon Form" of `W:Latron_Incarnon_Genesis`; R2-T5), §Notes ("+20% … stacking 20 times up to a maximum of +400%", "applied on hit to all pellets as damage * 20% * (hits − 1)", multishot 3: +40 %, +100 %, +160 %; "Multiplicatively stacks with damage bonuses like Serration and Faction Damage Bonus"); `all_max`: ×5; TV-04-25 |
| Weapon-made buffing field damage penalty (Mutalist Quanta alt-fire orb, Simulor orb or singularity) | `0.66^f` for f fields passed ("−34% Total Damage per field (multiplicative)") | (u) | – | `W:Buffing_Fields` §Sources table |

Not in G: Sonar (`sonar_mult`, `02`), Secondary Fortifier (`M_OG`, overview E-12), vulnerabilities (`V`, `05`),
Arcane Crepuscular and Tenacious Bond (`sum_cd_abs`, `02`).

**Not in G: the factor 5 of the gauge-fed alternate fires.** These attacks hit for five times the damage that the data
module lists. It is a data factor on the attack's damage (contact and explosion alike, so CO ratios do not change), applied
before ST-1, not a multiplier of the build: Trumna and Trumna Prime "Grenade Impact", Mausolon "Charged Shot Laser",
Cortege "Grenade Impact" and Morgha "Charged Shot", each with its explosion, the arch-guns also in their `(Atmosphere)`
records. The contact of Trumna rests on a reading (PB22 Primaries r114: 500 unmodded, February 2022); for Trumna Prime
(WF r213) and the arch-guns (WF r448, r465, r467) there are verdicts. That the module holds the arsenal's number is shown
for the contact of the two Trumnas only; everywhere else the factor is flagged, alternative 1 (SH-T2). `06` §6.7 owns it.

**Default rule.** A weapon-side source described as a damage *multiplier* that is not in §3.1 joins `G`. A source
described as "+X % (weapon / melee / primary / secondary) damage" with no multiplicative statement joins `A` (the base
bucket of `01`): every page that states the relation for such a buff says "additive with Serration / Pressure Point"
(`W:Universal_Weapon_Bonuses` §Damage list, `W:Vex_Armor`, `W:Elemental_Ward`, `W:Amp_(Ability)`). Unstated items are
marked UNVERIFIED in §5. Vauban passive and Navigator are not on the CO page's omitted list, so they are in `G` and
multiply the adding CO term (UNVERIFIED, OQ-404).

### 3.3 Order inside ST-4 and ST-5

```text
E-4.4  Weapon-side scalar of one instance (refines E-12)
  W_t = q_t · Y · (1 + F) · G · Part · c_k          Y from E-4.3 (G_F inside Y), G from §3.2
```

All factors are commutative except the adding CO term, which must be added inside Y before `(1 + F)`, G, Part and
c_k multiply (overview section 3.1).

### 3.4 Melee projectiles: two weapon-damage buckets

Melee projectiles have a "Melee Damage" bucket `A_m` and a universal "Weapon Damage" bucket `A_w` that multiply each
other; sources that belong to both apply in both; Eclipse and Garuda passive apply twice (multiplicatively); Void
Strike counts once (`W:Exodia_Contagion` §Interactions, `W:Power_Throw` §Notes, `W:Vex_Armor`, `W:Eclipse`;
`F:addmul` §12).

The form of an attack is the behaviour field BP-09 `damage_buckets` of `10` §2.2 (called `mproj_mode` in §2 and in
`01`). Its values:

| `damage_buckets` | Factor (replaces the `max(0, 1 + A)` factor of E-4.3; `01` E-1.11) | Attacks |
|---|---|---|
| `standard` | `max(0, 1 + A)`; universal weapon-damage sources join A only where they apply (Arachne, Vigorous Swap and Holster Amp do not apply to normal melee) | every gun attack without a record, normal melee hits, slams, and melee projectiles without a statement (M4) |
| `two_bucket` | `max(0, 1 + A_m)·max(0, 1 + A_w)`, and `G_F` contains Eclipse² and Garuda² | glaive throws and glaive explosions, Exodia Contagion projectile, Wolf Sledge throw (there the squares are inferred, below) |
| `single_bucket` | `max(0, 1 + A_m + A_w)` (Arachne additive) | Exodia Epidemic only |
| `universal_only` | `max(0, 1 + A_w)`: Pressure Point, Arcane Fury, an Incarnon form's +100 % melee damage and the other members of A_m do nothing | Tenet Grigori and Tenet Agendus "Energy Disk"; the spectral projectiles and their explosions of Ack & Brunt, Ceramic Dagger, Hate and Okina; Tatsu and Tatsu Prime "Soul Swarm Projectile"; Caustacyst and Coda Caustacyst "Corrosive Wave" |
| `melee_only` | `max(0, 1 + A_m)`: no universal weapon damage | Caustacyst and Coda Caustacyst "Corrosive Pool" (its status chance is not affected by mods either) |
| `no_base_mods` | 1: neither bucket | Glory alternate fire; Scyotid alternate fire (no mod raises its damage at all: `unmoddable_damage`, `06`) |

Eclipse and Garuda passive stay single factors of G_F in every form but `two_bucket`.

Each factor is clamped at 0 separately: the clamp of the base bucket is `01`'s (E-1.11, EC-01-44; Decision,
UNVERIFIED, `01` OQ-106), and overview E-11 names this per-factor clamped form. It binds only for a bucket below
−100 % (negative riven Damage without damage mods; TV-04-45).

**Assignment.** The rules, the hand records and their evidence levels are those of BP-09 in `10` §3.4; every attack
receives exactly one value. The ids M1 to M4 stay for references:

| Rule | Attacks | `damage_buckets`, level | Evidence |
|---|---|---|---|
| M1 | an attack with a hand record, or with a catalogue flag `wdmg_mode=…` (rows 155 and 167); a record beats M2 to M4 | the record | below |
| M2 | weapon class Glaive (`07` class), every non-slam attack whose `ShotType` is `Projectile` or `AoE` (the throw and its explosions: "Thrown", "Heavy Attack Glaive", "… Explosion", "… AoE"); Argo & Vel "Heavy Attack Glaive" and "Heavy Attack Glaive AoE" | `two_bucket`, `rule` | `W:Power_Throw`, `W:Eclipse` ("Applies twice on Exodia Contagion and glaive explosions") |
| M3 | melee attack whose `AttackName` starts with "Spectral" (Ack & Brunt, Ceramic Dagger, Hate, Okina pair), and its explosion | `universal_only`, `stated` | the four Genesis pages: "**not** affected by … melee damage bonuses like Pressure Point", affected by universal bonuses |
| M4 | every other melee attack: strikes, heavies, slams (`rule`); other melee projectiles, for example Edun "Polearm Throw" and Syam's shockwaves (`guess`, alternative `universal_only`) | `standard` | OQ-405. Corufell's heavy projectile is confirmed to take Pressure Point (WF r423) |

Records of M1 and what they rest on:

- **`universal_only`, `stated`:** Tenet Grigori (`W:Tenet_Grigori` rev 2795133), Tenet Agendus (`W:Tenet_Agendus` §Tips rev
  2838708: "Unaffected by Melee Damage Mods like Primed Pressure Point"), Tatsu pair (`W:Tatsu_Prime` rev 2789292),
  "Corrosive Wave" (`W:Caustacyst` §Notes rev 2823733, `W:Coda_Caustacyst` rev 2834954).
- **`melee_only`, `stated`:** "Corrosive Pool", by the same two pages.
- **`two_bucket`, `verdict`:** Wolf Sledge "Throw", "Weapon Damage is multiplicative to Melee Damage and CO" (WF r442);
  its bounce and recall explosions follow the throw, as on glaives (UNVERIFIED). `W:Arcane_Arachne` rev 2830457 lists Wolf
  Sledge under "Additively"; the verdict wins (ruling R-G). That Eclipse and Garuda passive apply twice on it is inferred from
  the two buckets (UNVERIFIED, OQ-405): the pages say so only for Exodia Contagion and glaive explosions. Exodia Contagion, `stated`
  (`W:Exodia_Contagion` §Interactions).
- **`single_bucket`, `guess`:** Exodia Epidemic. The page says only that the explosion "scales additively with Universal
  Damage Bonuses" (`W:Exodia_Epidemic` rev 2723781), not whether Pressure Point applies; alternative `universal_only`.
- **`no_base_mods`, `stated`:** Glory (`W:Glory` rev 2783428 lists Base Damage under "Is not affected by"), Scyotid (`W:Scyotid` rev
  2823376: "Damage is not affected by mods").
- **Destreza's spectral rapiers stay `standard`**, flagged, although their name fits M3: the Genesis page says that melee
  damage mods apply (rev 2822192) and is silent on universal damage. A second-hand sheet row says that weapon damage does
  not apply (WF r378): alternative `melee_only`.

That `W:Arcane_Arachne` lists an attack under "Additively" does not make it `single_bucket`: the group contains Tenet
Grigori, on which Pressure Point does nothing (IGT-41, IGT-42 are checks). How CO enters these attacks is a separate
question: §2.14.

```text
E-4.5  Adding CO on a two_bucket attack (glaive throw):
  Y = [B'·max(0, 1 + A_m)·G_F + B_co·C]·max(0, 1 + A_w),  then Y ← max(0, Y)
                                                      G_F here holds Eclipse² and Garuda² (one of each in each bucket)
```

E-4.5 places the adding CO term in the melee-damage bucket ("Condition Overload when additive" is a Melee Damage
member, `F:addmul` §12) so it is multiplied by `max(0, 1 + A_w)`. For Wolf Sledge a verdict says so (WF r442); for
glaives it is a Decision (UNVERIFIED, OQ-405). Multiplying `two_bucket` attacks (Exodia Contagion) use `Y = Y0·(1 + ρ_co·C)·G_F` with `Y0 = B'·max(0, 1 + A_m)·max(0, 1 + A_w)`
(E-4.3 with the two-bucket factor). Both factors carry the clamp of `01` E-1.11, so the clamped forms here and in `01`
are one formula (TV-04-33, TV-04-45).

Bucket membership for melee projectiles: `M` = Pressure Point family, Arcane Fury, Arcane Blade Charger, Steel
Charge, Melee Retaliation, Valkyr Rage passive, Excalibur passive, Kinetic Plating bonus, Void Strike (once); `W` =
Arcane Arachne, Vigorous Swap, Holster Amp, Toxin Elemental Ward, Power Throw, Provoked, Absorb, Metamorphosis,
Shooting Gallery; `M` and `W` = Vex Armor, Deathbringer, Octavia Amp, Rift Torrent, Lethal Levitation. The
placement of Provoked, Absorb, Metamorphosis and Shooting Gallery (listed as universal weapon damage, not tested on
melee projectiles) is UNVERIFIED.

Glaive airborne-throw detonations do not get the heavy-attack crit chance doubling, standing-throw Volatile
explosions do (bug; `02` owns; `F:addmul` §12).

---

## 4. Condition model (T-02)

### 4.1 Classes and triggers

Every effect in §5 declares one class (overview section 6.2, plus class (u) below) and, for classes (b) and (c), a
trigger.

| Class | Trigger ids (examples) | Event source |
|---|---|---|
| (a) target state | `status_count` (n), `cold_stacks`, `target_frozen` (10 Cold stacks or Frozen state, `03`), `target_health_below(f)`, `target_undamaged` (no health or shield damage taken yet; overguard damage does not count), `target_mercy_open` (open to a Mercy Kill, `10` §4.3), `target_incapacitated`, `target_marked`, `target_affected_by(s)` | target state before the instance |
| (b) own events | `on_hit`, `on_crit`, `on_tier1_crit`, `on_big_crit` (k ≥ 2), `on_weak_point_hit`, `on_headshot`, `on_status(s)`, `on_reload`, `on_reload_from_empty`, `on_fire`, `on_miss`, `while_aiming`, `first_shot`, `last_shot`, `combo(c)`, `on_melee_hit_count`, `next_shot_after(x)`, `hits_within(k, Δt)` (k hit units within Δt s), `while_firing`, `on_plain_hit` (a hit unit in which no instance crits (k = 0) and no instance delivers a status proc, `03` §6.4; probability per unit P(k = 0)·P(no delivered proc), independent per CD-03) | the attack's own schedule and rolls (`06`, `07`, `02`) |
| (c) external | `on_kill`, `on_weak_point_kill`, `on_melee_kill`, `on_primary_kill`, `on_ability_cast`, `while_invisible`, `on_wall_latch`, `on_holster`, `on_damaged`, `on_roll`, `on_dodge`, `while_overshields`, `on_shield_break`, `in_zone`, `ally_buffs`, `energy_level`, `shield_level`, `armor_level`, `health_level`, `while_airborne`, `while_crouching`, `while_moving`, `on_pull`, `overguard_level`, `sprint_speed`, `while_channelling` (a channelled ability drains energy), `while_sliding`, `needs_second_enemy` (k): k enemies beside or including the target, as the effect states | user uptime `u_e` and stack count `m_e`; the state inputs SI-01 to SI-06 |
| (u) user-enabled buff | the scenario's buff list: ability buffs and Helminth values (§5.6), target vulnerabilities and debuff abilities (§5.7), squadmates' auras (§5.8), focus nodes (§5.10), companion, squad and environment buffs (§5.11), weapon-made buffing fields, T-13 … T-19 | the user enabling the entry; user value, stacks `m_e` and uptime `u_e` |

Kills are external in every view: the layer views never kill the target, and kills of other enemies are not
modelled (CD-11). "On kill" effects (Galvanized stacks, Merciless, Deadhead, chargers) are therefore class (c) even
when the kill must be made with the same weapon.

**State inputs.** Several triggers ask for a state that one number of the player, the target or the loadout answers. The
scenario holds it as an input of `10` §4.1: SI-01 player resources (`energy_level`, `shield_level`, `armor_level`,
`health_level`, `while_overshields`, `overguard_level`, `sprint_speed`), SI-02 player flags (`while_invisible`,
`while_airborne`, `while_channelling`, `while_sliding`), SI-03 target health (`target_health_below`, `target_undamaged`,
`target_mercy_open`), SI-04 loadout statements, SI-05 other enemies nearby (`needs_second_enemy`) and SI-06 the frame. An
input that is not set leaves the effect to T-02 (§4.3).

**Class (u) (overview 6.2, adopted from OQ-431).** An effect that exists only because the user put it in the
scenario's buff list (or switched on T-13 … T-19) is class (u): its activation (the cast, the squadmate's aura, the
companion) is the user's statement, not a condition of the build. It applies with its user inputs (value or caster
Strength, stacks `m_e`, uptime `u_e`; defaults max and 1) in **every** T-02 mode; T-02 governs only effects whose
activation comes from mods, arcanes, set bonuses, Incarnon perks or weapon passives of the build (Decision; the overview
defines T-13 and T-14 with no reference to T-02). Conditions **inside** a class (u) effect keep their own handling:
target-state conditions (Grave Spirit vs Doomed, Biting Frost vs frozen, Shadow Haze vs Reap-affected, Firing Line vs
Lifted) are class (a) sub-conditions and follow T-02 like any class (a) term; gates (melee only,
headshots, weapon class) apply as gates.

**Triggers are not gates.** A trigger is the event that starts an effect; a gate is a property every instance must
have to use it (§4.3). Under `all_max` every class (b) and (c) trigger is assumed to have fired, even when the
scenario makes the event impossible (Arcane Rage with T-03 = `body`; Decision, the meaning of the mode; the exceptions
are in §4.3). Under `simulated` the event rates of E-4.9 apply: `on_headshot` has rate (hit units per second) on the direct instances with hs_i = 1, and
`on_weak_point_hit` on those with wp_i = 1 (`02` E-2.4, E-2.10: the evaluated part r_i is the T-03 part,
`part(<name>)` included, or the body part for `torso_only` attacks; a T-32 weak spot on the hit part makes wp_i = 1
even on a body hit), and 0 otherwise; radial instances, DoT ticks and extra hits never count as headshots or
weak-point hits (overview T-03; E-7 radial branch: the body part, or the parent instance's part for
`radial_parent_part` attacks, wp = hs = 0, `02` E-2.10).

**Hit units.** "On hit" means different things per effect, so every on-hit-type effect carries a `hit_unit`
(§4.2): `pellet` (each pellet instance, the default; Double Tap: "Additional hits caused by … Multishot will allow
each bullet to trigger multiple stacks"), `shot` (all pellets of one shot on one target count once; Secondary
Enervate, whose page says hitscan multishot and shotgun-sidearm pellets count once and projectiles of one shot
register once within a grace period), `instance` (every damage instance including extra hits; Arcane Strike and
other melee "on hit" arcanes: one per melee hit instance; Cascadia Flare: "Only one stack can be added per damage
instance", also when one hit applies several Heat procs, `W:Cascadia_Flare` §Notes rev 2827729), `input` (one per
melee input, whatever its number of strikes, extra hits or enemies hit: the first strike of each input carries `07`'s flag `input_start`; Melee
Animosity: "Only provides 1 stack per melee input, regardless of how many enemies are hit", `W:Melee_Animosity`
§Notes). Extra hits count as hits for on-hit effects (`W:Extra_Hit`
§Interactions: "Extra Hits can trigger "on-hit" effects like Secondary Enervate and Double Tap"), each as one more
unit of its effect's `hit_unit` (Decision; whether an extra hit in the same game tick as its parent merges with it
for one-per-tick effects is UNVERIFIED, OQ-436). That the one-stack rule of Cascadia Flare also holds for Primary
Frostbite, Primary Blight and Conjunction Voltage is stated on no page (UNVERIFIED; they use `instance` by analogy).

**Shared stacks.** The same arcane can sit on several weapons at once, because exalted weapons and arch-guns have slots of
their own. The field `stack_scope` (§4.2) says whether they share one count: `loadout` for Primary Frostbite, Primary
Blight, Conjunction Voltage and Cascadia Flare ("they will all share the same buff", on each of the four pages), `weapon` for
every other effect (stated for Primary Merciless, Secondary Surge and, since Update 42, Secondary Enervate). With
`loadout`, hits of the other weapon add stacks too; one weapon is evaluated at a time, so they enter as a user stack count.

### 4.2 Effect state machine

Every effect record of the curated effects data (§5) carries the fields below. Fields marked "data for" are read by
the named document; `04` fills them.

| Field | Values | Meaning, reader |
|---|---|---|
| `id`, `source` | text | effect identity (mod, arcane, ability, perk) and its citation |
| `class` | `–`, (a), (b), (c), (u) | condition class (§4.1); `–` = unconditional |
| `bucket`, `value` | overview symbol; fraction or factor at max rank | where the value enters (§5 intro) |
| `rank_rule` | `prop` (`value·(r + 1)/(R_max + 1)`) or `affine(a, b)` (`a + b·r`) or `table` or `gated(r_min)` | per-rank scaling, filled from `09` E-9.13 and X-RANK (§1.5) |
| `element`, `combines`, `position` | DamageType; bool; `mod_slot` / `warframe_arcane` (`01` §4.10.1 position 10: Theorem Demulcent) / `innate_group` / `non_combining` | data for `01` §4.10 (combination order) |
| `dot_scaling` | bool | data for `03`: whether an elemental bonus also raises its element's DoT (`dot_elem`) |
| `universal_weapon_damage` | bool | data for `01` and §3.4: the source is "weapon damage" (bucket W of melee projectiles) |
| `layer_mask`, `type_mask` | subset of {OG, SH, HP}; set of DamageType or `all` | data for `05` (vulnerability entries, §5.7); default `{HP}` and `all` |
| `dot_mask` | set of status types, `all` or `none` | data for `03` and `05`: which DoT ticks a vulnerability raises; values in §5.7 (BI-04 of `10` §5.2 overrides) |
| `xh_sees_parent_procs` | bool, default false | extra-hit sources only: the extra hit is evaluated after the procs of its parent; values in §6.2 (T-44 `extra_hit_order`) |
| `trigger`, `chance` p | §4.1 trigger id; fraction | independent draw per trigger event (`U-6` key `mechanic id` = effect id) |
| `hit_unit` | `pellet`, `shot`, `instance`, `input` | what one "hit" is for on-hit triggers and counters (§4.1) |
| `stack_scope` | `weapon` (default), `loadout` | whether the same effect on several weapons keeps one count per weapon or one for all (§4.1) |
| `gain` g, `max_stacks` m, `per_stack` v | count; count (or `none`: unbounded until reset); value | stack arithmetic |
| `duration` D, `refresh` | s; `refresh` / `no_refresh_while_active` | timer |
| `stack_timer` | `shared_lose_one`, `shared_lose_all`, `independent` | expiry rule |
| `decay` | `none`, `linear(D)`, `garuda`, `idle(t_idle, rate)` | value decay (`idle`: after t_idle s without a trigger, lose `rate` per second: Primal Rage 0.01/s after 5 s, Valkyr Rage, Garuda) |
| `consume_on` | `none`, `next_shot`, `next_heavy`, `next_shots(k)` | the buff is used up by the next qualifying use (Secondary Surge, Longbow Sharpshot, Melee Animosity, Molt Vigor next cast, Deadly Maneuvers 2 shots) |
| `reset_on` | `none` or (event, count) | all stacks and counters return to 0 after `count` events of that kind (Secondary Enervate (`on_big_crit`, rank + 1); Double Tap (`on_miss`, 1); Strun Incarnon Blazing Barrel (`on_reload`, 1)) |
| `gate`, `attack_gate` | instance properties | checked at use: heavy, slide, slam, finisher, headshot, weak-point hit, distance, aiming state (§4.3) |
| `weapon_class_scope` | set | primary, secondary, melee, archgun, exalted, robotic, Incarnon form, battery, bow, sniper, shotgun, pistol … (`W:Extra_Hit` applicability, arcane descriptions) |
| `str_scaled`, `dur_scaled` | bool | the value scales with the caster's Strength, the duration with the caster's Duration (§4.4) |
| `str_read` | `snapshot`, `dynamic`, `unknown` (default) | when the buff reads the Strength of its caster (§4.4) |
| `caster` | `self`, `ally`, `fixed` | whose Strength and Duration apply (§4.4); `fixed` = not scaled |

```text
E-4.8  State machine (MC; EV uses E-4.9)
  on trigger event at time τ, with probability p:
     if refresh = no_refresh_while_active and stacks > 0: ignore
     stacks ← min(m, stacks + g)                         (m = none: no cap)
     shared_*      : expiry ← τ + D
     independent   : add one timer τ + D per gained stack; at the cap the oldest timer is replaced
  at expiry τ_e:
     shared_lose_one : stacks ← stacks − 1; if stacks > 0: expiry ← τ_e + D
     shared_lose_all : stacks ← 0
     independent     : stacks ← stacks − 1 (that timer only)
  on an event counted by reset_on = (kind, k): counter ← counter + 1; if counter = k: stacks ← 0, counter ← 0
  consume_on: after the qualifying use (the next shot fired, the next heavy, k shots) has read the value:
     stacks ← 0 (Secondary Surge: even if the shot misses)
  value(τ) = v · stacks(τ) · decay(τ)          decay(τ) = 1; linear: 1 − (τ − τ_trigger)/D; garuda (§3.1);
                                               idle: value − rate·max(0, τ − τ_last − t_idle), floored at 0
  an instance at time τ uses value(τ⁻) (state before the instance; CD-04) if its gate holds
```

Effects whose state is driven by the user rather than by events (Secondary Outburst: "per combo multiplier consumed"
on the swap; Molt Augmented kills; Vex Armor charge) are class (c) or (u) with the stack count `m_e` as the user
input; the state machine is not run for them.

Stack timers per family (sources: `F:mods` §6.1, §11; `W:Galvanized_Shot` §Notes; per-arcane notes as cited):

| `stack_timer` | Effects |
|---|---|
| `shared_lose_one` | Galvanized Aptitude, Savvy, Shot, Chamber, Diffusion, Hell, Steel, Elementalist, Reflex ("when the buff times out, one stack is lost and the timer resets"); Primary and Secondary Merciless (4 s, full decay 48 s); Primary and Secondary Deadhead (24 s, full decay 72 s) and Primary and Secondary Dexterity (20 s) (`W:Primary_Deadhead` line 32, `W:Secondary_Deadhead` line 32, `W:Primary_Dexterity` line 31, `W:Secondary_Dexterity` line 31: "When the buff times out, one stack is lost and the buff duration resets"; `W:Primary_Merciless` §Tips: Deadhead "can last for a total of 72 seconds") |
| `independent` | Galvanized Scope, Galvanized Crosshairs (each stack its own 12 s timer) |
| `shared_lose_all` | Primary Frostbite and Primary Blight (12 s; `W:Primary_Frostbite` §Notes: "If the 12 second timer expires without applying a fresh Cold status effect, all stacks are removed … consistent with … Primary Blight and Cascadia Flare"), Cascadia Flare (10 s), Conjunction Voltage (12 s; `W:Conjunction_Voltage` rev 2797464: "all stacks are removed"), Primary Crux (10 s; `W:Primary_Crux` rev 2821074: "All stacks are lost when the buff's duration expires"), Split Flights (2 s; `W:Split_Flights` rev 2823480: "Stacks expire all at once after 2 seconds without a hit"), Pain Points (5 s; `W:Pain_Points` rev 2836912: "all stacks expiring once the most recent one expires"), Melee Exposure (25 s; `W:Melee_Exposure` rev 2825211: "all will expire at once when the duration ends"), Arcane Hot Shot (10 s; `W:Arcane_Hot_Shot`: "All stacks of the buff expire simultaneously") |
| single stack, `refresh` | most chance-on-event arcanes (Fury, Rage, Rise, Awakening, Strike, Velocity, Acceleration, Tempo, Avenger …) (`M:Arcane` `IsRefreshable = true`) |
| single stack, `no_refresh_while_active` | Arcane Arachne, Arcane Precision, Melee Influence, Secondary Encumber-type effects with `IsRefreshable = false` (`M:Arcane`; `W:Arcane_Precision` "not refreshed by further hits"); Death's Harvest vulnerability ("cannot be refreshed … has to fully expire") |

### 4.3 Evaluation per T-02 mode

| T-02 | Class (a) | Class (b) | Class (c) | Class (u) |
|---|---|---|---|---|
| `all_max` | count-based terms use n per T-05 and n_COL from the state; every threshold true, except `target_undamaged` (off) and `target_mercy_open` (only for units that show the prompt) | `stacks = m` from t = 0 | `stacks = m` from t = 0 | user inputs (default `m_e` max, `u_e` = 1) |
| `none` | 0 | 0 | 0 | user inputs (unchanged) |
| `simulated` | from the target state: expected (EV) or live (MC); health thresholds only in the `layered` pass, false in the non-depleting views (the target stays at full health) | E-4.8 driven by the attack's own events from the fresh state (stacks 0) | `u_e·v·m_e` over the window (default u = 1, m = max; `needs_second_enemy`: 0) (Decision: external events are not simulated) | user inputs (unchanged) |

**What answers first.** The table is the last of five steps. The state of a conditional effect is decided by E-10.2 (`10`
§4.2, adopted in overview §6.2): the user's override for the effect; T-02 = `none`; a state input the user set; a fact that
settles it (frame, loadout statement); then the T-02 mode. The exceptions to the mode stand in overview §6.2, (i) to (v): loadout
statements are off until stated; an effect that needs a second enemy is 0 under `simulated`; `target_undamaged` is off
under `all_max`; passives with a special action follow their BP-28 row; effects that count hits within one shot need
enough pellets. In the non-depleting views under `simulated`, `target_undamaged` holds only up to the first instance that
damages health or shields. `target_mercy_open` is worked out where possible (`10` §4.3).

Class (u) stands outside T-02: overview 6.2 has adopted the class and its column.

Gates are never assumed: an effect gated on "heavy attack", "slide attack", "first shot", "weak-point hit" (wp_i of
`02` E-2.4, §4.1),
a target distance (T-27) or a weapon class applies only to instances that have that property, in every mode. "While
aiming" and "while invisible" are conditions, not gates: true under `all_max`, user uptime under `simulated`
(Decision). Unconditional parts of a conditional mod (Galvanized Aptitude's +80 % status chance, Merciless +30 %
reload) apply in every mode. First/last-shot factors are schedule-driven in every mode (overview section 6.2).

**Effects without a maximum.** An effect whose stacks have no cap but a reset (`max_stacks = none`, Secondary
Enervate) has no "max stacks" value; it is evaluated as under `simulated` in both `all_max` and `simulated`, and is
off under `none` (Decision, like the schedule-driven first/last-shot factors). Secondary Enervate is the only one. Hata-Satya
is not: its bonus "is capped at 500% at all mod ranks" (`W:Hata-Satya` rev 2657473), so it is an ordinary effect with
`max_stacks` 417 (0.012 each, capped at +5.00), and `all_max` gives CC_rel +5.00.

**Timing stats (Decision, aligned with `06` §5.9).** Effects on fire rate, attack speed, reload, charge time, burst
delay, magazine or ammo efficiency change the shot schedule, which overview 4.1 keeps free of random draws. They are
therefore never driven by random events: under `all_max` and `none` they are on at max or off for the whole window;
under `simulated`, effects triggered by deterministic schedule events (on reload, on reload from empty, first and last
shot) follow those events as `06` §5.9 defines, and effects with random or external triggers (Arcane Acceleration,
Velocity, Tempo, Momentum and Strike, Shotgun Vendetta, Primary Crux ammo efficiency, Conjunction Voltage reload,
Berserker Fury, Merulina Guardian, Combo Fury) enter as `u_e × max value` with the class (c) uptime input (default 1)
in both evaluators. An alternative (iterating E-4.9 to a fixed point between the fire rate and the trigger rate) is
recorded in OQ-432; `06` OQ-621 owns the conflict with overview 6.2.

**Nonlinear use of a partial uptime.** A class (c) or (u) value with uptime `u_e < 1` enters linear uses (a bucket
whose contribution to the expected damage is linear) as `u_e·v·m_e`. Where the effect enters a product of two of its
own factors, or any nonlinear function, the EV evaluator uses the **mixture** (on with probability `u_e`, off with
`1 − u_e`, correlated for an instance and the DoT it seeds), never `f(E[x])` (overview CD-13). The case that matters:
Mecha Empowered, Vauban passive and the spores of Dual Coda Torxica, which multiply a DoT twice (seed through G, tick
through `M_tick` of E-13):
`E = 1 + u·((1 + v)² − 1)`, not `(1 + u·v)²` (TV-04-41). MC draws on/off intervals: an alternating process with the
effect's on-time (Mecha: the mark duration) and period (the mark interval), random phase per run, so that the uptime
is `u_e` and an instance and its DoT ticks see correlated states.

```text
E-4.9  EV steady state of a class (b) effect under `simulated` (Poisson trigger approximation)
  λ = p · (rate of trigger events)       on_hit: hit units/s of the effect's hit_unit (pellets/s, shots/s,
                                            instances/s incl. extra hits, or melee inputs/s, §4.1);
                                            on_crit: pellets/s·P(k ≥ 1);
                                            on_big_crit: P(k ≥ 2) per unit; on_status(s): λ_s (02);
                                            on_headshot: hit units/s of direct instances with hs_i = 1, else 0;
                                            on_weak_point_hit: hit units/s of direct instances with wp_i = 1
                                            (02 E-2.4, E-2.10; §4.1), else 0;
                                            on_plain_hit: hit units/s · P(k = 0)·P(no delivered proc) (CD-03);
                                            each Xata's Whisper extra hit counts with probability 1 (§5.12);
                                            on_reload: reloads/s; radial instances, DoT ticks and extra hits never
                                            count for on_headshot or on_weak_point_hit
  q = exp(−λ·D)
  single stack (m = 1, refresh):         E[value] = v·(1 − q)
  independent timers:                     E[stacks] = E[min(N, m)],  N ~ Poisson(λ·D)
  shared_lose_one: post-event state k (1..m) is a Markov chain
     k' = min(m, max(0, k − i) + g),   P(i) = q^i·(1 − q)     (i = number of full timeouts in the gap)
     time-average E[stacks] = Σ_k π_k · Σ_(i=0..k−1) (k − i)·(q^i − q^(i+1))
  shared_lose_all: E[stacks] = E[min(m, number of trigger events since the last gap longer than D)]
     (renewal; 08 computes it from the Poisson process, OQ-427)
  reset_on (Secondary Enervate): renewal-reward average over reset cycles, E-4.21 (§5.4)
  window mode: 08 walks the expectation through time with the same chain
```

The m = 1 case of the shared chain reduces to `1 − q`, matching the single-stack formula. EV results of E-4.9 are
approximations whose accuracy `08` checks against MC (overview section 4.4).

### 4.4 Strength at the caster

```text
E-4.10  Strength-scaled buff value
  value_e  = listed_e(rank) · Str_e
  Str_own(e) = (1 + Σ s_i) · (1 + 0.25·Str_Nidus)          T-33 = derive (default): s_i = the build's Strength sources
                                                           (§5.14) whose scope covers ability e, additive; the last
                                                           factor only while Parasitic Link is on (§3.1)
             = T-20                                        T-33 = manual: the user's total
  Str_e, caster = self:   by str_read of e
             snapshot : Str_cast,e = Str_own(e) + the next-cast sources the user marks as used for this cast (inside the
                        sum Σ s_i), or the value the user types; fixed for the window
             dynamic  : Str_own(e) at the time the buff is used; next-cast sources add nothing (UNVERIFIED)
             unknown  : Str_own(e), one value for the whole window; level `guess`
  Str_e, caster = ally:   the per-buff caster Strength of T-33 (default 1.0)
  T-13 … T-17 (Roar, Eclipse, Xata's Whisper, Toxic Lash, Nourish), by value mode (overview §6.1):
             auto (default) : listed_e · Str_e, listed_e = the native value if the build's frame owns the ability, else
                              the subsumed one (§5.6); for an ally's Roar the subsumed value unless the user picks native
             manual         : the number the user types, already scaled; no further Strength factor
  duration_e = listed duration_e · Dur_e   for dur_scaled effects; Dur_e = caster Ability Duration: T-33's self-cast
            Ability Duration for caster = self, the buff's class (u) caster input for caster = ally (§4.1); default
            1.0 for both
```

**When Strength is read** (`str_read`). `W:Snapshotting` rev 2827258: abilities use the stats "of the Warframe that cast
them, polled at the moment of casting", but "weapon buffs like Wrathful Advance or Shock Trooper are dynamically updated".
Its list "is not comprehensive".

| `str_read` | Buffs | Level | Source |
|---|---|---|---|
| `snapshot` | the base damage of exalted weapons ("most", says the page) | `stated` | `W:Snapshotting` |
| `snapshot` | Noctua; Elusive Retribution; Mass Vitrify (its vulnerability, §5.7) | `stated` | `W:Snapshotting` |
| `snapshot` | Peacemaker (the innate damage bonus only) | `stated` | `W:Snapshotting`; `W:Peacemaker` rev 2821492 |
| `snapshot` | Vex Armor (a recast takes the new Strength only for the part, Scorn or Fury, that is below its limit) | `stated` | `W:Snapshotting`; `W:Vex_Armor` rev 2839272 |
| `snapshot` | Cathode Grace | `stated` | `W:Cathode_Grace` rev 2816078 ("snapshotted on cast") |
| `snapshot` | Silken Stride | `stated` | `W:Silken_Stride` rev 2834384 ("Damage bonus is calculated on ability cast") |
| `snapshot` | Penance | `stated` | `W:Penance` rev 2837532 ("Recasting will always use the strength value of the initial cast") |
| `snapshot` | Razorwing Blitz (read when Razorwing is cast, not when a later cast triggers the buff) | `stated` | `W:Razorwing_Blitz` rev 2821572 |
| `snapshot` | Blazing Glory (read when Glory on High is cast; its Rapid Glory reads when Glory on High ends) | `stated` | `W:Blazing_Glory` rev 2837404 |
| `snapshot` | Haste Mote (read when the reservoir is placed) | `stated` | `W:Reservoirs` rev 2821603 ("will remain at that Ability Strength percentage indefinitely") |
| `snapshot` | Empowered Quiver | `stated` | `W:Empowered_Quiver` rev 2837996 ("Bonus values are snapshot at cast time") |
| `dynamic` | Wrathful Advance, Shock Trooper | `stated` | `W:Snapshotting` |
| `unknown` | every other buff | `guess` | no page found that speaks of it (wiki search for "snapshot", 2026-12-30), so it keeps one build Strength; the user can switch it to `snapshot` (OQ-450) |

- **Next-cast sources** (scope `next_cast` in §5.14: Molt Vigor, Power Ramp, Camisado, Energy Conversion, Power Drain,
  Empower, Velox Conclusion, Protea's 4th cast) are used up by one cast. They count only in the Str_cast of a `snapshot` entry and only when
  the user marks them as used for that cast: in full, never as a time average and not by T-02 alone (Decision). Without
  such a mark and without a timed source the three readings give the same number.
- Sources that depend on a condition (Growing Power, Molt Augmented, Arcane Crepuscular …) follow their class and T-02 (§4.3)
  before they enter Σ s_i.

Decaying buffs (Metamorphosis Day `+0.25·Str` decaying linearly to 0 over `25·Dur_e` s; Wrathful Advance `10·Dur_e` s;
Covenant `12·Dur_e` s; Redline by battery; Primal Rage and Valkyr Rage idle decay): a class (c) effect uses the
**peak** under `all_max` and `u_e·(time average)` under `simulated`; a class (u) buff uses the peak by default and
offers the time average as a user choice. The time average is taken over one cast cycle with a recast at expiry
(linear decay to 0: half the peak; Decision, UNVERIFIED). MC uses the same constant (external events are not
simulated, §4.3).

Strength sources are additive with each other (Intensify, Molt Augmented, Arcane Crepuscular, Crimson shard,
Growing Power, Power Donation …; `F:buffs` §0) except Parasitic Link (multiplicative). §5.14 lists them. Toggle T-33 (overview
§6.1) selects the mode: `derive` (default) adds up the sources of the build and gives 1.0 when it has none; `manual` takes
T-20 as the user's total. T-33 also carries the per-buff caster Strength of ally buffs (default 1.0), the Strength at cast per
snapshotting buff and the self-cast Ability Duration Dur_e (default 1.0).

Toggle T-37 (overview §6.1) sets the `caster` field (§4.2) of T-13 (Roar): `self` or `ally`, default `ally`. T-14 …
T-16 (Eclipse, Xata's Whisper, Toxic Lash) act only on the caster's own weapons (§5.6 "self only"; `W:Eclipse` L9,
`W:Xata's_Whisper` L8, `W:Toxic_Lash` L14) and are always `self` (overview T-37, adopted from `09` OQ-926). In value
mode `auto` the caster decides which Strength scales Roar; in both modes it decides whether the Helminth rule `09` E-9.32
applies (only to self-cast buffs). T-16 implies that Saryn is the frame (overview T-16, D-037).

---

## 5. Effects catalogue

The curated effects data (overview section 1.5: "a hand-authored table keyed by mod identity") is built from this
section. Every entry has the record fields of §4.2 (`bucket` is an overview symbol, `value` is at max rank).
Buckets use the overview symbols; `A` = `sum_base_dmg`, `CC_rel` = `sum_cc_rel`, `CC_abs` = `sum_cc_abs`,
`CD_rel` = `sum_cd_rel`, `CD_abs` = `sum_cd_abs`, `SC_rel` = `sum_sc_rel`, `MS` = `sum_ms`, `E[t]` =
`sum_elem[t]` (non-combining unless stated), `F` = `sum_faction`, `A_sd` = `sum_status_dmg`, `A_sd,s` =
`status_dmg_type[s]`, `SD` = `sum_status_dur`, `FR`, `AS`, `RL` = fire rate, attack speed, reload speed buckets
(`06`, `07`), `Str` = strength source (§4.4), `V` = vulnerability (§5.7), `MS0+`, `SC0+` = flat base additions
(`02`), `M_dot` = DoT multiplier of E-13 (`03`), the product of `V_sd` (the status-damage vulnerability group,
`V_sd = 1 + Σ v_j`, additive, snapshotted at proc creation, `03` §9.4) and `M_tick` (target-condition second dips read
at tick time). Class column: (a), (b), (c), (u) of §4.1; "–" = unconditional.

### 5.1 Unconditional weapon-mod stat lines

Unconditional mod values come from the data (Public Export `levelStats` text, wiki `Module:Mods/data`), not from
this document; this table fixes the bucket of each stat line so the importer can map the text. Every line of a mod is
mapped by its own text, never by the mod or its `UpgradeTypes` (`01` §4.8 R2). The physical mods that Update 45 reworked
therefore need no entry: the "+60% Damage" line of Crash Course, Full Contact and Pummel is A, their other line is
`sum_phys[t]`.

| Stat line (examples) | Bucket | Owner of the arithmetic |
|---|---|---|
| "+X % Damage" on guns (Serration, Hornet Strike, Point Blank, Heavy Caliber, riven Damage) | A | `01` |
| "+X % Melee Damage" (Pressure Point family, Spoiled Strike, Sacrificial Pressure) | A (melee) | `01` |
| "+X % Melee Damage on Heavy Attack" (Killing Blow, riven splice) | A, gate: heavy attacks | `01`, `07` |
| "+X % Impact / Puncture / Slash" | `sum_phys[t]` | `01` |
| "+X % Heat / Cold / Electricity / Toxin" | element combination | `01` |
| "+X % Blast / Corrosive / Gas / Magnetic / Radiation / Viral" (riven splices, Biotic Rounds, the Caustic mods below) | E[t] (non-combining) | `01` |
| "+X % Tau Damage" (Sensate mods: +0.90; the arch-weapon mods Sensate Barrel and Sensate Edge +1.20) | T (`sum_tau`), a fraction of the total base. It never pairs with an element; with an eligible modded physical type it becomes Bind, Marrow or Rend | `01` (E-1.16) |
| "Damage to <Faction>" (Bane, Expel, Cleanse, Smite, riven) | F | `01` |
| "+X % Critical Chance" (melee lines "x2 for Heavy Attacks") | CC_rel (doubled on heavies where stated) | `02` |
| "+X % Critical Damage" | CD_rel | `02` |
| "+X % Multishot" | MS | `02` |
| "+X % Status Chance" | SC_rel | `02` |
| "+X % Status Duration" | SD | `03` |
| "+X % Status Damage" (Elementalist family) | A_sd | `03` |
| "+X % Weak Point Damage", also spelled "Weakpoint" (Acuity, Seek, Focus Fire, Overkill, Crack Shot); with "to enemies …" behind it the line is conditional (§5.3) | `sum_wp_dmg` | `02` |
| "+X % Weak Point Critical Chance" | CC_rel on weak-point hits | `02` |
| headshot multiplier lines (Deadhead "+30 % to Headshot Multiplier", Target Acquired) | `sum_hs_mult` | `02` |
| "+X % Fire Rate (x2 for Bows)" (doubled only where the text has these words), "+X % Attack Speed", reload, magazine, ammo efficiency, charge rate | FR, AS, RL, magazine, AE | `06`, `07` |
| "+X % Finisher Damage" | finisher factor | §7 |
| "+X % Slam Attack Damage" | Slam Damage factor in G | `07` |
| "+X % Direct Damage per Status" | C (§2) | here |
| "+X % Projectile Speed", "+X % Blast Radius" / radius, beam length and gun range | ΣPS, ΣRadius, beam length (no direct damage factor) | `06` (E-6.20 falloff distances, E-6.22 flight time, §8.4 range limit); the modded radius is also R_mod of Primary Compression (§3.1) |
| zoom, recoil, accuracy, punch through, melee range, noise | no damage effect (zoom-level crit and headshot bonuses of a weapon are class (b) `while_aiming`, §5.12) | – |

**Caustic mods (Update 45).** Seven mods with +0.60 Corrosive (E[COR], non-combining) and a second line that follows
its own row: Caustic Induction (rifle) FR +0.40, Caustic Ruinate (shotgun) CD_rel +0.40, Caustic Fortuity (pistol)
CC_rel +0.40, Caustic Span (melee) range +1 m, Caustic Bloodlust (beast claws) AS +0.10, Caustic Barillet (arch-gun)
ammo maximum +0.40, Caustic Severity (archmelee) A +0.40. Rank 3, both lines proportional. Caustic Induction's text
lacks "(x2 for Bows)", and "the effect is not doubled for bows" (`W:Caustic_Induction` §Notes, rev 2839036; the other
six: `M:Mods` and the pages of the same names).

### 5.2 Galvanized mods

Source: `F:mods` §6.1 (`W:Galvanized_Mods` and each mod page, `Module:Mods/data`). Stacks: on kill with the weapon
carrying the mod (status kills count), class (c); the stacked bonus applies only to that weapon; same mod on a normal
and an exalted weapon: both benefit (some exalted weapons keep separate stacks).

| Mod (class) | Unconditional part | Stacked part (per stack × max) | Timer | Bucket |
|---|---|---|---|---|
| Galvanized Chamber (rifle) | MS +0.80 | MS +0.30 × 5 (max +2.30) | 20 s, `shared_lose_one` | MS |
| Galvanized Diffusion (pistol) | MS +1.10 | MS +0.30 × 4 (max +2.30) | 20 s | MS |
| Galvanized Hell (shotgun) | MS +1.10 | MS +0.30 × 4 | 20 s | MS |
| Galvanized Aptitude (rifle) | SC_rel +0.80 | C +0.40·n × 2 | 20 s | SC_rel; C |
| Galvanized Savvy (shotgun) | SC_rel +0.80 | C +0.40·n × 2 | 20 s | SC_rel; C |
| Galvanized Shot (pistol) | SC_rel +0.80 | C +0.40·n × 3 | 14 s | SC_rel; C |
| Galvanized Scope (rifle) | on weak-point hit: CC_rel +1.20 while aiming, 12 s (b) | on weak-point kill (on headshot kill before Update 44; Hotfix 44.0.2 only corrected the card text): CC_rel +0.40 × 5, while aiming | 12 s, `independent` | CC_rel |
| Galvanized Crosshairs (pistol) | as Scope | +0.40 × 5 | 12 s, `independent` | CC_rel |
| Galvanized Acceleration (shotgun, exilus) | projectile speed +0.30 | +0.30 × 2 | 10 s | ΣPS (`06` E-6.20, E-6.22; no direct damage) |
| Galvanized Steel (melee) | CC_rel +1.10 (×2 on heavies, heavy total +2.20 since U37.0.4) | CD_rel +0.30 × 4 | 20 s | CC_rel; CD_rel |
| Galvanized Elementalist (melee) | A_sd +0.80 | SC_rel +0.30 × 4 | 20 s | A_sd; SC_rel |
| Galvanized Reflex (melee) | heavy attack efficiency +0.50 | initial combo +20.46 × 4 (+81.84) | 20 s | `07` |

Galvanized Reflex values are the stats table of `W:Galvanized_Reflex` (rank 10: `+50% … +20.46 … +81.84`);
`Module:Mods/data` describes the same stack as "+20 Initial Combo" (rounded). Galvanized Steel and Elementalist stacks gained with archmelee do not apply there (bug, `F:mods` §6.1). Robotic weapons
gain stacks only from the player's kills with a weapon carrying the same mod. Galvanized Reflex on a normal and an exalted
melee weapon has one counter for both, and only the weapon with the latest kill has the effect (`W:Galvanized_Reflex`
§Notes, rev 2839295).

### 5.3 Other conditional and special weapon mods

Values at max rank from `Module:Mods/data` (via `F:mods` §6.2) unless another source is named.

| Mod | Bucket and value | Class, trigger, duration, stacks | Source |
|---|---|---|---|
| Condition Overload (melee) | C +0.80·n | (a) | §2.1 |
| Blood Rush (melee) | CC_rel +0.40·(M(c) − 1) | (b) combo | `W:Blood_Rush` (U26 additive, U30.5 0.60 → 0.40) |
| Weeping Wounds (melee) | SC_rel +0.40·(M(c) − 1) | (b) combo | `W:Weeping_Wounds` |
| Berserker Fury (melee) | AS +0.35 per stack × 2 | (c) on melee kill, 10 s | `F:mods` §6.2 |
| Argon Scope (rifle) / Hydraulic Crosshairs (pistol) / Laser Sight (shotgun) | CC_rel +1.35 / +1.35 / +1.20 while aiming | (b) on weak-point hit, 9 s | idem; `W:Argon_Scope` |
| Bladed Rounds (rifle) / Sharpened Bullets (pistol) / Shrapnel Shot (shotgun) | CD_rel +1.20 / +0.75 / +0.99 while aiming | (c) on kill, 9 s | idem |
| Catalyzer Link / Embedded Catalyzer / Nano-Applicator | SC_rel +0.60 / +0.90 / +0.90 while aiming | (c) on ability cast, 9 s | idem |
| Spring-Loaded Chamber / Pressurized Magazine / Repeater Clip | FR +0.75 / +0.90 / +1.05 while aiming | (b) on reload, 9 s | idem |
| Primed Chamber / Charged Chamber (sniper) | G factor `1 + 1.00` / `1 + 0.40`, additive with each other | (b) first shot of magazine | §3.2 |
| Synth Charge (pistol, set) | G factor `1 + 2.00` | (b) final shot, base magazine ≥ 6; not on the reload recall of Riot-848, although it acts on Cantare's | §3.2; `W:Synth_Charge` §Notes, rev 2801562 |
| Split Flights (bow, non-AoE) | MS +1.00 per stack × 4 (accuracy −1.80) | (b) on hit, 2 s, `shared_lose_all`, refreshed by each hit | `F:mods` §6.2; `W:Split_Flights` §Notes, rev 2823480 |
| Spectral Serration (rifle) | A +3.30 | (c) while invisible | idem |
| Motus Setup (shotgun) | CC_rel +1.00, SC_rel +1.00 | (c) after a double / bullet jump landing, 4 s | idem |
| Mark of the Beast (thrown melee) | secondary CC_rel +1.20, SC_rel +1.20 | (c) 6 melee kills in 6 s, 24 s | idem |
| Deadly Efficiency (archgun) | A +1.20 | (b) on reload from empty, 9 s | idem |
| Critical Focus / Marked Target (archgun) | CC_rel +0.60 and CD_rel +0.60 / SC_rel +1.20 while aiming | (c) aiming | idem |
| Proton Snap (melee) | Toxin element +1.00, SC_rel +0.50 | (c) after 2 s wall latch, 20 s | idem |
| Killing Blow, other "Melee Damage on Heavy Attack" | A, gate heavy | – | §5.1 |
| Tennokai mods (Master's Edge +0.60 Tennokai damage, Truth's Flame +1.20, Dreamer's Wrath +0.32 crit damage, Condition's Perfection +1.00 status chance) | Tennokai attacks only | gate | `07`; `F:mods` §6.2 |
| Finishing Touch / Covert Lethality | finisher factor +0.60 / +1.00 (additive: "+160 %") | gate finisher | §7 |
| Seismic Wave; Nira's set | Slam Damage +2.00; +1.50 per piece (U39) | gate slam | `07`; `W:Melee` §Slam Damage |
| Power Throw (glaive) | A_w +1.00 per consecutive buffered throw, 3 stacks | (b) | `W:Power_Throw` §Notes ("multiplicative with Pressure Point, additive with universal weapon damage") |
| Hunter Munitions, Internal Bleeding | forced Slash 0.30 per crit instance; 0.35 (0.70 below 2.5 fire rate) per Impact proc | (b) | `02` owns the rolls; D-016 |
| Empowered Blades (aura) | SC_rel +0.60 and A_sd +0.60 on heavy attacks | gate heavy | §5.8 |
| Double Tap (Latron augment) | G factor `1 + 0.20·min(20, H − 1)` (§3.2) | (b) on hit, `hit_unit = pellet`, 2 s, `reset_on = (on_miss, 1)`; `attack_gate`: on the Incarnon form of the Latron line only the attack "Incarnon Form AoE" takes the factor, the direct hit "Incarnon Form" does not, although its hits add stacks (`known_bug`) | `W:Double_Tap` §Notes, §Bugs, rev 2800533 ("Only the AoE benefits, not the direct damage"); TV-04-64; R2-T5 (check only) |
| Deadly Maneuvers (Magnus augment) | crit-chance factor `(1 + 4.00)` in M_cc of E-5 (inside the CC_min floor, `02` E-2.4; the form of custom-stat key `mult_crit_chance`), headshots only, for the next 2 shots after a dodge | (c) `on_dodge`, `consume_on = next_shots(2)`; gate headshot | `W:Deadly_Maneuvers` (fetched 2026-11-23: rank 3 "+400%" headshot critical chance, "multiplicatively applied after buffs"); its example (108.14 % → 648.84 %, a factor 6) disagrees with the rank table (factor 5): OQ-438 |
| Maiming Strike (melee) | CC_rel +1.50 on slide attacks, additive with True Steel and Blood Rush | gate slide | `W:Maiming_Strike` (fetched 2026-11-23; `Module:Mods/data` "+150% Critical Chance for Slide Attack"); D-414 |
| Burning Hate (Hate augment) | `V_sd` entry +1.20 (one additive group with Pageflight's status-damage increase and the custom `vuln_status_damage`, snapshotted at proc creation, `03` §9.4) on status procs **created after** a Hate hit damaged a Heat-affected target; persists after Heat expires; procs from any source | (a) `target_affected_by(HEA)` at the Hate hit, then permanent | `W:Burning_Hate` §Notes (cached; "Status Damage from all sources", "only applies to status procs dealt after the vulnerability is applied"); D-417 |
| Hunter's Bonesaw (Ripkas augment) | finisher factor +1.20 vs prone (knocked-down) enemies | gate finisher (finisher mode, §7.2) | `Module:Mods/data` ("Increase Finisher Damage by 120% against prone enemies") |
| Combo Fury (melee) | secondary RL +1.00 and secondary magazine +1.00 for 12 s | (c) on melee kill; timing stat (§4.3) | `Module:Mods/data` |
| Meticulous Aim (Vulkar augment) | `sum_hs_mult` +1.05 on headshots; bodyshot penalty `part_body_pen` 0.45 on non-headshot hits (arithmetic `02`) | – (gate: headshot / body hit) | `W:Meticulous_Aim` (cached) rank table; `02` ΣHS, ΣBP |
| Piercing Navigator (Ivara augment) | CC_abs +0.50 per enemy already hit by the Navigator-controlled projectile, cap +2.50, not Str-scaled, "applying after mods"; on a single target only hits before the target count (user count, default 0; UNVERIFIED whether the target's own hit counts) | (u) | `W:Piercing_Navigator` (cached) lines 3, 27-29 |
| Napalm Grenades (Penta augment) | lingering burning patch on impact: a lingering AoE child (`06` §9.4), multi-target in effect; no single-target value here | – | `Module:Mods/data` |

**Weapon augments and other conditional lines added in review (2026-11-24).** Values at max rank from
`Module:Mods/data` (cached `research/external/cache/poc/out/Mods_data.json`, field `Description`, quoted); per-rank
rules `09` X-RANK. Buckets follow §5.1 ("+X % Damage" → A, additive with Serration-type mods per `01` R2); a bucket
the source does not state is a Decision (UNVERIFIED, OQ-443). Timing stats follow §4.3. "Inspiration" cites the
`WITH_COND` or unconditional entry of `min.pretty.js`; differences are D-419 … D-423.

| Mod | Bucket and value | Class, trigger, duration, stacks | Source |
|---|---|---|---|
| Eximus Advantage (Zylok, Zylok Prime) | A +6.00 for 10 s; not on exalted weapons | (b) `on_weak_point_hit`, 10 s, `refresh`; trigger only on an Eximus target (scenario Eximus switch, `05` §7) | `W:Eximus_Advantage` §Notes, rev 2801605 ("Despite the description specifying headshots, the effect can be triggered on weak-point hits"; "Stacks additively with base damage bonuses like Hornet Strike"); inspiration `WITH_COND base: 6` (JS L1246) |
| Range Advantage (Akjagara) | A +3.00, additive with Hornet Strike | gate: no enemy within 10 m, i.e. T-27 distance > 10 m on the single target (never assumed, as Spring-Loaded Broadhead) | `W:Range_Advantage` (cached) lines 2, 30 ("Damage increase is additive with other damage mods like Hornet Strike"); inspiration `WITH_COND base: 3` (JS L1240) |
| Dreadful Killshot (Basmu) | A +0.20 and SC_rel +0.20 per whole step of 75 current Warframe health, cap +3.60 each at every rank | (c) `health_level` (SI-01): steps `floor(H/75)`, H = **current** health, bonuses and damage taken included, not the maximum; the cap needs 1,350 at rank 5; rank `09` X-RANK | `W:Dreadful_Killshot` §Notes, rev 2825993 ("based on current health, including bonuses, not maximum health"; "rounded down to the nearest multiple of 20%"; "Both the Damage and Status chance bonuses are additive"); inspiration unconditional at the cap (JS L181; D-422) |
| Necrophagic Vigor (Hema) | CC_rel and CD_rel +0.20 per 20 health drained, cap +3.60 each | (c) user input: health drained by the last reload (default: the cap); lasts until the next reload (Decision, UNVERIFIED) | "Reloading drains up to half your Health based on ammo created, increasing Critical Chance and Critical Damage by +20% for every 20 Health drained. Capped at 360%"; inspiration `WITH_COND crit_mult: 3.6, crit_chance: 3.6` (JS L2471) |
| Critical Mutation (Catabolyst) | CC_rel and CD_rel +0.30 per stack, 10 stacks (+3.00 each) | (c) `on_kill`, user stack count `m_e` (default 10); an explosion that strikes fewer than 3 enemies removes one stack, which on a single target is every explosion, so the user count stands for the multi-enemy situation | "Each kill increases Critical Chance and Critical Damage by 30% up to 300%. Reduce by 30% when fewer than 3 enemies are struck by the grenade explosion"; inspiration unconditional 3.00 (JS L920; D-422) |
| Sentient Surge (Ocucor) | CC_rel and SC_rel +0.60 per active tendril, at most 4 tendrils (+2.40 each) | (c) user tendril count `m_e` (0 to 4, default 4); a reload removes the tendrils | `W:Sentient_Surge` §Notes, rev 2823545 ("increases up to 240% each, and is Additive to other crit chance and status chance mods"); inspiration unconditional 2.40 (JS L223; D-422) |
| Pain Points (Athodai, Athodai Prime) | `sum_wp_dmg` +0.60 per stack × 10 (+6.00) | (b) `on_weak_point_hit` with primary fire, 5 s, 10 stacks, `shared_lose_all`, refreshed by each hit | `W:Pain_Points` §Notes, rev 2836912 ("all stacks expiring once the most recent one expires"; "additive with Pistol Acuity"); inspiration weak-point crit chance (JS L96; D-419) |
| Enduring Affliction (melee) | SC_rel +1.00 | (a) `target_affected_by(LIF)` (Lifted state, `03`) | "+100% Status Chance on Lifted enemies"; inspiration `WITH_COND status_chance: 1` (JS L1910) |
| Flux Overdrive (Flux Rifle, Tenet Flux Rifle) | two parts: SC_rel +1.50, and a factor `1 + u` in `sc_mult_w` (M_sc,w, `02` E-2.11) with u swinging between 0 and +1.008. The card's "+150% and +250%" is their sum | first part – (applies in every T-02 mode); second part (b) `while_firing`: `all_max` u = 1.008, `simulated` u = 0.504, the mean of a linear swing (waveform not documented: Decision, UNVERIFIED, OQ-443), `none` u = 0 | `W:Flux_Overdrive` §Notes, rev 2632125 (the +150 % is "always applied" and "stacks additively with other status mods"; the second part "oscillates between 0% and +100.8% as the weapon fires" and "is multiplicative to other status chance bonuses"); both proportional to rank; TV-04-61; IGT-80 (check only) |
| Leaded Gas (Vesper 77) | E[GAS] +3.00 (non-combining) and SC_rel +3.00 for 6 s | (b) `on_weak_point_hit`, 6 s, `refresh` | "On Weak Point Hit: +300% Gas Damage and Status Chance for 6s"; the inspiration also adds Gas status damage +3.00 (JS L1824), which the description does not state (not adopted) |
| Exposing Harpoon (Harpak) | CC_rel +3.00 for 15 s | (c) `on_pull` (alt-fire pull; user uptime) | "Pulling an enemy will give +300% Critical Chance for 15s"; inspiration `WITH_COND crit_chance: 3` (JS L668) |
| Hata-Satya (Soma Prime) | CC_rel +0.012 per hit, cap +5.00 at every rank | (b) `on_hit`, `hit_unit = pellet` (the bonus hit of Toxic Lash or Xata's Whisper counts as one more), `max_stacks` 417 at rank 5, no timer, `reset_on = (on_reload, 1)`; holstering, entering the Incarnon form, a melee attack, a Mercy finisher and activating an exalted weapon reset it too. An ordinary capped effect: `all_max` gives +5.00 (§4.3) | `W:Hata-Satya` §Notes, rev 2657473 ("capped at 500% at all mod ranks"; "additive with similar mods", `30% × (1 + 500% + 150%)`); D-423 |
| Critical Precision (Tiberon) | CC_rel +0.10 per headshot, max +5.00; a burst with every shot missing removes up to 1.00 | (b) `on_headshot`, gate: burst fire mode, `max_stacks` 50, no timer stated | "Burst Fire Only: Headshots increase Critical Chance by 10% up to 500%. Missing with all shots in a burst removes up to 100% of this bonus Critical Chance"; not in the inspiration |
| Unseen Dread (Dread) | CD_rel +1.75 | (c) `while_invisible` (its own trigger, one shot striking 3 enemies, is multi-target; any invisibility counts) | `W:Unseen_Dread` §Notes, rev 2775663 ("additive with other crit damage mods"; "can come from any source of Invisibility"); inspiration `WITH_COND crit_mult: 1.75` (JS L781) |
| Proton Jet (rifle) | CC_rel +1.20 and SC_rel +1.20 | (c) `on_wall_latch` (during the latch) | "During a Wall Latch gain +120% Status Chance and Critical Chance"; inspiration `WITH_COND` (JS L594) |
| Clip Delegation (Sobek) | SC_rel and MS +0.15 per shot landed with the previous magazine, max 15 stacks (+2.25 each), for the next magazine | (b) `on_reload`; stacks = min(15, shots of the previous magazine that hit; on a single target every shot) | "On Reload: Next Magazine has Status Chance and Multishot increased by 15% per shot landed with current Magazine. Max 15 stacks"; inspiration `WITH_COND` 2.25 (JS L1174) |
| Primed Deadly Efficiency (archgun) | A +2.20 for 16.5 s | (b) `on_reload_from_empty` (as Deadly Efficiency; the two are exclusive, `M:Mods` `Incompatible`, `09` E-9.9) | "On Reload From Empty: +220% Damage for 16.5s"; inspiration unconditional `base: 2.2` (JS L2426; D-422) |
| Sentient Barrage (Battacor) | CC_rel and CD_rel +3.00 on the next alt-fire discharge after a full recharge (bucket UNVERIFIED) | (b) `next_shot_after(full charge)`, gate alt-fire; each enemy hit refills one charge | "reaching a full charge will increase the Critical Chance and Critical Damage of the next discharge by 300%"; not in the inspiration |
| Volatile Variant (Sporothrix, Coda Sporothrix) | SC_rel +0.50 on the explosion (attack "AoE") of a barb that struck an enemy directly; nothing on the barb's own hit. Explosion radius +4 m at every rank, which neither Firestorm nor Primary Compression reads (§3.1); no embed delay | gate: explosion of a barb that hit, which on a single target is every barb that hits | `W:Volatile_Variant` §Notes, rev 2823911 ("additive with other status chance mods, and only applies to the explosion"); rank `09` X-RANK; IGT-81 (check only) |
| Amanata Pressure (Amanata) | A (melee) +3.30 (unconditional line, data); heavy attacks at M(c) ≥ 8 add one forced proc of a random status type | (b) `combo(c)` with M(c) ≥ 8, gate heavy; type distribution not stated (Decision: uniform over `02`'s ENC13, as Secondary Encumber; UNVERIFIED); rolls `02` | "When Combo Multiplier reaches 8x, Heavy attacks apply a random Status Effect to enemies hit. +330% Melee Damage"; not in the inspiration |
| Higasa Serration (Higasa) | A +4.50 (unconditional line, data); alt-fire hits add one forced proc of a random status type | gate alt-fire; distribution as Amanata Pressure (UNVERIFIED) | "Alternate Fire applies a random Status Effect to enemies hit. +450% Damage" |
| Prototype Shock Coils (EFV-8 Mars) | E[ELE] +0.90 (unconditional line, data); each shot also has an independent 0.20 chance of one extra Electricity proc | – ; the extra proc is rolled by `02` (independent of the proc weights) | "shots have a 20% base chance to apply extra Electric status independent of modded damage types" |
| Hemorrhage (pistol), Magnetic Welt (shotgun) | as Internal Bleeding: an Impact proc triggers a Slash / Magnetic proc | (b) | `02` E-2.15 |
| Photon Overcharge (Glaxion), Dizzying Rounds (Bronco) | CD_rel +0.90 / SC_rel +2.00: unconditional data lines (the energy-orb and stun lines have no damage effect) | – | descriptions "+90% Critical Damage", "+200% Status Chance"; the inspiration makes both conditional (JS L2465, L1204; D-420, D-421) |
| Archgun Ace (archgun) | FR and charge rate +0.50, RL +1.00 for 9 s | (c) on headshot kill; timing stats | "On Headshot Kill: +50% Fire/Charge Rate +100% Reload Speed for 9s"; inspiration `WITH_COND` (JS L2583) |
| Combat Reload (Tigris) | RL +1.20 for 3 s | (b) when 5 pellets of one shot are headshots (hs_i = 1, §4.1); timing stat | "If 5 pellets are headshots, increase reload speed by +120% for 3s"; inspiration `WITH_COND reloadTime: 1.2` (JS L1228) |
| Precision Strike (Tonkor) | RL +1.50 for 5 s | (b) on a direct grenade hit; timing stat | "Hitting an enemy directly with the grenade increases Reload Speed by 150% for 5s"; inspiration `WITH_COND reloadTime: 1.5` (JS L1222) |
| Wild Frenzy (Grakata) | FR +4.00 on the alt-fire until the magazine is empty | gate: the alt-fire attack (`06` schedule); timing stat | "Secondary Fire will shoot with +400% Fire Rate until the magazine is empty"; `09` X-RANK |
| Flawed Berserker Fury, Flawed Power Throw | AS +0.233 per stack × 2; A_w +0.667 per consecutive throw × 3 | as Berserker Fury, Power Throw | descriptions |
| Energy Channel (melee) | up to 200 flat bonus damage on the next melee attack | out of scope: a post-A flat (overview §1.3, `01` OQ-120) | "Converts 200% of Energy used to up to 200 Bonus Damage on next Melee Attack" |
| Explode-on-death mods (Thermagnetic Shells, Vulcan Blitz, Combustion Beam, Entropy Detonation) | damage to other enemies after a kill | out of the single-target metric (kills not modelled, CD-11) | descriptions |

**Mods of Update 45 and companion mods.** The weapon class of the first six mods comes from the folder in
`InternalName` (`09` §3.1), because `Module:Mods/data` calls Overkill and Crack Shot "Rifle". In this
table `M:Mods` is the module at rev 2839401 (2026-12-30).

| Mod | Bucket and value | Class, trigger, duration, stacks | Source |
|---|---|---|---|
| Focus Fire (rifle), Overkill (shotgun), Crack Shot (pistol) | `sum_wp_dmg` +1.80, and +0.60 of a combining element: Electricity, Toxin, Cold | –; both lines follow the text rows of §5.1; rank 5, proportional. The head weight of ΣWP on these mods: UNVERIFIED, OQ-456 | `M:Mods`; `W:Focus_Fire` rev 2836896, `W:Overkill` rev 2836895, `W:Crack_Shot` rev 2836897 |
| Exploitation (rifle), Death Sender (shotgun), Final Mercy (pistol) | `sum_wp_dmg` +3.00 on weak-point hits; that it adds to Primary Acuity and takes the head weight follows only from the wording "Weakpoint Damage" (UNVERIFIED, OQ-456; IGT-78 tests the adding only) | (a) `target_mercy_open` (SI-03), computed as below; rank `1.50 + 0.50·r` (1.5, 2.0, 2.5, 3.0; `09` X-RANK), not proportional | `M:Mods` ("+300% Weakpoint Damage to enemies open to Mercy Kills"); `W:Exploitation` rev 2838662, `W:Death_Sender` rev 2836904, `W:Final_Mercy` rev 2836905 |
| Point Attraction (shotgun) | no bucket: holds a Void status (Bullet Attractor) on the target, which counts in n for CO; not raised by status duration; does not reset Sentient adaptation (`05` §15.4) | (b) `on_weak_point_hit` of the gun that carries it, 2 s (`0.5·(r + 1)` s), `refresh`; no effect on Sweeper and Sweeper Prime. Gas status of the weapon that hits a weak point triggers it too, even from Coda Bassocyst "Alt-Fire"; not modelled, because DoT ticks never count as weak-point hits here (§4.1) | `W:Point_Attraction` §Notes, rev 2838230 |
| Ambush (Shade precept) | A +2.40 for 3 s on the weapon the player holds; no universal weapon bonus (`universal_weapon_damage` false) | (c) after breaking the invisibility of Ghost; user uptime; rank 3, proportional | `W:Ambush` §Notes, rev 2837683 ("additive to mods like Serration to the player's equipped weapon"; "not a Universal Weapon Bonus") |
| Fired Up (Sentinel mod) | combining E[HEA] +0.05 per stack × 20 (+1.00), `dot_scaling` true; `position` after the weapon's own mods, as `warframe_arcane` (Decision, UNVERIFIED, OQ-459); scope: robotic weapons only | (b) `on_hit`, `hit_unit = instance`, 5 s, `refresh`, `shared_lose_all`. Hits of every Sentinel weapon and damaging Sentinel ability count, and so does every DoT tick of those sources; rank 5, proportional | `W:Fired_Up` §Notes, §Patch History, rev 2813480 ("will combine with elements on the weapon"; "applies the same way adding a Mod would"; statuses "build a stack each time that status deals damage") |

**Open to a Mercy Kill** (`target_mercy_open`; `W:Parazon` §Mercy, rev 2837999). The state holds while the target's
health is at or below the share m of its total health:

- m is 0.40; 0.60 on a Corpus unit whose shields are gone; 0.80 on an Eximus. Every live Impact stack adds 0.08, up to
  0.80 (Corpus and Eximus 1.00).
- The Mercy threshold falls by 1 point per 5 enemy levels above 150, to at least 10 %. How this combines with the
  Impact stacks and the maximum of 80 % or 100 % is not stated (UNVERIFIED, `05` OQ-543).
- Only units that show the prompt (`mercy_prompt`, `05` §4.1), and never while overguard is active (`05` EC-05-101).
- Evaluation follows SI-03 and `10` §4.3: a state the user set wins; `all_max` has it on for flagged units; the
  `layered` pass compares the actual health; the other views under `simulated` keep the target at full health, so it
  holds there only while m = 1.00: an Eximus with 3 Impact stacks, a Corpus unit without shields with 5, or with shields
  up with 8. In these views shields count as up in the `shield` view and as gone in the `armor` and `health` views
  (Decision, after `05` §18); in the `overguard` view the state never holds.

**Uncatalogued conditional lines (data-build rule).** A stat line of `Module:Mods/data` or of a PE `levelStats` text
whose wording carries a trigger or condition ("On …", "When …", "While …", "If …", "after …", "for N s", "Stacks up
to", "per <event or target property>", "vs" or "against" a target state, "to enemies …", "Headshots …", "Reloading …")
enters a bucket only through an entry of this section (or §5.2, §5.4, §5.12). A conditional line without such an entry
is **excluded** from every bucket, never applied as unconditional, and the data build lists it in its report. The
words are matched in both spellings, "Weak Point" and "Weakpoint". Lines without a damage effect (recoil, accuracy,
zoom, movement, health, energy, punch through) are excluded silently (§5.1). The importers of `01` §4.8 R3 (a
conditional base-damage line counts "only while `04` marks it active"), `02` and `06` apply this rule; a golden test
asserts that every `Module:Mods/data` description matched by the trigger words above names an effect of this catalogue
or appears in the excluded list. Conclave-only mods never reach this step (`09` E-9.72), so this catalogue has no row
for them.

The rule covers **Incarnon perks** too: a perk line with such wording enters a bucket only through its row in §5.12,
and is otherwise excluded and reported. A perk row is found by weapon line, evolution and perk name together, because
perk names repeat with different effects.

### 5.4 Weapon arcanes

Source: `M:Arcane` descriptions (2026-11-21; for the arcanes of Update 45, which that copy lacks, rev 2839425 of
2026-12-30) and pages cited in `F:addmul` §5, `F:melee` §7. Max rank 5 (Zaw, Kitgun: 3). Arcane-slot rules (primary
arcanes on primaries only; on archguns the primary and secondary slots accept those arcanes, but class-restricted
*warframe* arcanes such as Arcane Precision and Acceleration do not apply because archguns are neither primary nor
secondary, `W:Archgun`) belong to `09`; the engine applies an arcane only to the weapon classes its description names.
The `Type` field of `M:Arcane` is not a reliable class: Shotgun Chipflip has `Type` "Primary" but works on shotguns
only. Which weapons cannot equip an arcane is `09`'s table X-ARCANE (§8); where an arcane is legal but does nothing,
the row here says so.

`stack_scope` (§4.1) is `loadout` for Primary Frostbite, Primary Blight, Conjunction Voltage and Cascadia Flare, and
`weapon` for every other row. Ranks are proportional unless `09` X-RANK or the row says otherwise (`09` E-9.13).

| Arcane | Bucket and value | Class, trigger, duration, stacks | Notes and source |
|---|---|---|---|
| Primary / Secondary Merciless | A +0.30 per stack × 12 (+3.60); RL +0.30 (rank 5 only) | (c) on kill, 4 s, `shared_lose_one` | `W:Primary_Merciless` |
| Primary / Secondary Deadhead | A +1.20 per stack × 3 (+3.60); `sum_hs_mult` +0.30 (unconditional); recoil −0.50 | (c) on weak-point kill, 24 s, `shared_lose_one` | `W:Primary_Deadhead` §Notes (HS bonus additive with Target Acquired; line 32 timer) |
| Primary / Secondary Dexterity | A +0.60 per stack × 6 (+3.60); combo duration +7.5 s | (c) on melee kill, 20 s, `shared_lose_one` | `W:Primary_Dexterity` (line 31 timer) |
| Primary Frostbite | CD_rel +0.03 and MS +0.0225 per stack × 40 (+1.20, +0.90) | (b) on Cold status, `hit_unit = instance` (by analogy with Cascadia Flare, UNVERIFIED, §4.1), 12 s, `shared_lose_all`; Cold procs from **any** source add stacks, even while the primary is holstered (external Cold procs, T-43 inputs and allies, enter as a class (c) proc-rate input); no stack from a Cold proc on a fully Frozen target (10 stacks), which cannot receive one, nor from Coda Bassocyst "Alt-Fire" (below) | `W:Primary_Frostbite` §Notes ("does not require the Cold proc to come from the attached primary weapon. It can come from any source"; "fully Frozen enemies … do not have any interaction with Frostbite") |
| Primary Blight | CD_rel +0.036 and MS +0.018 per stack × 40 | (b) on Toxin status from the primary weapon only, `hit_unit = instance` (by analogy with Cascadia Flare, UNVERIFIED, §4.1), 12 s, `shared_lose_all`; no stack from Coda Bassocyst "Alt-Fire" (below) | `M:Arcane`; `W:Primary_Blight` §Notes, rev 2797465 ("requires the Toxin proc to be inflicted by using the attached primary weapon") |
| Conjunction Voltage (secondary) | MS +0.03 and RL +0.015 per stack × 40 (+1.20, +0.60) | (b) on Electricity status from **any** source, even while the secondary is holstered (other sources as for Primary Frostbite), `hit_unit = instance` (by analogy with Cascadia Flare, UNVERIFIED, §4.1), 12 s, `shared_lose_all`; not on Electricity procs made by a Magnetic status | `W:Conjunction_Voltage` §Note, rev 2797464 |
| Primary Crux | SC_rel +0.30 and AE +0.06 per stack × 10 (+3.00, +0.60) | (b) on weak-point hit of the primary weapon, `hit_unit = pellet`, 10 s, `shared_lose_all` | `W:Primary_Crux` §Notes, rev 2821074 ("additive to mods like Rifle Aptitude"; "All stacks are lost when the buff's duration expires") |
| Primary Bulwark | A `+(0.005 + 0.001·r)·min(500, max(0, armor − 1000))`: +0.01 per armor point above 1,000 and +5.00 at most at rank 5; every rank reaches its cap at 1,500 armor | (c) `armor_level` (SI-01) | `W:Primary_Bulwark` §Notes, rev 2760947 ("additive to other base damage buffs like Serration"); rank `09` X-RANK (the card rounds the rate to 1 % at every rank); TV-04-63 |
| Primary Overcharge | MS +0.0035·E_max, the same rate at every rank; cap `1.00 + 0.50·r` (+3.50 at rank 5; `09` X-RANK); 0 on Hildryn and Lavos, who have no energy (SI-06) | (c) while energy ≥ 90 % | `M:Arcane` ("35 % of Max Energy as Multishot"); `W:Primary_Overcharge` §Effect (caps of 100 % to 350 %, reached at 286 to 1,000 energy), §Notes, rev 2793350 |
| Primary Plated Round | A `+0.15·sqrt(5·Mag)·(Mag − left)/Mag` (Mag = modded magazine, left = rounds left before the reload); the value does not depend on rank, the duration does (3 / 4 / 5 / 6 / 8 / 10 s) | (b) on reload, 10 s. Never triggers on bows (they do not reload) or on battery weapons, including a kitgun with Pax Charge: A = 0 there | `W:Primary_Plated_Round` §Damage Bonus, §Notes, rev 2812592 ("additive to base damage sources such as Serration"; 25 rounds → +167.71 %; rank table); `09` X-ARCANE; D-401; TV-04-16 |
| Primary Compression | damage by the attack's `compression_mode` and the radius it reads (§3.1, E-4.24); ammo efficiency `06` E-6.31, also where the damage bonus is 0, but not on beams | (b) while aiming | `W:Primary_Compression`, rev 2838583 |
| Primary Darkshot | CC_rel +3.00 for 24 s | (c) a hit that damages overguard while the player is invisible (SI-02), 24 s, `refresh`; user uptime. A projectile whose shot breaks the invisibility does not trigger it, a hitscan shot does. Not on arch-guns (`09` X-ARCANE). Both values proportional: 0.50·(r + 1), 4·(r + 1) s | `W:Primary_Darkshot` §Notes, rev 2836723 ("additive to mods such as Point Strike"); `M:Arcane` |
| Shotgun Chipflip (shotguns) | CC_rel +1.50 ("Heads I Win") and CD_rel +1.50 ("Tails You Lose"), two buffs with timers of their own; both act on all damage of the shotgun that carries it | (b) at least 8 − r hits of one shot (3 at rank 5) on weak points give the first, elsewhere the second; 5 s each, single stack, `refresh`; the rank changes only the number of hits. E-4.27, exceptions below | `W:Shotgun_Chipflip` §Effect, §Notes, rev 2837582 (form of Hotfix 45.0.4; "additive to mods such as Blunderbuss and Ravage") |
| Primary Debilitate | 0-damage extra hit with a forced proc of one component when a combined status at 10 stacks is applied again | (a) | `W:Extra_Hit` §Weapon Effects; §6.5 |
| Longbow Sharpshot (bow) | G_F `1 + 3.00` on the next shot | (b) after a weak-point hit | §3.1 |
| Shotgun Vendetta (shotguns; of the arch-guns only Corvas, Corvas Prime and Mandonel) | MS +1.80, RL +0.75 (additivity with mods UNVERIFIED) | (c) on shotgun kill within 5 m, 15 s | `W:Shotgun_Vendetta` §Effect, §Patch History (40.0.3), rev 2701080 |
| Fractalized Reset | RL +2.40 | (c) on ability cast, 5 s | `M:Arcane` |
| Akimbo Slip Shot (dual pistols, dual shotguns, Dual Decurion pair; not exalted weapons) | AE +0.65 | (c) `while_sliding` or aim gliding (SI-02); timing stat (§4.3); rank `0.15 + 0.10·r`, not proportional | `W:Akimbo_Slip_Shot` §Effect, §Notes, rev 2821077; `M:Arcane` ("While sliding or aim gliding") |
| Primary Exhilarate, Primary Obstruct, Secondary Targe | no weapon damage (energy, weapon jam, shields) | – | `M:Arcane`; `W:Secondary_Targe` rev 2839379 |
| Secondary Outburst | CC_rel +0.20 and CD_rel +0.20 per combo multiplier consumed (12× → +2.40 each) | (c) on swap to secondary, 30 s | `W:Secondary_Outburst` |
| Secondary Kinship | CC_rel +0.20 per ally-warframe buff | (c) `ally_buffs` | `W:Secondary_Kinship` |
| Secondary Enervate | CC_abs `+0.10·h` (h = hits since the last reset, before this hit); reset after rank + 1 (6) big crits (k ≥ 2); E-4.21 | (b) on hit, `hit_unit = shot`, `max_stacks = none`, `reset_on = (on_big_crit, 6)`; evaluated as `simulated` also under `all_max` (§4.3) | `W:Secondary_Enervate` §Notes ("Critical chance is an absolute bonus": Lato 10 % + 7 × 10 % = 80 %); 02 ΣCC_abs, EC-02-23; JS L10673-10696 |
| Secondary Encumber | 0.24 chance per proc for one extra random status | (b) | `02` rolls; D-021 |
| Secondary Cryogenic | 3 Cold stacks on Puncture proc | (b) | `03` |
| Secondary Shiver | C +0.45 per Cold stack | (a) | §2.1 |
| Secondary Fortifier | `M_OG` ×8 vs overguard (×3 at rank 0) | – | overview E-12; `W:Secondary_Fortifier` |
| Secondary Surge | G `1 + min(2.00 + 1.00·rank, Σ_casts 0.005·E_after)` on the next shot (§3.2) | (c) on ability cast, `consume_on = next_shot` | `W:Secondary_Surge` §Notes |
| Secondary Irradiate | 180 % of the hit to *other* enemies within 7 m vs 10 Radiation stacks | multi-target only | `M:Arcane` |
| Cascadia Flare | A +0.12 per stack × 40 (+4.80) | (b) on Heat status from any source, `hit_unit = instance` (one stack per damage instance, however many Heat procs it applies), 10 s, `shared_lose_all` | `W:Cascadia_Flare` §Notes, rev 2827729 ("Only one stack can be added per damage instance"; "additive with base damage mods") |
| Cascadia Accuracy | CC_rel +3.00 on weak-point hits | (c) on roll, 4 s | `M:Arcane` |
| Cascadia Overcharge | CC_rel +3.00 | (c) while overshields | `M:Arcane` |
| Cascadia Empowered | one extra damage instance per hit that delivers procs: Σ over its delivered procs p of `750·(1 + F)·V·(type modifier and mitigation for the type of p)·Part(body centre)`. It takes nothing from A, C, elements, G_F, G, crit or falloff (that it is outside **all** of G is an inference, UNVERIFIED, OQ-457) | (b) on every delivered proc of any status type, physical ones included; not on the Void proc of Xata's Whisper nor on the Cold spores of Dual Coda Torxica; Toxic Lash's Toxin proc counts. Rank `250 + 100·r` (`09` X-RANK) | `W:Cascadia_Empowered` §Notes, §Patch History (38.0.6), rev 2824481 ("Affected by faction mods and bonuses once"; "always hits the center of the target's main body"); `02` EC-02-79; EC-04-124; TV-04-63 |
| Secondary Dauntless (pistols) | X +36, `6·(r + 1)`: twice the overguard it spends, 18 per hit at rank 5. Behaviour field BP-08 `flat_stage` = `base`, level `stated`: inside the base that damage mods and elements multiply (`01` §4.6) | (c) `overguard_level` > 0 (SI-01): with a typed amount the bonus lasts overguard / 18 hits, else T-02 decides. Per pellet or per shot, and the place outside the CO base, are UNVERIFIED (`01` OQ-128, IGT-47) | `W:Secondary_Dauntless` rev 2835250 ("spends the Warframe's Overguard to increase the weapon's base damage by 200% of the consumed Overguard"); `01` TV-01-52 |
| Melee Animosity | CC_rel +0.42 per stack, max 10 stacks (+4.20), on heavy attacks only | (b) `on_hit`, `hit_unit = input`: one stack per light, slide, aerial or wall input (`07` `input_start`), whatever its number of strikes or enemies; slams and heavies add none; `consume_on = next_heavy` that connects; `07` `anim_read` instances (ground glaive and thrown-weapon throws, Volatile explosions) read the stacks without consuming them (bug, UNVERIFIED as current, `07` OQ-740) | `W:Melee_Animosity` §Notes, §Bugs ("Only provides 1 stack per melee input"; "requires 10 hits to reach the maximum"; "Slams and heavy attacks do not"); `07` §7.5; `F:melee` §7 |
| Melee Assimilation | A +1.50 on heavy attacks | (c) after a shield break, 20 s; gate heavy | idem |
| Melee Careen | G ×2.5 vs Frozen; ×1 on Shadow Clones and the other exalted weapons that are not channelled abilities | (a) `target_frozen`; rank `1 + 0.25·(r + 1)` | §3.2; `W:Melee_Careen` §Bugs, rev 2836501 |
| Melee Doughty | CD_abs `doughty`, formula `02` E-2.5a: the Puncture share `max(0, r_PUN) / Σ_t max(0, r_t)` (0 when the sum is 0) times the final status chance, rounded to 0.1, at most +50. The share is read after the Tau step (`01` E-1.16), so Puncture merged into Marrow gives 0 (UNVERIFIED, IGT-10). Rank `0.5 + 0.1·r` | –; only on the Puncture-bearing part of an attack (Update 38.6) | `W:Melee_Doughty` §Notes, §Patch History, rev 2839281 (Destreza Prime example +10.1, TV-04-22); the clamp and the bucket: `02` §4.3, OQ-209 |
| Melee Duplicate | §6.4 | (b) on tier-1 crit | `W:Melee_Duplicate` |
| Melee Exposure | E[COR] (non-combining) +0.60 per cast, limit +2.40. The limit is the stored value, the same at every rank; the number of casts to reach it is not fixed (4 at rank 5, 24 at rank 0) | (c) on ability cast, 25 s, `shared_lose_all`, refreshed by each cast; `0.10·(r + 1)` per cast | `W:Melee_Exposure` §Effect, §Notes, rev 2825211 ("all will expire at once when the duration ends"); TV-04-63 |
| Melee Retaliation | A +0.30 per 200 current shields, max +4.20 (overshields count half) | (c) `shield_level` | `F:melee` §7 |
| Melee Scourge | no bucket: with probability 0.15 per melee hit, 7 procs of random types; rolls and types `02` E-2.20 | (b) `on_hit`, `hit_unit = pellet` (every hit of an attack rolls, each pellet of a gunblade too), p 0.15 at every rank, number of procs `2 + r`; `gate`: combo multiplier M(c) ≤ 5; never Tau, Bind, Marrow or Rend. Blast proc damage and Xata's Whisper also trigger it, Toxic Lash does not (`W:Melee_Scourge`); not modelled, `02` E-2.20, OQ-241 | `W:Melee_Scourge` §Effect, §Notes, rev 2839327 ("being at 5x combo … does not prevent triggering"; "6x combo or higher will prevent it"); `02` TV-02-29 |
| Melee Afflictions | +6 stacks (rank + 1) of every status present on a melee-knocked-down, ragdolled or lifted target, with an averaged seed | (b) | §6.6 (E-4.20) |
| Melee Influence | no effect on the struck target: for 18 s after an Electricity status (chance 0.20) it spreads elemental procs and their damage to enemies within 20 m (multi-target) | (b); spreads only Heat, Cold, Electricity, Toxin and the six combined elements, never Impact, Puncture, Slash, Tau, Bind, Marrow, Rend or Void | `W:Melee_Influence` §Notes, rev 2836743 |
| Melee Vortex, Melee Fortification, Melee Crescendo | no damage, or combo only | – | `F:melee` §7 (`07` for Crescendo) |
| Exodia Contagion | an attack with `damage_buckets = two_bucket` (BP-09, §3.4), `multiplying` | – | catalogue row 155 |
| Exodia Force | a blast around the player that hits every enemy within 6 m, the struck one included: 2.00 × weapon damage from base damage, damage mods, elements, faction, the stance multiplier and `1 + (M(c) − 1)/4`, times `max(0, 1 − d/6)` for the distance d (T-27); no CO, no stealth bonus, no crit, no status | (b) on status, p 0.50 at every rank; damage `0.50·(r + 1)`. One roll per proc or per hit, and the linear form of the falloff, are UNVERIFIED (OQ-458) | `W:Exodia_Force` §Notes, rev 2620642 ("The radius appears from your warframe, not your weapon"; "100% falloff scaling across 6m"; "Unable to produce critical hits or status effects"); EC-04-89 |
| Exodia Triumph, Valor, Brave, Hunt, Might, Epidemic | combo count, energy, utility | – | `M:Arcane` |
| Pax and Residual (kitgun) arcanes | no weapon damage | – | `M:Arcane` |

**Secondary Enervate.**

```text
E-4.21  Secondary Enervate (rank r; W:Secondary_Enervate §Effect, §Notes)
  state   : h = hit units since the last reset, b = big-crit units since the last reset (both 0 at t = 0)
  hit unit: one per shot on the target (hitscan multishot pellets and the pellets of a shotgun sidearm count once;
            projectiles of one shot register once within the game's grace period), one per AoE explosion, one per
            expiring Blast proc (not detonations at the stack cap or on death), one per extra hit (§4.1, OQ-436);
            at most 30 units per second
  each unit at time τ: every pellet of the unit uses CC = CC_E-5 + 0.10·h  (h before this unit; ΣCC_abs)
            then h ← h + 1; if any pellet of the unit has k ≥ 2: b ← b + 1 (big crits within one game tick count
            once); if b = r + 1: h ← 0, b ← 0
  MC      : exactly as above, with the unit list of the schedule (06) and the rolled tiers (02 E-6)
  EV      : the per-unit expected bonus is the renewal-reward ratio over reset cycles
            CC̄_E = E[Σ_cycle 0.10·h] / E[units per cycle],  with P(unit is big) = 1 − Π_pellets (1 − P(k ≥ 2 | CC))
            computed by recursion over (h, b) (08); the direct-damage EV uses CC̄_E in E[c], which is linear in CC
  all_max : the same as simulated (no maximum exists, §4.3); none: 0
```

Hit-unit evidence: "Hitscan attacks that hit multiple enemies simultaneously (e.g., because of Multishot …) count as
only one hit"; "When used with a Shotgun Sidearm … each pellet does not count as a separate damage instance as the
pellets are tied to Multishot"; projectiles fired "in a delayed fashion" occasionally count more than once "because
the game seems to use a grace period where projectiles from the same shot won't register more times"; "AoE attacks
always count as one hit"; "Damage dealt by expiring Blast procs counts as a hit"; "Multiple big critical hits
registered within 1 game tick only count as 1 stack for the reset counter"; "cannot trigger more than 30 times per
second". The page's AFCC table (average final crit chance, hitscan, no multishot) is the mean of each reset cycle's
average CC, `E[S/L]`; the long-run mean per hit, which is what DPS needs, is `E[S]/E[L]`, a little higher below
CC 2.0 (CC 1.0: 1.531938 vs the page's 1.5245; equal from CC 2.0, where every hit is a big crit). The engine uses
`E[S]/E[L]` (Decision; a 2 × 10^6-hit simulation of the rule reproduces it). TV-04-21 holds both.

**Shotgun Chipflip.**

```text
E-4.27  Shotgun Chipflip (rank r; W:Shotgun_Chipflip §Effect, §Notes, rev 2837582)
  θ       = 8 − r                                     hits of one shot that are needed
  c       = pellets of the shot that hit the target (T-41); a pellet with a direct hit and an explosion counts twice;
            a projectile of Sporelacer and its bounces count as one hit; extra hits (Resupply, Xata's Whisper) count
            nothing
  Heads   : c ≥ θ on parts with wp_i = 1  →  CC_rel += 1.50 for 5 s
  Tails   : c ≥ θ on other parts          →  CD_rel += 1.50 for 5 s
  all_max : the buff of the T-03 location, if the mean of c over a shot is ≥ θ (overview §6.2 (v)); the other is off
  simulated: E-4.9, single stack, D = 5, λ = shots/s · P(c ≥ θ) with the pellet count of 02 E-2.2;  none: 0
```

- An explosion counts at the location of its pellet (Decision, UNVERIFIED, OQ-455): the page says that the two "count
  as two separate hits", not on which side.
- "All beam-type Shotguns can activate Chipflip". The beams of a shot count like pellets, those of multishot included
  ("help count towards the pellet requirement", `W:Boar_Incarnon_Genesis`, rev 2834840). Convectrix does it "even with no
  additional Multishot, despite only firing 2 beams"; how is not said. Decision: a beam shotgun always meets the
  condition at rank 5; below it, its beams must reach θ (UNVERIFIED, OQ-455).
- Never triggered by: arch-guns, which can equip it ("cannot proc either buff on any of them"); the homing sparks of
  Phantasma's alternate fire; the mites of Coda Bassocyst. Hits of other weapons do not count.
- The state input is T-02 with a per-effect override; no toggle of its own (`10` §6.1, WB-T7).

**Coda Bassocyst "Alt-Fire" (trigger filter).** Mods and arcanes "that activate when a status effect is applied by the
equipped weapon" do not trigger from the statuses of this attack, "even in cases where said effect can be triggered by
other weapons or abilities" (`W:Coda_Bassocyst` §Known Bugs, rev 2837462; `known_bug`).

- The page names Primary Blight, Primary Exhilarate, Shivering Contagion and Magnetic Welt; by the general sentence the
  filter also holds for Primary Frostbite. Exceptions: Primary Obstruct and Primary Debilitate do trigger, and a status
  made by Primary Debilitate still activates Shivering Contagion.
- It limits the trigger (§4.1), not the use of a buff. Stacks of Blight or Frostbite that other hits gave raise the
  crit damage of the alt-fire too (Decision, UNVERIFIED: the page speaks of the trigger only); their multishot does not
  reach it (`02` E-2.1, EC-02-93).
- Evaluated alone, the alt-fire has these stacks under `all_max` (§4.1: every trigger is assumed to have fired). Under
  `simulated` its statuses add 0 to the trigger rate of E-4.9: Blight stays at 0 stacks, Frostbite has only those of its
  external Cold procs, and a user override comes first (`10` E-10.2).
- Magnetic Welt and Shivering Contagion hold no stacks: their extra effect never comes from a status of the alt-fire, in
  any mode.

### 5.5 Warframe arcanes

| Arcane | Bucket and value | Class, trigger | Notes and source |
|---|---|---|---|
| Arcane Avenger | CC_abs +0.45, all weapons | (c) on damaged 21 %, 12 s | `W:Arcane_Avenger` (`25 % × 2.2 + 60 % + 45 % = 160 %`) |
| Arcane Fury | A +1.80 melee | (b) on crit 60 %, 18 s | `W:Arcane_Fury` |
| Arcane Strike | AS +0.60 melee (also exalted melee) | (b) on hit 15 %, 18 s | `W:Arcane_Strike` |
| Arcane Blade Charger | A +3.00 melee | (c) on primary kill 30 %, 12 s | `F:melee` §7 |
| Arcane Primary Charger | A +3.00 primary | (c) on melee kill 30 %, 12 s | `W:Arcane_Primary_Charger` |
| Arcane Rage | A +1.80 primary | (b) on headshot 15 %, 24 s | `W:Arcane_Rage` |
| Arcane Rise | A +1.50 primary (additive with base damage mods, `W:Arcane_Rise` L26) | (b) on reload 60 %, 24 s | `M:Arcane`; `W:Arcane_Rise` L26 ("stacks additively with mods that increase base damage e.g. Serration") |
| Arcane Awakening | A +1.50 pistols | (b) on reload 60 %, 24 s | `W:Arcane_Awakening` |
| Arcane Precision | A +3.00 secondary | (b) on weak-point hit (since U44; was headshot), 18 s, no refresh | `W:Arcane_Precision` |
| Arcane Arachne | A +1.50 primary and secondary (melee projectiles: §3.4; not normal melee) | (c) on wall latch, 30 s, no refresh | `W:Arcane_Arachne` |
| Arcane Acceleration | FR +0.90 primaries except shotguns, not doubled for bows | (b) on crit 30 %, 9 s | `W:Arcane_Acceleration` |
| Arcane Velocity | FR +1.20 pistols | (b) on crit 90 %, 9 s | `W:Arcane_Velocity` |
| Arcane Tempo | FR +0.90 shotguns | (b) on crit 15 %, 12 s | `W:Arcane_Tempo` |
| Arcane Momentum | RL +1.50 sniper rifles (reload only; timing stat, §4.3) | (b) on crit 60 %, 12 s | `M:Arcane`; D-416 |
| Arcane Pistoleer | infinite ammo 12 s (since Hotfix 44.1.3) | (c) on pistol weak-point kill 60 % | no damage bucket; `06` duty (§5.9 infinite-ammo state); D-415 |
| Arcane Hot Shot | CC_rel +0.06 per stack × 50 (+3.00), all weapon types | (c) per Heat status inflicted by abilities, 10 s | `W:Arcane_Hot_Shot` |
| Arcane Crepuscular | CD_abs +3.0 (`1 + k·(CDM − 1 + 3)`); Str +0.30 | (c) while invisible | `W:Arcane_Crepuscular`; not on Gyre abilities |
| Molt Augmented | Str +0.0024 per kill × 250 (+0.60), kept until death | (c) | `W:Molt_Augmented` |
| Molt Vigor; Arcane Bellicose; Power Ramp; Impetus; Ice Storm; Camisado | Str +0.45 next cast; `0.01·min(72, round(6·MaxHealth/250))` (percent rounded half up, then capped; rank r: `(r + 1)·MaxHealth/250`, cap `12·(r + 1)`); +0.09 × 4; +0.06 per unique ability status; +0.02 × 20; up to +0.60 | (c); Bellicose unconditional given the health input | `M:Arcane`; `W:Arcane_Bellicose` lines 39-44 (`round(Max Health ÷ 250 × Strength Increase)`; "2,980 instead of 3,000"; 2,480 health matches +60 %), TV-04-23 |
| Theorem Demulcent | combining primary element of the paired Residual zone's type (Residual Boils HEA, Residual Malodor COL, Residual Shock ELE, Residual Viremia TOX; `Module:Arcane/data` L2151-2202): +0.12 per second in the zone, up to 15 stacks (+1.80), 20 s; each Residual element keeps its own stacks; additive with elemental mods of that element and combines with modded elements (`combines` true, `position` `warframe_arcane`: position 10 of `01` §4.10.1, E-1.8; TV-01-38); `dot_scaling` true (`01` §4.10.5; UNVERIFIED); weapons only, not abilities (32.0.12 fix); the Residual zone type or types present are a user input of the entry (Decision: no default type, so an entry without one adds nothing) | (c) `in_zone` | `M:Arcane`; `W:Theorem_Demulcent` L2, L34-39, L43-45 |
| Theorem Contagion | V additive group +2.00 to the orb's damage type, 6 s | (c) | `M:Arcane`; `W:Damage_Vulnerability` §Notes |
| Magus Accelerant / Magus Destruct (operator) | V additive group +0.65 per application, Heat / Puncture only, permanent, no limit | (c) count of applications | `W:Magus_Accelerant` (Ignis Wraith example `35 × 2.65 × 1.9 × (1 + 3 × 0.65)`) |
| Arcane Thermodynamic | E[COL] +0.24 per Energy Orb and E[HEA] +0.24 per Health Orb, 10 stacks each (+2.40 each); a Universal Orb gives both. `combines` false (neither with the weapon's elements nor with each other), additive with elemental mods of the same type (`01` Table 4.10-B), `dot_scaling` true for Heat (`03` §9.3) | (c) on pickup, 20 s, `independent` timers (at the cap a new stack replaces the oldest); all weapons, exalted ones included; T-02 with a per-effect stack override | `W:Arcane_Thermodynamic` §Notes, rev 2837794 ("additive to elemental mods like Heated Charge"; "Each stack of the buff has its own timer"; "increases the Heat status effect damage"); `01` TV-01-59 |
| Arcane Glacier, Arcane Barricade, Arcane Excision, Arcane Investment, Arcane Transposition, Magus Phase (Update 45) | no weapon damage: ability damage ("does not apply to Exalted Weapons"), damage reduction, health, maximum energy, energy, an operator blast. Arcane Investment raises the maximum energy (up to +600) that Primary Overcharge reads: it belongs in the SI-01 input | – | `W:Arcane_Glacier` rev 2839185, `W:Arcane_Barricade` rev 2839375, `W:Arcane_Excision` rev 2839183, `W:Arcane_Investment` rev 2833608, `W:Arcane_Transposition` rev 2839191, `W:Magus_Phase` rev 2830720 |

### 5.6 Warframe ability buffs and Helminth values

Values at the maximum ability rank, `× Str_e` where marked (§4.4). Subsumed = Helminth value. Class (u) unless stated
(the user enables the buff; uptime, stacks and caster are user inputs; §4.1). Target-state sub-conditions ("vs
Doomed", "vs Reap-affected") are class (a). Sources: `F:buffs` §1, §4, §7 and the cited ability pages.

- **Native or subsumed.** The frame of the build (SI-06, `10` §4.1) decides: the native value if it owns the ability, else the
  subsumed one. T-13 to T-17 do so in value mode `auto` (E-4.10); in mode `manual` the number the user types is final.
- **When Strength is read.** `str_read` is `unknown`, level `guess`, on every row that names no other value: the list on
  `W:Snapshotting` "is not comprehensive" (§4.4, OQ-450). Rows with `snapshot` or `dynamic` follow the table of §4.4, level `stated`.
- **Counts and stacks** (enemies, kills, casts, metres, absorbed damage) are the user input `m_e` of BI-06 (`10` §5.2): the cap
  where one exists, else 1.
- **Statuses.** A buff that also puts statuses on the target from outside the weapon (Nourish, Piercing Roar, Banshee's passive)
  enters them through T-43; `00` §6.1 has the presets.
- **One attack takes only a part of them:** Coda Bassocyst "Alt-Fire", below the tables.

| Buff (frame) | Bucket | Value | Subsumed | Notes | Source |
|---|---|---|---|---|---|
| Roar (Rhino) | F | +0.50 × Str | +0.30 × Str | all weapons and abilities; T-13 `auto` (default): listed value × Str, with 0.30 for an ally's Roar unless the user picks the native value (E-4.10); strongest Roar overwrites; the augment Piercing Roar adds 5 Puncture stacks: T-43 preset | `W:Roar` line 15 ("considered Faction Damage Bonus, additive with other sources of Faction Damage"), line 18 example `100 × (1 + 1.65) × (1 + 0.5 + 0.3)`; Strength example `100 × 2.65 × 1.95 = 516.75` from `F:addmul` §3 (constructed there with Intensify 1.3) |
| Eclipse, Solar (Mirage) | G_F | +2.00 × Str | +0.30 × Str (U35.5) | T-14 `auto`: listed value × Str; self only (companions and clones with Total Eclipse); twice on `two_bucket` | `W:Eclipse` rev 2821503; `W:Helminth` §Patch History (Update 35.5) |
| Xata's Whisper (Xaku) | extra hit VOI | 0.26 × Str | same | self only ("all attacks from equipped weapons", line 8; T-15 caster always `self`; `auto`: 0.26 × Str); §6 | `W:Xata's_Whisper` |
| Toxic Lash (Saryn) | extra hit TOX | 0.30 × Str (×2 melee) | not subsumable | self only ("all her weapons", line 14; T-16 caster always `self`; `auto`: 0.30 × Str, the engine doubles it on melee); T-16 sub-option "target has Spores": the direct extra hit counts twice, the forced Toxin proc once ("will take TWO Extra Hits from Toxic Lash, though the target will receive only one stack of Toxin status"); hit rule §6; Saryn passive SD +0.25 on every proc of the build, its procs included (D-037, §5.11) | `W:Toxic_Lash` rev 2833607 |
| Nourish (Grendel) | E[VIR] | +0.75 × Str | +0.45 × Str (U35.5) | T-17 `auto`: listed value × Str; already combined, does not scale Toxin or Cold DoT; its explosion puts Viral stacks on the target (10, subsumed 1): T-43 preset | `W:Nourish` rev 2816073; `W:Helminth` §Patch History (Update 35.5) |
| Vex Armor, Fury (Chroma) | A | up to +2.75 × Str (2.75 % per HP lost or 15 % per ranged kill) | not subsumable | `str_read` `snapshot`, only partly: a recast takes the new Str for the part (Scorn or Fury) that is below its limit; both buckets on melee projectiles; several Chromas stack | `W:Vex_Armor` (`100 × (1 + 1.65 + 2.75 × 1.3) = 622.5`) |
| Elemental Ward, Toxin (Chroma) | A | +0.35 × Str for 3 s after holster | same | universal | `W:Elemental_Ward` |
| Amp (Octavia) | A | +0.25 to +2.00 × Str by sound level (user value) | – | only the highest Amp applies | `W:Amp_(Ability)` |
| Metronome Forte / Opera (Octavia) | A (melee) / MS (ranged) | +0.30 × Str each | – | rhythm-gated | `W:Metronome` |
| Shooting Gallery (Mesa) | A | +0.25 × Str | same | ranged and melee | `W:Shooting_Gallery` |
| Symphony of Mercy, Deathbringer (Jade) | A | +1.00 × Str | – | Power of the Seven: Str +0.25 × Str; not on Glory "Alternate Fire", which ignores base damage bonuses (§5.8, Pistol Amp) | `W:Symphony_of_Mercy`; `W:Glory` rev 2783428 |
| Metamorphosis, Day (Equinox) | A | +0.25 × Str, decays linearly to 0 over 25 s × Duration; not melee | – | time average = half | `W:Metamorphosis` |
| Rift Torrent (Limbo augment) | A | +0.30 × Str per enemy in Rift Surge | – | user count | `W:Universal_Weapon_Bonuses` |
| Absorb (Nyx) | A | `min(4.00, sqrt(0.00025 · Str · absorbed damage))`, a fraction, for 8 s after release; the cap is not Str-scaled and is reached at 64,000 absorbed damage at Str 1 | – | user value: absorbed damage (BI-06; default the cap); additive weapon damage bonus | `W:Absorb` rev 2832209 (Str 1.3 and 20,000 damage: `sqrt(0.025 % × 130 % × 20,000)` = +2.55; "400% (weapon damage bonus cap)"); TV-04-67 |
| Valkyr Rage (passive) | A melee | up to +3.00 (+0.03 per hit, +0.12 per kill, +0.27 per finisher; decays after 5 s idle) | – | additive with Pressure Point and CO | `W:Valkyr/Abilities/Passive` |
| Excalibur Swordsmanship (passive) | A melee +0.10, AS +0.10 | swords, dual swords, nikanas, rapiers, Exalted Blade | – | | `F:buffs` §1.20 |
| Zephyr passive | CC_rel | +1.50, all equipped weapons, while airborne | – | uptime `u_e` = airborne fraction (default 1); "additively stacks to the bonuses of critical chance Mods"; not Str-scaled | `W:Zephyr/Abilities/Passive` (fetched 2026-11-24, cached) line 1 |
| Nyx passive (Thrive in Chaos) | CC_rel | +0.40 per Confused enemy within Affinity Range, max +2.00 (5 enemies); primary and secondary only | – | user count `m_e` (default 5); "additive to mods like Pistol Gambit and Point Strike" | `W:Nyx/Abilities/Passive` (fetched, cached) lines 1-2 |
| Yareli passive (Critical Flow) | CC_rel | +2.00, secondary only, after 1.5 s of movement until 1 s without movement | – | uptime `u_e` (default 1); "additively stacks with other pistol critical chance mods" | `W:Yareli/Abilities/Passive` (fetched, cached) lines 1-3 |
| Styanax passive (Hoplite) | CC_rel | +0.01 per 40 current shield points including overshields; ×2 on every weapon with `Class = "Speargun"` (7 records, Scourge and Scourge Prime among them); all weapon types | – | user shield value S; `0.01·floor(S/40)` (whole steps: Decision, UNVERIFIED; the buff "changes in real time"); "Stacks additively with Mods". The page doubles it "on Speargun primary Weapons, such as" Afentis, Ferrox and Javlok: the names are examples, the class is the rule | `W:Styanax/Abilities/Passive` rev 2786537; TV-04-68 |
| Mesa passive | FR; RL | FR +0.15 with dual-wielded sidearms; RL +0.25 with single sidearms | – | timing stats (§4.3); additive with the FR and RL mods (Decision, UNVERIFIED: the page does not say) | `W:Mesa/Abilities/Passive` (fetched, cached) lines 1-3 |
| Dante passive (Chronicler's Mark) | `M_sc,t` factor | ×1.5 (`02` E-2.11, target side, a separate factor as Pageflight) | – | Dante's equipped weapons (Noctua and Wordwarden included) vs enemy types with completed Codex research (user flag, default on when Dante is the frame); "multiplicative to a weapon's total status chance after mods and other bonuses", "also multiplicative to Pageflight's status increase" (Noctua with Scorch: 40 % → 60 %) | `W:Dante/Abilities/Passive` (fetched, cached) lines 1-5 |
| Banshee passive | external Puncture | 5 Puncture status effects on enemies within 20 m on every ability cast | – | entered as an external status (overview T-43: PUN, N = 5) for the window, which assumes a recast within every Puncture duration (approximation, UNVERIFIED); the silence part has no damage effect | `W:Banshee/Abilities/Passive` (fetched, cached) line 1 |
| Kinetic Plating + Redline (Gauss) | A melee +1.00 above 80 % battery | – | – | not Str-scaled | `W:Kinetic_Plating` |
| Garuda passive, Parasitic Link, Overdriver | G_F | §3.1 | – | | §3.1 |
| Vauban passive, Navigator | G | §3.2 | – | | §3.2 |
| Covenant (Harrow) | CC_abs, all weapons | `(0.05 + 0.015·absorbed/100)·Str`, ×4 on weak-point hits, cap 0.50 body / 2.00 weak point | not subsumable | T-18 mode `covenant`; allies and companions | `W:Covenant` rev 2821447 (`10 % × 2.5 + 200 % = 225 %`) |
| Wrathful Advance (Kullervo) | CC_abs, melee only, exalted melee included, never guns | +2.00 × Str | +1.00 × Str | T-18 mode `wrathful_advance`; `str_read` `dynamic`; 10 s × Duration after cast | `W:Wrathful_Advance` rev 2821477 ("melee final critical chance"; "also applies to Exalted Weapons") |
| Grave Spirit (Dagath) | CD_rel | +0.50 × Str; +1.00 × Str vs Doomed targets (max rank; whether it replaces or adds to the 0.50 is UNVERIFIED, Decision: replaces, OQ-440) | – | self only | `W:Grave_Spirit` line 10 ("35 / 40 / 45 / 50 % critical damage bonus, 70 / 80 / 90 / 100 % Doom critical damage bonus") |
| Prismatic Gem (Citrine) | SC_rel +1.00 × Str; SD +1.00 × Duration | – | – | multiple Citrines stack | `W:Prismatic_Gem` |
| Haste Mote (Wisp) | FR +0.30 × Str; AS +0.20 × Str | – | – | `str_read` `snapshot`: read when the reservoir is placed; additivity with mods UNVERIFIED (OQ-415) | `W:Reservoirs` rev 2821603 |
| Warcry (Valkyr) | AS +0.50 × Str | +0.30 × Str | – | | `W:Warcry` |
| Redline (Gauss) | FR 0.15-0.75, AS 0.08-0.40, RL 0.10-0.50 by battery and Duration | – | – | user value (curve UNVERIFIED) | `W:Redline` |
| Electric Shield (Volt) | E[ELE] +0.50 per shield passed (not Str-scaled, non-combining, no Electricity DoT scaling); `cd_field_mult` ×2 (does not stack) | – | – | projectile, hitscan and beam shots of guns and heavy weapons, and projectile-based melee attacks (gunblade shots, warfan heavy projectiles, Syam shockwave, Innodem dagger, Nepheri fireballs); not melee swings, not glaive throws; AoE only if the main projectile passed through; one field source per shot | `W:Buffing_Fields` intro ("Projectile, Hitscan, and Continuous Weapon\|Beam shots from Weapons"); `W:Electric_Shield` lines 14-25 |
| Conductive Sphere (Gyre augment) | E[ELE] +0.75 × Str per field; A_sd,ELE +0.75 × Str; +1 forced Electricity proc per field | – | – | | `F:buffs` §1.12 |
| Energy Shell (Odonata) / Assimilate (Nyx) | E[HEA] +0.50 and ×2 CD / ×2 CD | – | – | fields | idem |
| Valence Formation (Lavos augment) | E[elem] +2.00 non-combining; +2.00 to that element's DoT on all procs | – | – | not on Blast DoT | `W:Valence_Formation` |
| Plunder (Hydroid) | E[COR] +0.10 per enemy and consumed Corrosive stack, cap +2.00, × Str (the cap too) | – | – | combining behaviour UNVERIFIED (OQ-415); the augment Rousing Plunder raises the cap (second table) | `W:Plunder` rev 2816090 |
| Sonar (Banshee) | `sonar_mult` ×5 × Str on the highlighted part | – | – | `02`; inherited by DoT: M_son is part of Part and Part_dot = Part (overview E-13, D-095; `03` §9.2, E-3.4) | `W:Sonar` rev 2822948 ("DoTs … will have their damage calculated on the resulting damage if proc'd from a hit that hits a Sonar weakspot"). `W:Damage_over_Time` rev 2839193 still says that the bonuses of Sonar and Detect Vulnerability do not apply to DoT; overview D-095 takes the Sonar page: OQ-430 |
| Resupply (Cyte-09), Silken Stride (Oraxia), Demonium rune (Uriel), Sangodae (Narin), Gastroparesis | extra hits | §6.1 | – | Silken Stride: `str_read` `snapshot`; the fire-rate half of the Demonium rune is in the second table, the damage echo of Takedown (Brysko, BI-05) in §6 | `W:Extra_Hit` |
| Peacemaker (Mesa, exalted) | A +1.50 × Str innate; ramp G | – | – | `str_read` `snapshot` for the innate bonus only; `50 × (1 + 1.5·min(n_b, 20)/20) × (1 + 1.5·Str + A) × (1 + Elem)`, n_b = burst index (2 shots per burst, §3.2) | `W:Peacemaker` rev 2821492; TV-04-20 |
| Neutralizer (Cyte-09), Lizzie (Temple) | strength multiplier 1 / 1.08 / 1.16 / 1.25 × Str "additive to base damage mods" (form UNVERIFIED) | – | – | `06` exalted | `F:weapon` §14 |
| Fireball Frenzy (Ember augment) | E[HEA] | +1.00 × Str | – | non-combining; `dot_scaling` yes ("does contribute to DoT"); several do not stack (highest Strength wins); caster self or ally; elemental augment scope (below) | `W:Fireball_Frenzy` lines 14-33; `01` §4.10.3, D-107 |
| Shock Trooper (Volt augment) | E[ELE] | +1.00 × Str | – | non-combining; `str_read` `dynamic`; `dot_scaling` yes (Hotfix 38.6 fixed them "not buffing Status Effect damage (e.g., Electricity ticks)"); highest Strength wins; elemental augment scope (below), and **not on archguns** | `W:Shock_Trooper` rev 2832360 |
| Freeze Force (Frost augment) | E[COL] | +1.00 × Str | – | non-combining; Cold has no DoT; highest Strength wins; elemental augment scope (below) | `W:Freeze_Force` lines 13-31 |
| Thermal Transfer (Gauss augment) | E[HEA] (tap) and E[COL] (hold), each +0.75 × Str; both active: E[BLA] = their sum (+1.50 × Str) instead | +0.75 × Str per field | – | non-combining; `dot_scaling`: Heat yes, Blast no; elemental augment scope (below) | `W:Thermal_Transfer` lines 11-36; `01` D-107 |
| Venom Dose (Saryn augment) | E[COR] | +1.00 × Str | – | non-combining ("100 Impact, 90 Toxin, and 110 Corrosive"); highest Strength wins; elemental augment scope (below) | `W:Venom_Dose` lines 14-38 |
| Smite Infusion (Oberon augment) | E[RAD] | +1.00 × Str | – | non-combining; highest Strength wins; elemental augment scope (below) | `W:Smite_Infusion` lines 13-37 |
| Ripper's Wail (Temple) | E[HEA] | +0.75 × Str, plus +0.05 × Str per Backbeat-timed hit or recast, cap +7.50 (user value; the decay rate "?%/s" is not documented) | – | non-combining ("does not combine with a weapon's existing elements"), "additive with mods"; `dot_scaling` UNVERIFIED (Decision: yes, as the U38 rule for elemental augments; OQ-435) | `W:Ripper's_Wail` (cached) lines 9-21 |
| Prowl (Ivara) | `sum_hs_mult` | +0.40 × Str on headshots while Prowl is active | – | "stacks additively with other headshot bonuses"; breaking invisibility does not remove it | `W:Prowl` (fetched 2026-11-23) lines 11-16, 51 |
| Shadow Haze (Sevagoth augment) | CC_abs | +0.50 × Str vs Reap- or Death's-Harvest-affected targets | – | "applied additively after mods, the same way as Arcane Avenger and Covenant"; Sevagoth's Strength | `W:Shadow_Haze` (fetched) lines 10-33 |
| Ballistic Bullseye (Mesa augment) | CC_abs | up to +0.50 × Str by charge amount (user charge fraction) | – | "applied after mods"; all projectiles of the boosted shot | `W:Ballistic_Bullseye` (fetched) lines 10-29 |
| Crystallize (Citrine) | CC set to 3.00 on hits to a crystal growth (ignores every other crit-chance modifier; Vigilante can still raise the tier); hitscan weapons ×2 crit damage on those hits | – | – | per hit on the growth (user hit fraction) | `W:Crystallize` (fetched) lines 13-24 |
| Shroud of Dynar (Voruna) | melee CD_abs +2.0 × Str, CC_abs +1.00, SC_abs +1.00, forced Slash per melee hit | – | – | 3 s melee phase after invisibility (extended by melee kills) | `W:Shroud_of_Dynar` (fetched) lines 12-22 |
| Enraged (Valkyr augment) | A +3.50 and CC_rel +3.50 | – | – | Hysteria (Valkyr Talons) only; "not affected by mods", "stack additively with mods like Pressure Point and True Steel" | `W:Enraged` (fetched) lines 10-31; D-413 |
| Champion's Blessing (Trinity augment) | CC_rel up to +3.50 primary and secondary | – | – | caster only; "additive with other sources of critical chance bonus" | `W:Champion's_Blessing` (fetched) lines 8-32 |
| Smoke Shadow (Ash augment) | CC_rel +1.50 while invisible from Smoke Screen | – | – | all weapons; "additive to mods like Point Strike"; "not affected by mods"; several Ashes stack to +6.00 | `W:Smoke_Shadow` (fetched) lines 11-35 |
| Primal Rage (Wukong augment) | CC_rel +0.15 × Str per kill, cap +1.50 | – | – | Iron Staff (Primal Fury) only; decays −0.01/s after 5 s without a kill (`decay = idle`) | `W:Primal_Rage` (fetched) lines 9-30 |
| Merulina Guardian (Yareli augment) | secondary FR +2.00 and RL +2.00 for 20 s | – | – | timing stats (§4.3); Semi-Pistol Cannonade blocks the fire rate part | `W:Merulina_Guardian` (fetched) lines 14-42 |
| Weapon-made buffing fields: Mutalist Quanta alt-fire orb / Simulor orb or singularity | E[ELE] +1.00 / +3.66 / +5.00 (Quanta, 1-3 merged orbs) or +1.00 / +3.00 / +4.00 / +5.00 (Simulor, 1-4) per field, non-combining; CC_abs +0.25 per field; CD_rel +0.25; G ×0.66 per field (§3.2) | – | – | one buffing-field source per shot (a shot through a weapon field takes no other field's buffs); user field count | `W:Buffing_Fields` §Sources |
| Weapon-made buffing field: Mandonel charged shot | P_t +1.00 on IPS; Radiation "+100% (multiplicative)" (form UNVERIFIED: Decision, `E[RAD]` +1.00); CC_abs +0.10; `cd_field_mult` ×1.5 per field; `sc_mult` ×2 | – | – | one field source per shot | `W:Buffing_Fields` §Sources |

**Further self buffs of frames, passives and augments.** Same rules as above: class (u), `× Str` where marked, off until the
user adds them. "Dur" is the Ability Duration of the caster.

| Buff | Bucket and value | Scope | Cap, duration | Notes | Source |
|---|---|---|---|---|---|
| Blood Gambit (Brysko) | MS `min(2.00, 0.75·Str)`; on Corecracker `min(4.00, 1.50·Str)` | all his weapons; on melee it adds projectiles (gunblades, Tenet Agendus' heavy) and repeats strikes by `07` E-7.46; not thrown glaives or Exodia Contagion | caps not Str-scaled, both reached at Str 2.67; 30 s × Dur | input BI-02: off, suggested when the frame is Brysko; additive with multishot mods | `W:Blood_Gambit` rev 2838498 ("stacks additively with multishot mods such as Barrel Diffusion"; "capped at 200% (400% for Corecracker), achieved at 267%") |
| Cathode Grace (Gyre) | CC_rel +0.50 × Str | all weapons, caster only | 8 s × Dur, +3 s × Dur per kill, at most 60 s | `str_read` `snapshot` | `W:Cathode_Grace` rev 2816078 ("additive to the bonus from mods such as Point Strike, Pistol Gambit, and True Steel") |
| Penance (Harrow) | FR and AS +0.35 × Str; RL +0.70 × Str | all weapons, caster only | no cap; `(4 + 1.54 · S/100) · Dur_e` s, S = shields and overshields spent (ranks 1.25 / 1.33 / 1.43 / 1.54 s per 100), at most 120 s; a recast adds its time to the time left | `str_read` `snapshot`: a recast keeps the Str of the first cast; additive with mods (Decision, UNVERIFIED, OQ-460) | `W:Penance` rev 2837532 |
| Speed (Volt) | AS +0.75 × Str; RL +0.25 × Str | melee; guns; caster and allies within 25 m | no cap on these two (the cap of 1.50 for allies is on movement speed); 12 s × Dur | – | `W:Speed` rev 2821595 (attack speed and reload speed each "stacks additively with other … modifiers") |
| Demonium rune, fire-rate half (Uriel passive) | FR +0.30 × Str | primary and secondary, Incarnon forms included; not melee, archguns or archmelee | no stacks; 10 s × Dur | who picks up the rune gets it, allies too; fixed at 0.30 and 10 s when Demonium is replaced through the Helminth. The page says that Str is read "when picking up the rune"; §4.4 does not list the buff yet, so `str_read` is still `unknown`. Extra-hit half: §6.1 | `W:Demonium` rev 2832249 ("Fire rate bonus is additive to modded fire rate"); `W:Uriel/Abilities/Passive` rev 2823475 ("Weapons in Incarnon Form only receive the fire rate buff") |
| Thrall Pact (Revenant augment) | A +0.25 × Str per thrall | primary | no cap stated; user count | – | `W:Thrall_Pact` rev 2729784 (`100 × (1 + 0.25 × 1.3 × 4 + 1.65)` = 395) |
| Airburst Rounds (Zephyr augment) | A +0.40 × Str per enemy hit; an enemy struck by the projectile and the explosion counts twice | secondary; of the exalted ones Balefire Charger, Noctua, Glory and Corecracker, not Regulators and Dex Pixia | cap +5.00, not Str-scaled; 14 s × Dur | user count; not on Glory "Alternate Fire", which ignores base damage bonuses | `W:Airburst_Rounds` rev 2838292 ("additively stacks with base damage mods") |
| Undying Rampage (Inaros augment) | A +0.20 per melee kill, not Str-scaled | melee | 40 stacks (+8.00) | user count | `W:Undying_Rampage` rev 2835011 (`100 × (1 + 1.2 + 8)` = 1020) |
| Critical Surge (Wisp augment) | CC_rel +0.10 × Str per metre teleported | primary | cap +2.50, not Str-scaled; 9 s × Dur | user metres; a teleport covers at least 10 m, so at least +1.00 at Str 1 | `W:Critical_Surge` rev 2729829 ("Additively stacks with critical chance bonuses such as Point Strike") |
| Teeming Virulence (Nidus augment) | CC_rel +2.00 × Str | primary, not archguns | no cap; 15 s × Dur | – | `W:Teeming_Virulence` rev 2821684 (`30 % × (1 + 150 % + 200 %)`; "Archguns are not considered Primary Weapons") |
| Tharros Lethality (Styanax augment) | CD_rel +1.00 × Str; +2.00 × Str with `Class = "Speargun"` | all weapons, against enemies hit by Tharros Strike (class (a) sub-condition) | no cap; 10 s × Dur | – | `W:Tharros_Lethality` rev 2815090 ("additive with Vital Sense, Target Cracker, Organ Shatter"; "doubled for Spearguns") |
| Elusive Retribution (Baruuk augment) | AS and CD_rel +0.05 × Str per stack | melee | 6 stacks (+0.30 × Str); 6 s × Dur, `shared_lose_one` | `str_read` `snapshot`; user count; additive with mods (Decision, UNVERIFIED, OQ-460) | `W:Elusive_Retribution` rev 2720494 ("one stack is lost and the buff duration resets") |
| Razorwing Blitz (Titania augment) | FR and AS +0.25 × Str per cast | Dex Pixia (FR), Diwata (AS) | 4 casts (+1.00 × Str); 8 s per cast, up to 32 s (the table scales it with Duration, the notes with Strength: UNVERIFIED, OQ-460) | `str_read` `snapshot`: read when Razorwing is cast | `W:Razorwing_Blitz` rev 2821572 ("stacks additively with similar buffs, such as Gunslinger and … Fury") |
| Blazing Glory (Jade augment) | E[HEA] +0.10 × Str per kill during Glory on High, and one forced Heat proc per hit | melee | cap +2.50, not Str-scaled; 25 s × Dur | `str_read` `snapshot`; user count. Whether it combines with modded elements is UNVERIFIED (IGT-28); Decision: non-combining, as the elemental augments | `W:Blazing_Glory` rev 2837404 |
| Rapid Glory (same augment) | FR +0.10 × Str per melee kill during Blazing Glory | Glory only, its primary fire (the alternate fire ignores fire rate) | cap +2.50, not Str-scaled; 25 s × Dur | `str_read` `snapshot`: read when Glory on High ends; user count | idem; `W:Glory` rev 2783428 |
| Rousing Plunder (Hydroid augment) | cap of Plunder's E[COR] +1.00, so `min(2.00·Str + 1.00, 0.10·Str·N)` | as Plunder | not Str-scaled | – | `W:Rousing_Plunder` rev 2729743 ("a flat 100%, applied after Ability Strength modifiers") |
| Untime Rift (Xaku augment) | V: a second factor 1.50 on Void damage, so V_VOI = 2.25; not Str-scaled | target in the rift, as The Vast Untime | while tethered | debuff, entry in §5.7. `known_bug`: 3.00 on an enemy that the cast missed and the rift linked later (user option; intended 2.25) | `W:Untime_Rift` rev 2824590 ("enemies take 125% more Void damage"; §Bugs "200% more") |
| Primal Forces (Wukong passive) | "300% Elemental Damage", form UNVERIFIED: element, combining and scope are not stated (OQ-460) | not stated | 60 s after a death save, if it is among the 3 of 5 techniques of the mission | no number in the engine; the user can enter one in T-26 | `W:Wukong/Abilities/Passive` rev 2793557 |
| Koumei passive | "randomized Status Effects when dealing Damage", form UNVERIFIED: rate and types are not stated (OQ-460) | one random weapon slot (primary, secondary or melee) for 1 minute | re-drawn every minute | no number in the engine; the user can enter statuses in T-43; "Has no effect on Multishot" | `W:Koumei/Abilities/Passive` rev 2824625 |

**Helminth Invigoration** (input BI-01 of `10` §5.2). A random weekly offer of one offense and one utility bonus for the
frame, so it cannot be derived from the build: default none. Class (u), not Str-scaled, additive with bonuses of the same
kind (`W:Helminth` §Possible Buffs rev 2836745: "Additively stacks with bonuses of the same type"; the page leaves the mark off Primary Crit
Chance only, which is treated alike).

| Choice | Bucket and value | Scope |
|---|---|---|
| offense: Primary, Secondary or Melee Damage | A +2.50 | weapons of the class, exalted ones included ("Affects Exalted Weapons of the appropriate class") |
| offense: Primary, Secondary or Melee Crit Chance | CC_rel +2.00 | the same |
| offense: Ability Strength | Str +2.00 (§5.14) | every ability |
| offense: Ability Duration | Ability Duration +1.00, into Dur_e of self-cast buffs (§4.4) | every ability |
| utility: Reload Speed | RL +0.75 | all weapons |
| the other choices | no weapon damage | – |

**Elemental augment scope.** Fireball Frenzy, Shock Trooper, Freeze Force, Thermal Transfer, Venom Dose and Smite Infusion act on
every weapon whose `Class` is not `Exalted Weapon`, and on no ability. Garuda Talons have the class `Claws`, so they receive
them ("Fixed Garuda's Talons not benefitting from Elemental Augment mod buffs", `W:Update_45:_Tau`). Shock Trooper alone
also leaves out archguns ("Does not apply to Archguns", `W:Shock_Trooper` §Notes rev 2832360); the pages of the other five name only exalted weapons and
abilities. `01` Table 4.10-B, EC-01-62; TV-04-68.

**Coda Bassocyst "Alt-Fire"** (`W:Coda_Bassocyst` §Known Bugs rev 2837462; level `known_bug` unless the row says
otherwise, intended: they apply). The mite takes some external sources and not others. This list holds for §5.6, §5.7 and
§5.11, and §6.1 reads it for the extra hits:

| Source | On the mite |
|---|---|
| Beguiling Lantern, Koumei's passive, the spores of Dual Coda Torxica (§3.2) | no |
| Electric Shield, Conductive Sphere | no, level `stated`: "likely due to not interacting with barriers", so not counted as a bug |
| crit terms of Puncture and Cold on the target (also when a buff such as Banshee's passive or Piercing Roar puts them there), Seeking Talons | no (`02` §4.10: flags `no_target_crit`, `no_talons`) |
| extra hits that apply to a single weapon or differently per weapon slot: Toxic Lash, Resupply, Silken Stride; by the same rule the Demonium rune, Sangodae and Gastroparesis (§6.1: primary and secondary only), which the page does not name: UNVERIFIED | no |
| Gloom, Jet Stream, Breach Surge | no; none of them has a row here |
| Xata's Whisper, Nourish, Valence Formation, Shock Trooper, Anabolic Pollination, Theorem Demulcent | yes |
| Molecular Prime, Webbed Embrace, Sentient Wrath | yes |
| every other vulnerability of §5.7 | "Inconsistently benefits from damage vulnerability": applied, UNVERIFIED (OQ-461) |
| every other buff that no row above covers | as on any attack |

Helminth slot restriction (subsumed Roar, Eclipse, Xata's Whisper cannot coexist with the host frame's own damage
buff) is legality (`09`).

### 5.7 Target vulnerabilities, debuff abilities and armor strips

Stage arithmetic (overview E-12, owner `05`): `V = Π_i (1 + V_mult,i) · (1 + ΣV_add)` on the layers the source
affects; type-restricted entries multiply only that type's `D_t`; vulnerability is evaluated when each tick lands and
does not double-dip DoT (`W:Damage_Vulnerability` §Mechanics, §Notes rev 2833124).

Every entry is a user-enabled debuff, class (u), with its own conditions as noted. Values are at max ability rank; "× Str" =
caster Strength (§4.4), `str_read` `unknown` unless the row says otherwise. Columns:

- `Group`: mult (`V_mult`) or add (`ΣV_add`). Additive are the effects that `W:Damage_Vulnerability` §Notes lists: Atomi-Barrage,
  Containment Wall, Demonium, Petrify, Jade's Judgments, Prey of Dynar, Magus Accelerant, Magus Destruct and Theorem Contagion. All
  others multiply.
- `Type mask`: `all` or the damage types it multiplies (data `type_mask`; same section of the page).
- **Reach**, three questions that the user can answer differently per debuff with BI-04 (`10` §5.2); no toggle of its own:
  - `Layers` (data `layer_mask`), with its evidence level (`10` §3.2). Ten entries have `OG, SH, HP`, level `stated`: seven of the
    eight abilities that since Update 37 "now apply their Damage Vulnerability against enemy Shields and Overguard (previously
    they only applied to enemy Health)" (`W:Damage_Vulnerability` §Patch History), and Paralysis, Sea Snares and Sentient Wrath,
    whose own pages say so. The eighth, Beguiling Lantern, has a bug line that says otherwise. Every other entry keeps `HP`, level
    `guess`: no page speaks of it, and `W:Overguard` rev 2826527 says in general that vulnerability "applies normally" (OQ-462;
    `05` OQ-523).
  - `DoT` (data `dot_mask`): which ticks it raises. `all` except on Beguiling Lantern. The type mask still holds, so entries for
    Finisher, Void, Cold or Puncture raise no tick, because no status ticks with these types.
  - Weapon damage: every entry raises it, except what the condition column excludes.

Debuffs that also put statuses on the target (Hakchum Cold, Webbed Embrace Toxin, Sentient Wrath Tau, Stinkbrain Viral) enter
them through T-43 (`00` §6.1), as numbers of the user. Coda Bassocyst "Alt-Fire" takes only some of these entries (§5.6).

| Source | Value | Group | Type mask | Layers (level) | DoT | Condition, scope | Source |
|---|---|---|---|---|---|---|---|
| Molecular Prime (Nova) | +1.00 (fixed) | mult | all | OG, SH, HP (`stated`) | all | – | `W:Molecular_Prime` |
| Blazing Chakram (Nezha) | +1.00 × Str (ranks 0.60 / 0.75 / 0.85 / 1.00) | mult | all | OG, SH, HP (`stated`) | all | – | `W:Blazing_Chakram` |
| Strangledome (Khora) | +1.00 (fixed) | mult | all | HP (`guess`) | all | not Whipclaw | `W:Strangledome` rev 2821476 ("+100% Damage Vulnerability", which "results in Strangledome dealing double damage"; the infobox's "200%" is the whole factor) |
| Magnetize (Mag) | factor 2.00 × Str (ranks 1.25 / 1.5 / 1.75 / 2.0), so V_mult = `max(0, 2.00·Str − 1)`: below Str 0.5 it is 0, never a reduction; alternative V_mult = 1.00 × Str, the form that Radiant Finish (below) has. The page puts the Strength icon before "2x" and gives no example: UNVERIFIED (Decision: the icon scales the printed number; OQ-417, IGT-24) | mult | all | OG, SH, HP (`stated`) | all | main target only | `W:Magnetize` rev 2821494 |
| Rage (Equinox) | +0.50 × Str | mult | all | HP (`guess`) | all | – | `W:Rest_&_Rage` rev 2821425 (`250 × (1 + 0.5 × 1.3)`) |
| Razorwing drones (Titania) | +1.00 | mult | all | HP (`guess`) | all | – | `W:Razorwing` |
| Paralysis (Valkyr) | +0.50 × Str | mult | all | OG, SH, HP (`stated`) | all | melee instances only; ticks of melee procs included (Decision, UNVERIFIED) | `W:Paralysis` rev 2821601 ("Enemies with Overguard are affected by the Melee Vulnerability, but not by the slow") |
| Mass Vitrify (Gara) | +0.50 × Str; `str_read` `snapshot` | mult | all | OG, SH, HP (`stated`) | all | crystallized target | `W:Mass_Vitrify`; `W:Snapshotting` rev 2827258 |
| Splinter Storm (Gara) | +0.35 × Str (ranks 0.15 / 0.20 / 0.25 / 0.35) | mult | all | OG, SH, HP (`stated`) | all | target wrapped in the storm; it raises weapon damage, level `stated` (below) | `W:Splinter_Storm` rev 2838695 |
| Reap (Sevagoth) | +0.50 × Str | mult | all | HP (`guess`) | all | no refresh until expired | `W:Reap` |
| Death's Harvest (Sevagoth Shadow) | +0.50 × Str (ranks 0.10 / 0.20 / 0.30 / 0.50) | mult | all | HP (`guess`) | all | no refresh until expired | `W:Death's_Harvest` rev 2817004 |
| The Vast Untime (Xaku) | +0.50 | mult | VOI | OG, SH, HP (`stated`) | all | – | `W:The_Vast_Untime` rev 2816245 |
| Untime Rift (Xaku augment) | +0.50 again, a second instance: with The Vast Untime `1.5 × 1.5` = 2.25; `known_bug` 3.00 (§5.6) | mult | VOI | OG, SH, HP (as The Vast Untime, `inferred`) | all | target linked to the rift | `W:Untime_Rift` rev 2824590 |
| Sentient Wrath (Caliban) | +0.35 × Str (ranks 0.15 / 0.20 / 0.25 / 0.35) | mult | all | OG, SH, HP (`stated`) | all | – | `W:Sentient_Wrath` rev 2816024 (overguard "prevents Sentient Wrath's raising, but its other ability effects persist") |
| Webbed Embrace (Oraxia) | +0.50 × Str (ranks 0.35 / 0.40 / 0.45 / 0.50) | mult | all | HP (`guess`, IGT-22) | all | cocooned target | `W:Webbed_Embrace` rev 2816162 |
| Sea Snares (Yareli) | +1.00 × Str (ranks 0.25 / 0.50 / 0.75 / 1.00) | mult | all | OG, SH, HP (`stated`) | all | snared target; not its own Cold damage | `W:Sea_Snares` rev 2821619 (on enemies with overguard it "inflicts all of its effects except crowd control immobilization") |
| Firing Line (Bonewidow) | ×1.5 (V_mult = 0.50, not Str-scaled) "from all sources while Lifted" | mult | all | OG, SH, HP (`stated`) | all | target Lifted by Firing Line (class (a) sub-condition) | `W:Firing_Line` rev 2821865 |
| Hakchum (Narin) | +1.50 × Str (ranks 1.20 / 1.30 / 1.40 / 1.50) | mult | COL | HP (`guess`) | all | target inside the ice storm | `W:Hakchum` rev 2826137 ("multiplies all Cold damage dealt to enemies from any source") |
| Beguiling Lantern (Titania augment) | +1.00 × Str (ranks 0.25 / 0.50 / 0.75 / 1.00) | mult | all | SH, HP (`known_bug`, reported 2026-10-29 in rev 2822252; intended: OG too) | BLA only (`stated`) | attracted target; weapon damage only, Dex Pixia, Diwata and Razorflies included | `W:Beguiling_Lantern` rev 2822252 (§Bugs "Does not work on Overguard"; §Notes "Does not affect damage over time (except for Blast)"). The bug line beats the older line of Update 37 on the same page (ruling R-F) |
| Petrify (Atlas) | +0.50 | add | all | HP (`guess`; a target with overguard cannot be petrified at all, `stated`) | all | petrified target | `W:Petrify` rev 2815645 |
| Containment Wall (Qorvex) | +0.25 × Str | add | all | HP (`guess`) | all | permanent, does not stack | `W:Containment_Wall` rev 2821532 (Strength icon before "+25%") |
| Demonium (Uriel) | +0.50 × Str (ranks 0.35 / 0.40 / 0.45 / 0.50) | add | all | HP (`guess`, IGT-22) | all | until death | `W:Demonium` rev 2832249 |
| Jade's Judgments (Jade passive; Glory's primary fire with 10 % per shot, Light's Judgment) | +0.50, not Str-scaled | add | all | HP (`guess`) | all | 10 s; one entry for both origins | `W:Jade/Abilities/Passive` rev 2782810; `W:Glory` rev 2783428 |
| Prey of Dynar (Voruna augment) | +0.50 × Str at every rank | add | all | HP (`guess`) | all | the one marked enemy | `W:Prey_of_Dynar` rev 2788085 |
| Atomi-Barrage (Atomicycle) | +2.00 | add | all | HP (`guess`) | all | 9 s | `W:Atomi-Barrage` rev 2706748 |
| Magus Accelerant / Magus Destruct | +0.65 per application | add | HEA / PUN | HP (`guess`) | all | – | §5.5 |
| Theorem Contagion | +2.00 | add | the orb's type | HP (`guess`) | all | – | §5.5 |
| Lull (Baruuk) | +1.00, not Str-scaled | mult | FIN | HP (`guess`) | all | sleeping target; finisher mode only | `W:Lull` rev 2821414 |
| Sling Stun (Naramon) | +0.30 | mult | FIN | HP (`guess`) | all | permanent; finisher mode only | `W:Focus/Naramon` rev 2794663 |
| Savage Silence (Banshee augment) | +3.00 × Str (ranks 1.50 / 2.00 / 2.50 / 3.00) | mult | FIN | HP (`guess`) | all | finisher mode only | `W:Savage_Silence` rev 2821632 |
| Radiant Finish (Excalibur augment) | +3.00 × Str (ranks 1.50 / 2.00 / 2.50 / 3.00) | mult | FIN | HP (`guess`) | all | target under Radial Blind or Radial Howl; finisher mode only | `W:Radiant_Finish` rev 2821653 ("at 100% strength this gives 4x finisher damage. At 200% Strength this grants 7x"; "Multiplicative with Savage Silence") |
| Stinkbrain (Nokko) | +1.00, not Str-scaled | mult | FIN | HP (`guess`) | all | sleeping target; finisher mode only | `W:Stinkbrain` rev 2816142 |
| Custom `dmgVulnerability` (T-26) | x | mult | all | OG, SH, HP (`user`) | all | acts on every layer (`05` §13) | overview §6.3 |
| Eroding Rapids (Vazarin, Tauron) | +1.00 "status vulnerability" (meaning UNVERIFIED, OQ-415): no number in the engine | – | – | – | – | – | `W:Focus/Vazarin` rev 2811585 |

- **Finisher rows.** Their group is the default and has no source of its own: the page does not list them as additive. Only Savage
  Silence × Radiant Finish is stated.
- **Splinter Storm** raises weapon damage: `W:Damage_Vulnerability` lists it among the general vulnerabilities and names it in the Update 37
  change. Its own page says that the vulnerability "affects Splinter Storm's damage per second", which does not exclude weapons
  (ruling R-F). Not flagged; IGT-25 is a check only.

**Not vulnerabilities** (they act like faction or weapon factors): Mecha Empowered, the Vauban passive and the spores of Dual Coda
Torxica. All three are members of G with a second factor on DoT ticks (`M_tick`): §3.2, `03` §9.4. The spores give the Dual Coda
Torxica, and no other weapon, a factor 1.50 on hits and `1.5² = 2.25` on ticks.

**Armor strips** (values; combination E-15 owned by `05`; all of total armor, `× Str`, additive with each other, unless noted):
Terrify 0.60, Fusion Strike 0.50, Sonic Boom 0.70, Avalanche 0.60, Pulverize 0.50, Regurgitate 0.75, Pillage 0.25
(shields first), Fracturing Crush 0.75, Psychic Bolts 0.80, Reckoning 0.60, Tharros Strike 0.50, Abating Link 0.60,
Seeking Shuriken 0.70 (8 s), Plein Air 0.50, Rakhali's Cavalry 0.35 per hit, Gaze 0.50, Bastille 0.10/s, Ophanim
Eyes 0.10/s, Temporal Erosion 0.10 per hit, Fire Blast 0.50-1.00, Smite (all), Thermal Sunder up to 1.00 by battery;
Unairu Caustic Strike 1.00 (not Str-scaled); Corrosive Projection 0.18 per aura (§5.8). Source: `W:Armor` §Removing
Enemy Armor rev 2839205. Status strips (Heat, Corrosive, Emerald shard extra stacks) are `03`.

Strips with a rule of their own:

| Source | Armor | Shields | Rule | Source |
|---|---|---|---|---|
| Gravitic Slash (Orion) | 0.50 × Str per cast | 0.50 × Str of the **current** shields | permanent; two casts at Str 1 strip the armor ("requiring only two casts at base strength to fully strip"), the shields shrink by halves | `W:Gravitic_Slash` rev 2822959 |
| Wrecking Wall (Qorvex augment) | 0.50 × Str per cast | 0.50 × Str of the current shields | the same; the target must be crushed by both walls | `W:Wrecking_Wall` rev 2794819 |
| Nurinarim (Narin) | 0.05 × Str of maximum armor per Cold status on the target, per slash **hit** and per explosion hit | the same share of the current shields | removed **before** the slash deals its damage; slash hits add up. A frozen target (10 Cold) takes **two** slash hits and then an explosion, and each of the three strips; the explosion also strips every enemy in its range, by that enemy's own Cold count. Targets capped at 4 stacks (bosses, overguard) are stripped by their count but take neither the second hit nor the explosion | `W:Nurinarim` rev 2822943 |
| Vicious Bond (companion mod) | 0.15 per melee hit of the companion, **not** Str-scaled | – | user count of companion hits; also strips enemies within 9 m of one that an ability damaged in the last 10 s | `W:Vicious_Bond` rev 2696072 |

### 5.8 Auras and Coaction Drift

| Aura | Bucket and value | Stacks across squad | Source |
|---|---|---|---|
| Steel Charge | A +0.60 melee (also exalted melee, thrown glaives, Archmelee) | yes, additive | `W:Steel_Charge` |
| Rifle Amp | A +0.27 rifles (rifles, bows, snipers, launchers; not shotguns) | yes | `W:Rifle_Amp` |
| Pistol Amp | A +0.27 secondaries (incl. Regulators, Dex Pixia, Balefire and the primary fire of Glory). Glory "Alternate Fire" takes no base damage bonus at all, so this aura, Holster Amp and every other A bonus are 0 there; nor multishot and fire rate (`01` §4.3, `06` §11.3; AC-92) | yes | `W:Pistol_Amp` rev 2794420; `W:Glory` §Characteristics rev 2783428 (it "Is not affected by" base damage, multishot, fire rate, reload speed) |
| Shotgun Amp | A +0.18 shotguns | yes | `W:Shotgun_Amp` |
| Dead Eye | A +0.525 sniper rifles (not bows, launchers) | yes | `W:Dead_Eye` |
| Holster Amp | A +0.60, class (c) 3 s after holster | yes (per squadmate with it) | `W:Holster_Amp` |
| Worthy Comradery | CC_rel +0.75 on weak-point hits (incl. Sonar spots) | per squadmate | `W:Worthy_Comradery` |
| Elemental Focus | SC_rel +0.12, all weapon types, "additive with other status chance mods" | several in one squad: yes, additive (Decision, UNVERIFIED: the page is silent, IGT-29) | `W:Elemental_Focus` rev 2836907 |
| Corrosive Projection | armor strip 0.18 (U27.2) | yes, additive | `W:Corrosive_Projection` |
| Growing Power | Str +0.25, class (b) 6 s after a weapon status proc | bonus stacks, duration not | `W:Growing_Power` |
| Power Donation | own Str −0.30, allies +0.30 | four → +0.60 each | `W:Power_Donation` |
| Empowered Blades | SC_rel +0.60 and A_sd +0.60 on heavy attacks | – | `W:Empowered_Blades` |
| Mecha Empowered | G +1.50 vs marked target (§3.2, §9) | per aura | `W:Mecha_Empowered` |
| Swift Momentum, Ready Steel | heavy wind-up +0.30, combo duration +6 s; initial combo +24 | – | `07` |

```text
E-4.11  Aura value received by player p from an aura worn by player s
  value = listed · (1 + 0.15·[s has Coaction Drift]) · (1 + 0.15·[p has Coaction Drift] · [aura buffs players])
  own aura on oneself with Coaction Drift: × 1.15² = × 1.3225 (Steel Charge → +0.7935);
  enemy-debuff auras (Corrosive Projection) get only the wearer's aura strength: × 1.15
  Elemental Focus buffs players: with Coaction Drift on oneself 0.12 × 1.3225 = 0.1587
```

Source: `W:Coaction_Drift` rev 2820333 (`F:buffs` §4; its patch history: fixed for Power Donation in Update 43).

### 5.9 Archon shards

Source: `W:Archon_Shard` §Shard Buffs, per-colour pages (`F:buffs` §5, `F:addmul` §6). Tauforged = 1.5 × the normal
value. The same bonus on several shards stacks additively.

| Colour | Bonus | Normal (Tauforged) | Bucket |
|---|---|---|---|
| Crimson | melee critical damage | +0.25 (+0.375) | CD_rel (exalted melee too) |
| Crimson | primary status chance | +0.25 (+0.375) | SC_rel (exalted primaries too) |
| Crimson | secondary critical chance | +0.25 (+0.375) | CC_rel (exalted secondaries too) |
| Crimson | Ability Strength / Ability Duration | +0.10 (+0.15) | Str / duration |
| Violet | primary Electricity | E-4.12 | element, **combines** (position per `01`, D-006) |
| Violet | melee critical damage | +0.25 (+0.375), doubled when max Energy > 500 (Arcane Battery counts since Update 42, `W:Archon_Shard` rev 2839175) | CD_rel |
| Topaz | secondary crit chance per kill on a Heat-affected enemy | +0.01 (+0.015) per kill, max +0.50 (+0.75) per shard; resets on revive | CC_rel, class (c) |
| Emerald | Toxin status damage | +0.30 (+0.45) | A_sd,TOX (weapon and ability Toxin procs, Toxic Lash included) |
| Emerald | maximum Corrosion stacks | +2 (+3) | `03` cap |
| Violet / Topaz / Emerald | ability damage vs Electricity / Radiation / Corrosion-affected | +0.10 (+0.15) | abilities only, **never exalted weapons** (D-068) |
| Azure, Amber | none on weapon damage | – | – |

```text
E-4.12  Violet primary Electricity (per Violet shard carrying it)
  E_ELE += Σ_(violet Electricity shards i) (a_i + b_i·N_cav)
  a_i = 0.30 (0.45 Tauforged), b_i = 0.10 (0.15 Tauforged)
  N_cav = number of equipped Crimson, Azure and Violet shards, the shard itself included
```

Worked values (`W:Violet_Archon_Shard` §Tips lines 36-39, all Tauforged): one Violet alone 0.60; two Violet 1.50; two
Violet + three Crimson `2 × (0.45 + 0.15 × 5) = 2.40`; five Violet `5 × (0.45 + 0.15 × 5) = 6.00`. Derived from
E-4.12 (not a page example): five normal Violet `5 × (0.30 + 0.10 × 5) = 4.00`. Tauforged Violet melee crit
damage: 0.375 (shard table) vs "+37 %" in the U35.0.9 patch text (OQ-423).

### 5.10 Focus

| Node (school) | Bucket and value | Class (§4.1; (u): user-enabled, uptime input for timed nodes) | Source |
|---|---|---|---|
| Phoenix Talons (Madurai, passive) | +0.30 × total base (physical and elemental) added as physical, split by physical shares, after physical mods; warframe weapons incl. exalted; T-19; arithmetic `01` | – | `W:Focus/Madurai`; D-007 |
| Void Strike (Madurai) | A +0.10 per 1 % operator energy consumed (+10.00 at full), 8 s, 40 s cooldown; not abilities, not archguns; once on melee projectiles | (u) | idem (`100 × (1 + 1.65 + 10) = 1265`) |
| Sling Strength; Overwhelming Power (Tauron) | Str +0.40 for 20 s; Str +0.05 per enemy hit, max +0.50, 30 s | (u) | idem |
| Lethal Levitation (Naramon) | A +0.50 per Lifted enemy attacked by the operator, 4 stacks (+2.00), 60 s, all stacks lost at once; primary, secondary, melee, **archguns and exalted weapons** (unlike Void Strike); both melee-projectile buckets; Lifted from weapon attacks does not count | (u) | `W:Focus/Naramon` rev 2794663 |
| Killer's Rush (Naramon) | CC_rel +0.50 melee, 40 s after an operator finisher | (u) | idem |
| Void Fuel (Madurai) | ammo efficiency ΣAE +0.40 while Void Strike runs; additive, under the common cap (`06` E-6.7) | (u); needs Void Strike | `W:Focus/Madurai` rev 2834858 ("40% Weapon Efficiency for Operator and Warframe"; "Weapon Efficiency refers to Ammo Efficiency") |
| Hardened Wellspring; Spectral Pages (Zenurik) | Str +0.20 in a reinforced Wellspring; +0.10 per page (up to 4) | (u) | idem |
| Caustic Strike (Unairu) | armor strip 1.00 in 8 m | (u) | `W:Focus/Unairu` |
| Eroding Rapids (Vazarin, Tauron) | §5.7 | (u) | `W:Focus/Vazarin` |

**Operator damage only, rules by SPEC-16.** These raise the damage of the operator and of amps, never that of a warframe weapon, so
no weapon calculation reads them. Amps are in scope since 2026-12-29 ([decisions](../project/decisions.md) §3).

- **Temporal Shot** (Zenurik): factor 2.00 (ranks 1.4 / 1.6 / 1.8 / 2.0) "after the headshot's normal damage" on headshots against
  enemies slowed by Temporal Drag; not on other weak points (`W:Focus/Zenurik` rev 2826715: "applies only to Operator damage").
- **Contamination Wave** (Madurai): vulnerability +0.50 (ranks 0.20 / 0.30 / 0.40 / 0.50) to operator damage for 20 s, not
  refreshable. Distilled Contamination: a kill of an affected enemy gives all affected ones +0.50 more and 10 s, at most 2
  stacks (`W:Focus/Madurai` rev 2834858: "more vulnerable to Operator Damage"). Group UNVERIFIED.

### 5.11 Companion, squad and environment buffs

| Source | Bucket and value | Class | Source |
|---|---|---|---|
| Adarza Kavat Cat's Eye | CC_abs +0.60, 10 s, 20 s cooldown | (u) | `W:Cat's_Eye` |
| Smeeta Kavat Charm (crit buff) | `cc_floor` CC_min = 2.00, 30 s | (u) | `W:Charm` §Notes rev 2837530 ("sets minimum Critical Chance on weapons to 200%. Weapons that already possess critical chance above this value remain unaffected"); the "200%" in the list of `W:Universal_Weapon_Bonuses` is the same buff (OQ-416) |
| Tenacious Bond (companion mod) | CD_abs +1.2 while companion CC ≥ 0.50 | (c) | `W:Tenacious_Bond` |
| Vigorous Swap (warframe mod) | A +1.65 after a weapon swap | (c) | `W:Vigorous_Swap` |
| Reinforced Bond (companion mod) | FR +0.60 while the companion has more than 1200 maximum shields or overshields | (c) `shield_level`; timing stat (§4.3) | `W:Reinforced_Bond` (fetched 2026-11-23) lines 12-22 |
| Hunter Synergy (Beast Claws set mod) | companion crit chance +0.30 × the primary's total CC | companion AI damage: out of scope (overview §1.3); listed because `02` names it | `W:Hunter_Synergy` (fetched) lines 11-35 |
| Tek Collateral (set mod) | CD_rel +1.00 inside the Marked Zone | (c) | `W:Universal_Weapon_Bonuses` |
| Biting Frost (Frost augment) | CC_rel +2.00 and CD_rel +2.00 against targets frozen by 10 Cold stacks; all weapon types; not Str-scaled; not on targets with overguard or a status cap, which cannot be frozen | (u) with the (a) sub-condition `target_frozen` | `W:Biting_Frost` rev 2729803 ("additive to similar mods such as Point Strike and Vital Sense") |
| Empowered Quiver (Ivara augment) | CD_rel +1.00 × Str; `str_read` `snapshot` | (u) | `W:Empowered_Quiver` rev 2837996 ("Bonus values are snapshot at cast time") |
| Cyte-09 passive | CC_rel up to +3.00 on weak-point hits | (u) | `W:Cyte-09/Abilities/Passive` rev 2703834 (+1 % per weak-point kill; "additive to similar mods such as Point Strike") |
| Provoked (warframe mod) | A +1.10, only while the player is in bleedout; secondary only, the one weapon usable there | (u), off in every T-02 mode until the user switches it on | `W:Provoked` rev 2749237 ("while in bleedout"); `W:Universal_Weapon_Bonuses` rev 2835622 |
| True Master's Font Damage Blessing | F +0.25 | (u) | `W:Universal_Weapon_Bonuses` |
| Crucible Overflow (Alchemy) | E[combined] +1.00 | (u) | idem |
| Unairu Initiative (Perita Rebellion) | +1.00 Impact per order on weapons, scaled like an element (total base; `01`) | (u) | idem |
| Vazarin Initiative (Perita Rebellion) | SC_rel +0.25 per order | (u) | idem |
| Harmony heavy-attack kill | SD +0.30, 30 s | (u) | idem |
| Ash passive; Lavos passive; Saryn passive | SD +0.50 (Slash only); +1.00 × Duration; +0.25 | – | idem |
| Decrees (Duviri, Descendia; Shattering Frost, Cloak and Dagger, Critical Frost, Salted Wound, Wyrmling's Aid), Iceblade of Narin blessing | mode-specific; only Shattering Frost is catalogued (§2.1); the others are out of scope | – | `W:Extra_Hit`, `W:Universal_Weapon_Bonuses` |
| Hunter set bonus | +0.25 companion damage per piece vs Slash-affected | companion only (out of scope) | `W:Hunter_Set` |
| Arcane Rapport (warframe arcane) | A +3.00 for 5 s, additive with the companion weapon's own damage mods | (c) on Blast damage from an ability; **robotic companion weapons only**, never the player's weapons; not on clones of Duplex Bond | `W:Arcane_Rapport` rev 2838897 |
| Lohk Canticle (tome mod) | FR +0.30 for allies, 15 s | (c) `on_kill` with the tome; timing stat (§4.3) | `W:Lohk_Canticle` rev 2792474; duration `M:Mods` |
| Magus Aggress (operator arcane) | CD_rel +3.00 on the next 4 attacks, 20 s cooldown; additive with mods | (u); melee of `Class` Heavy Blade or Hammer; not exalted weapons, Ghoulsaw (`Assault Saw`) or heavy scythes | `W:Magus_Aggress` rev 2813200 ("additive to mods such as Organ Shatter"; "Works on Hammers despite specifying Heavy Blades") |
| Zid-An Uskos (Tektolyst artifact) | E[HEA] +0.024 per operator or Tauron Strike kill, cap +2.50 (105 kills), lasts for the mission; non-combining; `dot_scaling` yes (Decision, UNVERIFIED: as other elemental bonuses) | (u) user count; secondaries, exalted ones included | `W:Zid-An_Uskos` rev 2807852 ("does NOT combine with other elements"); duration `M:Arcane` ("for duration of mission"); `09` §8 |
| Zid-An Haras (Tektolyst artifact) | ammo efficiency ΣAE +0.48 for 30 s after a Tauron Strike; with Void Fuel 0.88, cut to the cap 0.75 (`06` E-6.7) | (u); all warframe weapons | `W:Zid-An_Haras` rev 2821081 ("additive to other sources of Ammo Efficiency"); duration `M:Arcane` |
| Zid-An Asheir (Tektolyst artifact) | status chance +0.06 per enemy hit with Tauron Strike, cap +3.00, 30 s; form UNVERIFIED: relative or absolute, and hit or kill as the trigger (IGT-28, OQ-460; default SC_rel, on hit) | (u) user count; all warframe weapons | `W:Zid-An_Asheir` rev 2762345; `M:Arcane` |

### 5.12 Weapon passives and Incarnon perks owned here

#### Weapon passives

A weapon passive is an ordinary effect record (§4.2) with a T-02 class, and the user sees and overrides it as field BP-28 of `10`
§2.2. How the tables are read:

- **Class** is that of §4.1; `–` is unconditional (§4.2). Passives follow T-02 as overview §6.2 defines it, so a class (c) passive takes
  the user's stack count `m_e` and uptime `u_e`, by default the maximum. The exceptions (overview §6.2 (i) and (iv)) are written out in
  their rows: Dread, Coda Bassocyst, Acceltra, Akarius, Reconifex, Tatsu, and the shared buff of Evensong, Cantare and Harmony.
- **Timing stats** (FR, AS, RL, Mag, AE, infinite ammo, wind-up) follow §4.3 and `06` §5.9: a random or external trigger enters as
  `u_e` times the maximum under `simulated`, with u_e = 1 by default. In a passive that has both kinds of bonus, only the others are
  driven by E-4.8 and E-4.9.
- **Level** is the evidence level of `10` §3.2 for the value. "bucket `guess`" means that no source names the bucket and the default rule
  of §3.2 or the additive bucket of the stat was taken: UNVERIFIED, OQ-470.
- **Trigger ids** that §4.1 does not name: `on_heavy` (a heavy attack, not a heavy slam), `on_heavy_hit`, `on_heavy_kill`, `on_slam_hit`
  (one event per enemy hit by a slam), `on_combo_tier` (the combo multiplier rises, `07` §6.9), `on_headshot_kill`, `on_hit_count(k)`,
  and, outside the schedule and therefore class (c), `on_block`, `on_mercy_kill`, `on_recall_hit`, `on_active_reload`, `while_sprinting`
  and hits of an alternate fire that the evaluated schedule does not fire.
- **`stack_timer`** is `shared_lose_all` where the page gives a duration and no expiry rule (Decision, UNVERIFIED).
- **Consumed charges.** Where a charge is spent by the next attack (Arca Titron, Dorrclave, the shield weapons, Ack & Brunt, Vinquibus),
  every qualifying attack uses `m_e`; the consumption between attacks is not modelled (Decision, UNVERIFIED).

- **Buffs for all weapons.** The buffs of Evensong, Cantare, Harmony and Afentis reach every weapon of the player, not only the weapon that
  makes them: `weapon_class_scope` = primary, secondary, melee and archgun ("to all allies within Affinity Range"; Afentis: "both
  primary, secondary, melee, and atmospheric Archguns"). Each stat acts only where the weapon has it (MS and RL not on melee). While the
  weapon itself is evaluated, its row holds as class (c). While another weapon is evaluated, the app cannot know that the buff is there,
  so it is an entry of the scenario's buff list, class (u) of §4.1: off until the user adds it, then the same values in every T-02 mode
  with the user's `u_e` (Decision). Jade's Ensemble is the loadout statement SI-04 for every weapon.

**Ranged weapons**

| Weapon | Attack filter | Trigger | Class | Duration, stacks | Bucket and value | Level | Source |
|---|---|---|---|---|---|---|---|
| Dread | "Uncharged Shot", "Charged Shot"; not the Incarnon form, which neither uses nor changes the counter | consecutive hits, `hit_unit` `pellet` (multishot and punch-through hits count) | (b), counted by the schedule under `all_max` and `simulated`, off under `none`; the user may fix ×1, ×2 or ×3 | no more than 5 s between shots; reset by a longer pause or by a shot of which every arrow misses | G: ×2 from the third consecutive hit, ×3 after 90 (the rule below) | `stated` | `W:Dread` §Notes rev 2825429; AC-08; IGT-64 is a check; TV-04-73 |
| Dual Toxocyst, Frenzy | all attacks (headshots of the Incarnon form start it too; that form takes no infinite ammo, `06` E-6.7) | `on_headshot`; heads only, not other weak points | (b) | 3 s, `refresh` | ΠM_fr ×2.5 ("+150 %", multiplicative); infinite ammo; E[TOX] +1.00, combining, position 9 (sub 6) of `01` §4.10.1, `dot_scaling` true (UNVERIFIED) | `stated`; the position `guess` (`01` OQ-104) | `W:Dual_Toxocyst` §Characteristics, §Notes rev 2838710; `W:Dual_Toxocyst_Incarnon_Genesis` rev 2839231; TV-04-74 |
| Athodai, Athodai Prime, Overdrive | started by the primary fire; while it is on, the alternate fire is disabled | `on_weak_point_kill` | (c) | 8 s, Prime 12 s; `no_refresh_while_active` | FR +1.00 (additive); infinite ammo | `stated` | `W:Athodai` §Notes rev 2822615; `W:Athodai_Prime` §Notes rev 2822616 |
| Akmagnus Prime, Magnus Prime, Chamber Cascade | all attacks | `on_hit` (`pellet`) and each damage tick of a status, chance 0.04 each | (b) | 4 s, `refresh` | infinite ammo. The uptime that fits λ hits and ticks per second is `1 − 0.96^(4λ)` (0.558 at 5 per second, 0.962 at 20); the user may type it as u_e | `stated` | `W:Akmagnus_Prime` §Characteristics rev 2820967; `W:Magnus_Prime` §Characteristics rev 2822772 |
| Perigale, Perigale Prime, Gale Force | all attacks | 4 headshots in one burst, or `on_headshot_kill` | (b) (the kill is external) | 4 s, `refresh` | infinite ammo | `stated` | `W:Perigale` §Characteristics rev 2820980; `W:Perigale_Prime` §Characteristics rev 2820981 |
| Knell, Knell Prime, Death Knell | all attacks | `on_weak_point_hit`, `hit_unit` `pellet` ("can generate max stacks instantly from a single shot") | (b) | 2 s, 3 stacks, `shared_lose_one` | CD_abs +0.50 and SC_abs +0.20 per stack (`02` §4.3, §4.6); infinite ammo | `stated` | `W:Knell` §Notes rev 2820977; `W:Knell_Prime` §Notes rev 2820979; AC-87 |
| Arca Scisco, Target Analysis | all attacks | `on_hit`, `hit_unit` `shot` | (b) | 2 s, 5 stacks, `shared_lose_one` | CC_abs +0.04 and SC_abs +0.04 per stack | `stated` | `W:Arca_Scisco` §Notes rev 2799759 ("added after mods") |
| Pyrana Prime, second pistol | all attacks | 3 kills, each within 2 s of the last | (c) | 6 s; not refreshed | ΠM_fr ×1.4 (multiplicative); the magazine gains another modded magazine, so Mag ×2 | `stated` | `W:Pyrana_Prime` §Characteristics, §Notes rev 2785521 |
| Buzlok, beacon | "Normal Attack" and the beacon itself | a hit of "Beacon" (alternate fire) | (c), so on by default | 20 s; survives the death of the target | CC_abs +0.50 | `stated` | `W:Buzlok` §Characteristics, §Notes rev 2762113 |
| Daikyu Prime | all attacks | –; gate: weak-point hit | – | – | ΣCC_WP +2.50, additive with Point Strike and Primary Acuity | `stated` | `W:Daikyu_Prime` §Characteristics rev 2825430 |
| Vesper 77 | all attacks | `while_aiming` | (b) | – | CD_rel +0.40, additive with Target Cracker | `stated` | `W:Vesper_77` §Characteristics rev 2827285 |
| AX-52, hip fire | all attacks | not aiming (`aim_state` BP-21, else T-38; `06` §5.9) | (b) | – | AE +0.75, which alone reaches the cap of `06` E-6.7 | `stated` | `W:AX-52` §Characteristics rev 2820929. Its aimed headshots are ΣCC_HS in `02` §4.2 |
| Velox, Velox Prime | all attacks | – | – | – | AE +0.20; +0.40 instead with Protea (gate: equipped warframe) | `stated` | `W:Velox` §Characteristics rev 2781435; `W:Velox_Prime` rev 2818532 |
| Velox, Velox Prime, Zhuge Prime | reload | `on_reload_from_empty` | (b), follows the schedule | that reload | RL +0.50 (Zhuge Prime 3 s → 2 s) | `stated`; bucket `guess` | as above; `W:Zhuge_Prime` §Characteristics, §Notes rev 2825409 |
| Acceltra, Acceltra Prime | reload | `while_sprinting` | (c), **off in every mode until the user switches it on** | – | RL +0.25; +0.50 instead with Gauss (gate: equipped warframe) | `conflict`: the seconds in §Notes do not fit the percentage (OQ-471) | `W:Acceltra` §Characteristics, §Notes rev 2774017; `W:Acceltra_Prime` §Notes rev 2789297 |
| Akarius, Akarius Prime | reload | `while_sprinting` | (c), **off in every mode until the user switches it on** | – | RL +0.50, additive with other reload speed; +1.00 instead with Gauss (gate: equipped warframe) | `conflict` without Gauss (OQ-471); `stated` with Gauss | `W:Akarius` §Characteristics, §Notes rev 2762114; `W:Akarius_Prime` §Notes rev 2789318 |
| Tenet Spirex, Bullseye Reload | reload | `on_headshot`; heads only | (b) | 4 s, 2 stacks, `refresh` | RL +0.25 per stack (2.4 s → 1.9 s → 1.6 s) | `stated`; bucket `guess` | `W:Tenet_Spirex` §Characteristics, §Notes rev 2673826 |
| Nagantaka, Nagantaka Prime | reload | `on_headshot_kill` by a bolt | (c) | the next reload | RL +0.50 | `stated`; bucket `guess` | `W:Nagantaka` introduction, §Characteristics rev 2825411; `W:Nagantaka_Prime` rev 2825412 |
| Reconifex, Active Reload | reload; the extra hit applies to the magazine that follows | `on_active_reload`: the reload button pressed at 22 % to 38 % of the reload | (c), **on under `all_max` only**, off under `simulated` and `none` unless switched on | that magazine | T_rel set to 1 s instead of 5 s (that reload speed does not shorten the 1 s: Decision, UNVERIFIED); Heat extra hit 0.25 (§6.2, BI-03) | `stated` | `W:Reconifex` §Characteristics rev 2826018 |
| Battacor | "Secondary Fire", "Secondary Fire AoE" | `on_kill` with the primary fire or its status effects | (c) | 1 to 3 charges, all spent by one use | G: × the charges, `m_e` = 3 by default (the full gauge of `06` §6.7), 1 under `none`, because the attack cannot fire without a charge (Decision) | `stated` | `W:Battacor` §Notes rev 2814677 ("3 charges does 3x damage") |
| Evensong, Evensong Devotion | all attacks of every weapon of the player ("Buffs for all weapons" above) | `on_kill` | (c) | 30 s, `refresh` | MS +0.35 | `stated`; bucket `guess` | `W:Evensong` §Characteristics, §Notes rev 2835001 |
| Cantare, Cantare Chorale | reload of every weapon of the player (as Evensong) | `on_recall_hit` | (c) | 30 s, `refresh` | RL +0.20 | `stated`; bucket `guess` | `W:Cantare` §Characteristics, §Notes rev 2797776 |
| Evensong, Cantare, Harmony together, Jade's Ensemble | all attacks of every weapon of the player (as Evensong) | loadout statement SI-04 | (c), **off in every mode until the user states it** | 60 s | replaces the single buffs: MS +0.70, RL +0.60, SD +0.60, all three on whichever weapon is evaluated | `stated`; buckets `guess` | the same pages; `W:Harmony` §Characteristics rev 2789911 |
| Afentis, Afentis Prime, Ballistari Might | all attacks of every weapon of the player (as Evensong) | `in_zone` (the thrown spear) | (c) | 10 s in the field; 40 s after a kill in it | RL +0.50, FR +0.20 (melee: AS +0.20) | `stated`; bucket `guess` | `W:Afentis` §Characteristics rev 2837262; `W:Afentis_Prime` rev 2837263 |
| Coda Bassocyst | all attacks; "Alt-Fire" takes no multishot (`02` §4.1) | `on_mercy_kill` | (c), **off in every mode until the user switches it on** | 20 s, `refresh` | A +1.00 and MS +1.00, additive with mods | `stated` | `W:Coda_Bassocyst` §Characteristics rev 2837462 |
| Enkaus, ink-stained targets | "Primary" | the target is hit by "Alt-Fire" or touches the puddle that it leaves (8 m, 10 s); with Follie (gate: equipped warframe, SI-06) also her Inkblot, without any use of the alternate fire | (c) | 20 s on the target; Inkblot of her abilities 10 s | infinite ammo (the 0.33 rounds that each hit gives back add nothing to that) | `stated` | `W:Enkaus` §Characteristics rev 2813154; `W:Follie/Abilities/Passive` rev 2768755 |
| Enkaus, execution | "Primary" and its extra hits | `target_health_below(0.35)` on an ink-stained target (the row above, Inkblot included) | (a), `layered` pass only | – | no bucket: the target dies at once, which shortens the time to kill (`08`); not bosses, Thrax and Kuva Larvlings | `stated` | idem |
| Vadarya Prime, second zoom | all attacks | `while_aiming` in the second zoom | (b) | – | CD_rel +0.50. The weapon data have no `Zoom` field, so this is a hand record. Shots in the first zoom do not build the sniper combo but use it | `stated`; bucket `guess` | `W:Vadarya_Prime` §Characteristics rev 2827759; AC-84 |
| Weapon zoom levels | all attacks | `while_aiming` | (b) | – | the zoom level's crit chance, crit damage or headshot bonus; zoom level selectable (default highest under `all_max`) | `stated` | D-406; weapon data `Zoom`; for example `W:Perigale` §Characteristics rev 2820980 ("additive to Vital Sense") |
| Gotva Prime | all attacks | `on_status(any)`, chance 0.15 per hit that applies ≥ 1 status; several statuses in one hit do not raise the chance | (b) | `consume_on = next_shot`; a miss does not use it up | the next hit's CC is **set** to 3.00 (ignores every other crit-chance modifier; Vigilante can still raise the tier) | `stated` (15 % confirmed by DE) | `W:Gotva_Prime` §Characteristics rev 2805118 |
| Sagek Prime | all attacks | `on_crit`, chance 0.06 | (b) | `consume_on = next_shot`; the chance persists through misses | the next shot's SC is **set** to 5.00 (5 procs; ignores every other status-chance modifier; Encumber triggers once) | `stated` | `W:Sagek_Prime` §Characteristics rev 2790964 |

**Dread's counter.** With h⁻ = the hits counted before the shot is fired, all pellets of that shot take the factor

- 1 for h⁻ < 2, 2 for 2 ≤ h⁻ < 90, 3 for h⁻ ≥ 90,

because "all subsequent shots" get it: with one arrow per shot that is ×2 from the third consecutive hit and ×3 from the 91st. That the pellets of one
shot do not raise each other's factor is a Decision (UNVERIFIED). The counter starts at 0 in every window, and only direct hits count. EV:
`E[factor] = 1 + P(h⁻ ≥ 2) + P(h⁻ ≥ 90)` over the pellet counts of the earlier shots. As a member of G the factor multiplies the
adding CO term and the DoT seed ("total damage"), like the sniper combo it is modelled on (Decision, UNVERIFIED).

**Ranged weapons, bonus with the signature warframe.** All rows are gated on the equipped warframe (SI-06, the prime version included) and are off
in every mode while no frame is set. Those of Velox, Acceltra, Akarius and Enkaus (Follie's Inkblot) stand in their rows above.

| Weapon, warframe | Attack filter | Trigger | Class | Duration, stacks | Bucket and value | Level | Source |
|---|---|---|---|---|---|---|---|
| Alternox, Alternox Prime; Gyre | all attacks | – | – | – | MS +0.20, additive with multishot mods | `stated` | `W:Alternox` §Characteristics rev 2791901; `W:Alternox_Prime` rev 2817423 |
| Knell, Knell Prime; Harrow | all attacks | – | – | – | Mag+ 1 | `stated`; bucket `guess` | `W:Knell` §Notes rev 2820977; `W:Knell_Prime` §Notes rev 2820979 |
| Phantasma, Phantasma Prime; Revenant | all attacks | – | – | – | Mag+ 4 (11 → 15) | `stated`; bucket `guess` | `W:Phantasma` §Notes rev 2791922; `W:Signature_Weapon` rev 2837291 |
| Hystrix, Hystrix Prime; Khora | all attacks | `on_headshot`, chance 0.08 | (b) | at once | instant reload. `06` has no rule for a random refill, so it changes nothing yet and is flagged; without it the mean number of headshots until a real reload is n, with it `((1 − p)^(−n) − 1)/p` (n = 16: 35.0) | `stated`; the model is open | `W:Hystrix` §Characteristics rev 2807654; `W:Hystrix_Prime` rev 2789320 |
| Tenora, Tenora Prime; Octavia | alternate fire | `on_headshot_kill`, chance 0.20 | (c) | at once | the magazine is refilled; as for Hystrix, no effect until `06` has a rule | `stated`; the model is open | `W:Tenora` §Notes rev 2791908; `W:Tenora_Prime` rev 2791909 |
| Pandero, Pandero Prime; Octavia | alternate fire starts it | `on_headshot_kill` | (c) | not stated | RL +0.20 | `stated`; bucket `guess` | `W:Pandero` §Notes rev 2796638; `W:Pandero_Prime` §Notes rev 2784085 |

Apart from these, `W:Signature_Weapon` (rev 2837291) lists no ranged bonus that changes the damage or timing of its own weapon: the rest is ammo reserve, projectile
speed, punch through, the switch time of Fulmin, or an effect on abilities, on healing or on the melee combo (Rauta with Kullervo).

**Melee weapons**

| Weapon | Attack filter | Trigger | Class | Duration, stacks | Bucket and value | Level | Source |
|---|---|---|---|---|---|---|---|
| Lesion, Frenzy | all attacks | `on_status(any)` | (b) | 6 s, one stack, `no_refresh_while_active` | attack speed ×1.15, the multiplying term as_k of `07` E-7.2 and not a member of ΣAS; E[TOX] +1.00, combining, position 9 (sub 6) of `01` §4.10.1, `dot_scaling` true (both UNVERIFIED, as for Dual Toxocyst); SC_abs +0.25 | `stated` | `W:Lesion` §Notes rev 2805596; AC-104 |
| Sibear | all attacks | `on_heavy`; a heavy slam does not count | (b) | 4 s, `refresh` (not stated) | SC_abs +0.50 | `stated` | `W:Sibear` §Notes rev 2825760 (`30 % × (1 + 60 %) + 50 %`) |
| Dorrclave, Rising Vendetta | all attacks | 10 kills or assists | (c) | the next 10 attacks that strike an enemy | SC_abs +1.00; follow-through +0.5 (several targets only, `07`) | `stated` | `W:Dorrclave` §Characteristics rev 2812872 ("after mods") |
| Ekhein, Heavy Insight | all attacks | `on_heavy_hit` | (b) | 8 s, `refresh` (not stated) | A +0.80; AS +0.20 | `stated`; the page does not state the buckets: `guess` | `W:Ekhein` §Characteristics rev 2789898 |
| Galariak Prime | all attacks | `status_count` over a closed list: Impact, Puncture, Slash, Heat, Cold, Electricity, Toxin, Radiation, Gas, Magnetic, Viral, Corrosive, Void, Tau. Bind, Marrow and Rend do not count (stated). Blast is not on the list and does not count (flagged, `02` OQ-245) | (a) | – | CC_abs +0.10 per type on the target (`02` §4.2); the count differs from the n of the CO family | `stated`; Blast `guess` | `W:Galariak_Prime` §Characteristics rev 2837247; AC-146 |
| Wrath, Gravitic Slash | all attacks | `on_slam_hit` | (b) | 10 s, 10 stacks, `refresh` | CC_rel +0.15 per stack, additive with True Steel | `stated` | `W:Wrath` §Characteristics rev 2824341 |
| Pride, Coronal Ejection | all attacks | `on_slam_hit` | (b) | 10 s, 10 stacks, `refresh` | SC_rel +0.15 per stack, additive with Melee Prowess | `stated` | `W:Pride` §Characteristics rev 2822841 |
| Dual Viciss | all attacks | `on_status(GAS)`, `hit_unit` `instance`: one stack per hit and enemy, however many Gas procs it makes | (b) | 10 s, 5 stacks, `refresh`, `shared_lose_all` | AS +0.07 per stack, additive with Fury | `stated` | `W:Dual_Viciss` §Characteristics, §Notes rev 2797493 |
| Amanata, Amanata's Rolls | all attacks | a die of six faces at the start and after every 30 hits, `on_hit_count(30)` | (b) | until the next roll; one face at a time | face 1: CC_abs +0.40; 2: SC_abs +0.30; 3: A_sd +0.30; 4: range only; 5: AS +0.20; 6: all of them. `all_max`: face 6. `simulated`: CC_abs, SC_abs and A_sd follow the die: each alone with probability 1/6, all three together with 1/6, none with 1/3. AS follows the rule for timing stats instead: a constant `u_e` × 0.20, by default u_e = 1 and so +0.20, whatever the die shows; u_e = 1/3 is the mean share of the time that the die gives | `stated`; "Final" is not explained and is read as "after mods", as on Knell: buckets `guess`. For status damage that is the same as joining A_sd | `W:Amanata` §Characteristics rev 2789907 |
| Coda Motovore | all attacks | the build | – | – | each Impact, Puncture and Slash mod value ×6 in `sum_phys` (`01`; the Impact of an Adversary bonus is base damage and is not raised). By the largest modded physical type (`02` D-207; Slash without mods): Impact AS +0.40, Puncture +1.5 m range, Slash SC_rel +1.00 | `stated`; that the +1.00 adds to status mods and the +0.40 to speed mods is `guess` (`02` OQ-242) | `W:Coda_Motovore` §Characteristics, §Notes rev 2829514 |
| Venato Prime | all attacks | `on_status(s)`, chance 1.00, for every s but Radiation, Bind, Marrow and Rend | (b) | – | one Tau proc per status applied (`02`, `03`). A Tau proc made this way starts no further one (Decision, UNVERIFIED); Melee Influence does not spread it | `stated`; the four excluded types `known_bug` (intended: they count) | `W:Venato_Prime` §Characteristics, §Notes, §Bugs rev 2837416; AC-146 |
| Slaytra | all attacks | – | – | – | `status_dur_type[SLA]` +1.00, additive with SD | `stated` | `W:Slaytra` §Characteristics rev 2804697 |
| War, War Prime | all attacks | –; gate: the target is not ragdolled | – | – | forced Impact proc on every hit. The weapon data already list it on "Normal Attack" and "Slam Attack" (`ForcedProcs`), so it is not added a second time there; the page's condition is the gate. "Heavy Slam Attack" lists only Lifted: there the passive adds the forced Impact proc | `stated` | `W:War` §Characteristics rev 2786360; `W:War_Prime` rev 2836790; `Module:Weapons/data/melee` rev 2839255 |
| Cobra & Crane, Cobra & Crane Prime; Sigma & Octantis; Silva & Aegis, Silva & Aegis Prime | the next attack | `on_block` | (c) | 4 stacks, spent by the next attack | CC_rel +0.15 and SC_rel +0.15 per stack, additive with True Steel and Melee Prowess | `stated` | `W:Cobra_&_Crane` rev 2677800, `W:Cobra_&_Crane_Prime` rev 2779541, `W:Sigma_&_Octantis` rev 2808876, `W:Silva_&_Aegis` rev 2826145, `W:Silva_&_Aegis_Prime` rev 2783792, each §Characteristics |
| Ack & Brunt | the next attack | `on_block` of primary elemental damage (Heat, Cold, Electricity or Toxin) | (c); the user names one of these four, and without one it is 0 | 4 stacks, spent by the next attack | E[t] +0.175 per stack (up to +0.70) of the blocked element, additive with elemental mods, combining (position 9, sub 6, UNVERIFIED) | `conflict`: §Notes reads as here, §Characteristics as 17.5 % of the absorbed damage (alternative, OQ-470) | `W:Ack_&_Brunt` §Characteristics, §Notes rev 2817288 |
| Vinquibus (Melee), Vinquibus Precision | melee attacks | headshots with the primary form, 2 stacks each | (c) | 16 stacks; an attack that connects spends 1 | A +2.50 while a stack is left (not per stack) | `stated`; bucket `guess` | `W:Vinquibus` §Characteristics rev 2811587 |
| Vinquibus (Primary), Vinquibus Ferocity | primary attacks | `on_melee_kill`, 4 stacks each | (c) | 16 stacks; a shot spends 1 | "+100 % ammo efficiency", read as infinite ammo and not as AE under its cap of 0.75 (Decision, UNVERIFIED) | `stated`; bucket `guess` | idem |
| Tonkkatt | all attacks | `on_combo_tier`, one stack each (`07` §6.9 gives the event) | (b) | 15 s, 30 stacks, `refresh`, `shared_lose_all` | E[HEA] +0.04 per stack (up to +1.20), non-combining; `dot_scaling` true (UNVERIFIED) | `stated` | `W:Tonkkatt` §Characteristics, §Notes rev 2820301 |
| Pennant | all attacks | `on_heavy_kill` | (c) | `4·(M − 1) + 2` s with M of that heavy (`07` §6.9), 46 s at 12×; `independent` timers; the page names no maximum, so `m_e` is 1 by default and the user may raise it (Decision, UNVERIFIED) | AS +0.50 per stack, the stacks additive with each other | `stated`; additive with speed mods: bucket `guess` | `W:Pennant` §Characteristics, §Notes rev 2815686 |
| Tatsu, Tatsu Prime, Soul Swarm | slide attack ("Soul Swarm Projectile", `07` §8.1, §9.7) | `on_kill` | (c), **stored at the start: 5 under `all_max`, 0 under `simulated` and `none`** | 5 charges (9 with Revenant, gate: equipped warframe); 120 s, `refresh`; the first slide spends them all and a single living target gives none back | one projectile per charge | `stated` | `W:Tatsu` §Notes rev 2680005; `W:Tatsu_Prime` §Notes rev 2789292; AUD-ML-19 |
| Harmony, Harmonic Resonance | all attacks of every weapon of the player ("Buffs for all weapons" above) | `on_heavy_kill` | (c) | 30 s | SD +0.30. The DoT detonation of its heavy attacks is `03` §9.7 | `stated`; bucket `guess` | `W:Harmony` §Characteristics, §Notes rev 2789911 |
| Garuda Talons, Garuda Prime Talons, with the mod Blending Talons | all attacks | `target_affected_by(SLA)`, from any source | (a) | – | additional combo count chance p_acc +1.00 at rank 3 (0.25 per rank step; `07`) | `stated` | `W:Blending_Talons` §Stats rev 2784639; `W:Garuda_Talons` §Notes rev 2830154 |
| Corufell Prime | heavy attack | – | – | – | ΣWU +0.50 ("Innate 1.5x Heavy Attack Wind Up Speed"): 1.3 s → 0.867 s | `conflict`: the weapon data give the Prime the same `WindUp` 1.3 as the Corufell; the page value is the default, the alternative is no bonus (OQ-471) | `W:Corufell_Prime` introduction, §Characteristics rev 2832659 (the game's description: "even faster Heavy Attacks"); `Module:Weapons/data/melee` rev 2839255 |
| Fragor, Fragor Prime with the Brokk skin | all attacks | the cosmetic, stated by the user | –; off until stated | – | AS +0.05; combo duration −1 s (flat) | `stated`; bucket `guess` | `W:Fragor_Brokk_Skin` rev 2800223 |
| Scindo, Scindo Prime with the Manticore skin | all attacks | the cosmetic, stated by the user | –; off until stated | – | A +0.15 (additive: `100 × (1 + 1.2 + 0.15) = 235`); attack speed ×0.85, a multiplying term as_k = −0.15 (`0.917 × 1.3 × 0.85 = 1.0133`) | `stated` | `W:Scindo_Manticore_Skin` §Notes rev 2800246 |
| Arca Titron, Slam Capacitor | slam attacks of Arca Titron only (gate `slam`: `07`'s flag `slam`, set on its kinds slam and heavy_slam; heavy_slam membership UNVERIFIED (Decision: included); Slam-typed stance entries, which `07` §7.1 excludes from single-target damage (`07` OQ-710), would use the charges without consuming them) | `on_kill` (kills with the weapon except direct slam kills; DoT kills, slam DoTs included, grant charges) | (c) | max 5 charges; charges never expire, a slam attack consumes them, and stance combo slams use them without consuming; kills are external (CD-11, §4.1), so every slam uses the class (c) stack count m_e (5 under `all_max`, the user value under `simulated`, 0 under `none`); not modelling consumption between slams is a Decision (UNVERIFIED) | A +2.50 per charge (+12.50 at 5); additive to base damage (Pressure Point, Arcane Fury), multiplicative with `M_slam` (Seismic Wave, Nira's set; `W:Arca_Titron` L30); the +2 m range per charge matters only to the multi-target mode (TV-04-48) | `stated` | `W:Arca_Titron` L27-35; `W:Melee` L183 ("base damage instead of Slam Damage"); `01` Table 4.8-A; `07` E-7.32; `W:Arca_Titron` §Unique Trait read again at rev 2823478, unchanged |

**Melee weapons, bonus with the signature warframe** (AC-150). Gate as above: the equipped warframe (SI-06). That of Tatsu stands in its row.

| Weapon, warframe | Attack filter | Trigger | Class | Duration, stacks | Bucket and value | Level | Source |
|---|---|---|---|---|---|---|---|
| Tekko, Tekko Prime; Atlas | all attacks | – | – | – | SC0+ +0.06 (0.10 → 0.16; Prime 0.26 → 0.32) | `stated` | `W:Tekko` §Notes rev 2785101; `W:Tekko_Prime` §Notes rev 2789893 ("base Status Chance") |
| Volnus, Volnus Prime; Gara | radial hits of slams | – | – | – | +1.00 radial slam damage. The bucket is unknown; default ΣSlam (`M_slam`, additive with Seismic Wave), alternative a separate factor 2 in G | `stated`; bucket `guess` | `W:Volnus` §Notes rev 2789899; `W:Volnus_Prime` §Notes rev 2789900 |
| Venato, Venato Prime; Caliban | all attacks | – | – | – | additional combo count chance p_acc +0.50 (`07`) | `stated` | `W:Venato` §Characteristics rev 2789913; `W:Venato_Prime` rev 2837416 |
| Corufell, Corufell Prime; Citrine | heavy attack | – | – | – | ΣWU +0.20: wind-up **speed**, not heavy attack efficiency | `stated` | `W:Corufell` §Notes rev 2813526; `W:Corufell_Prime` §Notes rev 2832659; `W:Signature_Weapon` rev 2837291; they win over the gallery of `W:Melee_Combo` |
| Dual Keres, Dual Keres Prime; Khora | heavy attack | – | – | – | heavy attack efficiency +0.20 | `stated` | `W:Dual_Keres` rev 2677801; `W:Dual_Keres_Prime` rev 2610137 |

The bonus of Dorrclave with Dagath is healing only.

**Passives held by another section.** Each is entered once, there:

| Weapon | Passive | Section |
|---|---|---|
| Cedo, Cedo Prime | +0.60 per status | §2.1 |
| Tenet Plinx, alternate fire | × magazine | §3.2; `06` §6.4 |
| Javlok, throw explosion | × (1 + 0.20 × rounds) | §3.2; `06` §6.4 |
| Dual Coda Torxica | spores: factor 1.50, twice on DoT | §3.2 |
| Glory | Judgments: vulnerability +0.50 | §5.7 |
| Rain & Shine | Sunshower: finisher damage +1.50 with 3 enemies near | §7.2 |
| Cestra, Incarnon form | crit chance that rises with uninterrupted fire | a perk row, entered once under "Incarnon perks" below (ticket SPEC-04h) |
| Synapse, Coda Synapse, Kuva Chakkhurr; Epitaph and Epitaph Prime with Sevagoth | headshot bonus | `02` §4.5 |
| AX-52, aimed headshots | +4.00 crit chance | `02` §4.2 |
| Bubonico, Coda Bubonico, explosion of the alternate fire | +9 s status duration | `03` OQ-318 |
| Purgator 1 | a Gas cloud where an enemy was killed | none: it needs a kill and does nothing to a single target |

**Passives that make an extra damage event** (NF-1). This table holds the trigger; the event itself, its size and its rolls belong to `06` §9.2.

| Weapon | Trigger | Class | Event | Level | Source |
|---|---|---|---|---|---|
| Basmu | `on_reload_from_empty` (the battery is emptied), player on the ground | (b), follows the schedule | 3 pulses of True damage; RL +0.15 is enough to lose the third | `stated` | `W:Basmu` §Characteristics, §Notes rev 2826423 |
| Shedu | the battery is emptied | (b), follows the schedule | one pulse of Impact damage with a status effect | `stated` | `W:Shedu` §Characteristics rev 2827089 |
| Quatz | `on_reload_from_empty` | (b), follows the schedule | Electricity shockwave with a forced proc | `stated` | `W:Quatz` §Characteristics rev 2795343 |
| Aksondol | `on_reload` | (b), follows the schedule | one Cold proc per round spent, within 1 m per round of the player (T-27); it feeds the Cold crit bonus | `stated` | `W:Aksondol` §Characteristics rev 2823693 |
| Mausolon, primary fire | `target_affected_by(Lifted)` | (a) | up to 13 more instances of the direct hit; how many is `situational` | `stated` | `W:Mausolon` §Characteristics rev 2817559 |

The lightning strikes of Vadarya Prime (AC-84), the flame puddle of Cortege, the orb bolts of Grimoire and the full-magazine charge of Angstrum
and Prisma Angstrum have no condition of their own that this section would hold: `06` §9.2 and EC-06-44.

#### Incarnon perks

| Item | Bucket and value | Class | Source |
|---|---|---|---|
| CO-type Incarnon perks, Cedo | C (§2.1) | (a) | §2.1 |
| Kunai Incarnon Swift Conclusion | C +2.00 below 50 % health; flat X = 70 (Kunai) / 80 (Mk1-Kunai) | (a) | `W:Kunai_Incarnon_Genesis` |
| Phenmor and Laetum Devouring Attrition | G, 0.50 chance of ×21 on non-crit instances | (b) | `W:Phenmor` |
| Laetum Overwhelming Attrition | A +4.00 per stack, max 3 stacks (+12.00), duration 10 s, `stack_timer` `shared_lose_one` ("When the buff times out, one stack is lost and the buff duration resets"); additive to base damage (Hornet Strike); applies to every later instance of the weapon whatever its own crit and status rolls; the triggering instance does not use its own new stack (CD-04); EV: E-4.9 `shared_lose_one` chain with g = 1 (TV-04-47); under `all_max` +12.00 on every instance, as the inspiration's `base_uncrit_unstatus` (D-410) | (b) `on_plain_hit`, `hit_unit` `pellet`; Xata's Whisper extra hits trigger it, because they cannot crit and their Void proc does not count (`W:Extra_Hit` L159); extra hits with a forced proc (Toxic Lash) deliver a proc and do not | `W:Laetum` L147-150; `W:Extra_Hit` L159; `01` Table 4.8-A, EC-01-60 |
| Phenmor Spiteful Defilement | `sum_cd_abs` +1.00 vs targets with fewer than 3 distinct statuses (n < 3, n as for CO, `03` E-3.12); register D-067 (amended 2026-11-24) and `02` §4.3 put it in ΣCD_abs, so `02`, `04` and `08` agree (OQ-406 closed) | (a) | `W:Phenmor` ("a +1x flat bonus to critical damage, calculated after percentage modifiers, similarly to Tenacious Bond"; counts distinct types) |
| Phenmor Lingering Judgement | `sum_hs_mult` +0.50 for 8 s after 2 headshots within 2 s | (b) | `W:Phenmor` |
| Braton Incarnon multishot-pellet damage; Torid Plentiful Mayhem | G (§3.2) | (b) | §3.2 |
| Torid Incarnon last-shot multishot | MS +3 on the last shot of a magazine | (b) | `F:weapon` §16 |
| Prelude of Might-type perks ("+X base crit damage when CC < 40 %") | `cd_base_add`, `02` | (a) | `F:mods` §9 |
| Dread Incarnon Hitman's Opportunity | flat X = +70 (charged shot and Incarnon form); C +1.00 below 50 % health (§2.1); on the multiplying Incarnon form (row 36) the term multiplies B_ref, not B' (E-4.3 `cond_flat_excluded`; Decision, UNVERIFIED, OQ-442) | –; (a) | `W:Dread_Incarnon_Genesis` (fetched 2026-11-23) lines 46-52 |
| Strun Incarnon Blazing Barrel | `MS0+` +0.05 per stack, 5 stacks ("adds 0.25 pellets to the base Multishot of both forms when fully stacked") | (b) `on_fire`, `max_stacks` 5, `reset_on = (on_reload, 1)` | `W:Strun_Incarnon_Genesis` lines 61-72; `02` MS0+ |

### 5.13 Values other documents delegate to this catalogue

| Item (requesting document) | Value, bucket | Class, gate | Source |
|---|---|---|---|
| Paracesis innate Sentient bonus (`01` §4.12) | F +0.07 / 0.13 / 0.20 / 0.27 / 0.33 / 0.40 / 0.47 / 0.53 / 0.60 / 0.60 at weapon ranks 31-40, vs Sentient only; additive with Roar and the Sacrificial set | – (rank input) | `W:Paracesis` lines 15-40 |
| Sacrificial Steel and Sacrificial Pressure, Sentient part (`01` §4.12) | F vs Sentient per the mods' rank tables (Pressure rank 5: +0.75 alone; the set column ×1.25); the pages' "×1.xx" columns do not follow `1 + v` and stay UNVERIFIED (OQ-415) | – | `W:Sacrificial_Pressure`, `W:Sacrificial_Steel`, `W:Sacrificial_Set` ("Increases the effects of both mods by 25%") |
| Summoner's Wrath aura (`01` §4.12) | F +0.75 for companion and summon damage only ("additive to Faction Damage Bonuses"); in this engine only companion robotic weapons (UNVERIFIED, `01` OQ-114) | – | `W:Summoner's_Wrath` lines 12-29 |
| Conditional Incarnon flat perks (`01` lines 73, 229) | X with a per-perk attack filter (normal form, Incarnon form, charged shot) and a condition class: unconditional perks `–`; "+X while Overshields" (c) `while_overshields`; Lex Prime "+80 for 8 s on Shield Break" (c) `on_shield_break`; Dread Hitman's Opportunity +70 (§5.12) | per perk | perk tables (`F:mods` §9, `DS:wiki` §3); tier choice `09` |
| Shattering Impact (`05` §9.4) | `rank + 1` base-armor points (6 at rank 5) per melee hit whose quantized Impact is > 0 (proc not required); gate: melee hits; not Archons or Commandeered Primes | – | `W:Shattering_Impact` lines 2-35 |
| Amalgam Argonak Metal Auger (`05` §9.4) | 6 base-armor points per dagger damage instance, status ticks of dagger procs included; additive with Shattering Impact | – | `W:Amalgam_Argonak_Metal_Auger` lines 9-35 |
| Polarize (`05` E-5.10) | 400 × Str shield then armor points per pulse (`05` P_pts) | (u) | `W:Armor` L438-440 via `05`; `W:Polarize` (fetched) line 23 ("Shields must be completely drained … before a new Polarize cast can deplete armor") |
| Sharpened Claws (`05` §9.6) | armor strip +1.20 (rank 3) of total armor, additive with Corrosive Projection, once per target; gate: not Kuva Liches | (u) companion | `W:Sharpened_Claws` lines 12-30 |
| Hydroid passive (`03` corr_strip c₁, `05` E-5.12) | scenario flag `armor_hydroid`: first Corrosive stack strips 0.50 instead of 0.26 | (u) | `05` E-5.12; flag proposed in `05` OQ-523 |
| Archon Continuity, Archon Vitality (`03` EC-03-60, `02` D-204) | add Corrosive (Toxin abilities) or extra Heat procs to **ability** procs and exalted-weapon instances only; never to ordinary weapon instances | – | `W:Archon_Continuity`, `W:Archon_Vitality`; `02` D-204 |
| Strun Incarnon stack condition (`02` line 155) | §5.12 | (b) | §5.12 |
| Gotva Prime `crit_after_status`, Sagek Prime passive (`02` line 1007) | §5.12 | (b) | §5.12 |

### 5.14 Strength sources

What `derive` (T-33) adds up in E-4.10. Values are at maximum rank and additive with each other.

`scope` says which abilities a source reaches:

- `all`: every ability of the wearer;
- `ability_4`: the ability in the 4th slot only, also an infused Helminth ability in that slot, and its augments;
- `next_cast`: one cast, then used up (§4.4);
- `frame(X)`: every ability, but the source exists only on frame X.

**Mods**

| Mod | Strength | `scope` | Class, condition | Source |
|---|---|---|---|---|
| Intensify | +0.30 | `all` | – | `M:Mods` |
| Flawed Intensify | +0.12 (rank 3) | `all` | – | `M:Mods` |
| Umbral Intensify | +0.44; +0.55 with two and +0.77 with three Umbral mods (×1.25, ×1.75; §9) | `all` | – (set count, `09`) | `W:Umbral_Intensify` rev 2792489 |
| Archon Intensify | +0.30 | `all` | – | `W:Archon_Intensify` rev 2838313 |
| Archon Intensify, second line | +0.30 for 10 s, the same at every rank; not refreshed while it runs | `all` | (c) after an ability restores health | idem |
| Transient Fortitude | +0.55 (Ability Duration −0.275) | `all` | – | `M:Mods` |
| Blind Rage | +0.99 | `all` | – | `M:Mods` |
| Overextended | −0.60 | `all` | – | `M:Mods` |
| Augur Secrets | +0.24 | `all` | – | `M:Mods` |
| Power Drift; Amar's Hatred | +0.15 each | `all` | – | `M:Mods` |
| Anchored Glide; Controlled Slide; Warrior's Rest | +0.15 each | `frame(Zephyr)`; `frame(Nezha)`; `frame(Excalibur Umbra)` | – | `M:Mods` |
| Precision Intensify | +0.90 | `ability_4` | – | `W:Precision_Intensify` §Notes rev 2812990 ("not limited to only a Warframe's original 4th ability") |
| Energy Conversion | +0.50 | `next_cast` | (c) after an energy orb | `W:Energy_Conversion` rev 2758652 |
| Power Drain (Parazon) | +0.50 | `next_cast` | (c) after a Mercy Kill | `M:Mods` |
| Velox Conclusion (Velox, Velox Prime) | +0.006 per hit, up to +0.60 | `next_cast` | (c) user stack count | `W:Velox_Conclusion` rev 2803298 |
| Vome Invocation (tomes) | +0.04 per enemy hit, 15 stacks (+0.60), 20 s, all stacks expire together | `all` | (c) tome alternate fire | `W:Vome_Invocation` rev 2792484 |

**Other sources that have no row elsewhere**

| Source | Strength | `scope` | Class, condition | Source |
|---|---|---|---|---|
| Brightbonnet (Nokko; subsumable) | +0.30 × Str of its caster, cap 1.50; subsumed +0.20 × Str, cap 1.00; value and cap double while Invigorated. Reaches allies, the strongest wins; a Brightbonnet does not raise the next one | `all` | (u), 5 s after each pulse (every 3 s) | `W:Brightbonnet` rev 2816143 |
| Provoke (Equinox, Day form) | +0.20 × Str of its caster, cap 0.50; caster and allies in range, the strongest wins | `all` | (u) | `W:Pacify_&_Provoke` rev 2821426 |
| Peaceful Provocation (Equinox augment) | up to +0.15 × Str on top of Provoke, cap 0.30; the cap of 0.50 does not hold with it | `all` | (u), user value (damage dealt in the aura) | `W:Peaceful_Provocation` §Notes rev 2821658 |
| Empower (Helminth) | +0.50 | `next_cast` | (c) | `W:Empower` rev 2778640 ("additive") |
| Ember passive | +0.05 per burning enemy in Affinity Range | `frame(Ember)` | (c) user count of burning enemies; the target counts when it burns | `W:Ember/Abilities/Passive` |
| Protea passive | +1.00 on every 4th cast | `next_cast`, Protea only | (c) | `W:Protea/Abilities/Passive` ("additive") |
| Helminth Invigoration | +2.00 | `all` | (u), input BI-01 of `10` §5.2, off by default | `W:Helminth` §Possible Buffs rev 2836745 |
| Boundless Energy (Zenurik) | multiplies the +0.10 per page of Spectral Pages (§5.10) by 1.40 | – | (u) | `W:Focus/Zenurik` rev 2826715 |

**Sources with a row elsewhere** (value there, scope here)

| Row | Sources | `scope` |
|---|---|---|
| §5.5 | Arcane Crepuscular, Molt Augmented, Arcane Bellicose, Arcane Impetus, Arcane Ice Storm | `all` |
| §5.5 | Molt Vigor, Arcane Power Ramp, Arcane Camisado | `next_cast` |
| §5.6 | Power of the Seven (Jade, in the row Symphony of Mercy) | `all` |
| §5.8 | Growing Power, Power Donation (own −0.30, allies +0.30) | `all` |
| §5.9 | Crimson shard, Ability Strength | `all` |
| §5.10 | Sling Strength, Overwhelming Power, Hardened Wellspring, Spectral Pages | `all` |
| §3.1, E-4.10 | Parasitic Link: the only source that multiplies | `all` |

**Detection** (data pipeline; `10` §5.1). A mod is an additive Strength source when `UpgradeTypes` contains
`AVATAR_ABILITY_STRENGTH`, its `Type` is `Warframe`, `Tome` or the name of the frame, and `Conclave` is not true. Of the 18
records with the tag (`M:Mods`) 14 remain; Archwing and Necramech mods and the Conclave-only Final Act drop out. The rule
finds the mod, not its scope, condition or stack count: those come from the tables above. Energy Conversion, Growing Power,
Power Donation, Power Drain, Velox Conclusion, Warrior's Rest and other augments have no such tag and need their row.

---

## 6. Extra hits (E-14) and Melee Duplicate

### 6.1 Sources

The extra-hit fraction is the overview's `extra_hit_frac` p_xh; `p_xh,e` is the value of source e. The applicability
columns copy the `W:Extra_Hit` §Sources table (columns "Applies to Primary and Secondary Weapons?", "… Incarnon
Forms?", "… Melee Weapons?", "… Archguns?"); they are the effect's `weapon_class_scope` gate (§4.2) in E-4.13: an
attack outside the scope never receives the extra hit.

| Source | p_xh,e (listed, max rank) | Type, proc | Multipliers of p_xh,e | Primary / secondary | Incarnon forms | Melee | Archguns | Other limits | Source |
|---|---|---|---|---|---|---|---|---|---|
| Xata's Whisper (Xaku; also subsumed) | 0.26 × Str | VOI, rolled with the weapon's modded status chance | – | yes | yes | yes | yes | – | `W:Extra_Hit` table; `W:Xata's_Whisper` |
| Toxic Lash (Saryn) | 0.30 × Str | TOX, forced | ×2 for melee weapons | yes | yes | yes | yes | – | idem; `W:Toxic_Lash` |
| Resupply (Cyte-09) | 0.25 × Str | chosen element, forced | ×2 for sniper rifles, Neutralizer included | yes | no | n/a | no | not battery weapons; slot `magazine_element` | idem; `W:Resupply` |
| Silken Stride (Oraxia) | 0.40 × Str | TOX, forced | ×2 while wall latching | yes | no | n/a | no | slot `magazine_element` | idem; `W:Silken_Stride` |
| Demonium rune (Uriel passive) | 0.30 × Str | HEA, forced | – | yes | no | no | no | slot `magazine_element`; caster `self` or `ally` | idem; `W:Uriel/Abilities/Passive` |
| Gastroparesis (augment) | 0.15 per enemy consumed, at most 0.75 (5 enemies) | GAS, forced | – | yes | no | no | no | – | idem; `W:Gastroparesis` |
| Sangodae (Narin passive) | 0.50 | COL, forced | – | yes | no | no | no | also her abilities (out of scope); caster `self` or `ally`, no Strength | idem; `W:Narin/Abilities/Passive` |
| Reconifex Active Reload | 0.25 | HEA, forced | – | Reconifex only | – | – | – | slot `magazine_element`; needs its BP-28 row on | `W:Extra_Hit` §Weapon Effects; `W:Reconifex` |
| Primary Debilitate | 0 (no damage) | one component of the re-applied combined status, forced | – | primaries | – | – | – | – | idem (§6.5) |
| Melee Duplicate | special (§6.4) | full copy | – | – | – | melee | – | – | idem |

"n/a" (Resupply, Silken Stride on melee) is the wiki's entry; the engine treats it as "no". Exalted weapons are not a
column of the wiki table, though "Weapons (including Exalted Weapons) can trigger Extra Hits" (`W:Extra_Hit`
introduction, rev 2819537): Xata's Whisper and Toxic Lash apply to them as "all equipped weapons" (Decision), and
Neutralizer takes Resupply (below); every other pair of an exalted weapon and a source does not apply (UNVERIFIED).
Strength is the caster's (§4.4). In value mode `manual`, T-15 and T-16 enter final values of p_xh (Toxic Lash's ×2 for
melee is applied by the engine, overview T-16).

**The slot `magazine_element`** (input BI-03 of `10` §5.2; AC-46). Four sources load the magazine with an element, and
the game keeps one of them at a time. At most **one** entry is active, and its extra hit is the only one of the four:

| Entry | Active when | Beats | Level, source |
|---|---|---|---|
| Silken Stride | chosen in BI-03 | the other three | `stated`: "The buff will override the elemental damage bonus of Cyte-09's Resupply, and the Heat damage bonus of the Reconifex and Uriel's Demonium" (`W:Silken_Stride` rev 2834384) |
| Resupply | chosen in BI-03 | Demonium, if applied later | `stated`: the element "can be overridden by the Heat damage bonus from Uriel's Demonium, and vise versa" (`W:Resupply` rev 2823131; the same on `W:Uriel/Abilities/Passive` rev 2823475) |
| Demonium rune | chosen in BI-03 | Resupply, if applied later | as above |
| Reconifex Active Reload | its passive row BP-28 is on **and** BI-03 is `none` | nothing | against Silken Stride `stated`; against Resupply and Demonium `guess` (UNVERIFIED, OQ-465) |

- "The latest applied wins" holds between Resupply and Demonium only. The user picks the one that is active. "Reload
  clears the effect" of Resupply; if a Demonium buff is still running then, its Heat "will be reapplied" (both pages). The
  engine does not play this change out: with both in use the user picks the entry that is up for most of the window.
- The slot holds the element only. Demonium's fire rate (§5.6) is an effect of its own, which Incarnon forms get too.
- Reconifex against Demonium: the runes "will cause the Reconifex's innate Heat bonus to be removed when the buff expires"
  (`W:Reconifex` §Notes, rev 2826018). That fits one shared slot but does not say what happens while the rune is up.
- **Independent of the slot**, each with its own extra hit beside it: Xata's Whisper, Toxic Lash and Gastroparesis. No page
  names them in an override. Sangodae is also "elemental Magazine ammo" (`W:Narin/Abilities/Passive` rev 2821345), but no
  page says that it shares the slot or that it is overridden, so it stays separate (UNVERIFIED, OQ-465, IGT-27).

**Resupply** (AC-133; part of BI-03, no toggle of its own; `W:Resupply` rev 2823131).

- Element: Heat, Cold, Electricity, Toxin, Blast, Radiation, Gas, Magnetic, Viral or Corrosive; the user must choose one.
  The game's "randomized" setting is not modelled.
- Value: mode `auto` gives 0.25 × Str_e, mode `manual` the number the user types as final (as T-13 to T-17, overview
  §6.1). In both modes the engine applies the ×2 afterwards, on sniper rifles and on Neutralizer, which "is a sniper rifle,
  and thus receives the doubled damage bonus".
- Reach: primaries, secondaries and Neutralizer. Nothing on arch-guns, on battery weapons (kitguns with Pax Charge
  included) and on Incarnon forms (`W:Extra_Hit` table).
- A squadmate who picks up a pack gets the value of the Cyte-09 who dropped it, so `caster = ally` is allowed.
- A normal reload clears the buff; a new cast reloads the weapon and grants it again. The buff counts for the whole window
  (class (u), u_e = 1); lost time is the user's u_e.
- One exception is not modelled: a weapon that has fired at least one round and "already has one of Resupply's elemental
  bonuses can gain an additional bonus by looting" a pack. BI-03 has one element (OQ-469).

**Who carries the buff** (AC-138). Sangodae and Demonium allow `caster = ally`, because squadmates can pick the runes up.
Sangodae has no Strength and a fixed 15 s ("Ability Duration does not extend it"). Demonium takes the Strength and
Duration of the Uriel who made the rune; if he replaced the ability Demonium through the Helminth, the rune stays at
0.30 and 10 s (`W:Uriel/Abilities/Passive` rev 2823475: `caster = fixed`). Toxic Lash, Xata's Whisper, Silken Stride and
Gastroparesis are `self` only. Gastroparesis is `p_xh = min(0.75, 0.15·N)`, N = enemies in Grendel's stomach, a user count
from 0 to 5 ("15% - 75% of the initial hit's damage", `W:Gastroparesis` §Notes, rev 2824873).

**Toxic Lash on a target with Spores** (AC-53; sub-option "target has Spores" of T-16, off by default). "A Spore-afflicted
enemy will take TWO Extra Hits from Toxic Lash, though the target will receive only one stack of Toxin status"
(`W:Toxic_Lash` §Interactions, rev 2833607). So each parent instance makes N_xh = 2 equal direct extra hits and one forced
Toxin proc (E-4.13, E-4.14; TV-04-69). The option is a statement of the user: Spores count as present for the whole window.

**Coda Bassocyst "Alt-Fire"** takes no extra hit from Toxic Lash, Resupply and Silken Stride; Xata's Whisper does apply
(`W:Coda_Bassocyst` §Known Bugs, rev 2837462). The page excludes every "Elemental Ammo that applies to a single weapon ...
or applies differently to different weapon slots"; by that wording Demonium, Sangodae and Gastroparesis are excluded too
(`inferred`, UNVERIFIED). The primary fire follows the table.

### 6.2 Damage

```text
E-4.13  Extra hit of source e on a parent instance (refines E-14; W:Extra_Hit §Damage Calculation)
  H_w   = Σ_t W_t(k)                         parent weapon side (E-12): q_t, Y with its CO term, (1 + F), G, Part, c_k
  XH_e  = H_w · p_xh,e · (1 + F) · (Part if e = Xata's Whisper, else 1)
  N_xh,e = 1 extra hit per parent instance; 2 equal ones for Toxic Lash on a target with Spores (T-16, §6.1)
  each is one damage instance of type e_xh; enemy side E-12 with that single type (Xata: Void type modifier, armor
          applies)
  order : right after the parent (03 §7.1 P4a, which owns the order); its enemy side reads
             xh_sees_parent_procs = false : σ_S, the state before any proc of the parent's shot
             xh_sees_parent_procs = true  : σ_S plus the procs of its own parent instance, for this read only
  stealth: H_w already contains the stealth c_k of the parent (E-12)
  gate: the parent attack is inside the source's weapon_class_scope (§6.1)
```

Rules (`W:Extra_Hit` §Interactions, §Notes, §Bugs; `F:addmul` §13; `F:buffs` §1.3-§1.4):

- Which parent instances trigger. Overview E-14 (as amended from OQ-412): one extra hit per pellet of a parent direct
  **or radial** instance on the target, and one per merged beam tick (CD-10, Decision). The game sources: `W:Toxic_Lash` §Tips: "Weapon mods and features that cause additional hits will create
  additional instances of Toxic Lash Damage. This includes the radial damage of slam attacks, explode on death mods
  such as Acid Shells, and mods like Concealed Explosives and Nightwatch Napalm … especially useful for Arca Titron,
  Tenet Exec, (Kuva) Sobek, and (Kuva) Ogris", and `W:Extra_Hit` §Interactions: "Most non-standard weapon hits will
  trigger an Extra Hit … The damage calculation will use the damage dealt by the non-standard hit as the Weapon Hit
  Damage". So radial instances on the target (rocket and grenade explosions, slam radial damage) and the hits of
  Acid Shells, Concealed Explosives and Nightwatch Napalm do trigger, each with its own damage as H_w. DoT ticks never trigger. Bursting Mass's
  absorbed damage and Pathocyst's maggots never trigger (`W:Extra_Hit`).
- No extra hit if the parent kills the target (`layered` pass only).
- **Order** (AC-47). `xh_sees_parent_procs` (§4.2) is true for **Sangodae** only: "The Extra Hit lands after the
  triggering hit's own status effects, so a Viral status inflicted by that projectile already increases it"
  (`W:Narin/Abilities/Passive` rev 2821345; level `stated`). It sees neither its own Cold proc nor the procs of other
  pellets of the shot. `W:Extra_Hit` is silent on the order, so for every other source the flag is false (`guess`,
  UNVERIFIED, OQ-468, IGT-21). The entry `extra_hit_order` of T-44 switches all sources: Sangodae only (default), every
  extra hit, or none. It matters while stacks build up (TV-04-70).
- Extra hits give no melee or sniper combo; they do not change the parent's composition or proc weights; their
  kills count for the weapon; they **do** count as hits for on-hit triggers (Secondary Enervate, Double Tap), so
  `on_hit` events of §4.1 include extra hits, counted in each effect's `hit_unit` (§4.1).
- Xata's Whisper is the only extra hit without the forced 1× weak-point multiplier; `W:Sonar` claims extra hits
  receive Sonar again (contradiction; engine follows `W:Extra_Hit`, OQ-412). Xata's Whisper cannot crit by itself
  (the crit is inside H_w; listed as a bug).
- Toxic Lash and Xata's Whisper are reduced by ability-damage reduction (Ancient Disruptor auras): enemy-side, out of
  scope for the default enemy (`05`).
- Toxic Lash grants no Incarnon charge; for Torid and Angstrum no extra hit grants charge (`06` Incarnon uptime).
- Xata's Whisper is also triggered by Blast detonations (bug, only Xata). MC creates one extra hit per detonation
  from the weapon-side detonation damage `H_det` of `03` (which already holds faction twice):

  ```text
  E-4.13a  XH_det = H_det · p_xh,Xata · (1 + F) · (1 + E_all)
           E_all  = Σ of every elemental mod bonus on the weapon, combined into a secondary element or not
                    (non-mod elemental additions: UNVERIFIED, Decision: excluded)
  ```

  Source: `W:Xata's_Whisper` §Tips (rev 2816242): a 100-damage gun with Thermite Rounds, Rime Rounds, Stormbringer and
  Primed Bane: detonation `0.3 × 100 × (1 + 0.55)^2 = 72.075`, then Xata's Whisper deals
  `0.26 × 72.075 × (1 + 0.55) × (1 + 0.6 + 0.6 + 0.9) = 90.04` ("the Faction Damage Bonus is applied yet again, and
  the Elemental Damage Bonus is applied even though Blast detonations don't scale off Elemental Damage Bonuses").
  The factor is the weapon's whole elemental bonus (3.1 here, Electricity included), not the bonus of the mods that
  form Blast (TV-04-19). Faction thus applies three times. EV omits it unless a Blast detonation rate is available
  from `03` (D-071).

```text
E-4.14  Status and DoT of an extra hit
  Xata's Whisper: VOI proc with probability SC of the parent pellet (no forced proc)
  forced sources: one proc of e_xh per extra hit (Toxic Lash with Spores: one proc for the pair, seeded by one XH_e)
  DoT of that proc: the proc of 03 §9.8, which is the single definition (this line only restates it):
     seed S_p = XH_e · (1 + A_sd + A_sd,e)
     R_p  = (1 + E^dot_e) · (1 + F) · V_sd,p               03 E-3.4 for type e
            E^dot_e = elem_dot_sum[e] (01 E-1.15): the elemental sources of e on the weapon whose dot_scaling is true
                      (03 §9.3), combined into a secondary element or not; buffing-field elements and Sentient
                      Incision are excluded, and an already-combined bonus (Nourish Viral) is not a Toxin bonus
                      (W:Extra_Hit §Notes)
            V_sd,p  = status-damage vulnerability live when the proc is created, snapshotted (Burning Hate,
                      Pageflight, custom vuln_status_damage; 03 §9.4; Burning Hate row of §5.3 here)
     tick of a single proc at τ = S_p · K_e · R_p · M_tick(τ), times M_OG,p when it lands on overguard (03 §9.4, 05);
            no "+1" and no floor of 1 (a = 0 in 03 E-3.5; OQ-413)
     HEA (Demonium, Resupply, Reconifex): the proc joins or ignites the Heat episode, and the Heat inherit rule
            overrides its tick-level elemental and faction factors (03 §10.1, §10.3; 03 OQ-332)
  tick count (03 E-3.1), SD_p = SD + SD_e of the parent weapon:
            Toxin, and a Heat proc alone in its episode: N = floor(6·(1 + SD_p) + ε)
            Electricity and Gas (Resupply, Gastroparesis): N = ceil(6·(1 + SD_p) − ε), flagged (03 §7.3; entry
            tick_count of T-44)
            SD already contains Saryn's passive +0.25 when Saryn is the frame (§5.11, D-037; it applies to every
            status of the build, Toxic Lash procs and the weapon's own procs alike), so the passive is never added a
            second time here
```

Faction therefore applies twice on the extra hit and three times on its DoT (`W:Extra_Hit` §Notes, "triple-dip").
Worked check (`W:Extra_Hit` §Notes): 100 base, Infected Clip +0.90, Toxic Lash 0.30 → `XH = 100 × 1.9 × 0.3 = 57`,
tick `57 × 1.9 × 0.5 = 54.15` (TV-04-11). Burning Hate covers these procs like any other ("Status Damage from all
sources", §5.3): a Toxic Lash proc created after a Hate hit ticks for `54.15 × 2.2 = 119.13` (TV-04-11). Overview
E-14's tick line and `08` E-8.11 ("the E-14 tick") restate this value; where a restatement omits V_sd,p or M_tick(τ),
`03` §9.8 governs.

### 6.3 Expected value

EV per parent pellet in scope (§6.1), of a direct or radial instance on the target or a merged beam tick (§6.2):
`E[XH_e] = E[H_w] · p_xh,e · (1 + F)` (· E[Part] factor for Xata), times N_xh,e; the extra hit's enemy side
uses the target-state expectations of overview section 4.2 at the parent's time. Forced-proc extra hits add `1` proc
of `e_xh` per parent pellet to `λ_(e_xh)`; Xata adds `SC` Void procs per pellet.

- Toxic Lash with Spores: direct damage `2·E[XH_TOX]`, forced Toxin procs still `1` per parent pellet, seeded by one
  `XH_TOX` (TV-04-69). Each of the two hits counts as a hit unit (§4.1; Decision, UNVERIFIED, OQ-466).
- Sources with `xh_sees_parent_procs = true`: every debuff function f(n_s) in the extra hit's enemy side is averaged over
  the stacks before the shot plus the parent's own procs of s, `Σ_x P(X_s = x)·E[f(min(cap_s, n_s + x))]`, X_s = forced and
  rolled procs of s from the parent instance alone (`02`). Crit and status of one instance are independent (CD-03), so
  this mean multiplies E[XH_e] (TV-04-70).

### 6.4 Melee Duplicate

```text
E-4.15  Melee Duplicate (melee arcane; W:Melee_Duplicate, W:Extra_Hit §Weapon Effects)
  trigger : a parent melee instance with crit tier k = 1 (base, yellow); chance p_dup = 0.25 + 0.15·rank (1.00 at rank 5)
  effect  : one new direct instance of the same attack, an instance of the parent's shot placed right after the
            parent and its extra hits (03 §7.1 P4a, which owns the order; 07 8.4):
            same B', A, composition, G, Part; own crit roll (E-6: may be k = 0, 1, 2 …), own status roll (E-8, E-9),
            the weapon's forced procs repeat (not Seeking Talons'); C counts the procs of the parent and of its extra
            hits (CO rule, §2.3 rule 4, E-4.2); every debuff (Viral, Magnetic, armor strips, Heat, Cold crit damage
            and Frozen, Puncture, Tau) is read from σ_S, the target state before any proc of the parent's shot
            (03 §7.1, CD-04); its own procs count for later instances and apply in P4b with the shot's procs;
            faction applies once (it is a full hit, not E-14); it is not an extra hit of E-14
  scope   : melee hits including heavy attacks and slams (the wiki's bug note about slam instances implies slams
            trigger it); Exodia Contagion direct hit and explosion (not the embed DoT); not if the parent kills
  no recursion: a duplicate does not trigger Melee Duplicate (Decision, UNVERIFIED, OQ-419)
  bug path: with Toxic Lash or Xata's Whisper active (slot order below), the trigger creates no melee copy but one
            more extra hit of that ability, placed right after the extra hit it copies. It repeats the copied extra
            hit: the same value XH_e (E-4.13, from the parent's H_w, which holds the parent's tier-1 crit), the same
            type e_xh and the same status rule (E-4.14: one more forced proc of e_xh; Xata's Whisper: its own Void
            roll with the parent pellet's SC); it is an extra hit for every other rule (on-hit units, no combo)
            (Decision, UNVERIFIED, OQ-419)
  EV      : instances per parent = 1 + p_dup · P(k = 1), P(k = 1) from E-6 (02); on the bug path: melee copies 0,
            extra hits of that ability per parent N_xh,e + p_dup · P(k = 1), N_xh,e of E-4.13 (2 for Toxic Lash with
            Spores, else 1); procs those of 1 + p_dup · P(k = 1) extra hits (E-4.14: forced, or SC each for Xata's
            Whisper), because the Spores pair has one proc and the copy one more; the duplicated extra hit has the
            expected value p_dup · P(k = 1) · XH_e(k = 1), the extra hit of a tier-1 parent
            (not p_dup · P(k = 1) · E[XH_e])
```

Tier-1-only triggering is also implied by the page's optimal-crit formula `CC = (3·CM − 4)/(2·CM − 2)`, which holds
only if orange and red crits do not trigger (`F:melee` §7 derivation).

Bug (game behaviour, implemented): with Toxic Lash or Xata's Whisper active, a tier-1 crit duplicates the **extra
hit** of the ability in the earlier ability slot instead of the melee hit, and no duplicate of the melee hit occurs
(`W:Melee_Duplicate` §Bugs, rev 2823238: "will duplicate the extra damage instance coming from these abilities rather than
the original melee hit"; `W:Extra_Hit` §Bugs, rev 2819537: "a critical hit creates two Xata's Whisper or Toxic Lash
instances but no Duplicate"). The engine takes the slot order from a scenario input (default: the extra-hit ability
listed first in the user's buff list; OQ-419). Neither page gives the duplicate's damage or proc; "two ... instances"
is read as two equal instances of the ability, so the duplicate repeats the copied extra hit's value and status rule
(E-4.15 bug path; Decision, UNVERIFIED, OQ-419; TV-04-28; `08` TV-08-28 uses the same value). With Spores on the target
(§6.1) the copy repeats the one hit of the pair that carries the proc, so it adds one extra hit and one proc, not two
(Decision, UNVERIFIED, OQ-466; TV-04-69).

**No general ban on recursion (AC-143; holds for all of §6).** Hotfix 45.0.3 "Removed the ability for all Status Chance
effects to trigger recursively". Hotfix 45.0.4 "Reverted the Status Chance Recursion change from Hotfix 45.0.3, as it had
unintended side effects on Abilities and Enhancements, like Saryn's Toxic Lash and Melee Influence"
(`W:Update_45:_Tau` rev 2839353). The rule of 45.0.3 is not in the game and must not be implemented: no rule of this section
changes. The older restriction on Blast, which 45.0.3 names as already in force, stays.

### 6.5 Primary Debilitate

When a combined status with 10 live stacks is applied again by the weapon, a 0-damage extra hit forces one proc of
one of its two components, at most once per damage instance (`W:Primary_Debilitate` §Notes, rev 2832163; trigger rule:
`02` E-2.17b). Each component has probability 1/2: UNVERIFIED, no game source gives the odds, only the inspiration does the
same (JS L10621-10639; `02` OQ-232). Because the proc comes from an extra hit, its Slash (from Rend), Heat, Toxin and
Electricity DoTs triple-dip faction (`W:Primary_Debilitate` §Notes; `W:Extra_Hit` §Weapon Effects, without Slash). `02`
E-2.17b does not yet have Bind and Rend among its triggers, although the page says that the arcane works on them (finding
R3-QA-10 of `round3-open-questions-00-03.md`, ticket SPEC-11a); until it does, no Slash comes from this rule. The seed
of such a proc is not defined by the wiki (a 0-damage extra hit cannot be its seed); `03` owns the tick. Register row
D-073 now says "three times" (adopted from OQ-414); the seed stays UNVERIFIED (`03` OQ-313).

### 6.6 Melee Afflictions

`03` hands this arcane's trigger and seed to this document (EC-03-59); the added stacks then behave as ordinary
procs of `03`.

```text
E-4.20  Melee Afflictions (melee arcane, rank r; W:Melee_Afflictions §Effect, §Damage Calculation, §Trigger)
  trigger  : a melee instance of the equipped weapon inflicts Knockdown, Ragdoll or Lifted on a target that carries
             at least one status, and the target's state allows it (page table: never on Overguard; on a Cold-frozen
             target only Ragdoll; otherwise all three); class (b) on_status(KND | ragdoll | LIF)
  effect   : for every status type s present on the target, add N = r + 1 (6 at rank 5) stacks of s
             (caps, timers and replacement per 03; non-damaging statuses add only stacks)
  seed     : MBD_p   = B'_src · (1 + A_src) · (1 + F_src) · (1 + A_sd,src) · c_k,p · Part_p   per live proc p of s
                       (the proc's source weapon terms; faction once, "the double dip is not counted")
             avg_s   = Σ_(p of s) MBD_p / (number of live procs of s)
             H_aff   = (Σ_(s ∈ {SLA, HEA, TOX, ELE, GAS} present) avg_s) · (1 + F_melee)
  new DoT  : tick_s  = H_aff · K_s · (1 + F_melee) · (1 + A_sd,melee + A_sd,melee,s) · (1 + E^dot_melee,s)
             E^dot only for TOX and ELE; HEA takes the melee weapon's elemental and faction bonus only if the melee
             weapon was the first Heat source (Heat inherit, 03); BLA: the new stacks use H_aff as their H (0.3·H, 03)
  EV       : λ_aff = rate of triggering melee instances (07 forced KND/LIF procs, ragdolling heavies) × P(target has
             ≥ 1 status); per trigger, expected new stacks of s = N·P(n_s ≥ 1); avg_s from the expected proc seeds of
             this weapon's own procs (single source in the default scenario)
```

Sources: `W:Melee_Afflictions` (cached) §Damage Calculation steps 1-4 (Proc MBD "Weapon Base Damage × (1 + Weapon
Base Damage Bonus) × (1 + Weapon Faction Damage Bonus) × (1 + Weapon Status Damage Bonus) × (Additional
Multipliers)", additional multipliers = "modded critical multiplier on Critical Hit and multipliers on Enemy Body
Parts"; Affliction hit "× (1 + Melee Faction Bonuses)"; tick "× Status Effect Multiplier × (1 + Melee Faction Damage
Bonus) × (1 + Melee Status Damage Bonus) × (1 + Elemental on Melee of Status Effect (where applicable))", "Only Toxin
and Electricity statuses can benefit from Elemental Damage Bonuses"), §Trigger table. Whether `B'_src·(1 + A_src)`
includes the CO term and the `G` members of the source hit is not stated (Decision: the CO term and `G` are not
included, following the page's formula literally; UNVERIFIED, OQ-441). The page carries an UpdateMe banner. In the
default single-source scenario faction therefore applies three times to an added tick (seed, Affliction hit, tick).
TV-04-26.

### 6.7 Damage echoes

An **echo** returns part of the damage that the target has already taken to the same target, as a new damage instance at a
later time (AC-54). It is a stage of its own, after the enemy side (E-12) of the instances it repeats. It is not an extra
hit (E-14 starts from the weapon side of one hit) and not a vulnerability (a multiplier cannot skip armor and overguard).
Takedown is the only echo with an equation.

```text
E-4.29  Damage echo of Takedown (Brysko; input BI-05 of 10 §5.2, off by default; W:Takedown rev 2834351)
  p_echo      = min(1, 0.50 · Str_e)                    Str_e of E-4.10, caster = self
  pulses      : t_m = m · 1 s, m = 1, 2, ...            (field cast at t = 0: Decision)
  D_echo,m[ℓ] = u_e · p_echo · (1 − innate_dr[ℓ]) · Σ_{ι : t_{m−1} ≤ τ_ι < t_m} D_ι[ℓ]        ℓ ∈ {SH, HP}
  D_echo,m[OG] = 0
  D_ι[ℓ]      = damage that instance ι dealt to layer ℓ, after its whole enemy side (05 E-5.24), armor included
                (UNVERIFIED, flagged: OQ-467, IGT-26)
  ι           : every damage instance of the player's weapons on the target: direct, radial, extra hit, DoT tick, Heat
                pulse, Blast hit; never an earlier pulse
  type        : True on HP, Shield Drain on SH, one instance per layer
  innate_dr   : 05 §4.5 (0 with T-28 off). D_ι already holds it once (R_ℓ, 05 E-5.20), so it counts twice in an echo on
                the target that was hit (Decision, UNVERIFIED, OQ-467); no other unique DR acts on the pulse (below)
```

- **Stated by the page.** Damage to levitated enemies "is accumulated over 1 second at ... 50% of the original damage
  instance, then pulsed to the original targets"; "capped at 100%, achievable with 200% Ability Strength"; the pulse is
  True or Shield Drain damage "depending on whether the initial target's health or shields were damaged"; it "ignores armor,
  but is still affected by units with innate Damage Reduction"; "Status Effects are not spread"; enemies "with Overguard,
  cannot share or receive damage"; the target itself is included "even when only affecting a single enemy, effectively
  causing Takedown to act as a damage multiplier".
- **What the pulse does not get.** Armor, a status roll or forced proc, and anything on overguard (stated). Also not a second
  time: type modifier, Viral, Magnetic, vulnerability, faction, crit, body part and every weapon-side factor; they are
  already in D_ι. It is no hit of the weapon: it triggers no extra hit, no on-hit or on-status effect and no combo, and it
  is not echoed itself (Decisions, UNVERIFIED, OQ-467).
- **Damage reduction.** The page says that the spread damage "is still affected by units with innate Damage Reduction" and
  makes no exception for the target that was hit, and Hotfix 45.0.3 (next point) took back only armor. So `innate_dr` acts
  on the hit and again on its echo. Everything else acts once, inside D_ι, and not on the pulse: `dr_class`, `status_dr`,
  `part_dr` and the Guardian aura (the other factors of R_ℓ), attenuation per hit and per second (`05` §15.1, §15.2; the
  pulse does not count towards that limit either), M_dps (§15.3) and adaptation (§15.4). In the terms of `05`
  E-5.20 a pulse is a special instance without a class, and no status instance. The page does not say which kinds of
  reduction it means (Decisions, UNVERIFIED, OQ-467).
- **Before or after mitigation.** No page states the stage, so it is flagged. Default: after, the damage as displayed. The
  best hint is the note of Hotfix 45.0.3: "Shared damage is no longer doubly mitigated by enemy armor"
  (`W:Update_45:_Tau` rev 2839353), which reads as once, on the original hit. The alternative takes D_ι before armor.
- **When it applies.** Brysko is the frame ("any damage dealt by Brysko's weapons and abilities"), so there is no ally caster.
  The target can be lifted; one that cannot is the user's reason to leave BI-05 off. The field lasts 10 s × Dur_e; a gap
  between casts is the user's u_e (default 1).

```text
E-4.30  Echo in the evaluators (r_ℓ = u_e · p_echo · (1 − innate_dr[ℓ]); linear in D and without a random draw)
  views       : overguard: 0;  shield: ℓ = SH;  armor and health: ℓ = HP;  D_ι = the instance's damage in that view
  EV, steady  : dps_echo[v] = r_ℓ · dps[v]              so the total is (1 + r_ℓ) · dps[v]
  EV, window  : landed_echo[v](T_end) = r_ℓ · Σ_{ι : τ_ι < floor(T_end + ε)} D_ι[v]      whole seconds only (grid of 08 4.3)
  MC, views   : one accumulator per view; at each t_m the pulse r_ℓ · (accumulator) lands, then the accumulator is 0
  layered     : two accumulators, for the amounts deducted from SH and from HP. At t_m the SH part is deducted from
                shields only, and what exceeds them is lost (Decision); the HP part goes to health as True damage, past
                shields and without the shield gate (05 E-5.15, E-5.25; the rounding, the per-hit cap and the health gates
                of E-5.25 hold for it as for any deduction). No accumulation and no pulse while OG > 0.
  place in the event order: last in P2 of 03 §7.1 (scheduled damage due at t_m). An instance at t_m itself belongs to
                pulse m + 1
  credit      : a pulse is credited to the instances it repeats, in proportion to D_ι; own source line "echo"
```

In a non-depleting view the echo is one constant factor for every build with the same Strength; it moves the views against
each other and the time to kill. TV-04-71.

**Marked for Death** (Helminth) is **one event per cast**: `min(1.50, 0.75·Str)` of the next damage instance, "calculated
after all other bonuses and reductions, except multishot", is dealt around the target, and "the marked target is also dealt
damage from the explosion" (`W:Marked_For_Death` rev 2778646). It is no rate, so it never enters `dps_sustained` or a
time average. It belongs **at most in the burst metric**, as a single added instance; it has no input today and is not computed.

Echoes that go to **other** enemies (Collective Curse, the chains of Uriel's Catenach, Breach Surge sparks, Takedown's
share from other lifted enemies) do nothing for a single target; they belong to the mode with several targets.

---

## 7. Stealth and finishers

### 7.1 Stealth damage bonus on melee hits (T-08)

```text
E-4.16  Stealth (normal melee attacks; overview E-12)
  SDB = 1 + 0.2·min(rank, 30)     weapons with maximum rank 30   (W:Stealth §Stealth Damage Bonus)
  SDB = 1 + 0.15·rank             weapons with maximum rank 40: Paracesis, Kuva and Tenet melee
                                                                 (W:Finisher §Stealth Attack)
  c_k = 1 + SDB + k·(h·CDM − 1)                     non-crit k = 0: 1 + SDB = 8 at maximum rank
  DoT seeded by such a hit inherits c_k (E-13; W:Damage_over_Time §DoT Damage Scaling)
```

- Conditions (class (c) under `simulated`, true under `all_max` only when T-08 is on): unalerted, blinded, Silenced,
  finisher-stunned targets or an invisible player; 3 s cooldown after being revealed (`W:Stealth`). T-08 is the
  switch; when T-08 is off no stealth term exists.
- Ranged weapons: no stealth bonus. Exodia Contagion's projectile is affected (`W:Exodia_Contagion` §Interactions).
- Both forms give 7 (+700 %) at maximum rank; a rank-40 weapon at rank 30 has 5.5. `W:Finisher` §Stealth Attack (rev
  2839243) names the second form for "weapons with a maximum rank of 40 (such as the Paracesis)"; `W:Stealth` (rev 2839214)
  gives only the first.
- The Simulacrum does not apply SDB unless enemy AI is enabled (`W:Finisher` §Stealth Attack).

### 7.2 Finishers (optional mode)

Finishers are not part of the default DPS metric (they need crowd control; `F:melee` §9 recommendation). Toggle T-34
(finisher mode: off / stealth / back / front / universal) selects them. For that mode (`07` owns its schedule and the
class multipliers M_class of `W:Finisher` §All Finishers):

```text
E-4.17  Finisher instance (stealth, back, front, universal)
  W_fin = Σ_t q'_t · Y · (1 + F) · G · (1 + Σ finisher) · M_class · (1 + SDB + k·(h·CDM − 1)) · M_valence
  q'_t  : composition with every elemental E_t and physical P_t bonus halved ("Elemental and Physical damage mods
          only apply half of their bonus before being converted", W:Finisher; UNVERIFIED form), computed by
          E-2 with the halved bonuses and quantized by E-3 on the 1/32 grid (Decision, UNVERIFIED, OQ-437)
  damage type FIN (true; ignores armor); ground finishers deal Finisher damage and do not proc status
  Σ finisher: Finishing Touch 0.60, Covert Lethality 1.00 (additive: "+160 %"), riven Finisher Damage,
              Rain & Shine "Sunshower" 1.50 while 3 or more enemies are within 5 m
  M_valence = 1; alternative 0.5 for weapons with a valence (progenitor) bonus (below)
  crit term: the Stealth page form (Decision); the Finisher page writes (1 + SDB + Critical Multiplier) (OQ-407)
```

- **Sunshower** (`W:Rain_&_Shine` §Characteristics, §Notes rev 2837313): "additive to Finishing Touch"; class (c)
  `needs_second_enemy` with 3 enemies (SI-05), so on under `all_max` and 0 under `simulated` unless the user sets the count.
  It also reaches pseudo-exalted melee weapons, not exalted ones such as Exalted Blade.
- **Valence weapons.** Until 2026-12-29 `W:Finisher` §Bugs said that weapons with a valence bonus deal half the finisher damage
  (Kuva Shildeg: 7,226 instead of 14,455). Revision 2839243 removed the line, "as that bug seems to have been fixed". The
  current page decides, so M_valence is 1; "seems" is no test, so the value is flagged and 0.5 stays as the alternative
  (OQ-407).

Finisher-only vulnerabilities (Lull, Sling Stun, Savage Silence, Radiant Finish) are type-restricted entries of §5.7.
Mercy kills (`residual health + 1`) are executions, out of scope.

---

## 8. Rivens: stat-to-bucket mapping and value formula

### 8.1 Trait to bucket

Rivens are ordinary stat lines of the corresponding mod family and stack in the same bucket (`F:mods` §8.5,
`W:Riven_Mods`, `W:Faction_Damage_Bonus` §Other Sources).

| Trait | Bucket | Notes |
|---|---|---|
| Damage (guns) / Melee Damage | A | negative values possible (OQ-424) |
| Multishot | MS | cannot bring MS below 1 (D-019, `02`); Acuity locks MS |
| Critical Chance | CC_rel | melee: ×2 on heavy attacks (`02`) |
| Critical Chance for Slide Attack | CC_rel on slide attacks | `07` |
| Critical Damage | CD_rel | |
| Status Chance / Status Duration | SC_rel / SD | |
| Heat, Cold, Electricity, Toxin (positive only) | element mods; two elements on one riven: bottom-up order (`01`) | |
| Impact, Puncture, Slash | `sum_phys[t]` | roll only if the weapon has > 25 % of that type ("usually", `09`) |
| Damage to Corpus / Grineer / Infested; splices Orokin, Scaldra, Techrot | F (`+v`; displayed `×(1 + v)`) | Grineer covers Kuva Grineer, Infested covers Infested Deimos (`01` family rule); additivity with Bane: overview OQ-019 |
| Status Damage (splice) | A_sd | |
| Blast, Corrosive, Gas, Magnetic, Radiation, Viral (splices) | E[t] non-combining | |
| Weak Point Damage (splice) | `sum_wp_dmg` | D-011 |
| Weak Point Critical Chance (splice) | CC_rel on weak-point hits | D-010 |
| Finisher Damage | finisher factor | §7.2 |
| Melee Damage on Heavy Attack (splice) | A, gate heavy | |
| Slam Attack Damage (splice) | Slam Damage factor (G) | |
| Fire Rate / Attack Speed | FR (×2 for bows) / AS | `06`, `07` |
| Projectile Speed | ΣPS (§5.1) | `06` E-6.20 (falloff distances), E-6.22 (flight time); negative values possible; hitscan weapons without falloff are unaffected (`W:Damage_Falloff` L29) |
| Magazine, Reload, Ammo Maximum, Ammo Efficiency (splice), Reload While Holstered (splice), Punch Through, Recoil, Zoom, Range, Combo Duration, Initial Combo, Additional Combo Count Chance, Chance to Gain Combo Count, Heavy Attack Efficiency, Heavy Attack Wind Up (splice), Parry Angle (splice) | non-damage stats (`06`, `07`) or none | |

### 8.2 Value formula

```text
E-4.18  Riven trait value (W:Riven_Mods §Attribute Value Formula; F:mods §8.3)
  v = b × 10 × (r + 1) × D × L × W        evaluated left to right in binary32 (each product rounded to f32)
  W = 0.9 + 0.2·u,  u ∈ [0, 1]            (W computed in f32: 0.9f + 0.2f·u)
  D = 1.2                                 (constant since Hotfix 44.1.3, 2026-10-22; dispositions retired; unchanged
                                          in Update 45, W:Riven_Mods rev 2839074)
  r = riven rank 0 … 8
  L (per trait) by layout:   2 positive, 0 negative: +0.99
                             2 positive, 1 negative: +1.2375 each positive, −0.495 the negative
                             3 positive, 0 negative: +0.75
                             3 positive, 1 negative: +0.9375 each positive, −0.75 the negative
  displayed: percentage traits 100·v %; Ammo Efficiency and Chance to Gain Combo Count −100·v %;
             faction traits ×(1 + v)
  splice: the spliced trait keeps the larger u of the two consumed traits (even a negative's), is always positive and
          keeps the riven's layout; its L is taken from the layout like any positive trait (UNVERIFIED, OQ-424)
```

Engine use: riven values in a build are user input as displayed on the card; E-4.18 serves range validation and riven
generation (ranges and legality: `09`). The input conversion depends on how the trait is displayed:

| Trait kind | Card shows | Engine value v |
|---|---|---|
| percentage traits (Damage, Multishot, Critical Chance and Damage, Status, elements, IPS, Fire Rate, Magazine, Reload, Zoom, Projectile Speed, Finisher, Slam, Heavy Attack Efficiency, splices …) | `±x %` (0.1 % steps) | `±x/100` |
| faction traits (Damage to Corpus / Grineer / Infested, splices Orokin / Scaldra / Techrot) | `×y` (for example ×1.53, ×0.85) | `y − 1` (×1.535 → 0.535; ×0.85 → −0.15) |
| Punch Through | `+x m` | x (metres, raw) |
| Range (melee) | `+x m` | x (metres, raw) |
| Combo Duration | `+x s` | x (seconds, raw) |
| Initial Combo | `+x` | x (count, raw) |
| Ammo Efficiency, Chance to Gain Combo Count | `+x %` (the display is `−100·v %` of a negative formula value, E-4.18) | formula value `v = −x/100`; the bucket (ammo efficiency, combo chance) receives the displayed bonus `+x/100` |
| Weapon Recoil | `±x %` | `±x/100` (non-damage) |

The units are those of the range tables of `W:Riven_Mods` (rev 2839074: Punch Through "2.7m — 3.3m", Combo Duration
"8.2s — 10.0s", Initial Combo "24.8 — 30.3", Faction Damage "x1.46 — x1.56", the others in %). TV-04-27. Worked check: Rifle Critical
Chance, 2+1, rank 8: `u = 0 → 2.0046701`, `u = 1 → 2.4501524` (wiki range "200.5 % — 245.0 %"; TV-04-13).

### 8.3 Coefficients b

Ordinary traits (`W:Riven_Mods` §Base Values; `F:mods` §8.4). "–" = cannot roll. Kitgun rivens use the Pistol column
even on primary kitguns; Zaw uses Melee; companion (robotic) rivens use the column of the associated class.

| Trait | Rifle | Shotgun | Pistol / Kitgun | Archgun | Melee / Zaw |
|---|---|---|---|---|---|
| Damage / Melee Damage | 0.0183333 | 0.0183 | 0.0244 | 0.0111 | 0.0183 |
| Critical Chance | 0.016666 | 0.01 | 0.016666 | 0.0111 | 0.02 |
| Critical Damage | 0.013333 | 0.01 | 0.01 | 0.0089 | 0.01 |
| Multishot | 0.01 | 0.0133 | 0.0133 | 0.0067 | – |
| Fire Rate / Attack Speed | 0.00667 | 0.01 | 0.0083 | 0.00667 | 0.0061 |
| Status Chance | 0.01 | 0.01 | 0.01 | 0.0067 | 0.01 |
| Status Duration | 0.01111 | 0.01111 | 0.01111 | 0.01111 | 0.01111 |
| Heat / Cold / Electricity / Toxin | 0.01 | 0.01 | 0.01 | 0.0133 | 0.01 |
| Impact / Slash | 0.02 | 0.02 | 0.02 | 0.02 | 0.02 |
| Puncture | 0.02 | 0.02 | 0.02 | 0.02 | 0.02 |
| Damage vs Corpus / Grineer / Infested | 0.005 | 0.005 | 0.005 | 0.005 | 0.005 |
| Magazine Capacity | 0.005555 | 0.005555 | 0.005555 | 0.0067 | – |
| Reload Speed | 0.005555 | 0.005555 | 0.005555 | 0.0111 | – |
| Ammo Maximum | 0.00555 | 0.01 | 0.01 | 0.0111 | – |
| Projectile Speed | 0.01 | 0.01 | 0.01 | – | – |
| Punch Through (m) | 0.03 | 0.03 | 0.03 | 0.03 | – |
| Weapon Recoil | −0.01 | −0.01 | −0.01 | −0.01 | – |
| Zoom | 0.006666 | 0.004666 | 0.0089 | 0.006666 | – |
| Range (m) | – | – | – | – | 0.02158 |
| Combo Duration (s) | – | – | – | – | 0.09 |
| Initial Combo | – | – | – | – | 0.27224 |
| Additional Combo Count Chance | – | – | – | – | 0.00653 |
| Chance to Gain Combo Count | – | – | – | – | −0.01165 |
| Critical Chance for Slide Attack | – | – | – | – | 0.013334 |
| Finisher Damage | – | – | – | – | 0.0133 |
| Heavy Attack Efficiency | – | – | – | – | 0.00816 |

**Impact, Puncture and Slash** rose with Update 45. The base value is 180 % at rank 8 in every column (`b·10·9` with
b = 0.02), for positive and negative traits. The patch note says "x1.5", which fits every class but arch-guns: they went from
0.01 to 0.02. The riven table of the wiki (`W:Riven_Mods` §Base Values and the range tables, rev 2839074) and the exported data
(WFCD `upgradeEntries`, `v1.1276.74`: 0.02 in every class) agree against it. Ranges at rank 8 by E-4.18, the same in all five
columns (TV-04-58):

| Layout | Positive trait | Negative trait |
|---|---|---|
| 2 positive, 0 negative | 192.5 % to 235.2 % | – |
| 2 positive, 1 negative | 240.6 % to 294.0 % | −96.2 % to −117.6 % |
| 3 positive, 0 negative | 145.8 % to 178.2 % | – |
| 3 positive, 1 negative | 182.2 % to 222.8 % | −145.8 % to −178.2 % |

Spliced traits (always positive): Blast, Corrosive, Gas, Magnetic, Radiation, Viral 0.01 (all classes); Damage vs
Orokin / Scaldra / Techrot 0.005; Status Damage 0.01; Weak Point Damage 0.025 and Weak Point Critical Chance 0.0275
(ranged only); Ammo Efficiency −0.005 (ranged); Reload While Holstered 0.01 (rifle, shotgun, pistol); melee only:
Heavy Attack Wind Up Speed 0.0133, Melee Damage On Heavy Attack 0.0133, Slam Attack Damage 0.0133, Parry Angle 0.009.
Splice recipes are `09`'s (`F:mods` §8.4).

---

## 9. Set bonus effects

Counting (number of different set mods on the warframe, the **active** weapon and the companion since U38.5; a mod on
both the player's weapon and the robotic weapon counts once; rank does not matter) is `09`'s (`F:mods` §7.1;
`W:Set_Mods` rev 2828155). U41 fixed Gladiator, Vigilante, Carnis, Mecha, Nira's, Saxum, Synth and Tek bonuses "not
applying": pre-U41 data may encode broken behaviour.

| Set | Effect by number of pieces N | Bucket | Source |
|---|---|---|---|
| Vigilante | crit tier raise chance `p_vig = 0.05·N` (N = 1 … 6) on critical hits of primary weapons | `tier_raise_chance` (`02`, E-6) | `W:Vigilante_Set`; PE `ExportModSet` |
| Gladiator | melee CC_rel `+0.10·N·M(c)` (N = 1 … 6), at 12× +1.20 per piece; the full combo multiplier counts (E-4.19) | CC_rel, class (b) combo | `W:Gladiator_Set` §Set Bonus rev 2837361 ("by X% per stack of the Melee Combo Counter"; at 12×: 120 % to 720 %) |
| Sacrificial (2 pieces) | both mods' first values ×1.25 with 2 pieces (Steel CC 2.20 → 2.75 (×2 on heavies), Pressure A 1.10 → 1.375). Sentient bonus at rank 10: +0.33 per mod alone, 0.03·(r + 1) at rank r; with both **+0.4125 per mod** (E-4.25), flagged | CC_rel, A; F vs Sentient | `W:Sacrificial_Set` rev 2723222; `W:Sacrificial_Pressure` rev 2792491; PE `modSetValues [0.25, 0.5]` |
| Kinbound (2 pieces, secondaries) | Hornet Strike A 2.20 → 2.75, Gunslinger FR 1.32 → 1.65 with 2 pieces (×1.25). Sentient bonus at rank 10: +0.33 per mod alone, 0.03·(r + 1) at rank r; with both **+0.70 in total** (E-4.25), flagged. Membership: WFCD `modSet` (`…/Sets/Alliance/AllianceSetMod`); the wiki module has no set field on the two mods | A, FR; F vs Sentient (Fornax Drowners included, `01` §4.15) | `W:Kinbound_Set` rev 2828151; `W:Kinbound_Hornet_Strike` rev 2836900; `W:Kinbound_Gunslinger` rev 2836901 |
| Nira's | Slam Damage `+1.50·N` (U39; was 1.00) | Slam factor (G) | `W:Nira's_Set` |
| Mecha | mark every 60 / 45 / 30 / 15 s for 3 / 6 / 9 / 12 s (N = 1 … 4); enables Mecha Empowered (+1.50 vs marked, §3.2); needs a Kubrow or Predasite. The Mecha Empowered aura counts towards N since Update 45, so N = 4 is reachable | class (c): default uptime `duration/interval` (0.05 / 0.133 / 0.30 / 0.80) (UNVERIFIED); nonlinear DoT use per §4.3 (mixture) | `W:Mecha_Set` rev 2832348; `W:Update_45:_Tau` ("Fixed Mecha Empowered not counting toward the Mecha Set Bonus") |
| Tek | Marked Zone radius 3 / 6 / 9 / 12 m, cooldown 60 / 45 / 30 / 15 s; Tek Collateral +1.00 CD inside | CD_rel, class (c): default uptime 0.67 with 4 pieces ("roughly has 10s uptime followed by 5s downtime"); for fewer pieces the page gives only "Duration increases with the number of equipped mods", so the user enters it (default 0.67, UNVERIFIED) | `W:Tek_Set` §Notes rev 2795296 |
| Strain | Strain Infection +0.20 CD per Cyst; Cysts 2 / 4 / 6 / 8 → up to +1.60 (derived, UNVERIFIED) | CD_rel, class (c) | `W:Strain_Set` |
| Synth | reload while holstered | none | `W:Synth_Set` |
| Umbral | ability-side exception: raises Umbral Intensify from +0.44 to +0.55 (2 pieces) and +0.77 (3 pieces) Ability Strength, and so every Strength-scaled weapon value; its health and armor values are warframe stats | Str (§5.14) | `W:Umbral_Set` rev 2813624 |
| Augur, Hunter, Carnis, Jugulus, Saxum | no weapon-damage set effect (Hunter: companion only; the pieces' own stats are ordinary mods) | – | `F:mods` §7.2 |

```text
E-4.19  Gladiator (melee instance with combo multiplier M(c))
  ΣCC_rel += 0.10 · N_glad · M(c)                additive with Blood Rush (0.40·(M(c) − 1), §5.3) and True Steel
E-4.25  Sentient bonus of the Sacrificial and Kinbound mods (faction bucket F against the Sentient group, `01` §4.15)
  one mod of a pair, rank r :  F += 0.03·(r + 1)                                  +0.33 at rank 10
  Sacrificial pair          :  F += 1.25·0.03·(r + 1) per mod                     +0.4125 each, +0.825 together
  Kinbound pair             :  F += 0.70·(r + 1)/11 in total, r = the lower rank  +0.70 together
```

- **Gladiator.** The table of `W:Gladiator_Set` was changed on 2026-12-23, by an unregistered editor without a comment, from
  110 % … 660 % to 120 % … 720 % at 12×; on 2026-12-30 the change still stood. The current page decides (ruling R-F). It
  prints no value for 1×; "10 % per stack" and 120 % at 12× give 0.10·N there (derived, UNVERIFIED). Alternative: the
  table until rev 2723069 (2026-01-16), `0.10·N·(M(c) − 1)`, which gives 0 at 1× (IGT-83). `W:Blood_Rush` states `(M − 1)`
  for Blood Rush, which keeps that form.
- **Sentient bonus of the pairs.** The pages do not say whether the value with both mods is meant per mod or in total.
  Kinbound: the set page says that the bonus rises "to x1.70 when both are equipped together", read as the total;
  alternatives +0.70 per mod (each mod's own table prints ×1.70) and +0.4125 per mod. Its rank column is linear, but for mods
  of different ranks nothing is stated (Decision: the lower rank). Sacrificial: the note says "+41.3%" per mod at maximum rank, the
  table of the same page ×1.65; alternatives +0.65 per mod or in total. Both are flagged and can be overridden (IGT-48,
  TV-04-59).
- **Errors in the sources that a data refresh must not copy** (AC-144). (1) The Update 45 note and
  `W:Damage/Puncture_Damage` list Piercing Caliber, Breach Loader, Bore and Auger Strike with "+180% Impact"; the mods give
  Puncture (`M:Mods`, WFCD, `W:Piercing_Caliber`). (2) WFCD `v1.1276.74` holds garbage damage on Zaw and kitgun parts
  (Balla: Cold 4.45e16): the import asserts ranges. (3) Range Advantage, Eximus Advantage, Combat Reload and Metamorphic Magazine
  are missing in WFCD `Mods.json` but not in the wiki module: a mod that one source lacks is a line of the build report, not a
  deletion. (4) `W:Mecha_Empowered` §Bugs still says that the aura "does not provide a set bonus"; the Update 45 fix is newer.

---

## 10. Custom stats (overview 6.3)

Every custom stat is unconditional (class "–") and enters its bucket exactly once per instance, with the gate shown.

| Key | Bucket, formula position | Gate | Notes |
|---|---|---|---|
| `base` | A | – | negative values allowed (Decision) |
| `base_per_status` | b_co (E-4.1) | – | follows the attack's CO behaviour; 0 when T-02 = `none` |
| `flat_change_dmg` | X (`incarnon_flat`, E-1) | – | excluded from B_co on adding attacks (E-4.3) |
| `abilityCombo` | T-11 value | exalted | `07` |
| `crit_chance` / `flat_crit_chance` | CC_rel / CC_abs (E-5) | – | |
| `mult_crit_chance` | factor `(1 + x)` in M_cc of E-5 (inside the CC_min floor, `02` E-2.4) | – | game source of the form: Deadly Maneuvers (§5.3; "multiplicatively applied after buffs"); overview 6.3 names it (OQ-438) |
| `crit_chance_weakp` | CC_rel | weak-point hits | |
| `crit_mult` / `crit_mult_add` / `crit_mult_mult` | CD_rel / CD_abs / `cd_field_mult` (E-4) | – | |
| `status_chance` / `absolute_status_chance` / `status_chance_mult` | SC_rel / SC_abs / `sc_mult` (E-8) | – | |
| `status_damage` | A_sd | DoT only | |
| `vuln_status_damage` | entry x in the status-damage vulnerability group `V_sd = 1 + Σ v_j` of E-13 (`03` §9.4), additive with Burning Hate and Pageflight, present from t = 0 | DoT only | our own input; that it adds to the two game effects, which are additive with each other (`W:Burning_Hate`), is our choice (UNVERIFIED, `03` OQ-324) |
| `speed`, `multishot`, `magazineSize`, `reloadTime` | FR or AS, MS, magazine, reload | – | |
| `mult_for_head` | `sum_hs_mult` | headshots | |
| `headshot_mult` | `sum_wp_dmg` (D-012) | weak-point hits | |
| `initialCombo` | initial combo count (`07`) | melee | |
| `dmgVulnerability` | `V_mult` entry (E-12, stage `05`) | – | not a weapon-side factor, so it does not double-dip DoT |
| `heatInherit` | Heat DoT elemental bonus of an external first Heat source (D-028, `03`) | Heat DoT | |
| `heatInheritFaction` | faction bonus F_inh of the external first Heat source, the tick-level faction factor `F_tick,p = F_inh` of the Heat procs that inherit from it (`03` §10.3), default 0 | Heat DoT | ours, companion of `heatInherit` (overview §6.3); used only while `heatInherit` is set; "While Faction Damage is inherited, it is only applied once to subsequent procs that inherit it" (`W:Damage/Heat_Damage` L84-86) |
| `heatAdd` | `E[HEA]` non-combining (`01`) | – | |

---

## 11. Worked examples

All arithmetic checked with `python3` (scripts in the session scratchpad, not in the repository). Section 15 holds
the full test vectors; two short examples here show the two forms.

**Adding vs multiplying (`F:addmul` §1.8 example 1, 2).** B' = B_ref = 100, Serration A = 1.65, Galvanized
Aptitude 2 stacks with n = 3 → C = 0.8 × 3 = 2.4. Adding: `100 × 2.65 + 100 × 2.4 = 505`. Multiplying:
`100 × 2.65 × 3.4 = 901`. With Eclipse at Str 1 (G_F = 3): adding `100 × 2.65 × 3 + 240 = 1035` (the CO part is not
tripled); multiplying `901 × 3 = 2703`.

**Incarnon flat on an adding attack (Furis Incarnon, catalogue row 119).** B_ref = 100, X = 28 (B' = 128), Hornet
Strike A = 2.2, Galvanized Shot 3 stacks with n = 3 → C = 3.6: `128 × 3.2 + 100 × 3.6 = 769.6`; a naive
`128 × (1 + 2.2 + 3.6) = 870.4` overstates it by 13.1 %.

---

## 12. Edge cases

Every exception and quirk from the findings files that falls in this document's scope, plus out-of-scope items with
their owner. "Out of scope" rows are listed so that no research item is silently dropped.

| ID | Rule | Source |
|---|---|---|
| EC-04-01 | CO behaviour is per **attack**, not per weapon: Cedo primary fire adding vs alt-fire multiplying; Trumna main radial adding vs alt-fire multiplying; Kunai normal adding vs Incarnon multiplying; Scourge primary fire multiplying vs throw adding; Alternox primary fire multiplying vs alt-fire contact and pulses adding; Exalted Blade family (Exalted Blade, Exalted Prime Blade, Exalted Umbra Blade; measured on Exalted Umbra Blade, OQ-444) light waves adding at 2.0 vs heavy waves multiplying. | `F:addmul` edge 1; catalogue, rows 68, 69, 220, 221, 223 to 226 for Scourge and Alternox; `W:Cedo` |
| EC-04-02 | Adding CO omits A and every G_F member; beam ramp-up is **not** omitted (G). | CO Mechanic §Math |
| EC-04-03 | Incarnon flat X is excluded from the CO base on adding attacks (Atomos, Bronco Prime, Cestra both attacks, Despair, Dual Toxocyst, Furis, Lato Vandal, Lex Prime, Vasto Prime, Zylok Prime, Braton line) and included on multiplying Incarnon attacks (Kunai, Mk1-Kunai, Ballistica Prime: 830 + 3 gives a CO bonus of 833). | catalogue; `W:Braton_Incarnon_Genesis` §Known Bugs |
| EC-04-04 | Bows and charge weapons use a reference value: uncharged (ρ_co 0.5 bows and Kuva Drakgoon, Evensong 0.65, Ballistica 0.25, Ballistica Prime 0.5, Rakta Ballistica 0.25), partially charged (Lanka 0.381, Miter 0.4), or unlabelled (Drakgoon 0.5714); Corvas (atmosphere) respects charge. The charged shots of Daikyu, Opticor and Opticor Vandal take CO on their full charged damage (readings; flagged, alternative 0.5; OQ-446). Partial and quick shots are separate data attacks. | catalogue; §2.7 |
| EC-04-05 | Child projectiles with a row or record use the damage of the parent projectile: Kulstar 2.6667, Sporelacer (secondary) bomblet 6.3333, Zarr 1.6667, Kuva Zarr 3.3333, Mutalist Cernos charged cloud 41.0 (uncharged arrow 205), Kuva Bramma cluster contact 3.8163 (row 202, a reading of February 2022); Phantasma child bombs are the exception (`multiplying`). One without a row takes ratio 1.0 (W6), alternative the parent's base. | §2.8; catalogue; CO Mechanic §Application Behaviors |
| EC-04-06 | Hitscan AoE: CO only on the directly hit target, scaled from the hitscan damage (on the Incarnon radials of the Braton, Burston and Zylok families from the radial's own damage without the flat, rows 11, 14, 148), the radial attack not multiplied by multishot. Beam AoE (Glaxion Vandal) gives CO to every target in the AoE. | catalogue; `F:weapon` §10; §2.9 |
| EC-04-07 | CO does nothing on: Balefire Charger, Stug (incl. Incarnon), Ferrox embedded alt-fire, Azima turret, Sonicor, Scyotid grab, Coda Bassocyst alt, Proboscis Cernos radial and tendrils, Evensong charged radial, Tenet Tetra alt AoE, Vadarya Prime lightning strikes (not its main shot, which adds at 1.0), Zhuge Prime embedded explosion, Akarius Prime detonation, Castanas and Sancti Castanas detonations, Kompressa Prime radial, Latron Incarnon AoE, Grimoire alt-fire, Artemis Bow Concentrated Arrow, Mutalist Quanta orb, Simulor and Synoid Simulor orb launch, the listed throw hit of Ferrox and Tenet Ferrox; flagged: Vondar alternate fire, Scyotid's listed 40-damage hit. | §2.10; rows 232, 235, 237, 241 to 243, 246, 247 |
| EC-04-08 | Archguns get CO only from Secondary Shiver and Shattering Frost (as of U43). | CO Mechanic §Archguns |
| EC-04-09 | Noctua (200, 2500, Wordwarden 200) and Artemis Bow (75 per arrow) CO bases ignore Ability Strength; Artemis Bow gets no CO while Concentrated Arrow is equipped, which holds for that augment's own shots as well (row 242) (and got none at all before U36). | catalogue; CO patch history |
| EC-04-10 | `universal_only` melee projectiles: the disks of Tenet Grigori and Tenet Agendus, the spectral projectiles of Ack & Brunt, Ceramic Dagger, Hate and Okina, Tatsu's souls, Caustacyst's "Corrosive Wave". Melee base sources (Pressure Point, Arcane Fury, an Incarnon form's +100 %) do not apply; universal weapon damage does. Caustacyst's "Corrosive Pool" is the reverse (`melee_only`). | §3.4; the weapon pages named there |
| EC-04-11 | Tenet Detron "Normal Attack": pellets that multishot adds beyond the innate ten are plain Detron pellets (40 damage, 4 % crit at 1.5×, 9 % status) with a CO base of 26; the page's "65 % effective" is 26/40, not a weaker CO term. "Burst Shot" is normal. | §2.4; row 114; `10` BP-18, BP-19; TV-04-35 |
| EC-04-12 | A status counts only for later instances; pellets of one shot and gunblade pellets are sequential for n; sibling pellets do not share debuffs. | §2.3; CD-04 |
| EC-04-13 | Secondary Shiver counts Cold **stacks** (0.45 each, 4.50 at 10), additive with Galvanized Shot; earlier pellets' Cold procs count (OQ-433); Shattering Frost (`W:Decree`: "affected by Cold Status", "same behavior as Secondary Shiver") vs the CO page's "vs Frozen": reading UNVERIFIED. | `W:Secondary_Shiver`; `W:Decree`; OQ-402 |
| EC-04-14 | Stance CO effectiveness per input from 0.25 (Fracturing Wind block) to 2.33 (Mountain's Edge heavy); Exalted Blade 1.22-1.30 on every input; gunblade stances 1.00. | CO Mechanic §Stances; E-4.6 |
| EC-04-15 | CO is in the DoT seed (melee "including proc damage like Slash"); Tysis DoT excludes it; Stinger embedded DoT excludes it; Pox cloud recalculates CO each tick. | §2.13 |
| EC-04-16 | Zhuge Prime direct hit: "real" value 48.4375 "for both the base damage and aptitude damage" because of quantization; consistent with E-4.4 (q_t multiplies the CO term). | catalogue row 86 |
| EC-04-17 | Kulstar row: 75 → 200 is 267 %, the table prints 257 %; absolute values used. | OQ-411 |
| EC-04-18 | Kunai Swift Conclusion is +2.00 (perk page) not +1.00 (source list); it is a CO-type term (additive with Hornet Strike on the normal attack, multiplicative on the Incarnon form, additive with Galvanized Shot in both). | `W:Kunai_Incarnon_Genesis` |
| EC-04-19 | Sporelacer (secondary) normal attack uses 57 "for any configuration" (`fixed`), and so do its bomblets. All kitgun rows of Sporelacer and Tombfinger are about the direct hit; the explosion is a child of its own and gets no CO. | catalogue, rows 71, 77, 136, 137, 144; AUD-RG-02 |
| EC-04-20 | Mausolon alt-fire, laser and explosion: five times the module's damage ("Actual damage is 5x higher than UI displays"; flagged, alternative 1, because it is not shown that the module holds the arsenal's number). The CO ratio 0.33 does not change. | catalogue, row 181; `WF` r465; `06` §6.7; SH-T2 |
| EC-04-21 | Tenet Plinx alt-fire impact scales with magazine size (G) and the CO term with it: module damage 100 times the modded magazine, 1000 at the base magazine of 10. | catalogue, row 129; §3.2 |
| EC-04-22 | Argo & Vel thrown glaive (0.333), Arum Spinosa (0.2 / 0.1) and Quassus Prime (0.4 / 0.2) heavy daggers: CO part also ignores the combo multiplier (`co_omit = {combo}`). | catalogue |
| EC-04-23 | Odd melee ratios: Destreza spectral rapiers 2.0, Innodem aerial Incarnon projectile 2.0, Zenistar heavy disc 10.4, Edun and Stropha heavy projectiles 0.25. | catalogue |
| EC-04-24 | Tenet Agendus heavy disks (data "Energy Disk") are **multiplying at ratio 0.2 without the combo multiplier**: `(O + ρ_co·C)` with O = M(c) (`co_omit = {combo}`). The stance is not omitted: 0.2 already takes the heavy factor 5 out. | §2.4; rows 165, 166; TV-04-34, TV-04-49 |
| EC-04-25 | Vulcax: measured 500 + 100 → 1000; ρ_co 2.0 on the hitscan attack, AoE child `none` (Decision). The other split, half of the CO bonus on the explosion, gives the same total (OQ-425). | §2.14; OQ-425 |
| EC-04-26 | Progenitor bonus is in the CO base (hitscan and melee fixed U31.1.7, projectiles U31.2 / U31.5; never broken on multiplying attacks). | CO patch history |
| EC-04-27 | Before U31.1 many projectiles used a CO base of 10; before U31.1.6 multishot multiplied CO per pellet: pre-U31.1 data is invalid. | CO patch history |
| EC-04-28 | 21 status types count for n, at most 20 at once, because Lifted and Knockdown exclude each other. Bind, Marrow, Rend, Tau, Void and Microwave count; "Glue" (Scyto Raknoid only) is ignored. | `03` E-3.12; `00` §2.2; OQ-408 |
| EC-04-29 | The evidence for an attack's CO behaviour is of different kinds: `reading` (a tester's numbers in a sheet, with date), `verdict` (first-hand, no number), `listed` (a tick or word of the CO page's checklist), `wiki_assumed` (the page's rule for unlisted attacks, or an entry marked "Likely"), `second_hand` (only hearsay about the attack itself). None of them is `measured`. `second_hand` is the only flagged one: the Incarnon forms of Gorgon, Gorgon Wraith, Prisma Gorgon, Vectis and Vectis Prime stay `adding`, alternative `multiplying` (`WF` r73, r92). | §2.5; `10` §3.2, §3.4; OQ-409 |
| EC-04-30 | CO does not apply to slams, heavy slams, glaive heavy-attack explosions; it applies to the thrown glaive (U28.0.6). | `W:Condition_Overload`; `F:melee` §10 |
| EC-04-31 | Melee projectiles: `two_bucket` attacks (glaives, Exodia Contagion, Wolf Sledge) have A_m and A_w; Vex Armor, Deathbringer, Octavia Amp, Rift Torrent, Lethal Levitation count in both; Eclipse and Garuda passive apply twice there (on Wolf Sledge inferred, UNVERIFIED) and once on every other form; Void Strike once. Exodia Epidemic is the only `single_bucket` attack (`guess`). | §3.4 |
| EC-04-32 | Primary Compression is a G_F factor on the explosions of projectiles and part of A on those of hitscan attacks; the mode is read per attack from the page's table, else from the parent. It pays for the radius it reads (R_read), which can differ from the attack's own (Quanta, Simulor, Vectis Incarnon, Sporothrix, Mausolon). The direct hit takes radius and mode of its explosion. Trumna, Shedu and the Bubonico alt-fires get no damage (known bug) but keep the ammo efficiency; beams get neither. | §3.1, E-4.24; `W:Primary_Compression` |
| EC-04-33 | Longbow Sharpshot on an adding bow does not multiply the CO term: `[(1 + Serration)(1 + 3)] + CO`. | `W:Longbow_Sharpshot` |
| EC-04-34 | Eclipse is additive-equivalent only against adding CO; Parasitic Link damage is G_F and its Strength bonus is the only multiplicative Strength source. | `W:Eclipse`; `W:Parasitic_Link` |
| EC-04-35 | Vauban passive, Mecha Empowered and the spores of Dual Coda Torxica act like faction on DoT (second factor when applied while the condition holds; Torxica 1.5² = 2.25, its own damage only); Vauban passive and Navigator are in G (not on the omitted list). | §3.2; OQ-404 |
| EC-04-36 | Vulnerabilities multiply each other except the additive group (Petrify, Containment Wall, Demonium, Jade's Judgments, Prey of Dynar, Atomi-Barrage, Magus Accelerant, Magus Destruct, Theorem Contagion); type-restricted ones (The Vast Untime and Untime Rift Void, Hakchum Cold, Lull / Sling Stun / Savage Silence / Radiant Finish / Stinkbrain Finisher, Magus Heat / Puncture); no DoT double dip; which of them reach shields and overguard: §5.7, EC-04-131. | `W:Damage_Vulnerability` rev 2833124; TV-04-65 |
| EC-04-37 | Roar is faction (additive with Bane and Damage Blessing); the strongest Roar overwrites; Strength is the caster's. | `W:Roar`; §4.4 |
| EC-04-38 | Helminth values: Roar 0.30, Eclipse 0.30 (U35.5, was 1.50), Nourish 0.45 (U35.5), Wrathful Advance 1.00 (also exalted melee), Warcry 0.30, Xata's Whisper unchanged; slot restriction is `09`'s. | `W:Helminth`; §5.6 |
| EC-04-39 | Xata's Whisper double-dips body part and faction (`W:Xata's_Whisper` rev 2816242: "double dips on faction damage, and body part weaknesses"); other extra hits have a forced 1× weak-point multiplier; `W:Sonar` claims Sonar applies again to extra hits (contradiction). `F:buffs` §1.3's head example (465.8) applies the body part only once and contradicts its own text; the engine follows E-14 (931.5, TV-04-11). | E-4.13; OQ-412 |
| EC-04-40 | Xata's Whisper is triggered by Blast detonations (bug), with triple faction and elemental bonuses. | §6.2; D-071 |
| EC-04-41 | Xata's Whisper and Toxic Lash are reduced by ability-damage reduction (Ancient Disruptor): out of scope (`05`, enemy auras). | `W:Toxic_Lash` rev 2833607; `W:Xata's_Whisper` rev 2816242 |
| EC-04-42 | Toxic Lash ×2 on melee; Resupply ×2 on sniper rifles and on Neutralizer, not battery weapons, not Incarnon forms, not archguns; Silken Stride ×2 while wall latching, not Incarnon forms, not archguns; Demonium, Gastroparesis and Sangodae primary and secondary normal forms only; only Xata's Whisper and Toxic Lash reach melee, Incarnon forms and archguns. Silken Stride, Resupply, Demonium and Reconifex share the slot `magazine_element`: one extra hit, never their sum. | §6.1; `W:Extra_Hit` §Sources; EC-04-140 |
| EC-04-43 | Toxic Lash ticks are multiplied by every Toxin mod of the weapon, also when combined into a secondary; Nourish Viral does not count. | E-4.14 |
| EC-04-44 | Extra hits: one per multishot pellet; Acid Shells, Concealed Explosives and Nightwatch Napalm hits and the radial damage of slams and explosions trigger them (overview E-14 as amended from OQ-412); Bursting Mass and Pathocyst maggots do not; a lethal parent prevents them. | `W:Extra_Hit` §Interactions; `W:Toxic_Lash` §Tips; D-412 |
| EC-04-45 | Extra hits trigger on-hit effects (Secondary Enervate, Double Tap; each counts as one unit of the effect's `hit_unit`), give no melee or sniper combo; Toxic Lash gives no Incarnon charge. | `W:Extra_Hit` §Interactions, §Notes; §4.1 |
| EC-04-46 | Melee Duplicate: tier-1 crits only, chance 0.25-1.00 by rank, own crit and status rolls, faction once, forced weapon procs repeat (not Seeking Talons), its CO count includes the parent's procs while its debuffs are those before the parent's shot (`03` §7.1), slams and Exodia Contagion (not its embed DoT) trigger it; with Toxic Lash or Xata's Whisper it duplicates the extra hit instead, with the copied extra hit's value, type and proc. | E-4.15 |
| EC-04-47 | Primary Debilitate procs come from a 0-damage extra hit and triple-dip faction (D-073 as amended: three times). | §6.5; OQ-414 |
| EC-04-48 | Reconifex Active Reload is a 25 % Heat extra hit with a forced Heat proc. It is the last entry of the slot `magazine_element`: active only while its BP-28 row is on and BI-03 is `none`. | §6.1; `W:Extra_Hit`; `W:Reconifex` |
| EC-04-49 | Nourish Viral, field elements (Electric Shield, Conductive Sphere, Energy Shell) and Valence Formation never combine; Violet shard Electricity combines (combination position `01`, D-006). | §5.6, §5.9 |
| EC-04-50 | Electric Shield Electricity does not raise Electricity DoT; Conductive Sphere adds Electricity status damage; Valence Formation adds +2.00 to its element's DoT (not Blast). | §5.6 |
| EC-04-51 | Electric Shield crit factor does not stack across shields, its Electricity does (+0.50 per shield); projectile, hitscan and beam shots and projectile-based melee attacks benefit; a shot takes buffs from one field source only; melee swings and glaive throws get nothing; AoE only through its main projectile. | `W:Buffing_Fields`; `W:Electric_Shield` |
| EC-04-52 | Covenant (T-18 mode `covenant`) reaches all weapons: ×4 on weak points, caps 0.50 body / 2.00 weak point; Sonar spots count as weak points. | `W:Covenant` rev 2821447 |
| EC-04-53 | Wrathful Advance (T-18 mode `wrathful_advance`) is melee only, exalted melee included, native (2.00 × Str) and subsumed (1.00 × Str) alike; it never raises a gun. | `W:Wrathful_Advance` rev 2821477; AC-132 |
| EC-04-54 | Smeeta Charm sets a crit chance floor of 2.00; Cat's Eye and Avenger add. | `W:Charm`; OQ-416 |
| EC-04-55 | Metamorphosis Day decays linearly to 0 and does not affect melee; Shooting Gallery affects melee too. | §5.6 |
| EC-04-56 | Void Strike (+10.00 at full energy) is in A: real gain `(1 + A + 10)/(1 + A)` (≈ ×4.77 with Serration); 8 s per 40 s; not archguns. | `W:Focus/Madurai` |
| EC-04-57 | Violet shard Electricity per-shard term counts the shard itself; Tauforged per-shard 0.15; Violet melee crit doubling needs max Energy > 500 (501+), Arcane Battery counts since U42. | E-4.12 |
| EC-04-58 | Archon ability-damage bonuses need the status before the hit and never apply to exalted weapons. | D-068 |
| EC-04-59 | Emerald shard Corrosion stacks (+2 / +3) also raise 4-stack boss caps: `03`. | `W:Archon_Shard` |
| EC-04-60 | Coaction Drift: own aura ×1.3225 on oneself, ×1.15 on allies; enemy-debuff auras only ×1.15. | E-4.11 |
| EC-04-61 | Arcane Acceleration is not doubled for bows and excludes shotguns; Arcane Precision triggers on weak points since U44 and does not refresh. | §5.5 |
| EC-04-62 | Arcane Arachne: A on guns, A_w on two-bucket melee projectiles, additive on single-bucket projectiles, nothing on normal melee; Holster Amp and Vigorous Swap also not on normal melee. | §3.4, §5.5 |
| EC-04-63 | Arcane Crepuscular and Tenacious Bond are absolute crit damage: their relative gain falls as CDM rises. | §5.5, §5.11 |
| EC-04-64 | Buckets or forms not documented: Plunder (combining), Haste Mote, Eroding Rapids, Shotgun Vendetta additivity, and the buffs of OQ-460. (Absorb is a fraction with a cap of 4.00, §5.6; Temporal Shot and Contamination Wave raise operator damage only and stand at the end of §5.10. Secondary Surge, Secondary Enervate and Melee Doughty are now sourced: §3.2, E-4.21, §5.4; Arcane Rise, Cascadia Flare, Primary Bulwark and Theorem Demulcent too: §5.4, §5.5.) | OQ-415 |
| EC-04-65 | Arcane Pistoleer grants infinite ammo (Hotfix 44.1.3): no damage bucket; `06` duty. | §5.5 |
| EC-04-66 | Phoenix Talons uses total base (elements included) and adds only physical: value here, arithmetic `01` (D-007). | §5.10 |
| EC-04-67 | Peacemaker: +1.5 × Str innate in A, ramp ×2.5 separate (G), counted in bursts of 2 shots (20 bursts = 40 shots to the maximum; the first burst already +0.075). | `W:Peacemaker` lines 24-35 |
| EC-04-68 | Stealth is additive with the crit term (`1 + SDB + k(CDM − 1)`); SDB is `1 + 0.2·min(rank, 30)`, for weapons with maximum rank 40 `1 + 0.15·rank`; no SDB in the Simulacrum without enemy AI. | §7.1 (E-4.16) |
| EC-04-69 | Finishers: FIN damage, half elemental and physical bonuses, valence weapons deal half (bug), crit formula conflict. | §7.2; OQ-407 |
| EC-04-70 | Faction applies twice to DoT and three times to extra-hit DoT. | E-4.14 |
| EC-04-71 | Combo-scaled bonuses are in the relative bucket (multiplicative before U26). Blood Rush and Weeping Wounds use `(M(c) − 1)`; the Gladiator set uses the full `M(c)` by its page of 2026-12-23. Whether heavies use the pre-consumption combo is `07`/`02` (`F:addmul` open 12). | §5.3, §9 (E-4.19) |
| EC-04-72 | Out of scope (`02`): True Steel family and melee riven crit chance doubled on heavy attacks; Galvanized Steel heavy +2.20 (U37.0.4); Internal Bleeding doubled below 2.5 fire rate; Hunter Munitions roll per crit instance. | `F:addmul` edges 19, 25 |
| EC-04-73 | Rivens: dispositions retired in Hotfix 44.1.3; Impact, Puncture and Slash have b = 0.02 in every class since Update 45, so a 3+1 curse on one of them lies between −145.8 % and −178.2 %; splice keeps the larger u; Damage can be negative despite the footnote; kitgun rivens use the Pistol column; robotic rivens the associated class. | §8 |
| EC-04-74 | Galvanized: Scope and Crosshairs stacks expire individually, the others lose one stack per timeout; Galvanized Shot 3 × 14 s vs Aptitude and Savvy 2 × 20 s; Galvanized Aptitude ignores the Braton Incarnon flat. | §5.2 |
| EC-04-75 | Primed Chamber and Charged Chamber stack additively (Primed Chamber is not a Primed variant); Charged Chamber does nothing on sentinel weapons; Synth Charge needs base magazine ≥ 6, excludes beams (except Catabolyst reload grenade), Incarnon forms, whole-magazine alt-fires and the reload recall of Riot-848 (it acts on Cantare's). | §3.2, §5.3; `W:Synth_Charge` §Notes |
| EC-04-76 | Set bonuses: Gladiator per piece × M(c) (full combo multiplier); Nira's 1.50 per piece since U39; U41 fixed several sets; Sacrificial and Kinbound ×1.25 on the first value with both mods, their Sentient bonus with both is not settled (+0.4125 per mod; +0.70 in total); Mecha Empowered counts towards the Mecha set since Update 45; the Umbral set raises Ability Strength; counting is `09`'s. | §9 |
| EC-04-77 | Primary and Secondary Merciless reload line exists only at rank 5 (rank scaling `09`). | `F:mods` §3 |
| EC-04-78 | Torid Plentiful Mayhem: +0.60 damage on multishot projectiles in normal form; in Incarnon form it raises multishot bonuses by 60 % instead (`02`). | `F:mods` §9 |
| EC-04-79 | Archguns are neither primary nor secondary: class-restricted warframe arcanes (Arcane Precision, Acceleration) do not apply; universal ones (Avenger, Hot Shot) do. | `W:Archgun` |
| EC-04-80 | Spiteful Defilement counts distinct status types (not stacks) and is a flat +1.0 crit damage. | `W:Phenmor`; D-067; OQ-406 |
| EC-04-81 | Devouring Attrition is multiplicative with Serration and CO multiplies properly with it (Laetum rows); Overwhelming Attrition is an on-hit buff for later hits (§5.12), so crit and status hits use it too; when every weapon hit crits, Xata's Whisper extra hits (no crit, Void proc not counted) still trigger it (listed as a bug). | `W:Phenmor`; `W:Laetum` L147-150; `W:Extra_Hit` L159 |
| EC-04-82 | Kill-triggered effects are class (c): the layer views never kill the target. | §4.1 |
| EC-04-83 | Melee Careen ×2.5 only vs Frozen targets (Frozen targets also take +1.0 crit damage from any source, `03`); no effect at all on Shadow Clones and the other exalted weapons that are not channelled abilities. | `W:Melee_Careen` §Notes, §Bugs |
| EC-04-84 | Mecha Empowered needs a Kubrow or Predasite to mark; value per aura; twice on DoT. | §3.2, §9 |
| EC-04-85 | Exodia Contagion: stealth bonus applies; Melee Duplicate triggers on direct hit and explosion. | `W:Exodia_Contagion`; `W:Melee_Duplicate` |
| EC-04-86 | Secondary Shiver has reduced effectiveness on Ballistica charged shots and Incarnon secondaries and is multiplicative on Cyanex, Catchmoon, Epitaph, Seer series, Sepulcrum, Tenet Spirex: both follow from the catalogue. | `W:Secondary_Shiver` §Notes |
| EC-04-87 | Primary Plated Round scales with the rounds reloaded (partial reloads linear) and with sqrt of the magazine; it scales with the base magazine after an Incarnon transformation, not with Incarnon charges. Nothing on bows, battery weapons and kitguns with Pax Charge. | `W:Primary_Plated_Round`; D-401; `09` X-ARCANE |
| EC-04-88 | Decrees and mode blessings (Iceblade of Narin blessing, Cloak and Dagger, Critical Frost, Salted Wound, Wyrmling's Aid) are out of scope; only Shattering Frost is catalogued. | §5.11 |
| EC-04-89 | Melee Influence (spreads elemental procs incl. CO and crit; faction twice on spread hits, thrice on spread DoTs; never Impact, Puncture, Slash, Tau, Bind, Marrow, Rend or Void) and Secondary Irradiate: multi-target, out of the default metric. Exodia Force hits the struck target too, if it is within 6 m of the player. Melee Afflictions is single-target (stacks on the struck target): §6.6. | §5.4; `W:Melee_Influence` §Notes; `W:Exodia_Force` §Notes |
| EC-04-90 | Health-threshold conditions (Kunai, Dread) are false in the non-depleting views under `simulated` and evaluated from the health fraction in the `layered` pass. | §4.3 |
| EC-04-91 | Ability Strength has no floor: `W:Power_Donation` says that it "can be used in conjunction with Overextended to achieve 10%", which is the sum 1 − 0.60 − 0.30, not a minimum. The engine does not clamp T-20 or Str_e. | `W:Power_Donation` rev 2837054; §5.14 |
| EC-04-92 | Exodia Contagion projectile: +0 / 1.00 / 2.00 / 3.00 damage after 30 m plus `(combo − 1)/4`; bucket UNVERIFIED (OQ-415); the attack itself is `07`'s. | `F:addmul` §2; `W:Exodia_Contagion` |
| EC-04-93 | Buff dynamics the user value must reflect: a Vex Armor recast takes the new Strength only for the part (Scorn or Fury) that is below its limit (`str_read` `snapshot`, §4.4); several Chromas' Fury stack but Elemental Wards do not; only the highest Octavia Amp applies; several Citrines' Prismatic Gems stack; a stronger Roar overwrites a weaker one. | `W:Vex_Armor` rev 2839272; `F:buffs` §1.1, §1.6, §1.7, §1.10, §1.21 |
| EC-04-94 | Weapon-made buffing fields (Mutalist Quanta alt-fire, Simulor orbs, Mandonel charged shot) are catalogued as user-entered class (u) field buffs (§5.6) so that `02`'s bucket lists have values; a shot takes one field source only. | `W:Buffing_Fields` |
| EC-04-95 | Secondary Fortifier ×8 vs overguard (×3 at rank 0) is `M_OG`. | `W:Secondary_Fortifier` |
| EC-04-96 | The CO catalogue joins the weapon data by the exact data attack name. Since December 2026 the wiki labels its rows after the data module, so weapon and label suffice on 170 of its 186 rows outside melee; the other 16 need the hand map in the `Data attack` column, which is consulted first: Scyotid's "Semi" matches by name but is another hit (EC-04-106). An unresolved row fails the data build. An attack's kind comes from the module's `ShotType`, never from the page's "Projectile Type" column, which calls six hitscan forms projectiles. | §2.14; AC-115; R2-CO-06 |
| EC-04-97 | Secondary Enervate: the wiki's AFCC table is the mean of per-cycle averages; the long-run mean per hit is slightly higher below CC 2.0 (1.531938 vs 1.5245 at CC 1.0). | E-4.21 |
| EC-04-98 | Xata's Whisper on a Blast detonation is scaled by the weapon's whole elemental bonus (Electricity included in the page example). | E-4.13a |
| EC-04-99 | Arbucep's six burst projectiles are `multiplying`; only the AoE (228 in atmosphere) gets no CO. Stinger is `adding` with its embedded DoT excluded. | rows 170, 196 |
| EC-04-100 | The parent of a cluster bomblet's contact hit is the projectile, not the explosion the data module links it to: `co_ref = parent` reads the nearest ancestor that is not an AoE attack (Kuva Bramma 187, not 839). | §2.5, §2.8; AUD-RG-03 |
| EC-04-101 | A `none` row may not resolve to a weapon's only firing attack without review: row 82 (lightning) once took CO away from Vadarya Prime's main shot. | §2.10; §2.14 resolution rule 5; TV-04-51 |
| EC-04-110 | The factor 5 of the gauge-fed alternate fires (Trumna, Mausolon, Cortege, Morgha) belongs to the attack's data, not to G; it scales contact and explosion alike and leaves CO ratios unchanged. | §3.2; `06` §6.7 |
| EC-04-111 | A next-cast Strength source (Molt Vigor, Energy Conversion, Empower …) never counts as a time average: it raises only the Strength at cast of a snapshotting buff or exalted weapon, and only when the user marks it as used. | §4.4, §5.14 |
| EC-04-112 | Double Tap on the Incarnon form of the Latron line raises the explosion only, not the direct hit (known bug). | §3.2; `W:Double_Tap` §Bugs |
| EC-04-113 | Magazine-fed damage factors use the modded magazine, not its excess over the base: Tenet Plinx alt-fire × Mag_mod, Javlok's thrown explosion × (1 + 0.20·Mag_mod). | §3.2; TV-04-57 |
| EC-04-102 | Scourge and Scourge Prime: the primary fire multiplies CO and the throw adds. The CO page has it the other way round on the throw and does not list the primary fire. | rows 68, 69, 220, 221; TV-04-52; IGT-03 |
| EC-04-103 | The pulses of the Alternox alt-fire add CO on their own damage (50, Prime 70) and only on the enemy the orb sticks to. The module gives them `Trigger = "DoT"` and no `ShotType`, so no rule finds them. | rows 225, 226; TV-04-54 |
| EC-04-104 | The throw of Ferrox and Tenet Ferrox hits twice: the listed hit (50) gets no CO, the contact hit missing in the data (150; 200) adds. | rows 246 to 249; `06` §4.3; TV-04-54 |
| EC-04-105 | An arch-gun row holds for the space and the atmosphere record when both have the same `ShotType` for the attack. Corvas does not: it multiplies in space and adds in atmosphere. | §2.11; rows 172, 218; TV-04-54 |
| EC-04-106 | Scyotid's alternate fire has two hits, and the wiki's row "Semi" is not the data attack "Semi": the row is the unlisted grab (320), the data attack the listed 40 Toxin. | rows 140, 237 |
| EC-04-107 | Embolist with Vile Discharge: only the projectile's 10 Impact multiplies CO; the explosion takes no mods except Fulmination. | row 245; `W:Vile_Discharge` rev 2804981 |
| EC-04-120 | Exploitation, Death Sender and Final Mercy never apply unconditionally: the target must be a unit that shows the Mercy prompt, without active overguard, at or below its Mercy share. An Eximus with 3 Impact stacks (0.80 + 0.24, capped at 1.00) is open at full health; a normal heavy unit of level 200 without stacks only at 30 % (0.40 − 0.10). | §5.3; `W:Parazon` §Mercy |
| EC-04-121 | Shotgun Chipflip counts the hits of one shot, not a time window: a one-pellet shotgun with Hell's Chamber (multishot 2.2) reaches the 3 hits of rank 5 on 20 % of its shots, and Astilla's explosion counts as a hit of its own. Arch-guns, Phantasma's sparks and Coda Bassocyst's mites never trigger it. | E-4.27; TV-04-62 |
| EC-04-122 | The statuses of Coda Bassocyst "Alt-Fire" trigger Primary Obstruct and Primary Debilitate, but no other mod or arcane that reacts to a status of the equipped weapon (Primary Blight, Primary Exhilarate, Shivering Contagion, Magnetic Welt; known bug). | §5.4; `W:Coda_Bassocyst` §Known Bugs |
| EC-04-123 | Primary Overcharge gives nothing on Hildryn and Lavos, whatever T-02 says: a frame without energy is a fact, not a condition. | §5.4; `10` E-10.2 step 4 |
| EC-04-124 | Cascadia Empowered lands on the centre of the main body, not on the part that was hit: a weak-point hit does not raise it, and that part's own damage reduction applies. Where the centre overlaps a weak point (Lumbering Fragment), weak-point bonuses count and weak-point triggers fire. Several procs of one hit are shown as one number. | `W:Cascadia_Empowered` §Notes |
| EC-04-125 | Flux Overdrive keeps SC_rel +1.50 with conditions off; only the swinging factor is conditional. Volatile Variant changes the status chance of the explosion, never that of the barb's hit. | §5.3; TV-04-61 |
| EC-04-126 | A Point Attraction status counts as a status on the target for CO but is no proc of the weapon's status chance; status duration does not lengthen it. | §5.3; `W:Point_Attraction` §Notes |
| EC-04-130 | Coda Bassocyst "Alt-Fire" takes only a part of the external buffs and debuffs (known bug); one list for all sections. | §5.6; `W:Coda_Bassocyst` §Known Bugs |
| EC-04-131 | Reach of a debuff: Beguiling Lantern does not raise DoT except Blast and does not reach overguard (known bug, intended: it does); Paralysis, Sea Snares and Sentient Wrath reach overguard; entries without a statement stay on health, flagged. The user can change each with BI-04. | §5.7; TV-04-65 |
| EC-04-132 | Class rules instead of name lists: the six elemental augments act on every weapon whose `Class` is not `Exalted Weapon` (Garuda Talons included), Shock Trooper also not on archguns; Styanax's passive and Tharros Lethality double on `Class = "Speargun"` (Scourge included); Teeming Virulence does not reach archguns. A name list remains for Airburst Rounds on exalted secondaries. | §5.6; TV-04-68 |
| EC-04-133 | Caps and Strength: the caps of Blood Gambit, Airburst Rounds, Critical Surge, Absorb and Blazing Glory are fixed, that of Plunder scales with Strength, and Rousing Plunder adds a fixed 1.00 to it afterwards. | §5.6; TV-04-66, TV-04-67 |
| EC-04-134 | Provoked works only in bleedout, so only on the secondary; off until the user switches it on, also under `all_max`. | §5.11 |
| EC-04-140 | `magazine_element`: Silken Stride beats Resupply, Demonium and Reconifex; between Resupply and Demonium the latest applied wins, and a running Demonium returns when a reload clears Resupply; Reconifex only when nothing else is chosen (UNVERIFIED against Resupply and Demonium); Sangodae stays separate (UNVERIFIED). | §6.1; BI-03; OQ-465; TV-04-72 |
| EC-04-141 | Toxic Lash on a target with Spores: two direct extra hits, one forced Toxin proc. | §6.1, §6.3; T-16; TV-04-69 |
| EC-04-142 | Sangodae's extra hit sees its own parent's procs; no other extra hit does (UNVERIFIED for the others). | §6.2; T-44 `extra_hit_order`; TV-04-70 |
| EC-04-143 | Gastroparesis stops at 0.75 (5 enemies); Sangodae, Demonium and Resupply can come from a squadmate, Demonium and Resupply with the caster's Strength; a Demonium replaced through the Helminth stays at 0.30. | §6.1; TV-04-72 |
| EC-04-144 | Takedown's echo ignores armor, carries no status, does nothing on overguard and does not echo itself; Marked for Death is one event per cast, at most in the burst metric. | §6.7; BI-05; TV-04-71 |
| EC-04-145 | The ban on recursive status effects of Hotfix 45.0.3 was reverted in 45.0.4; only the older one on Blast is live. | §6.4 |
| EC-04-146 | Coda Bassocyst "Alt-Fire" takes no extra hit from Toxic Lash, Resupply and Silken Stride, but Xata's Whisper works (known bug). | §6.1; `W:Coda_Bassocyst` §Known Bugs |
| EC-04-150 | Dread's hit counter belongs to its normal form only: the factor of a shot is read before the shot, so its own pellets do not raise it; the Incarnon form neither uses nor changes the count, and a single hitting pellet of a shot keeps it alive. | §5.12; TV-04-73 |
| EC-04-151 | A passive can feed the composition and the schedule at once (Frenzy of Dual Toxocyst and of Lesion). The element holds a combining position only while the buff is on, so EV mixes the damage of the two states (`01` E-1.14) and never averages the elements. | §5.12; TV-04-74 |
| EC-04-152 | A passive that needs a special action (mercy kill of Coda Bassocyst, sprint reload of Acceltra and Akarius) is off in every mode, `all_max` included, until the user switches it on; the Active Reload of Reconifex is on under `all_max` only. | §5.12; `10` §3.4 (BP-28) |
| EC-04-153 | A signature bonus needs the equipped warframe (SI-06) and is off while none is set, also under `all_max`: it is a gate, no condition. | §5.12; `10` §4.1 |

---

## 13. Inspiration differences

Decisions where game sources disagree, are silent or are easy to get wrong: the rows of overview section 5.2 that this
document owns (fully or jointly), and its own rows `D-401` … in the same column layout. The game is the only standard; the column
"Inspiration behaviour" is history and no decision rests on it. The Toggle cell says `User` when a toggle or behaviour
field changes the rule, else `—`. Cross-references: Archon Continuity and Archon Vitality are `02`'s D-204 (§5.13); Double
Tap and the other independent multipliers are D-403.

| ID | Topic (owner) | Inspiration behaviour | Game behaviour (source) | Decision | Toggle |
|---|---|---|---|---|---|
| D-007 | Phoenix Talons (01, 04) | ×1.3 on physical types, not on exalted (JS L9254-9256, L9495) | +0.30 × total base as physical, split by physical shares, after physical mods, also exalted (`W:Focus/Madurai`) | game; value §5.10, arithmetic `01` | User (T-19) |
| D-010 | Riven Weak Point Critical Chance (02, 04) | stored under `SMITE`, no effect (JS L14722-14725) | relative crit chance on weak-point hits | §8.1 | — |
| D-011 | Riven Weak Point Damage (02, 04) | `mult_for_head` (JS L14728) | `sum_wp_dmg` | §8.1 | — |
| D-021 | Encumber (02, 04) | `round(random × 12)` (JS L10036, L12875) | random status | value 0.24 per proc (§5.4); uniform draw in `02` | — |
| D-022 | Stealth (04, 07) | non-crit ×7, crit `c + 7`, rank ignored (JS L8330-8336) | `1 + SDB + k(CDM − 1)` (`W:Stealth`); SDB by rank, with a form of its own for maximum rank 40 (`W:Finisher`) | E-4.16 | User (T-08) |
| D-037 | Toxic Lash DoT duration (03, 04) | fixed 7.5 s (JS L5555-5561) | `floor(6·(1 + SD))` ticks, Saryn passive +0.25 SD on every status of Saryn's weapons | E-4.14, §5.11 | — |
| D-041 | Mecha Empowered and Eclipse on DoT (03, 04) | Mecha unconditional, squared on elemental DoT; Eclipse once on elemental DoT, not Slash (JS L9157, L9253, L10444) | Mecha twice on every DoT vs marked targets; Eclipse once via the seed (`W:Mecha_Empowered`, `W:Damage_over_Time`) | §3.2; E-4.7 | — |
| D-056 | CO status count (04) | number of damage types of the attack, +1 external Viral (JS L12015-12020) | distinct statuses on the target, any source, excluding the instance's own | E-4.1, E-4.2 | User (T-05) |
| D-057 | CO adding vs multiplying (04) | global option or `isCoMult` (JS L9235, L9393) | a property of each attack: `adding`, `multiplying` or `none`, with a ratio (`W:Condition_Overload_(Mechanic)` §Application Behaviors, §Attack Catalog) | per attack, from the wiki, dated sheet results and the wiki's default rule: §2.5, §2.14, E-4.3 | User (BP-01) |
| D-058 | Adding-CO omissions (04) | CO term multiplied by Eclipse, `multiple` and other map multipliers (JS L9389-9401, L9492-9498) | the CO page lists the multipliers that the adding recalculation leaves out (CO Mechanic §Math) | G_F omitted from the CO term: E-4.3, §3.1 | — |
| D-059 | CO on AoE and Incarnon flat (04) | off on every AoE and slam; the flat path applies additive CO even with conditions off, on AoE and slams, and drops Sharpshot (JS L9402-9414) | hitscan AoE gives CO to the direct target; flat excluded from B_co on adding attacks only | §2.5, §2.9, E-4.3 | — |
| D-060 | Secondary Shiver (04) | +4.5 whenever conditions are on (JS L9365) | +0.45 per Cold stack | E-4.1 (n_COL from the state) | — |
| D-061 | Conditional stacks (04) | `WITH_COND` max values when "trigger all conditions" is on, else ignored (JS L8668-8744; Merciless `WITH_COND 3.6`, L4594-4600; Avenger L5153-5158) | stacks ramp and decay with triggers | §4 (T-02 modes) | User (T-02) |
| D-062 | Light-attack combo (04, 07) | combo-scaled bonuses use 12× when the option is off (JS L8219-8224) | combo ramps from Initial Combo | simulated ramp (`07`); bonus formulas §5.3, E-4.19 | User (T-10) |
| D-067 | Spiteful Defilement (04) | whole crit multiplier ×2 when total stacks < 3 (JS L10752-10760) | +1.0 flat crit damage after percentage modifiers when distinct statuses < 3 (`W:Phenmor`, fetched 2026-11-23) | `sum_cd_abs` +1.0 when n < 3 (D-067 as amended; with Vital Sense and CDM0 2.0: CDM 5.401, where ΣCD_rel would give 6.402, `02` TV-02-01) | — |
| D-068 | Melee Careen and Electricity ability shard (04) | unconditional (JS L10466, L10389) | Careen only vs Frozen; ability shards never on exalted weapons | §3.2, §5.9 | — |
| D-071 | Xata's Whisper (04) | double-counted headshot and vulnerability, ×21 in non-crit branches, innate DR inside the armor term (JS L11403, L11584, L11763, L13226-13243) | E-14 | E-4.13; Blast-detonation trigger in MC (UNVERIFIED magnitude) | — |
| D-072 | Toxic Lash damage types (04) | extra hit inherits the weapon's per-type modifiers (JS L11465-11495); other-boss branch reads an undefined value (NaN, I:queue QM13) | a Toxin instance | E-4.13 | — |
| D-401 | Primary Plated Round (04) | `A += round2(0.33·sqrt(modded magazine))` (`parseFloat((0.33 * Math.sqrt(magazineSize)).toFixed(2))`) whenever equipped with conditions on; rounds reloaded ignored (JS L8446-8447, L10235-10239) | `0.15·sqrt(5·Mag)·(Mag − left)/Mag` for 10 s after a reload (`W:Primary_Plated_Round`; 25 rounds → +1.6771) | game, class (b) `on_reload` | — |
| D-402 | Melee Duplicate (04) | 100 % on tier-1 crits of non-slam attacks; clone rolls status with the displayed SC; its procs do not reach later timeline entries (JS L10697-10741; I:queue QM23, I:status Q32) | chance by rank; slams trigger; procs persist; Toxic Lash / Xata bug (`W:Melee_Duplicate`, `W:Extra_Hit`) | E-4.15 | — |
| D-403 | Shared `multiple` bucket (04) | Double Tap (`WITH_COND multiple: 4`, i.e. the 20-stack maximum on every hit, JS L229-233), Synth Charge, Secondary Surge, Power Throw … summed into one `(1 + Σ multiple)` on direct and status damage (JS L9366, L10465, L10498-10503) | independent factors; Double Tap ramps per hit and resets (`W:Double_Tap`); Power Throw in A_w (`W:Calculating_Bonuses`, `W:Power_Throw`) | §3.2, §3.4 | — |
| D-404 | Spring-Loaded Broadhead (04) | applied twice (per-type maps and per-hit factor, JS L9369, L9513, L10406, L10875), with no distance test (`WITH_COND`, JS L235-239) | once, only when the target is over 15 m away (`Module:Mods/data`) | once, gated on T-27 > 15 m | — |
| D-406 | Zoom-level bonuses (04) | only the last zoom level, only with "trigger all conditions" (JS L9095-9103) | each zoom level has its own bonus while aiming | zoom level selectable, class (b) `while_aiming`, default highest under `all_max` | — |
| D-408 | Riven faction traits (04, 09) | rows Corpus, Grineer, Infested, Scaldra, Techrot only (JS L14717-14721) | Corpus, Grineer, Infested; splices Orokin, Scaldra, Techrot (`W:Riven_Mods`) | wiki list | — |
| D-409 | Primary Debilitate faction (03, 04) | faction applied a third time on its procs (JS L11459) | procs from a 0-damage extra hit triple-dip faction (`W:Extra_Hit` §Weapon Effects) | faction three times (D-073; §6.5) | — |
| D-410 | Overwhelming Attrition (04) | `base_uncrit_unstatus` +12 on every hit, crits and status hits included (JS L11401, L11575) | an on-hit buff: a hit that neither crits nor applies a status gives +4.00 for 10 s, up to 3 stacks, and later hits use it whatever their own rolls (`W:Laetum` L147-150; `W:Extra_Hit` L159) | class (b) buff, +4.00 per stack × 3 for 10 s from `on_plain_hit` (§5.12); under `all_max` +12.00 on every hit | — |
| D-411 | Reconifex Active Reload (04, 06) | weapon unique `reconifexHeat`: extra Heat added to status damage, armor halved, re-counted (JS L11964-11984; I:queue QM19) | 25 % Heat extra hit with a forced Heat proc (`W:Extra_Hit` §Weapon Effects) | E-4.13 | — |
| D-412 | Extra hits on radial instances (04) | no shot-type test around the extra-hit code (JS L11400-11500): every evaluated hit of any attack, AoE attacks included, gets Xata's Whisper and Toxic Lash | radial damage of slams, explode-on-death mods, Concealed Explosives and Nightwatch Napalm create extra hits (`W:Toxic_Lash` §Tips; `W:Extra_Hit` §Interactions) | E-14: direct and radial instances on the target; the hits of explode-on-death and proc-made attacks on the target trigger too | — |
| D-413 | Enraged (04) | tagged primary, secondary, melee and arch-gun; `base: 2, crit_chance: 2` on every weapon (JS L4966-4970) | Hysteria (Valkyr Talons) only, +3.50 damage and crit chance at rank 3 (`W:Enraged`) | game (§5.6) | — |
| D-414 | Maiming Strike (04) | `crit_chance_slide: 1.2` (JS L2343-2348) | +1.50 slide crit chance (`W:Maiming_Strike`; `Module:Mods/data`) | game (§5.3) | — |
| D-415 | Arcane Pistoleer (04, 06) | `WITH_COND ammoEff: 1` ("+102% Ammo Efficiency", JS L5080-5087) | infinite ammo for 12 s since Hotfix 44.1.3 (overview §1.1) | game: `06` infinite-ammo state | — |
| D-416 | Arcane Momentum (04) | `WITH_COND reloadTime: 1.5, charge_time: 1.5` (JS L5143-5150) | reload speed only (`M:Arcane`) | game (reload only) | — |
| D-417 | Burning Hate (04) | `vuln_status_damage: 1.2` unconditional (JS L205-209) | only for procs created after a Hate hit on a Heat-affected target (`W:Burning_Hate`) | gated (§5.3) | — |
| D-418 | Deadly Maneuvers (04) | `WITH_COND mult_crit_chance: 4` on every shot (JS L600-603) | headshots of the next 2 shots after a dodge (`W:Deadly_Maneuvers`) | gated, class (c) (§5.3) | — |
| D-419 | Pain Points (04) | `WITH_COND crit_chance_weakp: 6`: weak-point crit chance +6.00 (JS L96) | "+60% Weak Point Damage for 5s. Stacks up to 10x" on weak-point hits with primary fire (`Module:Mods/data`) | game: `sum_wp_dmg` +0.60 per stack (§5.3) | — |
| D-420 | Photon Overcharge (04) | `WITH_COND crit_mult: 0.9`: conditional (JS L2465) | "+90% Critical Damage" is an unconditional line; only the energy-orb line has a trigger (`Module:Mods/data`) | game: CD_rel +0.90 in every T-02 mode (§5.3) | — |
| D-421 | Dizzying Rounds (04) | `WITH_COND status_chance: 2`: conditional (JS L1204) | "+200% Status Chance" is an unconditional line; the stun line is the conditional one (`Module:Mods/data`) | game: SC_rel +2.00 in every T-02 mode (§5.3) | — |
| D-422 | Conditional augments with a cap (04) | Dreadful Killshot `base: 3.6, status_chance: 3.6` (JS L181), Sentient Surge 2.40 (JS L223), Critical Mutation 3.00 (JS L920), Primed Deadly Efficiency `base: 2.2` (JS L2426): no `WITH_COND`, so they apply even with conditions off | the values depend on current health (`W:Dreadful_Killshot`), active tendrils (`W:Sentient_Surge`), kills (`W:Critical_Mutation`) and a reload from empty (`W:Primed_Deadly_Efficiency`) | game: class (b) or (c) per §5.3; the cap only while the condition holds | — |
| D-423 | Hata-Satya (04) | `WITH_COND crit_chance: 5` (JS L674) | +0.012 relative crit chance per hit, capped at +5.00 at every rank, reset by a reload or by holstering (`W:Hata-Satya` rev 2657473) | game: an ordinary capped effect of 417 stacks (§5.3); `all_max` gives +5.00 | — |
| D-426 | Gladiator set and the combo multiplier (04) | – | two states of one page: 120 % to 720 % at 12× since 2026-12-23, 110 % to 660 % before (`W:Gladiator_Set` rev 2837361, 2723069) | the current page: `0.10·N·M(c)` (E-4.19); the older table is the alternative (OQ-451) | — |
| D-427 | Sentient bonus with both mods of a Sacrificial or Kinbound pair (04) | – | the pages print a table value (×1.65; ×1.70) and a note (+41.3 %; "x1.70 when both are equipped together") and do not say per mod or in total | Sacrificial +0.4125 per mod, Kinbound +0.70 in total, both flagged (E-4.25, OQ-415) | User (override of the flagged value) |

---

## 14. Open questions

| ID | Question | Current decision | Evidence that would settle it |
|---|---|---|---|
| OQ-401 | Stance CO ratio r_in: per hit or averaged over the input's hits? | same r_in on every hit of the input (waves with their own catalogue row excepted, OQ-444) | per-hit damage numbers of a multi-hit input (Gnashing Payara neutral) with CO and 2 external statuses vs without |
| OQ-402 | Shattering Frost: one fixed term while any Cold stack is present (`W:Decree` "affected by Cold Status"), only vs Frozen (CO Mechanic line 39 "+80% vs Frozen"), or per Cold stack (`W:Decree` "same behavior as Secondary Shiver")? Values per level | any Cold stack, fixed term; 0.80 / 1.60 / 2.40 (`W:Decree`) | Koumei archgun hits on targets with 1, 5 and 10 (Frozen) Cold stacks |
| OQ-403 | Are G_F members (Eclipse, falloff …) also left out of the CO part of the DoT seed on adding attacks? | yes (seed uses Y) | Slash tick of an adding hitscan with Galvanized Aptitude and Eclipse vs the two predictions |
| OQ-404 | Are Vauban passive and Navigator omitted from the adding CO term like Overdriver? | no (G) | adding attack with CO and 2 statuses on an incapacitated target, Vauban passive on/off |
| OQ-405 | (1) Adding CO on `two_bucket` melee projectiles: is the CO term multiplied by (1 + A_w)? (2) Bucket of Provoked, Absorb, Metamorphosis, Shooting Gallery on melee projectiles. (3) Melee projectiles that no page describes, Destreza's rapiers and Exodia Epidemic. (4) Do Eclipse and Garuda passive apply twice on Wolf Sledge's throw? | (1) yes: a verdict for Wolf Sledge (WF r442), assumed for glaives; (2) W; (3) `standard`, flagged, alternatives `universal_only` (other projectiles) and `melee_only` (rapiers, WF r378 second-hand); Exodia Epidemic `single_bucket`, alternative `universal_only`; (4) yes, inferred from the two buckets, alternative once | glaive throw with CO, Arachne on/off, 2 statuses; each projectile with Pressure Point alone and with Arachne alone; Wolf Sledge throw with and without native Eclipse at Strength 1 (×9 or ×3) |
| OQ-406 | (Closed 2026-11-24: register D-067 amended.) Spiteful Defilement bucket: `sum_cd_rel` or `sum_cd_abs` (`W:Phenmor`: "a +1x flat bonus to critical damage, calculated after percentage modifiers, similarly to Tenacious Bond")? | `sum_cd_abs` (D-067, `02` §4.3, §5.12) | Phenmor crit numbers with Vital Sense on/off against a target with 0 statuses |
| OQ-407 | (Stealth on rank-40 weapons is closed 2026-12-30: `1 + 0.15·rank`, `W:Finisher` §Stealth Attack, E-4.16.) Open: finisher crit term (`1 + SDB + CDM` vs `1 + SDB + k(CDM − 1)`); the "half elemental and physical" rule; whether valence weapons still deal half finisher damage | Stealth page crit form; halve E_t and P_t; M_valence = 1, because the page dropped the bug on 2026-12-29 ("seems to have been fixed"), alternative 0.5 | stealth finisher crit numbers; finisher numbers with one elemental mod; front finisher with a Kuva or Tenet melee weapon against an unarmored target |
| OQ-408 | (Closed: AC-03.) Maximum distinct statuses for CO | 20: 21 status types, Knockdown and Lifted exclude each other (`W:Condition_Overload_(Mechanic)` §What Counts As A Status Effect; `03` E-3.12) | – |
| OQ-409 | (Closed: AC-60, AC-114.) Behaviour of attacks without a catalogue entry | W6: `adding` 1.0, `wiki_assumed`, by the CO page's own rule for unlisted attacks; results from sheets and the checklist come before it (§2.5). Kuva Bramma's cluster contact is a reading (row 202) | none for the rule. Flagged attacks: `10` §3.4 |
| OQ-410 | (Closed.) Partial and quick shots (separate data attacks, `06` OQ-607): CO base | their own damage, ratio 1.0, unless a row says otherwise: Lanka "Partially Charged Shot" 200 → 850 = 200 × 4.25 (`PB22` Primaries r55, `PB23` Primaries r69) | – |
| OQ-411 | (Closed 2026-12-30.) Kulstar cluster ratio: 200/75 (2.667) or the printed 257 %? | 2.667: a reading of February 2022, 75 → 720, gives a base of 200 (`PB22` Secondaries r32: (720 − 75 × 3.2) / 2.4); `WF` r344 prints 267 %. The page's 257 % is a slip | – |
| OQ-412 | (1) Extra hits: Sonar applied again (`W:Sonar`) or forced 1× (`W:Extra_Hit`)? (2) (closed: overview E-14 amended) "one extra hit per pellet of a parent direct **or radial** instance on the target" (`W:Toxic_Lash` §Tips: slam radial damage, explode-on-death mods, Concealed Explosives, Nightwatch Napalm, "especially useful for … Ogris"; `W:Extra_Hit` §Interactions); D-412. (3) One extra hit per merged beam tick? | (1) forced 1× except Xata; (2) direct and radial instances (E-14 as amended); (3) one per merged tick | Toxic Lash numbers on an Ogris explosion and a slam; Toxic Lash on a Sonar spot; beam with multishot |
| OQ-413 | Does the DoT "+1" accumulator apply to extra-hit procs (Toxic Lash tick 39 vs 39.5)? | no | low-damage Toxic Lash tick |
| OQ-414 | Primary Debilitate: faction twice (D-073) or thrice (`W:Extra_Hit`), and what seeds its procs? | three times (D-073 as amended); seed per `03` (UNVERIFIED, `03` OQ-313) | Debilitate Heat tick with Primed Bane on/off |
| OQ-415 | Undocumented buckets or forms: Plunder (combining), Haste Mote and Redline (additive with mods), Eroding Rapids ("status vulnerability"), Shotgun Vendetta (additive with mods), Strain Infection total, Sentient bonus with both mods of the Sacrificial pair (default +0.4125 per mod, alternatives +0.65 per mod or in total) and of the Kinbound pair (default +0.70 in total, alternatives +0.70 or +0.4125 per mod) (§9, E-4.25; IGT-48), Mandonel field Radiation "(multiplicative)" | values and buckets as in §5 (A for "+X % damage") | per-item in-game tests or page updates |
| OQ-416 | (Closed 2026-12-30.) Smeeta Charm: floor 2.00 or +2.00 absolute? | floor: `W:Charm` §Notes "sets minimum Critical Chance on weapons to 200%. Weapons that already possess critical chance above this value remain unaffected"; Update 38 fixed it lowering higher chances | – |
| OQ-417 | Magnetize: does Strength multiply the factor (`max(1, 2.00·Str)`) or the bonus (`1 + 1.00·Str`)? (Closed 2026-12-30: the values that were missing are in §5.7; Strangledome is +1.00; Splinter Storm raises weapon damage; Dual Coda Torxica is a member of G, §3.2; the operator-only entry is at the end of §5.10.) | `max(1, 2.00·Str)` (Decision, UNVERIFIED) | IGT-24: Magnetize at 200 % Strength, ×4.0 or ×3.0 |
| OQ-418 | Octavia Amp value by sound level; Redline battery curve; Garuda passive kill rate | user inputs | page updates |
| OQ-419 | Melee Duplicate: can a duplicate trigger another? Does the duplicate see the parent's procs? Default ability priority when Toxic Lash and Xata's Whisper are both active. On that bug path, does the duplicated extra hit repeat the copied extra hit's value, type and proc? | no; in its CO count n and n_COL yes, in its debuffs no (it reads σ_S of the parent's shot, `03` §7.1, as `08` §4.2 does); first in the buff list; yes, value XH_e of the tier-1 parent, type e_xh and the E-4.14 status rule (E-4.15 bug path; this answers both parts of `08` OQ-811) | high-CC melee damage logs; Saryn with subsumed Xata; Simulacrum with Toxic Lash: compare the two Toxin numbers of a tier-1 crit and count the Toxin procs it adds |
| OQ-420 | (Closed: adopted as overview T-33, with T-37 for the caster of T-13 (Roar); T-14 … T-16 are always self-cast.) Toggles "derive Strength from build" (sum of the sources in §5.14, Parasitic Link multiplicative), per-buff caster Strength, and the self-cast Ability Duration Dur_e (§4.4) | adopted: T-33 `derive` (default since 2026-12-30) or `manual` (T-20 is the total); caster Str per ally buff = 1.0; Dur_e = 1.0; T-37 (Roar only) default `ally` | – |
| OQ-421 | (Closed 2026-12-30: adopted by T-18.) Covenant with weak-point ×4 and the 0.50 / 2.00 caps | T-18 mode `covenant`; Wrathful Advance has its own mode (AC-132) | – |
| OQ-422 | Mecha Empowered: per-aura stacking and mark uptime from the Mecha set count (N up to 4, the aura included) | `1 + 1.50` per aura; uptime duration/interval | timing of marks in game; damage numbers vs marked targets |
| OQ-423 | Tauforged Violet melee crit damage 0.375 or 0.37; Tauforged Topaz 0.015 per kill | 0.375; 0.015 | in-game arsenal readout |
| OQ-424 | Riven: does a spliced trait use the layout L? Can Damage roll negative? Is W computed in f32 before the product? | yes; yes; yes | riven range readouts from the in-game Riven Splicer and trait locking |
| OQ-425 | Vulcax: does the CO base of 1000 sit on the hitscan attack alone, or half on the explosion? `WF` r484 gives 100 % for the attack and 167 % for the whole shot, the pattern of the other hitscan explosions. (The part on Mausolon's "5x" note is closed: factor 5, EC-04-20.) | ρ_co 2.0 on the hitscan attack, `none` on the explosion (UNVERIFIED); alternative ρ_co 1.0 on the attack and the parent's base (5.0) on the explosion, directly hit target only, with the same total | per-instance damage numbers (research finding R3-RB-07) |
| OQ-426 | (Mostly closed 2026-12-30: mode per attack from the page's table, radius R_read, rules C1 to C5 of `10` §3.4.) Primary Compression: no published number shows that a direct hit profits, that the CO part is left out, or that Stahlta's automatic fire gets nothing; the mode of a row that prints a bonus without a behaviour word (Vectis Incarnon) | as §3.1: yes, by the row labels and a sheet verdict; left out, by the CO page; nothing; by the parent | checks only: CS-T06, CS-T08, CS-T09 of the in-game test list |
| OQ-427 | Accuracy of E-4.9 against MC. (Closed 2026-12-30: the timers of Conjunction Voltage, Primary Crux, Melee Exposure and Split Flights are `shared_lose_all`, by the four pages, §4.2.) | E-4.9 | MC vs EV comparison (`08`) |
| OQ-428 | (Closed.) (a) ρ_co ≠ 1 on `multiplying` rows (Tenet Agendus 0.2): adopted, with the combo multiplier omitted from the CO part (AC-67). (b) A weaker CO term on pellets created by multishot (Tenet Detron): withdrawn; those pellets have another base damage (AC-64) | E-4.3; TV-04-34, TV-04-35, TV-04-49 | IGT-42 and IGT-57, checks only |
| OQ-429 | (Closed: AC-60.) Default for hitscan explosions without a row | `adding` on the directly hit target (W3, `stated`); ratio 1.0 by the page's rule for unlisted attacks (W6, `wiki_assumed`), alternative the parent's hitscan base, which every listed one follows except the Incarnon radials (§2.9) | – |
| OQ-430 | Sonar on DoT: `W:Damage_over_Time` line 171 ("only increase damage of the initial hit, not the resulting proc damage") vs `W:Sonar` line 25 ("DoTs … will have their damage calculated on the resulting damage if proc'd from a hit that hits a Sonar weakspot"); `F:buffs` §1.16 sides with `W:Sonar`. Owner of the rule: `03` / overview E-13 | (Closed 2026-11-24: overview D-095 adopts `W:Sonar` L25-26; Part_dot = Part, DoTs inherit Sonar spots; Detect Vulnerability by analogy, `03` OQ-312.) | Slash tick from a hit on a Sonar spot vs on the same part without Sonar |
| OQ-431 | (Closed: adopted in overview 6.2.) Add class (u) "user-enabled buff" to overview 6.2: ability buffs, vulnerabilities, squadmates' auras, focus, companion and squad buffs enabled in the scenario apply in every T-02 mode with their user inputs (§4.1) | adopted | matches overview T-13 … T-19 |
| OQ-432 | Timing-stat effects with random triggers under `simulated`: constant user uptime (`06` §5.9, default 1) or the E-4.9 steady state iterated to a fixed point with the fire rate (at most 20 iterations, relative tolerance 1e-6)? | user uptime, aligned with `06` (`06` OQ-621 owns the conflict with overview 6.2) | manager decision; `08` MC-vs-EV comparison of Arcane Velocity on a pistol |
| OQ-433 | Do earlier pellets' Cold procs count for a later pellet's Secondary Shiver term (CO rule) or not (sibling-debuff rule of CD-04)? | they count (E-4.1, E-4.2) | Shiver shotgun pellet numbers on a fresh target |
| OQ-434 | (Closed 2026-12-30: void.) It asked for a switch on register row D-060; parity with the inspiration is out of scope. n_COL always comes from the target state | – | – |
| OQ-435 | Ripper's Wail: decay rate of the Heat bonus (page: "?%/s") and whether the bonus raises Heat DoT | user value; raises DoT (U38 rule for elemental augments) | timed Heat readouts after the last Backbeat; Heat tick with and without the buff |
| OQ-436 | Secondary Enervate hit units: does an extra hit in the same game tick as its parent count as a separate hit? Do projectiles of one shot always register once on a single target? | separate hit; once per shot | Enervate stack counter with Xata's Whisper on and off; shotgun-sidearm projectile weapon |
| OQ-437 | Proposed toggle "finisher mode" (off / stealth / back / front / universal); is q'_t quantized on the 1/32 grid with halved bonuses? | proposal; quantized | manager decision; finisher numbers with one elemental mod |
| OQ-438 | Deadly Maneuvers: factor ×5 (rank table "+400%", inspiration `mult_crit_chance: 4`) or ×6 (page example 108.14 % → 648.84 %)? Overview 6.3 now names Deadly Maneuvers as the game source of `mult_crit_chance` | ×5 | Magnus headshot crit numbers after a dodge |
| OQ-439 | (Closed 2026-12-30.) Does the Mecha Empowered aura count towards the Mecha set count? | yes: Update 45 "Fixed Mecha Empowered not counting toward the Mecha Set Bonus"; it is newer than the bug line on the aura's page | – |
| OQ-440 | Grave Spirit vs Doomed targets: does +1.00 × Str replace or add to the +0.50 × Str? | replaces | Dagath crit numbers on a Doomed and a non-Doomed target |
| OQ-441 | Melee Afflictions seed: does the Proc MBD include the source hit's CO term and `G` members? Is the trigger table (Overguard, frozen) current? | no; yes | Afflictions tick numbers with Condition Overload on and off |
| OQ-442 | Dread Incarnon form (row 36, `multiplying`) below 50 % health: does Hitman's Opportunity multiply `B_ref` (perk note "ignores the base damage increase from the same perk", read as covering both forms), is the flat excluded from the whole CO factor, or does the general multiplying rule (flat included, from the Kunai GunCO measurement) apply? | `cond_flat_excluded`: only Hitman's Opportunity multiplies `B_ref` (E-4.3; TV-04-44); UNVERIFIED. `WF` r69 confirms only that the perk adds to CO on this form | Dread Incarnon form hits on a target below and above 50 % health, with and without Galvanized Aptitude and 2 external statuses |
| OQ-443 | Forms the sources leave open for the entries added in review (§5.3, §5.6): Necrophagic Vigor duration; waveform of Flux Overdrive's second factor (its mean over a burst); random-status distribution of Amanata Pressure and Higasa Serration; Sentient Barrage bucket; Styanax rounding; Mesa additivity; Banshee Puncture uptime. (Closed 2026-12-30 by the wiki pages cited in §5.3: Hata-Satya bucket and cap, Dreadful Killshot steps and health, Pain Points timer, Flux Overdrive buckets, Sentient Surge's 4 tendrils, Unseen Dread bucket. Void: Final Tap and Triple Tap are Conclave-only, `09` E-9.72.) | as stated in each row (UNVERIFIED) | page updates; arsenal and in-mission readouts |
| OQ-444 | Exalted Blade family waves (rows 188-189, `07` OQ-741): (a) the page measured "Light Waves" (adding, 2.0) and "Heavy Waves" (multiplying) on Exalted Umbra Blade only; do they hold for Exalted Blade and Exalted Prime Blade, whose data is identical, or do those take the page's default (D6)? (b) Does the stance r_in (Exalted Blade 1.22-1.30) also multiply the CO term of a light wave that has its own row? | (a) all three (rows list them; Decision, UNVERIFIED); (b) no, r_in = 1 on a row-covered wave (`07` E-7.21) | Neutral input 1 wave (300 %) with Condition Overload and 2 external statuses, Str 1, no other mods, point blank, on Exalted Blade and on Exalted Umbra Blade: 3,150 (rows, r_in 1), 3,822 (r_in·ρ_co), 2,286 (D6 with r_in 1.28) (TV-04-46, `07` TV-07-22) |
| OQ-445 | Zylok and Zylok Prime "Incarnon Form Radial Attack" (row 148): does CO scale from the blast's own base (600, 700) or from the direct hit's (400, 500)? The page's row says own base but mixes the two variants in its listed damage; the WFCD list and `RA38` say the direct hit's | own base, ρ_co = 1, `conflict`, flagged; alternative ratio 0.667 (Zylok) and 0.714 (Zylok Prime) | IGT-58: Zylok Prime blast on the directly hit enemy, Galvanized Shot at 3 stacks, 2 statuses, flat subtracted: 2,380 (own) or 1,900 (direct hit) |
| OQ-450 | When do the buffs that no page describes (`str_read = unknown`, §4.4) read Ability Strength? Neither `W:Snapshotting`, whose list is "not comprehensive", nor their own page says it | `str_read = unknown`: one build Strength for the window, `guess` (§4.4) | cast each buff during Energy Conversion or Growing Power and read the arsenal or HUD value after the bonus has ended |
| OQ-451 | Gladiator set: does the bonus count the full combo multiplier (table of 2026-12-23) or one tier less (table until rev 2723069)? | full, `0.10·N·M(c)` (E-4.19) | IGT-83; at 1× combo one Gladiator mod shows whether the bonus is +10 % or 0 |
| OQ-446 | Charged shots of Daikyu, Opticor and Opticor Vandal: does CO scale from the full charged damage (readings of 2022 and 2023) or from half of it (later wiki texts that name no test)? | ρ_co = 1.0, `conflict`, flagged; alternative 0.5 (rows 215 to 217, §2.7) | T-5 and T-6: with Serration, Galvanized Aptitude and 2 statuses, Opticor 4,250 or 3,450 (TV-04-53) |
| OQ-447 | Attacks whose sources disagree or are second-hand: (a) Ballistica and Rakta Ballistica Incarnon form, multiplying or adding; (b) Vondar "Alternate Fire", none or adding, and "Primary", adding or multiplying; (c) Scyotid's listed 40-damage hit, none or adding | the first value of each, flagged, the second stored as the alternative (rows 236, 237, 243, 244) | (a) IGT-59 (6,963.2 or 3,584); (b) IGT-60; (c) no test planned yet: Hornet Strike, Galvanized Shot at 3 stacks and 2 statuses on the 40 give 128 (none) or 224 (adding) |
| OQ-448 | Do arch-guns behave in Archwing missions as in atmosphere, where they were tested? Corvas does not, but its two records also differ in `ShotType` | yes, when the `ShotType` agrees; `inferred`, flagged (§2.11) | no test planned yet: one multiplying arch-gun (Velocitus) and one adding (Fluctus) in an Archwing mission with Secondary Shiver, before and after Cold stacks |
| OQ-455 | Shotgun Chipflip: on which side does the explosion of a pellet count (weak point or not), and how do beam shotguns with few beams (Convectrix) reach the count? | the location of the pellet; beams always meet the condition at rank 5, by their number below it (E-4.27) | Astilla with 2 pellets aimed at the head: which buff icon appears; Convectrix without multishot with the arcane at rank 0 and rank 5 |
| OQ-456 | Weak-point mods of Update 45 (Focus Fire, Overkill, Crack Shot, Exploitation, Death Sender, Final Mercy): (a) does the head weight 1.5 of `02` E-2.10 apply, and (b) do they add to Primary Acuity? The pages of these mods say only "weak point damage" | bucket ΣWP with its head weight, additive (UNVERIFIED for these mods), as `W:Enemy_Body_Parts` §Weak Point Hits has it for "any "weak point damage" bonuses" (rev 2839221) | (b) IGT-78. (a) has no IGT number: Focus Fire alone at rank 5, non-critical, on a MOA without shields. Head (P 1) against body (P 1): ×3.70 with the head weight, ×2.80 without; rear (P 3, weak point but no head): ×4.80 either way. Exploitation alone at rank 3, non-critical, on a Heavy Gunner below its Mercy threshold: head (P 3) against body (P 1) ×7.50 or ×6.00 |
| OQ-457 | Is Cascadia Empowered outside every member of G? The page names damage, elements, crit, Synth Charge, Eclipse and Garuda's passive as without effect, not Secondary Surge, Mecha Empowered or Vauban's passive | outside all of G (inference) | a pistol with Cascadia Empowered: the size of the extra number with and without Secondary Surge at ×8 |
| OQ-458 | Exodia Force: one 50 % roll per proc or per hit that applies a status, and is the falloff to 6 m linear? | per proc; linear | a zaw with a status chance above 200 %: blasts per hit; the blast number on an enemy at 0, 3 and 5 m |
| OQ-459 | Fired Up: at which place does its Heat enter the combination order of a robotic weapon that already has two or more element mods? The page says only that it combines | after the weapon's own mods, before the innate group (position 10 of `01` §4.10.1) | Sentinel weapon with Toxin and Electricity mods, before and after 20 stacks: status types it applies |
| OQ-460 | Forms that no page states: Primal Forces (element, combining, scope), Koumei's passive (rate, types), Zid-An Asheir (relative or absolute; hit or kill), Blazing Glory (combines with modded elements?), Elusive Retribution and Penance (additive with mods?), Razorwing Blitz (does its duration scale with Duration or Strength?) | no number for the first two; Asheir SC_rel on hit; Blazing Glory non-combining; the next two additive; Duration | IGT-28 for Asheir and Blazing Glory; the others: arsenal or HUD values with and without the buff (no IGT number yet) |
| OQ-461 | Coda Bassocyst "Alt-Fire" "Inconsistently benefits from damage vulnerability": which debuffs of §5.7 besides the ones the page names reach the mite? | all of them, except Beguiling Lantern | mite tick with and without Mass Vitrify, Reap, Petrify (no IGT number yet) |
| OQ-462 | Do the vulnerabilities whose page is silent reach shields and overguard (Webbed Embrace, Demonium, Hakchum, Rage, Reap and the others marked `guess` in §5.7)? `W:Overguard` says "applies normally", the Update 37 list names only eight | no: health only | IGT-22 for Webbed Embrace and Demonium; the same shot with the others |
| OQ-465 | Slot `magazine_element`: does Reconifex Active Reload yield to Resupply and Demonium, or do both extra hits appear? Does Sangodae share the slot? | Reconifex yields; Sangodae separate (both `guess`) | IGT-27 (Sangodae with Resupply Heat); Reconifex after a perfect reload with Resupply Cold and with a Demonium rune: count the extra hits |
| OQ-466 | Toxic Lash on a target with Spores: do both extra hits count for on-hit effects? Does Melee Duplicate copy one of them or both? | both count; one | Secondary Enervate counter on a Spore-infected target; count the Toxin numbers of a yellow melee crit |
| OQ-467 | Takedown: is the pulse taken from the damage after or before armor? Is it multiplied by Viral or a vulnerability again, and does a pulse feed the next one? Does innate damage reduction count a second time on the target that was hit, and do class or status reduction, attenuation or M_dps act on the pulse? | after armor (`W:Update_45:_Tau`, Hotfix 45.0.3: "no longer doubly mitigated by enemy armor"); no; no; innate reduction twice, the others only inside the hit (§6.7) | IGT-26, once more with 10 Viral stacks on the target, and the pulse after a second without own damage; once more on an enemy with innate reduction and no armor or its armor stripped: pulse over displayed damage at Str 1 is 0.50 · (1 − `innate_dr`) or 0.50 |
| OQ-468 | Do Toxic Lash, Xata's Whisper, Resupply, Silken Stride, Demonium, Gastroparesis and Reconifex see the procs of their own parent hit, as Sangodae does? | no (`xh_sees_parent_procs = false`, `guess`) | IGT-21 |
| OQ-469 | Resupply: does a second pack of another element, looted after the first shot, add a second extra hit ("can gain an additional bonus", `W:Resupply` rev 2823131), and how many can run together? | not modelled: one element in BI-03 | Resupply Heat, fire once, loot a Cold pack: count the extra hits and their types |
| OQ-470 | Weapon passives whose page names a number but not its bucket (§5.12): (a) Ekhein's +80 % damage and the +250 % of Vinquibus (Melee): additive with Pressure Point? (b) Volnus with Gara: Slam Damage or a factor of its own? (c) Amanata's "Final" bonuses: added after mods? (d) reload, attack-speed, crit-damage, multishot and status-duration passives without a statement (Velox, Zhuge Prime, Tenet Spirex, Nagantaka, Evensong, Cantare, Harmony, Afentis, Pandero, Ekhein, Pennant, Coda Motovore, Vadarya Prime, Brokk skin): additive with the mods of that stat? (e) the magazine rounds of Knell and Phantasma: before or after magazine mods? (f) Ack & Brunt: 17.5 % of the weapon's damage or of the blocked damage? (g) Vinquibus (Primary): infinite ammo or capped efficiency? | (a) A; (b) ΣSlam; (c) CC_abs, SC_abs, A_sd; (d) additive; (e) after (Mag+); (f) of the weapon's damage; (g) infinite ammo | (a) Ekhein with Primed Pressure Point, a light hit before and after a heavy hit: ratio 3.45/2.65 = 1.302 (additive) or 1.8; (b) Volnus on Gara with Seismic Wave, slam ratio with and without Gara: 4/3 or 2; (e) Phantasma on Revenant with a +30 % magazine mod: 18 or 20 rounds in the arsenal; the others in the same way with one mod of the stat |
| OQ-471 | Weapon pages against other numbers: (a) Corufell Prime "Innate 1.5x Heavy Attack Wind Up Speed", while the weapon data give `WindUp` 1.3 as for the Corufell: is the 1.5 still to be applied, and is it additive with wind-up mods? (b) sprint reload of Acceltra (+25 %, page: 2 s → 1.75 s), Acceltra Prime (1.6 s → 1.4 s), Akarius (+50 %, 3.4 s → 2.55 s) and Akarius Prime (2.4 s → 1.8 s), and of the Acceltra pair with Gauss (+50 %, 1.5 s and 1.2 s): the seconds are the reload time cut by half the percentage, not divided by 1 + RL | (a) applied, ΣWU +0.50; alternative none; (b) the percentages, which the pages print twice, as RL: 1.6 s, 1.28 s, 2.27 s, 1.6 s; with Gauss 1.33 s and 1.07 s; alternative the page's seconds | (a) time from the input to the shot, Corufell against Corufell Prime without mods: 1.3 s for both, or 0.867 s for the Prime; (b) film a sprint reload of an unmodded Akarius: 2.27 s or 2.55 s |

---

## 15. Test vectors

Computed with `python3` (f64; numpy f32 where marked). Unless stated: G = 1, F = 0, Part = 1, k = 0, T-02
`all_max`, T-05 `manual(n)` with the n given, no Incarnon flat. Outputs are Y (E-4.3) or the stated quantity.

**TV-04-01: the three behaviours.** B' = B_ref = 100, A = 1.65, b_co = 0.8, n = 3 (C = 2.4), G_F = 1, ρ_co = 1.
Expected Y: adding **505.0**, multiplying **901.0**, none **265.0**.

**TV-04-02: G_F (Eclipse).** As TV-04-01 with Eclipse 2.0 at Str 1 (G_F = 3). Expected: adding **1035.0**,
multiplying **2703.0**.

**TV-04-03: Incarnon flat.** B_ref = 100, X = 28 (B' = 128), A = 2.2, b_co = 1.2 (Galvanized Shot, 3 stacks),
n = 3 (C = 3.6). Expected: adding **769.6**; multiplying (flat included) **1884.16**.

**TV-04-04: bow.** Paris "Charged Shot": B' = B_ref = 320, ρ_co = 0.5, A = 1.65, b_co = 0.8, n = 2 (C = 1.6).
Expected adding **1104.0** (naive `320 × 4.25 = 1360`). Paris "Uncharged Shot" (separate data attack, D6):
B' = 160, ρ_co = 1: **680.0**.

**TV-04-05: child projectile.** Kuva Zarr child bomb: B' = B_ref = 15, ρ_co = 50/15, A = 1.65, C = 1.6. Expected
adding **119.75**.

**TV-04-06: hitscan AoE.** Opticor charged radial: B' = B_ref = 400, ρ_co = 2.5, A = 1.65, C = 1.6. Expected:
directly hit target **2660.0**; any other target (`none`) **1060.0**.

**TV-04-07: sequential pellets (MC rule).** B' = B_ref = 100, A = 1.65, b_co = 0.8 (Aptitude, 2 stacks), one shot of
3 pellets, fresh target, every pellet applies one new status type. Expected Y per pellet: **265.0, 345.0, 425.0**;
sum **1035.0** (`W:Galvanized_Aptitude` §Notes).

**TV-04-08: sequential pellets (EV of the rule E-4.2, computed as `08` E-8.10).** Fresh target (nothing present),
SC = 0.5, two status types with w = (0.25, 0.75), no forced procs, no Encumber, MS = 2.6 (pellets 0 and 1 certain,
pellet 2 with weight 0.6), b_co = 0.8, B' = B_ref = 100, A = 1.65. Expected: per-pellet A_s (`02` E-2.18) =
(0.125, 0.375); E[n_0] = 0, E[n_1] = **0.5**, E[n_2] = **0.84375**; E[Σ_j C_j] = **0.805**; E[Σ_j Y_j] =
**769.5** (`265 + 305 + 0.6 × 332.5`).

**TV-04-09: full pipeline with CO (extends overview section 3.8).** Braton Prime normal attack (IMP 1.75, PUN 12.25,
SLA 21; B' = B_ref = 35), Serration A = 1.65, Galvanized Aptitude 2 stacks (b_co = 0.8), T-05 `manual(2)` (C = 1.6),
Infected Clip + Stormbringer (q = 2/32, 11/32, 19/32, 58/32 for IMP, PUN, SLA, COR), Primed Bane F = 0.55, Point
Strike and Vital Sense (CDM = Q(2.0)·2.2 = 4.4010747, f32 quantization), target Lancer level 100 Steel Path
(A0 = 1355, 1 − DR = 0.362426, φ IMP 1.5, COR 1.5). Adding (default):
- Y = 35 × 2.65 + 35 × 1.6 = **148.75**
- W per type (k = 0): IMP **14.410156**, PUN **79.255859**, SLA **136.896484**, COR **417.894531**; H_w = **648.457031**;
  k = 1: **2853.907862**
- armored health, k = 0: IMP 7.833933, PUN 28.724422, SLA 49.614910, COR 227.184063, sum **313.357328**; k = 1 sum
  **1379.109021**
- Slash DoT seed (E-4.7) **230.5625**; tick with "+1" (E-13, c_k inside the seed, `03` E-3.4, E-3.5):
  `(230.5625 + 1) × 0.35 × 1.55` = **125.622656** (k = 0), `(230.5625 × 4.4010747 + 1) × 0.35 × 1.55` =
  **551.029617** (k = 1; the superseded form with the "+1" scaled by c_k gave 552.874700)
- Xata's Whisper 0.26 on the k = 0 pellet: XH **261.328184**, on armored health **94.712252**
- T-04 on (multiplying): Y = **241.15**, H_w = **1051.263281**, armored sum **508.007527**

**TV-04-10: stance ratio (E-4.6).** B' = B_ref = 200, S_j = 1.5, A = 1.65, b_co = 0.8, n = 4 (C = 3.2). Expected Y:
r_in = 0.36 (Gnashing Payara neutral) **1140.6**; r_in = 1 **1755.0**; r_in = 2.33 (Mountain's Edge heavy)
**3031.8**; r_in = 0.40 (stanceless Dual Daggers heavy, H_j = 1.5, X = 0: the class's shared Heavy column, `07` E-7.21)
**1179.0**.

**TV-04-11: extra hits (E-4.13, E-4.14).**
- Toxic Lash 0.30 on a gun hit of 100 base with Infected Clip (E_TOX = 0.9, F = 0): XH = **57.0**; Toxin tick
  `57 × 0.5 × 1.9` = **54.15** (`W:Extra_Hit` §Notes). The same proc created after a Burning Hate hit (V_sd,p =
  1 + 1.20, `03` §9.8, E-3.4): tick `57 × 0.5 × 1.9 × 2.2` = **119.13**. Tick count with SD = 0 and Saryn as the
  frame (passive counted once in SD = 0.25): `floor(6 × 1.25 + ε)` = **7** (counting the passive twice would give 9).
- Toxic Lash on melee (p = 0.60), H_w = 1000, F = 0.3: XH = **780.0**; tick (E = 0, A_sd = 0) `780 × 0.5 × 1.3` =
  **507.0**.
- Xata's Whisper 0.26, parent 100 base, A = 1.65, k = 1 with CDM 2.0, F = 0.3: body H_w = 689, XH = **232.882**;
  head (Part = 2): H_w = 1378, XH = `1378 × 0.26 × 1.3 × 2` = **931.528**.

**TV-04-12: stealth (E-4.16).** CDM = 3.0, h = 1. Maximum rank 30, rank 30: SDB = 7, c_0 = **8**, c_1 = **10**, c_2 =
**12**; rank 15: SDB = 4, c_0 = 5, c_1 = 7; rank 0: SDB = 1, c_0 = 2. Maximum rank 40: rank 30 gives SDB = **5.5**, c_0 =
**6.5**, c_1 = **8.5**; rank 40 gives SDB = **7.0**, c_0 = **8**.

**TV-04-13: riven value (E-4.18, f32).** Rifle Critical Chance (b = 0.016666), rank 8, layout 2+1 (L = 1.2375):
u = 0 → **2.0046701**, u = 0.5 → **2.2274113**, u = 1 → **2.4501524**. Rank 0, u = 0.5 → **0.24749011**. Faction
(b = 0.005), rank 8, 2+0 (L = 0.99): u = 0.5 → v = **0.5346** (×1.5346), u = 0 → 0.48114002, u = 1 → 0.58806.
Rifle Damage negative (b = 0.0183333, L = −0.495), u = 0.5 → **−0.98009825**.

**TV-04-14: condition state machine (E-4.8, E-4.9).**
- Galvanized Shot, 3 stacks at t = 0, no further kills (`shared_lose_one`, D = 14 s): stacks at t = 0, 13.9 → 3
  (b_co 1.2); t = 14, 27.9 → 2 (0.8); t = 28, 41.9 → 1 (0.4); t = 42 → **0**.
- Galvanized Scope stacks gained at t = 0, 1, 2, 3, 4 (`independent`, 12 s): at t = 12.5 → **4** stacks; with the
  weak-point-hit part active, CC_rel = 1.20 + 4 × 0.40 = **2.80**.
- Single stack, refresh: λ = 0.075 /s (Arcane Rage: 0.5 headshots/s × 0.15), D = 24 s → E[value]/v =
  `1 − e^(−1.8)` = **0.834701**.
- `shared_lose_one`, m = 3, g = 1, λ·D = 0.5: stationary post-event π = (0.426882, 0.276927, 0.296191) for k = 1, 2,
  3; time-average E[stacks] = **0.985851** (three Monte Carlo runs of 3 × 10^6 Poisson events each gave 0.98408 to 0.98647).
- `independent`, m = 5, λ·D = 3.0: E[min(N, 5)] = **2.865379**.

**TV-04-15: Primary Compression (E-4.24) on the rocket impact of Acceltra (catalogue row 1, adding, ρ_co = 26/35).** The
impact reads the modded radius of its explosion, R_read = 4.0 m, and takes its mode, `multiplicative`. Rank 5: b_pc =
1.00 × 0.8 × 4.0 = **3.20**. B' = 35, B_co = 26, A = 1.65, C = 1.6, G_F = 1 + 3.2: Y = `35 × 2.65 × 4.2 + 26 × 1.6` =
**431.15** (without the arcane **134.35**; if the bonus reached the CO part too, 564.27). With Primed Firestorm R_read = 5.76
m: b_pc = **4.608**, Y = **561.742**. Ammo efficiency at 4.0 m: 0.055 × 3.2 = **0.176**.

**TV-04-16: Primary Plated Round (§5.4).** Mag 25, empty reload: A += **1.677051**; Mag 40 empty: **2.121320**;
Mag 80 with 40 left: **1.5**; Mag 120 with 80 left: **1.224745** (`W:Primary_Plated_Round` values 167.71 %, 212 %,
150 %, 122 %). A bow, a battery weapon or a kitgun with Pax Charge: **0**, in every T-02 mode.

**TV-04-17: Secondary Shiver + Galvanized Shot.** Pistol B' = B_ref = 100, Hornet Strike A = 2.2, 10 Cold stacks,
Galvanized Shot 3 stacks, n = 4: C = 0.45 × 10 + 1.2 × 4 = **9.3**; adding Y = **1250.0**; multiplying (Cyanex-type)
**3296.0**.

**TV-04-18: auras, shards, melee projectiles.**
- Coaction Drift: own Steel Charge on oneself 0.60 × 1.15² = **0.7935**; on an ally without Coaction Drift **0.69**;
  Corrosive Projection worn with Coaction Drift **0.207**.
- Violet Electricity (E-4.12): two Tauforged Violet + three Crimson **2.40**; one Tauforged Violet alone **0.60**;
  two Tauforged Violet **1.50**; five Tauforged Violet **6.00** (all four are `W:Violet_Archon_Shard` §Tips examples);
  five normal Violet **4.00** (derived from E-4.12).
- Two-bucket melee projectile (Exodia Contagion, multiplying, C = 0): zaw base 200 × 2, A_m = 1.2 (Pressure Point) +
  2.75 (Vex Armor), A_w = 1.5 (Arachne) + 2.75 (Vex Armor): Y = `400 × 4.95 × 5.25` = **10395.0** (`F:addmul` §12).

**TV-04-19: Xata's Whisper on a Blast detonation (E-4.13a; `W:Xata's_Whisper` line 48).** Gun 100 base, Thermite
Rounds 0.6, Rime Rounds 0.6, Stormbringer 0.9, Primed Bane F = 0.55, p_xh = 0.26. Hit `100 × 3.1 × 1.55` = **480.5**;
Xata on the hit `0.26 × 480.5 × 1.55` = **193.6415**; detonation H_det = `0.3 × 100 × 1.55²` = **72.075**; Xata on the
detonation `0.26 × 72.075 × 1.55 × 3.1` = **90.043298** (the superseded Blast-only factor 1 + 1.2 gave 63.901695).

**TV-04-20: Peacemaker (§3.2; `W:Peacemaker` example).** Rank 3, Intensify (Str 1.3), Hornet Strike A = 2.2,
Convulsion E = 0.9, 8th burst: `50 × (1 + 1.5 × 8/20) × (1 + 1.5 × 1.3 + 2.2) × 1.9` = **782.8**; burst ≥ 20:
**1223.125**. Ramp factor of the first burst **1.075**; shot index i = 2 (0-based, third shot) is burst 2: **1.15**.

**TV-04-21: Secondary Enervate (E-4.21).** Rank 5, hitscan, one pellet per shot, no Vigilante, no extra hits,
x = modded CC before Enervate. Long-run mean CC per hit `E[S]/E[L]` (engine), mean units per reset cycle `E[L]`, and
the wiki AFCC (`E[S/L]`):

| x | engine `E[S]/E[L]` | `E[L]` | `E[S/L]` | wiki AFCC |
|---|---|---|---|---|
| 0.5 | **1.279708** | 16.491691 | 1.274585 | 1.2745 |
| 1.0 | **1.531938** | 11.491691 | 1.524585 | 1.5245 |
| 1.5 | **1.831333** | 7.5 | 1.825000 | 1.8250 |
| 2.0 | **2.250000** | 6.0 | 2.250000 | 2.2500 |

**TV-04-22: Melee Doughty (§5.4, `02` E-2.5a; `W:Melee_Doughty` example, rev 2839281).** Destreza Prime (IMP 20.4, PUN
119, SLA 30.6), Auger Strike +1.8 Puncture, Drifting Contact +0.4 SC, Weeping Wounds at 12× (+4.4 SC): share
`333.2/384.2` = 0.867257, SC = `0.2 × 5.8` = 1.16; `10 × 0.867257 × 1.16 × 1.0` = 10.060177 → **+10.1** (CD_abs). With
+1.2 Puncture, the value of Auger Strike before Update 45: share `261.8/312.8` = 0.836957, 9.708696 → **+9.7**. Both
agree with `02` TV-02-14.

**TV-04-23: Arcane Bellicose (§5.5).** Max health 2480 → **+0.60**; 2479 → **+0.59** (round(59.496) = 59); 2980 →
**+0.72**; 3500 → **+0.72** (cap).

**TV-04-24: Secondary Surge (§3.2).** 300 energy left after each cast, rank 5: one cast **×2.5**; three casts **×5.5**;
five casts **×8.0** (capped at +7.00). Rank 0, three casts: **×3.0** (cap +2.00). The factor applies to every pellet
of the next shot and is then consumed.

**TV-04-25: Double Tap (§3.2).** Multishot 3, every pellet hits: shot 1 (H = 3) **×1.4**, shot 2 (H = 6) **×2.0**,
shot 3 (H = 9) **×2.6** (the page's +40 %, +100 %, +160 %); H ≥ 21 and `all_max`: **×5.0**.

**TV-04-26: Melee Afflictions (E-4.20).** Single-source melee weapon, B' = 100, A = 1.65, F = 0.30, A_sd = 0,
non-crit body procs; SLA and TOX present; E_TOX = 0.9 on the melee weapon; rank 5. MBD per proc **344.5**;
H_aff = `(344.5 + 344.5) × 1.3` = **895.7**; new Slash tick `895.7 × 0.35 × 1.3` = **407.5435**; new Toxin tick
`895.7 × 0.5 × 1.3 × 1.9` = **1106.1895**; 6 new stacks of each.

**TV-04-27: riven input conversion (§8.2).** Card ×1.535 Grineer → v = **0.535**; ×0.85 Corpus → **−0.15**; +150.3 %
Critical Chance → **1.503**; +2.7 m Punch Through → **2.7**; +21 Initial Combo → **21**; +33.1 % Ammo Efficiency →
formula value **−0.331**, ammo-efficiency bucket **+0.331**. E-4.18 in f32 for the riven side: a spliced Corrosive
(b = 0.01) on a 2+1 rifle riven, rank 8, kept u = 0.7 → v = **1.3899601** (card +139.0 %); a negative faction trait
(b = 0.005, L = −0.495), rank 8, u = 0.5 → v = **−0.26730001** (card ×0.73).

**TV-04-28: Melee Duplicate EV (E-4.15).** Instances per parent `1 + p_dup·P(k = 1)`, p_vig = 0: rank 5, CC 0.6 →
**1.6**; rank 5, CC 1.4 (P(k = 1) = 0.6) → **1.6**; rank 5, CC 2.5 → **1.0**; rank 0, CC 0.6 → **1.15**. Bug path
(E-4.15, OQ-419; same inputs as `08` TV-08-28): melee hit with H_w = 100 at k = 0, F = 0, CC 0.6 (k ∈ {0, 1}),
CDM 2.0 (E[c] = 1.6), rank 5, Toxic Lash on melee p_xh = 0.60: melee copies **0**; Toxic Lash extra hits and forced
Toxin procs per parent **1.6**; the parent's extra hit `0.6 × 100 × 1.6` = **96.0**; the duplicated extra hit
`0.6 × (0.6 × 100 × 2.0)` = **72.0**; expected extra-hit damage **168.0**.

**TV-04-29: `fixed` CO base with Strength (row 184).** Noctua primary fire, Str 2.0 (B' = 250 × 2 = 500), A = 0,
C = 2.4: adding with B_co^abs = 200: **980.0** (a Strength-scaled base `0.8 × 500` would give 1460.0).

**TV-04-30: `co_omit = {combo}` (row 151).** Argo & Vel "Heavy Attack Glaive": B' = 200, ρ_co = 1/3, A = 1.2,
A_w = 0, M(c) = 12, C = 1.6: `200 × 2.2 × 12 + (200/3) × 1.6` = **5386.666667** (with M(c) in G instead: 6560.0).

**TV-04-31: child projectile on the parent's base (row 202).** Kuva Bramma "Cluster Bomb Contact": B_ref = 49, ρ_co =
187/49 = 3.816327, A = 1.65, C = 1.6: `49 × 2.65 + 187 × 1.6` = **429.05**. Wrong parents: ratio 1.0 (W6 without the row)
208.25; the explosion the data links to (839) 1472.25.

**TV-04-32: `co_dot_mode` (E-4.7).** Tysis normal attack: B' = 49, A = 2.2, C = 1.6: hit Y = **235.2**; status-DoT
seed (exclude, F = 0, G = 1) = **156.8**. Pox "Poison Cloud" tick (row 130, `per_tick`): B' = 20, B_co = 2.5 × 20 =
50, A = 2.2, C at the tick 1.6: Y = **144.0**.

**TV-04-33: adding CO on a `two_bucket` attack (E-4.5).** B' = B_co = 200, A_m = 1.2, A_w = 1.5, G_F = 1, C = 1.6:
`(200 × 2.2 + 200 × 1.6) × 2.5` = **1900.0**.

**TV-04-34: multiplying row with ρ_co = 0.2 at combo 1x (E-4.3).** Tenet Agendus "Energy Disk": B' = 2880, A = 1.2 (only
bonuses that reach the disk, §3.4), C = 1.6, O = M(c) = 1: `2880 × 2.2 × (1 + 0.2 × 1.6)` = **8363.52**; with ρ_co = 1:
16473.6. At higher combo: TV-04-49.

**TV-04-35: extra pellets of Tenet Detron (row 114, `10` BP-18, BP-19).** Normal attack, Galvanized Shot at 3 stacks, 2
statuses (C = 2.4), no progenitor, Y per pellet. Without damage mods: innate pellet `26 + 26 × 2.4` = **88.4**, extra
pellet `40 + 26 × 2.4` = **102.4**. With ΣMS = 1.2 the shot has 22 pellets, 10 innate and 12 extra: **2112.8**. With A =
2.2 as well: **145.6** and **190.4**, shot **3740.8**. The withdrawn form (65 % of the CO term on every pellet after the
first) gave 66.56 per such pellet without damage mods.

**TV-04-36: Kunai Incarnon, multiplying with flat and Swift Conclusion (rows 123, §2.1).** B_ref = 40, X = 70
(B' = 110), Hornet Strike A = 2.2, Galvanized Shot 3 stacks with n = 3 (3.6), Swift Conclusion 2.00: target below
50 % health `110 × 3.2 × 6.6` = **2323.2**; above 50 % `110 × 3.2 × 4.6` = **1619.2**.

**TV-04-37: one scenario under the three T-02 modes.** Braton Prime normal attack (B' = 35), Serration A = 1.65,
Galvanized Aptitude (2 stacks, class (c)), T-05 `manual(2)`, Arcane Rage (A +1.80, class (b) on headshot), Roar 0.30
(T-13, class (u)), T-03 `body`; output `Y·(1 + F)`:
- `all_max`: C = 1.6, Arcane Rage on (triggers are not gates): `(35 × 4.45 + 35 × 1.6) × 1.3` = **275.275**
- `none`: C = 0, Arcane Rage off, Roar on: `35 × 2.65 × 1.3` = **120.575**
- `simulated` (EV): Galvanized at default uptime 1 and 2 stacks, Arcane Rage rate 0 (T-03 = body, no weak spot: hs_i = 0), Roar on:
  `(92.75 + 56) × 1.3` = **193.375**

**TV-04-38: Devouring Attrition EV (§3.2).** CC = 0.3, CDM = 2.0, k ≤ 1: `E[c·DA] = 0.7 × (1 + 0.5 × 20) + 0.3 × 2.0`
= **8.3** (without the perk 1.3).

**TV-04-39: Strength and Parasitic Link (E-4.10, §3.1, §5.14).** T-33 `derive`, Intensify (+0.30): Str_own = 1.3. With
Parasitic Link of a Nidus at Strength 1.0: `1.3 × 1.25` = **1.625**; damage factor in G_F **1.25**. Without the link but with
Umbral Intensify and two more Umbral mods (+0.77) instead of Intensify: **1.77**. A `snapshot` buff cast with Intensify and Energy
Conversion marked as used: Str_cast = 1 + 0.30 + 0.50 = **1.8** for the whole window; an `unknown` buff of the same
build keeps **1.3**. Precision Intensify beside Intensify: 4th ability **2.2**, the others **1.3**.

**TV-04-40: extra hit on a merged beam tick (§6.2, CD-10).** Two beams merged per tick, 100 weapon-side each (H_w =
200), Toxic Lash 0.30, F = 0: one extra hit of **60.0** and **1** forced Toxin proc per tick (not two hits of 30 and
two procs).

**TV-04-41: partial uptime in a nonlinear use (§4.3).** Mecha Empowered v = 1.50, uptime u = 0.30: direct factor
**1.45**; DoT seed × tick factor (mixture) `1 + 0.3 × (2.5² − 1)` = **2.575** (the forbidden `(1.45)²` = 2.1025).

**TV-04-42: finisher instance (E-4.17).** Illustrative M_class = 4 (not a data value): Slash-only base 100, A = 1.65,
Heat mod +0.9 (halved 0.45 → q'_HEA = 14/32 = **0.4375**, q'_SLA = 1), Finishing Touch + Covert Lethality 1.60,
stealth rank 30 (SDB = 7), k = 0, F = 0, G = 1, M_valence = 1: `(1 + 0.4375) × 265 × 2.6 × 4 × 8` = **31694.0** (FIN).

**TV-04-43: Spring-Loaded Broadhead gate (§3.2).** T-27 distance 20 m: G factor **1.40**; 10 m: **1.00** in every T-02
mode (a gate is never assumed).

**TV-04-44: Dread Incarnon form below 50 % health (row 36, `cond_flat_excluded`, OQ-442).** Illustrative
B_ref = 400, X = 70 (B' = 470), Serration A = 1.65, Galvanized Aptitude 2 stacks with n = 2 (C_GA = 1.6), Hitman's
Opportunity C_x = 1.00, G_F = 1. Target below 50 %: engine (Decision) `470 × 2.65 × 2.6 + 400 × 2.65 × 1.0` =
**4298.3**; alternative (i), flat excluded from the whole CO factor, `470 × 2.65 + 400 × 2.65 × 2.6` = 4001.5;
alternative (ii), general rule, `470 × 2.65 × 3.6` = 4483.8. Target above 50 %: engine and (ii) **3238.3**, (i)
2941.5.

**TV-04-45: per-factor clamp on melee projectiles (§3.4, E-4.5; `01` E-1.11).** Synthetic buckets below −100 %,
B' = B_co = 200, G_F = 1, C = 1.6. (a) Adding `two_bucket`, A_m = −1.2, A_w = 0.5:
`(200 × max(0, −0.2) + 200 × 1.6) × 1.5` = **480.0** (without the clamp of the melee factor: 420.0). (b) Multiplying
`two_bucket`, ρ_co = 1, A_m = −1.2, A_w = −1.5: Y0 = 0, Y = **0.0** (the unclamped product `200 × (−0.2) × (−0.5)`
would give 20.0 and Y = 52.0). (c) Adding `two_bucket`, A_m = 1.2, A_w = −1.5: **0.0** (the final clamp alone gives
the same 0 from −380.0).

**TV-04-46: Exalted Blade family waves (rows 188-189, E-4.6, OQ-444; inputs of `07` TV-07-22).** Str 1, Normal Attack
250, d = 0 (Φ_w = 1), Condition Overload with 2 statuses (C = 1.6), Neutral input r_in = 1.28. Light wave of Neutral
input 1 (Dmg 300 %, B'_j = B_ref,j = 750), A = 0, on Exalted Blade, Exalted Prime Blade or Exalted Umbra Blade (row
188: adding, ρ_co = 2, r_in = 1): `750 + 2 × 750 × 1.6` = **3150.0**; at d = 35 m (Φ_w = 0.5 in G_F, not on the CO
term): **2775.0**. Alternatives: r_in·ρ_co, `750 + 1.28 × 2 × 750 × 1.6` = 3822.0; the page's default for the two
unlisted blades (D6 with the input's r_in) `750 + 1.28 × 750 × 1.6` = 2286.0. Heavy wave (row 189, multiplying,
B'_j = 5 × 250 = 1250, Killing Blow A = 1.2): `1250 × 2.2 × 2.6` = **7150.0**, at d = 35 m **3575.0**; the D6
alternative (adding, Heavy column blank, r_in = 1) `1250 × 2.2 + 1250 × 1.6` = 4750.0.

**TV-04-47: Laetum Overwhelming Attrition under `simulated` (§5.12, E-4.9).** Illustrative: 2.0 pellet units per
second on the target, CC 0.90 (P(k = 0) = 0.10), SC 0.50 (P(no delivered proc) = 0.50), D = 10 s, m = 3, g = 1.
P(`on_plain_hit`) per unit = 0.05, λ = 0.10 /s, λ·D = 1.0: stationary post-event π = (0.093075, 0.159930, 0.746995)
for k = 1, 2, 3; time-average E[stacks] = **2.126111**, so A += 4.00 × 2.126111 = **8.504443** on every instance
(three Monte Carlo runs of 2 × 10^6 s gave 2.1214 to 2.1291). With Xata's Whisper (one extra hit per pellet,
probability 1 each): λ = 2.10 /s, λ·D = 21, E[stacks] = **3.000000**, A += **12.000000**. Under `all_max`: A += 12.00
on every instance, crit or not; under `none`: 0.

**TV-04-48: Arca Titron Slam Capacitor (§5.12).** Illustrative slam instance B' = 200 (the data attack, already 2 ×),
Pressure Point A = 1.20, Seismic Wave M_slam = 3.00, non-crit, Part = 1: 5 charges (`all_max`)
`200 × (1 + 1.20 + 12.50) × 3` = **8820.0**; m_e = 2 (`simulated` user value) `200 × (1 + 1.20 + 5.00) × 3` =
**4320.0**; `none` `200 × 2.20 × 3` = **1320.0**. Wrong bucket for comparison (charges as Slam Damage, `W:Melee`
L183 rules it out): `200 × 2.20 × (1 + 2.00 + 12.50)` = 6820.0.

**TV-04-49: `co_omit = {combo}` on a multiplying row (rows 165, 166, E-4.3).** Tenet Agendus "Energy Disk" at 12x combo:
B' = 2880, A = 0, C = 1.6, ρ_co = 0.2, O = M(c) = 12: `2880 × (12 + 0.2 × 1.6)` = **35481.6** (= 2880 × 12 + 576 × 1.6).
With the combo multiplier on the CO part as well: 45619.2.

**TV-04-50: Incarnon radial on its own base (row 14, §2.9).** Burston Prime "Incarnon Form Radial Attack" on the directly
hit target: B_ref = 13, X = 42 (B' = 55), C = 1.6, G_F = 1. A = 0: `55 + 13 × 1.6` = **75.8**; A = 1.65: **166.55**. With
the page's 13/55 taken as ρ_co the flat would be excluded twice: 59.9 and 150.7.

**TV-04-51: Vadarya Prime main shot (§2.10).** "Normal Attack": B' = B_ref = 400, A = 1.65, C = 1.6, `adding`, ρ_co = 1:
**1700.0**. The child "Lightning Strike" (row 82, `none`) with the same buckets: **1060.0**.

**TV-04-55: a radius read that differs from the attack's own (E-4.24).** Rank 5, B' = 100 (illustrative), C = 0.
(a) Coda Sporothrix with Volatile Variant: own modded radius 2.0 + 4.0 = 6.0 m, R_read = 2.0 m, `multiplicative`,
A = 1.65: b_pc = **1.60**, `100 × 2.65 × 2.6` = **689.0** (with the own radius 1,537.0). (b) Mausolon primary explosion
while aiming during the alt-fire: own 1.8 m, R_read = 8.0 m, `additive`, A = 0: b_pc = **6.40**, `100 × (1 + 6.4)` =
**740.0** (with the own radius 244.0). (c) Quanta alt-fire: base radius read 0.5 m, factor **1.40**;
with Primed Firestorm (+44 %) R_read = 0.72 m, factor **1.576**; Simulor with Primed Firestorm: R_read = 7.2 m, factor **6.76**.

**TV-04-56: Furious Javelin (§3.1; `W:Furious_Javelin` example).** Weapon 100, Pressure Point A = 1.2, Str 1.3, N = 5:
G_F = `1 + 0.15 × 1.3 × 5` = 1.975, Y = `100 × 2.2 × 1.975` = **434.5**. With adding Condition Overload and 2 statuses
(C = 1.6): `434.5 + 100 × 1.6` = **594.5** (the bonus does not reach the CO part).

**TV-04-57: weapon-made G factors (§3.2).** (a) Tenet Plinx alt-fire, no mods: magazine 10 gives **1,000** Impact and
**1,000** Radiation; a modded magazine of 16 gives **1,600** each. (b) Javlok "Spear Throw Explosion", 300 Heat: magazine 6
gives `300 × 2.2` = **660**; magazine 10 gives **900**. (c) Dual Coda Torxica against an enemy with a spore: hit ×**1.5**,
DoT tick ×**2.25**; at uptime 0.5 the DoT mixture is `1 + 0.5 × (2.25 − 1)` = **1.625**. (d) Latron Prime Incarnon form, direct
hit 56, explosion 146, Double Tap at full stacks (×5): `56 + 5 × 146` = **786** (1,010 if it reached both). (e) Felarx, k = 0
branch: expected factor `1 + 0.5 × 20` = **11**.

**TV-04-58: physical riven traits (§8.3, E-4.18, f32).** b = 0.02, rank 8, any class, u = 0 / 0.5 / 1: 2+0 (L = 0.99) →
**1.9245601** / 2.1384 / **2.35224**; 2+1 (L = 1.2375) → **2.4057** / 2.673 / **2.9403002**; 3+0 (L = 0.75) →
**1.4580001** / 1.6200001 / **1.7820002**; 3+1 (L = 0.9375) → **1.8225** / 2.025 / **2.2275002**; curse of 2+1 (L = −0.495) →
**−0.96228004** / −1.0692 / **−1.17612**; curse of 3+1 (L = −0.75) → **−1.4580001** / −1.6200001 / **−1.7820002**. Base value
`b·10·9` = **1.80**.

**TV-04-59: Gladiator, Kinbound and Sacrificial sets (E-4.19, E-4.25).** One Gladiator mod on a weapon with 25 % crit chance:
at 12× ΣCC_rel = 1.20, CC = **55 %**; six mods at 12×: **+7.20**; one mod at 1×: **+0.10**. Alternative table: 52.5 %,
+6.60, 0. Sentient factor `1 + F` at rank 10: one Kinbound or Sacrificial mod **1.33**; both Kinbound mods **1.70**; both
Sacrificial mods **1.825**; at rank 5 one mod **1.18**.

**TV-04-60: damage buckets of melee projectiles (§3.4).** Primed Pressure Point A_m = 1.65, Arcane Arachne A_w = 1.50, no
CO. Ceramic Dagger "Spectral Dagger" (350, `universal_only`; the form's +1.00 belongs to A_m): **350.0** without Arachne,
**875.0** with it. For B' = 100 and both arcane and mod: `two_bucket` `100 × 2.65 × 2.5` = **662.5**, `single_bucket` **415.0**,
`universal_only` **250.0**, `melee_only` **265.0**, `no_base_mods` **100.0**.

**TV-04-52: Scourge, primary fire and throw (rows 68, 69, 220, 221; E-4.3).** A = 1.65, C = 1.6, no other mods. Throw,
`adding`: `150 × (2.65 + 1.6)` = **637.5**, Scourge Prime 200 → **850.0**. Primary fire, `multiplying`: `70 × 2.65 × 2.6` =
**482.3**, Scourge Prime 80 → **551.2**; the readings are 482 and 551. With the two behaviours exchanged: 1,033.5 and 297.5.

**TV-04-53: flagged rows and their alternatives (rows 215 to 217, 236).** A = 1.65, C = 1.6, charged shots: Opticor
`1000 × 2.65 + 1000 × 1.6` = **4250.0** (alternative 0.5: 3,450.0), Opticor Vandal 400 → **1700.0** (1,380.0), Daikyu 700 →
**2975.0** (2,415.0). Opticor's explosion on the struck enemy keeps the base of 1000 (row 56): `400 × 2.65 + 1000 × 1.6` =
**2660.0**. Ballistica Incarnon form, A = 2.20, C = 2.4: `640 × 3.2 × 3.4` = **6963.2** (alternative `adding`: 3,584.0).

**TV-04-54: hits and records of one attack that differ (rows 172, 218, 225, 245 to 249).** (a) Ferrox throw, A = 1.65,
C = 1.6: listed hit `50 × 2.65` = **132.5**, contact hit `150 × 4.25` = **637.5**, together **770.0**; with CO on the listed
hit and no contact hit 212.5. (b) Alternox pulse, same mods: **212.5** on the enemy with the orb, **132.5** on others.
(c) Corvas with A = 1.0 and Secondary Shiver on 10 Cold stacks (C = 4.5), uncharged: space `440 × 2 × 5.5` = **4840.0**,
atmosphere, per pellet, `80 × (2 + 4.5)` = **520.0**. (d) Vile Discharge projectile, A = 2.20, C = 2.4: `10 × 3.2 × 3.4` =
**108.8**.

**TV-04-61: Flux Overdrive (§5.3).** Flux Rifle, SC0 0.24, one +90 % status mod. Rank 5: T-02 `none` SC_w = `0.24 ×
3.4` = **0.816**; `all_max` `× 2.008` = **1.638528**; `simulated` (mean) `× 1.504` = **1.227264**. Rank 0 (+0.25, u up
to 0.168): **0.516**, **0.602688**, **0.559344**.

**TV-04-62: Shotgun Chipflip (E-4.27).** One-pellet shotgun, every pellet hits a non-weak part, 2 shots/s,
`simulated`. Rank 5 (θ = 3): multishot 2.2 gives P = 0.2, uptime `1 − exp(−2 × 0.2 × 5)` = **0.864665**, mean CD_rel
+**1.296997**; `all_max`: off (2.2 < 3). Multishot 3.3: P = 1, uptime **0.999955**; `all_max`: +**1.50**. Rank 4 (θ =
4): multishot 2.2 never (**0**); 3.3 gives P = 0.3, uptime **0.950213**; `all_max`: off. The 20 % and 30 % are the
page's own examples (Hell's Chamber; Galvanized Hell at full stacks).

**TV-04-63: arcanes and mods with a cap (§5.3, §5.4).** Primary Bulwark at 1,300 armor: rank 5 **3.00**, rank 0
**1.50**; at 1,500 and at 2,000 armor: **5.00** and **2.50**. Melee Exposure, rank 5: 3 casts **1.80**, 4 or 5 casts
**2.40**; rank 0: 4 casts **0.40**, 24 casts **2.40**. Hata-Satya, rank 5: 100 hits **1.20**, 416 hits **4.992**, 417
hits **5.00**. Dreadful Killshot, rank 5: 700 current health **1.80**, 1,350 health **3.60**. Cascadia Empowered, a
hit with 2 delivered procs, F = 0.30, V, type modifiers and body part 1: rank 5 **1,950**, rank 0 **650**.

**TV-04-64: Double Tap on the Incarnon form of the Latron line (§3.2, §5.3).** Latron Prime, evolution flat +6, 20
stacks (×5), no other mod: direct hit `50 + 6` = 56, explosion `(140 + 6) × 5` = 730, together **786** per shot (with
the factor on both parts: 1,010).

**TV-04-65: groups and reach of debuffs (§5.7).** Additive group, Str 1.3: Petrify, Jade's Judgments and Demonium
`1 + 0.5 + 0.5 + 0.5 × 1.3` = **2.65** (as three factors it would be 3.7125). Str 1, melee hit on overguard with Paralysis, Sea
Snares and Sentient Wrath: `1.5 × 2 × 1.35` = **4.05**; a gun **2.70**. Beguiling Lantern at Str 1.3: hit on health or shields
**2.30**, Blast tick **2.30**, Toxin tick **1**, hit on overguard **1** (intended 2.30). Finisher at Str 1 with Savage Silence and Radiant
Finish: `4 × 4` = **16**. The Vast Untime with Untime Rift, Void damage: **2.25** (`known_bug` case 3.00). Magnetize at Str 2:
**4.0** (alternative 3.0), at Str 0.4 **1.0** (alternative 1.4).

**TV-04-66: self buffs with counts and caps (§5.6).** Thrall Pact, Serration, Str 1.3, 4 thralls, weapon 100: **395**. Undying
Rampage at 40 stacks with Pressure Point, weapon 100: **1020**. Blood Gambit at Str 1 with Split Chamber: MS `1 + 0.9 + 0.75` =
**2.65** (×1.3947 against 1.90); at Str 3 the cap holds, **3.90**; Corecracker at Str 3: ΣMS **4.00**. Critical Surge: 30 m at Str 1
**+2.50** (cap), 12 m at Str 1.3 **+1.56**. Teeming Virulence at Str 1, crit chance 0.30, Point Strike: **1.35**. Airburst Rounds, 6
enemies struck twice, Str 1.3: `0.4 × 1.3 × 12` = 6.24, capped **+5.00**.

**TV-04-67: Absorb, Invigoration, Plunder (§5.6).** Absorb at Str 1.3 and 20,000 absorbed damage: **2.5495**; the cap 4.00 is
reached at **64,000** damage at Str 1. Invigoration, Primary Damage with Serration: `(1 + 1.65 + 2.50)/2.65` = **1.9434**. Plunder with Rousing
Plunder, Str 1.5: cap `2 × 1.5 + 1` = **4.00**, reached at `4.00/0.15` = 26.7 enemies and stacks; at 10 **1.50**.

**TV-04-68: scope by class, auras, strips (§5.6 to §5.8).** Fireball Frenzy at Str 1, no mods: Garuda Talons (248) **496**, an exalted weapon
unchanged. On an archgun with no mods, total 100, Fireball Frenzy gives **200**, Shock Trooper **100**.
Styanax with 1,010 shields: `0.01 × floor(1010/40)` = **0.25**, on Scourge **0.50**. Tharros Lethality at Str 1.3:
**1.30**, on Scourge **2.60**. Elemental Focus with Coaction Drift on oneself: **0.1587**. Armor left, share of the total: Gravitic
Slash twice at Str 1 **0**; once at Str 1.64 with one Corrosive Projection **0**; four hits with Vicious Bond **0.40**; one Nurinarim
slash at Str 1.2 on 8 Cold stacks `1 − 0.05 × 1.2 × 8` = **0.52**.
Nurinarim on a frozen target (10 Cold, counted at each of the three strips): Str 1, after the two hits of one slash `1 − 2 × 0.05 × 10` = **0**; Str 0.6, **0.40** after the two
hits and **0.10** after the explosion.

**TV-04-69: Toxic Lash on a target with Spores (§6.1, E-4.13, E-4.14, T-16).** H_w = 1000, F = 0.3, E^dot = 0, A_sd = 0.
Gun (0.30), one pellet: each extra hit **390.0**; direct expected value without Spores **390.0** and 1 Toxin proc, with
Spores **780.0** and still **1** proc with tick `390 × 0.5 × 1.3` = **253.5**. Three such pellets with Spores: **6** extra
hits, **2340.0** direct, **3** procs. Melee (0.60) with Spores: 2 × 780 = **1560.0** direct, one proc with tick **507.0**.
Melee Duplicate on the bug path with Spores (E-4.15; inputs of TV-04-28: H_w = 100 at k = 0, F = 0, CC 0.6, CDM 2.0, rank 5,
p_xh = 0.60): **2.6** extra hits and **1.6** forced Toxin procs per parent, extra-hit damage `2 × 96 + 72` = **264.0**.

**TV-04-70: order of Sangodae's extra hit (§6.2, `xh_sees_parent_procs`; same scenario as `03` TV-03-47).** Clean target,
neutral types, no armor, F = 0, health view. One pellet deals 100 and applies a forced Viral proc (Vir(1) = 2). Sangodae
(0.50): XH = 50, lands as **100**. Toxic Lash (0.30): XH = 30, lands as **30**. `extra_hit_order` = every extra hit: 100 and
**60**; = none: **50** and 30. Two such pellets: the second Sangodae hit also deals **100**, not 112.5 (Vir(2) = 2.25), because
it sees only its own parent's proc. EV with a rolled Viral chance of 0.5 instead of the forced proc: `50 × (0.5 × 1 + 0.5
× 2)` = **75.0**.

**TV-04-71: damage echo of Takedown (E-4.29, E-4.30).** Four shots per second from t = 0, each 500 on health before armor,
arm_t = 0.5, so 250 dealt; innate_dr = 0, u_e = 1. The second [0, 1) holds 1000 dealt.
- Pulse at t = 1: Str 1.0 → **500.0** (alternative, before armor: 1000.0); Str 1.3 → **650.0**; Str 2.4 → **1000.0** (cap 1,
  not 1.20). Overguard: **0**.
- innate_dr[HP] = 0.2, Str 1.0: each shot deals `500 × 0.5 × 0.8` = 200, the second 800, the pulse `0.5 × 0.8 × 800` =
  **320.0** (400.0 if the reduction counted once). With status_dr = 0.5 besides, the pulse is the same.
- Str 1.0, armor view: steady `1000 × 1.5` = **1500.0** DPS. Window T_end = 20: 81 shots (t = 0 to 20) land 20,250, the 20
  pulses return the 80 shots before t = 20 and add 10,000: **30,250**. T_end = 2.5: 11 shots land 2,750, the pulses at 1
  and 2 add 1,000: **3,750**.
- Layered: a second that took 600 from shields and 400 from health returns **300** to shields and **200** to health.

**TV-04-72: slot `magazine_element`, Resupply and the cap of Gastroparesis (§6.1, E-4.14).** H_w = 1000, F = 0, E^dot = 0,
A_sd = 0, Str 1.3, SD = 0.25. Resupply set to Electricity: XH = **325.0** (sniper rifle or Neutralizer **650.0**), tick
**162.5**, **8** ticks (`ceil(7.5)`). Silken Stride: XH = **520.0** Toxin, tick **260.0**, **7** ticks (`floor(7.5)`). Both buffs
up: only Silken Stride, **520.0**, not 845. Gastroparesis with 5 enemies: p_xh = 0.75, XH = **750.0**, beside the slot.

**TV-04-73: Dread's hit counter (§5.12).** Factor per shot from a fresh counter, every arrow hits. One arrow per shot: shots 1 and 2
**×1**, shots 3 to 90 **×2**, from shot 91 **×3**; mean of 100 shots **2.08**. Three arrows per shot: shot 1 ×1, shots 2 to 30 ×2,
from shot 31 ×3; mean of 40 shots **2.225**. Multishot 1.9 (2 arrows with probability 0.9), EV: shot 2 **1.9**, shot 3 **2.0**, shot 48 **2.487780**. A pause of more
than 5 s before shot 5 (one arrow): 1, 1, 2, 2, **1, 1**. "Charged Shot" (row 35: B' = 336, adding, ρ_co = 0.5), A = 1.65, C = 1.6: Y·G = 1,159.2, then
**2,318.4** and **3,477.6** (the counter multiplies the CO part). Incarnon form: no factor. `none`: ×1 throughout.

**TV-04-74: Frenzy of Dual Toxocyst (§5.12).** "Normal Attack" (IMP 7.5, PUN 60, SLA 7.5; B' = 75, FR0 = 1), Heat mod +0.90, Gunslinger and Lethal
Torrent (ΣFR = 1.32). Off: q = 3, 26, 3, HEA 29 (/32), total **142.96875**, FR **2.32**. On: Heat and Toxin combine, GAS 0.90 + 1.00 = 1.90, q = 3, 26, 3, GAS 61
(/32), total **217.96875**, FR `2.32 × 2.5` = **5.8** (3.82 if it were additive), no ammo used. `simulated` with 0.5 headshots per second: buff
uptime `1 − e^(−1.5)` = **0.776870** (E-4.9), mean total **201.233988**; the fire rate takes the user's u_e instead (§4.3): 5.8 at the default 1, **4.06** at 0.5.

---

## Review notes

Two verifiers reviewed the draft (2026-11-23); every issue was checked against the cached sources. Issues applied
are reflected above; the notes below record the issues, or parts of issues, that were not applied as proposed.

- Glaxion Vandal (row 45) `direct_target_only`: rejected; CO Mechanic §Mechanics lists "Beam AoE (e.g., Glaxion Vandal)" among forms that apply CO with no direct-target clause and row 45 has no such note (D4a); the `mproj_mode` part of that issue was applied (§3.4).
- Secondary Enervate "projectiles count once per pellet": rejected; the page's "count as multiple hits" concerns several enemies, while for one target projectiles of one shot register once (grace period), so `hit_unit = shot` (the bucket, reset and EV parts were applied, E-4.21).
- Firing Line "5x Damage Vulnerability": corrected to the page's value, "1.5x Damage Vulnerability from all sources while Lifted" (`W:Firing_Line` line 14).
- Timing-stat effects under `simulated`: the fixed-point option was not adopted; `06` §5.9 already fixes constant user uptime for random triggers, and 04 follows it to stay consistent (alternative in OQ-432).
- Deadly Maneuvers "correct overview 6.3": applied in this document only; only the manager edits `00` (OQ-438), and the page's own example (×6) disagrees with its rank table (×5).
- Melee Doughty "Puncture share after quantization": not applied; the page's example uses unquantized modded damage (`119 × 2.2 / 312.8`) and `02` E-2.5a does the same (quantized share stays an OQ-209 alternative).
- Extra hits on radial instances: the engine decision stays overview E-14 (direct instances) until the manager amends it; the game evidence is recorded as a proposal (OQ-412, D-412), as the issue's second option allows.
- κ_ms and ρ_co in `multiplying`: E-4.3 now states overview E-11 verbatim and keeps both as proposals (OQ-428), so rows 114 and 165-166 evaluate with E-11 until accepted.
- Melee Duplicate's Toxic Lash / Xata's Whisper bug path has no separate numeric vector: it duplicates an E-4.13 extra hit, whose arithmetic TV-04-11 covers.

Three-critic review of the whole spec (2026-11-24). Every issue concerning this document was checked against the cited
sources and the other documents; all were applied, the following only in part or in another form:

- Encumber attribution (`08` OQ-810): the literal fix "Σ_{i<j} e_s,i" was not written; E-4.2 now states the rule and
  defers the expectation to `08` E-8.10, which uses `02`'s joint A_s (the plain sum of e_s,i ignores the correlation
  between Encumber and the rolled procs, `02` TV-02-21).
- Conditional weapon augments: rows were added for every damage-relevant conditional line found in `Module:Mods/data`
  (§5.3) together with the exclusion rule for uncatalogued conditional lines; applying that rule in the importers of
  `01` §4.8 R2, `02` and `06` is for those documents.
- Stance CO ratios r_in: this document follows `07` E-7.21 (shared columns for every stance of the class and for
  stanceless weapons), although the CO page's footnotes ("blank cells ... untested", "Stanceless combos not
  included") keep the reading UNVERIFIED (`07` OQ-716).
- Earlier notes above on E-14 radial instances, κ_ms / ρ_co (OQ-428) and overview 6.3 (OQ-438) are superseded: the
  overview adopted those proposals, and §2.4, §6.2, §6.5, §10, §13 and §14 now state them as adopted, together with
  D-060 Compat (OQ-434), class (u) (OQ-431), D-073 "three times" (OQ-414), D-037 Saryn passive on every proc and S_j,
  H_j as ST-1 base factors (E-4.6, §3.2).

Follow-up round (2026-11-24), applying the requests other documents made of this one after round 1. Each was checked
against the sources and the documents as they now stand; none was rejected:

- `00`: S_j and H_j out of G (§2.12, §3.2), Saryn's passive on every proc (E-4.14), Spiteful Defilement in ΣCD_abs
  (§5.12) and radial extra hits (§6.2) were already in place and agree with the finalised overview. E-4.6 now writes
  `max(0, 1 + A)`, the final clamp and κ as overview §3.3 does; §6.3 names the radial and beam parents; §1.1 matches
  overview §7.1. "After E-5" (Deadly Maneuvers, §10 `mult_crit_chance`) now reads "factor in M_cc of E-5, inside the
  CC_min floor" (overview §6.3, `02` E-2.4).
- `07` (OQ-741): rows 188-189 list Exalted Blade, Exalted Prime Blade and Exalted Umbra Blade. The page measured
  Exalted Umbra Blade only, but the three data entries differ only in name, image, internal path, polarities and user
  (`Weapons_data_melee.lua` lines 5052-5262, compared), so the rows are extended (Decision, UNVERIFIED, OQ-444;
  TV-04-46). E-4.6 now excludes row-covered waves from "r_in applies to every hit of the input" (r_in = 1, `07` E-7.21).
- `08`: §3.4 and E-4.5 clamp each factor, as `01` E-1.11 and overview E-11 do; the clamp is `01`'s Decision (OQ-106),
  so `04` follows its owner (TV-04-45). The multiplying two-bucket form now carries ρ_co.
- `03` (OQ-324): §10 `vuln_status_damage`, the Burning Hate row (§5.3) and the §5 legend put the stat in the additive
  group V_sd of E-13, as `03` §9.4 and overview §6.3 do (inspiration evidence `JS L205-209`, `L10467-10469`,
  `L10498-10502`, rechecked); the Vauban and Mecha second dips are named `M_tick`.

Consistency review after the follow-up round (2026-11-24). Seven issues; each was checked against the sources and the
documents as they now stand, and all were applied:

- E-4.2 EV: the Poisson form of n_COL,j is removed; `08` E-8.10 is the sole owner of both expectations (overview §7.1,
  §7.2) and uses the E-8.3 form (on TV-08-31's inputs it gives E[n_COL,2] at cap 4 = 1.7600 and Shattering Frost
  presence 0.8524 (exact with K_2 binomial: 1.7624 and 0.8524), where the removed Poisson form gave 1.7500 and
  0.8347 (rechecked with python3).
  The "03 §15" pointer (a Heat worked example) is gone.
- E-4.14: the extra-hit DoT is now `03` §9.8's proc (seed XH, X_p of E-3.4 with `elem_dot_sum` and V_sd,p, M_tick at
  tick time, M_OG,p on overguard, no "+1"), so Burning Hate reaches Toxic Lash procs (TV-04-11: 119.13). The tick count
  is `floor(6·(1 + SD_p) + ε)` with Saryn's passive counted once inside SD (TV-04-11: 7 ticks, not 9).
- TV-04-09: the k = 1 Slash tick follows overview E-13 (c_k in the seed): 551.029617; 552.874700 is kept as the
  superseded value.
- E-4.15: the bug path now states the duplicated extra hit's value, type and proc (Decision, UNVERIFIED, OQ-419;
  TV-04-28 bug-path row, which matches `08` TV-08-28). This supersedes the first-round note that the bug path needs no
  vector, and OQ-419 no longer claims that `08` OQ-811 was already answered.
- §10: `heatInheritFaction` row added (overview §6.3, `03` §10.3).
- §4.4, §1.3, §1.4, OQ-420: T-33 (Strength mode, ally caster Strength, self-cast Dur_e) and T-37 (caster of T-13 …
  T-16) are named as adopted; OQ-420 is closed.

Tail round (2026-11-24), settling the items other documents' changes left for this one. Five issues; each was checked
against the overview, `02`, `03`, `06` and the cached wiki pages as they now stand, and all were applied:

- Sonar on DoT (§5.6 Sonar row, OQ-430 closed): overview D-095 and E-13 adopt `W:Sonar` L25-26 (`Part_dot = Part`),
  as `03` E-3.4, §9.2, EC-03-29 and TV-03-31 do; the superseded `Part_dot = Part / M_son` is gone.
- Projectile speed, radius, beam length and gun range (§5.1, §5.2 Galvanized Acceleration, §5.3 exclusion rule, §8.1
  riven Projectile Speed): these lines feed `06`'s ΣPS, ΣRadius and range limit (E-6.20, E-6.22, §8.4;
  `W:Damage_Falloff` L27-31) and Primary Compression's R_mod, so they are no longer discarded; melee range stays
  without damage effect.
- §4.1 headshot event rates: the radial pointer now names overview E-7's radial branch (body part or parent part,
  wp = hs = 0, `02` E-2.10) instead of the removed "radial Part = 1".
- E-4.6: the light-strike example is restricted to rows that are not `co_ref = fixed` (B_co^abs is not scaled by S_j),
  as overview §3.3 writes it.
- T-37 (§1.3, E-4.10, §4.4, §5.6 Xata's Whisper and Toxic Lash rows, OQ-420): overview T-37 now covers T-13 Roar only;
  T-14 … T-16 are always self-cast (adopted from `09` OQ-926; `W:Eclipse` L9, `W:Xata's_Whisper` L8,
  `W:Toxic_Lash` L14). This supersedes the T-37 note of the consistency review above.

Second tail round (2026-11-24), settling `01` §9 note 4 and the remaining hit-location item. Five issues; each was
checked against the cached wiki pages, `Module:Arcane/data`, the inspiration and `01`, `02`, `03`, `07` as they now
stand, and all were applied:

- Laetum Overwhelming Attrition (§5.12, D-410, EC-04-81): `W:Laetum` L147-150 and `W:Extra_Hit` L159 make it an
  on-hit buff (+4.00 × 3, 10 s, `shared_lose_one`) that later hits use whatever their own rolls, not a per-instance
  gate; new class (b) trigger `on_plain_hit` (§4.1, E-4.9), TV-04-47. D-410's game column is corrected with the
  decision; its inspiration column (+12 on every hit, JS `case Nd` branch near L11397-11578) is unchanged and equals
  the new model under `all_max`.
- Theorem Demulcent (§5.5, EC-04-64, OQ-415): the cached page is not empty; the row now gives the combining element of
  the Residual zone (`01` §4.10.1 position 10, §4.10.5), and §4.2 `position` gains the value `warframe_arcane`.
- Hit-location rates (§4.1, E-4.9, §4.3 gates, Combat Reload row, TV-04-37): keyed on hs_i and wp_i of `02` E-2.4 and
  E-2.10 instead of the T-03 value, so `part(<name>)`, T-32 weak spots and `torso_only` attacks give the right rates.
- Arca Titron Slam Capacitor (§5.12): new row, TV-04-48; `M_slam` also names Nira's set (`W:Arca_Titron` L30).
- Arcane Rise, Primary Bulwark, Cascadia Flare, Absorb buckets sourced; the six ally element augments exclude exalted
  weapons (`01` Table 4.10-B, EC-01-62).
