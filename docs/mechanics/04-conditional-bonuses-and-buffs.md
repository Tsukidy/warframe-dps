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
`<Frame>__Abilities__Passive.wiki`); in the T18 spec round (2026-12-02): `W:Burston_Incarnon_Genesis` and
`W:Zylok_Incarnon_Genesis`. `M:Mods` = wiki `Module:Mods/data` (cached JSON
`research/external/cache/poc/out/Mods_data.json`, field `Description`). `Module:Weapons/data` (cached `Weapons_data_*.json`) is the join key
of the CO catalogue (§2.14).

### 1.3 Inputs

| Symbol | Owner | Use here |
|---|---|---|
| `base[t]`, `base_total` (B'), `base_ref` (B_ref), `incarnon_flat` (X) | `01` | Y (E-4.3); CO base |
| `sum_base_dmg` (A), `sum_faction` (F), `ratio_q[t]` (q_t) | `01` | Y; E-14 |
| `strength` (Str) | T-20 (T-33 `manual`) or the build's Strength sources (T-33 `derive`, §4.4) | exalted CO base exceptions, self-cast buffs |
| Strength mode, ally caster Strength, self-cast Ability Duration Dur_e | T-33 | Str_e, Dur_e (§4.4) |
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
| `co_omit` | – | set | per-attack multipliers moved into G_F for that attack (`combo`) |
| `co_ms_factor` | κ_ms | factor | CO effectiveness on multishot-created projectiles (Tenet Detron 0.65), 1 otherwise |
| `co_dot_mode` | – | enum `seed`, `exclude`, `per_tick` | whether a DoT seeded by this attack carries the CO term (§2.13) |
| `co_tested` | – | bool | false when the attack's behaviour comes from a default of §2.5, not from a catalogue row (UI flag) |
| `co_stance_ratio` | r_in | factor | per stance input CO effectiveness (data from `07`) |
| `co_n_pellet[j]` | n_j | count | distinct statuses seen by instance j of a shot (pellet, merged tick, derived or child instance; E-4.2) |
| `mproj_mode` | – | enum `standard`, `two_bucket`, `single_bucket`, `universal_only` | weapon-damage bucket rule of a melee projectile attack (§3.4) |
| `mproj_melee_dmg` | A_m | bonus | melee-damage bucket on `two_bucket` and `single_bucket` attacks (the members of A that apply to melee) |
| `mproj_weapon_dmg` | A_w | bonus | universal weapon-damage bucket on `two_bucket` attacks |
| `cond_uptime[e]` | u_e | fraction | user uptime of a class (c) or (u) effect (default 1) |
| `cond_stacks[e]` | m_e | count | live stacks of effect e |
| `cond_hits[e]`, `cond_resets[e]` | h_e, b_e | count | hit units and reset-event units since the last reset (Secondary Enervate, E-4.21) |
| `buff_dur[e]` | Dur_e | factor | Ability Duration of the caster of buff e (default 1.0) |
| `buff_str[e]` | Str_e | factor | Ability Strength of the caster of buff e (default: the build's Strength per T-33 for self-cast, 1.0 for squad) |
| `str_exalted_add` | Str_ex | factor | addend to the Strength factor of one exalted weapon's model-1 m_str (`01` E-1.1; Accumulating Whipclaw, Rubble Heap, §5.6) |
| `xh_type`, `xh_forced` | e_xh | DamageType, bool | type of an extra hit and whether its proc is forced; p_xh,e is the overview's `extra_hit_frac` for source e |
| `dup_chance` | p_dup | fraction | Melee Duplicate chance per tier-1 crit (rank r: 0.25 + 0.15 r) |
| `riven_value` | v | fraction | riven trait value (E-4.18) |
| `riven_coeff`, `riven_layout_mult`, `riven_quality` | b, L, W | –, factor, factor | riven formula terms |
| `vuln_mult[i]`, `vuln_add` | V_mult,i, ΣV_add | bonus | multiplicative and additive-group vulnerability entries (stage in `05`) |
| `fin_class_mult` | M_class | factor | finisher class multiplier (data `07`, E-4.17) |
| `fin_valence_mult` | M_valence | factor | 0.5 for valence weapons (finisher bug), else 1 (E-4.17) |
| `fin_ratio_q[t]` | q'_t | dimensionless | finisher composition with halved elemental and physical bonuses, quantized (E-4.17) |
| `aff_hit` | H_aff | HP | Melee Afflictions averaged seed (E-4.20) |
| `enervate_cc_mean` | CC̄_E,u | fraction | EV mean Secondary Enervate crit chance of the crit-rolling instances at position u of the steady period (E-4.21) |

### 1.5 Value conventions

All values are fractions at **maximum rank** unless a column says otherwise; this document stores `x_max` and the
condition model of every effect. The per-rank value `x(r)` is `09` E-9.13 (default
`x(r) = x_max·(r + 1)/(R_max + 1)`, `F:mods` §3, §11), and the per-rank exceptions (affine rules, explicit tables,
rank-gated lines, for mods and arcanes alike) are `09`'s table X-RANK, the single owner of that list (OQ-925 of `09`).
Every effect that X-RANK names carries the matching `rank_rule` (§4.2) in the curated effects data; this document keeps
no exception list of its own. Values quoted below at another rank (Melee Duplicate `0.25 + 0.15·r`, Secondary
Enervate's `r + 1` big crits, Secondary Surge's cap `2.00 + 1.00·r`, Melee Doughty's `0.5 + 0.1·r`) restate X-RANK.
Proportional cases that only look special: Primary Frostbite's stack cap (40 stacks) is the same at every rank, so only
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
| Dual Toxocyst Incarnon, Evo 2 "Carnage Reign" | `0.33 · n` | – | (a) × (c) `energy_level` (Energy Max ≥ 200, the page's unlisted requirement) | CO Mechanic §Sources; `W:Dual_Toxocyst_Incarnon_Genesis` L52-58 |
| Lato Incarnon, Evo 4 "Carnage Reign" | `0.40 · n` | – | (a) | idem |
| Latron Incarnon, Evo 2 "Swift Punishment" | `0.30 · n` | – | (a) × (c) `external` (sprint speed ≥ 1.1: the description says 1.2, the page note 1.1) | idem; `W:Latron_Incarnon_Genesis` L64-72 |
| Angstrum / Burston / Despair / Zylok / Soma Incarnon "Fatal Affliction" | `0.40 · n` | – | (a) | idem; Burston: `W:Burston_Incarnon_Genesis` L105-107 (the per-perk page, overview §1.4 rule 3) |
| Kunai / Mk1-Kunai Incarnon, Evo 2 "Swift Conclusion" | **2.00** while target health < 50 % (plus flat X = 70 / 80) | – | (a) | `W:Kunai_Incarnon_Genesis` (perk table: "+200 %"; "additive with Galvanized Shot in both forms"). The CO Mechanic source list says +100 %; the per-perk page wins (overview §1.4 rule 3) |
| Dread Incarnon, Evo 2 "Hitman's Opportunity" | 1.00 while target health < 50 % (plus flat X = 70) | – | (a) | CO Mechanic §Sources; `W:Dread_Incarnon_Genesis` (fetched 2026-11-23): "Increase Base Damage by +70", "+100% Damage to enemies below half Health", which "ignores the base damage increase from the same perk, the 2x damage from the charged shot (Primary Fire only) and Galvanized Aptitude's damage bonus" (consistent with an adding CO-family term on the charged shot, ρ_co = 0.5, flat excluded). On the `multiplying` Incarnon form (row 36) the same note conflicts with the general multiplying rule (flat included): §2.4 Decision `cond_flat_excluded`, OQ-442 |
| Custom stat `base_per_status` (T-26) | `x · n` | – | (a) | overview §6.3 |

Not in the family (ordinary bonuses in their own bucket, catalogued in §5): Galvanized Chamber, Diffusion, Hell,
Scope, Crosshairs, Acceleration, Steel, Elementalist, Reflex; Lavos Catalyze (exponential, radial, ability damage)
(`F:addmul` §1.1). Archguns receive only Secondary Shiver and Shattering Frost (`W:Condition_Overload_(Mechanic)`
§Archguns, "as of U43").

### 2.2 The sum C

```text
E-4.1  CO-family sum for one damage instance of attack a
  C      = b_co · n  +  b_cold · n_COL  +  C_cond
  b_co   = Σ per-status entries of §2.1 that apply to a's weapon        (0 on archguns)
  b_cold = 0.45 per equipped Secondary Shiver (rank 5)
  n      = distinct statuses on the target before this instance (definition 03; count source T-05)
  n_COL  = live Cold stacks on the target before this instance, 0 .. stack_cap[COL]; Cold procs of earlier pellets of
           the same shot count (the CO rule of §2.3, not the sibling-debuff rule of CD-04; Decision, UNVERIFIED, OQ-433)
  C_cond = Σ condition-gated entries (Swift Conclusion 2.00, Hitman's Opportunity 1.00, Shattering Frost) whose
           condition holds before this instance
  Shattering Frost reading (Decision, OQ-402): one fixed term s_SF ∈ {0.80, 1.60, 2.40} while n_COL ≥ 1
           (alternatives: only while Frozen; s_SF per Cold stack like Secondary Shiver)
```

Per T-02 (§4.3):

| T-02 | n | n_COL | C_cond |
|---|---|---|---|
| `none` | – | – | C = 0 (every class (a) entry off) |
| `all_max` | per T-05 (`expected`: target state, `weapon_types`, `manual(N)`) | target state (expected in EV, live in MC) | every condition true |
| `simulated` | per T-05 | target state | condition from the target state; health thresholds only in the `layered` pass (§4.3) |

- `n_COL` always comes from the target state (Decision; D-060 "per stack, expected or simulated"). The inspiration
  uses the constant `0.45 × 10 = 4.5` (JS L9365). Register row D-060 now has Toggle `Compat` (adopted from OQ-434):
  the compatibility profile uses `n_COL = 10` whenever conditions are on, so oracle tests may use Secondary Shiver.
- Galvanized stack count m follows the condition model (class (c) on-kill, default max under `all_max` and under
  `simulated` with default uptime; §4.3).
- `C` is a scalar per instance; it never changes the quantized composition `q_t` (overview E-11 note, OQ-002).
- The cap on n is the 03 definition (16 or 17 types, `F:addmul` §1.2; OQ-408).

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
E-4.3  Base scalar Y of one instance of attack a (ST-4; overview E-11 as adopted 2026-11-24)
  Y0          = B'·max(0, 1 + A)                  (clamp 01 E-1.11; melee projectiles: the mproj_mode forms of
                                                   01 E-1.11 and §3.4, each factor clamped)
  none        : Y = Y0·G_F
  multiplying : Y = Y0·(1 + ρ_co·C)·G_F           ρ_co = 1 on every multiplying row except Tenet Agendus waves (0.2)
  adding      : Y = Y0·G_F + κ·B_co·C             κ = co_ms_factor for pellets j ≥ 1 of a shot (Tenet Detron 0.65),
                                                   1 for pellet 0 and for every other attack
  then        : Y ← max(0, Y)
  B_co = B_co^abs                    if co_ref = fixed     (not scaled by Str, progenitor or flat)
       = ρ_co·B_ref                  otherwise             (B_ref includes the progenitor, excludes the Incarnon flat X)
  G_F  = Π of the members of §3.1 that apply to the instance, times every multiplier listed in co_omit(a)

  multiplying, flag cond_flat_excluded (Dread Incarnon form, row 36; Decision, UNVERIFIED, OQ-442):
                Y = [ B'·max(0, 1 + A)·(1 + C − C_x) + B_ref·max(0, 1 + A)·C_x ]·G_F,  then Y ← max(0, Y)
                C_x = the C_cond entries whose perk excludes the flat (Hitman's Opportunity 1.00 below 50 % health);
                every other CO-family entry keeps the general rule (B', flat included)
```

`B_co^abs` for the `fixed` rows is not an amendment: E-11 names the catalogue ratio, and a fixed base is the
catalogue's statement that the ratio is relative to a constant (Noctua, Artemis Bow, Sporelacer). The ratio on
multiplying rows and κ were proposed here (OQ-428) and adopted into overview E-11; rows 114 (κ_ms) and 165-166
(ρ_co = 0.2 on a multiplying attack) evaluate with them (TV-04-34, TV-04-35).

What the adding form omits from the CO term, exhaustively:

| Omitted | How the engine does it | Source |
|---|---|---|
| the base bucket A | CO term is `B_co·C`, no `(1 + A)` | CO Mechanic §Math ("omits +X% Damage in the recalculation") |
| every G_F member (§3.1) | G_F multiplies only the first term | idem, list of "ignored" multipliers |
| the Incarnon flat X | `B_ref` instead of `B'` | idem ("Base Damage increases from Incarnon Genesis Evolutions"); `W:Braton_Incarnon_Genesis` §Known Bugs |
| bow charge scaling | `ρ_co` from the uncharged (or partially charged) reference value (§2.7); the charge itself is in the data attack's damage (`06`), so no separate charge factor exists | CO Mechanic catalogue rows "only applies to base (uncharged) damage" |
| some stance multipliers on multi-hit inputs | r_in (E-4.6) | CO Mechanic §Stances |
| melee combo on `no_combo` attacks | `co_omit = {combo}` | catalogue rows Argo & Vel, Arum Spinosa, Quassus Prime |
| part of the CO on multishot-created projectiles | κ_ms (Tenet Detron 0.65), overview E-11 κ (OQ-428, adopted) | catalogue row Tenet Detron |

What the adding form does **not** omit: the elemental and physical composition `q_t` (stated by the melee formula
`Total = Base × [1 + DamageMods + CO × n] × (1 + ElementalMods)`, `W:Condition_Overload` §Notes, and consistent with
the Zhuge Prime quantization note, EC-04-16), faction `(1 + F)`, every `G` member (beam ramp-up included: the page
lists range falloff as omitted "but not Beam ramp-up"), body part, crit and the enemy side. That faction, G, body
part, crit and the enemy side multiply the CO term is the framing of every wiki example but is stated on no page
(Decision, overview OQ-001).

Order of operations and rounding: composition is quantized first (E-3, CD-02), Y is computed in f64 without
rounding, then `W_t = q_t·Y·(1 + F)·G·Part·c_k` (E-12). `C` does not enter the quantization scale (OQ-002).
`(1 + A)` may be negative only through negative mods; the clamp of the base bucket belongs to `01`; the engine clamps
`Y ≥ 0` after adding the CO term (Decision; the inspiration clamps each type at 0, JS L9414).

Multiplying uses `B'` including the Incarnon flat (Kunai Incarnon: "CO-bonus DOES use base damage increase
Evolution", catalogue) and `G_F` multiplies the whole product, so G_F and G are mathematically interchangeable for
`multiplying` and `none` attacks; the distinction matters only for `adding`. The Kunai evidence is a measurement of
GunCO (Galvanized Shot) on the Incarnon form, and the CO page carries the same note on both Kunai rows (123, 124); it
says nothing about a conditional Incarnon perk on another weapon.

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
`co_ms_factor`, `co_dot_mode`, `mproj_mode`. The data pipeline fills them from the catalogue (§2.14); attacks not in
the catalogue receive the first matching default:

| # | Attack kind (data: `ShotType`, parent link `parent(a)` of `06` E-6.23, `07` attack type) | Default | Source |
|---|---|---|---|
| D1 | named in the `Data attack` column of §2.14 (resolution rule there) | the row | catalogue |
| D2 | melee slam, heavy slam, glaive heavy-attack explosion, any radial melee explosion | `none` | `W:Condition_Overload` §Notes; `F:melee` §6 |
| D3 | radial child (`ShotType = AoE`) of a **projectile** parent (rocket explosion, grenade, embedded explosion) | `none` | CO Mechanic §Mechanics ("Projectile Explosion Radius") |
| D4 | radial child of a **hitscan** parent (hitscan explosion) | `adding`, `direct_target_only`, `co_ref = parent`, ρ_co = B_ref(parent)/B_ref(a) (UNVERIFIED for uncatalogued attacks; every catalogued hitscan-AoE row whose note says the CO scales off the hitscan damage follows it; the Incarnon radial rows 11, 14 and 148 scale off their own base instead, §2.14; OQ-429) | CO Mechanic §Mechanics ("Hitscan Explosion ... only on directly-hit target"), catalogue notes "CO-bonus scales off hitscan damage" |
| D4a | beam AoE (no separate data attack today; Glaxion Vandal row 45) | `adding`, ρ_co = 1 relative to the beam, on **every** target in the AoE (no `direct_target_only`) | CO Mechanic §Mechanics lists "Beam AoE (e.g., Glaxion Vandal)" among forms that apply CO, with no direct-target clause; row 45 has none |
| D5 | embedded cloud: the directly embedded target | `adding`, ρ_co = 1; other targets `none` | CO Mechanic §Mechanics (Pox, Torid) |
| D5a | non-radial child projectile (`ShotType = Projectile`) whose `parent(a)` is a projectile attack (cluster bomblets, child bombs) | `adding`, `co_ref = parent`, ρ_co = B_listed(parent)/B_listed(a), `co_tested = false` (UNVERIFIED; OQ-409) | CO Mechanic §Application Behaviors, behaviour #2: "Child projectiles that spawn from a parent projectile (CO-bonus uses parent projectile damage …): Kuva Bramma's Cluster Bomb Contact, Kulstar's Cluster Bombs"; catalogued children follow it (Kulstar 200/75, Zarr 25/15, Kuva Zarr 50/15) except Phantasma (row 63, `multiplying`) |
| D5b | standalone AoE attack with no parent (06 EC-06-73: Glory, Talons, Neutralizer grenade) and data attacks with `ShotType = DoT` (lingering damage such as Tysis "Corrosive DoT", Cryotra "Cold Field") | `none` | CO Mechanic §Mechanics (radial explosion and cloud radius do not apply CO); Tysis "Does not affect DoT"; Cryotra row note "CO does not apply to the AoE" |
| D6 | everything else (hitscan, projectile, beam, melee hit, thrown) | `adding`, ρ_co = 1, `co_tested = false` | CO Mechanic §Primaries: "Anything not listed should be assumed to be Additive with +100% bonus" |

The wiki's observation that projectile attacks *tend* to be `multiplying` is **not** a default: the page instructs
adding for unlisted attacks, and the listed untested weapons (`F:addmul` §1.9 "Not tested yet") stay at D6 with
`co_tested = false` so the UI can flag them (OQ-409). D5a is a stated mechanism, not a guess about one weapon, so it
precedes D6. Archgun attacks use the same rules, but `b_co = 0` (§2.1). Partial and quick shots are separate data
attacks (`06`: Lanka "Partially Charged Shot", Cinta "Quick Shot"); uncatalogued ones take D6.

### 2.6 CO base reference

| `co_ref` | Meaning | ρ_co in the catalogue | Engine |
|---|---|---|---|
| `self` | CO scales off the attack's own base | `B_co / B_listed(a)` | `B_co = ρ_co·B_ref(a)` |
| `uncharged` | CO scales off the uncharged (or partially charged) value of the same attack | as listed (bows 0.5) | as `self` |
| `parent` | CO scales off the parent projectile or hitscan attack (child projectiles incl. D5a and Kuva Bramma row 202, hitscan AoE whose row says "CO-bonus scales off hitscan damage" or "Based on hitscan damage", Pox cloud, Mutalist Cernos cloud spawned by the charged shot: `parent_variant`) | listed value of the named variant | `B_co = ρ_co·B_ref(a)`; ρ_co is the listed value on a single-weapon row and is recomputed for each variant on a family row (rule below) |
| `fixed` | CO scales off a constant | – | `B_co = B_co^abs` (Noctua 200 / 2500 / 200, Artemis Bow 75 per arrow, Sporelacer secondary 57) |

**Family rows with `co_ref = parent` (the single statement of the rule; §2.14's column notes refer here).** A
`parent` row states a mechanism, "the CO base is the parent's base", and gives its numbers for one named variant. The
data pipeline therefore gives every variant v of a family `parent` row, the named one included,
`ρ_co(v) = B(parent of v)/B(a of v)`, where B is the data attack's total base (unmodded, without the Incarnon flat:
the computation D4 and D5a use), and the data-build report lists each variant whose ratio differs from the listed
one; where either base is 0 or the parent link is missing, the listed ratio is used and reported (Decision). The
listed ratio is not kept on such a row because the parent-to-child base ratio belongs to each variant's data, not to
the attack type. Every other row keeps its listed ratio for all its variants (§2.14 column notes, kept-ratio
Decision): there the ratio is a property of the attack (pellet or arrow count, heavy multiplier, charge reference).
On the single-weapon `parent` rows the listed ratio equals the data ratio to the page's rounding (rows 6, 42, 43, 56,
57, 80, 83, 84, 121, 130, 180, 202; row 181 lists 0.33 for 1000/3000; rows 28, 45 and 137 are not comparable: a
`parent_variant` cloud, a beam AoE with no data attack (D4a) and a modular weapon with no data base), so they keep the
listed value. The catalogue has no family `parent` row: rows 11, 14 and 148, which the T18 data build found under
this heading (CONTRACTS T18-R15), are `self` rows (§2.14, "Incarnon radial rows").

Progenitor: B_ref includes the valence bonus V (fixed for hitscan and melee in U31.1.7, for projectiles in
U31.2/U31.5; "never broken on multiplicative cases", CO Mechanic patch history), so `ρ_co·B_ref` scales with it.
Strength: for exalted weapons whose base scales with Str (model 1 of `01` E-1.1: `m_str = (Str + ΣStr_ex)·R_r`),
B_ref already contains m_str; the `fixed` rows are exactly the documented cases where CO does **not** scale with
Str. Incarnon flat: excluded from `B_ref` (adding), included in `B'` (multiplying).

### 2.7 Bows and charge weapons

- Fully charged bows deal 2× their uncharged damage; adding-CO uses the uncharged value: ρ_co = 0.5 (Cernos family,
  Daikyu Prime, Paris family, Dread charged, Kuva Drakgoon charged) (catalogue).
- Other references the page labels **uncharged** ("CO-bonus only applies to base (uncharged) damage" or "Uses
  uncharged damage value"): Evensong 325/500 = 0.65, Ballistica 0.25, Ballistica Prime 0.5, Rakta Ballistica 0.25.
  References the page labels **partially charged** ("only applies to base (partially charged) damage"): Lanka
  200/525 = 0.381, Miter 200/500 = 0.4. Drakgoon 400/700 = 0.5714 carries no note on the page (catalogue rows 33,
  37, 50, 51, 97, 98, 100).
- Charge level below full: partial and quick shots are separate data attacks with their own damage and charge time
  (`06` §5, "no interpolation", OQ-607), so the engine never scales a charged attack by a charge fraction. Bow charge
  scaling, a G_F member (§3.1), is therefore 1 for every data attack: the charge is already in the data attack's
  damage (`06`). Each catalogued charged attack keeps its uncharged-reference ρ_co; each partial or quick shot
  attack has its own row or a §2.5 default (Decision; whether a partially charged shot's CO base also follows the
  uncharged value is UNVERIFIED, OQ-410).
- Uncharged bow shots are separate attacks at D6 (`adding`, ρ_co = 1; "Paris's Uncharged Shot" is the wiki's example
  of intended behaviour).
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
table row; the general rule D5a (§2.5) covers it and row 202 records it: data "Cluster Bomb Contact" 49 Impact, parent
"Charged Shot" 187 Impact (06 E-6.23 override), ρ_co = 187/49 = 3.8163 (computed from the data, UNVERIFIED in game,
OQ-409; TV-04-31). Phantasma child bombs are `multiplying` at ratio 1 (the documented exception to D5a).

### 2.9 Hitscan AoE (hitscan explosions)

Ambassador alt-fire, Ferrox, Tenet Ferrox, Opticor, Opticor Vandal, Trumna, Mausolon main and alt: `adding` with
`co_ref = parent`, scaled from the hitscan damage (each row's note: "CO-bonus scales off hitscan damage" or "Based on
hitscan damage"). The Braton-family, Burston-family and Zylok-family Incarnon radial attacks (rows 11, 14, 148) carry
no such note and scale off their own base without the Incarnon flat: `adding`, `co_ref = self`, ρ_co = 1 (§2.14,
"Incarnon radial rows"). On all of them the radial instance receives CO **only on the directly hit target**
(`direct_target_only`; every one of these rows carries the page note "Radial hit only receives CO bonus on target
directly hit"), and the radial attack is not multiplied by multishot (`06` owns the instance count). Every other target in the radius gets `none`
(multi-target mode only). Beam AoE (Glaxion Vandal, row 45) is different: the page lists "Beam AoE" among the forms
that apply CO with no direct-target clause and row 45 has no such note, so every target in a beam AoE gets the CO term
(D4a; it matters only in multi-target mode, and the data has no separate beam-AoE attack). Primary Compression on these attacks is **additive with the base
bucket** (§3.1, `W:Primary_Compression` table "Adds"), so it does not touch the CO term either way.

### 2.10 Attacks where CO does nothing

`none` rows: Coda Bassocyst alt-fire, Evensong charged radial, Proboscis Cernos radial and tendrils, Tenet Tetra
alt-fire AoE, Vadarya Prime lightning strikes, Zhuge Prime embedded explosion, Akarius Prime detonation, Azima turret
bullets, Balefire Charger uncharged and charged, Castanas and Sancti Castanas detonations, Kompressa Prime radial,
Sonicor impact and wave, Stug blob impact and Incarnon form, Scyotid alt-fire grab; Latron Incarnon's AoE ("in any
way"); Ferrox embedded alt-fire (prose); Exodia Contagion embed DoT and explosion; Cryotra cloud; Arbucep 228-damage
AoE. Plus the defaults D2 and D3. With T-04 on, `none` stays `none` (overview T-04).

### 2.11 Archguns

Only Secondary Shiver (archgun bottom arcane slot) and Shattering Frost apply. Behaviours: Arbucep direct (all six
projectiles), Kuva Ayanga direct, Corvas Prime uncharged and charged, Grattler, Larkspur Prime alt-fire, Mandonel
uncharged, Velocitus uncharged and charged are `multiplying`; Corvas (atmosphere), Fluctus and Mandonel charged are
`adding` at 1.0; Mausolon radial attacks are hitscan AoE (§2.9). Arcane class restrictions on archguns: §5.4.

### 2.12 Melee: stances, heavy attacks, melee projectiles

```text
E-4.6  Stance hit j of input `in` (a consequence of 07 E-7.20 / E-7.20b with E-4.3)
  S_j (light-type strikes) and H_j (heavy strikes) are ST-1 base factors, never G members (07 E-7.20, E-7.20b;
  overview 2.4 `mult_other`, as adopted 2026-11-24): B'_j = S_j·(B' − X⁰) + X⁰, X⁰ the stance-exempt part of the
  Incarnon flat (07 E-7.20; 0 except the Ack & Brunt Evolution II perks, flag `stance_exempt`, §5.12) (heavies:
  H_j·(B' − X) + X), B_ref,j = S_j·B_ref (heavies: H_j·B_ref); E-4.3 is evaluated with B' := B'_j and
  B_ref := B_ref,j, and the adding CO term carries r_in:
  adding      : Y_j = B'_j·max(0, 1 + A)·G_F + r_in·κ·B_co,j·C     B_co,j = ρ_co·B_ref,j (fixed rows: B_co^abs)
                (X = 0, light strike, not a `co_ref = fixed` row:
                 Y_j = B'·S_j·max(0, 1 + A)·G_F + r_in·κ·S_j·ρ_co·B_ref·C)
  multiplying : Y_j = B'_j·max(0, 1 + A)·(1 + ρ_co·C)·G_F                 (no r_in)
  none        : Y_j = B'_j·max(0, 1 + A)·G_F
  then        : Y_j ← max(0, Y_j)                                         (as E-4.3)
  r_in of a wave that a catalogue row covers (rows 188-189, Exalted Blade family): 1 (07 E-7.21, OQ-444)
```

- r_in is supplied by `07` E-7.21, the owner of the data and of its lookup (overview §7.2): the CO Mechanic §Stances
  table (63 stance rows, Butcher's Revelry … Hysteria; range 0.25 Fracturing Wind block to 2.33 Mountain's Edge heavy;
  Exalted Blade 1.22-1.30 on every tested input; High Noon and Bullet Dance 1.00 everywhere) as a fraction. The
  shared-combo columns (Slide, Wall, Aerial, Heavy, Finisher), authoritative on the first row of each class (later
  rows leave them blank, except Four Riders and Blind Justice, which repeat their class's first-row Slide 100 %; `07`
  §7.6), apply to every stance of that class **and to stanceless weapons of the class** (a stanceless Dual Daggers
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
  G_F.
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
  compat  : with D-056 Compat on, the n inside the seed's C is the compat count of the last bullet below
```

- CO is part of the modded base of procs, including Slash, on melee (`W:Condition_Overload` §Notes) and on guns
  (consequence of the same recalculation; the wiki states it for melee only).
- The seed uses the same Y as the hit, so G_F members stay out of the CO part of the seed on adding attacks
  (Decision; UNVERIFIED, OQ-403; `F:buffs` Q4).
- Radial Blast, Electricity and Gas procs carry the initial target's CO-boosted value to other targets
  (multi-target only).
- An extra hit's DoT uses the extra hit as seed (E-14), which already contains the parent's CO term.
- Lingering damage that the data stores as its own attack is an attack, not a `co_dot_mode` of its parent: Tysis
  "Corrosive DoT" (`ShotType = DoT`, child of "Normal Attack") is `none` by D5b, which is the same result as row
  145's `no_dot_co`; Pox "Poison Cloud" (`ShotType = AoE`, child of "Spore Impact") is row 130, `adding` with
  `co_ref = parent` (ρ_co 2.5) and `per_tick`: each cloud tick on the embedded target is an instance evaluated with
  E-4.3 and the C of the target state at that tick. `co_dot_mode` applies only to status DoTs (E-13) seeded by an
  attack's hits.
- Compatibility profile (D-056 Compat): the C of a DoT seed (`co_dot_mode = seed`) uses n = the number of status
  types present on the target at the inducing instance with that instance's own procs and the procs of every earlier
  instance applied (the D-030 compat state, `timelineStatus`; expired stacks do not count), +1 when T-06 is on and no
  Viral stack is live; T-05 `manual(N)` gives N; n = 0 when the enemy is immune to every status, `manual(N)`
  included. The instance's own damage keeps the T-05 count (`weapon_types` in oracle scenarios without `o.ms`), and
  n_COL keeps D-060's compat value. Source: `min.pretty.js@7bb6` L10834-10859, L12028-12033 (timeline:
  L10100-10143, own procs at L10118); the direct-hit maps keep `getCountDifferentStatuses` (L9239-9240, L9377).
  TV-04-49.

### 2.14 Per-attack catalogue (ingestable)

Source of rows 1-201: `W:Condition_Overload_(Mechanic)` §Attack Catalog (cached 2026-11-23, page last edited
2026-11-23; community-tested, spreadsheet references on the page). Rows were extracted mechanically from the cached
wikitext and checked by hand; in review a script compared all 201 rows against the cached table again (behaviour,
values, flags). Row 202 comes from the page's prose (§Application Behaviors, behaviour #2) and the §2.5 rule D5a.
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
  beam AoE, Zenith disk bonk, Azima turret bullets, Scyotid grab, Destreza spectral rapiers, Noctua Wordwarden,
  Exalted Blade family waves, Exodia Contagion); the row is kept for an attack another document defines (`07` for
  waves, Exodia Contagion and stance-mapped projectiles, which carry the wiki attack name as their id: the wave ids
  `Light Waves` and `Heavy Waves` of `07` E-7.43) and is otherwise not modelled.
- Family rows: `A/B/Prime/Vandal/Mk1/Prisma`: the tokens `Mk1`, `Prime`, `Vandal`, `Prisma` expand to `Mk1-A`,
  `A Prime`, `A Vandal`, `Prisma A`; any other token is a full weapon name.
- `Behaviour`: `adding`, `multiplying`, `none`.
- `B listed`, `B_co wiki`: the page's unmodded damage and "CO damage bonus at +100 %" (HP). Incarnon rows show both
  values with and without the flat ("100 or 124").
- `ρ_co` = `B_co wiki / B listed` (first value for Incarnon rows; archgun rows give only the ratio). For Incarnon
  rows ρ_co = 1 relative to B_ref (the flat is excluded by E-4.3). For `fixed` rows the engine ignores ρ_co.
  ρ_co is a ratio and is applied to the data attack's own B_ref. Where the page's `B listed` differs from the data
  attack's total base (pellet or arrow count: Drakgoon ×10, Cernos Prime ×3, Bubonico and Bronco Prime Incarnon ×7;
  heavy-attack multiplier: Stropha 2800 vs 700, Argo & Vel 600 vs 200; data revision: Tenet Agendus 2880; the other
  variants of a family row), the ratio is kept unchanged for every variant (Decision: the page measured the displayed
  damage, whose extra factor the engine carries in `G` or in the pellet count, so the ratio transfers); the data-build
  report lists every such row. The one exception is a family row with `co_ref = parent`, whose ratio is recomputed
  per variant (§2.6, the single statement of that rule; the catalogue has no such row today). Rows 11, 14 and 148
  are `self` rows whose page value includes the Incarnon flat ("Incarnon radial rows" below), not data revisions.
- `co_ref`, `B_co^abs`, `Flags`: §2.6; flags: `direct_target_only` (radial; CO only on the directly hit target),
  `flat_excluded` / `flat_included` (documentation of E-4.3), `no_combo` (`co_omit = {combo}`),
  `ms_proj_factor=0.65` (κ_ms), `no_dot_co` / `no_embedded_dot_co` (`co_dot_mode = exclude`), `dot_recalc_per_tick`
  (`per_tick`), `wdmg_mode=…` (`mproj_mode`), `off_with=…` (CO is 0 while that augment is equipped),
  `swift_conclusion_in_C` (documentation: the page's note that Swift Conclusion's +200 % is additive with the CO
  term; the term itself comes from §2.1 and §5.12 for both Kunai variants, rows 123 and 124),
  `cond_flat_excluded` (E-4.3: Hitman's Opportunity multiplies B_ref on the multiplying Dread Incarnon form; OQ-442),
  `child_aoe=none` / `aoe_child=none` (the radial child is `none`),
  `mag_mult_in_G` (Tenet Plinx alt-fire magazine multiplier is a G member and multiplies CO), `no_data_attack`,
  `prose_row` (not in the page's table), `note_*` (no engine effect), `ui_5x_UNVERIFIED`, `table_pct_257_vs_267`
  (OQ-411).

**Resolution rule (data pipeline).** Every row MUST resolve: each expanded variant name must be a data weapon and
each `Data attack` name must be one of its `AttackName`s, unless the row carries `no_data_attack`. An unresolved row
fails the data build; it never falls back to a §2.5 default. Two rows that resolve to the same data attack must agree
on behaviour and ρ_co (rows 165 and 166 do) or carry `parent_variant`. A golden test asserts that all 202 rows
resolve against the pinned data snapshot and that no data attack is matched by two disagreeing rows. Data attacks
that no row names receive the §2.5 defaults, with `co_tested = false`.

Vulcax (row 197): the page measures normal attack plus AoE together (500 + 100 → 1000); the engine puts the whole CO
base on the hitscan normal attack (ρ_co = 2.0 of 500) and `none` on the AoE child, which reproduces the measured total
on the target (Decision). Arbucep (row 170): the six projectiles of the burst are the data attacks "1st Attack" …
"6th Attack"; their children "Nth Attack Radial Attack" (the 228-damage AoE) are `none` by D3. Stinger (row 196) is
`adding` at ratio 1 with its embedded DoT excluded (`co_dot_mode = exclude`).

Incarnon radial rows (11, 14, 148; Decision, 2026-12-02, settling CONTRACTS T18-R15). Each family row gives its
values for one variant with the Evolution II flat on the radial: "Listed values for Braton Prime with inactive Daring
Reverie" 74 → 70, "Listed values for Burston Prime" 55 → 13, "Listed Values for Zylok Prime with inactive Precision's
Payoff" 776 → 700 (CO page cached lines 221, 227, 505). The listed value is the radial's data base plus the flat:
Braton Prime 70 + 4 (Daring Reverie X of the Prime, `W:Braton_Incarnon_Genesis` L51-58) and Burston Prime 13 + 42
(both Evolution II perks, `W:Burston_Incarnon_Genesis` L50-61, fetched 2026-12-02). The Zylok Prime's 776 is 700 + 76,
the X that `W:Zylok_Incarnon_Genesis` (L49-65, fetched 2026-12-02) gives the Zylok, while the Prime's is 30 (row 149:
"500 or 530"); this slip of the page (UNVERIFIED) leaves the CO value untouched. In all three the CO value is the
radial's own data base without the flat (70, 13, 700), so the rows take the Incarnon-row convention of the column
notes: ρ_co = 1 relative to B_ref, `co_ref = self`, flag `flat_excluded`, `B listed` written "without or with the
flat". They carry no "scales off hitscan damage" note, and the Zylok row rules out the parent reading: the Zylok
Prime hitscan "Incarnon Form" is 500 (row 149 and the data), so B_co = B_ref(parent) would give 500, not the measured
700. In the Braton and Burston families the radial and its hitscan parent have the same data base (Braton and
Mk1-Braton 50, Braton Vandal 65, Braton Prime 70; Burston 3, Burston Prime 13), so the two readings agree there. The
ratios the rows carried before (0.9459, 0.2364, 0.9021: B_co wiki over B listed with the flat) are withdrawn. The
inspiration agrees whenever an Incarnon flat perk is equipped: `addDmgToBase` puts the flat on every attack
(`min.pretty.js@7bb6` L13206-13218) and its flat path adds `(B' − X)·C` to every attack that is not `isCoMult`, AoE
included (L9405-9416); without a flat it gives AoE no CO term at all (L9390-9399), which register row D-059 already
records. TV-04-50.

Exalted Blade family (rows 188-189; Decision, UNVERIFIED, OQ-444): the page's exalted table (cached lines 760-762, added
in revision 2806085 of 2026-09-07) names "Light Waves" (250 → 500, Adding) and "Heavy Waves" (250 → 250, Multiplying)
for Exalted Umbra Blade only. `Module:Weapons/data` gives Exalted Blade, Exalted Prime Blade and Exalted Umbra Blade
identical entries apart from name, image, internal path, polarities and user (cached `Weapons_data_melee.lua` lines
5052-5262, compared line by line), the wiki lists the Prime and Umbra blades as variants of Exalted Blade
(`W:Exalted_Weapon` line 50), and `07` E-7.43 treats every exalted weapon name as its data Family. The CO behaviour of
the waves is a property of the wave projectile, which the three share, so both rows list all three weapons; the page's
own default for unlisted attacks ("assumed to be Additive with +100%") would give Exalted Blade and Exalted Prime Blade
D6 instead (alternative, TV-04-46). The waves have no data attack: `07` synthesizes them with the ids `Light Waves`
(light and slide waves) and `Heavy Waves` (E-7.43), and the rows resolve to those instances; Desert Wind waves, which
`07` also ids `Light Waves`, are not on the rows and take D6.

| # | Class | Weapon(s) | Attack | Data attack | Behaviour | B listed | B_co wiki | ρ_co | co_ref | B_co^abs | Flags |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Primary | Acceltra | Normal Attack | Rocket Impact | adding | 35 | 26 | 0.7429 | self | – | – |
| 2 | Primary | Aeolak | Normal Attack | = | multiplying | 60 | 60 | 1 | self | – | – |
| 3 | Primary | Aeolak | Alt-fire | Alt-Fire | multiplying | 97 | 97 | 1 | self | – | – |
| 4 | Primary | Alternox | Normal Attack | = | multiplying | 62 | 62 | 1 | self | – | – |
| 5 | Primary | Alternox Prime | Normal Attack | = | multiplying | 75 | 75 | 1 | self | – | – |
| 6 | Primary | Ambassador | Alt-fire Hitscan Radial Attack | Charged AoE (parent Charge) | adding | 800 | 600 | 0.75 | parent | – | direct_target_only |
| 7 | Primary | Arca Plasmor | Normal Attack | = | multiplying | 600 | 600 | 1 | self | – | – |
| 8 | Primary | Tenet Arca Plasmor | Normal Attack | = | multiplying | 760 | 760 | 1 | self | – | – |
| 9 | Primary | Basmu | Main-fire | Auto | multiplying | 39 | 39 | 1 | self | – | – |
| 10 | Primary | Battacor | Main-fire | Normal Attack | multiplying | 66 | 66 | 1 | self | – | – |
| 11 | Primary | Braton/Mk1/Prime/Vandal | Incarnon Form Radial Attack | Incarnon Form AoE | adding | 70 or 74 (with Evolution II; the page lists 74) | 70 | 1 | self | – | direct_target_only, flat_excluded |
| 12 | Primary | Bubonico | Main-fire | Auto | multiplying | 287 | 287 | 1 | self | – | – |
| 13 | Primary | Bubonico | Alt-fire | Burst | multiplying | 9 | 9 | 1 | self | – | – |
| 14 | Primary | Burston/Burston Prime | Incarnon Form Radial Attack | = | adding | 13 or 55 (with Evolution II; the page lists 55) | 13 | 1 | self | – | direct_target_only, flat_excluded |
| 15 | Primary | Buzlok | Normal Attack | = | multiplying | 60 | 60 | 1 | self | – | – |
| 16 | Primary | Buzlok | Alt-fire | Beacon | multiplying | 3 | 3 | 1 | self | – | – |
| 17 | Primary | Catchmoon (Primary) (Tremor) | Normal Attack | Catchmoon (Primary): Normal Attack | multiplying | 216 | 216 | 1 | self | – | – |
| 18 | Primary | Cedo/Cedo Prime | Alt-fire | Alt-Fire Glaive | multiplying | 20 | 20 | 1 | self | – | – |
| 19 | Primary | Cernos | Charged Attack | Charged Shot | adding | 380 | 190 | 0.5 | uncharged | – | – |
| 20 | Primary | Cernos Prime | Charged Attack | Charged Horizontal/Vertical Shot | adding | 552 | 276 | 0.5 | uncharged | – | – |
| 21 | Primary | Coda Bassocyst | Normal Attack | = | multiplying | 808 | 808 | 1 | self | – | – |
| 22 | Primary | Coda Bassocyst | Alt-fire | Alt-Fire | none | 303 | 0 | 0 | self | – | – |
| 23 | Primary | Coda Hema | Normal Attack | = | multiplying | 52 | 52 | 1 | self | – | – |
| 24 | Primary | Rakta Cernos | Charged Attack | Charged Shot | adding | 470 | 235 | 0.5 | uncharged | – | – |
| 25 | Primary | Mutalist Cernos | Uncharged Attack | Uncharged Shot | multiplying | 205 | 205 | 1 | self | – | – |
| 26 | Primary | Mutalist Cernos | Charged Attack | Charged Shot | adding | 410 | 205 | 0.5 | uncharged | – | – |
| 27 | Primary | Mutalist Cernos | Uncharged AoE Toxin Cloud | Toxin Cloud, parent_variant Uncharged Shot | multiplying | 5 | 5 | 1 | self | – | – |
| 28 | Primary | Mutalist Cernos | Charged AoE Toxin Cloud | Toxin Cloud, parent_variant Charged Shot | adding | 5 | 205 | 41 | parent | – | – |
| 29 | Primary | Cinta | Uncharged Attack | Quick Shot | multiplying | 450 | 450 | 1 | self | – | – |
| 30 | Primary | Cinta | Charged Attack | Charged Shot | multiplying | 800 | 800 | 1 | self | – | – |
| 31 | Primary | Cinta | Perfect Shot | = | multiplying | 600 | 600 | 1 | self | – | – |
| 32 | Primary | Daikyu Prime | Charged Attack | Charged Shot | adding | 750 | 375 | 0.5 | uncharged | – | – |
| 33 | Primary | Drakgoon | Charged Attack | Charged Shot | adding | 700 | 400 | 0.5714 | uncharged | – | – |
| 34 | Primary | Kuva Drakgoon | Charged Attack | Charged Shot | adding | 460 | 230 | 0.5 | uncharged | – | – |
| 35 | Primary | Dread | Charged Attack | Charged Shot | adding | 336 | 168 | 0.5 | uncharged | – | – |
| 36 | Primary | Dread | Incarnon Mode | Incarnon Form Charged Shot | multiplying | 400 | 400 | 1 | self | – | cond_flat_excluded |
| 37 | Primary | Evensong | Charged Attack | Charged Shot | adding | 500 | 325 | 0.65 | uncharged | – | – |
| 38 | Primary | Evensong | Charged Radial Attack | = | none | 150 | 0 | 0 | self | – | – |
| 39 | Primary | Exergis | Normal Attack | = | multiplying | 1620 | 1620 | 1 | self | – | – |
| 40 | Primary | Felarx | Normal Attack | = | multiplying | 760 | 760 | 1 | self | – | – |
| 41 | Primary | Felarx | Incarnon Mode | Incarnon Form | multiplying | 600 | 600 | 1 | self | – | – |
| 42 | Primary | Ferrox | Hitscan AoE Direct | Radial Attack (parent Charged Shot) | adding | 100 | 350 | 3.5 | parent | – | direct_target_only |
| 43 | Primary | Tenet Ferrox | Hitscan AoE Direct | Radial Attack (parent Charged Shot) | adding | 60 | 200 | 3.3333 | parent | – | direct_target_only |
| 44 | Primary | Fulmin | Semi-Mode | Semi-Auto Mode | multiplying | 500 | 500 | 1 | self | – | – |
| 45 | Primary | Glaxion Vandal | Normal Attack Hitscan AoE | – | adding | 29 | 29 | 1 | parent | – | no_data_attack |
| 46 | Primary | Harpak | Alt-fire | Harpoon | multiplying | 100 | 100 | 1 | self | – | – |
| 47 | Primary | Hema | Normal Attack | = | multiplying | 47 | 47 | 1 | self | – | – |
| 48 | Primary | Javlok | Main-fire | Projectile Impact | multiplying | 160 | 160 | 1 | self | – | – |
| 49 | Primary | Latron/Latron Prime | Incarnon Mode | Incarnon Form | multiplying | 50 | 50 | 1 | self | – | child_aoe=none |
| 50 | Primary | Lanka | Charged Attack | Charged Shot | adding | 525 | 200 | 0.381 | uncharged | – | – |
| 51 | Primary | Miter | Charged Attack | Charged Shot | adding | 500 | 200 | 0.4 | uncharged | – | – |
| 52 | Primary | Miter | Incarnon Mode | Incarnon Form | multiplying | 60 | 60 | 1 | self | – | – |
| 53 | Primary | Nataruk | Charged Attack | Charged Shot | multiplying | 900 | 900 | 1 | self | – | – |
| 54 | Primary | Nataruk | Perfect Shot | = | multiplying | 900 | 900 | 1 | self | – | – |
| 55 | Primary | Nunchasa | Alternate Fire | Alt-Fire | multiplying | 1000 | 1000 | 1 | self | – | – |
| 56 | Primary | Opticor | Charged Hitscan Direct Hit Radial Attack | Charged Shot AoE (parent Charged Shot) | adding | 400 | 1000 | 2.5 | parent | – | direct_target_only |
| 57 | Primary | Opticor Vandal | Charged Hitscan Radial Attack | Charged Shot AoE (parent Charged Shot) | adding | 200 | 400 | 2 | parent | – | direct_target_only |
| 58 | Primary | Paracyst | Alt-fire | Infested Harpoon; Infested Harpoon Contact | multiplying | 15 | 15 | 1 | self | – | – |
| 59 | Primary | Paris | Charged Attack | Charged Shot | adding | 320 | 160 | 0.5 | uncharged | – | – |
| 60 | Primary | Paris Prime | Charged Attack | Charged Shot | adding | 360 | 180 | 0.5 | uncharged | – | – |
| 61 | Primary | Mk1-Paris | Charged Attack | Charged Shot | adding | 230 | 115 | 0.5 | uncharged | – | – |
| 62 | Primary | Paris/Paris Prime | Incarnon Mode | Incarnon Form Charged Shot | multiplying | 520 | 520 | 1 | self | – | – |
| 63 | Primary | Phantasma | Alt-fire Child Bomb | Cluster Bombs Impact | multiplying | 3 | 3 | 1 | self | – | – |
| 64 | Primary | Phantasma Prime | Alt-fire Child Bomb | Cluster Bombs Impact | multiplying | 3 | 3 | 1 | self | – | – |
| 65 | Primary | Proboscis Cernos | Radial attack | Charged Shot Explosion | none | 1003 | 0 | 0 | self | – | – |
| 66 | Primary | Proboscis Cernos | Tendrils | Appendages | none | 90 | 0 | 0 | self | – | – |
| 67 | Primary | Quellor | Alt-fire | Alt-Fire | multiplying | 1400 | 1400 | 1 | self | – | – |
| 68 | Primary | Scourge | Throw | Spear Throw Impact | multiplying | 150 | 150 | 1 | self | – | – |
| 69 | Primary | Scourge Prime | Throw | Spear Throw | multiplying | 200 | 200 | 1 | self | – | – |
| 70 | Primary | Shedu | Normal Attack | = | multiplying | 71 | 71 | 1 | self | – | – |
| 71 | Primary | Sporelacer (Primary) (Tremor) | Normal Attack | Sporelacer (Primary): Normal Attack | multiplying | 127 | 127 | 1 | self | – | – |
| 72 | Primary | Stahlta | Main-fire | Auto | multiplying | 52 | 52 | 1 | self | – | – |
| 73 | Primary | Stahlta | Alt-fire | Alt-Fire | multiplying | 600 | 600 | 1 | self | – | – |
| 74 | Primary | Steflos/Steflos Prime | Normal Attack | = | multiplying | 320 | 320 | 1 | self | – | – |
| 75 | Primary | Tenet Envoy | Normal Attack | Grenade Impact | multiplying | 100 | 100 | 1 | self | – | – |
| 76 | Primary | Tenet Tetra | Alt-fire AoE | Grenade AoE | none | 1000 | 0 | 0 | self | – | – |
| 77 | Primary | Tombfinger (Primary) (Brash) | Normal Attack | Tombfinger (Primary): Normal Attack | multiplying | 38 | 38 | 1 | self | – | – |
| 78 | Primary | Torid | Main-fire | Grenade Impact | multiplying | 100 | 100 | 1 | self | – | – |
| 79 | Primary | Torid | Toxin AoE Cloud | Poison Cloud | multiplying | 40 | 40 | 1 | self | – | – |
| 80 | Primary | Trumna | Main-fire Hitscan Radial Attack | Auto AoE (parent Auto) | adding | 50 | 82 | 1.64 | parent | – | direct_target_only |
| 81 | Primary | Trumna | Alt-fire | Grenade Impact | multiplying | 100 | 100 | 1 | self | – | – |
| 82 | Primary | Vadarya Prime | Primary Fire Lightning Strikes | Normal Attack | none | 400 | 0 | 0 | self | – | – |
| 83 | Primary | Zarr | Cannon Child Bomb | Cannon Mode Cluster Bomb Contact | adding | 15 | 25 | 1.6667 | parent | – | – |
| 84 | Primary | Kuva Zarr | Cannon Child Bomb | Cannon Mode Cluster Bomb Contact | adding | 15 | 50 | 3.3333 | parent | – | – |
| 85 | Primary | Zenith | Alt-fire Disk Bonk | – | multiplying | 10 | 10 | 1 | self | – | no_data_attack |
| 86 | Primary | Zhuge Prime | Arrow Direct Hit | Arrow Impact | adding | 50 | 50 | 1 | self | – | note_quantized_48.4375 |
| 87 | Primary | Zhuge Prime | Arrow Embedded Explosion | Arrow Explosion | none | 40 | 0 | 0 | self | – | – |
| 88 | Secondary | Acrid | Normal Attack | = | adding | 43 | 43 | 1 | self | – | – |
| 89 | Secondary | Akarius Prime | Rocket Impact | = | multiplying | 68 | 68 | 1 | self | – | – |
| 90 | Secondary | Akarius Prime | Rocket Detonation | = | none | 509 | 0 | 0 | self | – | – |
| 91 | Secondary | Atomos | Incarnon Mode | Incarnon Form | adding | 100 or 124 (with Evolution II) | 100 | 1 | self | – | flat_excluded |
| 92 | Secondary | Aegrit | Direct Hit | = | multiplying | 9 | 9 | 1 | self | – | – |
| 93 | Secondary | Angstrum/Prisma Angstrum | Incarnon Mode | Incarnon Form | multiplying | 30 | 30 | 1 | self | – | – |
| 94 | Secondary | Azima | Alt-Fire Turret Bullets | – | none | 20 | 0 | 0 | self | – | no_data_attack |
| 95 | Secondary | Balefire Charger | Uncharged Shot | = | none | 500 | 0 | 0 | self | – | – |
| 96 | Secondary | Balefire Charger | Charged Shot | = | none | 1000 | 0 | 0 | self | – | – |
| 97 | Secondary | Ballistica | Charged Shot | = | adding | 100 | 25 | 0.25 | uncharged | – | – |
| 98 | Secondary | Ballistica Prime | Charged Shot | = | adding | 76 | 38 | 0.5 | uncharged | – | – |
| 99 | Secondary | Ballistica Prime | Incarnon Mode | Incarnon Form | multiplying | 833 | 833 | 1 | self | – | – |
| 100 | Secondary | Rakta Ballistica | Charged Shot | = | adding | 300 | 75 | 0.25 | uncharged | – | – |
| 101 | Secondary | Bronco Prime | Incarnon Mode | Incarnon Form | adding | 238 or 448 (with Evolution II Perk 1) | 238 | 1 | self | – | flat_excluded |
| 102 | Secondary | Castanas | Normal Attack | Mid-Flight Detonation; Embedded Detonation | none | 160 | 0 | 0 | self | – | – |
| 103 | Secondary | Sancti Castanas | Mid-Flight Detonation | = | none | 300 | 0 | 0 | self | – | – |
| 104 | Secondary | Sancti Castanas | Embedded Detonation | = | none | 300 | 0 | 0 | self | – | – |
| 105 | Secondary | Catabolyst | Partial Reload Impact | = | multiplying | 11 | 11 | 1 | self | – | – |
| 106 | Secondary | Catabolyst | Reload From Empty Impact | = | multiplying | 11 | 11 | 1 | self | – | – |
| 107 | Secondary | Catchmoon (Secondary) | Normal Attack | = | multiplying | 256 | 256 | 1 | self | – | – |
| 108 | Secondary | Cestra | Normal Attack | = | adding | 26 or 36 (with Evolution II) | 26 | 1 | self | – | flat_excluded |
| 109 | Secondary | Cestra | Incarnon Mode | Incarnon Form | adding | 50 or 60 (with Evolution II) | 50 | 1 | self | – | flat_excluded |
| 110 | Secondary | Cyanex | Projectile Impact | = | multiplying | 50 | 50 | 1 | self | – | – |
| 111 | Secondary | Cyanex | Burst Mode | = | multiplying | 72 | 72 | 1 | self | – | – |
| 112 | Secondary | Despair | Incarnon Mode | Incarnon Form | adding | 60 or 120 (with Evolution II Perk 2) | 60 | 1 | self | – | flat_excluded |
| 113 | Secondary | Mara Detron | Normal Attack | = | adding | 40 | 40 | 1 | self | – | – |
| 114 | Secondary | Tenet Detron | Normal Attack | = | adding | 26 | 26 | 1 | self | – | ms_proj_factor=0.65 |
| 115 | Secondary | Tenet Detron | Burst Shot | = | adding | 26 | 26 | 1 | self | – | – |
| 116 | Secondary | Dual Toxocyst | Incarnon Mode | Incarnon Form | adding | 75 or 135 (with Evolution II Perk 1) | 75 | 1 | self | – | flat_excluded |
| 117 | Secondary | Epitaph | Charged Shot | = | multiplying | 300 | 300 | 1 | self | – | – |
| 118 | Secondary | Epitaph | Uncharged Direct Hit | = | multiplying | 100 | 100 | 1 | self | – | – |
| 119 | Secondary | Furis | Incarnon Mode | Incarnon Form | adding | 100 or 128 (with Evolution II) | 100 | 1 | self | – | flat_excluded |
| 120 | Secondary | Kompressa Prime | Radial Attack | Explosion | none | 184 | 0 | 0 | self | – | – |
| 121 | Secondary | Kulstar | Cluster Bombs | = | adding | 75 | 200 | 2.6667 | parent | – | table_pct_257_vs_267 |
| 122 | Secondary | Kunai | Normal Attack | = | adding | 46 | 46 | 1 | self | – | – |
| 123 | Secondary | Kunai | Incarnon Mode | Incarnon Form | multiplying | 40 | 40 | 1 | self | – | flat_included, swift_conclusion_in_C |
| 124 | Secondary | Mk1-Kunai | Incarnon Mode | Incarnon Form | multiplying | 24 | 24 | 1 | self | – | flat_included, swift_conclusion_in_C |
| 125 | Secondary | Laetum | Normal Attack | = | adding | 160 | 160 | 1 | self | – | note_devouring_attrition_ok |
| 126 | Secondary | Laetum | Incarnon Form | = | adding | 100 | 100 | 1 | self | – | note_devouring_attrition_ok |
| 127 | Secondary | Lato Vandal | Incarnon Mode | Incarnon Form | adding | 152 or 174 (with Evolution II Perk 1) | 152 | 1 | self | – | flat_excluded |
| 128 | Secondary | Lex Prime | Incarnon Mode | Incarnon Form | adding | 1200 or 1220 (with Evolution II) | 1200 | 1 | self | – | flat_excluded |
| 129 | Secondary | Tenet Plinx | Alt Fire Impact | Alt-Fire | multiplying | 1000 | 1000 | 1 | self | – | mag_mult_in_G |
| 130 | Secondary | Pox | DoT Cloud | Poison Cloud (parent Spore Impact) | adding | 20 | 50 | 2.5 | parent | – | dot_recalc_per_tick |
| 131 | Secondary | Seer | Normal Attack | = | multiplying | 101.01 | 101.01 | 1 | self | – | – |
| 132 | Secondary | Kuva Seer | Projectile Impact | = | multiplying | 131 | 131 | 1 | self | – | – |
| 133 | Secondary | Sepulcrum | Primary-Fire | = | multiplying | 48 | 48 | 1 | self | – | – |
| 134 | Secondary | Sepulcrum | Lock-On Mode | = | multiplying | 96 | 96 | 1 | self | – | – |
| 135 | Secondary | Sonicor | Projectile Impact | = | none | 150 | 0 | 0 | self | – | – |
| 136 | Secondary | Sporelacer (Secondary) | Normal Attack | = | adding | 90.5 | 57 | 0.6298 | fixed | 57 | – |
| 137 | Secondary | Sporelacer (Secondary) | Bomblet Impact | = | adding | 9 | 57 | 6.3333 | parent | – | – |
| 138 | Secondary | Stug | Blob Impact | Blob Embed; Blob Explosion | none | 4 | 0 | 0 | self | – | – |
| 139 | Secondary | Stug | Incarnon Form | Incarnon Form Blob Embed; Incarnon Form Blob Explosion; Incarnon Form Bounce Explosion | none | 50 | 0 | 0 | self | – | – |
| 140 | Secondary | Scyotid | Alt-Fire Grab | – | none | 320 | 0 | 0 | self | – | no_data_attack |
| 141 | Secondary | Sonicor | Projectile Wave | Explosion | none | 150 | 0 | 0 | self | – | – |
| 142 | Secondary | Tenet Diplos | Lock-on Mode | = | multiplying | 28 | 28 | 1 | self | – | – |
| 143 | Secondary | Tenet Spirex | Slug Impact | = | multiplying | 120 | 120 | 1 | self | – | – |
| 144 | Secondary | Tombfinger (Secondary) | Normal Attack | = | multiplying | 18 | 18 | 1 | self | – | – |
| 145 | Secondary | Tysis | Normal Attack | = | adding | 49 | 49 | 1 | self | – | no_dot_co |
| 146 | Secondary | Vasto Prime | Incarnon Mode | Incarnon Form | adding | 420 or 564 (with Evolution II Perk 2) | 420 | 1 | self | – | flat_excluded |
| 147 | Secondary | Zakti/Zakti Prime | Normal Attack | Zakti: Dart Impact; Zakti Prime: = | multiplying | 30 | 30 | 1 | self | – | – |
| 148 | Secondary | Zylok/Zylok Prime | Incarnon Form Radial Attack | = | adding | 700 or 776 (with Evolution II; the page lists 776, the Prime's X = 30 gives 730) | 700 | 1 | self | – | direct_target_only, flat_excluded |
| 149 | Secondary | Zylok Prime | Incarnon Mode | Incarnon Form | adding | 500 or 530 (with Evolution II) | 500 | 1 | self | – | flat_excluded |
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
| 165 | Melee | Tenet Agendus | Heavy Attack Wave 1 | Energy Disk (rows 165, 166 agree) | multiplying | 2800 | 560 | 0.2 | self | – | – |
| 166 | Melee | Tenet Agendus | Heavy Attack Wave 2 | Energy Disk (rows 165, 166 agree) | multiplying | 3600 | 720 | 0.2 | self | – | – |
| 167 | Melee | Tenet Grigori | Energy Disk | = | multiplying | 4080 | 4080 | 1 | self | – | wdmg_mode=universal_only |
| 168 | Melee | Verdilac | Energy Wave | = | multiplying | 213 | 213 | 1 | self | – | – |
| 169 | Melee | Zenistar | Heavy Disc | Disc Impact | adding | 75 | 780 | 10.4 | self | – | – |
| 170 | Archgun | Arbucep | Direct Hit | 1st Attack … 6th Attack | multiplying | – | – | 1 | self | – | child_aoe=none |
| 171 | Archgun | Kuva Ayanga | Direct Hit | Grenade Impact | multiplying | – | – | 1 | self | – | – |
| 172 | Archgun | Corvas (Atmosphere) | Normal attack | Corvas (Atmosphere): Uncharged Shot; Charged Shot | adding | – | – | 1 | self | – | – |
| 173 | Archgun | Corvas Prime | Uncharged Attack | Uncharged Shot | multiplying | – | – | 1 | self | – | – |
| 174 | Archgun | Corvas Prime | Charged Attack | Charged Shot | multiplying | – | – | 1 | self | – | – |
| 175 | Archgun | Fluctus | Normal Attack | Normal Attack | adding | – | – | 1 | self | – | – |
| 176 | Archgun | Grattler | Normal attack | Projectile Impact | multiplying | – | – | 1 | self | – | – |
| 177 | Archgun | Larkspur Prime | Alt-fire | Alt-Fire Projectile Impact | multiplying | – | – | 1 | self | – | – |
| 178 | Archgun | Mandonel | Uncharged Attack | Horizontal Spread | multiplying | – | – | 1 | self | – | – |
| 179 | Archgun | Mandonel | Charged attack | Charge | adding | – | – | 1 | self | – | – |
| 180 | Archgun | Mausolon | Main-fire Radial Attack | Auto Radial Attack (parent Auto) | adding | – | – | 2.5 | parent | – | direct_target_only |
| 181 | Archgun | Mausolon | Alt-fire Radial Attack | Charged Shot Explosion (parent Charged Shot Laser) | adding | – | – | 0.33 | parent | – | direct_target_only, ui_5x_UNVERIFIED |
| 182 | Archgun | Velocitus | Uncharged attack | Uncharged Shot | multiplying | – | – | 1 | self | – | – |
| 183 | Archgun | Velocitus | Charged attack | Charged Shot | multiplying | – | – | 1 | self | – | – |
| 184 | Exalted | Noctua | Noctua Primary Fire | Normal Attack | adding | 250 | 200 | 0.8 | fixed | 200 | – |
| 185 | Exalted | Noctua | Noctua Alt Fire | Active Attack | adding | 2750 | 2500 | 0.9091 | fixed | 2500 | – |
| 186 | Exalted | Noctua | Final Verse Wordwarden | – | adding | 125 | 200 | 1.6 | fixed | 200 | no_data_attack |
| 187 | Exalted | Artemis Bow | Uncharged/Charged Attack | Base Uncharged Shot; Base Charged Shot | adding | 1680 | 525 | 0.3125 | fixed | 75 per arrow | off_with=Concentrated Arrow |
| 188 | Exalted | Exalted Blade/Exalted Prime Blade/Exalted Umbra Blade | Light Waves | – (`07` wave id `Light Waves`) | adding | 250 | 500 | 2 | self | – | no_data_attack, note_tested_umbra_only |
| 189 | Exalted | Exalted Blade/Exalted Prime Blade/Exalted Umbra Blade | Heavy Waves | – (`07` wave id `Heavy Waves`) | multiplying | 250 | 250 | 1 | self | – | no_data_attack, note_tested_umbra_only |
| 190 | Robotic | Burst Laser/Prisma Burst Laser/Burst Laser Prime | Normal Attack | = | multiplying | 25 | 25 | 1 | self | – | – |
| 191 | Robotic | Cryotra | Normal Attack | Direct Hit | multiplying | 10 | 10 | 1 | self | – | child_aoe=none |
| 192 | Robotic | Helstrum | Normal Attack | = | multiplying | 9 | 9 | 1 | self | – | – |
| 193 | Robotic | Prime Laser Rifle | Normal Attack | = | multiplying | 55 | 55 | 1 | self | – | – |
| 194 | Robotic | Laser Rifle | Normal Attack | = | multiplying | 45 | 45 | 1 | self | – | – |
| 195 | Robotic | Multron | Normal Attack | Projectile Impact | multiplying | 10 | 10 | 1 | self | – | – |
| 196 | Robotic | Stinger | Normal Attack | = | adding | 15 | 15 | 1 | self | – | no_embedded_dot_co |
| 197 | Robotic | Vulcax | Normal Attack + AoE | Impact | adding | 500 + 100 | 1000 | 2 | self | – | aoe_child=none |
| 198 | Robotic | Vulklok | Normal Attack | = | multiplying | 175 | 175 | 1 | self | – | – |
| 199 | Amp | Shwaak Prism | Normal Attack | = | multiplying | 3500 | 3500 | 1 | self | – | – |
| 200 | Amp | Phahd Scaffold | Normal Attack | Direct Hit | multiplying | 3000 | 3000 | 1 | self | – | – |
| 201 | Amp | Shraksun Scaffold | Normal Attack | Direct Hit | multiplying | 3000 | 3000 | 1 | self | – | – |
| 202 | Primary | Kuva Bramma | Cluster Bomb Contact | Cluster Bomb Contact (parent Charged Shot, `06` E-6.23 override) | adding | 49 | 187 (parent, computed) | 3.8163 | parent | – | prose_row, co_tested=false |

---

## 3. Multiplier membership: G_F and G

### 3.1 G_F: final multipliers omitted by the adding CO term

Each member is its own factor in `G_F` (E-4.3). On `multiplying` and `none` attacks the same factors multiply the
whole Y. List from `W:Condition_Overload_(Mechanic)` §Math ("Damage multipliers or effects that are ignored with
Additive Stacking CO-like bonuses"), values from the cited pages.

| Member | Factor | Class (§4.1) | Applies to | Source |
|---|---|---|---|---|
| Mirage Eclipse (Solar) | `1 + 2.00·Str_e`; subsumed `1 + 0.30·Str_e`; T-14 enters the final value | (u) | all weapons of the caster; **twice** on `two_bucket` melee projectiles | `W:Eclipse`; `W:Helminth` U35.5 (subsumed 150 % → 30 %) |
| Garuda passive | `1 + min(1.00, 0.05·kills)`, decays 0.01 per 2 s after 5 s without a kill | (u) | weapons and melee; twice on `two_bucket` | `W:Garuda/Abilities/Passive`; `F:buffs` §1.14 |
| Nidus Parasitic Link (damage part) | `1 + 0.25·Str_N` (ranks 0.10 / 0.15 / 0.20 / 0.25) | (u) | Nidus and the linked ally | `W:Parasitic_Link` (example `100 × 1.5 + 100 × 0.8 = 230`) |
| Vauban Overdriver | `1 + 0.25·Str_e` | (u) | buffed ally | `W:Universal_Weapon_Bonuses` §Damage Multipliers |
| Equinox Duality augment, Excalibur Furious Javelin, Mirage Hall of Mirrors damage modifier | user value (not researched; Hall of Mirrors changes clone damage, out of scope) | (u) | – | CO Mechanic §Math; `W:Furious_Javelin` |
| Longbow Sharpshot | `1 + 3.00` on the next shot after a weak-point hit | (b) | bows | `W:Longbow_Sharpshot`; `M:Arcane` |
| Primary Compression, attacks marked "Multiplies" | `1 + dpm·0.8·R_mod·eff_a`, dpm = 0.50 + 0.10·rank (1.00 at rank 5) | (b) aiming | projectile AoE primaries | `W:Primary_Compression` (rank table; Acceltra 4.0 m → +320 %, Primed Firestorm 5.76 m → +460.8 %) |
| Extinguished Dragon Key | 0.25 | (u) | all | CO Mechanic §Math |
| Range falloff | Φ(d) (`06`) | – | attacks with falloff | idem ("but not Beam ramp-up") |
| Bow charge scaling | 1 for every data attack: charged and partial shots are separate data attacks whose damage already holds the charge (`06` §5, OQ-607) | – | charge attacks | idem ("Bow charging and more"); §2.7 |
| `co_omit` of the attack | M(c) for `no_combo` attacks | – | Argo & Vel throw, Arum Spinosa and Quassus Prime heavy daggers | catalogue |

Primary Compression details: `R_mod` is the attack's modded radius (the page's "Max Damage Bonus w/ Primed
Firestorm" column grows with radius mods); `eff_a` is the page's per-attack "Compression Effectiveness" (1.00 for
most; Mausolon main while aiming during alt-fire 4.44); attacks marked "Adds" (Ambassador alt-fire, Battacor
alt-fire, Braton-family and Burston-family Incarnon form, Ferrox and Tenet Ferrox, Mausolon main and alt, Opticor and
Opticor Vandal, Trumna and Trumna Prime) put the same value into **A** instead; attacks marked "Doesn't Work" get
nothing. Ammo efficiency `+0.055` per metre lost is `06`'s. The radius loss is `0.8·R_mod` because aiming sets the
radius to `0.2·R_mod`. The page's effectiveness table is imported as per-attack data (owner of import: data
pipeline; value semantics here).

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
| Melee Careen (melee arcane) | 2.5 vs Frozen targets (melee) | (a) | – | `M:Arcane` ("x2.50 Melee Damage against Frozen enemies"); D-068 |
| Devouring Attrition (Phenmor, Laetum Incarnon); Devastating Attrition (Felarx Incarnon, both forms) | `1 + 20.00` with probability 0.50 on instances with k = 0 | (b) | MC: Bernoulli; EV: `1 + 0.5·20` on the k = 0 branch | `W:Phenmor` ("Damage bonus is multiplicative to base damage bonuses such as Serration"); `W:Felarx` L144-151 |
| Braton Incarnon Evo II multishot-pellet damage | `1 + y` on multishot-generated shots only | (b) | perk table | `W:Braton_Incarnon_Genesis` lines 72-75 |
| Torid Incarnon Plentiful Mayhem | `1 + 0.60` on multishot-generated projectiles (normal form) | (b) | – | `F:mods` §9 (`W:Torid_Incarnon_Genesis`) |
| Secondary Surge | `1 + min(cap_r, Σ_casts 0.005·E_after)` on the next shot after one or more ability casts, all pellets of that shot; consumed on firing even on a miss; each cast adds to the stored bonus; separate per weapon; cap_r = 2.00 + 1.00·rank (7.00 at rank 5, ×8); E_after = energy left after each cast | (c) on ability cast; `consume_on = next_shot` | – | `W:Secondary_Surge` §Notes ("+0.5% damage per point of energy that remains after casting", "multiplicative to Hornet Strike", "applies to all additional pellets from multishot", "consumed on firing the weapon, even if it does not hit"); TV-04-24 |
| Peacemaker ramp | `1 + 1.5·min(n_b, 20)/20`, n_b = index of the current **burst** (bursts of 2 shots; the first burst has n_b = 1, so +0.075; the 20th and later bursts ×2.5) | – | `06` (E-6.19 `b_pm`) | `W:Peacemaker` lines 24-35 ("fires in bursts of 2 shots", "+7.5% per burst fired", "(1 + 150% · min(Burst Count, 20)/20)"); TV-04-20 |
| Slam Damage | `1 + Σ` (Seismic Wave 2.00, Nira's set 1.50 per piece, riven splice) on slams | – | `07` | `W:Melee` §Slam Damage |
| Finisher damage | `1 + Σ` finisher bonuses on finishers | – | §7 | `W:Covert_Lethality` |
| Spring-Loaded Broadhead (Daikyu augment) | `1 + 0.40` when the target distance d > 15 m (T-27), once | gate (distance, never assumed) | – | `Module:Mods/data` (cached `Mods_data.json`, MaxRank 5: "Increase damage by +40% if the target is over 15m away"); inspiration `multDAIKYUBroadhead: 0.4` (JS L235-239) agrees on the value; D-404 |
| Tenet Plinx alt-fire magazine multiplier | `1 + x·(Mag_mod − Mag_base)` | – | data | catalogue note "Scales properly with magazine size"; formula from JS L10514-10519 only (UNVERIFIED) |
| Double Tap (Latron augment) | `1 + 0.20·min(20, H − 1)` on every pellet of a shot, H = hits since the last reset **including** this shot's hitting pellets; reset (all stacks) after 2 s without a hit or when a shot misses | (b) on hit, `hit_unit = pellet`, `reset_on = miss` | – | `W:Double_Tap` §Notes (fetched 2026-11-23: "+20% … stacking 20 times up to a maximum of +400%", "applied on hit to all pellets as damage * 20% * (hits − 1)", multishot 3: +40 %, +100 %, +160 %; "Multiplicatively stacks with damage bonuses like Serration and Faction Damage Bonus"); `all_max`: ×5; TV-04-25 |
| Weapon-made buffing field damage penalty (Mutalist Quanta alt-fire orb, Simulor orb or singularity) | `0.66^f` for f fields passed ("−34% Total Damage per field (multiplicative)") | (u) | – | `W:Buffing_Fields` §Sources table |
| Battacor alt-fire charges (mult group `battacor_charges`) | ×n_ch on the "Secondary Fire" beam and its "Secondary Fire AoE" explosion, n_ch = charges stored at the use = 3 (every use starts from a full gauge, `06` E-6.14a); the data damage (208 Radiation on both attacks, `Module:Weapons/data`) is read as the one-charge value | – (schedule state) | `06` | `W:Battacor` L29 ("All charges are used up when the beam fires"; the explosion inflicts "the same damage as the beam itself"), L38 ("Damage multiplier of the charges is equal to the amount of charges stored (e.g. 3 charges does 3x damage)"); on the explosion and the one-charge data value Decision, UNVERIFIED, OQ-446; the inspiration has no Battacor data |

Not in G: Sonar (`sonar_mult`, `02`), Secondary Fortifier (`M_OG`, overview E-12), vulnerabilities (`V`, `05`),
Arcane Crepuscular and Tenacious Bond (`sum_cd_abs`, `02`).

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

| `mproj_mode` | Attacks | Factor (replaces the `max(0, 1 + A)` factor of E-4.3; `01` E-1.11 gives the same forms) |
|---|---|---|
| `standard` | every gun attack and normal melee hit | `max(0, 1 + A)`; universal weapon-damage sources join A only where they apply (Arachne, Vigorous Swap and Holster Amp do not apply to normal melee) |
| `two_bucket` | glaive throws and glaive explosions, Exodia Contagion projectile | `max(0, 1 + A_m)·max(0, 1 + A_w)`, and `G_F` contains Eclipse² and Garuda² |
| `single_bucket` | Exodia Epidemic, Tenet Agendus, Wolf Sledge | `max(0, 1 + A_m + A_w)` (Arachne additive) |
| `universal_only` | Tenet Grigori energy disk; the Incarnon form projectiles and their explosions of Ceramic Dagger, Ack & Brunt, Hate and Okina (rule M3a) | `max(0, 1 + A_w)` (Pressure Point, Arcane Fury and the Incarnon form's +100 % Melee Damage do not apply) |

Each factor is clamped at 0 separately: the clamp of the base bucket is `01`'s (E-1.11, EC-01-44; Decision,
UNVERIFIED, `01` OQ-106), and overview E-11 names this per-factor clamped form. It binds only for a bucket below
−100 % (negative riven Damage without damage mods; TV-04-45).

Assignment of `mproj_mode` (data pipeline; every melee attack must receive exactly one value):

| Rule | Attacks (data `AttackName` of `Module:Weapons/data`, or the `07` attack id) | `mproj_mode` |
|---|---|---|
| M1 | catalogue flag `wdmg_mode=…` (rows 155 Exodia Contagion, 167 Tenet Grigori "Energy Disk") | the flag |
| M2 | weapon class Glaive (`07` class), every non-slam attack whose `ShotType` is `Projectile` or `AoE` (the throw and its explosions: "Thrown", "Heavy Attack Glaive", "… Explosion", "… AoE"); Argo & Vel "Heavy Attack Glaive" and "Heavy Attack Glaive AoE" | `two_bucket` |
| M3 | Exodia Epidemic projectile (`07` attack), Tenet Agendus "Energy Disk", Wolf Sledge throw (`W:Arcane_Arachne` §Notes via `F:addmul` §5: Arachne "additive" on these) | `single_bucket` |
| M3a | the Incarnon form-only projectiles and their explosions (`07` E-7.46): Ceramic Dagger, Okina and Okina Prime "Spectral Dagger" and "Spectral Dagger Explosion", Ack & Brunt "Spectral Axe" and "Spectral Axe Explosion", Hate "Spectral Blade" and "Spectral Blade Explosion" | `universal_only` (`W:Ceramic_Dagger_Incarnon_Genesis` L38-40, `W:Hate_Incarnon_Genesis` L38-40: "affected by universal base damage sources like Vigorous Swap, Holster Amp, Arcane Arachne, Vex Armor and Amp", "not affected by … Incarnon form's innate +100% melee damage, or melee damage bonuses like Pressure Point"; `W:Okina_Incarnon_Genesis` L41-42; `W:Ack_&_Brunt_Incarnon_Genesis` L110; the Arachne page's "additive" list names these weapons' Incarnon versions, L55-57, which `universal_only` satisfies; UNVERIFIED for any other form projectile, which falls to M4) |
| M4 | every other melee attack (stance hits, heavies, slams, other melee projectiles such as Corufell "Charged Projectile", Edun "Polearm Throw", Syam shockwaves) and every gun attack | `standard` (Decision for melee projectiles not named in M1-M3a, such as the Innodem form's "Dagger Projectile": UNVERIFIED, OQ-405) |

The M2 and M3 attack lists are the attacks `F:addmul` §5 and §12 name, M3a the attacks the weapon pages name; the pipeline matches them by weapon name and
`ShotType`, and the data-build report lists every melee projectile that fell to M4.

```text
E-4.5  Adding CO on a two_bucket attack (glaive throw):
  Y = [B'·max(0, 1 + A_m)·G_F + B_co·C]·max(0, 1 + A_w),  then Y ← max(0, Y)
                                                      G_F here holds Eclipse² and Garuda² (one of each in each bucket)
```

E-4.5 places the adding CO term in the melee-damage bucket ("Condition Overload when additive" is a Melee Damage
member, `F:addmul` §12) so it is multiplied by `max(0, 1 + A_w)` (Decision, UNVERIFIED, OQ-405). Multiplying
`two_bucket` attacks (Exodia Contagion) use `Y = Y0·(1 + ρ_co·C)·G_F` with `Y0 = B'·max(0, 1 + A_m)·max(0, 1 + A_w)`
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
| (a) target state | `status_count` (n), `cold_stacks`, `target_frozen` (10 Cold stacks or Frozen state, `03`), `target_health_below(f)`, `target_incapacitated`, `target_marked`, `target_affected_by(s)`, `target_undamaged` (the target's shields and health have taken no damage from an earlier instance; overguard damage does not count, `W:Paris_Incarnon_Genesis` L102-103; the pellets of one shot see the state before the shot, CD-04 (Decision, UNVERIFIED), so on a target without overguard it holds for every instance of the first shot or melee strike that lands on it (its extra hits and zero-delay child instances included) and for no later instance (a delayed child instance of that shot included: the shot's landed instances damaged the target before it; `08` E-8.9 step 4d); a target state of the schedule, not a threshold: read from the state under `all_max` and `simulated`, EV and MC alike, 0 under `none`; Paris Incarnon Vicious Promise) | target state before the instance |
| (b) own events | `on_hit`, `on_crit`, `on_tier1_crit`, `on_big_crit` (k ≥ 2), `on_weak_point_hit`, `on_headshot`, `on_status(s)` (a hit unit some instance of which delivers ≥ 1 proc of s, one event however many it delivers, E-4.9; `on_status(any)`: ≥ 1 delivered proc of any type and source, `03` §6.4, the procs of `02` E-2.15 and E-2.16 included; E-4.9), `on_reload`, `on_reload_from_empty`, `on_fire`, `on_miss`, `while_aiming`, `first_shot`, `last_shot`, `combo(c)`, `on_melee_hit_count(n)`, `next_shot_after(x)`, `hits_within(k, Δt)` (k hit units within Δt s; `count_within(of, k, Δt)`: k successes of the trigger `of`), `while_firing`, `on_melee_input` (an input start, `07` §7.5 `input_start`), `on_throw` (`07` §9.4), `on_plain_hit` (a hit unit in which no instance crits (k = 0) and no instance delivers a status proc, `03` §6.4; probability per unit Π over its instances of P(k = 0)·P(no delivered proc \| k = 0): crit and status rolls are independent (CD-03), and procs that need k ≥ 1 (Hunter Munitions, `02` E-2.16) cannot occur on such an instance; the per-instance form is `08` E-8.15), `on_full_burst_hit` (a burst of a burst-fire attack every shot of which hits the target, multishot and punch through not counted: one event per burst at its last shot, probability Π over the burst's shots of (1 − E[(1 − f_a)^n_p]), 1 at f_a = 1; Burston Incarnon Reaver's Rapture, `W:Burston_Incarnon_Genesis` L90-94; E-4.9) | the attack's own schedule and rolls (`06`, `07`, `02`); EV rates E-4.9 |
| (c) external | `on_kill`, `on_weak_point_kill`, `on_melee_kill`, `on_primary_kill`, `on_ability_cast`, `while_invisible`, `on_wall_latch`, `on_holster`, `on_damaged`, `on_roll`, `on_dodge`, `while_overshields`, `on_shield_break`, `in_zone`, `ally_buffs`, `energy_level`, `shield_level`, `armor_level`, `health_level`, `while_airborne`, `while_crouching`, `while_moving`, `on_pull`, `external(<event>)` (a class (c) event without an id of its own, whose row names the event: a landing after a double or bullet jump (Motus Setup), aim gliding (Aero Agility), a headshot kill (Archgun Ace), an active channeled ability (Braton Incarnon Daring Reverie), sprint speed at or above a threshold (Paris Incarnon Deadly Pace, Latron Incarnon Swift Punishment), a punch-through hit (Onos Incarnon Impaler's Ferocity), an operator ability, a status applied by an ability, an enemy frozen, a summon's attack (§5.5 Strength sources); evaluated as every class (c) trigger, §4.3) | user uptime `u_e` and stack count `m_e` |
| (u) user-enabled buff | the scenario's buff list: ability buffs and Helminth values (§5.6), target vulnerabilities and debuff abilities (§5.7), squadmates' auras (§5.8), focus nodes (§5.10), companion, squad and environment buffs (§5.11), weapon-made buffing fields, T-13 … T-19 | the user enabling the entry; user value, stacks `m_e` and uptime `u_e` |

**Stat-level triggers.** `energy_level`, `health_level`, `shield_level` and `armor_level` compare a stat of the
Warframe (Reinforced Bond: of the companion) with the threshold that the effect's row states: the maximum value where
the wording says so ("With Energy Max over 700", Angstrum, Atomos and Stug Incarnon, `W:Angstrum_Incarnon_Genesis`
L54-57, `W:Atomos_Incarnon_Genesis` L47-50, `W:Stug_Incarnon_Genesis` L62-65; "more than 1200 maximum shields",
Reinforced Bond, §5.11), the current value where it says so (Primary Overcharge's energy ≥ 90 %, §5.4; Dreadful
Killshot's current health, `W:Dreadful_Killshot` L29, §5.3), and the
Warframe's armor for "With Armor Over 450" (Cestra Incarnon, `W:Cestra_Incarnon_Genesis` L55-58; Ack & Brunt
Templar's Wrath, §5.12). They are class (c): true under `all_max`, false under `none`, and under `simulated` the
user's uptime u_e (default 1; 0 states a build below the threshold). The trigger id carries no threshold; the row
does. A value proportional to such a stat enters as a class (c) stack count m_e that the row defines (no scenario
input carries these Warframe stats, overview §6, so the count is the only way they enter): Dreadful
Killshot (whole steps with the sum clamped by `value_cap`, §4.2), Primary Bulwark, Primary Overcharge (m_e = E_max),
Melee Retaliation and Arcane Bellicose (m_e = the rounded percentage, §5.5). "No enemy within N m" is not an
external event: on the single target it is the distance gate of Range Advantage (§5.3), T-27 distance > N m, never
assumed (Vectis Incarnon Lone Enforcer, N = 5, `W:Vectis_Incarnon_Genesis` L71).

Kills are external in every view: the layer views never kill the target, and kills of other enemies are not
modelled (CD-11). "On kill" effects (Galvanized stacks, Merciless, Deadhead, chargers) are therefore class (c) even
when the kill must be made with the same weapon.

**Class (u) (overview 6.2, adopted from OQ-431).** An effect that exists only because the user put it in the
scenario's buff list (or switched on T-13 … T-19) is class (u): its activation (the cast, the squadmate's aura, the
companion) is the user's statement, not a condition of the build. It applies with its user inputs (value or caster
Strength, stacks `m_e`, uptime `u_e`; defaults max and 1) in **every** T-02 mode; T-02 governs only effects whose
activation comes from mods, arcanes, set bonuses, Incarnon perks or weapon passives of the build. This matches the
overview's own toggle definitions (T-13 "`sum_faction += value`", T-14 "factor `1 + value` in `G_F`", with no
reference to T-02) and the inspiration, where Roar, Eclipse, Xata's Whisper, Toxic Lash and Nourish are separate
checkboxes applied whenever set (`getFactionMod`, JS L9104-9109: `rhinoBuff.is_set`) while "Trigger all conditions"
gates only `WITH_COND` values (JS L8668-8744; `I:feat` §8). Conditions **inside** a class (u) effect keep their own
handling: target-state conditions (Grave Spirit vs Doomed, Biting Frost vs frozen, Shadow Haze vs Reap-affected,
Firing Line vs Lifted) are class (a) sub-conditions and follow T-02 like any class (a) term; gates (melee only,
headshots, weapon class) apply as gates. A player-state condition inside a class (u) effect (Elemental Ward Toxin 3 s
after a holster, Zephyr while airborne, Yareli while moving, Cat's Eye 10 s of every 20 s, Seeking Shuriken 8 s) is
part of the buff's own uptime: it folds into u_e and applies in every T-02 mode like the buff (Decision).

**The build's own items (Decision; CONTRACTS.md T24-R10, T24-R18, T25-R2, T25-R7).** The build's own items carry
their own effects: an augment mod or a frame arcane of the build that buffs or debuffs (a §5.6 or §5.11 buff, a §5.7
vulnerability, armor strip or field) is an effect of that item, which T-02 governs like any effect of the build:
class (c) `on_ability_cast` for the augment of a cast ability, with the build's Strength (§4.4) and `ability_source`
true; the item's own condition otherwise (a passive augment: Biting Frost's class (a) `target_frozen` only; a frame
arcane: its own trigger, `ability_source` false). The class (u) entry of the same name in the buff list is a
squadmate's cast (caster ally, §4.4); a scenario with both for one caster counts the self-cast once, and an augment
whose effect reaches only its caster (§5.6 "self only", "caster only") has no squadmate entry. Frame-mod and
frame-arcane effect records may therefore carry the §5.7 buckets (V group, `type_mask`, `layer_mask`, armor strip
a_j), with the record fields of §4.2.

**Triggers are not gates.** A trigger is the event that starts an effect; a gate is a property every instance must
have to use it (§4.3). Under `all_max` every class (b) and (c) trigger is assumed to have fired, even when the
scenario makes the event impossible (Arcane Rage with T-03 = `body`; the inspiration does the same: Arcane Rage and
Arcane Precision are `WITH_COND` values independent of the headshot option, JS L5095-5125). Under `simulated` the
event rates of E-4.9 apply: `on_headshot` has rate (hit units per second) on the direct instances with hs_i = 1, and
`on_weak_point_hit` on those with wp_i = 1 (`02` E-2.4, E-2.10: the evaluated part r_i is the T-03 part,
`part(<name>)` included, or the body part for `torso_only` attacks; a T-32 weak spot on the hit part makes wp_i = 1
even on a body hit), and 0 otherwise; radial instances, DoT ticks and extra hits never count as headshots or
weak-point hits (overview T-03; E-7 radial branch: the body part, or the parent instance's part for
`radial_parent_part` attacks, wp = hs = 0, `02` E-2.10). A wording that only excludes a mode the engine does not
model ("With Melee Weapon Equipped": not quickswap melee) is no condition (§5.12).

**Hit units.** "On hit" means different things per effect, so every on-hit-type effect carries a `hit_unit`
(§4.2): `pellet` (each pellet instance, the default; Double Tap: "Additional hits caused by … Multishot will allow
each bullet to trigger multiple stacks"), `shot` (all pellets of one shot on one target count once; Secondary
Enervate, whose page says hitscan multishot and shotgun-sidearm pellets count once and projectiles of one shot
register once within a grace period), `instance` (every damage instance including extra hits and child instances;
Arcane Strike and other melee "on hit" arcanes: one per melee hit instance), `input` (one per melee input,
whatever its number of strikes, extra hits or enemies hit: the first strike of each input carries `07`'s flag
`input_start`; Melee Animosity: "Only provides 1 stack per melee input, regardless of how many enemies are hit",
`W:Melee_Animosity` §Notes). Extra hits count as hits for on-hit effects (`W:Extra_Hit`
§Interactions: "Extra Hits can trigger "on-hit" effects like Secondary Enervate and Double Tap"), each as one more
unit of its effect's `hit_unit` under `pellet`, `shot` and `instance`; under `input` an extra hit is an instance of
its parent's input unit and adds no unit (the `input` definition above: "whatever its number of strikes, extra hits
or enemies hit"; `on_melee_input` counts input starts only, E-4.9). An instance of a child attack (`06` E-6.24,
E-6.25: an AoE explosion, zero-delay or delayed, a spore, a lingering tick) counts the same way: it is one more unit
under `pellet` and `shot` (a `shot` unit holds only the pellets of one shot, or its merged beam tick), a unit of its
own under `instance` (a damage instance), and an instance of its input's unit under `input`. Sources: Secondary
Enervate counts "one per AoE explosion" (E-4.21); `W:Secondary_Enervate` L44-45 and L80: delayed explosions and
Zymos spores register as hits of their own ("Each of the spores also count as a weapon hit"); `W:Cascadia_Flare`
L33: one stack "per damage instance". (Decision; lingering ticks as hits UNVERIFIED; whether an extra hit or a
zero-delay child in the same game tick as its parent merges with it for one-per-tick effects, and whether
simultaneous children of one shot merge with each other, is UNVERIFIED, OQ-436.) For `on_crit` and `on_tier1_crit`
an extra hit has its parent's crit tier k (`02` §1: extra hits "reuse the parent's k and c_k"). The exception is a
Xata's Whisper extra hit, which has k = 0 (`W:Extra_Hit` L159, §Bugs: "Xata's Whisper's Extra Hits cannot crit";
§6.2). Whether the game counts a Toxic Lash-type extra hit for an on-crit effect is UNVERIFIED. Melee Duplicate, the
only tier-1 crit effect of §5, is E-4.15's copy of a parent melee instance with k = 1, which an extra hit never
triggers (`W:Extra_Hit` L158: a critical hit "creates two Xata's Whisper or Toxic Lash instances but no
Duplicate"). For `on_big_crit`, whose only user is Secondary Enervate's reset counter, an extra hit never counts: its
big crit is its parent's, in the parent's game tick (Decision, UNVERIFIED, OQ-436), and "Multiple big critical hits
registered within 1 game tick only count as 1 stack for the reset counter" (`W:Secondary_Enervate` L69; E-4.21).
By the same line, a zero-delay child unit at its parent shot's grid time adds no second stack: b rises at most once
per grid time (E-4.21; Decision, UNVERIFIED, OQ-436). TV-04-56.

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
| `ability_source` | bool | data for `05` §13.1: the source is a Warframe ability, an augment of one or a Helminth-subsumed ability, so `ability_debuff_immune` gates the entry (vulnerabilities in E-5.19, armor strips in Σ_add and Polarize's armor points P_pts of E-5.10, shield strips and Polarize's shield points in E-5.16); `05` gates only these target debuffs, never a buff on the player or the weapon (`W:Eidolon_Teralyst` L91 recommends Roar, Vex Armor and Electric Shield against an enemy immune to "debuffing effects of Warframe powers"); default false. True for the ability rows of §5.6, §5.7 (vulnerabilities, debuff abilities, armor and shield strips; per entry: §5.7 "Source kind") and §5.13 (Polarize); false for mods other than augments, weapon, Warframe and operator arcanes (Magus Accelerant, Magus Destruct, Theorem Contagion), auras (Corrosive Projection, Shield Disruption), focus (Eroding Rapids, Unairu Caustic Strike, Sling Stun, Contamination Wave), companions (Sharpened Claws), weapons, their passives and Incarnon perks (Dual Coda Torxica, Metal Auger, Latron Incarnon Flensing Spikes), statuses and custom stats (T-26). Warframe passives (Jade's Judgement, Hydroid passive), Necramech abilities (Firing Line) and vehicle abilities (Atomi-Barrage, Atomicycle) are false (Decision, UNVERIFIED: the sources speak of "Warframe powers" and "Warframe abilities", `W:Eidolon_Teralyst` L91, `W:Archon_Hunt` L117) |
| `trigger`, `chance` p | §4.1 trigger id; fraction | independent draw per trigger event (`U-6` key `mechanic id` = effect id) |
| `hit_unit` | `pellet`, `shot`, `instance`, `input` | what one "hit" is for on-hit triggers and counters (§4.1) |
| `uses_own_trigger` | bool, default false | the triggering hit unit's own instances use the state its trigger creates: the unit's trigger is placed before its instances, so E-4.8 and E-4.9 (and `08` E-8.15's products over earlier units) count it as earlier than the unit's instances (Leaded Gas, §5.3) |
| `gain` g, `max_stacks` m, `per_stack` v | count; count (or `none`: unbounded until reset); value | stack arithmetic |
| `value_cap` | value or `none` (default) | the effect's total v·k (k its stacks, before `decay`) is clamped at this value, which is never Strength-scaled; `max_stacks` is then `ceil(value_cap/v)` (or a user count), so `all_max` gives the cap (Dreadful Killshot and Necrophagic Vigor 3.60, §5.3; Airburst Rounds 5.00, Critical Surge 2.50, Peaceful Provocation 0.30, §5.6) |
| `duration` D, `refresh` | s or `none` (never expires; E-4.9 then takes every earlier unit); `refresh` / `no_refresh_while_active` | timer |
| `trigger_cond` | class (a) predicate of §4.1, or none (default) | a class (b) trigger event counts only at a unit whose target state before the unit (CD-04) satisfies the predicate (Burning Hate: `target_affected_by(HEA)`, §5.3; Furis Incarnon Stormburst: `target_affected_by(ELE)`, §5.12). E-4.9 multiplies each unit's success probability p_j by the probability that the predicate holds before unit j (`08`'s expected target state); MC reads the live state; `all_max` and `none` as every class (b) effect (§4.3) |
| `stack_timer` | `shared_lose_one`, `shared_lose_all`, `independent` | expiry rule |
| `decay` | `none`, `linear(D)`, `garuda`, `idle(t_idle, rate)` | value decay (`idle`: after t_idle s without a trigger, lose `rate` per second: Primal Rage 0.01/s after 5 s, Valkyr Rage, Garuda) |
| `consume_on` | `none`, `next_shot`, `next_heavy`, `next_shots(k)` | the buff is used up by the next qualifying use (Secondary Surge, Longbow Sharpshot, Melee Animosity, Deadly Maneuvers 2 shots) |
| `reset_on` | `none` or (event, count) | all stacks and counters return to 0 after `count` events of that kind (Secondary Enervate (`on_big_crit`, rank + 1); Double Tap (`on_miss`, 1); Strun Incarnon Blazing Barrel (`on_reload`, 1)) |
| `gate`, `attack_gate` | instance properties | checked at use: heavy, slide, slam, finisher, headshot, weak-point hit, distance, aiming state (§4.3); `attack_gate` may also test the attack's `mproj_mode` (§3.4): `mproj_mode(universal_only)` holds on the Incarnon form projectiles of rule M3a and their explosions (the Okina evolution II flats, §5.13 "Per-perk attack filters") |
| `weapon_class_scope` | set | primary, secondary, melee, archgun, exalted, robotic, Incarnon form, battery, bow, sniper, shotgun, pistol … (`W:Extra_Hit` applicability, arcane descriptions) |
| `form_scope` | `any` (default), `normal`, `incarnon` | melee Incarnon form state in which the effect applies (`07` E-7.46, overview T-44): the normal/Incarnon-form part of §5.13's per-perk attack filter on a melee weapon; the lines of a melee weapon's evolution-I perk (the form bonuses, §5.12) are `incarnon`; on ranged weapons the form is a separate attack (`06` §6.6) and `weapon_class_scope` "Incarnon form" selects it |
| `stance_exempt` | bool (default false) | data for `01` §4.6 and `07` E-7.20: the effect's Incarnon flat X is part of X⁰, which the light stance multiplier S_j does not multiply (E-4.6); true only for the Ack & Brunt Evolution II perks (§5.12) |
| `str_scaled`, `dur_scaled` | bool | the value scales with the caster's Strength, the duration with the caster's Duration (§4.4) |
| `caster` | `self`, `ally`, `fixed` | whose Strength and Duration apply (§4.4); `fixed` = not scaled |

```text
E-4.8  State machine (MC; EV uses E-4.9)
  on trigger event at time τ, with probability p:
     if refresh = no_refresh_while_active and stacks > 0: ignore
     stacks ← min(m, stacks + g)                         (m = none: no cap)
     shared_*      : expiry ← τ + D                     (duration = none: no expiry; only reset_on and consume_on
                                                           remove the stacks)
     independent   : add one timer τ + D per gained stack; at the cap the oldest timer is replaced
  at expiry τ_e:
     shared_lose_one : stacks ← stacks − 1; if stacks > 0: expiry ← τ_e + D
     shared_lose_all : stacks ← 0
     independent     : stacks ← stacks − 1 (that timer only)
  on an event counted by reset_on = (kind, k): counter ← counter + 1; if counter = k: stacks ← 0, counter ← 0
  one event that is both a trigger event and a counted reset_on event of the same effect (Felarx Mounting Momentum,
     §5.12: each reload start; `06` §5.9): the reset_on step first, then the trigger step; Secondary Enervate, whose
     hit unit can be both, follows E-4.21 (gain first, then the reset)
  consume_on: after the qualifying use (the next shot fired, the next heavy, k shots) has read the value:
     stacks ← 0 (Secondary Surge: even if the shot misses)
  value(τ) = min(v · stacks(τ), value_cap) · decay(τ)
                                               (value_cap = none: no clamp) decay(τ) = 1; linear: 1 − (τ − τ_trigger)/D;
                                               garuda (§3.1); idle: value − rate·max(0, τ − τ_last − t_idle), floored at 0
  an instance at time τ uses value(τ⁻) (state before the instance; CD-04) if its gate holds; with uses_own_trigger
     the instances of the unit whose trigger fired at τ (a shot unit: every instance of the triggering shot, its extra
     hits and child instances included, as §5.3's Leaded Gas row states; `08` §4.3, E-8.15) use the state after that
     trigger
```

Effects whose state is driven by the user rather than by events (Secondary Outburst: "per combo multiplier consumed"
on the swap; Molt Augmented kills; Vex Armor charge) are class (c) or (u) with the stack count `m_e` as the user
input; the state machine is not run for them. A bonus used up by the next ability cast (Molt Vigor's and Camisado's
Strength, §5.5) has no `consume_on` value: casts are external events, so it is a class (c) Strength source (§4.4),
present at every cast under `all_max` and at the share u_e of casts under `simulated` (Decision).

Stack timers per family (sources: `F:mods` §6.1, §11; `W:Galvanized_Shot` §Notes; per-arcane notes as cited):

| `stack_timer` | Effects |
|---|---|
| `shared_lose_one` | Galvanized Aptitude, Savvy, Shot, Chamber, Diffusion, Hell, Steel, Elementalist, Reflex ("when the buff times out, one stack is lost and the timer resets"); Primary and Secondary Merciless (4 s, full decay 48 s); Primary and Secondary Deadhead (24 s, full decay 72 s) and Primary and Secondary Dexterity (20 s) (`W:Primary_Deadhead` line 32, `W:Secondary_Deadhead` line 32, `W:Primary_Dexterity` line 31, `W:Secondary_Dexterity` line 31: "When the buff times out, one stack is lost and the buff duration resets"; `W:Primary_Merciless` §Tips: Deadhead "can last for a total of 72 seconds"); Elusive Retribution (6 s × Duration; `W:Elusive_Retribution` L32: "When the buff times out, one stack is lost and the buff duration resets"), §5.6 |
| `independent` | Galvanized Scope, Galvanized Crosshairs (each stack its own 12 s timer) |
| `shared_lose_all` | Primary Frostbite and Primary Blight (12 s; `W:Primary_Frostbite` §Notes: "If the 12 second timer expires without applying a fresh Cold status effect, all stacks are removed … consistent with … Primary Blight and Cascadia Flare"), Cascadia Flare (10 s; `W:Cascadia_Flare` line 55), Arcane Hot Shot (10 s; `W:Arcane_Hot_Shot` line 60: "All stacks of the buff expire simultaneously"), Conjunction Voltage (12 s; `W:Conjunction_Voltage` (fetched 2026-12-02) L48: "If the 12 second timer expires without applying a fresh Electricity status effect, all stacks are removed"; `W:Cascadia_Flare` L56); Razorwing Blitz (8 s × Duration, refreshed by every cast; `W:Razorwing_Blitz` L28-29: the buff "does not lose 'stacks' over time"), §5.6; UNVERIFIED for Primary Crux (10 s), Melee Exposure (25 s shared timer), Split Flights (2 s) |
| single stack, `refresh` | most chance-on-event arcanes (Fury, Rage, Rise, Awakening, Strike, Velocity, Acceleration, Tempo, Avenger …) (`M:Arcane` `IsRefreshable = true`) |
| single stack, `no_refresh_while_active` | Arcane Arachne, Arcane Precision, Melee Influence, Secondary Encumber-type effects with `IsRefreshable = false` (`M:Arcane`; `W:Arcane_Precision` "not refreshed by further hits"); Death's Harvest vulnerability ("cannot be refreshed … has to fully expire") |

### 4.3 Evaluation per T-02 mode

| T-02 | Class (a) | Class (b) | Class (c) | Class (u) |
|---|---|---|---|---|
| `all_max` | count-based terms use n per T-05 and n_COL from the state; every threshold true; `target_undamaged` is read from the state, never assumed | `stacks = m` from t = 0 | `stacks = m` from t = 0; a user's `u_e` and `m_e` are not read ("User uptime outside `simulated`" below) | user inputs (default `m_e` max, `u_e` = 1) |
| `none` | 0 | 0 | 0; a user's `u_e` and `m_e` are not read (below) | user inputs (unchanged) |
| `simulated` | from the target state: expected (EV) or live (MC); health thresholds only in the `layered` pass, false in the non-depleting views (the target stays at full health) | E-4.8 driven by the attack's own events from the fresh state (stacks 0) | `u_e·v·m_e` over the window (default u = 1, m = max) (Decision: external events are not simulated) | user inputs (unchanged) |

Overview 6.2 lists no user-enabled buff among its class (c) examples (on kill, on ability cast, while invisible,
wall latch, holster, on damaged, Arcane Avenger), and its toggles T-13 … T-19 apply their values with no reference to
T-02. This document reads user-enabled buffs as outside T-02's scope and gives them the class (u) column above; overview
6.2 has adopted the class (OQ-431 closed).

Gates are never assumed: an effect gated on "heavy attack", "slide attack", "first shot", "weak-point hit" (wp_i of
`02` E-2.4, §4.1),
a target distance (T-27) or a weapon class applies only to instances that have that property, in every mode. "While
aiming" and "while invisible" are conditions, not gates: true under `all_max`, user uptime under `simulated`
(Decision). Unconditional parts of a conditional mod (Galvanized Aptitude's +80 % status chance, Merciless +30 %
reload) apply in every mode. First/last-shot factors are schedule-driven in every mode (overview section 6.2).

**Effects without a maximum.** An effect whose stacks have no cap but a reset (`max_stacks = none`, Secondary
Enervate) has no "max stacks" value; it is evaluated as under `simulated` in both `all_max` and `simulated`, and is
off under `none` (Decision, like the schedule-driven first/last-shot factors; the inspiration also tracks Enervate per
hit, JS L10673-10696).

**Timing stats (Decision, aligned with `06` §5.9).** Effects on fire rate, attack speed, reload, charge time, burst
delay, magazine or ammo efficiency change the shot schedule, which overview 4.1 keeps free of random draws. They are
therefore never driven by random events: under `all_max` and `none` they are on at max or off for the whole window;
under `simulated`, effects triggered by deterministic schedule events (on reload, on reload from empty, first and last
shot, on fire) follow those events as `06` §5.9 defines, and effects with random or external triggers (Arcane
Acceleration, Velocity, Tempo, Momentum and Strike, Shotgun Vendetta, Primary Crux ammo efficiency, Conjunction
Voltage reload, Berserker Fury, Merulina Guardian, Combo Fury) enter as `u_e × max value` with the class (c) uptime
input (default 1) in both evaluators. An alternative (iterating E-4.9 to a fixed point between the fire rate and the
trigger rate) is recorded in OQ-432; `06` OQ-621 owns the conflict with overview 6.2.

**Nonlinear use of a partial uptime.** A class (c) or (u) value with uptime `u_e < 1`, in a mode that reads that
uptime (next paragraph), enters linear uses (a bucket whose contribution to the expected damage is linear) as
`u_e·v·m_e`. Where the effect enters a product of two of its
own factors, or any nonlinear function, the EV evaluator uses the **mixture** (on with probability `u_e`, off with
`1 − u_e`, correlated for an instance and the DoT it seeds), never `f(E[x])` (overview CD-13). The case that matters:
Mecha Empowered and Vauban passive, which multiply a DoT twice (seed through G, tick through `M_tick` of E-13):
`E = 1 + u·((1 + v)² − 1)`, not `(1 + u·v)²` (TV-04-41). MC draws on/off intervals: an alternating process with the
effect's on-time (Mecha: the mark duration) and period (the mark interval; a user's uptime states neither, and `08`
E-8.18 gives its on-time and period), random phase per run, so that the uptime is `u_e` and an instance and its DoT
ticks see correlated states.

**User uptime outside `simulated` (Decision; CONTRACTS.md request R-T13b-4).** An uptime `u_e` and stack count `m_e`
that the user sets for one effect (the scenario's per-effect uptime override) take the place of the effect's default
inputs (`u_e` = 1, `m_e` = max, or a catalogued default uptime such as the Mecha mark's, §9) and are read only where
the table above reads those inputs:

- On an effect that T-02 governs they are `simulated` inputs. Such effects are class (c) effects; the uptime of a
  target state the engine does not simulate (the Mecha mark, §9; Vauban passive's incapacitated target, §3.2), also
  when it is the class (a) sub-condition of a class (u) buff (§4.1); "while aiming" and "while invisible"; and timing
  stats with random triggers (above). Under `all_max` the effect is active at its `all_max` value (`stacks = m` from
  t = 0; Theorem Demulcent: its user value, §5.5) and under `none` it is off, whatever the user's uptime, in linear
  and nonlinear uses alike. A combining primary holds its combine position under `all_max` and none under `none`
  (`01` E-1.14: "classes (a) to (c) under all_max and none, a user's uptime included (…): point masses"; TV-01-28
  (a), (b)); a `dot = "twice"` group (Mecha Empowered, Vauban passive) is fully on or off for an instance and the DoT
  it seeds. Under `simulated` the user's values apply as the table and "Nonlinear use of a partial uptime" state:
  `u_e·v·m_e` in linear uses, the mixture in nonlinear uses (TV-01-28 (c)).
- On a class (u) buff, the uptime of the buff itself is a user input in every mode (§4.1; the table's class (u)
  column), so "Nonlinear use of a partial uptime" applies to it in every mode. No class (u) effect of §5 is a
  combining primary (the class (u) element sources are non-combining: `01` EC-01-29, EC-04-49) or a `dot = "twice"`
  group (the Mecha mark and Vauban's incapacitated target belong to the first item), so a class (u) uptime adds no
  gate of either kind outside `simulated`. With 0 < u_e < 1, its contributions to the composition (its element
  contributions, which are non-combining, and P_t entries such as the Mandonel field's, §5.6) still enter ST-2 and
  ST-3 as the on/off mixture in every mode, never as the point value `u_e·v·m_e`, and the buff's other buckets are
  taken from the same state (`01` §4.16 and E-1.14, `08` §5.10: composition and quantization are a nonlinear use for
  every conditional contribution that enters them).

Three readings were considered for the first item: (i) the mode's point mass, chosen; (ii) the mixture in every
mode; (iii) the constant `u_e·v·m_e` in linear uses. The class (c) column above and overview §6.2 give the user's
uptime and stack inputs only under `simulated` (`all_max`: active at max stacks from t = 0; `none`: inactive), and a
user's uptime replaces the default uptime, which those two modes do not read either. (ii) would put gates into modes that
`01` E-1.14 and `08` §5.10 ("`all_max` and `none` need no walk (point masses)") treat as point masses, and that the
optimizer's default evaluation (T-02 `all_max`) relies on. (iii) is the point value E-1.14 forbids for a combining
primary (Proton Snap at u = 0.5 would give VIR 45/32 + HEA 29/32), gives the rejected `(1 + u·v)²` on a
`dot = "twice"` group (TV-04-41), and would split one effect between its uses (Proton Snap's SC_rel at `0.5 × 0.50`
while its Toxin is fully on or fully off). The UI marks such an uptime as not applied under `all_max` and `none` (a
notice on the effect's condition entry that names the mode and the value used, not an error); a user who wants a
partial value in those modes switches T-02 to `simulated`, or pins the effect on, off or at a stack count, which are
point masses in every mode (TV-04-51, EC-04-100).

```text
E-4.9  EV steady state of a class (b) effect under `simulated` (Poisson trigger approximation; the rate of
       hits_within and the uses of next_shot_after are exact over the units of the steady period, below)
  λ = p · (rate of trigger events), for every class (b) trigger of §4.1. A rate is the count per steady period times
  r_per of 08 E-8.13 (the period repeated from an infinite past; 1/T_per, or ρ/T_per for dps_sustained). Hit units
  are those of the effect's hit_unit (§4.1), each weighted by its existence (T-41 f_a, 08 §4.1); the successes of
  different units are taken as independent (an approximation; 08 A-6 and G-6 name the cases in which the game
  correlates them, such as the single Encumber proc that the units of one proc event share for on_status(s),
  02 E-2.17; an extra-hit unit also shares its parent's crit tier for on_crit and on_tier1_crit, §4.1); p_j is the
  success probability of unit j.
    on_hit             hit units/s: pellets/s or shots/s plus one unit per extra hit and per child instance (§4.1);
                         instances/s, extra hits and child instances included; or melee inputs/s, to which neither
                         adds a unit (TV-04-56)
    on_crit,           hit units/s · P(some instance of the unit has k ≥ 1, k = 1, k ≥ 2); a pellet or instance
    on_tier1_crit,       unit has its own P. An extra-hit unit has its parent's P for on_crit and on_tier1_crit (0
    on_big_crit          for a Xata's Whisper extra hit) and 0 for on_big_crit (§4.1; TV-04-56); Secondary
                         Enervate's reset counter, the only on_big_crit user, rises at most once per grid time
                         (E-4.21)
    on_status(s)       hit units/s · P(some instance of the unit delivers ≥ 1 proc of s) (03 §6.4; the units of the
                         effect's hit_unit, §4.1: an extra hit or a child instance is a unit of its own, except
                         under hit_unit = input, where it is an instance of its input's unit): an instance is one
                         trigger event however many procs of s it delivers (rolled and forced procs, the procs of
                         02 E-2.15 to E-2.17b, a merged beam tick with b·SC_r > 1; `W:Cascadia_Flare` §Notes L33
                         "Only one stack can be added per damage instance", `W:Arcane_Hot_Shot` §Notes L49 "stacks
                         are created per infliction of Heat status, not per proc"). A unit of one instance ι:
                         w_ι·A_s,ι (02 E-2.18, all sources); a unit of several instances (hit_unit = shot or input):
                         the form of 08 E-8.15; both inside each RAG branch (08 E-8.2). Not the proc rate λ_s of
                         02 E-2.18 (08 E-8.15b; TV-04-55). MC: one E-4.8 trigger event, with one chance draw, per
                         such unit
    on_status(any)     hit units/s · P(some instance of the unit delivers ≥ 1 proc of any type and source): rolled
                         and forced procs and the procs of 02 E-2.15 and E-2.16 such as Hunter Munitions, which
                         on_status(SLA) also counts (03 §6.4; §4.1). Per unit 1 − Π over its instances ι of
                         (1 − w_ι·(1 − P_ι(no delivered proc))), w_ι the existence weight of 08 E-8.2, and
                           P_ι(no delivered proc) = P_ι(no delivered proc | k = 0) · (1 − P_ι(k ≥ 1)·p_HM·h_ι)
                         the first factor that of on_plain_hit (08 E-8.15), p_HM of 02 E-2.16 (0 without the mod),
                         h_ι = ς_i·[SLA ∉ Imm], the [delivered] factor of 02 E-2.18 for s = SLA (03 §6.4): 1 when a
                         Slash proc added to the instance would be delivered, whether or not the instance carries a
                         forced Slash proc of its own, else 0. Exact:
                         Hunter Munitions is the only proc source that needs k ≥ 1 (02 E-2.16); with k ≥ 1 and no
                         delivered Hunter Munitions proc the instance's delivered procs are distributed as at k = 0
                         (CD-03; at h_ι = 0 no Slash of the instance is delivered, so the Seeking Talons draw that
                         Hunter Munitions suppresses changes nothing). π_any of 02 E-2.17 equals 1 − P_ι(no delivered
                         proc) only for an instance without E-2.15/E-2.16 procs: it leaves them out for Encumber
                         (02 OQ-218). Several statuses of one instance count once (§5.12 Gotva Prime); whether the
                         game counts a Hunter Munitions proc for Gotva Prime is UNVERIFIED (`W:Gotva_Prime` L10:
                         "Status Effects")
    on_headshot        hit units/s of direct instances with hs_i = 1, else 0
    on_weak_point_hit  hit units/s of direct instances with wp_i = 1 (02 E-2.4, E-2.10; §4.1), else 0; radial
                         instances, DoT ticks and extra hits never count for these two
    on_plain_hit       hit units/s · Π over the unit's instances of P(k = 0)·P(no delivered proc | k = 0) (CD-03;
                         08 E-8.15); each Xata's Whisper extra hit counts with probability 1 − Σ_s e_s,i (02
                         E-2.18): it cannot crit and its Void proc does not count (§5.12), but when its Void proc
                         is delivered the event's Encumber proc can land on it and adds a status other than Void
                         (02 E-2.17; ENC13 holds no VOI); the probability is 1 without Secondary Encumber
    on_fire            shots/s: every shot of the schedule with probability 1, whether or not it hits; hit_unit is
                         not read (Strun Incarnon Blazing Barrel "On Firing", §5.12)
    on_miss            shots/s · P(no direct instance of the shot hits) = shots/s · E[(1 − f_a)^n_p], n_p the
                         shot's pellet count (02 multishot pmf; T-41, 06 E-6.24); 0 at the default f_a = 1 (08 §4.1).
                         A shot misses when none of its pellets hits (`W:Double_Tap` §Notes: "When a shot hits at
                         least one enemy it will not reset the bonus"); hit_unit is not read (TV-04-53)
    on_full_burst_hit  bursts/s · Π over the burst's shots of (1 − E[(1 − f_a)^n_p]): one event per burst of a
                         burst-fire attack, at its last shot, when every shot of the burst hits (§4.1; 1 at the
                         default f_a = 1); hit_unit is not read
    on_reload, on_reload_from_empty, first_shot, last_shot
                       reloads/s, reloads from an empty magazine/s, first and last shots of a magazine/s of the
                         schedule (one per magazine cycle, 06 §6.5, §10.2): deterministic, probability 1
    on_melee_input     input starts/s of the light, slide, aerial and wall inputs (07 §7.5 flag input_start; slams
                         and heavies add none), each counted when a strike of the input hits: the events of on_hit
                         with hit_unit = input (Melee Animosity, §5.4)
    on_throw           glaive and thrown-weapon throws/s of the melee schedule (07 §9.4); Power Throw reads 07's
                         throw index n_thr instead (§3.4)
    on_melee_hit_count(n)
                       hit units/s / n: a counter that fires on every n-th hit unit (no effect of §5 uses it)
    hits_within(k, Δt) = count_within(on_hit, k, Δt); in general count_within(of, k, Δt), k successes of `of`:
                       per period Σ over the units i of `of` in one steady period of
                         p_i · P(at least k − 1 successes among the earlier units j of `of`, earlier periods
                         included, with t_i − t_j ≤ Δt), a Poisson-binomial of their p_j;
                       t = hit times (08 §4.2), compared on the time grid (CD-14) and inclusive, so Δt = 0 counts
                         the earlier pellets of the same shot. Every success that is the k-th or a later one within
                         Δt fires: a firing does not consume its hits (Decision, UNVERIFIED, OQ-443). Firings that
                         share earlier units are correlated; E-4.9 and 08 E-8.15 take them as independent (08 G-6).
                         Not the Poisson form λ_of·P(Poisson(λ_of·Δt) ≥ k − 1) at the mean rate, which ignores
                         bursts (TV-04-52)
    next_shot_after(x) trigger x with consume_on = next_shot (§4.2), x a trigger of this list (Sentient Barrage's
                         "full charge" is none: that row is not modelled); λ = p · (rate of x). A shot uses the
                         effect with probability 1 − Π_j (1 − p·p_j) over the units j of x that land after the
                         previous shot's use (that shot's own hits included) and before this shot, and within D of
                         it: exact for a single `refresh` stack (§4.2) or one without a duration, whose uses split
                         the units (`W:Longbow_Sharpshot` §Notes: "As long as every consecutive shot is a weak point
                         hit, the buff is always active"). The same per-use probability holds for every such
                         single-stack consume_on = next_shot effect (Longbow Sharpshot, `M:Arcane` `IsRefreshable =
                         true`; Sagek Prime and Gotva Prime, whose rows give no duration). A `no_refresh_while_active`
                         stack with a finite D keeps the expiry of the success that activated it after the previous
                         use (E-4.8), so the product can overstate its use probability; it takes 08's E-8.15 chain (08
                         E-8.15b). Shots carrying the effect: shots/s times that probability, at most min(rate of x,
                         shot rate) (TV-04-54)
    not events         while_aiming (a condition with the user uptime, §4.3); while_firing (true at every instance
                         of the attack's own shots; Flux Overdrive's §5.3 row gives its value per mode); combo(c)
                         (the predicate M(c) ≥ x of the instance, c its combo count and x the row's multiplier
                         threshold, 8 for Amanata Pressure (§5.3), read from 07's combo model like the combo-scaled
                         bonuses: EV M(c̄) on the expected path, 07 §6.9, 08 G-11; MC the live count). None of the
                         three has a rate, timer or stack chain
  q = exp(−λ·D)                          (duration = none: q = 0)
  trigger_cond (§4.2): p_j of every unit is multiplied by P(predicate holds before unit j)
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
  value_e = listed_e(rank) · Str_e
  Str_e   = the build's own Strength for self-cast buffs (caster = self): T-20 under T-33 = manual (default),
            1 + the build's §5 Strength sources under T-33 = derive; the per-buff caster Strength of T-33
            (default 1.0) for buffs cast by squadmates (caster = ally); Parasitic Link multiplies:
            Str_new = Str_own·(1 + 0.25·Str_Nidus)
  T-13 … T-17 (Roar, Eclipse, Xata's Whisper, Toxic Lash, Nourish) enter final values (overview §6.1): no further
  Strength factor; the caster field of T-13 is T-37 (self / ally, default ally); T-14 … T-16 are self
  (overview T-37)
  duration_e = listed duration_e · Dur_e   for dur_scaled effects; Dur_e = caster Ability Duration: T-33's self-cast
            Ability Duration for caster = self, the buff's class (u) caster input for caster = ally (§4.1); default
            1.0 for both
```

Decaying buffs (Metamorphosis Day `+0.25·Str` decaying linearly to 0 over `25·Dur_e` s; Wrathful Advance `10·Dur_e` s;
Covenant `12·Dur_e` s; Redline by battery; Primal Rage and Valkyr Rage idle decay): a class (c) effect uses the
**peak** under `all_max` and `u_e·(time average)` under `simulated`; a class (u) buff uses the peak by default and
offers the time average as a user choice. The time average is taken over one cast cycle with a recast at expiry
(linear decay to 0: half the peak; Decision, UNVERIFIED). MC uses the same constant (external events are not
simulated, §4.3).

Strength sources are additive with each other (Intensify, Molt Augmented, Arcane Crepuscular, Crimson shard,
Growing Power, Power Donation …; `F:buffs` §0) except Parasitic Link (multiplicative). Toggle T-33 (overview §6.1,
adopted from OQ-420) selects the mode: `manual` (default) takes T-20 as the user's total; `derive` takes 1 + the
Strength sources of §5 in the build (additive), with Parasitic Link multiplicative. T-33 also carries the per-buff
caster Strength of ally buffs (default 1.0) and the self-cast Ability Duration Dur_e (default 1.0).

Under `derive` (Decisions; CONTRACTS.md T24-R2, R6, R8): (1) Dur_e stays the T-33 input in both modes; the build's
Duration sources (Crimson shard Ability Duration, Continuity-type mods) are not summed (duration enters only
`dur_scaled` durations and decay averages, never a damage value directly). (2) A conditional Strength source enters
Str by its class: class (b) and (c) sources by the T-02 mode (full under `all_max`; under `simulated` u_e·v·m_e for
class (c) and the E-4.9 expectation for class (b); 0 under `none`), class (u) sources at their user values. Str enters
value_e linearly (E-4.10), so the expected Strength is exact for linear uses; a nonlinear use follows §4.3
"Nonlinear use of a partial uptime". A source whose own value is Strength-scaled (Peaceful Provocation, §5.6) reads
the Strength without itself. (3) A per-ability Strength source (Precision Intensify, +0.90 on the fourth ability only,
WFCD `levelStats`) is not summed into Str; a build that needs it uses T-33 = `manual`.

Toggle T-37 (overview §6.1) sets the `caster` field (§4.2) of T-13 (Roar): `self` or `ally`, default `ally`. T-14 …
T-16 (Eclipse, Xata's Whisper, Toxic Lash) act only on the caster's own weapons (§5.6 "self only"; `W:Eclipse` L9,
`W:Xata's_Whisper` L8, `W:Toxic_Lash` L14) and are always `self` (overview T-37, adopted from `09` OQ-926). These
toggles enter final values, so the caster does not change their arithmetic; it decides whether the Helminth rule `09`
E-9.32 applies (only to self-cast buffs). T-16 implies that Saryn is the frame (overview T-16, D-037).

---

## 5. Effects catalogue

The curated effects data (overview section 1.5: "a hand-authored table keyed by mod identity") is built from this
section. Every entry has the record fields of §4.2 (`bucket` is an overview symbol, `value` is at max rank).
Buckets use the overview symbols; `A` = `sum_base_dmg`, `CC_rel` = `sum_cc_rel`, `CC_abs` = `sum_cc_abs`,
`CD_rel` = `sum_cd_rel`, `CD_abs` = `sum_cd_abs`, `SC_rel` = `sum_sc_rel`, `SC_abs` = `sum_sc_abs`, `MS` = `sum_ms`,
`E[t]` = `sum_elem[t]` (non-combining unless stated), `F` = `sum_faction`, `A_sd` = `sum_status_dmg`, `A_sd,s` =
`status_dmg_type[s]`, `SD` = `sum_status_dur`, `FR`, `AS`, `RL`, `AE` = fire rate, attack speed, reload speed and
ammo efficiency buckets (`06`, `07`), `M_as` = multiplicative attack-speed factor of one source (`melee_as_mult`, `07`
E-7.2), `Str` = strength source (§4.4), `Str_ex` = an addend to the Strength factor of one exalted weapon's
model-1 m_str (`01` E-1.1: m_str = (Str + Σ Str_ex)·R_r on that weapon only; not a §4.4 Strength source, never
Strength-scaled), `V` = vulnerability (§5.7), `MS0+`, `SC0+`, `CC0+` = flat base additions
(`02`), `M_dot` = DoT multiplier of E-13 (`03`), the product of `V_sd` (the status-damage vulnerability group,
`V_sd = 1 + Σ v_j`, additive, snapshotted at proc creation, `03` §9.4) and `M_tick` (target-condition second dips read
at tick time). Class column: (a), (b), (c), (u) of §4.1; "–" = unconditional.

### 5.1 Unconditional weapon-mod stat lines

Unconditional mod values come from the data (Public Export `levelStats` text, wiki `Module:Mods/data`), not from
this document; this table fixes the bucket of each stat line so the importer can map the text.

| Stat line (examples) | Bucket | Owner of the arithmetic |
|---|---|---|
| "+X % Damage" on guns (Serration, Hornet Strike, Point Blank, Heavy Caliber, riven Damage) | A | `01` |
| "+X % Melee Damage" (Pressure Point family, Spoiled Strike, Sacrificial Pressure) | A (melee) | `01` |
| "+X % Melee Damage on Heavy Attack" (Killing Blow, riven splice) | A, gate: heavy attacks | `01`, `07` |
| "+X % Impact / Puncture / Slash" | `sum_phys[t]` | `01` |
| "+X % Heat / Cold / Electricity / Toxin" | element combination | `01` |
| "+X % Blast / Corrosive / Gas / Magnetic / Radiation / Viral" (riven splices) | E[t] (non-combining) | `01` |
| "Damage to <Faction>" (Bane, Expel, Cleanse, Smite, riven) | F | `01` |
| "+X % Critical Chance" (melee lines "x2 for Heavy Attacks") | CC_rel (doubled on heavies where stated) | `02` |
| "+X % Critical Damage" | CD_rel | `02` |
| "+X % Multishot" | MS | `02` |
| "+X % Status Chance" | SC_rel | `02` |
| "+N Final Status Chance" (Entropy Burst +20, Napalm Grenades +30; percentage points) | SC_abs +N/100 | `02` (E-2.11 default rule: "final" → ΣSC_abs) |
| "+X % Status Duration" | SD | `03` |
| "+X % Status Damage" (Elementalist family) | A_sd | `03` |
| "+X % Weak Point Damage" (Acuity, Seek) | `sum_wp_dmg` | `02` |
| "+X % Weak Point Critical Chance" | CC_rel on weak-point hits | `02` |
| headshot multiplier lines (Deadhead "+30 % to Headshot Multiplier", Target Acquired) | `sum_hs_mult` | `02` |
| "+X % Fire Rate (x2 for Bows)", "+X % Attack Speed", reload, magazine, ammo efficiency, charge rate | FR, AS, RL, magazine, AE, CR (`06` ΣCR, `charge_sum`, E-6.4) | `06`, `07` |
| "+X % Finisher Damage" | finisher factor | §7 |
| "+X % Slam Attack Damage" | Slam Damage factor in G | `07` |
| "+X % Direct Damage per Status" | C (§2) | here |
| "+X % Projectile Speed", "+X % Blast Radius" / radius, beam length and gun range | ΣPS, ΣRadius, beam length ΣBL (percent) and ΣBL_flat ("+X m Beam Length": Sinister Reach, Ruinous Extension) (no direct damage factor) | `06` (E-6.20 falloff distances, E-6.22 flight time, §8.4 range limit); the modded radius is also R_mod of Primary Compression (§3.1) |
| zoom, recoil, accuracy, punch through, melee range, noise | no damage effect (zoom-level crit and headshot bonuses of a weapon are class (b) `while_aiming`, §5.12) | – |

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
| Galvanized Scope (rifle) | on weak-point hit: CC_rel +1.20 while aiming, 12 s (b) | on weak-point kill (since U44.0.2): CC_rel +0.40 × 5, while aiming | 12 s, `independent` | CC_rel |
| Galvanized Crosshairs (pistol) | as Scope | +0.40 × 5 | 12 s, `independent` | CC_rel |
| Galvanized Acceleration (shotgun, exilus) | projectile speed and beam length +0.30 | +0.30 × 2 | 10 s | ΣPS and ΣBL (`06` E-6.20, E-6.22, §8.4; no direct damage) |
| Galvanized Steel (melee) | CC_rel +1.10 (×2 on heavies, heavy total +2.20 since U37.0.4) | CD_rel +0.30 × 4 | 20 s | CC_rel; CD_rel |
| Galvanized Elementalist (melee) | A_sd +0.80 | SC_rel +0.30 × 4 | 20 s | A_sd; SC_rel |
| Galvanized Reflex (melee) | heavy attack efficiency +0.50 | initial combo +20.46 × 4 (+81.84) | 20 s | `07` |

Galvanized Reflex values are the stats table of `W:Galvanized_Reflex` (rank 10: `+50% … +20.46 … +81.84`);
`Module:Mods/data` describes the same stack as "+20 Initial Combo" (rounded). Galvanized Steel and Elementalist stacks gained with archmelee do not apply there (bug, `F:mods` §6.1). Robotic weapons
gain stacks only from the player's kills with a weapon carrying the same mod.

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
| Synth Charge (pistol, set) | G factor `1 + 2.00` | (b) final shot, base magazine ≥ 6 | §3.2 |
| Split Flights (bow, non-AoE) | MS +1.00 per stack × 4 (accuracy −1.80) | (b) on hit, 2 s | `F:mods` §6.2 |
| Spectral Serration (rifle) | A +3.30 | (c) while invisible | idem |
| Motus Setup (shotgun) | CC_rel +1.00, SC_rel +1.00 | (c) `external` (landing after a double or bullet jump), 4 s | idem |
| Mark of the Beast (thrown melee) | secondary CC_rel +1.20, SC_rel +1.20 | (c) 6 melee kills in 6 s, 24 s | idem |
| Deadly Efficiency (archgun) | A +1.20 | (b) on reload from empty, 9 s | idem |
| Critical Focus / Marked Target (archgun) | CC_rel +0.60 and CD_rel +0.60 / SC_rel +1.20 while aiming | (c) aiming | idem |
| Proton Snap (melee) | Toxin element +1.00, SC_rel +0.50 | (c) after 2 s wall latch, 20 s | idem |
| Killing Blow, other "Melee Damage on Heavy Attack" | A, gate heavy | – | §5.1 |
| Tennokai mods (Master's Edge +0.60 Tennokai damage, Dreamer's Wrath +0.32 crit damage, Condition's Perfection +1.00 status chance) | Tennokai attacks only | gate | `07`; `F:mods` §6.2 |
| Truth's Flame (melee exilus) | A +1.20 on Tennokai attacks (additive with Pressure Point) | (c) `on_kill` (a Tennokai kill: the bonus is active only after the first one); gate Tennokai attacks (`07` E-7.17) | `W:Truth%27s_Flame` stats table ("Chained Tennokai Damage" +120 % at rank 3), L27 ("only active following the first kill, and is additive with mods like Pressure Point") |
| Finishing Touch / Covert Lethality | finisher factor +0.60 / +1.00 (additive: "+160 %") | gate finisher | §7 |
| Seismic Wave; Nira's set | Slam Damage +2.00; +1.50 per piece (U39) | gate slam | `07`; `W:Melee` §Slam Damage |
| Power Throw (glaive) | A_w +1.00 per consecutive buffered throw, 3 stacks | (b) | `W:Power_Throw` §Notes ("multiplicative with Pressure Point, additive with universal weapon damage") |
| Hunter Munitions, Internal Bleeding | forced Slash 0.30 per crit instance; 0.35 (0.70 below 2.5 fire rate) per Impact proc; Flashing Bleed (§5.12) is the same mechanic on melee Incarnons | (b) | `02` owns the rolls; D-016 |
| Empowered Blades (aura) | SC_rel +0.60 and A_sd +0.60 on heavy attacks | gate heavy | §5.8 |
| Double Tap (Latron augment) | G factor `1 + 0.20·min(20, H − 1)` (§3.2) | (b) on hit, `hit_unit = pellet`, 2 s, `reset_on = (on_miss, 1)` | `W:Double_Tap` §Notes |
| Deadly Maneuvers (Magnus augment) | crit-chance factor `(1 + 4.00)` in M_cc of E-5 (inside the CC_min floor, `02` E-2.4; the form of custom-stat key `mult_crit_chance`), headshots only, for the next 2 shots after a dodge | (c) `on_dodge`, `consume_on = next_shots(2)`; gate headshot | `W:Deadly_Maneuvers` (fetched 2026-11-23: rank 3 "+400%" headshot critical chance, "multiplicatively applied after buffs"); its example (108.14 % → 648.84 %, a factor 6) disagrees with the rank table (factor 5): OQ-438 |
| Maiming Strike (melee) | CC_rel +1.50 on slide attacks, additive with True Steel and Blood Rush | gate slide | `W:Maiming_Strike` (fetched 2026-11-23; `Module:Mods/data` "+150% Critical Chance for Slide Attack"); D-414 |
| Burning Hate (Hate augment) | `V_sd` entry +1.20 (one additive group with Pageflight's status-damage increase and the custom `vuln_status_damage`, snapshotted at proc creation, `03` §9.4) on status procs **created after** a Hate hit damaged a Heat-affected target; persists after Heat expires; procs from any source | (b) `on_hit` of the Hate's own instances and DoT ticks (`hit_unit = instance`; "Direct hit damage and status effect damage from the Hate both trigger the vulnerability", L30) with the trigger condition `trigger_cond = target_affected_by(HEA)` at the unit (§4.2), single stack, `duration = none` (never expires): procs created after the triggering unit use V_sd +1.20 (state before the instance, CD-04: the triggering instance's own procs do not, "nor any procs inflicted on the same swing") | `W:Burning_Hate` §Notes (cached; "Status Damage from all sources", "only applies to status procs dealt after the vulnerability is applied"); D-417 |
| Hunter's Bonesaw (Ripkas augment) | finisher factor +1.20 vs prone (knocked-down) enemies | gate: ground finishers (performed on a knocked-down target; finisher mode, §7.2) | `Module:Mods/data` ("Increase Finisher Damage by 120% against prone enemies") |
| Combo Fury (melee) | secondary RL +1.00 and secondary magazine +1.00 for 12 s | (c) on melee kill; timing stat (§4.3) | `Module:Mods/data` |
| Meticulous Aim (Vulkar augment) | `sum_hs_mult` +1.05 on headshots; bodyshot penalty `part_body_pen` 0.45 on hits that are neither headshots nor `non_body` parts (radial instances included, `02` OQ-228; arithmetic `02` E-2.10) | – (gate: headshot / body hit) | `W:Meticulous_Aim` (cached) rank table; `02` ΣHS, ΣBP |
| Piercing Navigator (Ivara augment) | CC_abs +0.50 per enemy already hit by the Navigator-controlled projectile, cap +2.50, not Str-scaled, "applying after mods"; on a single target only hits before the target count (user count, default 0; UNVERIFIED whether the target's own hit counts) | (u) | `W:Piercing_Navigator` (cached) lines 3, 27-29 |
| Napalm Grenades (Penta augment) | SC_abs +0.30 (unconditional line "+30 Final Status Chance", §5.1); the lingering burning patch on impact is a lingering AoE child (`06` §9.4), multi-target in effect, no single-target value | – | `Module:Mods/data`; WFCD `levelStats` |

**Weapon augments and other conditional lines added in review (2026-11-24).** Values at max rank from
`Module:Mods/data` (cached `research/external/cache/poc/out/Mods_data.json`, field `Description`, quoted); per-rank
rules `09` X-RANK. Buckets follow §5.1 ("+X % Damage" → A, additive with Serration-type mods per `01` R2); a bucket
the source does not state is a Decision (UNVERIFIED, OQ-443). Timing stats follow §4.3. "Inspiration" cites the
`WITH_COND` or unconditional entry of `min.pretty.js`; differences are D-419 … D-423 and D-428. The rows after
Explode-on-death mods were added in spec round B (2026-12-02) from WFCD `levelStats` and the pages they cite.

| Mod | Bucket and value | Class, trigger, duration, stacks | Source |
|---|---|---|---|
| Eximus Advantage (Zylok) | A +6.00 for 10 s (additive with Hornet Strike, `W:Eximus_Advantage` L31) | (b) `on_weak_point_hit` (a headshot on a head weak point is a weak-point hit; `W:Eximus_Advantage` L32: "Despite the description specifying headshots, the effect can be triggered on weak-point hits"; a headshot on a non-weak-point head part, `05` §4.3, is not a trigger: Decision, UNVERIFIED), 10 s, `refresh`; trigger only on an Eximus target (scenario Eximus switch, `05` §7) | "Headshots on Eximus enemies increase Secondary Damage by +600% for 10 secs"; inspiration `WITH_COND base: 6` (JS L1246) |
| Final Tap (Hind) | A +1.00 for 0.2 s | (b) `hits_within(4, 0.05)`, `hit_unit = pellet` (UNVERIFIED) | "On 4 Hits within 0.05s: +100% Damage for 0.2s"; not in the inspiration; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Triple Tap (Burston) | A +0.40 for 0.2 s | (b) `hits_within(2, 0.02)`, `hit_unit = pellet` (UNVERIFIED) | "On 2 Hits within 0.02s: +40% Damage for 0.2s"; not in the inspiration; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Measured Burst (Tiberon) | A +0.30; FR −0.60 | (b) `while_aiming`; FR is a timing stat | "When Aiming: -60% Fire Rate +30% Damage"; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Range Advantage (Akjagara) | A +3.00, additive with Hornet Strike | gate: no enemy within 10 m, i.e. T-27 distance > 10 m on the single target (never assumed, as Spring-Loaded Broadhead) | `W:Range_Advantage` (cached) lines 2, 30 ("Damage increase is additive with other damage mods like Hornet Strike"); inspiration `WITH_COND base: 3` (JS L1240) |
| Dreadful Killshot (Basmu) | A +0.20 and SC_rel +0.20 per 75 current Warframe health, each `min(0.20·floor(H/75), 3.60)` (`value_cap` 3.60, §4.2) | (c) `health_level`: user current-health input H (default: the cap; current health including bonuses, `W:Dreadful_Killshot` L29), stack count `floor(H/75)` (`max_stacks` `ceil(3.60/v_r)`, 18 at max rank); rank r: per-step value v_r (0.10 … 0.20), the same cap; whole steps per L32 ("rounded down to the nearest multiple of 20%") with the sum clamped at 3.60; the page's lower-rank health column (`75·3.60/v_r`: 1929 at v = 0.14) implies a continuous `min(v·H/75, 3.60)` there (Decision: whole steps at every rank, UNVERIFIED, OQ-443) | "Increased Damage and Status Chance by +20% for every 75 Warframe Health. Capped at 360%"; `W:Dreadful_Killshot` stats table, L29, L32; inspiration unconditional at the cap (JS L181; D-422); TV-04-57 |
| Necrophagic Vigor (Hema) | CC_rel and CD_rel +0.20 per 20 health drained, each `min(0.20·floor(D/20), 3.60)` (`value_cap` 3.60, §4.2; rank r: v_r 0.10 … 0.20, the same cap) | (c) user input D: health drained by the last reload, `0.5·(maximum health)·(fraction of the magazine reloaded)` (half of the Warframe's maximum health for a full reload from empty, `W:Necrophagic_Vigor` L2, L42-45); default: the cap; `max_stacks` `ceil(3.60/v_r)` (18 at max rank); lasts until the next reload (Decision, UNVERIFIED) | "Reloading drains up to half your Health based on ammo created, increasing Critical Chance and Critical Damage by +20% for every 20 Health drained. Capped at 360%"; the stats table's minimum maximum health (1440 / 1200 / 1040 / 920 / 800 / 720) is whole steps with the sum clamped (rank 2: 26 steps × 0.14 = 3.64 → 3.60); inspiration `WITH_COND crit_mult: 3.6, crit_chance: 3.6` (JS L2471); TV-04-57 |
| Critical Mutation (Catabolyst) | CC_rel and CD_rel +0.30 per stack, 10 stacks (+3.00 each) | (c) `on_kill`, user stack count `m_e` (default 10); an explosion that strikes fewer than 3 enemies removes one stack, which on a single target is every explosion, so the user count stands for the multi-enemy situation | "Each kill increases Critical Chance and Critical Damage by 30% up to 300%. Reduce by 30% when fewer than 3 enemies are struck by the grenade explosion"; inspiration unconditional 3.00 (JS L920; D-422) |
| Sentient Surge (Ocucor) | CC_rel and SC_rel +0.60 per active tendril | (c) user tendril count `m_e` (default 4, the inspiration's implied count; maximum UNVERIFIED) | "Status Chance and Critical Chance are increased by 60% for each Tendril active"; inspiration unconditional 2.40 (JS L223; D-422) |
| Pain Points (Athodai) | `sum_wp_dmg` +0.60 per stack × 10 (+6.00) | (b) `on_weak_point_hit` with primary fire, 5 s, 10 stacks; stack timer UNVERIFIED (Decision: `shared_lose_all`, refreshed by each hit) | "On Weak Point hits with Primary Fire: +60% Weak Point Damage for 5s. Stacks up to 10x."; inspiration weak-point crit chance (JS L96; D-419) |
| Enduring Affliction (melee) | SC_rel +1.00 | (a) `target_affected_by(LIF)` (Lifted state, `03`) | "+100% Status Chance on Lifted enemies"; inspiration `WITH_COND status_chance: 1` (JS L1910) |
| Flux Overdrive (Flux Rifle) | SC_rel oscillating between +1.50 and +2.50 over 5 s | (b) `while_firing`; `all_max`: +2.50 (the inspiration's `WITH_COND status_chance: 2.5`, JS L1210); `simulated`: the time average +2.00 (waveform not documented; Decision, UNVERIFIED) | "Status Chance fluctuates between +150% and +250% over 5s while the beam is fired" |
| Leaded Gas (Vesper 77) | E[GAS] +3.00 (non-combining) and SC_rel +3.00 for 6 s | (b) `on_weak_point_hit`, `hit_unit = shot`, 6 s, `refresh`, `uses_own_trigger` true: every instance of the triggering shot already uses the buff (`W:Leaded_Gas` L34: "A Weakpoint hit that triggers the buff will simultaneously have a chance to trigger Gas status effect provided through the buff on multishot"; UNVERIFIED for the triggering pellet itself, OQ-443) | "On Weak Point Hit: +300% Gas Damage and Status Chance for 6s"; the inspiration also adds Gas status damage +3.00 (JS L1824), which the description does not state (not adopted) |
| Exposing Harpoon (Harpak) | CC_rel +3.00 for 15 s | (c) `on_pull` (alt-fire pull; user uptime) | "Pulling an enemy will give +300% Critical Chance for 15s"; inspiration `WITH_COND crit_chance: 3` (JS L668) |
| Hata-Satya (Soma Prime) | CC_rel +0.012 per hit (bucket UNVERIFIED), no stated cap | (b) `on_hit`, `hit_unit = pellet`, `max_stacks = none`, `reset_on = (on_reload, 1)` (and holster); evaluated as `simulated` also under `all_max` (§4.3, effects without a maximum) | "Each hit increases Critical Chance by 1.2%. Resets upon reloading or holstering"; inspiration `WITH_COND crit_chance: 5` (JS L674; D-423) |
| Critical Precision (Tiberon) | CC_rel +0.10 per headshot, max +5.00; a burst with every shot missing removes up to 1.00 | (b) `on_headshot`, gate: burst fire mode, `max_stacks` 50, no timer stated | "Burst Fire Only: Headshots increase Critical Chance by 10% up to 500%. Missing with all shots in a burst removes up to 100% of this bonus Critical Chance"; not in the inspiration |
| Unseen Dread (Dread) | CD_rel +1.75 (bucket UNVERIFIED) | (c) `while_invisible` (its own trigger, striking 3 enemies with one projectile, is multi-target; any invisibility counts) | "Deal 175% more Critical Damage with Dread while invisible"; inspiration `WITH_COND crit_mult: 1.75` (JS L781) |
| Proton Jet (rifle) | CC_rel +1.20 and SC_rel +1.20 | (c) `on_wall_latch` (during the latch) | "During a Wall Latch gain +120% Status Chance and Critical Chance"; inspiration `WITH_COND` (JS L594) |
| Clip Delegation (Sobek) | SC_rel and MS +0.15 per shot landed with the previous magazine, max 15 stacks (+2.25 each), for the next magazine | (b) `on_reload`; stacks = min(15, shots of the previous magazine that hit; on a single target every shot) | "On Reload: Next Magazine has Status Chance and Multishot increased by 15% per shot landed with current Magazine. Max 15 stacks"; inspiration `WITH_COND` 2.25 (JS L1174) |
| Primed Deadly Efficiency (archgun) | A +2.20 for 16.5 s | (b) `on_reload_from_empty` (as Deadly Efficiency; the two are exclusive, JS L2426 `uncomp`) | "On Reload From Empty: +220% Damage for 16.5s"; inspiration unconditional `base: 2.2` (JS L2426; D-422) |
| Sentient Barrage (Battacor) | CC_rel and CD_rel +3.00 on the next alt-fire discharge after a full recharge (bucket UNVERIFIED) | (b) `next_shot_after(full charge)`, gate alt-fire; each enemy hit refills one charge; not modelled: a full charge is no trigger of §4.1, so E-4.9 has no rate for it | "reaching a full charge will increase the Critical Chance and Critical Damage of the next discharge by 300%"; not in the inspiration |
| Volatile Variant (Sporothrix) | SC_rel +0.50 on the explosion of a barb that struck an enemy directly (additive with other status chance mods); not on the barb's own hit | gate: the Sporothrix explosion child of a barb that hit the target (with T-41 f_a < 1, only children of hitting barbs) | "Barbs that strike enemies directly have +4m radius and +50% Status Chance"; `09` X-RANK; `W:Volatile_Variant` L35 ("only applies to the explosion") |
| Amanata Pressure (Amanata) | A (melee) +3.30 (unconditional line, data); heavy attacks at M(c) ≥ 8 add one forced proc of a random status type | (b) `combo(c)` with M(c) ≥ 8, gate heavy; type distribution not stated (Decision: uniform over `02`'s ENC13, as Secondary Encumber; UNVERIFIED); rolls `02` | "When Combo Multiplier reaches 8x, Heavy attacks apply a random Status Effect to enemies hit. +330% Melee Damage"; not in the inspiration |
| Higasa Serration (Higasa) | A +4.50 (unconditional line, data); alt-fire hits add one forced proc of a random status type | gate alt-fire; distribution as Amanata Pressure (UNVERIFIED) | "Alternate Fire applies a random Status Effect to enemies hit. +450% Damage" |
| Prototype Shock Coils (EFV-8 Mars) | E[ELE] +0.90 (unconditional line, data); each damage instance (pellet, merged beam tick) also has a chance p_ele of one extra Electricity proc, base 0.20 scaled by status chance as `02` E-2.20 states ("scales with all sources of improved Status Chance", `W:Prototype_Shock_Coils` L29; per instance and the flat and target-side terms: Decision, UNVERIFIED, `02` OQ-234) | – ; the extra proc is rolled by `02` E-2.20 (independent of the proc weights) | "shots have a 20% base chance to apply extra Electric status independent of modded damage types"; `W:Prototype_Shock_Coils` L29 (fetched 2026-12-02) |
| Hemorrhage (pistol), Magnetic Welt (shotgun) | as Internal Bleeding: an Impact proc triggers a Slash / Magnetic proc | (b) | `02` E-2.15 |
| Photon Overcharge (Glaxion), Dizzying Rounds (Bronco) | CD_rel +0.90 / SC_rel +2.00: unconditional data lines (the energy-orb and stun lines have no damage effect) | – | descriptions "+90% Critical Damage", "+200% Status Chance"; the inspiration makes both conditional (JS L2465, L1204; D-420, D-421) |
| Archgun Ace (archgun) | FR +0.50, RL +1.00 for 9 s; the "Fire/Charge Rate" line is one bonus: it reaches the charge time through ΣFR (`06` E-6.4) and is not also a charge-rate (ΣCR) source, although its data lists both WEAPON_FIRE_RATE and WEAPON_CHARGE_RATE (`Module:Mods/data` L2197; `06` Decision, UNVERIFIED) | (c) `external` (headshot kill); timing stats | "On Headshot Kill: +50% Fire/Charge Rate +100% Reload Speed for 9s"; inspiration `WITH_COND` (JS L2583) |
| Combat Reload (Tigris) | RL +1.20 for 3 s | (b) when 5 pellets of one shot are headshots (hs_i = 1, §4.1); timing stat | "If 5 pellets are headshots, increase reload speed by +120% for 3s"; inspiration `WITH_COND reloadTime: 1.2` (JS L1228) |
| Precision Strike (Tonkor) | RL +1.50 for 5 s | (b) on a direct grenade hit; timing stat | "Hitting an enemy directly with the grenade increases Reload Speed by 150% for 5s"; inspiration `WITH_COND reloadTime: 1.5` (JS L1222) |
| Sudden Justice (Sybaris) | FR +0.30 for 2 s | (b) `hits_within(2, 0.2)`; timing stat | "On 2 Hits within 0.2s: +30% Fire Rate for 2s"; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Gorgon Frenzy (Gorgon) | FR +0.30 for 3 s | (c) on kill; timing stat | "On Kill: +30% Fire Rate for 3s"; `09` X-RANK; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Wild Frenzy (Grakata) | FR +4.00 on the alt-fire until the magazine is empty | gate: the alt-fire attack (`06` schedule); timing stat | "Secondary Fire will shoot with +400% Fire Rate until the magazine is empty"; `09` X-RANK |
| Lie In Wait (sniper), Soaring Strike (bow) | FR +0.20 / +0.50 | (c) `while_crouching` / `while_airborne`; timing stats | "+20% Fire Rate when Crouching", "+50% Fire Rate when Airborne"; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Plan B (bow) | secondary FR +0.20 for 3 s | (c) on a bow hit, applies to the secondary; timing stat | "On Hit: +20% Secondary Weapon Fire Rate for 3s"; Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Kill Switch (shotgun), Emergent Aftermath (sniper), Secondary Wind (pistol) | RL +0.50 for 3 / 3 / 4 s | (c) on kill; timing stats | "On Kill: +50% Reload Speed for 3s" (Secondary Wind 4s); Conclave-exclusive ({{PvPItem}}): illegal by `09` E-9.7a, never placed by the optimizer; evaluated only when a user or an imported link supplies the mod (`09` §1.5 rule 1, `09` D-913) |
| Flawed Berserker Fury, Flawed Power Throw | AS +0.233 per stack × 2; A_w +0.667 per consecutive throw × 3 | as Berserker Fury, Power Throw | descriptions |
| Energy Channel (melee) | up to 200 flat bonus damage on the next melee attack | out of scope: a post-A flat (overview §1.3, `01` OQ-120) | "Converts 200% of Energy used to up to 200 Bonus Damage on next Melee Attack" |
| Explode-on-death mods (Thermagnetic Shells, Vulcan Blitz, Combustion Beam, Explosive Demise (Conclave-exclusive, `09` E-9.7a), Entropy Detonation) | damage to other enemies after a kill | out of the single-target metric (kills not modelled, CD-11) | descriptions |
| Biotic Rounds (AX-52) | E[VIR] +1.50 and E[MAG] +1.50 (non-combining, additive like elemental mods: "additive to similar mods like Cryo Rounds and Magnetic Capacity") and SC_rel +1.50 (additive with Rifle Aptitude), 15 s | (c) `on_weak_point_kill`, 15 s, `refresh` | "On Weak Point Kill: +150% Viral and Magnetic Damage and Status Chance for 15s"; `W:Biotic_Rounds` L2, L30-33; D-428 |
| Aero Agility (Aero set, sniper) | RL +1.00 (additive with Fast Hands-type mods, `W:Aero_Agility` L27); timing stat (§4.3) | (c) `external` (aim gliding) | "100% Reload Speed while Aim Gliding" (WFCD `levelStats`); `W:Aero_Agility` L2; D-428 |
| Brain Storm (Grakata), Skull Shots (Viper) | infinite ammo for 2 s (the infinite-ammo state of `06` §5.9), refreshed by further headshots | (b) `on_headshot`, chance 0.40; a timing effect with a random trigger: under `simulated` the class (c) uptime u_e (§4.3, `06` §5.9) | "On Headshot: 40% chance for Infinite Ammo for 2s"; `W:Brain_Storm` and `W:Skull_Shots` stats tables, U44.1.3 (was +100 % Ammo Efficiency), L30 / U44.1.4 (refresh) |
| Zazvat-Kar (Akstiletto Prime) | AE +0.75; timing stat (§4.3) | (c) `while_airborne` | "+75% Ammo Efficiency while Airborne"; `W:Zazvat-Kar` stats table |
| Lohk Canticle (Tome exilus) | FR +0.30 for 15 s on the build's guns; the wielder counts as one of the "Allies within Affinity Range" (Decision, UNVERIFIED); timing stat (§4.3) | (c) `on_kill` (a kill of an enemy the Tome marked, by any source, `W:Lohk_Canticle` L28), 15 s | "Killing enemies grants Allies within Affinity Range +30% Fire Rate for 15s." (WFCD `levelStats`); `W:Lohk_Canticle` L2 |
| Concealed Explosives (thrown secondaries), Jahu Canticle (Tome exilus) | no single-target value. Concealed Explosives: its 250 Blast explosion is an attack the mod adds without a data attack (as the item-gated attacks of `06` EC-06-90, OQ-630), and "will not cause explosions when an enemy is directly hit" (`W:Concealed_Explosives` §Bugs L54), so it reaches the target only from a shot that lands near it; U29.5 (L69) fixed nearby-enemy damage on direct hits, which the undated bug note contradicts (not modelled: Decision, UNVERIFIED). Jahu Canticle: its armor and shield reduction of the target comes from kills of other enemies (CD-11, not modelled); a user enters the armor part as T-07 | – | WFCD `levelStats`; `W:Concealed_Explosives` L32, L54, L69; `W:Jahu_Canticle` L2, L27-28 |

**Uncatalogued conditional lines (data-build rule).** A stat line of `Module:Mods/data` or of a PE `levelStats` text
whose wording carries a trigger or condition ("On …", "When …", "While …", "If …", "after …", "for N s", "Stacks up
to", "per <event or target property>", "vs" or "against" a target state, "Headshots …", "Reloading …") enters a
bucket only through an entry of this section (or §5.2, §5.4, §5.12). A conditional line without such an entry is
**excluded** from every bucket, never applied as unconditional, and the data build lists it in its report. Lines
without a damage effect (recoil, accuracy, zoom, movement, health, energy, punch through) are excluded silently
(§5.1). The importers of `01` §4.8 R2 (base-damage lines, which are members "while 04 marks it
active"), `02` and `06` apply this rule; a golden test asserts that every `Module:Mods/data` description matched by the
trigger words above names an effect of this catalogue or appears in the excluded list.

### 5.4 Weapon arcanes

Source: `M:Arcane` descriptions (2026-11-21) and pages cited in `F:addmul` §5, `F:melee` §7. Max rank 5 (Zaw,
Kitgun: 3). Arcane-slot rules (primary arcanes on primaries only; on archguns the primary and secondary slots accept
those arcanes, but class-restricted *warframe* arcanes such as Arcane Precision and Acceleration do not apply because
archguns are neither primary nor secondary, `W:Archgun`) belong to `09`; the engine applies an arcane only to the
weapon classes its description names.

| Arcane | Bucket and value | Class, trigger, duration, stacks | Notes and source |
|---|---|---|---|
| Primary / Secondary Merciless | A +0.30 per stack × 12 (+3.60); RL +0.30 (rank 5 only) | (c) on kill, 4 s, `shared_lose_one` | `W:Primary_Merciless` |
| Primary / Secondary Deadhead | A +1.20 per stack × 3 (+3.60); `sum_hs_mult` +0.30 (unconditional); recoil −0.50 | (c) on weak-point kill, 24 s, `shared_lose_one` | `W:Primary_Deadhead` §Notes (HS bonus additive with Target Acquired; line 32 timer) |
| Primary / Secondary Dexterity | A +0.60 per stack × 6 (+3.60); combo duration +7.5 s | (c) on melee kill, 20 s, `shared_lose_one` | `W:Primary_Dexterity` (line 31 timer) |
| Primary Frostbite | CD_rel +0.03 and MS +0.0225 per stack × 40 (+1.20, +0.90) | (b) on Cold status, 12 s, `shared_lose_all`; Cold procs from **any** source add stacks, even while the primary is holstered (external Cold procs, T-06-like inputs and allies, enter as a class (c) proc-rate input); no stack from a Cold proc on a fully Frozen target (10 stacks), which cannot receive one | `W:Primary_Frostbite` §Notes ("does not require the Cold proc to come from the attached primary weapon. It can come from any source"; "fully Frozen enemies … do not have any interaction with Frostbite") |
| Primary Blight | CD_rel +0.036 and MS +0.018 per stack × 40 | (b) on Toxin status from the primary weapon only, 12 s, `shared_lose_all` | `M:Arcane`; `W:Primary_Frostbite` §Notes (Blight "can only be stacked from primary weapon Toxin status effects") |
| Conjunction Voltage (secondary) | MS +0.03 and RL +0.015 per stack × 40 | (b) on Electricity status, 12 s, `shared_lose_all`; Electricity procs created by Magnetic status give no stack (the Magnetic-break proc of `03` §13 belongs to no instance, so it is no `on_status(ELE)` event) | `M:Arcane`; `W:Conjunction_Voltage` (fetched 2026-12-02) L46, L48 |
| Primary Crux | SC_rel +0.30 and AE +0.06 per stack × 10 | (b) on weak-point hit, 10 s | `M:Arcane` |
| Primary Bulwark | A +0.01 per armor point above 1000, max +5.00 (A, `W:Primary_Bulwark` L32) | (c) `armor_level` | `M:Arcane`; `W:Primary_Bulwark` L32 ("additive to other base damage buffs like Serration") |
| Primary Overcharge | MS +0.0035 per point of maximum Energy: class (c) stack count m_e = E_max (`max_stacks` 1000 at rank 5, +3.50; the rank cap is `09` X-RANK's `1.00 + 0.50·r`) | (c) `energy_level` (energy ≥ 90 % of maximum); m_e default the cap | `M:Arcane` ("35 % of Max Energy as Multishot") |
| Primary Plated Round | A `+0.15·sqrt(5·Mag)·(Mag − left)/Mag` (Mag = modded magazine, left = rounds left before the reload); the value does not depend on rank, the duration does (3 / 4 / 5 / 6 / 8 / 10 s) | (b) on reload, 10 s | `W:Primary_Plated_Round` ("additive to base damage sources such as Serration"; 25 rounds → +167.71 %; rank table); D-401 |
| Primary Compression | §3.1 | (b) aiming | `W:Primary_Compression` |
| Primary Debilitate | 0-damage extra hit with a forced proc of one component when a combined status at 10 stacks is applied again | (a) | `W:Extra_Hit` §Weapon Effects; §6.5 |
| Longbow Sharpshot (bow) | G_F `1 + 3.00` on the next shot | (b) after a weak-point hit | §3.1 |
| Shotgun Vendetta | MS +1.80, RL +0.75 (additivity with mods UNVERIFIED) | (c) on shotgun kill within 5 m, 15 s | `W:Shotgun_Vendetta` |
| Fractalized Reset | RL +2.40 | (c) on ability cast, 5 s | `M:Arcane` |
| Primary Exhilarate, Primary Obstruct, Akimbo Slip Shot | no damage | – | `M:Arcane` |
| Secondary Outburst | CC_rel +0.20 and CD_rel +0.20 per combo multiplier consumed (12× → +2.40 each) | (c) on swap to secondary, 30 s | `W:Secondary_Outburst` |
| Secondary Kinship | CC_rel +0.20 per ally-warframe buff | (c) `ally_buffs` | `W:Secondary_Kinship` |
| Secondary Enervate | CC_abs `+0.10·h` (h = hits since the last reset, before this hit); reset after rank + 1 (6) big crits (k ≥ 2); E-4.21 | (b) on hit, `hit_unit = shot`, `max_stacks = none`, `reset_on = (on_big_crit, 6)`; evaluated as `simulated` also under `all_max` (§4.3) | `W:Secondary_Enervate` §Notes ("Critical chance is an absolute bonus": Lato 10 % + 7 × 10 % = 80 %); 02 ΣCC_abs, EC-02-23; JS L10673-10696 |
| Secondary Encumber | 0.24 chance per proc for one extra random status | (b) | `02` rolls; D-021 |
| Secondary Cryogenic | 3 Cold stacks on Puncture proc | (b) | `03` |
| Secondary Shiver | C +0.45 per Cold stack | (a) | §2.1 |
| Secondary Fortifier | `M_OG` ×8 vs overguard (×3 at rank 0) | – | overview E-12; `W:Secondary_Fortifier` |
| Secondary Surge | G `1 + min(2.00 + 1.00·rank, Σ_casts 0.005·E_after)` on the next shot (§3.2) | (c) on ability cast, `consume_on = next_shot` | `W:Secondary_Surge` §Notes |
| Secondary Irradiate | 180 % of the hit to *other* enemies within 7 m vs 10 Radiation stacks | multi-target only | `M:Arcane` |
| Cascadia Flare | +0.12 per stack, up to +4.80 (A, `W:Cascadia_Flare` L54) | (b) `on_status(HEA)` from any source, `hit_unit = shot`: one stack per shot however many of its pellets deliver Heat (Decision, UNVERIFIED, OQ-445), 10 s, `shared_lose_all` | `M:Arcane`; `W:Cascadia_Flare` lines 33 ("Only one stack can be added per damage instance; applying multiple Heat status effects, such as via Multishot or Archon Vitality in a single hit will not generate multiple stacks"), 34, 54 ("additive with base damage mods"), 55 |
| Cascadia Accuracy | CC_rel +3.00 on weak-point hits | (c) on roll, 4 s | `M:Arcane` |
| Cascadia Overcharge | CC_rel +3.00 | (c) while overshields | `M:Arcane` |
| Cascadia Empowered | +750 flat damage of the status's type per status proc (no crit; scaled by faction, type modifier, Viral or Magnetic; UNVERIFIED, inspiration model JS L10240-10253) | (b) on status | `M:Arcane` |
| Melee Animosity | CC_rel +0.42 per stack, max 10 stacks (+4.20), on heavy attacks only | (b) `on_hit`, `hit_unit = input`: one stack per light, slide, aerial or wall input (`07` `input_start`), whatever its number of strikes or enemies; slams and heavies add none; `consume_on = next_heavy` that connects; `07` `anim_read` instances (ground glaive and thrown-weapon throws, Volatile explosions) read the stacks without consuming them (bug, UNVERIFIED as current, `07` OQ-740) | `W:Melee_Animosity` §Notes, §Bugs ("Only provides 1 stack per melee input"; "requires 10 hits to reach the maximum"; "Slams and heavy attacks do not"); `07` §7.5; `F:melee` §7 |
| Melee Assimilation | A +1.50 on heavy attacks | (c) after a shield break, 20 s; gate heavy | idem |
| Melee Careen | G ×2.5 vs Frozen | (a) | §3.2 |
| Melee Doughty | CD_abs `doughty = min(50, round1(10·(r_PUN/Σ_t r_t)·SC_w·b_r))`, b_r = 0.5 + 0.1·rank (1.0 at rank 5), round1 = round half up to 0.1; r_t the modded unquantized composition (`01`), SC_w the weapon-side status chance of the instance's attack for this hit (`02` E-2.11 SC_w, without the target-side factor M_sc,t: combo-scaled bonuses such as Weeping Wounds and heavy-only terms included; every M_sc,t term (Tau stacks, Pageflight, custom p.k, Dante passive) excluded; Decision, OQ-209); applies only to the Puncture-bearing part of an attack (U38.6) | – | `W:Melee_Doughty` §Notes (formula, "Buff is rounded to one decimal place", cap +50x; Destreza Prime example +9.7x, TV-04-22); bucket and formula as `02` E-2.5a (`sum_cd_abs`, "Critical Multiplier +Nx" wording; UNVERIFIED, OQ-209) |
| Melee Duplicate | §6.4 | (b) on tier-1 crit | `W:Melee_Duplicate` |
| Melee Exposure | Corrosive E[COR] +0.60 per stack × 4 (+2.40), shared 25 s timer | (c) on ability cast | `F:melee` §7 |
| Melee Retaliation | A +0.30 per 200 current shields, max +4.20 (overshields count half) | (c) `shield_level` | idem |
| Melee Afflictions | +6 stacks (rank + 1) of every status present on a melee-knocked-down, ragdolled or lifted target, with an averaged seed | (b) | §6.6 (E-4.20) |
| Melee Influence, Melee Vortex, Melee Fortification, Melee Crescendo | multi-target, status spread, no damage or combo only | – | idem (`07` for Crescendo) |
| Exodia Contagion | an attack with `mproj_mode = two_bucket`, `multiplying` | – | catalogue row 155 |
| Exodia Force | 200 % weapon damage to enemies within 6 m on status (multi-target; effect on the struck target UNVERIFIED) | (b) 0.50 | `M:Arcane` |
| Exodia Triumph, Valor, Brave, Hunt, Might, Epidemic | combo count, energy, utility | – | `M:Arcane` |
| Pax and Residual (kitgun) arcanes | no weapon damage | – | `M:Arcane` |

**Secondary Enervate.**

```text
E-4.21  Secondary Enervate (rank r; W:Secondary_Enervate §Effect, §Notes)
  state   : h = hit units since the last reset, b = big-crit units since the last reset (both 0 at t = 0)
  hit unit: one per shot on the target (hitscan multishot pellets and the pellets of a shotgun sidearm count once;
            projectiles of one shot register once within the game's grace period), one per AoE explosion, one per
            other child instance (Zymos spores, W:Secondary_Enervate L80; §4.1), one per expiring Blast proc (not
            detonations at the stack cap or on death), one per extra hit (§4.1, OQ-436); at most 30 units per second
  each unit at time τ: its crit-rolling instances (the pellets of a shot unit or its merged beam tick; the
            instance of a child-instance unit) use CC = CC_E-5 + 0.10·h (h before this unit; ΣCC_abs); an
            extra-hit unit (its parent's k and c_k, §4.1) and an expiring-Blast unit (no crit roll, 02 §1) use no CC;
            then h ← h + 1; if a crit-rolling instance of the unit has k ≥ 2 and no earlier unit at the same grid
            time τ raised b: b ← b + 1 (L69: "Multiple big critical hits registered within 1 game tick only count
            as 1 stack"; a shot unit, its extra-hit units and its zero-delay child units share τ, 08 §4.2; Decision,
            UNVERIFIED, OQ-436); an extra-hit or expiring-Blast unit never raises b (§4.1); if b = r + 1: h ← 0, b ← 0
  MC      : exactly as above, with the unit list of the schedule (06) and the rolled tiers (02 E-6)
  EV      : the units of the steady period, in the order of 08 §4.3, form a periodic sequence; 08 E-8.15b gives the
            stationary distribution P_u(h, b) at each position u of it (the once-per-τ flag of the rule above in the
            state), with P(unit is big) = 1 − Π over its crit-rolling instances (1 − P(k ≥ 2 | CC(h))) (0 for an
            extra-hit or expiring-Blast unit); the crit-rolling instances at u use E[c] = Σ_h P_u(h)·E[c | CC(h)]
            (02 E-2.7), and every other crit-dependent quantity of those instances (the crit-weighted proc mass of
            08 E-8.2, P(k ≥ 1) of 02 E-2.16, P(k = 0) of on_plain_hit, E-4.9) is the same mixture over P_u(h) (08
            E-8.15; a product over the instances of one unit, as on_plain_hit's over a shot unit's pellets, is formed
            at each h before the mixture, as P(unit is big) above); the mixture of E[c] equals E[c] at
            CC̄_E,u = CC_E-5 + 0.10·E[h at u] when E[c] is linear in CC (no Vigilante; E[k] = CC_r +
            p_vig·min(1, CC_r) is not linear across CC_r = 1, 02 E-2.7); an extra-hit unit's damage holds its
            parent's c_k inside H_w (E-4.13); with one unit per period CC̄_E,u is the renewal-reward ratio
            CC_E-5 + E[Σ_cycle 0.10·h] / E[units per cycle] of TV-04-21 (TV-04-56 (e), (f))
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
| Molt Vigor; Arcane Bellicose; Power Ramp; Impetus; Ice Storm; Camisado | Str +0.45 next cast; `0.01·min(72, round(6·MaxHealth/250))` (percent rounded half up, then capped; rank r: `(r + 1)·MaxHealth/250`, cap `12·(r + 1)`); +0.09 × 4; +0.06 per unique ability status; +0.02 × 20; up to +0.60 | (c): Molt Vigor `external` (operator ability), consumed by the next cast (§4.2); Power Ramp `on_ability_cast`; Impetus `external` (a unique status applied by an ability); Ice Storm `external` (an enemy frozen); Camisado `external` (a summon's attack), consumed by the next cast; Bellicose: class (c) stack count m_e = round((r + 1)·MaxHealth/250) percentage points (per stack 0.01, max 12·(r + 1) = 72 at rank 5; the user's maximum health enters only through this count, which is rounded half up from the health, not counted in whole 250-health steps; default the cap) | `M:Arcane`; `W:Arcane_Bellicose` lines 39-44 (`round(Max Health ÷ 250 × Strength Increase)`; "2,980 instead of 3,000"; 2,480 health matches +60 %), TV-04-23 |
| Theorem Demulcent | combining primary element of the paired Residual zone's type (Residual Boils HEA, Residual Malodor COL, Residual Shock ELE, Residual Viremia TOX; `Module:Arcane/data` L2151-2202): +0.12 per second in the zone, up to 15 stacks (+1.80), 20 s; each Residual element keeps its own stacks; additive with elemental mods of that element and combines with modded elements (`combines` true, `position` `warframe_arcane`: position 10 of `01` §4.10.1, E-1.8; TV-01-38); `dot_scaling` true (`01` §4.10.5; UNVERIFIED); weapons only, not abilities (32.0.12 fix); the user input of the entry is the reached bonus per Residual element, four values v_HEA, v_COL, v_ELE, v_TOX ∈ [0, 1.80] (0.12 per stack, ≤ 15 stacks; at rank r the cap is 0.30·(r + 1), `W:Theorem_Demulcent` L6-25), default 0 (Decision): the value replaces the class (c) stack value `v·m_e` of §4.3 (uptime `u_e` and T-02 `none` apply as for any class (c) term) and its default is 0, not the maximum, because the zone type is not implied by the build; a value of 0 adds nothing and holds no combine position (`01` §4.10.1), several zones are several nonzero values, and the per-second ramp in the zone is not simulated | (c) `in_zone` | `M:Arcane`; `W:Theorem_Demulcent` L2, L34-39, L43-45 |
| Theorem Contagion | V additive group +2.00 to the orb's damage type, 6 s; the frame arcane's own effect (§4.1 "The build's own items"), and the V entry is §5.7's row | (c) | `M:Arcane`; `W:Damage_Vulnerability` §Notes |
| Magus Accelerant / Magus Destruct (operator) | V additive group +0.65 per application, Heat / Puncture only, permanent, no limit | (c) count of applications | `W:Magus_Accelerant` (Ignis Wraith example `35 × 2.65 × 1.9 × (1 + 3 × 0.65)`) |
| Arcane Truculence | no effect of its own: the radial attack that applies maximum Viral stacks on reaching each 3,000 Overguard is the user's T-06 / T-43 external Viral (`03` §6.3) | – | WFCD `levelStats` ("release a 30m Radial Attack that applies max Viral Status stacks"); `W:Arcane_Truculence` L1, L31 |
| Theorem Infection | as Theorem Demulcent (the row above), on companion robotic weapons only (the in-scope companion and summon damage, overview §1.2, §1.3): combining element of the paired Residual zone's type, +0.24 per second in the zone, up to 15 stacks (+3.60) per element, 20 s after leaving the zone; additive with elemental mods on the companion weapon and combining with them ("The buff grants elemental damage matching the elemental type of the Residual arcane used", "can be used to create combined elements"); `combines` true, `position` `warframe_arcane` (UNVERIFIED for companion weapons); user input one reached bonus per Residual element, each in [0, 3.60] (at rank r the cap is 0.60·(r + 1)), default 0, as Theorem Demulcent | (c) `in_zone` | WFCD `levelStats` ("increases damage of companions and summoned allies within 90m by 24%/s stacking up to 15x"); `W:Theorem_Infection` stats table, L34-41 |

### 5.6 Warframe ability buffs and Helminth values

Values at the maximum ability rank, `× Str_e` where marked (§4.4). Subsumed = Helminth value. Class (u) unless stated
(the user enables the buff; uptime, stacks and caster are user inputs; §4.1). Target-state sub-conditions ("vs
Doomed", "vs Reap-affected") are class (a). Sources: `F:buffs` §1, §4, §7 and the cited ability pages.

| Buff (frame) | Bucket | Value | Subsumed | Notes | Source |
|---|---|---|---|---|---|
| Roar (Rhino) | F | +0.50 × Str | +0.30 × Str | all weapons and abilities; T-13 enters final; strongest Roar overwrites | `W:Roar` line 15 ("considered Faction Damage Bonus, additive with other sources of Faction Damage"), line 18 example `100 × (1 + 1.65) × (1 + 0.5 + 0.3)`; Strength example `100 × 2.65 × 1.95 = 516.75` from `F:addmul` §3 (constructed there with Intensify 1.3) |
| Eclipse, Solar (Mirage) | G_F | +2.00 × Str | +0.30 × Str (U35.5) | self only (companions and clones with Total Eclipse); twice on `two_bucket` | `W:Eclipse` |
| Xata's Whisper (Xaku) | extra hit VOI | 0.26 × Str | same | self only ("all attacks from equipped weapons", line 8; T-15 caster always `self`); §6 | `W:Xata's_Whisper` |
| Toxic Lash (Saryn) | extra hit TOX | 0.30 × Str (×2 melee) | not subsumable | self only ("all her weapons", line 14; T-16 caster always `self`); §6; Saryn passive SD +0.25 on every proc of the build, its procs included (D-037, §5.11) | `W:Toxic_Lash` |
| Nourish (Grendel) | E[VIR] | +0.75 × Str | +0.45 × Str (U35.5) | already combined, does not scale Toxin or Cold DoT | `W:Nourish` |
| Vex Armor, Fury (Chroma) | A | up to +2.75 × Str (2.75 % per HP lost or 15 % per ranged kill) | not subsumable | both buckets on melee projectiles; several Chromas stack | `W:Vex_Armor` (`100 × (1 + 1.65 + 2.75 × 1.3) = 622.5`) |
| Elemental Ward, Toxin (Chroma) | A; RL | A +0.35 × Str for 3 s after holster; RL +0.35 while the ward is active (L22, L57: the page marks the reload value with the Ability Duration icon; taken fixed, Duration scaling UNVERIFIED; timing stat, §4.3) | same | universal | `W:Elemental_Ward` L21-22, L57 |
| Demonium rune (Uriel passive, Vythelas) | FR | +0.30 × Str, 10 s × Duration (one rune's buff; stacking of up to 3 active runes UNVERIFIED); its Heat extra hit is §6.1's | – | timing stat (§4.3); Strength at the pickup (L31) | `W:Demonium` (fetched 2026-12-02) L9, L28, L31 |
| Amp (Octavia) | A | +0.25 to +2.00 × Str by sound level (user value) | – | only the highest Amp applies | `W:Amp_(Ability)` |
| Metronome Forte / Opera (Octavia) | A (melee) / MS (ranged) | +0.30 × Str each | – | rhythm-gated | `W:Metronome` |
| Shooting Gallery (Mesa) | A | +0.25 × Str | same | ranged and melee | `W:Shooting_Gallery` |
| Symphony of Mercy, Deathbringer (Jade) | A | +1.00 × Str | – | Power of the Seven: Str +0.25 × Str | `W:Symphony_of_Mercy` |
| Metamorphosis, Day (Equinox) | A | +0.25 × Str, decays linearly to 0 over 25 s × Duration; not melee | – | time average = half | `W:Metamorphosis` |
| Rift Torrent (Limbo augment) | A | +0.30 × Str per enemy in Rift Surge | – | user count | `W:Universal_Weapon_Bonuses` |
| Absorb (Nyx) | A (additive weapon damage bonus, `W:Absorb` L14) | up to +4.00 after release, 8 s; `sqrt(0.00025·Str·AbsorbedDamage)` unit UNVERIFIED | – | user value | `W:Absorb` |
| Valkyr Rage (passive) | A melee | up to +3.00 (+0.03 per hit, +0.12 per kill, +0.27 per finisher; decays after 5 s idle) | – | additive with Pressure Point and CO | `W:Valkyr/Abilities/Passive` |
| Excalibur Swordsmanship (passive) | A melee +0.10, AS +0.10 | swords, dual swords, nikanas, rapiers, Exalted Blade | – | | `F:buffs` §1.20 |
| Zephyr passive | CC_rel | +1.50, all equipped weapons, while airborne | – | uptime `u_e` = airborne fraction (default 1); "additively stacks to the bonuses of critical chance Mods"; not Str-scaled | `W:Zephyr/Abilities/Passive` (fetched 2026-11-24, cached) line 1 |
| Nyx passive (Thrive in Chaos) | CC_rel | +0.40 per Confused enemy within Affinity Range, max +2.00 (5 enemies); primary and secondary only | – | user count `m_e` (default 5); "additive to mods like Pistol Gambit and Point Strike" | `W:Nyx/Abilities/Passive` (fetched, cached) lines 1-2 |
| Yareli passive (Critical Flow) | CC_rel | +2.00, secondary only, after 1.5 s of movement until 1 s without movement | – | uptime `u_e` (default 1); "additively stacks with other pistol critical chance mods" | `W:Yareli/Abilities/Passive` (fetched, cached) lines 1-3 |
| Styanax passive (Hoplite) | CC_rel | +0.01 per 40 current shield points including overshields, ×2 on spearguns (Afentis, Afentis Prime, Ferrox, Tenet Ferrox, Javlok); all weapon types | – | user shield value S; `0.01·floor(S/40)` (whole steps: Decision, UNVERIFIED; the buff "changes in real time"); "Stacks additively with Mods" | `W:Styanax/Abilities/Passive` (fetched, cached) lines 1-4 |
| Mesa passive | FR; RL | FR +0.15 with dual-wielded sidearms; RL +0.25 with single sidearms | – | timing stats (§4.3); additive with the FR and RL mods (Decision, UNVERIFIED: the page does not say) | `W:Mesa/Abilities/Passive` (fetched, cached) lines 1-3 |
| Dante passive (Chronicler's Mark) | `M_sc,t` factor | ×1.5 (`02` E-2.11, target side, a separate factor as Pageflight) | – | Dante's equipped weapons (Noctua and Wordwarden included) vs enemy types with completed Codex research (user flag, default on when Dante is the frame); "multiplicative to a weapon's total status chance after mods and other bonuses", "also multiplicative to Pageflight's status increase" (Noctua with Scorch: 40 % → 60 %) | `W:Dante/Abilities/Passive` (fetched, cached) lines 1-5 |
| Banshee passive | external Puncture | 5 Puncture status effects on enemies within 20 m on every ability cast | – | entered as an external status (overview T-43: PUN, N = 5) for the window, which assumes a recast within every Puncture duration (approximation, UNVERIFIED); the silence part has no damage effect | `W:Banshee/Abilities/Passive` (fetched, cached) line 1 |
| Kinetic Plating + Redline (Gauss) | A melee +1.00 above 80 % battery | – | – | not Str-scaled | `W:Kinetic_Plating` |
| Garuda passive, Parasitic Link, Overdriver | G_F | §3.1 | – | | §3.1 |
| Vauban passive, Navigator | G | §3.2 | – | | §3.2 |
| Covenant (Harrow) | CC_abs | `(0.05 + 0.015·absorbed/100)·Str`, ×4 on weak-point hits, cap 0.50 body / 2.00 weak point | not subsumable | allies and companions | `W:Covenant` (`10 % × 2.5 + 200 % = 225 %`) |
| Wrathful Advance (Kullervo) | CC_abs, melee only | +2.00 × Str | +1.00 × Str (also exalted melee) | 10 s × Duration after cast | `W:Wrathful_Advance` |
| Grave Spirit (Dagath) | CD_rel | +0.50 × Str; +1.00 × Str vs Doomed targets (max rank; whether it replaces or adds to the 0.50 is UNVERIFIED, Decision: replaces, OQ-440) | – | self only | `W:Grave_Spirit` line 10 ("35 / 40 / 45 / 50 % critical damage bonus, 70 / 80 / 90 / 100 % Doom critical damage bonus") |
| Prismatic Gem (Citrine) | SC_rel +1.00 × Str; SD +1.00 × Duration | – | – | multiple Citrines stack | `W:Prismatic_Gem` |
| Haste Mote (Wisp) | FR +0.30 × Str; AS +0.20 × Str | – | – | additivity with mods UNVERIFIED | `W:Reservoirs` |
| Warcry (Valkyr) | AS +0.50 × Str | +0.30 × Str | – | | `W:Warcry` |
| Redline (Gauss) | FR 0.15-0.75, AS 0.08-0.40, RL 0.10-0.50 by battery and Duration | – | – | user value (curve UNVERIFIED) | `W:Redline` |
| Electric Shield (Volt) | E[ELE] +0.50 per shield passed (not Str-scaled, non-combining, no Electricity DoT scaling); `cd_field_mult` ×2 (does not stack) | – | – | projectile, hitscan and beam shots of guns and heavy weapons, and projectile-based melee attacks (gunblade shots, warfan heavy projectiles, Syam shockwave, Innodem dagger, Nepheri fireballs); not melee swings, not glaive throws; AoE only if the main projectile passed through; one field source per shot | `W:Buffing_Fields` intro ("Projectile, Hitscan, and Continuous Weapon\|Beam shots from Weapons"); `W:Electric_Shield` lines 14-25 |
| Conductive Sphere (Gyre augment) | E[ELE] +0.75 × Str per field; A_sd,ELE +0.75 × Str; +1 forced Electricity proc per field | – | – | | `F:buffs` §1.12 |
| Energy Shell (Odonata) / Assimilate (Nyx) | E[HEA] +0.50 and ×2 CD / ×2 CD | – | – | fields | idem |
| Valence Formation (Lavos augment) | E[elem] +2.00 non-combining; +2.00 to that element's DoT on all procs | – | – | not on Blast DoT | `W:Valence_Formation` |
| Plunder (Hydroid) | E[COR] +0.10 per enemy and consumed Corrosive stack, cap +2.00, × Str | – | – | combining behaviour UNVERIFIED | `W:Plunder` |
| Sonar (Banshee) | `sonar_mult` ×5 × Str on the highlighted part | – | – | `02`; inherited by DoT: M_son is part of Part and Part_dot = Part (overview E-13, D-095; `03` §9.2, E-3.4) | value `W:Sonar`; the DoT rule `W:Damage_over_Time` line 171 ("Weakspots generated by Sonar or Detect Vulnerability only increase damage of the initial hit, not the resulting proc damage"); `W:Sonar` line 25 says the opposite ("DoTs … will have their damage calculated on the resulting damage if proc'd from a hit that hits a Sonar weakspot"); overview D-095 prefers `W:Sonar` L25-26 (post-U44 revision): OQ-430 |
| Resupply (Cyte-09), Silken Stride (Oraxia), Demonium (Uriel), Sangodae (Narin), Gastroparesis | extra hits | §6.1 | – | | `W:Extra_Hit` |
| Peacemaker (Mesa, exalted) | A +1.50 × Str innate; ramp G | – | – | `50 × (1 + 1.5·min(n_b, 20)/20) × (1 + 1.5·Str + A) × (1 + Elem)`, n_b = burst index (2 shots per burst, §3.2) | `W:Peacemaker` lines 22-35; TV-04-20 |
| Neutralizer (Cyte-09), Lizzie (Temple) | strength multiplier 1 / 1.08 / 1.16 / 1.25 × Str "additive to base damage mods" (form UNVERIFIED) | – | – | `06` exalted | `F:weapon` §14 |
| Fireball Frenzy (Ember augment) | E[HEA] | +1.00 × Str | – | non-combining; `dot_scaling` yes ("does contribute to DoT"); several do not stack (highest Strength wins); caster self or ally; not exalted weapons or abilities (`weapon_class_scope` excludes exalted; `01` Table 4.10-B, EC-01-62) | `W:Fireball_Frenzy` lines 14-33; `01` §4.10.3, D-107 |
| Shock Trooper (Volt augment) | E[ELE] | +1.00 × Str | – | non-combining; `dot_scaling` yes (U38 fix "not buffing Status Effect damage (e.g., Electricity ticks)"); highest Strength wins; not exalted weapons or abilities (`weapon_class_scope` excludes exalted; `01` Table 4.10-B, EC-01-62) | `W:Shock_Trooper` lines 14-46 |
| Freeze Force (Frost augment) | E[COL] | +1.00 × Str | – | non-combining; Cold has no DoT; highest Strength wins; not exalted weapons or abilities (`weapon_class_scope` excludes exalted; `01` Table 4.10-B, EC-01-62) | `W:Freeze_Force` lines 13-31 |
| Thermal Transfer (Gauss augment) | E[HEA] (tap) and E[COL] (hold), each +0.75 × Str; both active: E[BLA] = their sum (+1.50 × Str) instead | +0.75 × Str per field | – | non-combining; `dot_scaling`: Heat yes, Blast no; not exalted weapons or abilities (`weapon_class_scope` excludes exalted; `01` Table 4.10-B, EC-01-62) | `W:Thermal_Transfer` lines 11-36; `01` D-107 |
| Venom Dose (Saryn augment) | E[COR] | +1.00 × Str | – | non-combining ("100 Impact, 90 Toxin, and 110 Corrosive"); highest Strength wins; not exalted weapons or abilities (`weapon_class_scope` excludes exalted; `01` Table 4.10-B, EC-01-62) | `W:Venom_Dose` lines 14-38 |
| Smite Infusion (Oberon augment) | E[RAD] | +1.00 × Str | – | non-combining; highest Strength wins; not exalted weapons or abilities (`weapon_class_scope` excludes exalted; `01` Table 4.10-B, EC-01-62) | `W:Smite_Infusion` lines 13-37 |
| Ripper's Wail (Temple) | E[HEA] | +0.75 × Str, plus +0.05 × Str per Backbeat-timed hit or recast, cap +7.50 (user value; the decay rate "?%/s" is not documented) | – | non-combining ("does not combine with a weapon's existing elements"), "additive with mods"; `dot_scaling` UNVERIFIED (Decision: yes, as the U38 rule for elemental augments; OQ-435) | `W:Ripper's_Wail` (cached) lines 9-21 |
| Prowl (Ivara) | `sum_hs_mult` | +0.40 × Str on headshots while Prowl is active | – | "stacks additively with other headshot bonuses"; breaking invisibility does not remove it | `W:Prowl` (fetched 2026-11-23) lines 11-16, 51 |
| Shadow Haze (Sevagoth augment) | CC_abs | +0.50 × Str vs Reap- or Death's-Harvest-affected targets | – | "applied additively after mods, the same way as Arcane Avenger and Covenant"; Sevagoth's Strength | `W:Shadow_Haze` (fetched) lines 10-33 |
| Ballistic Bullseye (Mesa augment) | CC_abs | up to +0.50 × Str by charge amount (user charge fraction) | – | "applied after mods"; all projectiles of the boosted shot | `W:Ballistic_Bullseye` (fetched) lines 10-29 |
| Crystallize (Citrine) | CC set to 3.00 on hits to a crystal growth (`02` E-2.4 CC_set; ignores every other crit-chance modifier; Vigilante can still raise the tier); hitscan weapons ×2 crit damage on those hits | – | – | per hit on the growth (user hit fraction) | `W:Crystallize` (fetched) lines 13-24 |
| Shroud of Dynar (Voruna) | melee CD_abs +2.0 × Str, CC_abs +1.00, SC_abs +1.00, forced Slash per melee hit | – | – | 3 s melee phase after invisibility (extended by melee kills) | `W:Shroud_of_Dynar` (fetched) lines 12-22 |
| Enraged (Valkyr augment) | A +3.50 and CC_rel +3.50 | – | – | Hysteria (Valkyr Talons) only; "not affected by mods", "stack additively with mods like Pressure Point and True Steel" | `W:Enraged` (fetched) lines 10-31; D-413 |
| Champion's Blessing (Trinity augment) | CC_rel up to +3.50 primary and secondary | – | – | caster only; "additive with other sources of critical chance bonus" | `W:Champion's_Blessing` (fetched) lines 8-32 |
| Smoke Shadow (Ash augment) | CC_rel +1.50 while invisible from Smoke Screen | – | – | all weapons; "additive to mods like Point Strike"; "not affected by mods"; several Ashes stack to +6.00 | `W:Smoke_Shadow` (fetched) lines 11-35 |
| Primal Rage (Wukong augment) | CC_rel +0.15 × Str per kill, cap +1.50 | – | – | Iron Staff (Primal Fury) only; decays −0.01/s after 5 s without a kill (`decay = idle`) | `W:Primal_Rage` (fetched) lines 9-30 |
| Merulina Guardian (Yareli augment) | secondary FR +2.00 and RL +2.00 for 20 s | – | – | timing stats (§4.3); Semi-Pistol Cannonade blocks the fire rate part | `W:Merulina_Guardian` (fetched) lines 14-42 |
| Weapon-made buffing fields: Mutalist Quanta alt-fire orb / Simulor orb or singularity | E[ELE] +1.00 / +3.66 / +5.00 (Quanta, 1-3 merged orbs) or +1.00 / +3.00 / +4.00 / +5.00 (Simulor, 1-4) per field, non-combining; CC_abs +0.25 per field; CD_rel +0.25; G ×0.66 per field (§3.2) | – | – | one buffing-field source per shot (a shot through a weapon field takes no other field's buffs); user field count | `W:Buffing_Fields` §Sources |
| Weapon-made buffing field: Mandonel charged shot | P_t +1.00 on IPS; Radiation "+100% (multiplicative)" (form UNVERIFIED: Decision, `E[RAD]` +1.00); CC_abs +0.10; `cd_field_mult` ×1.5 per field; `sc_mult_w` ×2 (M_sc,w, weapon side, `02` E-2.11) | – | – | one field source per shot | `W:Buffing_Fields` §Sources |

**Augments of the build's own frame (added in spec round B, 2026-12-02).** Values at max rank from WFCD
`levelStats` and the cited pages (fetched 2026-12-02). Each row is an effect of the frame mod of the build (§4.1 "The
build's own items"), class (c) `on_ability_cast` with the build's Strength (§4.4) unless the row states otherwise;
"× Str" and "× Duration" as in E-4.10; `value_cap` as in §4.2. Squadmates' casts of these augments are not catalogued
as class (u) entries.

| Augment (frame) | Bucket | Value | Subsumed | Notes | Source |
|---|---|---|---|---|---|
| Razorwing Blitz (Titania) | FR (Dex Pixia), AS (Diwata) | +0.25 × Str per ability cast while in Razorwing, max 4 stacks (+1.00 × Str), 8 s × Duration, refreshed by every cast, `stack_timer` `shared_lose_all` (no stack is lost until the buff ends, L29); Str read at the Razorwing cast (L48); timing stats (§4.3) | – | Dex Pixia fire rate and Diwata attack speed only (L44); additive with Gunslinger and Fury (L45) | `W:Razorwing_Blitz` L27-48; WFCD `levelStats` |
| Tharros Lethality (Styanax) | CD_rel | +1.00 × Str (spearguns +2.00 × Str) against targets hit by Tharros Strike, 10 s × Duration | – | additive with Vital Sense (L29) | `W:Tharros_Lethality` L3, L27-30; WFCD `levelStats` |
| Teeming Virulence (Nidus) | CC_rel (primary) | +2.00 × Str, 15 s × Duration, after a Virulence cast that hits 4 enemies (multi-enemy: the class (c) uptime u_e) | – | additive with Point Strike (L27-28); not arch-guns (L31) | `W:Teeming_Virulence` L3, L26-31 |
| Elusive Retribution (Baruuk) | AS (melee), CD_rel (melee) | +0.05 × Str each per stack, max 6 stacks (+0.30 × Str), 6 s × Duration, `stack_timer` `shared_lose_one` (L32); trigger (c) `external` (an attack Baruuk eludes); AS a timing stat | – | stack cap not affected by mods (L29) | `W:Elusive_Retribution` L29-32; WFCD `levelStats` |
| Thrall Pact (Revenant) | A (primary) | +0.25 × Str per active Thrall: class (c) stack count m_e = active Thralls (user input; default and `max_stacks` 7) | – | additive with Serration (L28; page example `100 × (1 + 0.25 × 1.3 × 4 + 1.65) = 395`, TV-04-57) | `W:Thrall_Pact` L27-32; `W:Enthrall` L14 ("7 (max thralls active)") |
| Airburst Rounds (Zephyr) | A (secondary) | +0.40 × Str per enemy hit by Airburst (an enemy hit by the projectile and by the explosion counts twice), `value_cap` +5.00 (not Str-scaled), 14 s × Duration; class (c) stack count m_e = enemy hits (user input) | – | additive with Hornet Strike (L33); applies to Balefire Charger, Noctua and Glory, not Regulators or Dex Pixia (L37-38); a recast that hits refreshes and keeps the higher bonus (L35-36) | `W:Airburst_Rounds` L29-38 |
| Critical Surge (Wisp) | CC_rel (primary) | +0.10 × Str per metre travelled to a Reservoir with Breach Surge, `value_cap` +2.50 (not affected by mods), 9 s × Duration; class (c) stack count m_e = metres (user input; at least 10, L33) | – | additive with Point Strike (L29) | `W:Critical_Surge` L28-33 |
| Peaceful Provocation (Equinox) | Str (§4.4) | up to +0.15 × Str, `value_cap` +0.30 (L27-28), built by damage dealt within Provoke: class (c) `external`, user value (default the maximum); its own "× Str" reads the Strength without it (§4.4) | – | a Strength source (§4.4) | `W:Peaceful_Provocation` L27-37 |
| Blending Talons (Garuda) | p_acc (`07` `combo_acc`) | +1.00 additional combo count chance on hits to Slash-affected targets: a passive line, class (a) `target_affected_by(SLA)` (no cast) | – | Garuda's Talons only; not affected by mods (L30) | WFCD `levelStats`; `W:Blending_Talons` L3, L30, L34 |
| Concentrated Arrow (Ivara) | CC0+; CC_abs | CC0+ +0.25 on charged shots and their explosion (L31, L40: "+25% base critical chance"); CC_abs +0.50 on weak-point hits (wp_i = 1: the arrow, never its explosion, L34, L41: "flat +50% critical chance to the weapon's final critical chance"); neither Str-scaled; gates only (charged attack, weak-point hit), no cast | – | Artemis Bow only; the single arrow and its explosion are data attacks (`01` §4.3); CO does not apply while it is equipped (§2.7) | WFCD `levelStats`; `W:Concentrated_Arrow` L29-41 |
| Accumulating Whipclaw (Khora) | Str_ex (Whipclaw) | +0.35 per stack, one stack per Whipclaw cast that hits 3 or more enemies, max 10 stacks (+3.50), `decay` `idle(10, 0.025)` (2.5 % per second after a 10 s grace period, L32, L35); not affected by mods (L33); class (c) stack count m_e (user input, default 10) | – | additive with Ability Strength in Whipclaw's m_str (`W:Whipclaw` L18; `01` Table 4.3-A) | `W:Accumulating_Whipclaw` L3, L27-35 |
| Rubble Heap (Atlas) | Str_ex (Landslide Fists) | +1.00 while Atlas holds more than 1400 Rubble ("equivalent to +100% Ability Strength", L27): class (c) `external` (Rubble above 1400), a passive line, no cast; not affected by mods (L31) | – | additive with Ability Strength in Landslide Fists' m_str (`W:Landslide` L38); the energy cost and dash range have no damage effect | `W:Rubble_Heap` L3, L27-31; `W:Landslide` L38 |
| Surging Dash, Blood Forge, Aegis Gale, Kumihimo Loading | no modelled weapon effect: combo points from Slash Dash hits (an ability; a user enters the combo as T-10); an instant reload on a Bloodletting cast (reloads are `06` schedule events; an external one is not modelled); Aegis Gale grants Balefire Charger's "Alt Fire Shot", a data attack scheduled without a check for the augment, whose bonus base of 0.15 × Str × Hildryn's maximum shields is not modelled (`06` EC-06-90, OQ-630); loaded dice for Kumihimo (ability damage, overview §1.3) | – | – | | WFCD `levelStats`; `W:Surging_Dash`, `W:Blood_Forge`, `W:Aegis_Gale` |

Helminth slot restriction (subsumed Roar, Eclipse, Xata's Whisper cannot coexist with the host frame's own damage
buff) is legality (`09`).

### 5.7 Target vulnerabilities, debuff abilities and armor strips

Stage arithmetic (overview E-12, owner `05`): `V = Π_i (1 + V_mult,i) · (1 + ΣV_add)` on the layers the source
affects; type-restricted entries multiply only that type's `D_t`; vulnerability is evaluated when each tick lands and
does not double-dip DoT (`W:Damage_Vulnerability` §Mechanics, §Notes). Since U37, Vast Untime, Magnetize, Beguiling
Lantern, Firing Line, Mass Vitrify, Splinter Storm, Blazing Chakram and Molecular Prime also apply to shields and
overguard (patch history on the same page).

Columns: `Group` mult (`V_mult`) or add (`ΣV_add`); `Type mask` (`all` or the damage types it multiplies, data
`type_mask`); `Layer mask` (data `layer_mask`; `{HP}` unless the U37 list above names it, then `{OG, SH, HP}`; the
custom stat T-26 is `{OG, SH, HP}` as `05` §13 states, an inspiration-defined stat whose layers the inspiration sets);
`Class` per §4.1 (every entry is a user-enabled debuff, class (u), with its own conditions as noted, except when an
item of the build carries it: then it is that item's class (c) effect, §4.1 "The build's own items"; Theorem
Contagion is the frame arcane's effect, §5.5). The source kind
(data `ability_source`) of every entry is listed after the armor strips below. Values at max ability rank; "× Str" =
caster Strength (§4.4).

| Source | Value | Group | Type mask | Layer mask | Condition, scope | Source |
|---|---|---|---|---|---|---|
| Molecular Prime (Nova) | +1.00 (fixed) | mult | all | OG, SH, HP | – | `W:Molecular_Prime` |
| Blazing Chakram (Nezha) | +1.00 × Str (ranks 0.60 / 0.75 / 0.85 / 1.00) | mult | all | OG, SH, HP | – | `W:Blazing_Chakram` |
| Strangledome (Khora) | +1.00 (infobox says 2.00, OQ-417) | mult | all | HP | not Whipclaw | `W:Strangledome` |
| Magnetize (Mag) | factor ×2.0 at Str 1 (ranks ×1.25 / 1.5 / 1.75 / 2.0), V_mult = 1.0; how Strength scales it UNVERIFIED (OQ-417) | mult | all | OG, SH, HP | main target | `W:Magnetize` |
| Rage (Equinox) | +0.50 × Str | mult | all | HP | – | `W:Rest_&_Rage` |
| Razorwing drones (Titania) | +1.00 | mult | all | HP | – | `W:Razorwing` |
| Paralysis (Valkyr) | +0.50 × Str | mult | all | HP | melee instances only | `W:Paralysis` |
| Mass Vitrify (Gara) | +0.50 × Str | mult | all | OG, SH, HP | – | `W:Mass_Vitrify` |
| Splinter Storm (Gara) | +0.35 × Str (ranks 0.15 / 0.20 / 0.25 / 0.35) | mult | all | OG, SH, HP | target wrapped in the storm | `W:Splinter_Storm` (fetched 2026-11-23) line 9 |
| Reap (Sevagoth) | +0.50 × Str | mult | all | HP | no refresh until expired | `W:Reap` |
| Death's Harvest (Sevagoth Shadow) | +0.50 × Str (ranks 0.10 / 0.20 / 0.30 / 0.50) | mult | all | HP | no refresh until expired | `W:Death's_Harvest` (fetched) lines 10-18 |
| The Vast Untime (Xaku) | +0.50 | mult | VOI | OG, SH, HP | – | `W:Xata's_Whisper` |
| Sentient Wrath (Caliban) | +0.35 × Str (ranks 0.15 / 0.20 / 0.25 / 0.35) | mult | all | HP | – | `W:Sentient_Wrath` (fetched) line 10 |
| Webbed Embrace (Oraxia) | +0.50 × Str (ranks 0.35 / 0.40 / 0.45 / 0.50) | mult | all | HP | cocooned target | `W:Webbed_Embrace` (fetched) line 9 |
| Sea Snares (Yareli) | +1.00 × Str (ranks 0.25 / 0.50 / 0.75 / 1.00) | mult | all | HP | snared target; not its own Cold damage | `W:Sea_Snares` (fetched) lines 10, 27 |
| Firing Line (Bonewidow) | ×1.5 (V_mult = 0.50, not Str-scaled) "from all sources while Lifted" | mult | all | OG, SH, HP | target Lifted by Firing Line (class (a) sub-condition) | `W:Firing_Line` (fetched) lines 12-14 |
| Hakchum (Narin) | +1.50 × Str (ranks 1.20 / 1.30 / 1.40 / 1.50) | mult | COL | HP | target inside the ice storm | `W:Hakchum` (fetched) lines 4, 15-18 ("multiplies all Cold damage dealt to enemies from any source") |
| Petrify (Atlas) | +0.50 | add | all | HP | – | `W:Petrify` |
| Containment Wall (Qorvex) | +0.25 | add | all | HP | – | `W:Containment_Wall` |
| Prey of Dynar (Voruna augment) | +0.50 × Str (every rank; the table's 75-150 % column is the Fangs of Raksh spread-radius bonus) | add | all | HP | the target the augment marks (one random enemy within 25 m while Shroud of Dynar's invisibility is active) | `W:Prey_of_Dynar` (fetched 2026-12-02) stats table, L27-29 |
| Jade's Judgement (passive), Atomi-Barrage | value not researched (user value) | add | all | HP | – | `W:Damage_Vulnerability` §Notes (OQ-417) |
| Magus Accelerant / Magus Destruct | +0.65 per application | add | HEA / PUN | HP | – | §5.5 |
| Theorem Contagion | +2.00 | add | the orb's type | HP | – | §5.5 |
| Savage Silence (Banshee augment), Radiant Finish (Excalibur augment) | +3.00 × Str each (ranks 1.50 / 2.00 / 2.50 / 3.00), one V_mult entry each ("Multiplicative with Savage Silence", "multiplicative to Finishing Touch") | mult | FIN | HP | finisher mode only; target affected by Silence (Savage Silence) or by Radial Blind or Radial Howl (Radiant Finish) | `W:Savage_Silence`, `W:Radiant_Finish` (fetched 2026-12-02) stats tables and §Notes (Radiant Finish: "(1 + Strength × Finisher Damage Vulnerability)") |
| Lull (Baruuk) | +1.00 (not Str-scaled) | mult | FIN | HP | sleeping target; finisher mode only | `W:Lull` (fetched 2026-12-02) L11, L15 |
| Sling Stun | value not researched (user value) | mult (default) | FIN | HP | finisher mode only | `W:Damage_Vulnerability` §Notes (OQ-417) |
| Demonium (Uriel) | +0.50 × Str (ranks 0.35 / 0.40 / 0.45 / 0.50), until the target dies | mult | all | HP | target hit by a soul's explosion | `W:Demonium` (fetched 2026-12-02) L9, L16 |
| Beguiling Lantern (Titania augment) | +1.00 × Str (ranks 0.25 / 0.50 / 0.75 / 1.00), weapon damage only | mult | all | OG, SH, HP (U37 patch, L37-39; the page's §Bugs, "Does not work on Overguard", L30, is the alternative: UNVERIFIED, OQ-417) | target attracted to the Lantern; instance class: not DoT ticks other than Blast ("Does not affect damage over time (except for Blast)", L26; `05` E-5.19 class condition) | `W:Beguiling_Lantern` (fetched 2026-12-02) stats table, L25-30, L37-39 |
| Contamination Wave, Dual Coda Torxica (own later shots) | value not researched (user value) | mult (default) | all | HP | as named | `W:Damage_Vulnerability` §Notes (OQ-417) |
| Custom `dmgVulnerability` (T-26) | x | mult | all | OG, SH, HP | – | overview §6.3; `05` §13; the inspiration's factor `Ga = 1 + getCustomStat("dmgVulnerability")` multiplies the per-hit and per-tick product of every defense row (`min.pretty.js@7bb6` L10385; `I:queue` §3.6, §4) |
| Eroding Rapids (Vazarin, Tauron) | +1.00 "status vulnerability" (meaning UNVERIFIED, OQ-415) | – | – | – | – | `W:Focus/Vazarin` |

The groups come from `W:Damage_Vulnerability` §Notes (additive: Atomi-Barrage, Containment Wall, Petrify, Jade's
Judgement, Prey of Dynar, Magus Accelerant, Magus Destruct, Theorem Contagion; every other entry multiplicative); the
type masks from the same section; the layer masks from its U37 patch history. Splinter Storm's own page says its
vulnerability affects "Splinter Storm's damage per second"; the vulnerability page lists it as a general vulnerability
that applies to shields and overguard since U37, so the engine applies it to weapon damage (Decision, UNVERIFIED).
The pages fetched up to 2026-11-24 are cached in `research/external/cache/wiki/`; those fetched on 2026-12-02 are not
(Review notes, spec round B).

Not vulnerabilities (they act like faction or weapon factors): Mecha Empowered and Vauban passive (G with a DoT
second dip, §3.2).

Armor strips (values; combination E-15 owned by `05`; all `× Str` of total armor, additive with each other):
Terrify 0.60, Fusion Strike 0.50, Sonic Boom 0.70, Avalanche 0.60, Pulverize 0.50, Regurgitate 0.75, Pillage 0.25
(shields first), Fracturing Crush 0.75, Psychic Bolts 0.80, Reckoning 0.60, Tharros Strike 0.50, Abating Link 0.60,
Seeking Shuriken 0.70 (8 s), Plein Air 0.50, Rakhali's Cavalry 0.35 per hit, Gaze 0.50, Bastille 0.10/s, Ophanim
Eyes 0.10/s, Temporal Erosion 0.10 per hit, Fire Blast 0.50-1.00, Smite (all), Thermal Sunder up to 1.00 by battery;
Unairu Caustic Strike 1.00 (not Str-scaled); Corrosive Projection 0.18 per aura (§5.8); Latron Incarnon Flensing
Spikes 0.20 per live Puncture stack on the target (not Str-scaled; next paragraph). Source: `W:Armor` §Removing
Enemy Armor via `F:buffs` §3. Status strips (Heat, Corrosive, Emerald shard extra stacks) are `03`.

Flensing Spikes (Latron Incarnon evolution IV, "Remove 20% of enemy Armor per Puncture Status",
`W:Latron_Incarnon_Genesis` L99-105) is `05` E-5.10's term s_pun·n_PUN with s_pun = 0.20: n_PUN is the number of live
Puncture stacks on the target before the instance (CD-04; DoT ticks at tick time, CD-05), counted from every source
(own procs and external T-43 stacks, `03` §6.3). It acts on every instance of the weapon that carries the perk, in
both forms; class `–` (the perk has no trigger; n_PUN is `03`'s status state, expected in EV and live in MC, in
every T-02 mode, as for the Heat and Corrosive strips); not Str-scaled; `ability_source` false. The page's "no effect
on enemies immune to armor removal, such as Exploiter Orb or Archons" (L104) is `05`'s `armor_strip_immune = all`; a
Puncture-immune target has n_PUN = 0; Acolytes, which hold at most four Puncture stacks (L105), reach 0.80 from it
alone. Combination: a member of Σ_add, additive with the ability strips above, Corrosive Projection and T-07, and
multiplicative with Heat and Corrosive (`05` E-5.10; Decision, UNVERIFIED: the page gives no combination with
Corrosive or Heat, `05` OQ-537; the inspiration multiplies, `05` D-515).

Source kind (`ability_source`, §4.2; data for `05` §13.1). Vulnerability table: true for every row whose Source cell
names a Warframe ability or augment, among them Prey of Dynar (Voruna augment), Lull (Baruuk), Savage Silence
(Banshee augment), Radiant Finish (Excalibur augment), Demonium (Uriel) and Beguiling Lantern (Titania augment) (`M:Mods` `IsAbilityAugment = true`; `Module:Ability/data` field `Powersuit`, cached
`research/external/cache/wiki-modules/raw/Ability_data.lua` L995-1008, L2112-2126); false for Magus Accelerant, Magus
Destruct and Theorem Contagion (arcanes), Jade's Judgement (Jade passive), Atomi-Barrage (Atomicycle, idem L312-325),
Sling Stun and Contamination Wave (operator focus), Dual Coda Torxica (weapon), Firing Line (Necramech, Bonewidow,
idem L1557-1569), custom `dmgVulnerability` (T-26) and Eroding Rapids (focus). Armor strips: true for every entry of
the list above except Unairu Caustic Strike (focus), Corrosive Projection (aura) and Latron Incarnon Flensing Spikes
(Incarnon perk); status strips (`03`) are false.

### 5.8 Auras and Coaction Drift

| Aura | Bucket and value | Stacks across squad | Source |
|---|---|---|---|
| Steel Charge | A +0.60 melee (also exalted melee, thrown glaives, Archmelee) | yes, additive | `W:Steel_Charge` |
| Rifle Amp | A +0.27 rifles (rifles, bows, snipers, launchers; not shotguns), also Titania's Dex Pixia (U19.13, `W:Rifle_Amp` L44) and exalted weapons of those classes (Artemis Bow; Decision, UNVERIFIED) | yes | `W:Rifle_Amp` L29, L44 |
| Pistol Amp | A +0.27 secondaries (incl. Glory, Regulators, Dex Pixia, Balefire) | yes | `W:Pistol_Amp` |
| Shotgun Amp | A +0.18 primary shotguns and Titania's Dex Pixia (U19.13, `W:Rifle_Amp` L44); not shotgun sidearms, which are secondaries and take Pistol Amp (Decision, UNVERIFIED: no page states it) | yes | `W:Shotgun_Amp` |
| Dead Eye | A +0.525 sniper rifles (not bows, launchers) | yes | `W:Dead_Eye` |
| Holster Amp | A +0.60, class (c) 3 s after holster | yes (per squadmate with it) | `W:Holster_Amp` |
| Worthy Comradery | CC_rel +0.75 on weak-point hits (incl. Sonar spots) | per squadmate | `W:Worthy_Comradery` |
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
```

Source: `W:Coaction_Drift` (`F:buffs` §4; fixed for Power Donation in U43).

### 5.9 Archon shards

Source: `W:Archon_Shard` §Shard Buffs, per-colour pages (`F:buffs` §5, `F:addmul` §6). Tauforged = 1.5 × the normal
value. The same bonus on several shards stacks additively.

| Colour | Bonus | Normal (Tauforged) | Bucket |
|---|---|---|---|
| Crimson | melee critical damage | +0.25 (+0.375) | CD_rel (exalted melee too) |
| Crimson | primary status chance | +0.25 (+0.375) | SC_rel (exalted primaries too); not arch-guns (`W:Crimson_Archon_Shard` L54-57, U32.1.4: fixed to apply only to "the intended listed Primary or Secondary weapons"; arch-guns are neither, §5.4; D-425) |
| Crimson | secondary critical chance | +0.25 (+0.375) | CC_rel (exalted secondaries too); not arch-guns (`W:Crimson_Archon_Shard` L54-57, U32.1.4; D-425) |
| Crimson | Ability Strength / Ability Duration | +0.10 (+0.15) | Str / duration (the Duration line is not summed under T-33 `derive`, §4.4) |
| Violet | primary Electricity | E-4.12 | element, **combines** (position per `01`, D-006); primary-slot weapons and exalted primaries, as the Crimson primary line (Decision, UNVERIFIED); not arch-guns |
| Violet | melee critical damage | +0.25 (+0.375), doubled when max Energy > 500 (Arcane Battery counts since U42) | CD_rel; the doubling is class (c) `energy_level` (maximum Energy > 500, §4.1 stat-level triggers; D-426) |
| Topaz | secondary crit chance per kill on a Heat-affected enemy | +0.01 (+0.015) per kill, max +0.50 (+0.75) per shard; resets on revive | CC_rel, class (c); not arch-guns (a "Secondary" line, as Crimson's; D-425) |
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
| Lethal Levitation (Naramon) | A +0.50 per Lifted enemy attacked by the operator, 4 stacks (+2.00), 60 s; melee included; both melee-projectile buckets | (u) | `W:Focus/Naramon` |
| Killer's Rush (Naramon) | CC_rel +0.50 melee, 40 s after an operator finisher | (u) | idem |
| Temporal Shot (Zenurik) | +1.00 headshot damage vs Temporal-Drag-slowed enemies (`sum_hs_mult` UNVERIFIED) | (u) | `W:Focus/Zenurik` |
| Hardened Wellspring; Spectral Pages (Zenurik) | Str +0.20 in a reinforced Wellspring; +0.10 per page (up to 4) | (u) | idem |
| Caustic Strike (Unairu) | armor strip 1.00 in 8 m | (u) | `W:Focus/Unairu` |
| Eroding Rapids (Vazarin, Tauron) | §5.7 | (u) | `W:Focus/Vazarin` |

### 5.11 Companion, squad and environment buffs

| Source | Bucket and value | Class | Source |
|---|---|---|---|
| Adarza Kavat Cat's Eye | CC_abs +0.60, 10 s, 20 s cooldown | (u) | `W:Cat's_Eye` |
| Smeeta Kavat Charm (crit buff) | `cc_floor` CC_min = 2.00, 30 s | (u) | `W:Charm` (floor; `W:Universal_Weapon_Bonuses` says "+200 %", overview decided floor) |
| Tenacious Bond (companion mod) | CD_abs +1.2 while companion CC ≥ 0.50 | (c) | `W:Tenacious_Bond` |
| Vigorous Swap (warframe mod) | A +1.65 after a weapon swap | (c) | `W:Vigorous_Swap` |
| Reinforced Bond (companion mod) | FR +0.60 while the companion has more than 1200 maximum shields or overshields | (c) `shield_level`; timing stat (§4.3) | `W:Reinforced_Bond` (fetched 2026-11-23) lines 12-22 |
| Hunter Synergy (Beast Claws set mod) | companion crit chance +0.30 × the primary's total CC | companion AI damage: out of scope (overview §1.3); listed because `02` names it | `W:Hunter_Synergy` (fetched) lines 11-35 |
| Tek Collateral (set mod) | CD_rel +1.00 inside the Marked Zone | (c) | `W:Universal_Weapon_Bonuses` |
| Biting Frost (Frost augment) | CC_rel +2.00 and CD_rel +1.00 vs frozen targets, not Str-scaled (the in-game description, WFCD `levelStats`: "+200% Critical Chance and +100% Critical Damage", ranks 0-3 CD +0.29 / 0.50 / 0.75 / 1.00; the wiki table's CD +2.00, `W:Biting_Frost` stats table, `Module:Mods/data` and the inspiration, is recorded in OQ-447 and D-429: Decision, UNVERIFIED) | (u) with an (a) sub-condition; as the build's own frame mod, class (a) `target_frozen` (§4.1 "The build's own items") | `W:Biting_Frost` L28-30; WFCD `levelStats` |
| Empowered Quiver (Ivara augment) | CD_rel +1.00 × Str | (u) | idem |
| Cyte-09 passive | CC_rel up to +3.00 on weak-point hits | (u) | idem |
| Provoked (warframe mod) | A +1.10 during bleedout | the frame mod carries no effect (bleedout is not a modelled player state); the user enables the buff-list entry "Provoked (bleedout)", class (u), to evaluate it (Decision) | WFCD `levelStats` "+110% Damage during Bleedout"; `W:Provoked` L1 |
| True Master's Font Damage Blessing | F +0.25 | (u) | idem |
| Crucible Overflow (Alchemy) | E[combined] +1.00 | (u) | idem |
| Unairu Initiative (Perita Rebellion) | +1.00 Impact per order on weapons, scaled like an element (total base; `01`) | (u) | idem |
| Vazarin Initiative (Perita Rebellion) | SC_rel +0.25 per order | (u) | idem |
| Harmony heavy-attack kill | SD +0.30, 30 s | (u) | idem |
| Ash passive; Lavos passive; Saryn passive | SD +0.50 (Slash only); +1.00 × Duration; +0.25 | – | idem |
| Decrees (Duviri, Descendia; Shattering Frost, Cloak and Dagger, Critical Frost, Salted Wound, Wyrmling's Aid), Iceblade of Narin blessing | mode-specific; only Shattering Frost is catalogued (§2.1); the others are out of scope | – | `W:Extra_Hit`, `W:Universal_Weapon_Bonuses` |
| Hunter set bonus | A +0.25 per piece (`09` set counting; +1.50 at 6 pieces) on companion robotic weapons, which overview §1.2 puts in scope ("Companions gain X% additional damage"; the companion AI's own attacks stay out of scope; scope and bucket by §3.2's default rule UNVERIFIED) | (a) `target_affected_by(SLA)` | `W:Hunter_Set` set bonus table |

### 5.12 Weapon passives and Incarnon perks owned here

| Item | Bucket and value | Class | Source |
|---|---|---|---|
| CO-type Incarnon perks, Cedo | C (§2.1) | (a) | §2.1 |
| Kunai Incarnon Swift Conclusion | C +2.00 below 50 % health; flat X = 70 (Kunai) / 80 (Mk1-Kunai) | (a) | `W:Kunai_Incarnon_Genesis` |
| Phenmor and Laetum Devouring Attrition; Felarx Devastating Attrition (both forms) | G, 0.50 chance of ×21 on non-crit instances | (b) | `W:Phenmor`; `W:Felarx` L144-151 |
| Laetum Overwhelming Attrition | A +4.00 per stack, max 3 stacks (+12.00), duration 10 s, `stack_timer` `shared_lose_one` ("When the buff times out, one stack is lost and the buff duration resets"); additive to base damage (Hornet Strike); applies to every later instance of the weapon whatever its own crit and status rolls; the triggering instance does not use its own new stack (CD-04); EV: E-4.9 `shared_lose_one` chain with g = 1 (TV-04-47); under `all_max` +12.00 on every instance, as the inspiration's `base_uncrit_unstatus` (D-410) | (b) `on_plain_hit`, `hit_unit` `pellet`; Xata's Whisper extra hits trigger it, because they cannot crit and their Void proc does not count (`W:Extra_Hit` L159), unless the event's Secondary Encumber proc lands on them (probability 1 − Σ_s e_s,i, E-4.9); extra hits with a forced proc (Toxic Lash) deliver a proc and do not | `W:Laetum` L147-150; `W:Extra_Hit` L159; `01` Table 4.8-A, EC-01-60 |
| Phenmor Spiteful Defilement | `sum_cd_abs` +1.00 vs targets with fewer than 3 distinct statuses (n < 3, n as for CO, `03` E-3.12); register D-067 (amended 2026-11-24) and `02` §4.3 put it in ΣCD_abs, so `02`, `04` and `08` agree (OQ-406 closed) | (a) | `W:Phenmor` ("a +1x flat bonus to critical damage, calculated after percentage modifiers, similarly to Tenacious Bond"; counts distinct types) |
| Phenmor Lingering Judgement | `sum_hs_mult` +0.50 for 8 s after 2 headshots within 2 s | (b) | `W:Phenmor` |
| Braton Incarnon multishot-pellet damage; Torid Plentiful Mayhem | G (§3.2) | (b) | §3.2 |
| Torid Incarnon last-shot multishot | MS +3 on the last shot of a magazine | (b) | `F:weapon` §16 |
| Weapon zoom levels | the zoom level's crit chance, crit damage or headshot bonus, class (b) `while_aiming`; zoom level selectable (default highest under `all_max`) | (b) | D-406 |
| Prelude of Might-type perks ("+X base crit damage multiplier when CC < θ_P": Braton Incarnon θ_P 0.50, Furis Incarnon 0.40) | `cd_base_cond` (CDM0c with threshold θ_P, `02` E-2.5 and its CDM0c table; not CDM0+) | (a) | `F:mods` §9; `02` E-2.5 |
| Dread Incarnon Hitman's Opportunity | flat X = +70 on every attack of both forms, the uncharged shot included (§5.13 "Per-perk attack filters", rule 1); C +1.00 below 50 % health (§2.1); on the multiplying Incarnon form (row 36) the term multiplies B_ref, not B' (E-4.3 `cond_flat_excluded`; Decision, UNVERIFIED, OQ-442) | –; (a) | `W:Dread_Incarnon_Genesis` (fetched 2026-11-23) lines 46-52 |
| Strun Incarnon Blazing Barrel | `MS0+` +0.05 per stack, 5 stacks ("adds 0.25 pellets to the base Multishot of both forms when fully stacked") | (b) `on_fire`, `max_stacks` 5, `duration = none`, `reset_on = (on_reload, 1)` | `W:Strun_Incarnon_Genesis` lines 61-73 (L73: "lost upon reloading"; no duration stated); `02` MS0+ |
| Gotva Prime passive | after a hit that applies ≥ 1 status: 0.15 chance that the next hit's CC is **set** to 3.00 (`02` E-2.4 CC_set; ignores every other crit-chance modifier; Vigilante can still raise the tier); several statuses in one hit do not raise the chance | (b) `on_status(any)`, `consume_on = next_shot` | `W:Gotva_Prime` (fetched 2026-11-23) lines 10-15 (15 % confirmed by DE); the inspiration sets the CC of the triggering hit itself (D-424) |
| Sagek Prime passive | after a critical hit: 0.06 chance that the next shot's SC is **set** to 5.00 (`02` E-2.11 SC_set; 5 procs; ignores every other status-chance modifier; Encumber triggers once); the chance persists through misses | (b) `on_crit`, `consume_on = next_shot` | `W:Sagek_Prime` (fetched) lines 7-12 |
| Arca Titron Slam Capacitor | A +2.50 per charge, max 5 charges (+12.50), on slam attacks of Arca Titron only (gate `slam`: `07`'s flag `slam`, set on its kinds slam and heavy_slam; heavy_slam membership UNVERIFIED (Decision: included); Slam-typed stance entries, which `07` §7.1 excludes from single-target damage (`07` OQ-710), would use the charges without consuming them); additive to base damage (Pressure Point, Arcane Fury), multiplicative with `M_slam` (Seismic Wave, Nira's set; `W:Arca_Titron` L30); the +2 m range per charge matters only to the multi-target mode (TV-04-48) | (c) `on_kill` (kills with the weapon except direct slam kills; DoT kills, slam DoTs included, grant charges); charges never expire, a slam attack consumes them, and stance combo slams use them without consuming; kills are external (CD-11, §4.1), so every slam uses the class (c) stack count m_e (5 under `all_max`, the user value under `simulated`, 0 under `none`); not modelling consumption between slams is a Decision (UNVERIFIED) | `W:Arca_Titron` L27-35; `W:Melee` L183 ("base damage instead of Slam Damage"); `01` Table 4.8-A; `07` E-7.32 |
| Melee Genesis Incarnon form (evolution I of every melee Incarnon Genesis) | A +1.00 ("+100% Melee Damage" joins A by the default rule of §3.2; `07` OQ-720); `form_scope` incarnon; the +20 % sprint and parkour speed have no damage effect | – (state T-44, `07` E-7.46) | `W:Melee_Combo` L247; `07` §9.10; register D-710 (`07`: the inspiration applies no form bonus) |
| Innodem, Praedos, Thalys Incarnon form (native) | AS +0.40 ("+40% Attack Speed", additive with the other attack-speed sources, UNVERIFIED, `07` OQ-720; timing stat, §4.3); `form_scope` incarnon; +3 range has no damage effect | – (T-44) | `W:Melee_Combo` L245; `W:Innodem` L14, `W:Praedos` L14, `W:Thalys` L14; `07` §9.10 |
| Ruvox Incarnon form | M_as 0.65 ("−35% Max Melee Attack Speed", "multiplicative to all other attack speed buffs"; `07` E-7.2; no +0.40); base conversion `convert_base(IMP → PUN, 1.00)` (`01` E-1.13; the Ruvox base is pure Impact, so the hook's add-not-overwrite rule equals an overwrite; its Heavy Slam Attack is Blast and keeps its type); `form_scope` incarnon | – (T-44) | `W:Ruvox` L53, L54, L58 |
| Furax Incarnon form | ΣHAE +0.90 on heavy slams only (`07` E-7.16; the Heat damage field left by its heavy slams has no data attack, `Module:Weapons/data` lists only Normal, Slam and Heavy Slam Attack, and is not modelled); `form_scope` incarnon | – (T-44) | `W:Furax_Incarnon_Genesis` L33 |
| Shockwave Synergy (Praedos, Ruvox evolution III) | combo gain g⁺ = 4 per normal slam instance, not on heavy slams (`07` E-7.13); `form_scope` any | – | `W:Praedos` L72; `W:Ruvox` L83 |
| Nimble Scythe (Thalys evolution III) | combo gain g⁺ = 5 once per slide input, on its first strike that hits (`07` E-7.13); `form_scope` any | – | `W:Thalys` L91 |
| Ack & Brunt Templar's Wrath, Shieldmaiden's Rush (evolution II, one of the two) | flat X = +150 each, flag `stance_exempt` (§4.2; `07` E-7.20 X⁰: not multiplied by the light stance multiplier S_j); Templar's Wrath also ΣHAE +0.70 with Armor over 450 ((c) `armor_level`, §4.1 stat-level triggers); Shieldmaiden's Rush's combo chance while blocking has no effect here (blocking is not modelled) | –; (c) | `W:Ack_&_Brunt_Incarnon_Genesis` L48, L49, L55, L112 ("not affected by Stance multipliers"); `07` D-709 |
| Battacor Secondary Fire charge multiplier | G ×n_ch (§3.2) | – (schedule state) | §3.2; `W:Battacor` L38 |
| Sybaris Incarnon Blazing Barrel; Stug Incarnon Blazing Barrel | MS +0.05 per stack (ΣMS, additive with Split Chamber), max 10 (+0.50) | (b) `on_fire` (hits not required), `duration = none`, `reset_on = (on_reload, 1)` | `W:Sybaris_Incarnon_Genesis` L58-67; `W:Stug_Incarnon_Genesis` L49-60 |
| Latron Incarnon Riddled Target | MS +0.25 per stack (additive with Split Chamber), max 4, 8 s, `stack_timer` `independent` | (b) `on_status(PUN)` | `W:Latron_Incarnon_Genesis` L54-62 |
| Dera Incarnon Paragon Essence | FR +0.05 per stack (additive with Speed Trigger), max 6, 5 s, `independent`; timing stat with a random trigger (§4.3) | (b) `on_status(any)` | `W:Dera_Incarnon_Genesis` L57-64 |
| Felarx Mounting Momentum | FR +0.10 per shell loaded by the latest reload, `max_stacks` min(99, modded magazine); lasts until the next reload starts; timing stat | (b) `on_reload`, gain g = the shells that reload loads (n_load of `06` E-6.9; the magazine for a reload from empty), `reset_on = (on_reload, 1)`, applied before the reload's own gain (E-4.8); a deterministic schedule trigger (`06` §5.9) | `W:Felarx` L102-108 |
| Ready Retaliation (Boar, Burston, Dual Toxocyst, Lex, Miter Incarnon +1.00; Sybaris Incarnon +0.60; Phenmor +1.00 for 6 s) | RL on the reload that starts from an empty magazine (`06` §5.9 counts it for that reload's own T_rel; the Boar page's note that the bonus first applies at the end of that reload, L73, is UNVERIFIED, OQ-448); Phenmor also on reloads that start within the 6 s; timing stat | (b) `on_reload_from_empty`, a deterministic schedule trigger | `W:Boar_Incarnon_Genesis` L68-74; `W:Burston_Incarnon_Genesis` L75-77; `W:Dual_Toxocyst_Incarnon_Genesis` L73-75; `W:Lex_Incarnon_Genesis` L78-80; `W:Miter_Incarnon_Genesis` L74-76; `W:Sybaris_Incarnon_Genesis` L81-83; `W:Phenmor` L87-91 |
| Vectis Incarnon Lone Enforcer | MS +0.25 | gate: no enemy within 5 m, i.e. T-27 distance > 5 m on the single target, never assumed (§4.1 stat-level triggers; as Range Advantage, §5.3) | `W:Vectis_Incarnon_Genesis` L68-71 |
| Burston Incarnon Forceful Finality | MS0+ +5 ("added before mods") on every shot of the magazine's final burst (the burst that holds `06`'s last-shot mark); normal form only (L57) | – (gate `final_burst`: the shots of the burst that holds `06`'s last-shot mark; schedule-driven in every mode, as the first/last-shot factors, §4.3) | `W:Burston_Incarnon_Genesis` L50-57 |
| Reaver's Rapture (Burston Incarnon max 5, Sybaris Incarnon max 4) | A +0.20 per stack (additive with Serration) | (b) `on_full_burst_hit` (§4.1), `duration = none`, `reset_on = (on_reload, 1)`; Burston: normal form only, the stacks reset when the form is activated (L97) | `W:Burston_Incarnon_Genesis` L90-97; `W:Sybaris_Incarnon_Genesis` L105-112 |
| Kunai Incarnon Accelerating Volley | FR +0.20 per stack (additive with Gunslinger), max 5, 0.5 s, `independent`; timing stat | (b) `on_fire`, a deterministic schedule trigger: under `simulated` the stacks follow the schedule as `06` §5.9's reload triggers do, the interval after shot i reading the stacks after shot i's own trigger (Decision) | `W:Kunai_Incarnon_Genesis` L102-107 |
| Zylok Incarnon Mauler's Magazine | CDM0+ +1.00 per stack, max 2, `duration = none` | (b) `on_reload_from_empty`; the stacks are lost on a reload from a partial magazine (L67), which a schedule of reloads from empty never makes (not modelled, Decision) | `W:Zylok_Incarnon_Genesis` L60-67 |
| Sicarus Incarnon Feigned Retreat | A +0.40 vs targets below half health (additive with Hornet Strike); the page says the bonus ignores the perk's own flat X (L56), which is not modelled: it multiplies B' like every A term (Decision, UNVERIFIED, OQ-448) | (a) `target_health_below(0.5)` | `W:Sicarus_Incarnon_Genesis` L49-56 |
| Sicarus Incarnon King's Gambit | M_cc factor 0 on bodyshots (bs_i = 1, `02` E-2.4: "x0 Critical Chance on Bodyshots", "multiplicative with all sources of Critical Chance"; a CC_set override still applies, Crystallize); ΣCC_WP +1.50 (additive with Pistol Gambit) | – (per instance, `02` E-2.4) | `W:Sicarus_Incarnon_Genesis` L58-67 |
| Vasto Incarnon Reaper's Plenty | infinite ammo for 2 s (the infinite-ammo state of `06` §5.9); normal form only (L117) | (b) `on_headshot`; a timing effect with a random trigger: under `simulated` the class (c) uptime u_e (§4.3, `06` §5.9), as Brain Storm (§5.3) | `W:Vasto_Incarnon_Genesis` L112-117 |
| Laetum Lethal Rearmament | RL +0.30 per stack, max 3, 12 s, `shared_lose_one` (L92); the normal form's reloads and the switch into the form (L91); timing stat | (b) `on_headshot` | `W:Laetum` L87-92 |
| Cestra Incarnon Steadfast Grit | M_cdf ×3 for 6 s ("x3 Critical Damage"; the form M_cdf is UNVERIFIED, OQ-448) | (c) `on_shield_break` (the player's shield or overguard, L53) | `W:Cestra_Incarnon_Genesis` L47-53 |
| Cestra Incarnon Fortress Salvo | MS +0.80 | (c) `armor_level` (armor over 450) | `W:Cestra_Incarnon_Genesis` L55-58 |
| Furis Incarnon Stormburst | MS0+ +0.40 per stack ("+0.4 Multishot": a flat count, UNVERIFIED, OQ-448), max 3, 2 s, `independent` | (b) `on_hit` with `trigger_cond = target_affected_by(ELE)` (§4.2) | `W:Furis_Incarnon_Genesis` L58-61 |
| Dual Toxocyst Incarnon Fevered Frenzy | MS +0.05 per stack (additive with Barrel Diffusion), max 20, `duration = none` ("remains active until the end of the mission") | (c) `on_ability_cast` | `W:Dual_Toxocyst_Incarnon_Genesis` L60-67 |
| Onos Incarnon Sequential Skullbuster | `sum_hs_mult` +0.30 per stack, max 4, `duration = none`; normal form only (§Bugs L159) | (b) `on_weak_point_hit`, `reset_on = (on_miss, 1)` (U35.5.3 fix, L205); a direct hit that is not a weak-point hit also breaks the sequence, which T-03's single part never mixes with weak-point hits (on another part the trigger never fires) | `W:Onos` L134-137, L159, L205 |
| Onos Incarnon Impaler's Ferocity | A +2.00 for 10 s (additive with Hornet Strike) | (c) `external` (a punch-through hit) | `W:Onos` L139-143 |
| Onos Incarnon Devastation Cascade | CC_rel +0.05 and CD_rel +0.05 per stack (additive with mods), max 50, on the fully charged blast only ("Incarnon Form Charge Attack" and its radial); no expiry or consumption stated (UNVERIFIED, OQ-448) | (c) stack count m_e (user input, default 50): the hits that build it (the form's charge-up beam, data attack "Incarnon Form Held Damage", and its DoT ticks, L147, L150) belong to another data attack than the blast they raise, which the engine does not run with it (Decision, UNVERIFIED) | `W:Onos` L145-150 |
| Angstrum Incarnon Paladin Virtue; Atomos Incarnon Paladin Virtue | CDM0+ +0.50; +1.00 | (c) `energy_level` (Energy Max over 700) | `W:Angstrum_Incarnon_Genesis` L54-57; `W:Atomos_Incarnon_Genesis` L47-50 |
| Stug Incarnon Overcharge Blast | ΣRadius +0.50 (`06`; no direct damage factor) | (c) `energy_level` (Energy Max over 700) | `W:Stug_Incarnon_Genesis` L62-65 |
| Destreza Incarnon Piercing Stature | SC_rel +0.20 per stack (additive with Melee Prowess and Weeping Wounds), max 5, 6 s, `independent` (stated: "the oldest one is replaced", L81); the perk's flat X is 0, as is Weighted Impetus's (L71, L82; §5.13 "Per-perk attack filters", rule 3) | (b) `on_status(PUN)` | `W:Destreza_Incarnon_Genesis` L73-81 |
| Okina Incarnon Synergist Surety | A_sd +0.08 (Okina) / +0.06 (Okina Prime) per stack, max 5, 10 s, `independent`; the perk's flat X, like Seeing Red's, reaches only the spectral daggers (L123; §5.13 "Per-perk attack filters", rule 3) | (b) `on_crit` | `W:Okina_Incarnon_Genesis` L64-69 |
| Ruvox Incarnon Lethal Impetus | AS +0.15 per stack, max 3, 15 s, `independent`; timing stat | (c) `on_kill` | `W:Ruvox` L68-71 |
| Innodem Incarnon Swooping Lunge | A +0.50 per stack (additive with Pressure Point), max 3, 10 s, `independent` | (c) `on_melee_kill` (airborne; form-projectile and Slash, Heat and Toxin status kills count, L115) | `W:Innodem` L110-115 |
| Braton Incarnon Daring Reverie | conditional flat X +30 (Braton) / +22 (Mk1-Braton) / +34 (Braton Vandal) / +38 (Braton Prime) on top of the unconditional flat (§5.13), and AE +0.50 | (c) `external` (a channeled ability active and draining energy, L60) | `W:Braton_Incarnon_Genesis` L51-60 |
| Paris Incarnon Deadly Pace | FR +0.80 (additive with Speed Trigger); timing stat | (c) `external` (sprint speed ≥ 1.1: the description says 1.2, the page note 1.1) | `W:Paris_Incarnon_Genesis` L49-58 |
| Paris Incarnon Vicious Promise | CC0+ +0.40 and CDM0+ +2.00 | (a) `target_undamaged` (§4.1) | `W:Paris_Incarnon_Genesis` L96-103 |
| Anku and Skana Incarnon Guardian's Promise | ΣHAE +0.80 (`07` E-7.16; Ack & Brunt Templar's Wrath's +0.70 is in its own row above) | (c) `while_overshields` | `W:Anku_Incarnon_Genesis` L49-52; `W:Skana_Incarnon_Genesis` L41-44 |
| Sibear Incarnon Thane's Wrath (armor part) | conditional flat X +40 on top of the unconditional +20 (§5.13) | (c) `armor_level` (armor over 450) | `W:Sibear_Incarnon_Genesis` L48-51 |
| Obex Incarnon Armored Finisher (finisher part) | Σ finisher +0.80 (E-4.17; additive with Finishing Touch); the flat X of both Obex evolution II perks "does not function" (L48, L57): X = 0 (§5.13 "Per-perk attack filters", rule 3; Decision, UNVERIFIED, OQ-449) | (c) `armor_level` (armor over 450); finisher mode (§7.2) | `W:Obex_Incarnon_Genesis` L41-58 |
| Bo Incarnon Stalwart Oak (armor part) | no damage effect (parry angle; combo chance while blocking, blocking not modelled) | – | `W:Bo_Incarnon_Genesis` L43-48 |
| Flashing Bleed (Furax and Bo Incarnon 0.40; Magistar Incarnon 0.50) | an Internal Bleeding-type source of `02` E-2.15: one forced Slash proc with chance 0.40 / 0.50 on an instance that carries ≥ 1 Impact proc and no other Slash proc, rolled at most once per instance (`W:Magistar_Incarnon_Genesis` §Bugs L123-125); no fire-rate doubling (melee weapons have no `06` fire rate; none stated, UNVERIFIED, OQ-448); `form_scope` any | (b) | `W:Furax_Incarnon_Genesis` L98-100; `W:Bo_Incarnon_Genesis` L91-93; `W:Magistar_Incarnon_Genesis` L83-85, L123-125 |
| "With Melee Weapon Equipped" lines: Anku and Magistar Incarnon Edge of Justice (AS +0.40, timing stat); Furax and Hate Incarnon Swordsman's Flourish (p_acc +1.00, `07` `combo_acc`) | unconditional: the condition only excludes quickswap melee attacks (L46-47 of the Anku page), and the engine evaluates the held melee weapon (`07` schedules no quick melee), so it always holds (Decision); Bo Incarnon's line is not applied ("Combo count is unaffected by the evolution's +100% Combo Count Chance", known bug, `W:Bo_Incarnon_Genesis` L117) | – | `W:Anku_Incarnon_Genesis` L40-47; `W:Magistar_Incarnon_Genesis` L51-54; `W:Furax_Incarnon_Genesis` L53-62; `W:Hate_Incarnon_Genesis` L46-52 |

The rows from Sybaris and Stug Blazing Barrel on were added in spec round B (2026-12-02) from the cached perk tables;
a value per variant column is listed where the page has several, and a stack timer the page does not state is
`independent` (Decision, UNVERIFIED, OQ-448). Not catalogued, so excluded by the §5.3 data-build rule: the
extra-combo lines of Dual Ichor, Okina (Seeing Red), Sibear and Skana, which add combo points per hit on a target in a
given state (`07` E-7.13's perk gain g⁺ has no target condition), and Ruvox's impaled-target perks (Brutal
Efficiency, Vulnerability Serum, `W:Ruvox` L118-125: the impaled state of its heavy slams is no modelled target
state).

### 5.13 Values other documents delegate to this catalogue

| Item (requesting document) | Value, bucket | Class, gate | Source |
|---|---|---|---|
| Paracesis innate Sentient bonus (`01` §4.12) | F +0.07 / 0.13 / 0.20 / 0.27 / 0.33 / 0.40 / 0.47 / 0.53 / 0.60 / 0.60 at weapon ranks 31-40, vs Sentient only; additive with Roar and the Sacrificial set | – (rank input) | `W:Paracesis` lines 15-40 |
| Sacrificial Steel and Sacrificial Pressure, Sentient part (`01` §4.12) | F vs Sentient, v = the data's factor − 1 (PE and WFCD `levelStats`, `Module:Mods/data`: "x1.33 Damage to Sentients" at rank 10, v = 0.03·(r + 1), 0.33; the wiki tables' set-level-1 column shows ×1.32); the set multiplies v by 1.25 (one mod at rank 10: F +0.4125, the page notes' "+41.3%"), not the whole factor; the set-level-2 column (×1.65 = 1.32 × 1.25) is not used (Decision, UNVERIFIED, OQ-415) | – | `W:Sacrificial_Pressure`, `W:Sacrificial_Steel`, `W:Sacrificial_Set` ("Increases the effects of both mods by 25%") |
| Summoner's Wrath aura (`01` §4.12) | F +0.75 for companion and summon damage only ("additive to Faction Damage Bonuses"); in this engine only companion robotic weapons (UNVERIFIED, `01` OQ-114) | – | `W:Summoner's_Wrath` lines 12-29 |
| Conditional Incarnon flat perks (`01` lines 73, 229) | X with a per-perk attack filter (the "Per-perk attack filters" below; on a melee weapon the form part is the field `form_scope`, §4.2, `07` E-7.46) and a condition class: unconditional perks `–`; "+X while Overshields" (c) `while_overshields`; Lex Prime "+80 for 8 s on Shield Break" (c) `on_shield_break`; Dread Hitman's Opportunity +70 (§5.12); the condition list is open: any §4.1 trigger with its class (Boar and Lato Reified Bane `on_reload_from_empty` (b), one stack without expiry, lost only on a manual reload of a non-empty magazine, which a schedule of reloads from empty never makes, `W:Boar_Incarnon_Genesis` L49-56, `W:Lato_Incarnon_Genesis` L59-67; Soma Fresh Havoc `on_reload_from_empty` (b), max 2 stacks without expiry, `W:Soma_Incarnon_Genesis` L91-98; Paris Striking Succession `on_hit` (b), +15 per stack, max 4, 3 s, `shared_lose_one`, `W:Paris_Incarnon_Genesis` L111-116; Sibear Thane's Wrath +40 and Braton Daring Reverie +Y, §5.12) | per perk | perk tables (`F:mods` §9, `DS:wiki` §3); tier choice `09` |
| Shattering Impact (`05` §9.4) | `rank + 1` base-armor points (6 at rank 5) per melee hit whose quantized Impact is > 0 (proc not required); gate: melee hits; not Archons or Commandeered Primes | –; `ability_source` false (mod) | `W:Shattering_Impact` lines 2-35 |
| Amalgam Argonak Metal Auger (`05` §9.4) | 6 base-armor points per dagger damage instance, status ticks of dagger procs included; additive with Shattering Impact | –; `ability_source` false (weapon) | `W:Amalgam_Argonak_Metal_Auger` lines 9-35 |
| Polarize (`05` E-5.10) | 400 × Str shield then armor points per pulse (`05` P_pts) | (u); `ability_source` true (§4.2) | `W:Armor` L438-440 via `05`; `W:Polarize` (fetched) line 23 ("Shields must be completely drained … before a new Polarize cast can deplete armor") |
| Sharpened Claws (`05` §9.6) | armor strip +1.20 (rank 3) of total armor, additive with Corrosive Projection, once per target; gate: not Kuva Liches | (u) companion; `ability_source` false | `W:Sharpened_Claws` lines 12-30 |
| Hydroid passive (`03` corr_strip c₁, `05` E-5.12) | scenario flag `armor_hydroid`: first Corrosive stack strips 0.50 instead of 0.26 | (u); `ability_source` false (passive) | `05` E-5.12; flag proposed in `05` OQ-523 |
| Archon Continuity, Archon Vitality (`03` EC-03-60, `02` D-204) | add Corrosive (Toxin abilities) or extra Heat procs to **ability** procs and exalted-weapon instances only; never to ordinary weapon instances | – | `W:Archon_Continuity`, `W:Archon_Vitality`; `02` D-204 |
| Strun Incarnon stack condition (`02` §4.1 MS0+, EC-02-09) | §5.12 | (b) | §5.12 |
| Gotva Prime `crit_after_status`, Sagek Prime passive (`02` E-2.4 CC_set, E-2.11 SC_set, EC-02-79) | §5.12 | (b) | §5.12 |
| Latron Incarnon Flensing Spikes (`05` E-5.10 s_pun, `03` EC-03-72) | armor strip s_pun = 0.20 of total armor per live Puncture stack n_PUN before the instance (`03` §6.3), in Σ_add, additive with the ability strips (§5.7) | –; `ability_source` false (Incarnon perk) | `W:Latron_Incarnon_Genesis` L99-105 |

**Per-perk attack filters** (Decisions, UNVERIFIED, OQ-449). The flat X of a selected Incarnon perk, under its
condition from the row above, reaches:

1. By default, every attack of the weapon in every form the perk covers (both forms unless its page or a §5.12 row
   limits it to one; on a melee weapon the field `form_scope`), whatever the attack's charge state, as the
   inspiration's `addDmgToBase` does (`min.pretty.js@7bb6` L13206-13218). On bows this includes the uncharged shot,
   which no page names: Paris Deadly Pace, Guardian's Might and Striking Succession (`W:Paris_Incarnon_Genesis`
   L49-68, L111-116), Dread Hitman's Opportunity and Stalker's Resentment (`W:Dread_Incarnon_Genesis` L46-60;
   Stalker's Resentment "Affects both regular and Incarnon forms", L60), Miter Swift Sawblades and Plentiful
   Mayhem's +57 (`W:Miter_Incarnon_Genesis` L48-57).
2. Stug Blazing Barrel (+175) and Overcharge Blast (+300) reach every attack of both forms, "Incarnon Form Bounce
   Explosion" included: the page raises "the embed DoT and explosion" by the flat and does not name the bounce
   explosions (`W:Stug_Incarnon_Genesis` L42, L55-57, L68-70). The flat is added once per instance and no blob
   stack count multiplies it ("only applied once ... regardless of the number of stacks", L55, L68).
3. A flat its page documents as not working: Obex Balanced Stagger and Armored Finisher ("Bonus base damage does not
   function", `W:Obex_Incarnon_Genesis` L48, L57) and Destreza Weighted Impetus and Piercing Stature ("Bonus base
   damage is not applied to the melee or the spectral rapiers", `W:Destreza_Incarnon_Genesis` L71, L82) have X = 0
   on every attack; Okina and Okina Prime Seeing Red and Synergist Surety ("give base weapon damage instead of base
   melee damage, which do not affect Okina but do affect the spectral daggers", `W:Okina_Incarnon_Genesis` L123,
   §Bugs) have X only on the spectral daggers, the attacks "Spectral Dagger" and "Spectral Dagger Explosion" of
   §3.4 rule M3a (effect field `attack_gate` = `mproj_mode(universal_only)`, §4.2), and 0 on every other attack.
   The perks' other lines are unaffected. The bug notes record observed game behaviour, which overview §1.4 puts
   above the perk's description; the inspiration has no data for these weapons (D-427).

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
| Resupply (Cyte-09) | 0.25 × Str | chosen element, forced | ×2 for sniper rifles | yes | no | n/a | no | not battery weapons | idem |
| Silken Stride (Oraxia) | 0.40 × Str | TOX, forced | ×2 while wall latching | yes | no | n/a | no | – | idem |
| Demonium rune (Uriel passive) | 0.30 × Str | HEA, forced | – | yes | no | no | no | – | idem |
| Gastroparesis (augment) | 0.15 per enemy consumed | GAS, forced | – | yes | no | no | no | – | idem |
| Sangodae (Narin passive) | 0.50 | COL, forced | – | yes | no | no | no | also her abilities (out of scope) | idem |
| Reconifex Active Reload | 0.25 | HEA, forced | – | Reconifex only | – | – | – | – | `W:Extra_Hit` §Weapon Effects |
| Primary Debilitate | 0 (no damage) | one component of the re-applied combined status, forced | – | primaries | – | – | – | – | idem (§6.5) |
| Melee Duplicate | special (§6.4) | full copy | – | – | – | melee | – | – | idem |

"n/a" (Resupply, Silken Stride on melee) is the wiki's entry; the engine treats it as "no". Exalted weapons are not a
column of the wiki table: Xata's Whisper and Toxic Lash apply to them as "all equipped weapons" (Decision); the
others do not (UNVERIFIED). Strength is the caster's (§4.4). T-15 and T-16 enter final values of p_xh (Toxic Lash's
×2 for melee is applied by the engine, overview T-16).

### 6.2 Damage

```text
E-4.13  Extra hit of source e on a parent instance (refines E-14; W:Extra_Hit §Damage Calculation)
  H_w   = Σ_t W_t(k)                         parent weapon side (E-12): q_t, Y with its CO term, (1 + F), G, Part, c_k
  XH_e  = H_w · p_xh,e · (1 + F) · (Part if e = Xata's Whisper, else 1)
  one damage instance of type e_xh; enemy side E-12 with that single type (Xata: Void type modifier, armor applies)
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

  Source: `W:Xata's_Whisper` §Tips line 48: a 100-damage gun with Thermite Rounds, Rime Rounds, Stormbringer and
  Primed Bane: detonation `0.3 × 100 × (1 + 0.55)^2 = 72.075`, then Xata's Whisper deals
  `0.26 × 72.075 × (1 + 0.55) × (1 + 0.6 + 0.6 + 0.9) = 90.04` ("the Faction Damage Bonus is applied yet again, and
  the Elemental Damage Bonus is applied even though Blast detonations don't scale off Elemental Damage Bonuses").
  The factor is the weapon's whole elemental bonus (3.1 here, Electricity included), not the bonus of the mods that
  form Blast (TV-04-19). Faction thus applies three times. EV omits it unless a Blast detonation rate is available
  from `03` (D-071).

```text
E-4.14  Status and DoT of an extra hit
  Xata's Whisper: VOI proc with probability SC of the parent pellet (no forced proc)
  forced sources: one proc of e_xh per extra hit
  DoT of that proc: the proc of 03 §9.8, which is the single definition (this line only restates it):
     seed S_p = XH_e (no "+1": a = 0 in 03 E-3.5; OQ-413)
     X_p  = 03 E-3.4 for type e: K_e · (1 + E^dot_e) · (1 + F) · (1 + A_sd + A_sd,e) · V_sd,p
            E^dot_e = elem_dot_sum[e] (01 E-1.15): the elemental sources of e on the weapon whose dot_scaling is true
                      (03 §9.3), combined into a secondary element or not; buffing-field elements and Sentient
                      Incision are excluded, and an already-combined bonus (Nourish Viral) is not a Toxin bonus
                      (W:Extra_Hit §Notes)
            V_sd,p  = status-damage vulnerability live when the proc is created, snapshotted (Burning Hate,
                      Pageflight, custom vuln_status_damage; 03 §9.4; Burning Hate row of §5.3 here)
     tick of a single proc at τ = S_p · X_p · M_tick(τ), times M_OG,p when it lands on overguard (03 §9.4, 05)
     HEA (Demonium, Resupply, Reconifex): the proc joins or ignites the Heat episode, and the Heat inherit rule
            overrides its tick-level elemental and faction factors (03 §10.1, §10.3; 03 OQ-332)
  tick count: N = floor(6·(1 + SD_p) + ε), SD_p = SD + SD_e of the parent weapon (03 E-3.1); SD already contains
            Saryn's passive +0.25 when Saryn is the frame (§5.11, D-037; it applies to every status of the build,
            Toxic Lash procs and the weapon's own procs alike), so the passive is never added a second time here
```

Faction therefore applies twice on the extra hit and three times on its DoT (`W:Extra_Hit` §Notes, "triple-dip").
Worked check (`W:Extra_Hit` §Notes): 100 base, Infected Clip +0.90, Toxic Lash 0.30 → `XH = 100 × 1.9 × 0.3 = 57`,
tick `57 × 1.9 × 0.5 = 54.15` (TV-04-11). Burning Hate covers these procs like any other ("Status Damage from all
sources", §5.3): a Toxic Lash proc created after a Hate hit ticks for `54.15 × 2.2 = 119.13` (TV-04-11). Overview
E-14's tick line and `08` E-8.11 ("the E-14 tick") restate this value; where a restatement omits V_sd,p or M_tick(τ),
`03` §9.8 governs.

### 6.3 Expected value

EV per parent pellet in scope (§6.1), of a direct or radial instance on the target or a merged beam tick (§6.2):
`E[XH_e] = E[H_w] · p_xh,e · (1 + F)` (· E[Part] factor for Xata); the extra hit's enemy side
uses the target-state expectations of overview section 4.2 at the parent's time. Forced-proc extra hits add `1` proc
of `e_xh` per parent pellet to `λ_(e_xh)`; Xata adds `SC` Void procs per pellet.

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
            extra hits of that ability per parent 1 + p_dup · P(k = 1), and the duplicated one has the expected value
            p_dup · P(k = 1) · XH_e(k = 1), the extra hit of a tier-1 parent (not p_dup · P(k = 1) · E[XH_e])
```

Tier-1-only triggering is also implied by the page's optimal-crit formula `CC = (3·CM − 4)/(2·CM − 2)`, which holds
only if orange and red crits do not trigger (`F:melee` §7 derivation).

Bug (game behaviour, implemented): with Toxic Lash or Xata's Whisper active, a tier-1 crit duplicates the **extra
hit** of the ability in the earlier ability slot instead of the melee hit, and no duplicate of the melee hit occurs
(`W:Melee_Duplicate` §Bugs line 41: "will duplicate the extra damage instance coming from these abilities rather than
the original melee hit"; `W:Extra_Hit` §Bugs line 158: "a critical hit creates two Xata's Whisper or Toxic Lash
instances but no Duplicate"). The engine takes the slot order from a scenario input (default: the extra-hit ability
listed first in the user's buff list; OQ-419). Neither page gives the duplicate's damage or proc; "two ... instances"
is read as two equal instances of the ability, so the duplicate repeats the copied extra hit's value and status rule
(E-4.15 bug path; Decision, UNVERIFIED, OQ-419; TV-04-28; `08` TV-08-28 uses the same value).

### 6.5 Primary Debilitate

When a combined status with 10 live stacks is applied again by the weapon, a 0-damage extra hit forces one proc of
one of its two components (each with probability 1/2, Decision as inspiration JS L10621-10639). Because the proc comes
from an extra hit, its Heat, Toxin and Electricity DoTs triple-dip faction (`W:Extra_Hit` §Weapon Effects). The seed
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

---

## 7. Stealth and finishers

### 7.1 Stealth damage bonus on melee hits (T-08)

```text
E-4.16  Stealth (normal melee attacks; overview E-12)
  SDB = 1 + 0.2·min(rank, 30)                       (W:Stealth §Stealth Damage Bonus, lines 37-49)
  c_k = 1 + SDB + k·(h·CDM − 1)                     non-crit k = 0: 1 + SDB = 8 at rank 30
  DoT seeded by such a hit inherits c_k (E-13; W:Damage_over_Time §DoT Damage Scaling)
```

- Conditions (class (c) under `simulated`, true under `all_max` only when T-08 is on): unalerted, blinded, Silenced,
  finisher-stunned targets or an invisible player; 3 s cooldown after being revealed (`W:Stealth`). T-08 is the
  switch; when T-08 is off no stealth term exists.
- Ranged weapons: no stealth bonus. Exodia Contagion's projectile is affected (`W:Exodia_Contagion` §Interactions).
- Rank-40 weapons: `W:Finisher` (lines 102-106) gives `SDB = 1 + 0.15·rank`, the same 7 at max rank; its valence
  example (Kuva Shildeg rank 18, `1 + 3.7`) uses it. The overview formula differs for rank-40 weapons below rank 40;
  proposed amendment in OQ-407. The Simulacrum does not apply SDB unless enemy AI is enabled (`W:Finisher` line 115).

### 7.2 Finishers (optional mode)

Finishers are not part of the default DPS metric (they need crowd control; `F:melee` §9 recommendation). The overview
toggle T-34 (finisher mode: off / ground / stealth / back / front / universal; OQ-437) selects them; ground finishers
are performed on a knocked-down target (`07` §9.11 table 9-E).
For that mode (`07` owns its schedule and the class multipliers M_class of `W:Finisher` §All Finishers):

```text
E-4.17  Finisher instance (ground, stealth, back, front, universal)
  W_fin = Σ_t q'_t · Y · (1 + F) · G · (1 + Σ finisher) · M_class · (1 + SDB + k·(h·CDM − 1)) · M_valence
  q'_t  : composition with every elemental E_t and physical P_t bonus halved ("Elemental and Physical damage mods
          only apply half of their bonus before being converted", W:Finisher; UNVERIFIED form), computed by
          E-2 with the halved bonuses and quantized by E-3 on the 1/32 grid (Decision, UNVERIFIED, OQ-437)
  damage type FIN (true; ignores armor); ground finishers deal Finisher damage and do not proc status
  Σ finisher: Finishing Touch 0.60, Covert Lethality 1.00 (additive: "+160 %"), riven Finisher Damage
  M_valence = 0.5 for weapons with a valence (progenitor) bonus (bug, W:Finisher §Bugs line 622), else 1
  crit term: the Stealth page form (Decision); the Finisher page writes (1 + SDB + Critical Multiplier) (OQ-407)
```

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
  D = 1.2                                 (constant since Hotfix 44.1.3, 2026-10-22; dispositions retired)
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

The same per-trait conversion is the inspiration's (`showRiven`, JS L7273-7340: combo duration, initial combo, range
and punch through raw; faction rows `v − 1`; everything else `v/100`; `I:stat` §1). TV-04-27. Worked check: Rifle Critical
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
| Impact / Slash | 0.013333 | 0.013333 | 0.013333 | 0.01 | 0.0133 |
| Puncture | 0.01333 | 0.01333 | 0.01333 | 0.01 | 0.0133 |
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

Spliced traits (always positive): Blast, Corrosive, Gas, Magnetic, Radiation, Viral 0.01 (all classes); Damage vs
Orokin / Scaldra / Techrot 0.005; Status Damage 0.01; Weak Point Damage 0.025 and Weak Point Critical Chance 0.0275
(ranged only); Ammo Efficiency −0.005 (ranged); Reload While Holstered 0.01 (rifle, shotgun, pistol); melee only:
Heavy Attack Wind Up Speed 0.0133, Melee Damage On Heavy Attack 0.0133, Slam Attack Damage 0.0133, Parry Angle 0.009.
Splice recipes are `09`'s (`F:mods` §8.4).

---

## 9. Set bonus effects

Counting (number of different set mods on the warframe, the **active** weapon and the companion since U38.5; a mod on
both the player's weapon and the robotic weapon counts once; rank does not matter) is `09`'s (`F:mods` §7.1). U41
fixed Gladiator, Vigilante, Carnis, Mecha, Nira's, Saxum, Synth and Tek bonuses "not applying": pre-U41 data may
encode broken behaviour.

| Set | Effect by number of pieces N | Bucket | Source |
|---|---|---|---|
| Vigilante | crit tier raise chance `p_vig = 0.05·N` (N = 1 … 6) on critical hits of primary weapons | `tier_raise_chance` (`02`, E-6) | `W:Vigilante_Set`; PE `ExportModSet` |
| Gladiator | melee CC_rel `+0.10·N·(M(c) − 1)` | CC_rel, class (b) combo | `W:Gladiator_Set` (`110 = 10 × 11` at 12×) |
| Sacrificial (2 pieces) | both mods' values ×1.25 with 2 pieces (Steel CC 2.20 → 2.75 (×2 on heavies), Pressure A 1.10 → 1.375); the Sentient bonus v as well (0.33 → 0.4125 each, §5.13; the pages' set-level-2 Sentient column is not used, OQ-415) | CC_rel, A, F | `W:Sacrificial_Set`; PE `modSetValues [0.25, 0.5]` |
| Nira's | Slam Damage `+1.50·N` (U39; was 1.00) | Slam factor (G) | `W:Nira's_Set` |
| Mecha | mark every 60 / 45 / 30 / 15 s for 3 / 6 / 9 / 12 s (N = 1 … 4); enables Mecha Empowered (+1.50 vs marked, §3.2); needs a Kubrow or Predasite; the Mecha Empowered aura itself does **not** count towards N (bug: "This mod does not provide a set bonus, despite what the arsenal UI shows"; Decision: the engine follows the bug, OQ-439) | class (c): default uptime `duration/interval` (0.05 / 0.133 / 0.30 / 0.80) (UNVERIFIED); nonlinear DoT use per §4.3 (mixture) | `W:Mecha_Set`; `W:Mecha_Empowered` §Bugs |
| Tek | Marked Zone radius 3 / 6 / 9 / 12 m, cooldown 60 / 45 / 30 / 15 s; Tek Collateral +1.00 CD inside | CD_rel, class (c) | `W:Tek_Set` |
| Strain | Strain Infection +0.20 CD per Cyst; Cysts 2 / 4 / 6 / 8 → up to +1.60 (derived, UNVERIFIED) | CD_rel, class (c) | `W:Strain_Set` |
| Synth | reload while holstered | none | `W:Synth_Set` |
| Hunter | A +0.25·N on companion robotic weapons vs Slash-affected targets (§5.11; UNVERIFIED) | A, class (a) `target_affected_by(SLA)` | `W:Hunter_Set` |
| Augur, Carnis, Jugulus, Saxum, Umbral | no weapon-damage set effect (the pieces' own stats are ordinary mods; Umbral: warframe stats) | – | `F:mods` §7.2 |

```text
E-4.19  Gladiator (melee instance with combo multiplier M(c))
  ΣCC_rel += 0.10 · N_glad · (M(c) − 1)          additive with Blood Rush and True Steel
```

---

## 10. Custom stats (overview 6.3)

Every custom stat is unconditional (class "–") and enters its bucket exactly once per instance, with the gate shown.

| Key | Bucket, formula position | Gate | Notes |
|---|---|---|---|
| `base` | A | – | negative values allowed (D-405) |
| `base_per_status` | b_co (E-4.1) | – | follows the attack's CO behaviour; 0 when T-02 = `none` |
| `flat_change_dmg` | X (`incarnon_flat`, E-1) | – | excluded from B_co on adding attacks (E-4.3) |
| `abilityCombo` | T-11 value | exalted | `07` |
| `crit_chance` / `flat_crit_chance` | CC_rel / CC_abs (E-5) | – | |
| `mult_crit_chance` | factor `(1 + x)` in M_cc of E-5 (inside the CC_min floor, `02` E-2.4) | – | game source of the form: Deadly Maneuvers (§5.3; "multiplicatively applied after buffs"); overview 6.3 names it (OQ-438) |
| `crit_chance_weakp` | CC_rel | weak-point hits | |
| `crit_mult` / `crit_mult_add` / `crit_mult_mult` | CD_rel / CD_abs / `cd_field_mult` (E-4) | – | |
| `status_chance` / `absolute_status_chance` / `status_chance_mult` | SC_rel / SC_abs / target-side factor `(1 + x)` in `sc_vuln` (M_sc,t of `02` E-2.11, a separate factor of the product) | – | |
| `status_damage` | A_sd | DoT only | |
| `vuln_status_damage` | entry x in the status-damage vulnerability group `V_sd = 1 + Σ v_j` of E-13 (`03` §9.4), additive with Burning Hate and Pageflight, present from t = 0 | DoT only | the inspiration sums Burning Hate (itself the stat `vuln_status_damage: 1.2`) and the custom value into one `(1 + md)` (`JS L205-209`, `L10467-10469`, `L10498-10502`); grouping UNVERIFIED (`03` OQ-324) |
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
| EC-04-01 | CO behaviour is per **attack**, not per weapon: Cedo primary fire adding vs alt-fire multiplying; Trumna main radial adding vs alt-fire multiplying; Kunai normal adding vs Incarnon multiplying; Exalted Blade family (Exalted Blade, Exalted Prime Blade, Exalted Umbra Blade; measured on Exalted Umbra Blade, OQ-444) light waves adding at 2.0 vs heavy waves multiplying. | `F:addmul` edge 1; catalogue; `W:Cedo` |
| EC-04-02 | Adding CO omits A and every G_F member; beam ramp-up is **not** omitted (G). | CO Mechanic §Math |
| EC-04-03 | Incarnon flat X is excluded from the CO base on adding attacks (Atomos, Bronco Prime, Cestra both attacks, Despair, Dual Toxocyst, Furis, Lato Vandal, Lex Prime, Vasto Prime, Zylok Prime, Braton line) and included on multiplying Incarnon attacks (Kunai, Mk1-Kunai). | catalogue; `W:Braton_Incarnon_Genesis` §Known Bugs |
| EC-04-04 | Bows and charge weapons use a reference value: uncharged (ρ_co 0.5 bows and Kuva Drakgoon, Evensong 0.65, Ballistica 0.25, Ballistica Prime 0.5, Rakta Ballistica 0.25), partially charged (Lanka 0.381, Miter 0.4), or unlabelled (Drakgoon 0.5714); Corvas (atmosphere) respects charge. Partial and quick shots are separate data attacks. | catalogue; §2.7 |
| EC-04-05 | Child projectiles use the parent's damage: Kulstar 2.6667, Sporelacer (secondary) bomblet 6.3333, Zarr 1.6667, Kuva Zarr 3.3333, Mutalist Cernos charged cloud 41.0 (uncharged arrow 205), Kuva Bramma cluster contact 3.8163 (row 202, rule D5a); Phantasma child bombs are the exception (`multiplying`). | catalogue; CO Mechanic §Application Behaviors |
| EC-04-06 | Hitscan AoE: CO only on the directly hit target, scaled from the hitscan damage (the Braton, Burston and Zylok Incarnon radials: from their own base without the flat, ρ_co = 1), the radial attack not multiplied by multishot. Beam AoE (Glaxion Vandal) gives CO to every target in the AoE. | catalogue; `F:weapon` §10; §2.9; §2.14 "Incarnon radial rows"; TV-04-50 |
| EC-04-07 | CO does nothing on: Balefire Charger, Stug (incl. Incarnon), Ferrox embedded alt-fire, Azima turret, Sonicor, Scyotid grab, Coda Bassocyst alt, Proboscis Cernos radial and tendrils, Evensong charged radial, Tenet Tetra alt AoE, Vadarya Prime strikes, Zhuge Prime embedded explosion, Akarius Prime detonation, Castanas and Sancti Castanas detonations, Kompressa Prime radial, Latron Incarnon AoE. | §2.10 |
| EC-04-08 | Archguns get CO only from Secondary Shiver and Shattering Frost (as of U43). | CO Mechanic §Archguns |
| EC-04-09 | Noctua (200, 2500, Wordwarden 200) and Artemis Bow (75 per arrow) CO bases ignore Ability Strength; Artemis Bow gets no CO while Concentrated Arrow is equipped (and got none at all before U36). | catalogue; CO patch history |
| EC-04-10 | Tenet Grigori energy disk: melee base sources (Pressure Point, Arcane Fury) do not apply; universal weapon damage does and is multiplied by CO (multiplying). | catalogue |
| EC-04-11 | Tenet Detron normal attack: CO only 65 % effective on multishot-created projectiles (κ_ms; overview E-11 κ, adopted from OQ-428). | catalogue; TV-04-35 |
| EC-04-12 | A status counts only for later instances; pellets of one shot and gunblade pellets are sequential for n; sibling pellets do not share debuffs. | §2.3; CD-04 |
| EC-04-13 | Secondary Shiver counts Cold **stacks** (0.45 each, 4.50 at 10), additive with Galvanized Shot; earlier pellets' Cold procs count (OQ-433); Shattering Frost (`W:Decree`: "affected by Cold Status", "same behavior as Secondary Shiver") vs the CO page's "vs Frozen": reading UNVERIFIED. | `W:Secondary_Shiver`; `W:Decree`; OQ-402 |
| EC-04-14 | Stance CO effectiveness per input from 0.25 (Fracturing Wind block) to 2.33 (Mountain's Edge heavy); Exalted Blade 1.22-1.30 on every input; gunblade stances 1.00. | CO Mechanic §Stances; E-4.6 |
| EC-04-15 | CO is in the DoT seed (melee "including proc damage like Slash"); Tysis DoT excludes it; Stinger embedded DoT excludes it; Pox cloud recalculates CO each tick. | §2.13 |
| EC-04-16 | Zhuge Prime direct hit: "real" value 48.4375 "for both the base damage and aptitude damage" because of quantization; consistent with E-4.4 (q_t multiplies the CO term). | catalogue row 86 |
| EC-04-17 | Kulstar row: 75 → 200 is 267 %, the table prints 257 %; absolute values used. | OQ-411 |
| EC-04-18 | Kunai Swift Conclusion is +2.00 (perk page) not +1.00 (source list); it is a CO-type term (additive with Hornet Strike on the normal attack, multiplicative on the Incarnon form, additive with Galvanized Shot in both). | `W:Kunai_Incarnon_Genesis` |
| EC-04-19 | Sporelacer (secondary) normal attack uses 57 "for any configuration" (`fixed`). | catalogue |
| EC-04-20 | Mausolon alt-fire radial: "Actual damage is 5x higher than UI displays" (data note, UNVERIFIED). | catalogue; OQ-425 |
| EC-04-21 | Tenet Plinx alt-fire impact scales with magazine size (G) and the CO term with it. | catalogue |
| EC-04-22 | Argo & Vel thrown glaive (0.333), Arum Spinosa (0.2 / 0.1) and Quassus Prime (0.4 / 0.2) heavy daggers: CO part also ignores the combo multiplier (`co_omit = {combo}`). | catalogue |
| EC-04-23 | Odd melee ratios: Destreza spectral rapiers 2.0, Innodem aerial Incarnon projectile 2.0, Zenistar heavy disc 10.4, Edun and Stropha heavy projectiles 0.25. | catalogue |
| EC-04-24 | Tenet Agendus heavy waves (data "Energy Disk") are **multiplying at ratio 0.2**: `(1 + ρ_co·C)` (overview E-11, adopted from OQ-428). | catalogue; E-4.3; TV-04-34 |
| EC-04-25 | Vulcax: measured 500 + 100 → 1000; ρ_co 2.0 on the hitscan attack, AoE child `none` (Decision). | §2.14; OQ-425 |
| EC-04-26 | Progenitor bonus is in the CO base (hitscan and melee fixed U31.1.7, projectiles U31.2 / U31.5; never broken on multiplying attacks). | CO patch history |
| EC-04-27 | Before U31.1 many projectiles used a CO base of 10; before U31.1.6 multishot multiplied CO per pellet: pre-U31.1 data is invalid. | CO patch history |
| EC-04-28 | Maximum distinct statuses 16 (Galvanized pages, no Tau) vs 17 (CO pages); Lifted and Knockdown exclusive; Microwave counts. | `03`; OQ-408 |
| EC-04-29 | Untested attacks (all Kuva primaries, most Tenet and Coda weapons, several melee) default to adding 1.0 (D6); non-radial child projectiles of a projectile parent default to the parent's base (D5a, Kuva Bramma row 202). | §2.5; OQ-409 |
| EC-04-30 | CO does not apply to slams, heavy slams, glaive heavy-attack explosions; it applies to the thrown glaive (U28.0.6). | `W:Condition_Overload`; `F:melee` §10 |
| EC-04-31 | Melee projectiles: two buckets (A_m, A_w); Vex Armor, Deathbringer, Octavia Amp, Rift Torrent, Lethal Levitation count in both; Eclipse and Garuda passive apply twice; Void Strike once; single-bucket and universal-only exceptions. | §3.4 |
| EC-04-32 | Primary Compression is G_F on projectile AoE but additive with the base bucket on hitscan-AoE attacks (Ambassador, Battacor alt-fire, Braton and Burston Incarnon, Ferrox, Tenet Ferrox, Mausolon, Opticor, Opticor Vandal, Trumna, Trumna Prime); per-attack effectiveness (Mausolon 4.44 when aiming during alt-fire). | `W:Primary_Compression` |
| EC-04-33 | Longbow Sharpshot on an adding bow does not multiply the CO term: `[(1 + Serration)(1 + 3)] + CO`. | `W:Longbow_Sharpshot` |
| EC-04-34 | Eclipse is additive-equivalent only against adding CO; Parasitic Link damage is G_F and its Strength bonus is the only multiplicative Strength source. | `W:Eclipse`; `W:Parasitic_Link` |
| EC-04-35 | Vauban passive and Mecha Empowered act like faction on DoT (second factor when applied while the condition holds); Vauban passive and Navigator are in G (not on the omitted list). | §3.2; OQ-404 |
| EC-04-36 | Vulnerabilities multiply each other except the additive group (Petrify, Containment Wall, Jade's Judgement, Prey of Dynar, Atomi-Barrage, Magus Accelerant, Magus Destruct, Theorem Contagion); type-restricted ones (Vast Untime Void, Hakchum Cold, Lull / Sling Stun / Savage Silence / Radiant Finish Finisher, Magus Heat / Puncture); no DoT double dip; since U37 several apply to shields and overguard. | `W:Damage_Vulnerability` |
| EC-04-37 | Roar is faction (additive with Bane and Damage Blessing); the strongest Roar overwrites; Strength is the caster's. | `W:Roar`; §4.4 |
| EC-04-38 | Helminth values: Roar 0.30, Eclipse 0.30 (U35.5, was 1.50), Nourish 0.45 (U35.5), Wrathful Advance 1.00 (also exalted melee), Warcry 0.30, Xata's Whisper unchanged; slot restriction is `09`'s. | `W:Helminth`; §5.6 |
| EC-04-39 | Xata's Whisper double-dips body part and faction (`W:Xata's_Whisper` line 25: "double dips on faction damage, and body part weaknesses"); other extra hits have a forced 1× weak-point multiplier; `W:Sonar` claims Sonar applies again to extra hits (contradiction). `F:buffs` §1.3's head example (465.8) applies the body part only once and contradicts its own text; the engine follows E-14 (931.5, TV-04-11). | E-4.13; OQ-412 |
| EC-04-40 | Xata's Whisper is triggered by Blast detonations (bug), with triple faction and elemental bonuses. | §6.2; D-071 |
| EC-04-41 | Xata's Whisper and Toxic Lash are reduced by ability-damage reduction (Ancient Disruptor): out of scope (`05`, enemy auras). | `F:buffs` §1.3 |
| EC-04-42 | Toxic Lash ×2 on melee; Resupply ×2 on sniper rifles, not battery weapons, not Incarnon forms, not archguns; Silken Stride ×2 while wall latching, not Incarnon forms, not archguns; Demonium, Gastroparesis and Sangodae primary and secondary normal forms only; only Xata's Whisper and Toxic Lash reach melee, Incarnon forms and archguns. | §6.1; `W:Extra_Hit` §Sources |
| EC-04-43 | Toxic Lash ticks are multiplied by every Toxin mod of the weapon, also when combined into a secondary; Nourish Viral does not count. | E-4.14 |
| EC-04-44 | Extra hits: one per multishot pellet; Acid Shells, Concealed Explosives and Nightwatch Napalm hits and the radial damage of slams and explosions trigger them (overview E-14 as amended from OQ-412); Bursting Mass and Pathocyst maggots do not; a lethal parent prevents them. | `W:Extra_Hit` §Interactions; `W:Toxic_Lash` §Tips; D-412 |
| EC-04-45 | Extra hits trigger on-hit effects (Secondary Enervate, Double Tap; each counts as one unit of the effect's `hit_unit`, except under `hit_unit = input`, where it belongs to its input's unit, §4.1), give no melee or sniper combo; Toxic Lash gives no Incarnon charge. | `W:Extra_Hit` §Interactions, §Notes; §4.1 |
| EC-04-46 | Melee Duplicate: tier-1 crits only, chance 0.25-1.00 by rank, own crit and status rolls, faction once, forced weapon procs repeat (not Seeking Talons), its CO count includes the parent's procs while its debuffs are those before the parent's shot (`03` §7.1), slams and Exodia Contagion (not its embed DoT) trigger it; with Toxic Lash or Xata's Whisper it duplicates the extra hit instead, with the copied extra hit's value, type and proc. | E-4.15 |
| EC-04-47 | Primary Debilitate procs come from a 0-damage extra hit and triple-dip faction (D-073 as amended: three times). | §6.5; OQ-414 |
| EC-04-48 | Reconifex Active Reload is a 25 % Heat extra hit with a forced Heat proc. | `W:Extra_Hit` |
| EC-04-49 | Nourish Viral, field elements (Electric Shield, Conductive Sphere, Energy Shell) and Valence Formation never combine; Violet shard Electricity combines (combination position `01`, D-006). | §5.6, §5.9 |
| EC-04-50 | Electric Shield Electricity does not raise Electricity DoT; Conductive Sphere adds Electricity status damage; Valence Formation adds +2.00 to its element's DoT (not Blast). | §5.6 |
| EC-04-51 | Electric Shield crit factor does not stack across shields, its Electricity does (+0.50 per shield); projectile, hitscan and beam shots and projectile-based melee attacks benefit; a shot takes buffs from one field source only; melee swings and glaive throws get nothing; AoE only through its main projectile. | `W:Buffing_Fields`; `W:Electric_Shield` |
| EC-04-52 | Covenant: ×4 on weak points, caps 0.50 body / 2.00 weak point; Sonar spots count as weak points. | `W:Covenant` |
| EC-04-53 | Wrathful Advance is melee only (subsumed version also exalted melee). | `W:Wrathful_Advance` |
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
| EC-04-64 | Buckets or forms not documented: Absorb (unit of its formula only; the bucket is sourced, §5.6), Plunder (combining), Haste Mote, Temporal Shot, Eroding Rapids, Shotgun Vendetta additivity. (Secondary Surge, Secondary Enervate and Melee Doughty are now sourced: §3.2, E-4.21, §5.4; Arcane Rise, Cascadia Flare, Primary Bulwark and Theorem Demulcent too: §5.4, §5.5.) | OQ-415 |
| EC-04-65 | Arcane Pistoleer grants infinite ammo (Hotfix 44.1.3): no damage bucket; `06` duty. | §5.5 |
| EC-04-66 | Phoenix Talons uses total base (elements included) and adds only physical: value here, arithmetic `01` (D-007). | §5.10 |
| EC-04-67 | Peacemaker: +1.5 × Str innate in A, ramp ×2.5 separate (G), counted in bursts of 2 shots (20 bursts = 40 shots to the maximum; the first burst already +0.075). | `W:Peacemaker` lines 24-35 |
| EC-04-68 | Stealth is additive with the crit term (`1 + SDB + k(CDM − 1)`); rank-40 weapons use `1 + 0.15·rank`; no SDB in the Simulacrum without enemy AI. | §7.1; OQ-407 |
| EC-04-69 | Finishers: FIN damage, half elemental and physical bonuses, valence weapons deal half (bug), crit formula conflict. | §7.2; OQ-407 |
| EC-04-70 | Faction applies twice to DoT and three times to extra-hit DoT. | E-4.14 |
| EC-04-71 | Combo-scaled bonuses (Blood Rush, Weeping Wounds, Gladiator) use `(M(c) − 1)` in the relative bucket (multiplicative before U26); whether heavies use the pre-consumption combo is `07`/`02` (`F:addmul` open 12). | §5.3, §9 |
| EC-04-72 | Out of scope (`02`): True Steel family and melee riven crit chance doubled on heavy attacks; Galvanized Steel heavy +2.20 (U37.0.4); Internal Bleeding doubled below 2.5 fire rate; Hunter Munitions roll per crit instance. | `F:addmul` edges 19, 25 |
| EC-04-73 | Rivens: dispositions retired in Hotfix 44.1.3; splice keeps the larger u; Damage can be negative despite the footnote; kitgun rivens use the Pistol column; robotic rivens the associated class. | §8 |
| EC-04-74 | Galvanized: Scope and Crosshairs stacks expire individually, the others lose one stack per timeout; Galvanized Shot 3 × 14 s vs Aptitude and Savvy 2 × 20 s; Galvanized Aptitude ignores the Braton Incarnon flat. | §5.2 |
| EC-04-75 | Primed Chamber and Charged Chamber stack additively (Primed Chamber is not a Primed variant); Charged Chamber does nothing on sentinel weapons; Synth Charge needs base magazine ≥ 6, excludes beams (except Catabolyst reload grenade), Incarnon forms and whole-magazine alt-fires. | §3.2 |
| EC-04-76 | Set bonuses: Gladiator per piece × (M(c) − 1); Nira's 1.50 per piece since U39; U41 fixed several sets; Sacrificial ×1.25 with both mods; counting is `09`'s. | §9 |
| EC-04-77 | Primary and Secondary Merciless reload line exists only at rank 5 (rank scaling `09`). | `F:mods` §3 |
| EC-04-78 | Torid Plentiful Mayhem: +0.60 damage on multishot projectiles in normal form; in Incarnon form it raises multishot bonuses by 60 % instead (`02`). | `F:mods` §9 |
| EC-04-79 | Archguns are neither primary nor secondary: class-restricted warframe arcanes (Arcane Precision, Acceleration) do not apply; universal ones (Avenger, Hot Shot) do. | `W:Archgun` |
| EC-04-80 | Spiteful Defilement counts distinct status types (not stacks) and is a flat +1.0 crit damage. | `W:Phenmor`; D-067; OQ-406 |
| EC-04-81 | Devouring Attrition is multiplicative with Serration and CO multiplies properly with it (Laetum rows); Overwhelming Attrition is an on-hit buff for later hits (§5.12), so crit and status hits use it too; when every weapon hit crits, Xata's Whisper extra hits (no crit, Void proc not counted) still trigger it (listed as a bug). | `W:Phenmor`; `W:Laetum` L147-150; `W:Extra_Hit` L159 |
| EC-04-82 | Kill-triggered effects are class (c): the layer views never kill the target. | §4.1 |
| EC-04-83 | Melee Careen ×2.5 only vs Frozen targets (Frozen targets also take +1.0 crit damage from any source, `03`). | `W:Melee_Careen` |
| EC-04-84 | Mecha Empowered needs a Kubrow or Predasite to mark; value per aura; twice on DoT. | §3.2, §9 |
| EC-04-85 | Exodia Contagion: stealth bonus applies; Melee Duplicate triggers on direct hit and explosion. | `W:Exodia_Contagion`; `W:Melee_Duplicate` |
| EC-04-86 | Secondary Shiver has reduced effectiveness on Ballistica charged shots and Incarnon secondaries and is multiplicative on Cyanex, Catchmoon, Epitaph, Seer series, Sepulcrum, Tenet Spirex: both follow from the catalogue. | `W:Secondary_Shiver` §Notes |
| EC-04-87 | Primary Plated Round scales with the rounds reloaded (partial reloads linear) and with sqrt of the magazine; it scales with the base magazine after an Incarnon transformation, not with Incarnon charges. | `W:Primary_Plated_Round`; D-401 |
| EC-04-88 | Decrees and mode blessings (Iceblade of Narin blessing, Cloak and Dagger, Critical Frost, Salted Wound, Wyrmling's Aid) are out of scope; only Shattering Frost is catalogued. | §5.11 |
| EC-04-89 | Melee Influence (spreads elemental procs incl. CO and crit; faction twice on spread hits, thrice on spread DoTs), Secondary Irradiate, Exodia Force: multi-target, out of the default metric. Melee Afflictions is single-target (stacks on the struck target): §6.6. | §5.4 |
| EC-04-90 | Health-threshold conditions (Kunai, Dread) are false in the non-depleting views under `simulated` and evaluated from the health fraction in the `layered` pass. | §4.3 |
| EC-04-91 | Ability Strength floor: `W:Power_Donation` implies a 10 % minimum ("can be used with Overextended to achieve 10 %"), UNVERIFIED; the engine does not clamp T-20 or Str_e. | `F:buffs` §0, Q12 |
| EC-04-92 | Exodia Contagion projectile: +0 / 1.00 / 2.00 / 3.00 damage after 30 m plus `(combo − 1)/4`; bucket UNVERIFIED (OQ-415); the attack itself is `07`'s. | `F:addmul` §2; `W:Exodia_Contagion` |
| EC-04-93 | Buff dynamics the user value must reflect: a Vex Armor recast with more Strength raises the cap only if not capped; several Chromas' Fury stack but Elemental Wards do not; only the highest Octavia Amp applies; several Citrines' Prismatic Gems stack; a stronger Roar overwrites a weaker one. | `F:buffs` §1.1, §1.6, §1.7, §1.10, §1.21 |
| EC-04-94 | Weapon-made buffing fields (Mutalist Quanta alt-fire, Simulor orbs, Mandonel charged shot) are catalogued as user-entered class (u) field buffs (§5.6) so that `02`'s bucket lists have values; a shot takes one field source only. | `W:Buffing_Fields` |
| EC-04-95 | Secondary Fortifier ×8 vs overguard (×3 at rank 0) is `M_OG`; the inspiration multiplies by Σ, not 1 + Σ, which is identical for a single arcane. | `W:Secondary_Fortifier`; JS L10407-10408 |
| EC-04-96 | The CO catalogue joins the weapon data by the exact data attack name, not the wiki attack name (only 65 of 201 wiki names are data names); an unresolved row fails the data build. | §2.14 |
| EC-04-97 | Secondary Enervate: the wiki's AFCC table is the mean of per-cycle averages; the long-run mean per hit is slightly higher below CC 2.0 (1.531938 vs 1.5245 at CC 1.0). | E-4.21 |
| EC-04-98 | Xata's Whisper on a Blast detonation is scaled by the weapon's whole elemental bonus (Electricity included in the page example). | E-4.13a |
| EC-04-99 | Arbucep's six burst projectiles are `multiplying`; only the 228-damage AoE gets no CO. Stinger is `adding` with its embedded DoT excluded. | rows 170, 196 |
| EC-04-100 | A user's uptime and stack count on an effect that T-02 governs are read only under `simulated`: under `all_max` the effect is active at its `all_max` value and under `none` it is off, in linear and nonlinear uses alike (a combining primary holds its position or none; a `dot = "twice"` group is fully on or off); the UI marks the uptime as not applied. A class (u) buff's own uptime applies in every mode. | §4.3 "User uptime outside `simulated`"; TV-04-51 |

---

## 13. Inspiration differences

Register rows of overview section 5.2 owned (fully or jointly) by this document, restated with the engine behaviour,
plus new rows `D-401` … in the same column layout. Cross-references: Archon Continuity and Archon Vitality are `02`'s D-204 (§5.13); Double Tap
and the other `multiple` keys are D-403.

| ID | Topic (owner) | Inspiration behaviour | Game behaviour (source) | Decision | Toggle |
|---|---|---|---|---|---|
| D-007 | Phoenix Talons (01, 04) | ×1.3 on physical types, not on exalted (JS L9254-9256, L9495) | +0.30 × total base as physical, split by physical shares, after physical mods, also exalted (`W:Focus/Madurai`) | game; value §5.10, arithmetic `01` | User (T-19) + Compat |
| D-010 | Riven Weak Point Critical Chance (02, 04) | stored under `SMITE`, no effect (JS L14722-14725) | relative crit chance on weak-point hits | §8.1 | — |
| D-011 | Riven Weak Point Damage (02, 04) | `mult_for_head` (JS L14728) | `sum_wp_dmg` | §8.1 | — |
| D-021 | Encumber (02, 04) | `round(random × 12)` (JS L10036, L12875) | random status | value 0.24 per proc (§5.4); uniform draw in `02` | — |
| D-022 | Stealth (04, 07) | non-crit ×7, crit `c + 7`, rank ignored (JS L8330-8336) | `1 + SDB + k(CDM − 1)`, SDB by rank (`W:Stealth`) | E-4.16 | User (T-08) + Compat |
| D-037 | Toxic Lash DoT duration (03, 04) | fixed 7.5 s (JS L5555-5561) | `floor(6·(1 + SD))` ticks, Saryn passive +0.25 SD on every status of Saryn's weapons | E-4.14, §5.11 | — |
| D-041 | Mecha Empowered and Eclipse on DoT (03, 04) | Mecha unconditional, squared on elemental DoT; Eclipse once on elemental DoT, not Slash (JS L9157, L9253, L10444) | Mecha twice on every DoT vs marked targets; Eclipse once via the seed (`W:Mecha_Empowered`, `W:Damage_over_Time`) | §3.2; E-4.7 | — |
| D-056 | CO status count (04) | direct hit, attack panel and `critFlatChancePerStatuses`: number of damage types of the attack, +1 external Viral (JS L12015-12020); DoT seeds (the status-proc base of each queued hit), since the bundle of 2026-11-27: the status types with a live stack in that hit's timeline entry, the hit's own procs included, +1 external Viral when no Viral stack is live, the manual count `o.ms` winning, 0 when immune to every status (`getCountDifferentStatusesFromTimeline`, `min.pretty.js@7bb6` L10834-10859, L12028-12033) | distinct statuses on the target, any source, excluding the instance's own | E-4.1, E-4.2 | User (T-05) + Compat (DoT seeds: the compat note of §2.13) |
| D-057 | CO adding vs multiplying (04) | global option or `isCoMult` (JS L9235, L9393) | per-attack catalogue | §2.14, E-4.3 | User (T-04) |
| D-058 | Adding-CO omissions (04) | CO term multiplied by Eclipse, `multiple` and other map multipliers (JS L9389-9401, L9492-9498) | G_F omitted from the CO term | E-4.3, §3.1 | Compat |
| D-059 | CO on AoE and Incarnon flat (04) | off on every AoE and slam; the flat path applies additive CO even with conditions off, on AoE and slams, and drops Sharpshot (JS L9402-9414) | hitscan AoE gives CO to the direct target; flat excluded from B_co on adding attacks only | §2.5, §2.9, E-4.3 | — |
| D-060 | Secondary Shiver (04) | +4.5 whenever conditions are on (JS L9365) | +0.45 per Cold stack | E-4.1 (n_COL from the state) | Compat (n_COL = 10 whenever conditions are on; adopted from OQ-434) |
| D-061 | Conditional stacks (04) | `WITH_COND` max values when "trigger all conditions" is on, else ignored (JS L8668-8744; Merciless `WITH_COND 3.6`, L4594-4600; Avenger L5153-5158) | stacks ramp and decay with triggers | §4 (T-02 modes) | User (T-02) |
| D-062 | Light-attack combo (04, 07) | combo-scaled bonuses use 12× when the option is off (JS L8219-8224) | combo ramps from Initial Combo | simulated ramp (`07`); bonus formulas §5.3, E-4.19 | User (T-10) + Compat |
| D-067 | Spiteful Defilement (04) | whole crit multiplier ×2 when total stacks < 3 (JS L10752-10760) | +1.0 flat crit damage after percentage modifiers when distinct statuses < 3 (`W:Phenmor`, fetched 2026-11-23) | `sum_cd_abs` +1.0 when n < 3 (D-067 as amended; with Vital Sense and CDM0 2.0: CDM 5.401, where ΣCD_rel would give 6.402, `02` TV-02-01) | — |
| D-068 | Melee Careen and Electricity ability shard (04) | unconditional (JS L10466, L10389) | Careen only vs Frozen; ability shards never on exalted weapons | §3.2, §5.9 | — |
| D-071 | Xata's Whisper (04) | double-counted headshot and vulnerability, ×21 in non-crit branches, innate DR inside the armor term (JS L11403, L11584, L11763, L13226-13243) | E-14 | E-4.13; Blast-detonation trigger in MC (UNVERIFIED magnitude) | — |
| D-072 | Toxic Lash damage types (04) | extra hit inherits the weapon's per-type modifiers (JS L11465-11495); other-boss branch reads an undefined value (NaN, I:queue QM13) | a Toxin instance | E-4.13 | — |
| D-401 | Primary Plated Round (04) | `A += round2(0.33·sqrt(modded magazine))` (`parseFloat((0.33 * Math.sqrt(magazineSize)).toFixed(2))`) whenever equipped with conditions on; rounds reloaded ignored (JS L8446-8447, L10235-10239) | `0.15·sqrt(5·Mag)·(Mag − left)/Mag` for 10 s after a reload (`W:Primary_Plated_Round`; 25 rounds → +1.6771) | game, class (b) `on_reload` | Compat |
| D-402 | Melee Duplicate (04) | 100 % on tier-1 crits of non-slam attacks; clone rolls status with the displayed SC; its procs do not reach later timeline entries (JS L10697-10741; I:queue QM23, I:status Q32) | chance by rank; slams trigger; procs persist; Toxic Lash / Xata bug (`W:Melee_Duplicate`, `W:Extra_Hit`) | E-4.15 | — |
| D-403 | Shared `multiple` bucket (04) | Double Tap (`WITH_COND multiple: 4`, i.e. the 20-stack maximum on every hit, JS L229-233), Synth Charge, Secondary Surge, Power Throw … summed into one `(1 + Σ multiple)` on direct and status damage (JS L9366, L10465, L10498-10503) | independent factors; Double Tap ramps per hit and resets (`W:Double_Tap`); Power Throw in A_w (`W:Calculating_Bonuses`, `W:Power_Throw`) | §3.2, §3.4 | Compat |
| D-404 | Spring-Loaded Broadhead (04) | applied twice (per-type maps and per-hit factor, JS L9369, L9513, L10406, L10875), with no distance test (`WITH_COND`, JS L235-239) | once, only when the target is over 15 m away (`Module:Mods/data`) | once, gated on T-27 > 15 m | Compat |
| D-405 | Custom Base Damage (04) | negative custom `base` ignored (JS L8444-8445) | – (custom input) | negative honoured | — |
| D-406 | Zoom-level bonuses (04) | only the last zoom level, only with "trigger all conditions" (JS L9095-9103) | each zoom level has its own bonus while aiming | zoom level selectable, class (b) `while_aiming`, default highest under `all_max` | — |
| D-407 | Incarnon-form tables (04) | `incForm`/`normForm` take `WITH_COND` values even with conditions off (JS L8723-8724) | conditional perks depend on their condition | §4 | — |
| D-408 | Riven faction traits (04, 09) | rows Corpus, Grineer, Infested, Scaldra, Techrot only (JS L14717-14721) | Corpus, Grineer, Infested; splices Orokin, Scaldra, Techrot (`W:Riven_Mods`) | wiki list | — |
| D-409 | Primary Debilitate faction (03, 04) | faction applied a third time on its procs (JS L11459) | procs from a 0-damage extra hit triple-dip faction (`W:Extra_Hit` §Weapon Effects) | D-073 amended to "three times" (adopted from OQ-414) | — |
| D-410 | Overwhelming Attrition (04) | `base_uncrit_unstatus` +12 on every hit, crits and status hits included (JS L11401, L11575) | an on-hit buff: a hit that neither crits nor applies a status gives +4.00 for 10 s, up to 3 stacks, and later hits use it whatever their own rolls (`W:Laetum` L147-150; `W:Extra_Hit` L159) | class (b) buff, +4.00 per stack × 3 for 10 s from `on_plain_hit` (§5.12); under `all_max` this equals the inspiration's +12 on every hit | — |
| D-411 | Reconifex Active Reload (04, 06) | weapon unique `reconifexHeat`: extra Heat added to status damage, armor halved, re-counted (JS L11964-11984; I:queue QM19) | 25 % Heat extra hit with a forced Heat proc (`W:Extra_Hit` §Weapon Effects) | E-4.13 | — |
| D-412 | Extra hits on radial instances (04) | no shot-type test around the extra-hit code (JS L11400-11500): every evaluated hit of any attack, AoE attacks included, gets Xata's Whisper and Toxic Lash | radial damage of slams, explode-on-death mods, Concealed Explosives and Nightwatch Napalm create extra hits (`W:Toxic_Lash` §Tips; `W:Extra_Hit` §Interactions); overview E-14 now says "parent direct or radial instance on the target" | E-14 as amended (OQ-412): direct and radial instances on the target; the hits of explode-on-death and proc-made attacks on the target trigger too | — |
| D-413 | Enraged (04) | tagged primary, secondary, melee and arch-gun; `base: 2, crit_chance: 2` on every weapon (JS L4966-4970) | Hysteria (Valkyr Talons) only, +3.50 damage and crit chance at rank 3 (`W:Enraged`) | game (§5.6) | — |
| D-414 | Maiming Strike (04) | `crit_chance_slide: 1.2` (JS L2343-2348) | +1.50 slide crit chance (`W:Maiming_Strike`; `Module:Mods/data`) | game (§5.3) | — |
| D-415 | Arcane Pistoleer (04, 06) | `WITH_COND ammoEff: 1` ("+102% Ammo Efficiency", JS L5080-5087) | infinite ammo for 12 s since Hotfix 44.1.3 (overview §1.1) | game: `06` infinite-ammo state | — |
| D-416 | Arcane Momentum (04) | `WITH_COND reloadTime: 1.5, charge_time: 1.5` (JS L5143-5150) | reload speed only (`M:Arcane`) | game (reload only) | — |
| D-417 | Burning Hate (04) | `vuln_status_damage: 1.2` unconditional (JS L205-209) | only for procs created after a Hate hit on a Heat-affected target (`W:Burning_Hate`) | class (b), `duration = none` (§5.3); agrees with the inspiration under `all_max` | — |
| D-418 | Deadly Maneuvers (04) | `WITH_COND mult_crit_chance: 4` on every shot (JS L600-603) | headshots of the next 2 shots after a dodge (`W:Deadly_Maneuvers`) | gated, class (c) (§5.3) | — |
| D-419 | Pain Points (04) | `WITH_COND crit_chance_weakp: 6`: weak-point crit chance +6.00 (JS L96) | "+60% Weak Point Damage for 5s. Stacks up to 10x" on weak-point hits with primary fire (`Module:Mods/data`) | game: `sum_wp_dmg` +0.60 per stack (§5.3) | — (oracle-unsafe with Pain Points) |
| D-420 | Photon Overcharge (04) | `WITH_COND crit_mult: 0.9`: conditional (JS L2465) | "+90% Critical Damage" is an unconditional line; only the energy-orb line has a trigger (`Module:Mods/data`) | game: CD_rel +0.90 in every T-02 mode (§5.3) | — (differs only under T-02 `none`) |
| D-421 | Dizzying Rounds (04) | `WITH_COND status_chance: 2`: conditional (JS L1204) | "+200% Status Chance" is an unconditional line; the stun line is the conditional one (`Module:Mods/data`) | game: SC_rel +2.00 in every T-02 mode (§5.3) | — (differs only under T-02 `none`) |
| D-422 | Conditional augments applied unconditionally at their cap (04) | Dreadful Killshot `base: 3.6, status_chance: 3.6` (JS L181), Sentient Surge 2.40 (JS L223), Critical Mutation 3.00 (JS L920), Primed Deadly Efficiency `base: 2.2` (JS L2426): no `WITH_COND`, so they apply even with conditions off | health-, tendril-, kill- and reload-triggered values (`Module:Mods/data`) | game: class (b) / (c) per §5.3 | — (agrees with `all_max` at the default inputs; differs under `none` and `simulated`) |
| D-423 | Hata-Satya (04) | `WITH_COND crit_chance: 5` (JS L674) | +0.012 crit chance per hit, reset on reload or holster, no stated cap (`Module:Mods/data`) | game: per-hit ramp (§5.3) | — (oracle-unsafe with Hata-Satya) |
| D-424 | Gotva Prime passive (04) | the roll `gotvaCritAfterStatus` (chance `crit_after_status.chance_inflict`) is made on a hit whose own statuses are non-empty and, on success, replaces that same hit's crit chance by `chance_crit` before its crit roll (`min.pretty.js@7bb6` L10592, L10681-10685) | the next hit after a hit that applied a status ("Status Effects have a 15% chance to set the next hit's Critical Chance to 300%", `W:Gotva_Prime` L10-15) | game: next hit (`consume_on = next_shot`, §5.12; `02` E-2.4 CC_set) | — (oracle-unsafe with Gotva Prime) |
| D-425 | Archon shards on arch-guns (04) | Crimson primary status chance, Crimson secondary critical chance and Topaz secondary critical chance (`min.pretty.js@7bb6` L5286-5338) and Violet primary Electricity (L5393-5410) tagged `primary-archgun`: applied to arch-guns | primary or secondary weapons only (`W:Crimson_Archon_Shard` L54-57, U32.1.4: "the intended listed Primary or Secondary weapons"; arch-guns are neither, `W:Archgun`) | game (§5.9) | — |
| D-426 | Violet melee critical damage (04) | +0.50 (+0.75) always (`min.pretty.js@7bb6` L5340-5356) | +0.25 (+0.375), doubled only with maximum Energy over 500 (`W:Archon_Shard` Violet row; EC-04-57) | class (c) `energy_level` for the doubling (§5.9); agrees under `all_max` | — |
| D-427 | Incarnon flats documented as not working (04) | the flat of every selected perk is added to every attack (`addDmgToBase`, `min.pretty.js@7bb6` L13206-13218); the bundle has no Obex, Destreza or Okina data (no match in `min.pretty.js@7bb6`; weapon data are not in the bundle, `09` D-912), so it never computes these perks | Obex and Destreza evolution II flats do nothing; Okina's reach only the spectral daggers (page bug notes: `W:Obex_Incarnon_Genesis` L48, L57; `W:Destreza_Incarnon_Genesis` L71, L82; `W:Okina_Incarnon_Genesis` L123) | game (§5.13 "Per-perk attack filters", rule 3; UNVERIFIED, OQ-449) | — |
| D-428 | Conditional set and augment mods (04) | Biotic Rounds `addMagnetic: 1.5, addViral: 1.5, status_chance: 1.5` unconditional (`min.pretty.js@7bb6` L1832-1836); Aero Agility `WITH_COND reloadTime: 1, charge_time: 1` (L1287-1291) | Biotic Rounds for 15 s after a weak-point kill; Aero Agility reload speed only, while aim gliding (WFCD `levelStats`; `W:Biotic_Rounds` L2, `W:Aero_Agility` L2) | game (§5.3) | — |
| D-429 | Biting Frost critical damage (04) | `WITH_COND crit_chance: 2, crit_mult: 2` (`min.pretty.js@7bb6` L5066-5072) | +2.00 critical chance and +1.00 critical damage vs frozen targets (WFCD `levelStats`, the game's text; `W:Biting_Frost` stats table: +2.00 and +2.00) | +1.00 (§5.11; Decision, UNVERIFIED, OQ-447) | — (oracle-unsafe with Biting Frost) |

---

## 14. Open questions

| ID | Question | Current decision | Evidence that would settle it |
|---|---|---|---|
| OQ-401 | Stance CO ratio r_in: per hit or averaged over the input's hits? | same r_in on every hit of the input (waves with their own catalogue row excepted, OQ-444) | per-hit damage numbers of a multi-hit input (Gnashing Payara neutral) with CO and 2 external statuses vs without |
| OQ-402 | Shattering Frost: one fixed term while any Cold stack is present (`W:Decree` "affected by Cold Status"), only vs Frozen (CO Mechanic line 39 "+80% vs Frozen"), or per Cold stack (`W:Decree` "same behavior as Secondary Shiver")? Values per level | any Cold stack, fixed term; 0.80 / 1.60 / 2.40 (`W:Decree`) | Koumei archgun hits on targets with 1, 5 and 10 (Frozen) Cold stacks |
| OQ-403 | Are G_F members (Eclipse, falloff …) also left out of the CO part of the DoT seed on adding attacks? | yes (seed uses Y) | Slash tick of an adding hitscan with Galvanized Aptitude and Eclipse vs the two predictions |
| OQ-404 | Are Vauban passive and Navigator omitted from the adding CO term like Overdriver? | no (G) | adding attack with CO and 2 statuses on an incapacitated target, Vauban passive on/off |
| OQ-405 | Adding CO on two-bucket melee projectiles: is the CO term multiplied by (1 + A_w)? Bucket of Provoked, Absorb, Metamorphosis, Shooting Gallery on melee projectiles | yes; W | glaive throw with CO, Arachne on/off, 2 statuses |
| OQ-406 | (Closed 2026-11-24: register D-067 amended.) Spiteful Defilement bucket: `sum_cd_rel` or `sum_cd_abs` (`W:Phenmor`: "a +1x flat bonus to critical damage, calculated after percentage modifiers, similarly to Tenacious Bond")? | `sum_cd_abs` (D-067, `02` §4.3, §5.12) | Phenmor crit numbers with Vital Sense on/off against a target with 0 statuses |
| OQ-407 | Stealth on rank-40 weapons (`1 + 0.15·rank`, `W:Finisher`, Kuva Shildeg example) vs overview `1 + 0.2·min(rank, 30)`; finisher crit term (`1 + SDB + CDM` vs `1 + SDB + k(CDM − 1)`); the "half elemental and physical" rule; scope of the valence ×0.5 bug | overview formula (proposal: rank-40 form); Stealth page crit form; halve E_t and P_t; ×0.5 for valence weapons | stealth hits with a rank-20 Kuva melee; stealth finisher crit numbers; finisher numbers with one elemental mod |
| OQ-408 | Maximum distinct statuses for CO: 16 or 17? | per `03` | target carrying 17 types incl. Tau and Microwave, CO hit numbers |
| OQ-409 | Behaviour of untested attacks (Kuva primaries, most Tenet and Coda weapons, several melee); the D5a default for child projectiles (Kuva Bramma cluster contact ratio 187/49) | D6 adding 1.0; D5a parent ratio; `co_tested = false` | catalogue updates; per-attack tests with Galvanized Aptitude and 2 external statuses; Kuva Bramma cluster-contact numbers |
| OQ-410 | Partial and quick shots (separate data attacks, `06` OQ-607): does their CO base follow the uncharged reference like the charged shot, or their own damage (D6)? | own row or D6 (ratio 1 of their own damage) | Lanka "Partially Charged Shot" and Paris "Uncharged Shot" with Galvanized Aptitude and 2 external statuses |
| OQ-411 | Kulstar cluster ratio: 200/75 (2.667) or the printed 257 %? | 2.667 | Kulstar cluster numbers with Galvanized Shot |
| OQ-412 | (1) Extra hits: Sonar applied again (`W:Sonar`) or forced 1× (`W:Extra_Hit`)? (2) (closed: overview E-14 amended) "one extra hit per pellet of a parent direct **or radial** instance on the target" (`W:Toxic_Lash` §Tips: slam radial damage, explode-on-death mods, Concealed Explosives, Nightwatch Napalm, "especially useful for … Ogris"; `W:Extra_Hit` §Interactions); D-412. (3) One extra hit per merged beam tick? | (1) forced 1× except Xata; (2) direct and radial instances (E-14 as amended); (3) one per merged tick | Toxic Lash numbers on an Ogris explosion and a slam; Toxic Lash on a Sonar spot; beam with multishot |
| OQ-413 | Does the DoT "+1" accumulator apply to extra-hit procs (Toxic Lash tick 39 vs 39.5)? | no | low-damage Toxic Lash tick |
| OQ-414 | Primary Debilitate: faction twice (D-073) or thrice (`W:Extra_Hit`), and what seeds its procs? | three times (D-073 as amended); seed per `03` (UNVERIFIED, `03` OQ-313) | Debilitate Heat tick with Primed Bane on/off |
| OQ-415 | Undocumented buckets or forms: Absorb (unit of `sqrt(0.025 % · Str · dmg)`), Plunder (combining), Haste Mote and Redline (additive with mods), Temporal Shot, Eroding Rapids ("status vulnerability"), Shotgun Vendetta (additive with mods), Strain Infection total, Sacrificial Sentient part (the set scales v, §5.13, against the pages' set-level-2 column, which scales the whole factor), Mandonel field Radiation "(multiplicative)" | values and buckets as in §5 (A for "+X % damage") | per-item in-game tests or page updates |
| OQ-416 | Smeeta Charm: floor 2.00 (`W:Charm`) or +2.00 absolute (`W:Universal_Weapon_Bonuses`)? | floor (overview `cc_floor`) | crit numbers of a 250 % CC weapon during Charm |
| OQ-417 | Vulnerability values still not researched (Jade's Judgement, Atomi-Barrage, Sling Stun, Contamination Wave, Dual Coda Torxica); Strangledome 1.00 vs 2.00; Magnetize Strength scaling; Splinter Storm on weapon damage; Beguiling Lantern on overguard (U37 patch vs the page's bug note) | user value; 1.00; factor 2.0 at Str 1; yes; overguard included (U37 patch, as `05` §13) | ability pages; in-game numbers |
| OQ-418 | Octavia Amp value by sound level; Redline battery curve; Garuda passive kill rate | user inputs | page updates |
| OQ-419 | Melee Duplicate: can a duplicate trigger another? Does the duplicate see the parent's procs? Default ability priority when Toxic Lash and Xata's Whisper are both active. On that bug path, does the duplicated extra hit repeat the copied extra hit's value, type and proc? | no; in its CO count n and n_COL yes, in its debuffs no (it reads σ_S of the parent's shot, `03` §7.1, as `08` §4.2 does); first in the buff list; yes, value XH_e of the tier-1 parent, type e_xh and the E-4.14 status rule (E-4.15 bug path; this answers both parts of `08` OQ-811) | high-CC melee damage logs; Saryn with subsumed Xata; Simulacrum with Toxic Lash: compare the two Toxin numbers of a tier-1 crit and count the Toxin procs it adds |
| OQ-420 | (Closed: adopted as overview T-33, with T-37 for the caster of T-13 (Roar); T-14 … T-16 are always self-cast.) Toggles "derive Strength from build" (sum of §5 strength sources, Parasitic Link multiplicative), per-buff caster Strength, and the self-cast Ability Duration Dur_e (§4.4) | adopted: T-33 `manual` (T-20 is the total, default) or `derive`; caster Str per ally buff = 1.0; Dur_e = 1.0; T-37 (Roar only) default `ally` | – |
| OQ-421 | (Settled 2026-12-02, spec round A: T-18 is a flat sum only, overview §6.1; Covenant is the §5.6 buff, class (u), applied by `02` E-2.4 as cov_i with the ×4 on weak points and the 0.50 / 2.00 caps.) Proposed toggle: Covenant with weak-point ×4 and the 0.50 / 2.00 caps (T-18 has no weak-point split) | T-18 flat value; Covenant buff | settled |
| OQ-422 | Mecha Empowered: per-aura stacking and mark uptime from the Mecha set count | `1 + 1.50` per aura; uptime duration/interval | timing of marks in game; damage numbers vs marked targets |
| OQ-423 | Tauforged Violet melee crit damage 0.375 or 0.37; Tauforged Topaz 0.015 per kill | 0.375; 0.015 | in-game arsenal readout |
| OQ-424 | Riven: does a spliced trait use the layout L? Can Damage roll negative? Is W computed in f32 before the product? | yes; yes; yes | riven range readouts from the in-game Riven Splicer and trait locking |
| OQ-425 | Vulcax split of the CO base between attack and AoE; Mausolon alt-fire "5× UI" note | ρ_co 2.0 on the hitscan attack; ratio 0.33 | per-instance damage numbers |
| OQ-426 | Primary Compression: per-attack effectiveness data, modded radius used, "Doesn't Work" rows | page table imported; modded radius | arsenal radius vs damage numbers with Primed Firestorm |
| OQ-427 | Accuracy of E-4.9, and the stack-timer kind of Primary Crux, Melee Exposure and Split Flights (`shared_lose_all`, UNVERIFIED) | as §4.2 | MC vs EV comparison (`08`); arcane timer observations |
| OQ-428 | (Closed: overview E-11 adopted both, 2026-11-24.) (a) `multiplying: Y = B'(1 + A)(1 + ρ_co·C)G_F` for multiplying rows with ρ_co ≠ 1 (Tenet Agendus waves 0.2); (b) `adding: … + κ·B_co·C` with κ = co_ms_factor on multishot-created pellets (Tenet Detron 0.65). In-game numbers would still confirm the catalogue values | adopted (E-4.3; TV-04-34, TV-04-35) | Tenet Agendus heavy wave numbers with CO on 1 and 2 statuses; Tenet Detron pellet numbers |
| OQ-429 | Default for uncatalogued hitscan explosions: adding with the parent hitscan base. The catalogued Incarnon radials (rows 11, 14, 148) scale off their own base instead (row 148: Zylok Prime 700, not the hitscan's 500), so an uncatalogued Incarnon-form radial (Onos "Incarnon Form Charge Radial Attack", 1100 under a 2200 hitscan) may follow them (alternative: own base, ρ_co = 1) | yes (D4, parent base) | any uncatalogued hitscan-explosion weapon with Galvanized Aptitude; the Onos Incarnon charged radial with Galvanized Shot on the directly hit target |
| OQ-430 | Sonar on DoT: `W:Damage_over_Time` line 171 ("only increase damage of the initial hit, not the resulting proc damage") vs `W:Sonar` line 25 ("DoTs … will have their damage calculated on the resulting damage if proc'd from a hit that hits a Sonar weakspot"); `F:buffs` §1.16 sides with `W:Sonar`. Owner of the rule: `03` / overview E-13 | (Closed 2026-11-24: overview D-095 adopts `W:Sonar` L25-26; Part_dot = Part, DoTs inherit Sonar spots; Detect Vulnerability by analogy, `03` OQ-312.) | Slash tick from a hit on a Sonar spot vs on the same part without Sonar |
| OQ-431 | (Closed: adopted in overview 6.2.) Add class (u) "user-enabled buff" to overview 6.2: ability buffs, vulnerabilities, squadmates' auras, focus, companion and squad buffs enabled in the scenario apply in every T-02 mode with their user inputs (§4.1) | adopted | matches overview T-13 … T-19 and the inspiration (JS L9104-9109, L8668-8744) |
| OQ-432 | Timing-stat effects with random triggers under `simulated`: constant user uptime (`06` §5.9, default 1) or the E-4.9 steady state iterated to a fixed point with the fire rate (at most 20 iterations, relative tolerance 1e-6)? | user uptime, aligned with `06` (`06` OQ-621 owns the conflict with overview 6.2) | manager decision; `08` MC-vs-EV comparison of Arcane Velocity on a pistol |
| OQ-433 | Do earlier pellets' Cold procs count for a later pellet's Secondary Shiver term (CO rule) or not (sibling-debuff rule of CD-04)? | they count (E-4.1, E-4.2) | Shiver shotgun pellet numbers on a fresh target |
| OQ-434 | (Closed: adopted in the register.) Change register row D-060's Toggle from `—` to `Compat` (compatibility profile n_COL = 10), so oracle tests may use Secondary Shiver | adopted | – |
| OQ-435 | Ripper's Wail: decay rate of the Heat bonus (page: "?%/s") and whether the bonus raises Heat DoT | user value; raises DoT (U38 rule for elemental augments) | timed Heat readouts after the last Backbeat; Heat tick with and without the buff |
| OQ-436 | Secondary Enervate hit units: does an extra hit in the same game tick as its parent count as a separate hit? Do projectiles of one shot always register once on a single target? Does a zero-delay child instance (an AoE explosion on impact) count as a hit separate from its parent pellet? Do simultaneous children of one shot merge (`W:Secondary_Enervate` L45: Kompressa's delayed explosions "if the explosions happen to overlap they will register as one hit"; the game varies that delay over 0.6-0.8 s, while the data's fixed delay (0.6 s, `D:Kompressa Prime` `explosion_delay`) makes the engine's explosions of one shot simultaneous, so merging them would undercount)? Do the big crits of a shot and of its zero-delay explosion count once for the reset counter (L69)? | separate hit; once per shot; separate hit; each child one unit (§4.1); once per grid time (E-4.21: b rises at most once per grid time; TV-04-56 (f)) | Enervate stack counter with Xata's Whisper on and off; shotgun-sidearm projectile weapon; rank-0 Enervate on a weapon with an impact explosion: the bonus after a shot whose projectile and explosion both big-crit (+10 % if the two count once, 0 if the explosion resets again) |
| OQ-437 | Finisher mode (overview T-34: off / ground / stealth / back / front / universal); is q'_t quantized on the 1/32 grid with halved bonuses? | T-34 as listed; quantized | manager decision; finisher numbers with one elemental mod |
| OQ-438 | Deadly Maneuvers: factor ×5 (rank table "+400%", inspiration `mult_crit_chance: 4`) or ×6 (page example 108.14 % → 648.84 %)? Overview 6.3 now names Deadly Maneuvers as the game source of `mult_crit_chance` | ×5 | Magnus headshot crit numbers after a dodge |
| OQ-439 | Does the Mecha Empowered aura count towards the Mecha set count? | no (page bug note) | arsenal set count vs mark interval in mission |
| OQ-440 | Grave Spirit vs Doomed targets: does +1.00 × Str replace or add to the +0.50 × Str? | replaces | Dagath crit numbers on a Doomed and a non-Doomed target |
| OQ-441 | Melee Afflictions seed: does the Proc MBD include the source hit's CO term and `G` members? Is the trigger table (Overguard, frozen) current? | no; yes | Afflictions tick numbers with Condition Overload on and off |
| OQ-442 | Dread Incarnon form (row 36, `multiplying`) below 50 % health: does Hitman's Opportunity multiply `B_ref` (perk note "ignores the base damage increase from the same perk", read as covering both forms), is the flat excluded from the whole CO factor, or does the general multiplying rule (flat included, from the Kunai GunCO measurement) apply? | `cond_flat_excluded`: only Hitman's Opportunity multiplies `B_ref` (E-4.3; TV-04-44) | Dread Incarnon form hits on a target below and above 50 % health, with and without Galvanized Aptitude and 2 external statuses |
| OQ-443 | Forms the sources leave open for the entries added in review (§5.3, §5.6): Hata-Satya bucket and cap; Necrophagic Vigor duration; Dreadful Killshot lower-rank steps (current health settled, `W:Dreadful_Killshot` L29; whole steps per L32 against the stats table's continuous `75·3.60/v` health column); Pain Points stack timer; Flux Overdrive waveform; Sentient Surge maximum tendrils; random-status distribution of Amanata Pressure and Higasa Serration; Final Tap and Triple Tap hit unit (both Conclave-exclusive, `09` E-9.7a: matters only for user-supplied builds); whether a `hits_within` firing consumes its hits, so that the next firing needs k new ones (E-4.9); Styanax rounding; Mesa additivity; Banshee Puncture uptime; Leaded Gas trigger unit uses the buff (`uses_own_trigger`, `W:Leaded_Gas` L34; UNVERIFIED for the triggering pellet itself); Eximus Advantage on a non-weak-point headshot part; Lohk Canticle on its wielder; Rifle Amp on exalted rifles and bows, Shotgun Amp on shotgun sidearms, Violet primary Electricity on exalted primaries (§5.8, §5.9) | as stated in each row (UNVERIFIED); `hits_within` does not consume (every k-th or later hit within Δt fires) | page updates; arsenal and in-mission readouts; Sudden Justice with hits at 0, 0.15 and 0.25 s: the buff ends at 2.25 s if the third hit fires, at 2.15 s if the second hit consumed the first; Dreadful Killshot at rank 3 with 1700 current health (3.52 whole steps, 3.60 continuous) |
| OQ-444 | Exalted Blade family waves (rows 188-189, `07` OQ-741): (a) the page measured "Light Waves" (adding, 2.0) and "Heavy Waves" (multiplying) on Exalted Umbra Blade only; do they hold for Exalted Blade and Exalted Prime Blade, whose data is identical, or do those take the page's default (D6)? (b) Does the stance r_in (Exalted Blade 1.22-1.30) also multiply the CO term of a light wave that has its own row? | (a) all three (rows list them; Decision, UNVERIFIED); (b) no, r_in = 1 on a row-covered wave (`07` E-7.21) | Neutral input 1 wave (300 %) with Condition Overload and 2 external statuses, Str 1, no other mods, point blank, on Exalted Blade and on Exalted Umbra Blade: 3,150 (rows, r_in 1), 3,822 (r_in·ρ_co), 2,286 (D6 with r_in 1.28) (TV-04-46, `07` TV-07-22) |
| OQ-445 | `on_status(s)` stacking arcanes and multishot: do the pellets of one shot that each deliver a proc of s add one stack (`W:Cascadia_Flare` L33: "via Multishot … in a single hit will not generate multiple stacks"; `W:Arcane_Hot_Shot` L49: "two or more procs of Heat at once to one enemy grants only one stack") or one per pellet (L33: "Only one stack can be added per damage instance")? The Primary Frostbite, Primary Blight and Conjunction Voltage pages say neither | Cascadia Flare `hit_unit = shot`; Primary Frostbite, Primary Blight, Conjunction Voltage `pellet` (the default) | stack count after one shot of a multishot weapon whose every pellet delivers Heat (Cold, Toxin, Electricity) |
| OQ-446 | Battacor alt-fire (§3.2 `battacor_charges`): does the charge multiplier also scale the "Secondary Fire AoE" explosion; is the data damage (208) the one-charge value; is one use always a full 3-charge discharge? | yes; yes; yes (`06` E-6.14a full gauge) | alt-fire beam and explosion damage numbers at 1, 2 and 3 charges |
| OQ-447 | Biting Frost critical damage against frozen targets: +1.00 (the in-game description, WFCD `levelStats`, ranks +0.29 / 0.50 / 0.75 / 1.00) or +2.00 (`W:Biting_Frost` stats table, whose critical-damage column repeats the critical-chance column, `Module:Mods/data` and the inspiration, D-429)? | +1.00 (§5.11) | arsenal or in-mission critical damage of a weapon on a frozen target with the augment equipped on Frost |
| OQ-448 | Incarnon perk forms left open by their pages (§5.12 rows of spec round B): stack timers where none is stated (`independent`); Ready Retaliation's evaluation point (the Boar page: the bonus applies only after the triggering reload, L73; `06` §5.9 counts it for that reload); Stormburst MS0+ (a flat count) vs ΣMS; Steadfast Grit as M_cdf; Devastation Cascade persistence and its user stack count; Flashing Bleed without a fire-rate factor; Sequential Skullbuster's reset by a non-weak-point hit; Feigned Retreat ignoring its own flat X | as stated in each row (UNVERIFIED) | arsenal readouts and in-mission tests per perk |
| OQ-449 | Incarnon flat attack filters (§5.13 "Per-perk attack filters"): (1) does the flat of the Paris, Dread and Miter perks reach the uncharged bow shot; (2) do the Stug flats reach the Incarnon Form Bounce Explosion; (3) do the page bug notes hold (Obex and Destreza evolution II flats do nothing, Okina's reach only the spectral daggers)? | (1) yes, every attack; (2) yes; (3) yes: X = 0 for Obex and Destreza, the daggers only for Okina (D-427) | an uncharged Paris shot with and without Deadly Pace; Stug bounce-explosion damage with and without Blazing Barrel; Simulacrum hits with and without the Obex, Destreza and Okina evolution II perks (Okina: a strike and a spectral dagger) |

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

**TV-04-12: stealth (E-4.16).** CDM = 3.0, h = 1. Rank 30: SDB = 7, c_0 = **8**, c_1 = **10**, c_2 = **12**;
rank 15: SDB = 4, c_0 = 5, c_1 = 7; rank 0: SDB = 1, c_0 = 2. Proposed rank-40 form (OQ-407) at rank 30:
SDB = **5.5**, at rank 40: **7.0**.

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

**TV-04-15: Primary Compression (§3.1) on Acceltra (catalogue row 1, adding, ρ_co = 26/35).** R_mod = 4.0 m, rank 5:
bonus = 0.8 × 4.0 × 1.00 = **3.20** (with Primed Firestorm R_mod = 5.76: **4.608**). B' = 35, B_co = 26, A = 1.65,
C = 1.6, G_F = 1 + 3.2: Y = `35 × 2.65 × 4.2 + 26 × 1.6` = **431.15** (without Compression **134.35**).

**TV-04-16: Primary Plated Round (§5.4).** Mag 25, empty reload: A += **1.677051**; Mag 40 empty: **2.121320**;
Mag 80 with 40 left: **1.5**; Mag 120 with 80 left: **1.224745** (`W:Primary_Plated_Round` values 167.71 %, 212 %,
150 %, 122 %). Inspiration (D-401, `round2(0.33·sqrt(Mag))`, independent of the rounds reloaded): Mag 25 → 1.65,
Mag 40 → **2.09**, Mag 80 → **2.95**, Mag 120 → **3.61**.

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

**TV-04-22: Melee Doughty (§5.4; `W:Melee_Doughty` example).** Destreza Prime (IMP 20.4, PUN 119, SLA 30.6), Auger
Strike +1.2 Puncture, Drifting Contact +0.4 SC, Weeping Wounds at 12× (+4.4 SC): share `261.8/312.8` = 0.836957,
SC = `0.2 × 5.8` = 1.16; `10 × 0.836957 × 1.16 × 1.0` = 9.708696 → **+9.7** (CD_abs).

**TV-04-23: Arcane Bellicose (§5.5).** Max health 2480 → **+0.60**; 2479 → **+0.59** (round(59.496) = 59); 2980 →
**+0.72**; 3500 → **+0.72** (cap). The class (c) count is the rounded percentage: 2480 health gives m_e = 60 (not 9
whole steps × 6 = 54).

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

**TV-04-31: child projectile default D5a (row 202).** Kuva Bramma "Cluster Bomb Contact": B_ref = 49, ρ_co = 187/49
= 3.816327, A = 1.65, C = 1.6: `49 × 2.65 + 187 × 1.6` = **429.05** (D6 would give 208.25).

**TV-04-32: `co_dot_mode` (E-4.7).** Tysis normal attack: B' = 49, A = 2.2, C = 1.6: hit Y = **235.2**; status-DoT
seed (exclude, F = 0, G = 1) = **156.8**. Pox "Poison Cloud" tick (row 130, `per_tick`): B' = 20, B_co = 2.5 × 20 =
50, A = 2.2, C at the tick 1.6: Y = **144.0**.

**TV-04-33: adding CO on a `two_bucket` attack (E-4.5).** B' = B_co = 200, A_m = 1.2, A_w = 1.5, G_F = 1, C = 1.6:
`(200 × 2.2 + 200 × 1.6) × 2.5` = **1900.0**.

**TV-04-34: multiplying row with ρ_co = 0.2 (OQ-428).** Tenet Agendus "Energy Disk": B' = 2880, A = 1.2, C = 1.6.
Engine (E-11, `(1 + ρ_co·C)`): **8363.52**; the superseded form `(1 + C)`: 16473.6.

**TV-04-35: κ_ms (OQ-428).** Tenet Detron normal attack, 2 pellets, B' = B_ref = 26, A = 1.2, C = 1.6. Engine
(E-11, κ = 0.65 on pellet 1): 98.8 + 84.24 = **183.04**; the superseded form (full term on every pellet): 98.8 per
pellet, shot 197.6.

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

**TV-04-39: Parasitic Link (E-4.10, §3.1).** Own Strength 1.3, Nidus Strength 1.0: Str_new = `1.3 × 1.25` =
**1.625**; damage factor in G_F **1.25**.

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
second on the target, CC 0.90 (P(k = 0) = 0.10), SC 0.50 (no on-crit or forced proc: P(no delivered proc | k = 0) = 1 − SC = 0.50), D = 10 s, m = 3, g = 1.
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

**TV-04-49: D-056 compat count in DoT seeds (§2.13).** Adding, B' = B_ref = 100 (Slash 50, Corrosive 50), A = 1.65,
b_co = 0.8, G_F = 1, ρ_co = 1, T-05 `weapon_types`, T-06 on; live before the instance: Corrosive and Heat (no Viral
stack); the instance applies one Slash proc. Compat profile: hit n = 2 + 1 = 3, Y = **505.0**; Slash seed
n = |{COR, HEA, SLA}| + 1 = 4, seed Y = **585.0** (inspiration `100 × (4 × 0.8 + 2.65)`). T-05 `manual(5)`: hit and
seed **665.0**. Game profile (D-056 compat off): the seed takes the instance's n, 3 under T-05 `weapon_types` and
|{COR, HEA, VIR (T-06)}| = 3 under T-05 `expected` in MC (the own Slash proc excluded), seed Y = **505.0**.

**TV-04-50: Incarnon radial rows (rows 11, 14, 148; §2.14 "Incarnon radial rows").** Adding, `co_ref = self`,
ρ_co = 1, B_co = B_ref of the radial (data), B' = B_ref + X with the stated X on the radial, A = 1.65, C = 1.6,
G_F = 1. Directly hit target (`direct_target_only`), Y = B'·2.65 + B_ref·1.6; any other target in the radius gets
`none`, B'·2.65. Zylok, X = 0 (B_ref 600): **2550.0** (other target 1590.0); Zylok Prime, X = 0 (700): **2975.0**
(1855.0); Zylok Prime, X = 30 (B' = 730): **3054.5** (1934.5); Braton Prime, X = 4 (B_ref 70, B' = 74): **308.1**
(196.1); Burston Prime, X = 42 (B_ref 13, B' = 55): **166.55** (145.75). Rejected readings for comparison: the parent
ratio of §2.6 (Zylok 400/600, Zylok Prime 500/700) gives 2230.0, 2655.0 and 2734.5 on the three Zylok lines and the
same values as above on Braton Prime and Burston Prime; the withdrawn listed ratios (0.9021, 0.9459, 0.2364) give
2456.016, 2865.352, 2944.852, 302.0408 and 150.6671.

**TV-04-51: a user uptime under the three T-02 modes (§4.3 "User uptime outside `simulated`", EC-04-100).**
(a) Combining primary, inputs of `01` TV-01-28: Nikana Prime normal attack (IMP 9.9, PUN 9.9, SLA 178.2, B' = 198,
SC 0.28), Proton Snap slot 0 (Toxin +1.00 and SC_rel +0.50, class (c)), North Wind slot 1 (COL 0.9), Molten Impact
slot 2 (HEA 0.9), A = 0; the user sets u = 0.5 on Proton Snap. Quantized ratios q (/32), total `Σq·B'/32`, and
SC = 0.28·(1 + SC_rel):
- `all_max` (the uptime is not read; active): IMP 2, PUN 2, SLA 29, VIR 61, HEA 29, total **761.0625** (TV-01-28
  (a)); SC **0.42**.
- `none` (off): IMP 2, PUN 2, SLA 29, BLA 58, total **563.0625** (TV-01-28 (b)); SC **0.28**.
- `simulated` (EV, the mixture at u = 0.5): IMP 2, PUN 2, SLA 29, VIR 30.5, HEA 14.5, BLA 29, total **662.0625**
  (TV-01-28 (c)); E[SC] **0.35** (0.42 and 0.28 per state, `01` E-1.14).
- Rejected reading (iii), the constant in `all_max` and `none`: Toxin 0.5 at slot 0, IMP 2, PUN 2, SLA 29, VIR 45,
  HEA 29, SC 0.35 in both modes (its total, 662.0625, equals the mixture's only by coincidence; the types differ).

(b) `dot = "twice"` group, inputs of TV-04-41: Mecha Empowered v = 1.50, the user sets u = 0.30. `all_max`: direct
factor **2.50**, DoT seed × tick **6.25**; `none`: **1.00** and **1.00**; `simulated`: **1.45** and **2.575**
(TV-04-41). Rejected reading (iii) under `all_max`: 1.45 and 2.1025.

**TV-04-52: `hits_within` rate on a burst schedule (E-4.9).** Illustrative Final Tap, `hits_within(4, 0.05)`,
`hit_unit = pellet`: a steady period of T_per = 0.5 s (r_per = 2 /s) holding one burst of 5 single-pellet hitscan
shots at offsets 0, 0.0125, 0.025, 0.0375 and 0.05 s. f_a = 1: units 4 and 5 fire (unit 5 counts unit 1 at exactly
Δt = 0.05 s, inclusive), 2 firings per period, **λ = 4.0 /s**. f_a = 0.8: unit 4 `0.8 × 0.8³` = 0.4096, unit 5
`0.8 × P(≥ 3 of 4)` = `0.8 × 0.8192` = 0.65536, per period **1.06496**, **λ = 2.12992 /s**. Units 1 to 3 never fire
(fewer than 3 earlier units within 0.05 s; the previous burst ends 0.45 s earlier). Rejected forms: the Poisson form
at the mean rate (λ_of = 10 /s and 8 /s, λ_of·Δt = 0.5 and 0.4) gives 0.143877 /s and 0.063411 /s; a firing that
consumes its hits fires at most once per burst, at its 4th hit (unit 4 when units 1 to 4 all hit, else unit 5):
2.0 /s at f_a = 1 and 1.47456 /s at f_a = 0.8 (P(≥ 4 of 5 hits) = 0.73728 per period; exact over the 32 hit
patterns of a burst).

**TV-04-53: `on_miss` rate (E-4.9).** Illustrative Double Tap reset: 4 shots/s, MS 2.4 (2 pellets with probability
0.6, 3 with 0.4, `02`), T-41 f_a = 0.5: P(miss) = `0.6 × 0.5² + 0.4 × 0.5³` = **0.2**, rate **0.8 /s**; at f_a = 1
the rate is **0**. Rejected per-pellet reading `pellets/s × (1 − f_a)`: 4.8 /s.

**TV-04-54: next shot after a trigger (E-4.9).** (a) Longbow Sharpshot (G_F `1 + 3.00`), one arrow per shot, every
arrow a weak-point hit (wp = 1): every shot after the first uses it, P = **1.000000**, mean factor **4.000000**
(`W:Longbow_Sharpshot` §Notes); the Poisson use form `1 − e^{−λ·T_u}` with λ·T_u = 1 would give 0.632121
(factor 2.896362). (b) x = `on_crit` with chance 1 (illustrative), CC 0.30 on each of 2 pellets per shot:
P = `1 − 0.7²` = **0.51**; the bound min(rate of x, shot rate) / shot rate = 0.60; Poisson `1 − e^{−0.6}` =
0.451188. (c) Sagek Prime's chance 0.06 with the inputs of (b): P = `1 − (1 − 0.06 × 0.30)²` = **0.035676**
(Poisson 0.035360).

**TV-04-55: `on_status(s)` rate per hit unit (E-4.9, OQ-445).** Illustrative: 0.25 shots/s, 2 pellets per shot
(n_p = 2 certain), each pellet one instance with SC 1.5 (N = 1 or 2 with probability 0.5 each, `02` E-2.12) and Cold
weight w = 0.5 in the rolled type draw, no forced or triggered procs, ς = 1, no immunity, f_a = 1, chance 1, g = 1,
m = 40. Per pellet A_COL = `1 − Γ(0.5)` = `1 − (0.5 × 0.5 + 0.5 × 0.25)` = **0.625** (E[N_COL] = 0.75); per shot
`1 − 0.375²` = **0.859375**. (a) `hit_unit = pellet` (Primary Frostbite form): **1.25** trigger events per shot,
λ = **0.3125 /s**; with D = 12, the Poisson steady state of `08` E-8.15b `shared_lose_all` gives p = `1 − e^{−3.75}` =
0.976482 and E[stacks] **25.494428**. (b) `hit_unit = shot` (Cascadia Flare form, OQ-445): **0.859375** per shot,
λ = **0.21484375 /s**; with D = 10, p = 0.883334 and E[stacks] **7.518468** (per pellet instead: λ = 0.3125 /s,
18.153125). Rejected proc-rate reading, λ_s = `0.25 × 2 × 0.75` = 0.375 /s (1.5 procs per shot): E[stacks] 32.078027
at D = 12 and 25.494428 at D = 10. A simulation of 10^6 shots gives 1.2502, 0.8595 and 1.5000 per shot.

**TV-04-56: hit units of extra hits and child instances (§4.1, E-4.9, E-4.21).** Illustrative, f_a = 1, chance 1. (a) One
secondary shot of 2 projectiles (n_p = 2 certain), each with one zero-delay AoE explosion (`06` E-6.24: n_child = 2),
Toxic Lash on (one extra hit per pellet of a direct or radial instance, §6.2: 4 extra hits): 8 instances; `on_hit`
trigger units per shot: `pellet` **8**, `shot` **7** (1 for both projectiles, 2 explosions, 4 extra hits; Secondary
Enervate's units, E-4.21), `instance` **8**. (b) One light melee input of 2 strikes with Toxic Lash: 4 instances;
`instance` **4** units, `input` **1** (Melee Animosity gains 1 stack, not 3). (c) `on_crit` with `hit_unit = shot`,
CC 0.30 on each projectile and each explosion, no extra hits, 0.5 shots/s: per shot `1 − 0.7² + 2 × 0.30` = **1.11**
trigger events, λ = **0.555 /s**; the explosions counted inside the shot unit would give `1 − 0.7⁴` = 0.7599 per shot
(0.37995 /s). (d) Secondary Enervate at rank 0 (reset after 1 big crit), CC_E-5 = 1.00, no Vigilante, one hitscan
pellet per shot, Toxic Lash on, fewer than 30 units per second. Per shot there are two units: the shot unit, then its
extra-hit unit. Shot 1: CC 1.00, so k = 1 is certain; h = 2 after both units. Shot 2: CC 1.20, P(k ≥ 2) = 0.2. The
shot unit sets h to 3, and on a big crit b = 1 = r + 1 resets the state to (0, 0). The extra-hit unit carries its
parent's k ≥ 2 but raises only h. Before shot 3: P(h = 1) = 0.2, P(h = 4) = 0.8, E[h] = **3.4**, E[CC] = **1.34**.
Rejected: an extra-hit unit that raised b with its parent's tier would reset again, giving E[h] = 3.2 and E[CC] =
1.32 (python3, exact fractions; a simulation of 4·10^5 runs gives 3.3988 and 3.1966). (e) Rank 5, CC_E-5 = 0.5, no
Vigilante, one hitscan pellet per shot, Xata's Whisper on (an extra-hit unit after each shot unit), fewer than 30 units
per second (E-4.21 EV, steady period of two units): the shot units use CC̄_E,u = **1.607273** (E[h] = 11.07273); the
extra-hit position has 1.507273 (E[h] = 10.07273), which no instance uses. Rejected: the mean over all units,
1.557273 (TV-04-21 without the extra hit: 1.279708). (f) Rank 0, one projectile per shot with one zero-delay AoE
explosion, CC_E-5 = 1.5 on both, no Vigilante, no extra hits: projectile **1.593797**, explosion **1.572082** (b rises
at most once per grid time). Rejected: b raised per unit, 1.563952 at both. python3: power iteration of the per-position
chain to its stationary state; simulations of 10^6 shots give 1.6074 and 1.5937 / 1.5722.

**TV-04-57: whole steps and `value_cap` (§4.2; §5.3 Dreadful Killshot, Necrophagic Vigor; §5.6 Airburst Rounds,
Critical Surge, Thrall Pact).** (a) Necrophagic Vigor, a full reload from empty (D = half the maximum health), each of
CC_rel and CD_rel: rank 2 (v = 0.14), maximum health 1040: D = 520, 26 steps, `26 × 0.14` = 3.64 → **3.60**, the page's
minimum maximum health for the cap at rank 2; rejected stack cap `floor(3.60/0.14)` = 25: at most **3.50**, already at
1000 health. Rank 3 (v = 0.16), 920 health: 23 steps → **3.60** (stack cap: 3.52). Rank 5, 1000 health: 25 steps →
**3.60**; half the magazine reloaded (D = 250): 12 steps → **2.40**. (b) Dreadful Killshot rank 5, current health
1000: 13 steps → **2.60**; 1349 → **3.40**; 1350 → **3.60**; 2000 → **3.60**. Rank 3 at the table's 1688: 22 steps →
**3.52** (the continuous reading, OQ-443: 3.60). (c) Airburst Rounds, Str 2.0 (0.80 per enemy hit): 6 hits →
**4.80**; 7 hits → 5.60 → **5.00**. Critical Surge, Str 1.0: 10 m → **1.00**; 30 m → **2.50**. (d) Thrall Pact page
example: base 100, Serration 1.65, Str 1.3, 4 Thralls: `100 × (1 + 0.25 × 1.3 × 4 + 1.65)` = **395**; 7 Thralls at
Str 2.0: **615**. python3, exact fractions for (a) and (b).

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

Third tail round (2026-11-27). One issue, checked against overview E-7, `02` §2 and E-2.10, `05` EC-05-61 and
`W:Enemy_Body_Parts` L37 (fetched live: `non_body` hitboxes are "neither bodyshot nor headshot locations (no effect
from Meticulous Aim)"), and applied:

- Meticulous Aim (§5.3): ΣBP now applies to hits that are neither headshots nor `non_body` parts (radial instances
  included, `02` OQ-228), matching overview E-7's `non_body` branch Part_B = 1 and `02` TV-02-05 / `05` TV-05-42.

Fourth tail round (2026-11-27). One issue, checked against `02` E-2.16 (`x_HM = Bernoulli(p_HM) if k ≥ 1`) and `08`
E-8.15 as revised, and applied:

- `on_plain_hit` probability (§4.1, E-4.9, TV-04-47): now Π over the unit's instances of P(k = 0)·P(no delivered
  proc | k = 0), the per-instance form of `08` E-8.15; the unconditional P(no delivered proc) undercounted for on-crit
  proc sources (Hunter Munitions). TV-04-47 has no on-crit proc, so its numbers are unchanged (recomputed:
  E[stacks] 2.126111, A += 8.504443).

Inspiration update (bundle of 2026-11-27, `min.pretty.js@7bb6`). One issue, checked against the new bundle
(L10834-10859, L12028-12033, `timelineStatus` L10100-10143, the static calls at L9239-9240, L9377, L10528) and
overview D-056 and T-05 as they now stand, and applied:

- Inspiration update (bundle of 2026-11-27, `min.pretty.js@7bb6`): DoT seeds of the bundle count the statuses live in
  the hit's timeline entry, own procs included (`getCountDifferentStatusesFromTimeline`); D-056 becomes
  `User (T-05) + Compat` with the compat note of §2.13 and TV-04-49 (new generated flag D056_CO_STATUS_COUNT, as for
  D-060 in OQ-434). T-05 is not redefined: `weapon_types` stays the deterministic count that 08 E-8.10 uses in EV,
  and the compat profile is MC-only (08 §11.1). The immunity test precedes the manual count (`sc ? 0 : …`, L10834),
  so the compat note gives n = 0 on an all-immune enemy even under `manual(N)`.

Contract-review spec round (2026-11-27; review items T03b-R1, C-37, DC-12, DC-16, DC-13, C-38). Six issues, checked
against `05` §13 and §13.1, `02` E-2.4, E-2.5a, E-2.11 and EC-02-79 as they now stand, `min.pretty.js@7bb6` L10385
(and the `Ga` factors of the per-layer blocks, L10870-L11942), `I:queue` §3.6 and §10, `W:Theorem_Demulcent` L6-45,
`W:Eidolon_Teralyst` L91, `W:Archon_Hunt` L117, `M:Mods` `IsAbilityAugment` and `Module:Ability/data` `Powersuit`, and
applied:

- Custom `dmgVulnerability` (§5.7, T-26): layer mask `{OG, SH, HP}`, as `05` §13 states; the inspiration defines the
  stat and multiplies every defense row by `Ga`. The Columns paragraph names the exception to the `{HP}` default.
- Melee Doughty (§5.4): SC_w is the weapon-side status chance of `02` E-2.5a (no M_sc,t term), as TV-04-22 already
  computed (0.2 × 5.8 = 1.16; unchanged).
- Mandonel field (§5.6) and the custom `status_chance_mult` (§10): `sc_mult_w` (M_sc,w) and the target-side factor in
  `sc_vuln` (M_sc,t), the two sides of `02` E-2.11, instead of the combined `sc_mult`.
- New field `ability_source` (§4.2; the `source_kind` column `05` OQ-523 asked for), with a per-entry "Source kind"
  paragraph in §5.7 and marks on the §5.13 strip rows. Passives, Necramech and vehicle abilities are false (Decision,
  UNVERIFIED); `05` gates only target debuffs, so a true flag on a §5.6 buff changes nothing.
- §5.13 hook rows cite `02` by section and id instead of stale line numbers; the Gotva Prime, Sagek Prime and
  Crystallize rows name `02`'s CC_set and SC_set.
- Theorem Demulcent (§5.5): the user input is one reached bonus per Residual element (v_HEA, v_COL, v_ELE, v_TOX,
  default 0) in place of a zone-type input, so several zones need no second entry (one arcane per build, `09`).

Contract-review spec round, tail (2026-11-27; `02` §4.2's Gotva Prime deferral, T03c-1, C-36). Three issues, checked
against `min.pretty.js@7bb6` L10592, L10655-10686 and L10701 (Sagek, by contrast, next-hit via `sd`),
`W:Gotva_Prime` L10-15, `W:Condition_Overload_(Mechanic)` L586, L588, L642, L644, `07` §7.6, `02` §3 (`cd_base_cond`),
E-2.5 with its CDM0c table and overview §2.4 `cd_base_add`, and applied:

- Gotva Prime (§5.12): the inspiration sets the crit chance of the hit whose own statuses trigger the roll; the wiki,
  which this document follows (`consume_on = next_shot`), sets the next hit's. New register row D-424 records both.
- §2.12: the shared-combo columns are authoritative on each class's first row; Four Riders and Blind Justice repeat
  Slide 100 % (`07` §7.6 as corrected); "filled only on the first row" is withdrawn. r_in is unchanged.
- Prelude of Might (§5.12): `cd_base_cond` (CDM0c, per-weapon θ_P 0.50 Braton / 0.40 Furis), not `cd_base_add`
  (CDM0+, which holds only the unconditional "Increase Base Critical Damage Multiplier" perks); the fixed "40 %" is
  withdrawn.

Contract-review spec round, tail (2026-11-27; `ability_source` row after `05`'s Polarize gate). One issue, checked
against `05` E-5.10 (P_pts 0 when `ability_debuff_immune = all`), E-5.16 (Polarize shield points none then), §13.1 and
EC-05-82, and applied:

- §4.2 `ability_source`: the list of gated places names Polarize's armor points P_pts (E-5.10) and shield points
  (E-5.16), matching the row's §5.13 Polarize mark.

Wave-1 follow-up, spec items (2026-12-01; after `06` E-6.4 gained the charge-rate bucket ΣCR, T08a-R1). Two issues,
checked against `06` §3 (`charge_sum`) and E-6.4 with its Source paragraph, `Module:Mods/data` L2183, L2197 and
L24328, and `min.pretty.js@7bb6` L2595 and L8976-8984, and applied:

- §5.3 Archgun Ace: the "Fire/Charge Rate" line is one bonus, FR +0.50 only; it reaches CT through ΣFR and is not
  also a ΣCR source (`06` Decision, UNVERIFIED), so a charged archgun gets CT0 / 1.5, not CT0 / 2.0.
- §5.1: "charge rate" lines route to `06`'s bucket ΣCR (`charge_sum`, E-6.4).

T18 spec round (2026-12-02; CONTRACTS T18-R15, ruling 4 of "2026-12-02 · Manager · Rulings on T18"). One issue: §2.6
recomputed a family `parent` row's ratio per variant while §2.14 kept the listed ratio. Checked against the cached CO
page (lines 211-227, 283-359, 505-507, 737-739), `W:Braton_Incarnon_Genesis` L51-58, `W:Burston_Incarnon_Genesis` and
`W:Zylok_Incarnon_Genesis` (fetched 2026-12-02, unchanged since 2026-10-11 and 2026-09-29), the data attacks of
`Module:Weapons/data` as built by T18 (`data/generated/weapons/`, REPORT.md lines 107-141) and `min.pretty.js@7bb6`
L9375-9420, L13206-13218; applied in a form the issue did not foresee:

- The conflict is real (rows 11, 14, 148 got different numbers from the two passages), but neither passage was right
  for those rows: their `B listed` includes the Evolution II flat (74 = 70 + 4, 55 = 13 + 42; Zylok Prime 776, see
  §2.14) and their CO value is the radial's own base, so they are now `self` rows at ρ_co = 1 and the family `parent`
  rule has no catalogue row left. §2.6 states that rule once (per-variant recomputation from the data, Decision) and
  §2.14's column note names it as the one exception to the kept-ratio Decision; "data revisions: Braton family" is
  withdrawn. The issue text swaps the two sources of the Braton and Burston numbers: 1.0 is the §2.6 value and
  0.9459 / 0.2364 the kept row ratios (REPORT.md lines 107-113).
- Ratios recomputed with python3 (data total bases: Braton and Mk1-Braton 50 / 50, Braton Vandal 65 / 65, Braton
  Prime 70 / 70, Burston 3 / 3, Burston Prime 13 / 13, Zylok 400 / 600, Zylok Prime 500 / 700, parent / radial).
  Chosen rule (`self`, ρ_co = 1): every variant 1.0000, B_co = 50, 50, 65, 70; 3, 13; 600, 700. §2.6 per-variant
  parent ratio: 1.0000 for every Braton and Burston variant (B_co the same as above), Zylok 0.6667 (B_co 400), Zylok
  Prime 0.7143 (B_co 500). §2.14 kept ratios: 0.9459 (B_co 47.295, 47.295, 61.4835, 66.213), 0.2364 (0.7092,
  3.0732), 0.9021 (541.26, 631.47). Only the chosen rule reproduces the page's three CO values (70, 13, 700).
- No new register row: the inspiration's flat path gives the chosen rule's `(B' − X)·C` on these radials, and its "no
  CO on AoE" without a flat is D-059. D4's default (parent base) is unchanged; D4 and OQ-429 now say that the
  Incarnon radials do not follow it and record their own-base reading as the alternative for an uncatalogued
  Incarnon radial (Onos).

Spec round on the engine requests of T14 and T13b (2026-12-02; CONTRACTS.md T13b request R-T13b-4, manager ruling 7).
One issue, checked against §4.3, overview §6.2, `01` E-1.14 and TV-01-28, `08` §5.10 and E-8.9 step 4c,
domain-model.md §9.4, §12.2 and §16 (its Galvanized Aptitude example already keeps the `all_max` value under an
uptime override), engine.md §7.4, and the provisional code (`compile/conditions.rs` `decide`, test
`uptime_override_outside_simulated_is_no_gate`), and applied:

- User uptime outside `simulated` (§4.3 new paragraph, class (c) cells of the table, EC-04-100, TV-04-51): reading
  (i). On an effect that T-02 governs, a user's `u_e` and `m_e` are `simulated` inputs; `all_max` and `none` keep their
  point masses in linear and nonlinear uses; a class (u) buff's own uptime applies in every mode. Reading (ii) (the
  mixture in every mode) was rejected because it puts gates into the point-mass modes; reading (iii) (the constant
  `u·v·m` in linear uses) because it is E-1.14's forbidden point value on a combining primary, the rejected
  `(1 + u·v)²` on a `dot = "twice"` group, and splits one effect between its uses. The UI marks the uptime as not
  applied in those modes. The on-time and period of a user uptime in MC (request R-T13b-1) are not decided here.

Spec round follow-up on R-T13b-1 (2026-12-02). One issue, checked against `08` E-8.18 (its user-uptime rows and the
Decision paragraph after it) and TV-08-33, and applied:

- §4.3 "Nonlinear use of a partial uptime": the MC sentence named only an effect's own on-time and period, which a
  user's uptime lacks; it now points to `08` E-8.18, which owns that rule (Decision, UNVERIFIED). No change to what
  the engine computes.

Spec round tail on R-T13b-4 (2026-12-02; after `01` E-1.14's `state` line was revised). One issue, checked against
`01` §4.16, E-1.14 and its review note of that date, `08` §5.10, EC-04-49 and EC-04-94, and applied:

- §4.3 "User uptime outside `simulated`": the first item quoted E-1.14's old "all_max and none: point masses"; it now
  quotes the revised text (classes (a) to (c), a user's uptime included). The second item now says that a class (u)
  buff's contributions to the composition with 0 < u_e < 1 (non-combining elements, and P_t entries such as the
  Mandonel field's) enter ST-2 and ST-3 as the on/off mixture in every mode, since "adds no gate" read as if only
  combining elements were nonlinear. No result of TV-04-51 changes.

Spec round on the engine requests of T15a and T16 (2026-12-02; CONTRACTS.md T15a request R-T15a-12 (f),
`docs/project/inputs/engine-triage-T15a-T16.json`). One issue: E-4.9 gave no EV rate for several class (b) triggers of
§4.1. Checked against §4.1-§4.3, the §3.2, §5.3, §5.4 and §5.12 rows that use them, `08` E-8.13, E-8.15, E-8.15b
and §4.1, `07` §6.9, §7.5, §9.4, domain-model.md §12.1 (DC-24: `combo(n)` is a combo-state predicate),
`W:Double_Tap` §Notes, `W:Longbow_Sharpshot` §Notes, `W:Strun_Incarnon_Genesis` L61-72, `W:Final_Tap`, WFCD
`levelStats` of Final Tap, Triple Tap and Sudden Justice, and the provisional code (`ev/steady.rs`
`trigger_per_period`, `mc/sim.rs` `trigger_fires`, `mechanics/conditions.rs` `count_within`), and applied in a form
that departs from the issue's examples where they were inexact:

- E-4.9 now lists a rate, or "not an event", for every class (b) trigger of §4.1, plus `on_status(any)`,
  `on_melee_input` and `on_throw` (the domain model's ids, now named in §4.1); the crit triggers are per hit unit,
  as `08` E-8.15 already had them. TV-04-52 to TV-04-54 (python3).
- `on_miss` is per shot, P(no pellet of the shot hits) = E[(1 − f_a)^n_p], not "units/s·(1 − f_a)": the page resets
  the bonus only when the whole shot misses.
- `hits_within`: the issue's Poisson count at the mean rate (T15a's form) ignores bursts (TV-04-52: 0.14 /s instead
  of 4.0 /s); the rate is the exact Poisson-binomial over the steady period's units. A firing does not consume its
  hits (Decision, UNVERIFIED, OQ-443); `mechanics/conditions.rs` currently consumes them (T14's Decision, made while
  04 was silent).
- `next_shot_after(x)`: min(rate of x, shot rate) is only an upper bound; the trigger is x with `consume_on =
  next_shot`, and a shot uses it with the exact per-use probability (TV-04-54: 1.0 for Longbow Sharpshot on
  every-shot weak-point hits, where the Poisson use form gives 0.632).
- `combo(c)` and `while_firing` are not events (no rate); `combo(c)` reads 07's combo model, as DC-24 implemented it.

Spec round tail on T15a/T16 (2026-12-02; `docs/project/inputs/spec-tail-T15a-T16.json`). Three issues, checked
against `02` E-2.15 to E-2.18 and OQ-218, `03` §6.4, `08` E-8.2, E-8.15 and E-8.15b, `M:Arcane` (Longbow Sharpshot
`IsRefreshable = true`), `W:Gotva_Prime` L10-15, `min.pretty.js@7bb6` L10681-10685 and L10771, `07` §6.9,
domain-model.md §12.1 and the provisional code (`ev/steady.rs` `trigger_per_period`, `mc/sim.rs` `any_delivered`),
and applied:

- E-4.9 and §4.1 `on_status(any)`: every delivered proc counts, the procs of `02` E-2.15 and E-2.16 included (§4.1's
  definition and `03` §6.4 over the pointer to π_any, which `02` narrows for Encumber). Beyond the checker's text,
  E-4.9 now gives the per-instance form P(no delivered proc | k = 0)·(1 − P(k ≥ 1)·p_HM·h), which reuses
  `on_plain_hit`'s factor; a `python3` enumeration over rolled, IB, Welt, Hunter Munitions and Seeking Talons draws
  with ragdoll and immunity matched it to 5e-16 (no test vector changes).
- E-4.9 `next_shot_after`: the per-use product is exact for a `refresh` stack or one without a duration; a
  `no_refresh_while_active` stack with a finite D takes `08`'s E-8.15 chain, as `08` E-8.15b says.
- E-4.9 `combo(c)`: the threshold is x, not c (M(c) ≥ x, 8 for Amanata Pressure).

Third tail of the spec round on T15a/T16 (2026-12-02; `docs/project/inputs/spec-issues-T15a-T16.json`). Four checker
issues, checked against `02` E-2.12 and E-2.15 to E-2.18, `03` §6.4 and §13 E-3.10, `08` E-8.2, E-8.15, E-8.15b and
its review note "Second tail …", the cached `W:Cascadia_Flare` (L33, L55-56) and `W:Arcane_Hot_Shot` (L49, L60),
`W:Primary_Frostbite` (L29, L50), `W:Primary_Blight` (L29, L36) and `W:Conjunction_Voltage` (L28, L46, L48-50), fetched
2026-12-02, and `min.pretty.js@7bb6` L4515-4520 and L4611-4616; all four applied:

- E-4.9 `on_status(s)`: the entry pointed to the proc rate λ_s of `02` E-2.18, while `08` E-8.15 and E-8.15b count one
  event per instance however many procs of s it delivers. The sources count per instance: `W:Cascadia_Flare` L33
  "Only one stack can be added per damage instance; applying multiple Heat status effects, such as via Multishot or
  Archon Vitality in a single hit will not generate multiple stacks", `W:Arcane_Hot_Shot` L49 "stacks are created per
  infliction of Heat status, not per proc". The Frostbite, Blight and Voltage pages say only "40 … procs to reach the
  maximum", which does not address several procs in one instance, and the inspiration has only `WITH_COND` maxima. The
  entry now gives the per-unit probability (w_ι·A_s,ι for a unit of one instance, `08` E-8.15's form for a shot or
  input unit), which both evaluators implement exactly; the §4.1 class (b) row and §1.5 ("40 stacks") follow. New
  TV-04-55 (python3; a simulation of 10^6 shots agrees).
- Cascadia Flare: `hit_unit = shot` (Decision, UNVERIFIED, OQ-445), reading L33's "via Multishot … in a single hit"
  and Hot Shot's "at once" over L33's "per damage instance"; `W:Gotva_Prime` L11 ("triggered separately for each
  bullet when using Multishot") shows that the hit unit is a property of each row. Frostbite, Blight and Voltage keep
  the default `pellet`.
- E-4.9 `on_status(any)`: h_ι is now the [delivered] factor ς_i·[SLA ∉ Imm] of `02` E-2.18. "A forced Slash proc of
  the instance is delivered", read literally, set h_ι = 0 on every instance without a forced Slash proc of its own and
  dropped the Hunter Munitions factor. A python3 enumeration over rolled, Internal Bleeding, Hunter Munitions and
  Seeking Talons draws, with ragdoll and immunity, matched the factorization to 8e-16.
- Conjunction Voltage: `shared_lose_all` is now sourced (`W:Conjunction_Voltage` L48, `W:Cascadia_Flare` L56) and
  leaves OQ-427. The row records that Electricity procs created by Magnetic status give no stack (L46), which the
  per-unit form already gives: the break proc of `03` §13 belongs to no instance.

Spec round tail 2 on T15a/T16 (2026-12-02; `docs/project/inputs/spec-tail2-T15a-T16.json`). One checker
issue, checked against §4.1, E-4.9, E-4.21, EC-04-45, OQ-436, `08` E-8.15 (this round's preamble and π' pass) and
4.2, `06` E-6.24, E-6.25 and §9.3, the cached `W:Secondary_Enervate` (L42-47, L80), `W:Melee_Animosity` (L40),
`W:Extra_Hit` (L47) and `W:Cascadia_Flare` (L33), and the generated data (Kompressa Prime `explosion_delay` 0.6);
applied:

- §4.1 made every extra hit one more unit of its `hit_unit`, which contradicted its own `input` definition and `08`
  E-8.15 for Melee Animosity with Toxic Lash or Xata's Whisper. Under `input` an extra hit now belongs to its
  parent's input unit and adds none.
- Child instances (zero-delay and delayed AoE explosions, spores, lingering ticks) had no stated unit. They now count
  like extra hits: one more unit under `pellet`, `shot` and `instance`, and part of the input's unit under `input`. A
  `shot` unit holds only the pellets of one shot, as E-4.21's "one per AoE explosion" and the Enervate page's spores
  and delayed explosions already implied. E-4.9 `on_hit` and `on_status(s)`, E-4.21 (spores), EC-04-45 and OQ-436
  follow. OQ-436 also records the page's merging of overlapping delayed explosions (L45): with the data's fixed delay
  the engine's explosions of one shot are simultaneous, so they stay one unit each. New TV-04-56 (python3).

Spec round tail 2 on T15a/T16, follow-up check (2026-12-02). Two checker issues, checked against §4.1, §6.2, E-4.9,
E-4.15, E-4.21, `02` §1, `08` A-6, G-6 and E-8.15 (crit lines and the Enervate line), the cached `W:Extra_Hit`
(L158-159) and `W:Secondary_Enervate` (L69); both applied:

- Crit tier of an extra-hit unit (§4.1, E-4.9, E-4.21, TV-04-56 (d)): an extra hit has its parent's k for `on_crit`
  and `on_tier1_crit` (`02` §1), k = 0 for Xata's Whisper (`W:Extra_Hit` L159), and never counts for `on_big_crit`
  (Enervate's one-per-tick reset counter, L69). Beyond the checker's text: §4.1 states that Melee Duplicate, the only
  tier-1 crit effect, is E-4.15's copy of a parent melee instance, which no extra hit triggers (L158: "two ...
  instances", not more), so the parent-k rule cannot add duplicates; the E-4.9 preamble names the crit tier an
  extra-hit unit shares with its parent among the correlations taken as independent. TV-04-56 (d) recomputed with
  python3 (exact fractions and a simulation of 4·10^5 runs).
- E-4.9 preamble: unit independence is now stated as an approximation (`08` A-6, G-6: the Encumber proc shared by the
  units of one proc event), not as a fact sourced to CD-03, which covers only the crit and status rolls of one instance.

Spec round B (2026-12-02; `docs/project/inputs/spec-B-input.json`). Ten checker issues, checked against §4.1-§4.3,
E-4.6, E-4.9, E-4.21, §5, `02` §1, E-2.7, E-2.17, E-2.18, `06` E-6.14a, `07` E-7.2, E-7.13, E-7.16, E-7.20, E-7.46,
§9.10, `08` E-8.15, E-8.15b, `09` E-9.7a, D-913, overview §3.3, T-18 and T-44, the cached wiki pages each row cites,
WFCD `levelStats` of the Strength arcanes and `Module:Weapons/data` (Battacor, Ruvox, Furax); all applied:

- Secondary Enervate per-unit rules (open item 1 of the T15a/T16 rounds, CONTRACTS.md R-T15b-1): E-4.21 now names the
  crit-rolling instances of a unit, gives extra-hit and expiring-Blast units no CC and no b step, raises b at most
  once per grid time (`W:Secondary_Enervate` L69; Decision, UNVERIFIED, OQ-436) and replaces the single all-unit mean
  by the stationary distribution at each position of the steady period; §1.4, §4.1, E-4.9 `on_big_crit` and OQ-436
  follow; TV-04-56 (e), (f) added (python3 power iteration; 10^6-shot simulations). Beyond the checker's text: the
  EV takes E[c] as the mixture over P_u(h), not E[c] at the mean CC̄_E,u, because `02` E-2.7's E[k] = CC_r +
  p_vig·min(1, CC_r) is not linear across CC_r = 1 (the removed "linear in CC" was wrong with Vigilante), as `08`
  E-8.15's window walk already does.
- `on_plain_hit` (open item 5): a Xata's Whisper extra hit counts with 1 − Σ_s e_s,i; the §5.12 Laetum row follows
  (example: parent SC 0.5, c_enc 0.24: 0.8944).
- E-4.6 uses X⁰ (`07` E-7.20; TV-07-04 recomputed: (3 × 200 + 150) × 2.65 = 1,987.5).
- Melee Incarnon form: field `form_scope`, legend `M_as`, seven §5.12 rows (Genesis, native +0.40, Ruvox, Furax,
  Shockwave Synergy, Nimble Scythe, Ack & Brunt), each line checked on its cached page. Beyond the checker's text: a
  `stance_exempt` field row, so that the flag `01` §4.6 and `07` E-7.20 read has a definition; Templar's Wrath's
  "+70% Heavy Attack Efficiency" with Armor over 450 (L49), which the row would otherwise drop; the §5.13 flat-perk
  row names `form_scope`.
- Conclave-exclusive mods: §5.3 rows and OQ-443 marked. `W:Measured_Burst` and `W:Explosive_Demise` were fetched on
  2026-12-02 (both {{PvPItem}}) and not added to the cache, which this worktree does not edit.
- OQ-421 settled (overview T-18, spec round A).
- Battacor: G member `battacor_charges` (§3.2) and a §5.12 row. The open question takes the next free id, OQ-446, not
  the proposed OQ-449; it also asks whether the data's 208 is the one-charge value, which the row assumes.
- Trigger ids: `external(<event>)`, `on_full_burst_hit` (with its E-4.9 rate line), `target_undamaged`, the
  stat-level paragraph, the `consume_on` note and the class cells of Motus Setup, Archgun Ace and the Strength
  arcanes. Changed from the checker's text: "no enemy within 5 m" (Vectis Incarnon Lone Enforcer) is the T-27
  distance gate of Range Advantage (§5.3), not an external event, so that the two "no enemy within N m" lines of §5
  agree; the Strength-arcane cell (in §5.5, not §5.6) names each arcane's own event (WFCD: Impetus "Unique Status
  Effects from Abilities", Ice Storm "On Enemy Frozen", Camisado "Attacks from summoned minions"), not
  `on_ability_cast` for all; Arcane Bellicose stays unconditional given the health input; Reaver's Rapture is cited
  to its page, as no §5.12 row exists; the §2.1 Latron Swift Punishment row gets its sprint-speed condition
  (`W:Latron_Incarnon_Genesis` L67, L72), which the checker listed but left unchanged.
- Galvanized Acceleration's beam-length half (`W:Galvanized_Acceleration` L2) and §5.1's ΣBL / ΣBL_flat.
- Volatile Variant: the status chance applies only to the explosion (`W:Volatile_Variant` L35).

Spec round B, second part (2026-12-02; `docs/project/inputs/spec-B-input.json`, curation items T20-R10, T20-R15,
T21-R9, T22-R7, T23-R9, T24-R2, R3, R6, R8, R9, R12, R17, R18, R19, T25-R2, R7). Ten checker issues, checked against the
cached `W:Dreadful_Killshot`, `W:Necrophagic_Vigor`, `W:Biotic_Rounds`, `W:Aero_Agility`, `W:Napalm_Grenades`,
`W:Truth%27s_Flame`, `W:Crimson_Archon_Shard`, `W:Violet_Archon_Shard`, `W:Archon_Shard`, `W:Rifle_Amp`,
`W:Shotgun_Amp`, `W:Holster_Amp`, `W:Provoked`, `W:Biting_Frost`, `W:Whipclaw` and `W:Landslide`; pages fetched on
2026-12-02 and not added to the cache, which this worktree does not edit (`W:Eximus_Advantage`, `W:Leaded_Gas`,
`W:Brain_Storm`, `W:Skull_Shots`, `W:Zazvat-Kar`, `W:Lohk_Canticle`, `W:Jahu_Canticle`, `W:Concealed_Explosives`,
`W:Entropy_Burst`, `W:Razorwing_Blitz`, `W:Tharros_Lethality`, `W:Teeming_Virulence`, `W:Elusive_Retribution`,
`W:Thrall_Pact`, `W:Enthrall`, `W:Airburst_Rounds`, `W:Critical_Surge`, `W:Peaceful_Provocation`,
`W:Blending_Talons`, `W:Concentrated_Arrow`, `W:Arcane_Truculence`, `W:Theorem_Infection`, `W:Surging_Dash`,
`W:Blood_Forge`, `W:Rubble_Heap`, `W:Accumulating_Whipclaw`, `W:Aegis_Gale`, `W:Kumihimo`); WFCD `Mods.json` and
`Arcanes.json` `levelStats`, Public Export `ExportUpgrades_en.json`, `Module:Mods/data` and `Module:Arcane/data`,
`min.pretty.js@7bb6` L1287-1291, L1832-1836, L5066-5072, L5286-5356, L5393-5410, CONTRACTS.md T24 and T25 and the
manager's rulings on them, `01` Table 4.3-A, `02` E-2.4 and E-2.11, `06` §5.9 and EC-06-90, `07` E-7.13 and E-7.17,
and `08` E-8.15. All ten applied; new constructs: effect fields `value_cap` and `uses_own_trigger` (§4.2, E-4.8) and
the bucket `Str_ex` (§5 legend); new TV-04-57; new D-425, D-426, D-428 (the checker's numbers) and D-429; new
OQ-447. Departures from the checker's text, each from the cited evidence:

- Dreadful Killshot, Necrophagic Vigor: as proposed; `max_stacks` is `ceil(3.60/v_r)`, so `all_max` reaches the cap.
  Necrophagic Vigor's drained health is half the maximum health times the reloaded fraction of the magazine (L2,
  L42-45). The §4.1 stat-level paragraph names current health.
- Eximus Advantage: `on_weak_point_hit` as proposed; a headshot on a non-weak-point head part (`05` §4.3, "Non-weakpoint
  headshot location") is not a trigger (Decision, UNVERIFIED, OQ-443), so no union trigger is needed.
- Leaded Gas: as proposed; E-4.8's last line states the `uses_own_trigger` rule.
- Strength under `derive` (§4.4): as proposed, plus a self-referential source (Peaceful Provocation) reads the Strength
  without itself; the Crimson Duration cell (§5.9) says it is not summed.
- Lohk Canticle: the kill is of an enemy the Tome marked, by any source (L28). Concealed Explosives and Jahu
  Canticle: the reasons are restated. The explosion is a mod-made attack without a data attack (the class of `06`
  EC-06-90), and Jahu Canticle strips the target through kills of other enemies (CD-11); a user can enter that strip
  as T-07.
- Biting Frost: +1.00 as proposed. The Public Export gives distinct per-rank values (+0.29 / 0.50 / 0.75 / 1.00),
  while the wiki table's critical-damage column repeats its critical-chance column. `Module:Mods/data` and the
  inspiration give +2.00, so the inspiration difference gets the register row D-429 (OQ-447 holds both).
- The build's own items (§4.1): `on_ability_cast` is for augments of cast abilities; a passive augment keeps its own
  condition (Biting Frost class (a), Rubble Heap `external`); §5.11 buffs are included; a self-only augment has no
  squadmate entry (T25-R2).
- Augment rows (§5.6, new sub-table). Razorwing Blitz also gives Diwata attack speed (L44) and keeps every stack
  until the buff ends (L29: `shared_lose_all`). Tharros Lethality and Teeming Virulence are "× Str" and "× Duration"
  (the stats tables' icons). Peaceful Provocation is +0.15 × Str capped at +0.30 (L27-28), not a flat +0.30.
  Concentrated Arrow's charged bonus is CC0+ ("+25% base critical chance", L31, L40) and only its weak-point bonus is
  CC_abs (L34, L41). Accumulating Whipclaw and Rubble Heap are rows in the new bucket `Str_ex`, not ability damage:
  Whipclaw and Landslide Fists are exalted weapons of `01` Table 4.3-A, which already delegates Accumulating
  Whipclaw's value to this document. "Kumihimo" is Koumei's ability; the augment is Kumihimo Loading. Aegis Gale's
  alt-fire is a data attack (`06` EC-06-90).
- Theorem Infection (§5.5): a combining element of the Residual zone's type on companion weapons, like Theorem
  Demulcent (`W:Theorem_Infection` L39-41: "The buff grants elemental damage matching the elemental type of the
  Residual arcane used"), not an A bonus.
- Topaz secondary critical chance and Violet primary Electricity are also tagged `primary-archgun` in the inspiration,
  so they join D-425 with the Crimson lines.

Spec round B, third part (2026-12-02; curation triage items T23-R5, R12, R16, T25-R5, R6, T26-R3, R5, R8, R9, R11,
R13, R16, T27-R2, R3, R4, T28-R4, R6, R8b, T29-R11).
Ten checker issues, checked against the cached perk and ability pages they cite, WFCD `Mods.json`, `Module:Mods/data`,
`Module:Weapons/data` and `02` E-2.4, E-2.15; pages fetched on 2026-12-02 and not added to the cache, which this
worktree does not edit: `W:Demonium`, `W:Prey_of_Dynar`, `W:Savage_Silence`, `W:Radiant_Finish`, `W:Lull`,
`W:Beguiling_Lantern`, `W:Smite`. All ten applied; none rejected. New constructs, for one implementing task: the effect
field `trigger_cond` (§4.2, E-4.9), the value `none` of `duration` (E-4.8, E-4.9), the gate `final_burst` (Burston
Forceful Finality), a gain read from the schedule (Felarx, n_load) and the class (c) stack counts of Arcane Bellicose
and Primary Overcharge. New OQ-448; TV-04-23 extended (no new vector). Departures from the checker's text:

- Arcane Bellicose: the second part kept it "unconditional given the health input"; no scenario input carries health,
  so it is now a class (c) count as Primary Bulwark is (the stat-level paragraph of §4.1 follows).
- Sacrificial Sentient part: v is the data's factor − 1 (PE and WFCD `levelStats`, `Module:Mods/data`: ×1.33 at rank
  10), not the wiki table's ×1.32 that the checker proposed; the set gives +0.4125, the pages' "+41.3%". §9's row and
  OQ-415 follow.
- Burning Hate: the checker's "trigger condition" had no definition, so it is the new field `trigger_cond`, which
  Furis Stormburst also uses. Hunter's Bonesaw: §7.2 and OQ-437 add `ground` to the finisher modes.
- Prey of Dynar is +0.50 × Str: the 75-150 % column the checker read is the Fangs of Raksh spread-radius bonus.
  Beguiling Lantern keeps the U37 layer mask (as `05` §13 states); the page's overguard bug note is OQ-417's
  alternative, and its DoT exclusion (L26) is an instance-class condition of `05` E-5.19.
- Incarnon rows (§5.12): Vectis Lone Enforcer stays the T-27 distance gate (second part of this round), not
  `external`; King's Gambit uses `02`'s bodyshot gate bs_i = 1, not wp_i = 0; Stug's Blazing Barrel reset (L60) and
  Destreza's independent timers (L81) are stated, so OQ-448 does not list them; Soma Fresh Havoc has 2 stacks;
  Felarx's `max_stacks` is min(99, magazine), so that `all_max` stays within one reload's shells; Devastation Cascade
  is a class (c) stack count, because its hits belong to another data attack; Sequential Skullbuster resets on a miss
  (U35.5.3, L205); Ready Retaliation also lists Dual Toxocyst and Lex; Zylok's partial-reload loss, Sicarus Feigned
  Retreat's flat exclusion (L56) and Obex's non-functional flat (L48, L57) are recorded; Templar's Wrath's armor part
  was already in its row, so only Anku's Guardian's Promise is added; Ruvox's impaled-target perks are excluded for
  the impaled state, not for combo points.
- Melee projectiles (§3.4): `Module:Weapons/data` has no Ceramic Dagger or Ack & Brunt throw (their attacks are
  Normal, the spectral projectile and its explosion, Slam and Heavy Slam), and the Arachne page's list names these
  weapons' Incarnon versions (L55-57), so M3 drops the two throws instead of keeping them in `single_bucket`; M3a
  names the data attacks, Okina Prime included.

Spec round B, fourth part (2026-12-02; curation triage items T26-R6, T26-R18, T27-R9, T28-R7). Two checker issues,
checked against the cached `W:Latron_Incarnon_Genesis`, `W:Paris_Incarnon_Genesis`, `W:Dread_Incarnon_Genesis`,
`W:Miter_Incarnon_Genesis`, `W:Stug_Incarnon_Genesis`, `W:Obex_Incarnon_Genesis`, `W:Destreza_Incarnon_Genesis` and
`W:Okina_Incarnon_Genesis`, `min.pretty.js@7bb6` L10376, L10813-10817 and L13206-13218, the generated attack lists
of Stug, Okina, Okina Prime and Destreza, and `05` E-5.10, D-515, OQ-537 as revised in this round. Both applied; none
rejected. New construct: the `attack_gate` predicate `mproj_mode(universal_only)` (§4.2; Okina). New D-427, OQ-449;
no test vector added or changed. Departures from the checker's text:

- Flensing Spikes (§5.7, §5.13): the strip gets its own paragraph under the strip list, worded to match `05` E-5.10's
  s_pun term (every Puncture source, before the instance, every instance of the weapon in both forms), which `05`
  already delegates to §5.7; the page lines are L99-105 (L101 the description, L104 strip immunity, L105 Acolytes),
  not L97-104. Class `–`: n_PUN is status state in every T-02 mode, as for the Heat and Corrosive strips.
- Per-perk attack filters (§5.13): the open question is OQ-449, the next free id (OQ-446 is Battacor's); D-427 fills
  the id the second part of this round left free. Rule 1 also covers Dread Hitman's Opportunity and Miter Plentiful
  Mayhem's +57 (Evolution II flats on bows with an uncharged shot), and the §5.12 Dread row, which read "charged shot
  and Incarnon form", now names every attack. Rule 1 states the default for both forms rather than only for the
  normal form, since Furis (`01` §4.6) and Stalker's Resentment (L60) apply their flats to the form too. The Destreza
  note is at L71 and L82, not L80. Okina's daggers-only filter uses the attack property `mproj_mode` of §3.4 (the
  daggers are M3a's `universal_only` attacks, the page's "base weapon damage" reading), so no per-attack key list is
  needed; Obex's §5.12 row, which already had X = 0, now points to rule 3.

Spec round B, fifth part (2026-12-02; follow-ups of `02` E-2.20, `07` EC-07-17 and `08` E-8.15 as revised in this
round). Three checker issues, checked against `02` E-2.20 and OQ-234, `08` E-8.15 and E-8.15b, `07` EC-07-17, the
cached `W:Skana_Incarnon_Genesis` (L41-47) and `W:Anku_Incarnon_Genesis` (L49-52), and `W:Prototype_Shock_Coils`
L29 (fetched 2026-12-02). All applied; none rejected. No test vector added or changed; no new construct. Departures
from the checker's text:

- Secondary Enervate EV (E-4.21): besides the list of crit-dependent quantities the checker proposed, the line states
  that a quantity of a whole unit that is a product over its instances (the `on_plain_hit` probability of a shot unit
  with several pellets) is formed at each h and then mixed, as P(unit is big) already is: the pellets of one unit
  share h, so mixing each factor separately would treat them as independent. Laetum's own `on_plain_hit` unit is the
  pellet, for which the two forms agree.
- Skana Incarnon Guardian's Promise: the row is shared with Anku's; the perk's unconditional flat X (100 / 100 / 10
  by variant column, L45-47) stays in §5.13's flat-perk row.

Spec round B, tail pass (2026-12-02; `docs/project/inputs/spec-B-tail-input.json`, the items round 3's recheck left
open for this document). Seven checker issues, checked against `06` §5.9 and TV-06-46, `08` §4.3, E-8.9 step 4d and
E-8.15, `01` E-1.1, overview T-34, and the cached `W:Felarx` (L102-107) and `W:Strun_Incarnon_Genesis` (L61-76). All
applied as worded; none rejected. No id, construct or test vector added or changed.

- E-4.8: an event that is both a trigger and a counted `reset_on` event of one effect runs the reset first, then the
  gain (Felarx Mounting Momentum, "Resets on reload", `06` §5.9; the gain-first order would leave 0 stacks after every
  reload, the `none` schedule of TV-06-46 (c)); Secondary Enervate keeps E-4.21's own order (gain, then the reset).
  The Felarx row now gives `reset_on = (on_reload, 1)`.
- E-4.8 `uses_own_trigger`: the instances of a triggering shot unit include its extra hits and child instances, as
  the Leaded Gas row and `08` §4.3 and E-8.15 already read; a delayed child lies at a later τ and reads value(τ⁻),
  which holds the trigger anyway.
- `target_undamaged` (§4.1): a delayed child of the first landed shot does not see U, as `08` E-8.9 step 4d states.
- §2.6, §4.3 timing stats, §7.2, OQ-437 and the Strun Blazing Barrel row: wording brought in line with `01` E-1.1,
  `06` §5.9 (on fire), overview T-34 (which now lists `ground`) and `08` E-8.15 (`duration = none`; the page states no
  duration, L64 and L73).
