Status: reviewed (spec)

# Damage-calculation spec, part 02: crit, status chance and multishot

This document defines, for one damage instance, everything random or location-dependent that sits between the
weapon-side scalar and the enemy side: how many pellets a shot fires, the crit chance, the crit multiplier, the rolled
crit tier and its damage factor, the body-part factor, the status chance, the number and types of procs (rolled and
forced), and the expectations of all of these for the expected-value (EV) evaluator. It refines equations E-4 to E-10
of [00-overview.md](00-overview.md). The corrections to the overview that earlier rounds of this document proposed
(former deviations V-1 to V-9) were all adopted by 00 in its revision of 2026-11-24; section 8.1 records where, and no
deviation from 00 is open.

Related documents: [00-overview.md](00-overview.md) (notation, E-1 to E-15, CD-xx, D-xxx, T-xx),
[01-damage-composition.md](01-damage-composition.md) (composition `q_t`, `r_t`), [03-status-effects.md](03-status-effects.md)
(what a proc does, stacks, caps, DoT, `punc_cc`, `cold_cd`, Tau stack values), [04-conditional-bonuses-and-buffs.md](04-conditional-bonuses-and-buffs.md)
(catalogue of every buff, arcane, shard and riven value and its condition), [05-enemies.md](05-enemies.md) (body-part
data, head-crit capability, status immunities), [06-ranged-firing-model.md](06-ranged-firing-model.md) (shot schedule,
fire rate, beams, spool, parent and child attacks), [07-melee.md](07-melee.md) (combo multiplier, heavy attacks,
stance hit data incl. forced procs), [08-evaluation-and-outputs.md](08-evaluation-and-outputs.md) (EV algorithm, MC
simulator, RNG keying), [09-build-rules.md](09-build-rules.md) (which mods and set pieces a build may contain).

Contents:

- [1. Scope and stages](#1-scope-and-stages)
- [2. Inputs](#2-inputs)
- [3. Outputs and symbols added](#3-outputs-and-symbols-added)
- [4. Rules and formulas](#4-rules-and-formulas)
- [5. Worked example](#5-worked-example)
- [6. Edge cases](#6-edge-cases)
- [7. Inspiration differences](#7-inspiration-differences)
- [8. Open questions](#8-open-questions)
- [9. Test vectors](#9-test-vectors)
- [Review notes](#review-notes)

Citation keys are those of 00 §0.2. Cached wiki pages fetched for this document and added to
`research/external/cache/wiki/`: `Hemorrhage`, `Magnetic_Welt`, `Piercing_Navigator`, `Secondary_Enervate`,
`Seeking_Talons`, `Hard_Engage`, `Meticulous_Aim`, `Target_Acquired`, `Archon_Continuity`, `Archon_Vitality`,
`Secondary_Cryogenic`, `Primary_Debilitate`, `Strun_Incarnon_Genesis`, `Boar_Incarnon_Genesis`; added during review:
`AX-52`, `Detect_Vulnerability`. Revision dates quoted below come from the MediaWiki revisions API (2026-11-23). Pages
that the Update 45 round cites were read on 2026-12-30 (Review notes).
`M:Arcane`, `M:Mods` and `M:Weapons` denote the cached wiki data modules
`research/external/cache/wiki-modules/raw/{Arcane_data, Mods_data, Weapons_data_<slot>}.lua`.

---

## 1. Scope and stages

Scope (from 00 §7.1, row `02-crit-status-multishot.md`): E-4 to E-10: crit chance (relative, absolute, floor,
Piercing Navigator, combo hooks), crit multiplier (quantization, relative, absolute, field multipliers), tiers and
Vigilante, headshots, weak points, head-crit, Sonar, body-part rules for radial and 1×-headshot weapons; status chance
(relative, absolute, Tau multiplier, per pellet, Kohm division); proc count and type selection, immunity
renormalization, ragdoll Impact; forced procs (weapon traits; stance procs as data from `07`); Hunter Munitions,
Internal Bleeding, Hemorrhage, Magnetic Welt; Secondary Encumber, Archon Continuity and Vitality, Primary Debilitate
triggers (E-2.17 to E-2.17b); multishot (floor, Acuity lock, beam merge CD-10, speargun throw). Not: status effects
themselves (`03`), body-part data per enemy (`05`). The random-type and chance procs of `04` effects (E-2.20) are rolls
of the same kind, delegated here by `04` §5.3.

Stages owned: ST-6 (body part), ST-7 (crit), and the rolling half of ST-10 (which procs an instance carries; `03`
applies them). Multishot (E-10) feeds the instance count of every stage.

Boundary rules used in this document:

- Values of buffs, arcanes, shards, rivens and their conditions are `04`'s. This document defines only the **bucket**
  each one enters and any hit-context rule (weak point, radial, heavy) that changes the bucket.
- The **default rules** of sections 4.1, 4.2, 4.3 and 4.6 (bucket of a source line no table lists) cover unconditional
  stat lines only, including the structural hit-context lines of `04` §5.1 ("Weak Point Damage", "Weak Point Critical
  Chance", headshot multiplier, "for Slide Attack", "x2 for Heavy Attacks"). A line whose wording carries a trigger or
  condition in the sense of `04` §5.3 "Uncatalogued conditional lines" ("On …", "When …", "While …", "If …", "for N s",
  "Stacks up to", "per <event or target property>", "vs" a target state, "Headshots …", "Reloading …") enters a bucket
  only through a `04` catalogue entry; without one it is excluded from every bucket, never applied as unconditional,
  and listed in the data-build report (`04` §5.3).
- The value of a stack-dependent bonus (`punc_cc(n)`, `cold_cd(n)`, Tau `0.1·n`) and the stack count rules (caps,
  timers, CD-04 timing) are `03`'s. This document defines where the value enters and how its expectation is taken.
- Body-part multipliers, head-crit capability, crit-promotion flags and status immunities are data supplied by `05`.
- Which attacks are beams, children, spool states or throws, and their fire rate, are `06`'s; combo multiplier,
  heavy flag and stance-hit forced procs are `07`'s.
- Instance kinds (00 §2.3; `08` E-8.0). The rolls of this document (E-2.4 to E-2.18) run for: direct instances
  (pellets, melee hits, Melee Duplicate copies, which are "a full copy of the hit with its own rolls", 00 E-14),
  radial instances (incl. lingering child ticks of `06` E-6.25) and merged beam ticks. Extra hits (E-14) roll no crit
  (they reuse the parent's k and c_k) and their status rule is E-14's (`04`). DoT ticks (`dot_tick`) and special
  instances (Blast fuse hit, Magnetic break proc) never roll crit, status, Hunter Munitions, Internal Bleeding,
  Hemorrhage, Magnetic Welt, Seeking Talons, Encumber or a proc-triggered arcane here (`W:Seeking_Talons`: "All
  sources of damage except for DoT Status Effects"; DoT inherits crit per E-13). In the game Melee Scourge also triggers on
  Blast proc damage and on Xata's Whisper; that is not modelled (E-2.20, OQ-241).

---

## 2. Inputs

| Symbol (00 §2.4 or added) | Meaning used here | Owner |
|---|---|---|
| `ratio_q[t]` (q_t), `ratio[t]` (r_t) | quantized and unquantized composition of the attack | `01` |
| `cc_base`, `cd_base`, `sc_base`, `ms_base` | attack data `CritChance`, `CritMultiplier`, `StatusChance`, `Multishot` (per pellet; kitgun and zaw values already assembled) | data (`06`, `07` assemble modular weapons) |
| `combo_mult` (M) | melee combo multiplier of the current hit | `07` |
| `heavy`, `slide` flags, stance hit forced procs, stance `StatusMultiplier` | per melee hit (`07` §7.5) | `07` |
| `fire_rate` (FR) | modded fire rate of the attack incl. the bow weighting of `06` E-6.1 (Internal Bleeding threshold) | `06` |
| beam flag, spool step and `kohm_pellets` (n_k), parent link (`06` E-6.23), child instances per parent shot (`06` E-6.24), `ShotType`, last-shot flag, Incarnon-form flag | per attack or shot | `06` |
| proc event grouping (all instances of one shot that land at the same time) | per shot | `08` §4.2 |
| `stacks[s]` (n_PUN, n_COL, n_TAU, combined-element stacks) before the instance | target state, CD-04 | `03` (EV distribution: `08`) |
| `punc_cc(n)`, `cold_cd(n)` | stack value functions | `03` |
| part data: `part_mult` (P_part), weak-point flag, headshot flag, head-crit flag and factor, crit-promotion flag, `crit_disabled`, `wp_bonus_ok`, `non_body`, `status_ok` | per enemy part | `05` §4.3 |
| `is_object` (object-health target: no crits, no status) | per enemy | `05` §4.1, E-5.24 |
| status immunity set `Imm` (incl. "all") | per enemy | `05` |
| ragdoll state RAG before the shot (CD-04) | target state | `03` §8.10 E-3.13 (owner per 00 §7.2; events from `07` and weapon data); EV presence probability ρ_RAG per proc event and layer view: `08` E-8.27 (E-2.13a) |
| every bonus value (ΣCC_rel entries, ΣCD_abs entries, Covenant raw value, Sonar and Detect Vulnerability factors ...) | catalogue with conditions (T-02) | `04` |
| weak-spot location L_σ and node count ν_σ (Sonar, Detect Vulnerability) | scenario | T-32 (00 §6.1; defaults below E-2.10) |
| `strength` (Str) | for Strength-scaled values | `04` / T-20 |
| T-03 hit location (incl. `part(<name>)`), T-18 flat crit (modes `flat`, `covenant` and `wrathful_advance`), T-26 custom stats, T-32 weak spots, T-38 aiming and zoom (gates of `04` entries), T-41 pellet hit fraction, T-44 entries `negative_types` and `second_slash` | toggles | 00 §6 |
| behaviour fields BP-05 `headshot_rule`, BP-15 `hits_on_target`, BP-17 `multishot_base`, BP-18 `generated_pellets`, BP-19 `extra_pellet_stats` (with its `donor` record), BP-24 `absolute_crit`, BP-26 `tau_self`, BP-29 `perk_status_share` | per attack or weapon; each names the variant of a rule below that the attack uses | `10` §2.2 (values, defaults and evidence: `10` §3.4) |
| hand-authored attack flags (1×-headshot list, speargun throw, attack without multishot or without target-state crit terms, radial instance on the parent's part, torso-only attack, conditional forced procs) | per attack | `docs/data` (section 4.10) |

---

## 3. Outputs and symbols added

Outputs per damage instance (consumed by E-12, E-13, E-14 and by `03`, `04`, `08`): pellet count `n_pel` (or merged
beam count `b`), `cc`, `cd`, `crit_tier` k (MC) or its distribution (EV), crit factor `c_k`, `headcrit` h, `part`,
`sc`, the list of procs with their source class, and the EV moments of section 4.9.

Symbols added (prefixed per 00 §0.3):

| ID | Symbol | Unit | Meaning |
|---|---|---|---|
| `ms_base_add` | MS0+ | count | flat additions to base multishot before mods (Strun Incarnon "Blazing Barrel" +0.05 per stack; Torid Incarnon "Final Fusillade" +3 on the last shot, Decision) |
| `ms_scale_base` | MS_s | count | the part of the base multishot that ΣMS multiplies (field BP-17, E-2.1) |
| `ms_lock` | – | bool | build contains an Acuity mod (Primary Acuity, Pistol Acuity) |
| `ms_applies` | – | bool | the attack draws its own pellet count from MS (false: child attacks, speargun throws and `no_multishot` attacks, E-2.1) |
| `ms_pellets` | n_pel | count | pellets of one shot (non-beam) |
| `ms_innate`, `ms_generated` | n_in, n_gen | count | pellets of a shot that do not count as made by multishot (field BP-18), and pellets that do (E-2.2a) |
| `ms_beam_count` | b | count | beams merged into one tick (beam attacks); the same symbol as `03`'s b |
| `ms_beams_on_target` | h_t | count | beams of an attack with several independent beams that lie on the target (field BP-15, 1 by default; E-2.3) |
| `cc_wp` | ΣCC_WP | bonus | the weak-point-only part of the relative crit chance (Acuity, Worthy Comradery, Cascadia Accuracy, Cyte-09 passive, riven Weak Point Critical Chance, Incarnon "on weak point hits", custom p.f) |
| `cc_hs` | ΣCC_HS | bonus | the headshot-only part of the relative crit chance (AX-52 aimed headshots) |
| `cc_slide` | ΣCC_SL | bonus | the slide-only part of the relative crit chance (Maiming Strike, riven "Critical Chance for Slide Attack") |
| `cc_abs_count` | ν_abs | 1 or 2 | how often ΣCC_abs enters the crit chance (field BP-24, E-2.4) |
| `cc_set` | CC_set | fraction | value that replaces the whole crit chance on a hit on a Crystallize growth (3.00; none by default) (E-2.4) |
| `cc_mult` | M_cc | factor | multipliers on the whole crit chance, 1 by default: Deadly Maneuvers, King's Gambit on bodyshots, custom p.d (E-2.4) |
| `cc_roll` | CC_r | fraction | `max(0, CC)`: the value the tier is rolled from |
| `cd_base_cond`, `cd_base_cond_thr` | CDM0c, θ_P | factor, fraction | conditional base crit multiplier addition and its CC threshold, per weapon perk (Braton and Furis Incarnon "Prelude of Might") |
| `crit_promo` | π_p | count | crit tiers added by the hit part (`05` field `tier_add`, 0 by default; 1 on Critical Promotion parts) |
| `crit_pk[k]` | P_k | probability | crit tier distribution of the instance |
| `crit_mean_k`, `crit_mean_c`, `crit_mean_c_crit` | E[k], E[c], C1 | – | moments of section 4.4 |
| `part_wp`, `part_hs`, `part_slide` | wp_i, hs_i, sl_i | bool | the instance is a direct hit on a weak point (incl. a weak spot) / on a headshot part / a `slide` instance (`07`) |
| `part_a`, `part_b` | Part_A, Part_B | factor | the weak-point term and the headshot or bodyshot term of E-2.10 |
| `part_hs_unique` | M_hsu | factor | unique headshot multiplier multiplicative with ΣHS (Cernos Prime 1.5) |
| `part_body_pen` | ΣBP | fraction | bodyshot damage penalties on non-headshot hits, not on `non_body` parts (Meticulous Aim 0.45) |
| `sc_weapon` | SC_w | fraction | weapon-side status chance per pellet (before target status-chance vulnerability) |
| `perk_sc` | T_p | fraction | total status bonus of an evolution perk, stored per weapon variant; divided by the attack's base pellets (field BP-29, E-2.11a) |
| `sc_mult_stance` | M_sc,st | factor | status-chance multiplier of a stance hit (`StatusMultiplier` and the stance pages, `07`), 1 elsewhere |
| `sc_mult_w` | M_sc,w | factor | weapon-side status-chance multipliers (Mandonel field ×2) |
| `sc_vuln` | M_sc,t | factor | target-side status-chance vulnerability (Tau stacks, custom p.k, Pageflight) |
| `sc_roll` | SC_r | fraction | `max(0, SC)` (merged beams: `b·SC_r`) |
| `proc_gen(z)` | Γ(z) | – | probability generating function of the rolled proc count (E-2.12) |
| `proc_any[s]` | A_s | probability | P(instance carries ≥ 1 delivered proc of s) |
| `proc_mean[s]` | E[N_s] | count | expected procs of s per instance, all sources |
| `proc_enc` | P_enc | probability | Secondary Encumber proc per proc event (`08` §4.2) |
| `proc_enc_try`, `proc_enc_first` | a_enc,i, e_i | probability | Encumber success chance of instance i if tried; P(the event's Encumber proc lands on instance i) |
| `proc_enc_cond[s]` | ε_s,i | probability | P(the event's Encumber proc is of type s and lands on i, given that i delivers a status) (E-2.18) |
| `proc_rag` | δ_rag | fraction | w_IMP if the target is ragdolled (RAG = 1 before the shot, `03` E-3.13), else 0 (E-2.13) |
| `proc_rag_p` | ρ_RAG | probability | EV: P(RAG = 1 at the proc event's time), supplied by `08` E-8.27 (E-2.13a) |
| `crit_ok` | χ_i | bool | the instance can crit: its part has `crit_disabled = false` and the target has `is_object = false` (E-2.6) |
| `st_ok` | ς_i | bool | the instance can carry procs: its part has `status_ok = true` and the target has `is_object = false` (E-2.13) |
| `part_eval` | r_i | part | the part record instance i is evaluated on: the T-03 part for direct hits (the body part for `torso_only` attacks), the body part for radial instances, the parent instance's part for `radial_parent_part` attacks (E-2.10) |
| `p_welt` | p_W | fraction | Magnetic Welt chance per instance (0.35, ×2 when FR < 2.5) |
| `p_flashing` | p_FB | fraction | Flashing Bleed chance per hit with an Impact status and no Slash status (0.50 Magistar, 0.40 Bo and Furax; value `04`) |
| `p_talons` | p_ST | fraction | Seeking Talons forced-Slash chance on a marked target: `min(1, 0.75·Str)` |
| `p_debilitate` | p_deb | fraction | Primary Debilitate chance per qualifying instance (1.0 at rank 5; value `04`) |
| `cc_cov` | v_cov | fraction | Covenant crit chance before the body and weak-point caps (value from `04`) |
| `cd_doughty` | doughty | factor | Melee Doughty absolute crit multiplier (E-2.5a) |
| `part_sonar_mult`, `part_sonar_nodes` | s_son, ν | factor, count | Sonar multiplier per node and number of highlighted nodes on the spot's part |
| `part_dv_mult` | s_dv | factor | Detect Vulnerability spot multiplier (×2.75 at max rank; value `04`) |
| `part_spot_loc[σ]` | L_σ | enum | location of weak spot σ: `hit_part` or `torso` (T-32) |
| `proc_enc_chance` | c_enc | fraction | Encumber chance per instance that delivers a status (0.24 at max rank) |
| `proc_pi_ib`, `proc_pi_welt` | π_IB, π_W | probability | P(instance has an Impact status and no own Slash / Magnetic) |
| `proc_enc_prior` | ω_i | probability | P(no instance before i in its proc event delivered the event's Encumber proc), E-2.18 |
| `proc_aug[s]` | x_aug,s | count | forced procs of s added by a random-type or chance effect of `04` (E-2.20) |

---

## 4. Rules and formulas

Numeric conventions: U-1 to U-6 of 00 §2.1. All chances are fractions; nothing is rounded to whole percent (D-017).
`floor`, `frac(x) = x − floor(x)`. f32 is used only in E-2.5 (NP-1).

### 4.1 Multishot (E-10)

```text
E-2.1  Modded multishot of an attack
  if parent(a) ≠ none (06 E-6.23):  no multishot draw. The instances of child attack a per parent shot are those of
                                    06 E-6.24 (one per parent projectile p_i, or one per hitscan/beam shot, times the
                                    child's data Multishot K_c as a cluster count, never scaled by ΣMS)
  elif speargun throw (hand flag):  MS = 1                                      ("Spear Throw" attacks, section 4.10)
  elif `no_multishot` (hand flag):  MS = 1                                      (Coda Bassocyst "Alt-Fire", section 4.10)
  elif ms_lock:                     MS = MS0                                    (Acuity: base value, every bonus and penalty ignored)
  else:                             MS = max(1, MS_b + MS_s·ΣMS')
  MS_b = MS0 + MS0+
  MS_s = MS_b           field BP-17 (`multishot_base`) = MS0, the default:  MS = max(1, (MS0 + MS0+)·(1 + ΣMS'))
       = MS_b − 1       BP-17 = MS0 − 1:  Phage and the beam of Phantasma
  ΣMS' = 1.6·ΣMS on Torid Incarnon-form attacks with Plentiful Mayhem, else ΣMS          (Decision, UNVERIFIED, OQ-230)
  ms_applies = (parent(a) = none) and not speargun throw and not `no_multishot`
```

- Child attacks: a radial child is created by its parent's hit (00 §2.3) and "AoE does not scale off multishot" for
  hitscan explosions; a launcher creates one projectile per multishot pellet, each with its own explosion (`06` E-6.24,
  `F:weapon` §10.1). Applying E-2.1 to the child as well would count multishot twice (MS² explosions per shot). `06`
  exposes no `ms_applies` field; it is derived here from the parent link and the hand flag. `ShotType = "Thrown"` does
  not identify speargun throws: their data attacks ("Spear Throw", "Spear Throw Impact") are `ShotType = "Projectile"`
  (`M:Weapons` primary L319-335), so the throw is a hand flag (section 4.10). Their "Spear Throw Explosion" child has a
  parent and is covered by the first branch.
- ΣMS sums every multishot bonus (mods incl. Galvanized Chamber/Diffusion/Hell, riven multishot of either sign,
  Vigilante Armaments, Metronome Opera, Primary Frostbite/Blight, Conjunction Voltage, Primary Overcharge, Split Flights,
  Shotgun Vendetta, Braton Incarnon Evolution II multishot, custom p.q). Members and values: `04`. Additivity of
  Shotgun Vendetta with mods is UNVERIFIED (`F:addmul` §5); it is put in ΣMS. Default rule for an unconditional line
  not listed in `04`: "+X % Multishot" is a ΣMS entry (conditional lines: section 1, `04` §5.3).
  Source: `F:core` §7, `W:Multishot` §Mechanics, §Calculating Multishot (Lex +180 % → 2.8; Hek 7 × 2.2 = 15.4).
- Floor at 1, for every weapon: "When affected by a Multishot curse, Multishot can no longer go below 1 so it will only
  have an effect if the weapon has innate Multishot, beam weapons, or Multishot modifiers such as mods or buffs"
  (`W:Multishot` L197, D-019). The sentence covers innate-multishot weapons and puts the floor at 1, not at MS0, as 00
  D-019 now states.
- Acuity lock: since U38 an Acuity mod "prevent[s] the selected weapon's multishot value from being modified by any
  means (even penalties from Riven Mods)"; since U44 only Primary Acuity and Pistol Acuity exist (`W:Multishot`
  §Locking Multishot, `W:Primary_Acuity` §Notes). MS0+ is ignored too (Decision: "any means").
- One beam less (BP-17): on Phage multishot mods "appear to give slightly less of an effect than they should. Instead of
  scaling off of an innate value of 7.0, they scale off of a value of 6.0. This means that Hell's Chamber will increase
  the value from 7.0 to 14.2" (`W:Phage` §Notes); on Phantasma the value goes "from 6.0 to 12.0" (`W:Phantasma` §Notes).
  So `7 + 6 × 1.2 = 14.2` and `6 + 5 × 1.2 = 12.0`, not 15.4 and 13.2 (TV-02-11). The pages of the two weapons beat the
  general formula of `W:Multishot` (AC-89, ruling R-F). The Phantasma sentence is about the beam; its bombs keep MS0. The
  page of Phantasma Prime is silent: it keeps MS0, flagged, alternative MS0 − 1 (UNVERIFIED, OQ-235).
- MS0+: Strun Incarnon "Blazing Barrel: On Firing: +0.05 Base Multishot. Stacks up to 5x", "adds 0.25 pellets to the
  base Multishot of both forms when fully stacked" (`W:Strun_Incarnon_Genesis`). The stack count is a condition (`04`).
  Torid Incarnon "Final Fusillade": "+3 Multishot on last shot in magazine" (`W:Torid_Incarnon_Genesis` L51-54) on
  the shot that carries `06`'s last-shot flag. The page does not say whether +3 is base or bonus; Decision: MS0+ = 3
  on that shot (UNVERIFIED, OQ-230; the alternative is `MS + 3` after mods).
- Plentiful Mayhem (Torid Incarnon): "In the Incarnon form, instead of increasing the damage of additional projectiles
  created by multishot, all multishot bonuses are increased by 60 %" (`W:Torid_Incarnon_Genesis` L58-67). Decision:
  "multishot bonuses" means ΣMS, so ΣMS' = 1.6·ΣMS (UNVERIFIED, OQ-230; the alternative is MS × 1.6). In the normal
  form the perk is a damage multiplier on generated pellets (`G`, `04`; E-2.2a).

```text
E-2.2  Pellets of one shot (non-beam), per roll and expectation
  n = floor(MS), f = frac(MS)
  n_pel = n + Bernoulli(f)                              (one draw per shot; mechanic id "ms_pellets")
  E[n_pel] = MS ;  Var[n_pel] = f·(1 − f) ;  E[n_pel²] = MS² + f·(1 − f)
```

Each pellet is its own damage instance with its own crit roll and its own status roll (CD-03, CD-10; `W:Multishot`
in-game description "Each damage instance has its own chance to apply Critical Hits or Status Effects"). By default all
pellets hit the target (`W:Multishot`: "the in-game UI will show the sum of all the projectiles' damage"); spread and
accuracy have no data. The user toggle T-41 (pellet hit fraction, 00 §6.1; application `06`, `08`) removes instances
that miss: every rule of this document applies to each instance that hits, and the per-event products of E-2.17 run
over the instances of the event that hit (EC-02-11).

```text
E-2.3  Beams (continuous weapons, CD-10)
  b = h_t·( floor(MS) + Bernoulli(frac(MS)) )           merged beam count of one tick (mechanic id "ms_pellets");
                                                        h_t = field BP-15 (`hits_on_target`), 1 by default
  one damage instance per tick:  W_t ← b·W_t ;  SC_tick = b·SC_r ;  one crit roll with the CC of one beam
  forced procs (weapon traits, Hunter Munitions, Internal Bleeding, Seeking Talons) once per tick, not × b
  DoT seeds of the tick carry the factor b (E-13, CD-10)
  E[b] = h_t·MS ;  E[b²] = h_t²·(MS² + f·(1 − f))
```

Source: `W:Multishot` §Continuous Weapons ("additional beams that hit the same target instead merge into a singular
damage tick ... damage **and** Status Chance equal to the sum ... Critical Chance ... of a single beam ... Forced status
effects ... are applied after the damage instances are merged"), `F:weapon` §4.2, `F:core` §7. Innate-multishot beams
(Quanta, 2 beams) merge the same way on one target (same page; see OQ-213 for its contradictory Quanta example).
Status is rolled per tick since U22.15 (`F:weapon` §4.1).

Several independent beams (h_t). Boar's Incarnon form "can fire up to 3 beams that automatically target enemies within
10° of the reticle" (`W:Boar_Incarnon_Genesis`), while the data has one beam with multishot 1. No page says how many of
them reach one enemy. Default: one beam on a lone target, h_t = 1; the alternative is 3, the record's maximum (AC-179;
UNVERIFIED, flagged, OQ-236, test R2-T8). That beams beyond the first merge into the same tick is a Decision by analogy
with the rule above. Every other beam attack has h_t = 1.

Attacks with `ms_applies = false` (E-2.1):

- Speargun thrown component: "Multishot has no effect on the thrown component of Spearguns" (`W:Multishot`
  §Spearguns). Hand flag (section 4.10).
- Coda Bassocyst "Alt-Fire": the mite "does not benefit from Multishot, neither in terms of total damage nor the number of
  hit enemies" (`W:Coda_Bassocyst`). The data's `Multishot = 6` is the number of enemies that one shot latches on to
  ("latches up to 6 enemies"), not a pellet count. So the single target takes one instance and ΣMS has no effect. That
  the six never share one enemy is our reading (UNVERIFIED, OQ-244). Hand flag `no_multishot` (section 4.10); the tick
  schedule of the mite is `06`'s.
- Every child attack (`06` E-6.23), with its instance count from `06` E-6.24. This covers the area attacks of continuous
  weapons that the data has (Gaze (Primary)), hitscan explosions (Opticor, Opticor Vandal, Trumna, Ferrox, Tenet Ferrox,
  Ambassador alt, Braton and Burston Incarnon radial; `F:weapon` §10.1, `F:addmul` §1 catalogue "AoE does not scale off
  multishot": one child per shot), and launcher explosions (one child per parent projectile, so E[explosions per shot]
  = MS; "each projectile explodes" is UNVERIFIED, `06` OQ-610 and OQ-212 here).
- Blasts of beams that the data lacks. `W:Multishot` §Continuous Weapons names the spherical blasts of Ignis, Ignis
  Wraith, Glaxion Vandal and Embolist among the area damage that multishot does not raise, but each of the four has a
  single hitscan attack in `M:Weapons`. Their blast is therefore **not modelled** until somebody authors the child
  attack by hand; then this rule covers it. The children of Catabolyst and Cortege belong to the thrown reload grenade
  and to the grenade alternate fire, not to the beam. Whether beam and blast both hit one target is unknown (AC-117;
  UNVERIFIED, OQ-237, test IGT-76). Condition Overload on such a blast: `04` §2.5, D4a.

Pellets made by multishot. Some perks and bugs act only on "projectiles created by multishot" (Braton Incarnon
Evolution II "+Y Damage", `F:core` §3.1; Torid "Plentiful Mayhem" +60 % damage in the normal form, `F:mods` §9; the two
donor records below):

```text
E-2.2a Pellets made by multishot, and the stats they use (fields BP-18 and BP-19)
  n_in  = 1         BP-18 (`generated_pellets`) = all pellets but the first (default)
        = MS0       BP-18 = only pellets above the innate count
  pellet j (0 ... n_pel − 1) is made by multishot if j ≥ n_in
  n_gen = max(0, n_pel − n_in) ;   E[n_gen] = max(0, MS − n_in)                     (n_in is an integer)
  BP-19 (`extra_pellet_stats`) = own (default):  every pellet uses the attack's own data
                               = donor:          a pellet made by multishot takes base damage per type, CC0, CDM0 and SC0
                                                 from the `donor` record of the attack; everything else (mods,
                                                 conditions, forced procs, part, CO base) stays the attack's own
  the explosion of pellet j uses the donor record of the explosion attack if and only if j ≥ n_in
```

| Attack | n_in | `donor` record | Stays the attack's own | Evidence |
|---|---|---|---|---|
| Tenet Detron "Normal Attack" | 10 (its innate count) | damage 40, crit chance 4 %, crit multiplier 1.5, status chance 9 % per pellet (Detron's 0.90 in total / 10, not Detron's own 12.86 %); the progenitor bonus applies to the 40 | the CO base (Tenet Detron's 26) | `known_bug`: "Projectiles created by modified multishot on Tenet Detron use the Detron stats"; "The alt-fire is unaffected" (`W:Tenet_Detron` §Notes, 2026-08-03). Progenitor bonus: `verdict` (`WF` r320, "including Valence%", ruling R-G) |
| Latron Prime "Incarnon Form" and "Incarnon Form AoE" | 1 | the plain Latron's form: 50 Impact on the direct hit, 40 Heat + 40 Puncture in the explosion, crit chance 32 %, crit multiplier 3.0, status chance 24 % | the Evolution II flat, +6 on both attacks as on the Prime (UNVERIFIED, flagged; the alternative is Latron's +48, OQ-238, R2-T1) | `known_bug`: "Extra projectiles generated by multishot will always use the stats of the Latron even when using the Prime variant" (`W:Latron_Prime` §Bugs, `W:Latron_Incarnon_Genesis` §Bugs, 2026-10-01) |

- Both records are on by default, because a known bug follows the game (`10` §3.3). The switch back to the intended
  behaviour is BP-19 itself; there is no separate bug toggle.
- Tenet Detron's pellets 0 to 9 are normal pellets. Its "Burst Shot" has no donor.
- For the perks of Braton and Torid both readings of BP-18 agree, because their MS0 is 1. For a perk on a weapon with
  MS0 > 1 the default is a guess (UNVERIFIED, OQ-212). The damage multiplier of such a perk is in `G` (`04`).
- EV: a shot is the sum over its own and its donor pellets. A per-event product (E-2.17) takes the factor of each pellet
  with that pellet's own CC and SC. TV-02-27 has the numbers.

### 4.2 Crit chance (E-5)

```text
E-2.4  Crit chance of damage instance i
  CC_b   = CC0 + CC0+
  R_i    = ΣCC_rel + wp_i·ΣCC_WP + hs_i·ΣCC_HS + sl_i·ΣCC_SL                     (one additive bucket, D-023)
  CC_raw = ( CC_b·(1 + R_i) + ν_abs·ΣCC_abs,i )·M_cc
  ν_abs  = 1 ;  2 where field BP-24 (`absolute_crit`) = twice (the two homing-spore attacks of Zymos)
  CC     = CC_set                 if instance i is a direct hit on a crystal growth of Crystallize (3.00, 04 §5.6);
                                  every other term is ignored, King's Gambit and CC_min included; wp_i = hs_i = 0
         = 0                      else if King's Gambit is active and wp_i = 0    (its factor 0 also beats CC_min:
                                                                                  Decision, UNVERIFIED, OQ-243)
         = max(CC_min, CC_raw)    otherwise
  CC_r   = max(0, CC)                                       (CC ≤ 0: no hit can crit)
  ΣCC_abs,i = ΣCC_abs,static + rad_i'·punc_cc(n_PUN) + cov_i
  wp_i   = 1 if instance i is a direct (non-radial) hit on a weak point (head weak point, non-head weak point or
           weak spot of Sonar or Detect Vulnerability, E-2.10), else 0
  hs_i   = 1 if instance i is a direct hit on a part with the headshot flag (hs_p of E-2.10; a weak spot does not
           change it), else 0;   sl_i = 1 on instances flagged `slide` by 07, else 0
           (wp_i, hs_i: a radial instance whose field BP-05 is `can_headshot` counts as a direct hit here, E-2.10)
  rad_i' = 1 for non-radial instances, 0 for radial instances and for attacks with the hand flag `no_target_crit`
           (Coda Bassocyst "Alt-Fire", section 4.10)
  cov_i  = min(v_cov, 0.5) if wp_i = 0 ;  min(4·v_cov, 2.0) if wp_i = 1          (v_cov: Covenant value from 04, or
                                                                                  the T-18 value in mode `covenant`)
  punc_cc(n) = 0.05·n (03), n up to the Puncture cap of 03 E-3.2: 5 on a normal enemy, 6 while the weapon that applies
           the procs carries Piercing Caliber, Breach Loader, Bore or Auger Strike, 7 with Evensong
```

Zymos (BP-24). "The Zymos has absolute crit bonuses like enervate applied twice to its homing spores"
(`W:Secondary_Enervate` §Tips); "Critical Damage mods and absolute critical chance bonuses are applied twice" (`W:Zymos`
§Notes, edit of 2025-09-17: "Did some testing and this is how it seems to work currently"); `WF` r365: "Gain CC and CD
bonuses twice (2x) currently" (NF-5). The rule covers "Homing Spore Contact" and "Homing Spore Explosion". An older tip
on the Zymos page says that the first of the two is also multiplied by the relative bonuses; that reading, and the
doubled critical damage, which no field covers yet, are open (UNVERIFIED, OQ-239).

Crystallize and King's Gambit. Citrine's growth "sets weapon Critical Chance to 300%", and "Set Critical Chance ignores all
other modifiers, whether from mods or Warframe abilities"; the growth is neither a weak point nor a headshot
(`W:Crystallize`). It is therefore a set value, not a member of ΣCC_abs, and Vigilante can still raise the tier (E-2.6).
That also gives the exception on the Sicarus page: King's Gambit is "multiplicative with all sources of Critical Chance,
effectively making non-headshot critical hits impossible", and "Crystallize is an exception to this"
(`W:Sicarus_Incarnon_Genesis`). The page names no other exception, so Smeeta's Charm, which "sets minimum Critical Chance"
(`W:Charm`), is read as not being one: a bodyshot stays at 0 under the Charm buff (Decision, UNVERIFIED, OQ-243; the
alternative is 2.0). The other members of M_cc stay inside the floor.

ΣCC_rel in E-2.4 is the general relative bucket; ΣCC_WP, ΣCC_HS and ΣCC_SL are its hit-context-dependent parts. They
are separate symbols because their gate is structural (the part hit, the slide flag), not a T-02 condition: under T-02
`all_max` an "on headshot" bonus would otherwise reach body hits. All four are one additive bucket, as in 00 E-5. AX-52's
"When aiming, headshots have +400 % critical chance ... additive to mods like Point Strike" (`W:AX-52` L9-10; U36.0.8
"Stacked Multiply instead of Add") is the one sourced member: the aiming part is a T-02 class (b) condition (`04`), the
headshot part is hs_i.

Sources: `F:core` §8; `W:Critical_Hit` §Relative Increases, §Absolute Increases ("applied after relative bonuses",
Braton `12 % × (1 + 150 %) + 45 %`); `W:Calculating_Bonuses` §Flat Value and Percentage Point Bonuses lines 92-102; `W:Enemy_Body_Parts` §Weak Point
Hits ("weak point critical chance bonuses are applied to the shot, additive with bonuses like Point Strike");
`W:Covenant` lines 17-20 (×4 on weak points, caps 50 % body and 200 % weak point, "flat value applied after mods");
`W:Charm` lines 34, 92, 105-106 (floor); `W:Critical_Hit` §Critical Tiers table ("x ≤ 0 %: no hit can crit");
M_cc: "multiplicatively applied after buffs" (`W:Deadly_Maneuvers` §Notes, with a worked number); `JS L8194-8267`.

Bucket membership. Values, conditions and the full catalogue of sources are `04`'s; the table names the sources whose
bucket the research checked and is not a complete list. **Default rule** for an unconditional line not listed here or
in `04` (conditional lines: section 1): a "+X % Critical Chance" line is a ΣCC_rel entry ("+X % Weak Point Critical
Chance" a ΣCC_WP entry and "for Slide Attack" a ΣCC_SL entry, `04` §5.1), unless the source says flat, absolute,
"added after mods" or "final", in which case it is a ΣCC_abs entry; an "Increase Base Critical Chance by +X" line is
CC0+. ΣCC_HS has no default: its members are `04` entries.

**Lines of an evolution table** (the Incarnon perks) follow their own rule, for crit chance, status chance and damage
alike: "Increase ... by +X" is a base bonus, also without the word "Base"; only the "+X %" of a native Incarnon weapon,
written without "Increase", is added after mods. The totals on the pages show it: the perk "Increase Status Chance by
+Y" with Y = 10 % takes Sybaris Prime's form from 30 % to "40% Status Chance" (`W:Sybaris_Incarnon_Genesis`), and the CO
catalogue counts Despair at 60 + 60 = 120 damage. This concerns four perks of Despair, "Swift Conclusion" of Kunai and
"Survivor's Edge" of Sybaris (AC-190).

| Bucket | Members |
|---|---|
| CC0+ (before mods) | evolution perks "Increase Base Critical Chance by +X %" (`F:weapon` §13: `CC = (CC_base + X)·(1 + ΣCC_mods)`; e.g. Braton Incarnon "Survivor's Edge", which is a different perk from Phenmor's of the same name) and "Increase Critical Chance by +X" (Despair, Sybaris "Survivor's Edge"; rule above); the cross-stat perks of Dera and Destreza (E-2.11b) |
| ΣCC_rel | Point Strike family, Critical Delay, Critical Deceleration, Creeping Bullseye, Pistol Gambit, Parallax Scope, Deadly Sequence, riven Critical Chance, Argon Scope, Galvanized Scope/Crosshairs, Hydraulic Crosshairs, Laser Sight, Motus Setup, Critical Focus (aiming), Proton Jet (wall latch), Mark of the Beast (secondary, after 6 melee kills), Hata-Satya (+0.012 per hit at max rank, cap +5.00 at every rank; "additive with similar mods", `W:Hata-Satya`), Caustic Fortuity, Primary Darkshot ("additive to mods such as Point Strike", `W:Primary_Darkshot`), Shotgun Chipflip "Heads I Win" ("additive to mods such as Blunderbuss and Ravage", `W:Shotgun_Chipflip`), Biting Frost, Blood Rush `0.4·(M − 1)`, Gladiator set `0.1·pieces·(M − 1)`, Melee Animosity (heavy), Secondary Outburst, Secondary Kinship, Arcane Hot Shot, Cascadia Overcharge, Crimson and Topaz shards, Killer's Rush, sniper zoom crit chance (all snipers except Lanka), heavy-attack doubling of True Steel family (incl. Sacrificial Steel) and melee riven (`07`, D-094), custom p.c |
| ΣCC_WP (weak-point hits only) | Primary/Pistol Acuity, Worthy Comradery, Cascadia Accuracy (+3.00 at max rank, On Roll, 4 s; value `04`), Cyte-09 passive, riven Weak Point Critical Chance (D-010), Incarnon "Critical Chance on Weakpoint Hits" (incl. Sicarus "King's Gambit" +1.50), custom p.f |
| ΣCC_HS (headshot hits only) | AX-52 aimed headshots +4.00 |
| ΣCC_SL (`slide` instances only) | Maiming Strike +1.50, riven "Critical Chance for Slide Attack" (`04` riven mapping) |
| ΣCC_abs | Arcane Avenger, Cat's Eye, Covenant (`cov_i`), Wrathful Advance (melee and exalted melee only: "melee final critical chance", `W:Wrathful_Advance`), Puncture `punc_cc(n_PUN)` (non-radial only), Secondary Enervate, Shadow Haze, Piercing Navigator (since U40, EC-02-16; 00 §2.4 `sum_cc_abs`), Lanka zoom, buffing fields with flat crit chance (Mutalist Quanta and Simulor +0.25 per field, Mandonel +0.10), Ballistic Bullseye, Concentrated Arrow, Shroud of Dynar, Hunter Synergy, Phenmor "Survivor's Edge" +0.10, Phenmor and Laetum "Elemental Excess" −0.10 (negative), Felarx "Brutal Edge" +0.10 and "Racking Wrath" −0.10, Galariak Prime's passive (+0.10 per distinct status type on the target out of the page's list: Impact, Puncture, Slash, Heat, Cold, Electricity, Toxin, Radiation, Gas, Magnetic, Viral, Corrosive, Void, Tau; "Bind, Marrow, and Rend procs do not count"; Blast is not on the list, perhaps an omission of the page: not counted, flagged, OQ-245; `W:Galariak_Prime`), T-18 (mode `flat`: the value, on the weapons of its scope; mode `wrathful_advance`: 2.00·Str native or 1.00·Str subsumed, on melee and exalted melee only, never on guns; mode `covenant` enters as `cov_i` on all weapons; 00 §6.1), custom p.e |
| CC_min | Smeeta Charm crit buff 2.0 (floor, not an addition) |
| CC_set | Crystallize 3.00, on direct hits on a crystal growth only (replaces the whole crit chance; condition `04` §5.6) |
| M_cc | Deadly Maneuvers (Magnus); Sicarus "King's Gambit": factor 0 on instances with wp_i = 0 (beats CC_min; CC_set is the exception; `W:Sicarus_Incarnon_Genesis`); custom p.d |

Sources for the table: `W:Critical_Hit` source galleries; `F:addmul` §2, §5, §6, §10; `F:buffs` §1.8, §1.9, §1.12,
§8, §11; `F:melee` §4.1, §5, §7; `W:Lanka` line 43 (flat zoom bonus after mods); `W:Piercing_Navigator` §Notes and U40
patch note; `W:Secondary_Enervate` §Notes ("Critical chance is an absolute bonus"; `04` §5.4 and E-4.21 use the same
bucket); Cascadia Accuracy `M:Arcane` L985-999 ("+300 % Critical
Chance on Weak Point Hits", `UpgradeTypes = WEAPON_CRIT_CHANCE_BODY_PART`), `W:Critical_Hit` L154 (crit chance
gallery), `W:Worthy_Comradery` L31 ("additive to Primary Acuity, Pistol Acuity, and Cascadia Accuracy"); AX-52
`W:AX-52` L9-10, L72-76; Maiming Strike, Mark of the Beast, Proton Jet, Hata-Satya, Critical Focus and the mods
named after Critical Delay: `M:Mods` descriptions; Phenmor and Laetum perks `W:Phenmor` L102-121, `W:Laetum` L122-127
("Bonuses are added after mods as a flat value") and the U31.5.7 fix note (`W:Phenmor` L291-292).

Context rules (each instance computes its own CC):

- Weak-point terms (ΣCC_WP, Covenant ×4) apply only when `wp_i = 1`, headshot terms (ΣCC_HS) only when `hs_i = 1`.
  Radial instances never trigger weak-point or headshot conditions (`W:Enemy_Body_Parts` §Notes, U32
  `W:Area_of_Effect`), so `wp_i = hs_i = 0` for them (exception: field BP-05 = `can_headshot`, E-2.10). "Effects that
  specify headshots do not apply against non-headshot weak points" (`W:Enemy_Body_Parts` §Headshot and Weak Point
  Activated Effects), so a non-head weak point has `hs_i = 0`.
- Slide-only terms (ΣCC_SL) apply only to instances that `07` flags `slide` (`07` §7.5).
- `punc_cc` uses the Puncture stacks on the target just before the instance (CD-04) and is excluded for radial
  instances and abilities (`F:status` §4.2, `W:Critical_Hit` absolute list). Coda Bassocyst's alt-fire is not radial but
  takes neither `punc_cc` nor `cold_cd`: it "does not benefit from Puncture or Cold critical increases"
  (`W:Coda_Bassocyst` §Known Bugs; `known_bug`, on by default, `10` §3.3).
- Melee combo hooks use the combo multiplier M of the hit supplied by `07` (whether a heavy uses M before or after the
  consumption is `07`'s, `F:addmul` open 12). `(M − 1)` form since U26 (`F:addmul` §2).
- Heavy attacks add the doubled True Steel family / melee riven entries to ΣCC_rel (`07`, `F:melee` §4.1).
- The CC that conditions on CC (Prelude of Might, E-2.5) and the CC that drives "on crit" triggers are the final CC of
  the instance.

### 4.3 Crit multiplier (E-4)

```text
E-2.5  Crit multiplier of damage instance i
  x32   = f32 sum, left to right: f32(CDM0), then each CDM0+ entry f32(x_e) in catalogue order, then f32(cond_i·CDM0c)
  xc    = min(max(x32, 0), 32)
  code  = floor( f32( f32(xc × 127.96875) + 0.5 ) )               integer 0 ... 4095 (127.96875 = 4095/32, exact in f32)
  Q     = f32( code × 32 / 4095 )                                 the binary32 value nearest to the exact quotient
  CDM   = ( Q·(1 + ΣCD_rel) + ΣCD_abs,i )·M_cdf                   f64 from here on
  ΣCD_abs,i = ΣCD_abs,static + rad_i'·cold_cd(n_COL) + doughty
  cond_i = 1 if CC_i < θ_P (strict), else 0                       CC_i: final CC of instance i (E-2.4);
                                                                  θ_P and CDM0c: per-weapon perk data (table below)
```

The order of several CDM0+ entries is a Decision (catalogue order; at most one Incarnon "Increase Base Critical Damage
Multiplier" perk is active per weapon in the research, so the order matters only for custom stats). "Below" is strict:
the perk text says "below" (JS L8286 reads it the same way); a CC of exactly θ_P does not qualify.

Sources: `W:Critical_Hit` §Quantization ("This applies before mods, but after certain effects that are additive to the
base value ... clamped to the range from 0 to 32 ... The calculation uses 32-bit floating-point arithmetic"; Incarnon
"Critical Parallel" example `Code(1.6 + 0.4) = 256`), §Critical Damage (relative, absolute "applied after relative
bonuses"); `F:core` §9; `F:status` §4.5 (Cold absolute, before tiers, not AoE); `F:buffs` §1.12 and `W:Electric_Shield`
line 15 ("multiplicative to all other sources of critical damage"); `W:Buffing_Fields` table; `JS L8268-8329`.

Every hit uses the rounded Q, shot formulas included. Two pages differ: `W:Critical_Hit` §Quantization, and the
damage-over-time part of `W:Damage/Calculation`, round the base multiplier to steps of 32/4095; the shot formulas of
`W:Damage/Calculation` use it unrounded. The mechanic's own page decides, so the shot formulas lose (AC-186, ruling R-F).
The difference is −0.15 % to +0.02 %; CS-T12 can check it (115 against 116 on the Stahlta's yellow number).

Rounding detail: the wiki gives `Code × 32/4095` in f32 without an operation order. Computing `code × (32/4095)` with a
pre-rounded f32 constant differs from the correctly rounded quotient by one ulp for some codes (1.5, 1.6, 1.9, 3.0
and 3.4; both values are in TV-02-01). The engine uses the correctly rounded quotient (Decision; the difference is
< 1.2·10⁻⁷ relative and is UNVERIFIED either way, OQ-222). In Rust: `((code as f32) * 32.0) / 4095.0`, the product being exact.

Bucket membership (not a complete list; values and the full catalogue in `04`). **Default rule** for an unlisted
unconditional line (conditional lines: section 1): "+X % Critical Damage" or "+X % Critical Multiplier" is a ΣCD_rel
entry unless the source says flat, "x" bonus
"after percentage modifiers", "added after mods" or "final", in which case it is ΣCD_abs; "Increase Base Critical
Damage Multiplier by +X" is CDM0+.

| Bucket | Members |
|---|---|
| CDM0 | attack data `CritMultiplier`; kitgun and zaw values are the assembled sums (`06`, `07`) and are quantized as a whole (Decision, EC-02-24) |
| CDM0+ | Incarnon "Increase Base Critical Damage Multiplier by +X" ("added as base critical damage and will be affected by mods", `W:Braton_Incarnon_Genesis` notes) |
| CDM0c (per-weapon perk data θ_P, X) | "Prelude of Might" exists on two Incarnon Geneses with different values. Braton Incarnon: "With Critical Chance Below 50 %: Increase Base Critical Damage Multiplier by +X", θ_P = 0.50, X = 3.4 / 3.3 / 3.0 / 3.0 by variant; "Condition is affected by ... Covenant, Puncture status, Galvanized Scope and Primary Acuity" (`W:Braton_Incarnon_Genesis` L117-126; U34 fix "always applying instead of on its intended trigger"). Furis Incarnon: "With Critical Chance below 40 %: Increase Base Critical Damage Multiplier by +3x", θ_P = 0.40, X = 3.0; "Condition is affected by the critical chance increase effect of Puncture status" (`W:Furis_Incarnon_Genesis` L98-102; `I:model` L161). Both use the final CC of the instance (E-2.4); the Furis page names only Puncture as an example and no rule excludes other CC sources (Decision) |
| ΣCD_rel | Vital Sense family, riven Critical Damage, Organ Shatter, Primed Target Cracker, Hammer Shot, Bladed Rounds, Sharpened Bullets, Shrapnel Shot, Hollow Point, Primed Ravage family, Magnetic Might, Critical Focus (aiming), Gladiator Might, Galvanized Steel, Secondary Outburst, Primary Frostbite, Primary Blight, Crimson and Violet shards, Grave Spirit, Dreamer's Wrath (Tennokai heavy), Tek Collateral, Strain Infection, Caustic Ruinate, Shotgun Chipflip "Tails You Lose", Biting Frost, sniper zoom crit damage (Rubico etc.), Mutalist Quanta and Simulor fields +0.25 ("additive"), custom p.g |
| ΣCD_abs | Arcane Crepuscular +3.0, Tenacious Bond +1.2, Spiteful Defilement +1.0 when fewer than 3 distinct statuses (00 D-067), Shroud of Dynar, Cold `cold_cd(n_COL)` (non-radial, incl. Frozen +1.0), Melee Doughty (`doughty`; the page's result is a "+10.1x Critical Multiplier", OQ-209), Knell and Knell Prime "Death Knell" +0.5 per stack, 3 stacks ("final critical multiplier"; the page's formula is `1.5 × (1 + Crit Damage Mods) + 0.5 × Number of Stacks`, `W:Knell` §Notes), custom p.h |
| M_cdf | Electric Shield ×2, Energy Shell ×2, Assimilate ×2, Mandonel field ×1.5 per field, custom p.i as `(1 + x)`; one buffing-field source per projectile, melee swings excluded (`04`); placement for tiers ≥ 2 UNVERIFIED (OQ-016) |

Spiteful Defilement: "Despite what the in-game description says, the bonus is a +1x flat bonus to critical damage,
calculated after percentage modifiers, similarly to Tenacious Bond's bonus" (`W:Phenmor` L133-139). 00 D-067 (amended
2026-11-24) and `04` §5.12 (OQ-406 closed) put it in ΣCD_abs as well. With CDM0 2.0 and Vital Sense the two buckets give
5.401 (ΣCD_abs, used) and 6.402 (ΣCD_rel) (TV-02-01).

Melee Doughty (`W:Melee_Doughty` §Notes; U38, U38.6 fix "applying the crit damage bonus to the portion of the
weapon that does not have any Puncture damage"):

```text
E-2.5a  doughty = min(50, round1( s_PUN × (100·SC_w,a) × 0.1 × d_rank ))      d_rank = 1.0 at max rank
        s_PUN = max(0, r_PUN) / Σ_t max(0, r_t) ;   s_PUN = 0 if the sum is 0
        round1(x) = floor(10·x + 0.5) / 10
        r_t: modded unquantized composition (01) of the instance's attack a, after the Tau step 01 E-1.16, incl. the
             physical bonuses of the stance hit
        SC_w,a: weapon-side status chance (E-2.11, without M_sc,t) of attack a for this hit, incl. its combo-dependent
                and heavy-only terms; target-side terms (Tau, Pageflight, custom p.k) excluded   (Decision, OQ-209)
```

The page's example (Destreza Prime, Auger Strike +180 %, Drifting Contact, Weeping Wounds at 12×) gives +10.1; with the
+120 % that Auger Strike had before Update 45 it gave +9.7 (TV-02-14). The share uses unquantized modded damage per the
example's numbers (`119 × (1 + 1.8) / 384.2`). The page's formula
reads "Modded Status Chance" (the arsenal value, which includes combo hooks such as Weeping Wounds at the current
combo); per-attack evaluation and the exclusion of target-side multipliers are Decisions. The cap of +50 applies after
rounding (TV-02-14).

- Negative types count as 0 in the share (AC-57). A riven curse can push a physical type below zero (section 4.7.1). DE
  fixed the arcane for that case twice: "Fixed Rivens that give weapons negative Puncture Damage causing Melee Doughty's
  Critical Multiplier to increase beyond intended amounts" (38.0.3) and "Fixed Arcane Melee Doughty not functioning
  correctly on weapons with negative Impact and/or Slash damage" (39; `W:Melee_Doughty` §Patch History). How DE fixed it
  is not published; the clamp is our reading of "fixed" (UNVERIFIED, OQ-209).
- Stance physical bonuses count: "Some stance attacks have unlisted damage bonuses to Physical Damage that will affect the
  damage distribution and therefore Melee Doughty's buff" (`W:Melee_Doughty` §Notes).
- When Puncture joins Tau to Marrow, r_PUN is 0 and the bonus is 0 (AC-146). This follows from the page's formula; no page
  says it (UNVERIFIED, OQ-209, test IGT-10).

### 4.4 Crit tier and crit factor (E-6)

```text
E-2.6  Tier of damage instance i (Monte Carlo)
  n = floor(CC_r), f = frac(CC_r)
  k0 = n + Bernoulli(f)                                      mechanic id "crit_roll"
  k1 = k0 + Bernoulli(p_vig)   if k0 ≥ 1 and p_vig > 0       mechanic id "crit_vig"
  k1 = k0                      otherwise
  k  = k1 + π_p                                              Critical Promotion part (π_p = 1): +1 tier, a non-crit
                                                             becomes tier 1
  χ_i = 0 (crit_disabled part r_i, or is_object target):  k = 0, overriding the roll, Vigilante and π_p
                                                             ("crit_roll" and "crit_vig" are not drawn)
```

- `floor + Bernoulli(frac)` is the sourced rule (U13.5 patch note on `W:Critical_Hit`: "a guaranteed critical damage
  value ... a secondary red crit chance based on the remaining percent"; tier table of `W:Critical_Hit` §Critical
  Tiers). Tiers are unbounded (red "!", "!!", "!!!" since U34 are display only; display overflow past ~255 is a display
  bug, `W:Critical_Hit` §Bugs: ignored).
- Vigilante: `p_vig = 0.05 × (Vigilante set pieces counted per 09)`, max 0.30, only for attacks of **primary weapons**,
  only on crits ("if the weapon deals a yellow critical, there is a 30 % chance that it will deal an orange critical",
  `W:Vigilante_Set` §Set Bonus, §Notes; introduced U22, fixed "not applying" in U41). Turning a non-crit into a crit is
  excluded by the page wording (`F:mods` open 9).
- Critical Promotion: "Some weak points, like Rogue Culverin's arm canisters and Scaldra backpacks, will increase the
  critical tier of incoming hits. For example, a non-crit would become a tier 1 yellow crit" (`W:Enemy_Body_Parts`
  §Critical Promotion; Techrot parts marked ¹; `Multis` strings such as "Head: +1 Crit Tier", `DS:wiki`; `05` field
  `tier_add`). π_p is the `tier_add` of r_i: radial instances use the body part's (`05` §4.3; 0 in all known data),
  `radial_parent_part` attacks their parent instance's part (E-2.10).
  Order Vigilante → promotion is a Decision (UNVERIFIED, OQ-205): Vigilante reads the rolled tier k0.
- Every "on critical hit" rule downstream (Hunter Munitions, Arcane Fury and other on-crit triggers, Melee Duplicate
  "on base critical hits" = k = 1, Secondary Enervate "big critical hit" = k ≥ 2) reads the final k.
- Crit-disabled instances (χ_i = 0): a part with `05` flag `crit_disabled` (Scaldra TI-92 turret: "downgrades all hits
  to non-crits", `W:Enemy_Body_Parts` L925, L939) and every instance on an `is_object` target ("They do not register
  Critical Hit damage", `W:Damage/Object` L1; `05` EC-05-60, E-5.24: "crit_disabled ... applied by 02 (tier forced to
  0)") have k = 0. CC and CDM are still computed (E-2.4, E-2.5); no rule of this document reads them for such an
  instance. That the downgrade also removes
  "on crit" triggers (Hunter Munitions, on-crit arcanes) and beats a Critical Promotion part is a Decision (UNVERIFIED,
  OQ-233): the pages describe the result as a non-crit and name no exception.

```text
E-2.7  Tier distribution and moments (EV)
  CC_r < 1 (n = 0):  P(0) = 1 − CC_r ; P(1) = CC_r·(1 − p_vig) ; P(2) = CC_r·p_vig
  CC_r ≥ 1:          P(n) = (1 − f)(1 − p_vig) ; P(n + 1) = (1 − f)·p_vig + f·(1 − p_vig) ; P(n + 2) = f·p_vig
  promotion shifts every tier by π_p
  E[k]       = CC_r + p_vig·min(1, CC_r) + π_p                      (00 E-6 with clamp and promotion)
  P(k ≥ 1)   = 1 if π_p ≥ 1, else min(1, CC_r)
  P(k ≥ 2)   = from the distribution above (Secondary Enervate reset, 04)
  χ_i = 0:     P(0) = 1, E[k] = 0, P(k ≥ 1) = P(k ≥ 2) = 0               (E-2.6)
```

Crit factor of the instance (E-12 notation):

```text
E-2.8  c_k = 1 + k·(h·CDM − 1)                         (no stealth)
       c_k = 1 + SDB + k·(h·CDM − 1)                   (melee stealth hit, SDB and T-08 owned by 04)
       h   = `headcrit` of the part r_i the instance is evaluated on (05 §4.3 data: 2 on head-crit heads, 1 by default,
             other values per enemy); radial instances use the body part's h, `radial_parent_part` attacks the h of
             their parent instance's part and `can_headshot` attacks that of the T-03 part (E-2.10); 1×-headshot
             attacks use h = 1 on weak-point parts;
             a weak spot (Sonar, Detect Vulnerability) never changes h: it grants no head-crit to a part without it,
             and a head-crit head that carries a spot keeps its h          (Decision, UNVERIFIED, OQ-227)
  EV:  E[c]   = c_0 + E[k]·(h·CDM − 1)                   with c_0 = 1, or c_0 = 1 + SDB on a melee stealth hit
       C1     = E[c·1{k ≥ 1}] = E[c] − P(k = 0)·c_0      (crit-conditional mass, for Hunter Munitions, E-2.16)
       χ_i = 0:  E[c] = c_0, C1 = 0
```

- Head-crit: "Applies a 2x multiplier to the weapon's base critical multiplier"; formula `Headshot Multi × (1 + Critical
  Tier × (2 × Total Critical Damage Multiplier − 1))` (`W:Critical_Hit` §Critical Headshots, `W:Enemy_Body_Parts`
  §Critical Headshots). h is 2 on normal head-crit parts; other factors exist as part data: Juggernaut maw and belly 4
  ("Bodyshot, but applies critical headshot bonus"), Ropalolyst head 0.2, Eidolon, Lephantis and Hemocyte parts 2
  (`F:enemy` §9 table; `05` §4.3), `Multis` "1.5x Critical Damage". 00 §2.4 `headcrit` is this data value (OQ-203
  closed). Whether h also doubles ΣCD_abs and M_cdf: Decision "doubles the total CDM", UNVERIFIED (OQ-016, `F:core`
  open 5).
- A crit lowers damage when `h·CDM < 1` (c_k < 1 for k ≥ 1). For ordinary crit multipliers only a part with h < 1 does
  this (Ropalolyst head h = 0.2, `W:Enemy_Body_Parts` L46); data with CDM0 < 1 would too. No clamp is applied (TV-02-05).
- E[c] is exact for any CC because c_k is linear in k (`W:Critical_Hit` §Average Damage: `1 + CC × (CDM − 1)`;
  `F:core` §9). Check: CC 1.2, CDM 4.401074743 → 0.8 × 4.401074743 + 0.2 × 7.802149487 = 5.081289692 (TV-02-02).
- DoT and extra hits of the instance use its rolled k (MC) and E[c] (EV) except where a proc exists only on crits
  (Hunter Munitions, any on-crit forced proc): those use C1 (E-2.16), as 00 §4.2 and CD-13 state.

```text
E-2.9  Target-state averaging (EV, CD-13)
  CC_i depends on n_PUN (punc_cc, non-radial only), CDM_i on n_COL (cold_cd, non-radial only) and, through the
  Prelude step cond_i, on CC_i.
  E[c] = Σ_{nP} P(n_PUN = nP) · ( c_0 + E[k | CC_i(nP)] · ( h·E_{nC}[ CDM_i(nP, nC) ] − 1 ) )
  E_{nC}[CDM] = ( Q(nP)·(1 + ΣCD_rel) + ΣCD_abs,static + doughty + rad_i'·E[cold_cd(n_COL)] )·M_cdf   (linear in cold_cd)
  Q(nP) = Q of E-2.5 with cond_i = [CC_i(nP) < θ_P]
  P(k ≥ 1) = Σ_{nP} P(nP)·min(1, CC_r(nP))   (π_p = 0)
  instances with rad_i' = 0: CC_i and CDM_i do not depend on n_PUN, n_COL; the sums collapse to one term
```

E[k | CC] is piecewise linear in CC (the `min(1, CC_r)` of Vigilante, the CC_min floor, the 0 clamp), and CDM_i is a
step function of CC_i through the Prelude threshold θ_P, so E[c] MUST be averaged over the stack distribution, never
evaluated at E[n]. TV-02-13 shows a 0.6 % error at μ_PUN = 2 from E[k] alone; TV-02-18 shows a 52 % error from the
Prelude step. n_PUN and n_COL are independent under the Poisson model of 00 §4.2.

### 4.5 Body part (E-7)

Hit-location model: T-03 selects for every instance that can hit a part (direct hits; not radial; extra hits per E-14)
the target's body part, head part or first non-head weak point, as designated by `05` §4.3 (`head` = first part with
`is_head`; `weak_point` = first part with `is_weak_point` and not `is_head`, falling back to `body` if none). Part
record fields used here (`05` §4.3): `part_mult` (P_p), `is_weak_point` (wp_p), `is_head` (hs_p), `headcrit` (h),
`tier_add` (π_p), `crit_disabled` (χ_i, E-2.6), `wp_bonus_ok` (E-2.10), `non_body` (nb_p, E-2.10), `status_ok`
(ς_i, E-2.13); enemy record field `is_object` (χ_i, ς_i). Every rule of this document that reads "the part" reads the record r_i of the symbol
table (direct hit: the T-03 part, or the body part for a `torso_only` attack; radial instance: the body part;
`radial_parent_part` attack: its parent instance's part). `05`'s own part factors (`part_dr`, `no_armor`, `no_faction_mod`) are applied by `05` E-5.24.
A special part that is neither the first head nor the first non-head weak point (Juggernaut maw and belly, a
crit-promotion part listed later) is selected with T-03 `part(<name>)` (00 §6.1; OQ-229 closed). An attack flagged
`torso_only` (section 4.10; Peacemaker, "targets the enemy's torso", `W:Peacemaker` L84, `06` §7.5) ignores T-03: each
of its instances is a direct hit on the body part.

Weak spots. Two buffs highlight a part as an extra weak point with its own damage factor (values and conditions
`04`): Banshee's Sonar, `s_son = 2 / 3 / 4 / 5 × Str` by ability rank per node (`W:Sonar`: "Hitting the highlighted
body part causes the inflicted damage to be multiplied by 2x / 3x / 4x / 5x"; "multiple highlighted nodes on the same
body part stacking multiplicatively"; "Most body parts typically have 2 nodes. Heads typically have 1"), and Helios's
Detect Vulnerability precept, `s_dv` up to ×2.75 at max rank (`W:Detect_Vulnerability`: "Attacks on the highlighted
weak point will deal 2.75x damage", "counts as a weak spot for the purposes of effects like Acuity Mods", "multiplicative
with Banshee's Sonar if weak points coincide"; converted to weak points in U44, `W:Enemy_Body_Parts` L1053; its stats
table lists +150 % at rank 0 to +275 % at rank 5, so the factor per rank is read as 1.5 ... 2.75, value `04`). Where the
spot sits is a property of the scenario: toggle T-32 (00 §6.1, adopted from OQ-225) gives, for each enabled spot source
σ, a location `L_σ ∈ {hit_part, torso}` (default `hit_part`) and a node count ν_σ (Sonar default 1; Detect
Vulnerability always 1).

```text
E-2.10  Part factor of damage instance i
  spot_σ = 1 on a direct hit on part p   if L_σ = hit_part and p is the T-03 part, or L_σ = torso and p is the body
                                         part (T-03 = body, or a `torso_only` attack)
         = 1 on a radial instance        if L_σ = torso, or L_σ = hit_part and T-03 = body
                                         (OQ-224: stated for Sonar, UNVERIFIED for Detect Vulnerability)
         = 0 otherwise
  M_son  = Π_σ s_σ^(ν_σ·spot_σ)                                    Sonar and Detect Vulnerability multiply
  field BP-05 (`headshot_rule`): direct attacks `normal` (default) or `one_x` (the 1×-headshot attacks below);
                                 radial attacks `body_only` (default) or `can_headshot`
  radial instance, `can_headshot`:  Part, wp_i, hs_i and h as for a direct hit on the T-03 part; radial otherwise
                                                                    (rad_i' = 0)          (Decision, OQ-237)
  radial instance:  Part = P_r·(1 − ΣBP)·M_son                     r = r_i: the body part (05 §4.3: radial uses the
                                                                    body part's P and h), or, for an attack flagged
                                                                    `radial_parent_part` (4.10), the part hit by its
                                                                    parent instance (06 §9.6, OQ-625); wp_i = hs_i = 0
                                                                    either way; ΣBP on radial: OQ-228, closed
  direct hit on part p:
    wp     = wp_p or (any spot_σ = 1)                              weak spots are weak points
    hs     = hs_p                                                  a weak spot does not change the headshot flag
    Part_A = 1                                                     `one_x` attack and wp (the direct hits of
                                                                   Sporelacer: only if hs)
           = P_p + (hs ? 1.5 : 1.0)·ΣWP                            wp and wp_bonus_ok_p
           = P_p                                                   otherwise (incl. wp on a part with
                                                                   wp_bonus_ok = false: wp_i stays 1, 05 §4.3)
    Part_B = (1 + ΣHS)·M_hsu                                       hs
           = 1                                                     nb_p (`05` `non_body`; never hs): neither
                                                                   the headshot term nor the bodyshot penalty
           = 1 − ΣBP                                               otherwise
    Part   = Part_A·Part_B·M_son
```

Sources: `F:core` §10; `W:Enemy_Body_Parts` §Body Part Types, §Weak Point Hits (`3 + 1.5 × (3.5 + 0.75) = 9.375`,
non-head `1 + 3.5 + 0.75 = 5.25`), §Headshots (`× (1 + 0.3 + 0.4) = 15.9375`), §Critical Headshots, §Weapons and
Sources With 1x Headshot Multiplier (the 1× list), §Notes (Sonar formulas `40 × (1.0 + 3.5 + 0.75) × 5.0 = 1,050` and
`40 × (3.0 + 1.5 × (3.5 + 0.75)) × 5.0 = 1,875`, radial 1×, "Weakpoint damage multiplier and headshot multiplier
effects are ... multiplicative with Sonar's damage mult, the Sniper Combo multiplier, and the unique Cernos Prime 50 %
damage bonus"), §Patch History (U32 3× heads and radial rule; U44 Weak Point Standardization and non-headshot weak
points); `W:Primary_Acuity` §Notes (1.5× vs 1.0×, Deadhead multiplicative `1.3 × (3 + 1.5 × 3.5) = 10.725`);
`W:Primary_Deadhead` lines 31-41; `W:Sonar` info (U44 rework, revisions 2026-09-24 to 2026-10-29: spots are weak
points, keep the part's original multiplier and headshot criteria, "Critical hits on Sonar spots will not become
headcrits", nodes multiply, torso spots raise AoE damage); `W:Detect_Vulnerability` §Notes; `W:Meticulous_Aim` §Notes
(bodyshot penalty "multiplicative to weapon overall damage", "'Bodyshot' means anything but a headshot, including limbs
or parts that might have higher damage multipliers such as MOA backpacks").

Radial attacks that can headshot (BP-05 = `can_headshot`). One record: the area damage of Ignis Wraith, a `known_bug`
("Area of effect can headshot (bug)", `W:Ignis_Wraith` §Characteristics). It beats the general sentence "Radial parts of
all Area of Effect Weapons have a 1x headshot multiplier" (`W:Enemy_Body_Parts` §Notes), because the weapon's entry
beats general prose (AC-58, ruling R-F). The record has an effect only once that area attack is authored by hand
(section 4.1).

Decisions in E-2.10 (each UNVERIFIED):

- Head-crit on a weak spot (OQ-227): "Critical hits on Sonar spots will not become headcrits" (`W:Sonar` L19) is read as
  "a spot grants no head-crit", not as "a head-crit head loses it under a spot". The part keeps its h (E-2.8), as it
  keeps its multiplier and headshot flag ("Nodes highlighted by Sonar retain their original body/head designation",
  `W:Enemy_Body_Parts` L25). A Sonar node on a Grineer head therefore has P 3, h 2 (TV-02-05).
- Meticulous Aim on radial instances (OQ-228, closed; no longer UNVERIFIED): the page counts "anything but a headshot"
  as a bodyshot, and a radial instance is never a headshot, so ΣBP applies to it.
- Weak-spot location (OQ-224, OQ-225): a torso spot reaches radial instances ("A sonar spot on an enemy's torso will
  increase the damage of many AoE damage sources", `W:Sonar`); a radial instance never counts as a weak-point hit
  (wp_i = 0 in E-2.4), it only takes M_son.
- Radial instance on its parent's part (`06` §9.6, OQ-625): the Zymos "Headshot Explosion" "will almost always be
  affected by headshot and headcrit bonuses, receiving double damage in addition to double critical multiplier"
  (`W:Zymos` L34). `06` keeps it radial for every other purpose and asks this document to evaluate it on the head of its
  parent hit (the child exists only after a headshot, `06` E-6.24). The flagged instance therefore takes P and h (and
  `tier_add`, `crit_disabled`, `status_ok`) from the parent instance's part record r, and stays radial everywhere
  else: wp_i = hs_i = 0 (no ΣWP, ΣHS, M_hsu, ΣCC_WP, ΣCC_HS or Covenant ×4: it "does not trigger headshot
  conditions", `06` §9.6), rad_i' = 0, ΣBP per OQ-228 and spot_σ by the radial row. "Double damage" matches the 2×
  heads before U32 (Zymos: introduced U29.0, `W:Zymos` L122-123; its Notes carry `{{UpdateMe}}`, L30); the part's
  current P (3 on a Grineer head) is used. Reading "headshot bonuses" as the head multiplier only,
  without ΣHS (Secondary Deadhead, Target Acquired), is a Decision (UNVERIFIED, OQ-625 of `06`; TV-02-05).
- Weak-point damage bonuses on a part with `wp_bonus_ok = false` (`05` §4.3: H-09 Efervon Tank (Techrot) growths and
  proboscis, "the damage dealt on hits to them is not increased by Acuity mods", `W:Enemy_Body_Parts` L38, L940):
  ΣWP is dropped from Part_A. The growths still "activate 'on weak point hits' effects" (L38), so wp_i stays 1 for
  ΣCC_WP, Covenant ×4 and on-weak-point triggers; keeping Acuity's weak-point **crit chance** there is a Decision
  (UNVERIFIED, OQ-233).

Non-body hitboxes (sourced, not a Decision). `05` `non_body` parts (Symbilyst shield, Aerolyst canisters, Ghoul Expired
bombs, Efervon Tank growths) are "flagged as neither bodyshot nor headshot locations (no effect from Meticulous Aim)"
(`W:Enemy_Body_Parts` L37), so Part_B = 1 there: no ΣHS or M_hsu (never hs) and no ΣBP. This statement about flagged
hitboxes takes precedence over the general "'Bodyshot' means anything but a headshot" of `W:Meticulous_Aim` L36, which
names only body parts (limbs, MOA backpacks). The part keeps its other fields: wp_i follows `is_weak_point` (the
Efervon growths are weak points with `wp_bonus_ok = false`, so they take ΣCC_WP but not ΣWP), h and π_p are the
part's, crits apply ("critical damage applies", L37), and no proc is delivered (`status_ok = false`, E-2.13). Radial
instances are not affected: their part is the body part (never `non_body`, `05` §4.3) or, for `radial_parent_part`,
the parent's head part (a `non_body` part is never `is_head`), so the radial row keeps 1 − ΣBP (EC-02-90; TV-02-05;
`05` TV-05-42).

Bucket membership (not a complete list; values in `04`):

| Symbol | Members |
|---|---|
| P_p | `05` part data: heads usually 3.0 (since U32; Murmur and Techrot about 1.5; some heads 1.0 or 1.875), non-head weak points (MOA and Bursa rears, Severed Warden arms, Lumbering Fragment, Scaldra Harbinger balloon, Amalgam Heqet backpack), bodies 1 or below (armor plates 0.5, Jordas Golem body 0) |
| ΣWP | Primary/Pistol Acuity +3.5; Focus Fire, Overkill and Crack Shot +1.80; Exploitation, Death Sender and Final Mercy +3.00 (only on enemies open to a Mercy kill; condition `04`); Seek +0.75·Str (only on an enemy its scan has marked, `W:Seek`); riven Weak Point Damage (D-011; spliced trait functional since Hotfix 44.1.1), custom p.v (D-012). Cascadia Accuracy and Worthy Comradery are weak-point **crit chance** (ΣCC_WP), not ΣWP: `F:core` §10 lists them here by mistake |
| ΣHS (headshot parts only) | Primary/Secondary Deadhead +0.3, Target Acquired +0.6, Amalgam Daikyu Target Acquired +0.75, Meticulous Aim +1.05, Prowl, sniper zoom headshot bonuses (Snipetron, Sporothrix, Vectis, Vectis Prime, Vulkar), Synapse and Coda Synapse +0.2 and Kuva Chakkhurr +0.5 (data `ExtraHeadshotDmg`), Laetum "Caput Mortuum" +0.5, Latron Incarnon +1.0, Phenmor "Lingering Judgement" +0.5, Epitaph with Sevagoth +0.2, custom p.t |
| M_hsu | Cernos Prime 1.5 (data `ExtraHeadshotDmg = 0.5`, hand-tagged as unique: "Unique +50 % Damage Multiplier bonus on headshots, multiplicative with other Headshot Multiplier bonuses", `W:Enemy_Body_Parts` weapon table; `W:Primary_Deadhead` line 34) |
| ΣBP | Meticulous Aim 0.45 |
| M_son | Sonar `s_son^ν`, Detect Vulnerability `s_dv` (`04` values; location and nodes T-32) |

1×-headshot attacks (flag per attack, section 4.10). The flag is the union of two sources:

- data `ExtraHeadshotDmg = −2` on the attack, read per attack from `Module:Weapons/data`. In the cached data these are:
  Alternox and Alternox Prime "Normal Attack", Arca Plasmor and Tenet Arca Plasmor "Normal Attack", Fulmin and Fulmin
  Prime "Semi-Auto Mode", Nataruk "Perfect Shot" (`M:Weapons` primary L471, L571, L805, L12412, L4554, L4627, L8094),
  Catchmoon (Secondary) and Catchmoon (Primary) "Normal Attack" (`M:Weapons` modular L961, L1018). With the five
  positive entries (Cernos Prime ×2, Synapse, Coda Synapse, Kuva Chakkhurr) that is the 14 entries of `DS:wiki`;
- the hand list, mapped to attacks in section 4.10. Its base is `W:Enemy_Body_Parts` §Weapons and Sources With 1x
  Headshot Multiplier, a section of its own since 2026-12-27 (a parser must look for this heading, no longer for §Notes;
  AC-120): Arca Plasmor and Tenet Arca Plasmor, Alternox and Alternox Prime primary fire, Argo & Vel heavy-attack
  glaive, Athodai and Athodai Prime alt-fire, Catchmoon both, Corufell shots, Cyanex primary fire, Dread Incarnon,
  Fulmin semi-auto, Ignis (the plain weapon only: "Ignis (but not Ignis Wraith)", changed 2026-12-23), Lex Incarnon,
  Lizzie primary fire and waves, Nataruk charged and perfect shots, Nepheri fireballs, Paris Incarnon, Steflos, Stropha
  shots, Tenet Agendus disks. Three more weapons come from their own pages (AC-161): Nunchasa alt-fire ("Has a headshot
  multiplier of 1x", `W:Nunchasa`), the direct hits of Sporelacer (Primary) and Sporelacer (Secondary) (`W:Sporelacer`
  §Notes), and Coda Bassocyst alt-fire ("Does not trigger headshot conditions and does not benefit from headshot
  multipliers", `W:Coda_Bassocyst`). None of these entries is flagged. Electricity and Gas procs and the Resupply,
  Silken Stride, Demonium, Sangodae and Gastroparesis extra hits on the same wiki list are handled by `03` and `04`.

The two sources are the import behind field BP-05: an attack on either has `headshot_rule = one_x`, every other direct
attack `normal`. The flags `torso_only` and `radial_parent_part` (section 4.10) are no values of BP-05 and stay flags.
Ignis Wraith is an ordinary weapon here: on a Grineer head Part × E[c] is 5.04 unmodded, not 1.26 (TV-02-05). Children
that exist only after a headshot are `06` §9.2's, found by `Headshot` in the attack name.

For `one_x` attacks: ΣWP ignored and P replaced by 1 on weak points; h = 1 ("If a weapon defaults to a 1x headshot
multiplier it will not benefit from the critical bonus, this is true even if the headshot multiplier is raised",
`W:Critical_Hit`). ΣHS still applies: the page says only "still affected by Deadhead's unique multiplier"; extending
this to every ΣHS member (Target Acquired, zoom, Prowl) is a Decision (UNVERIFIED, OQ-211), as is applying the rule to
non-head weak points and weak spots (OQ-211). Two weapon pages differ from this general form, and the page wins for its
weapon: on Sporelacer "Non-headshot weak points ... still retain their weak point multipliers", so there Part_A = P_p +
ΣWP; Coda Bassocyst's alt-fire takes no ΣHS either and triggers no headshot condition (hs_i = 0). An Amprex head hit is
an ordinary head hit (P 3, h 2): Amprex carries no flag (TV-02-05 regression row).

00 E-7 has the same branches: body hits `Part_B = 1 − ΣBP`, `non_body` parts `Part_B = 1`, radial instances
`P_r·(1 − ΣBP)·M_son` with r the body part or, for `radial_parent_part` attacks, the parent instance's part,
`torso_only` direct hits on the body part, ΣHS on headshot parts only, k_wp = 1.5 / 1.0 (OQ-223 closed; the
`non_body`, `radial_parent_part` and `torso_only` points were adopted in 00's tail round of 2026-11-24). E-2.10 refines
it in four points 00 leaves to this document: `wp_bonus_ok = false` parts, the spot rule of radial instances
(spot_σ, which is 00's "M_son only from a spot that reaches radial instances"), radial attacks with BP-05 =
`can_headshot`, and the two weapon-specific forms of the 1× rule (Sporelacer, Coda Bassocyst).

Inheritance of Part by DoT and extra hits is defined by `03` and `04`: a DoT inherits Part with the multiplier of a Sonar
spot (00 E-13, D-095; `W:Sonar`, rev 2822948; OQ-202 closed), but not the factor `s_dv` of a Detect Vulnerability spot
(flagged, `03` §9.1, OQ-312). An Electricity or Gas tick takes the Sonar factor and the headshot bonuses a second time
(`03` §9.3). Extra hits: 00 E-14 (`Xata ? Part : 1`).

### 4.6 Status chance (E-8)

```text
E-2.11  Status chance of damage instance i (per pellet)
  SC_w   = ( (SC0 + SC0+)·(1 + ΣSC_rel)·M_sc,st + ΣSC_abs )·M_sc,w    weapon side
  M_sc,st = status multiplier of the stance hit (07 §4.1), 1 on every other attack; it does not multiply ΣSC_abs
  M_sc,t = (1 + 0.1·n_TAU)·Π_v (1 + v)                                target side: Tau stacks before the instance;
                                                                      v: custom p.k, Pageflight (04)
           n_TAU counts every Tau stack if field BP-26 (`tau_self`) = on (default); if off, only the stacks that
           another source than this weapon applied
  SC     = SC_w·M_sc,t ;   M_sc = M_sc,w·M_sc,t (00 E-8)
  SC_r   = max(0, SC) ;    beams: SC_tick = b·SC_r
  attacks flagged sc_locked: SC = SC0                                  (record data; e.g. the Incarnon field of Furax:
                                                                      "Status Chance is not affected by ... mods")
```

**Stance hits.** Some stance attacks multiply the status chance of single hits. `W:Tranquil_Cleave` (rev 2664952),
`W:Blind_Justice` (rev 2664954) and `W:Decisive_Judgement` (rev 2666022), §Notes, name six hits with a "status chance
multiplier" of 1.25 to 2; hits and values are those of the field `StatusMultiplier` in `Module:Stances/data`, which gives
the field its meaning. "Status chance bonus is multiplicative to modded status chance" (`W:Crossing_Snakes` §Notes, rev
2658717). The place of the factor is that of `W:Proton_Snap` §Notes (rev 2804218): "Total Status Chance = Base Status
Chance × (1 + Normal Status Chance Mods) × (1 + Stance Status Chance Bonus) + Proton Snap", where a bonus of +100 % is the
factor 2. That it leaves the other members of ΣSC_abs alone too, and that Melee Doughty (E-2.5a) reads the multiplied
chance, is by analogy (UNVERIFIED). The values per hit belong to `07` §4.1. The module lacks some of them: the page of Iron
Phoenix gives the first attack of Wings and Beak "a 2x status chance multiplier" (rev 2743660), the module nothing. `07`
OQ-714 still ignores the field; SPEC-11c (#123, finding R3-QD-05) writes the values there. Vectors: TV-02-07.

Whether a weapon's own Tau stacks raise its own status chance is a conflict between two pages: `W:Status_Effect`
(rewritten 2026-12-23) speaks for it, `W:Damage/Tau_Damage` says "from all other status sources". Default `on`, flagged
(`03` OQ-311, test IGT-06).

```text
E-2.11a Status bonus of an evolution perk, per pellet (field BP-29, `perk_status_share`)
  x_pel = T_p / MS0(a)     `divided` (default)
        = T_p              `per_pellet`
  T_p: the perk's total, stored per weapon variant;  MS0(a): data `Multishot` of attack a, without MS0+ and ΣMS
  x_pel is a member of SC0+ (base bonuses) or of ΣSC_abs (Felarx "Brutal Edge" and "Racking Wrath")
```

The bonus is one total that the base pellets of the attack share (AC-174). Stated for Kunai ("divided among the 2
projectiles in Incarnon mode, resulting in +6%", total 12 %), Vasto ("divided by the innate multishot") and Felarx
("divided by the base multishot of 4, for only +2.5% Status Chance per pellet"). The pages of Boar, Strun and Ballistica
Prime print the per-pellet value and the form's value side by side, and both fit one total: Boar 8 × 12 % = 96 % in the
normal form, 96 % on the single beam of the form. DE's note that Boar's bonus "applies to each projectile instead of
being divided by the Multishot count" (`W:Boar_Incarnon_Genesis` §Patch History) describes these printed values, which
are already per projectile; the record stores the total 96 %. The pages of Lato (form 2 pellets) and Boltor (form 3
pellets) print one value and are silent: `divided` is `inferred` there, flagged, alternative `per_pellet` (UNVERIFIED,
OQ-240, test R2-T3).

```text
E-2.11b Cross-stat evolution perks (base bonuses, added before mods)
  status from crit:  SC0+ ← SC0+ + min(0.40, 0.30·CC_x)     Cestra and Sicarus "Wiseman's Regard", Vectis "Survivor's Edge"
  crit from status:  CC0+ ← CC0+ + min(0.35, 0.25·SC_x)     Dera "High Ground", Destreza "Decisive Stature"
  CC_x = CC_r (E-2.4) of the same attack for a body hit (wp_i = hs_i = 0, so Covenant without its ×4), without King's
         Gambit, Cascadia Accuracy, Crystallize, Shadow Haze and the Puncture stacks of the target
  SC_x = max(0, SC_w) of the same attack (weapon side, no Tau)
```

"Increase Base Status Chance by 30% of current Critical Chance, up to 40%"; the maximum "is gained at 134% Critical
Chance" (`W:Sicarus_Incarnon_Genesis`) and "at 134% total Critical Chance, requiring +345% Critical Chance to reach"
(`W:Vectis_Incarnon_Genesis`); on Destreza "when the weapon's final status chance is 140%"
(`W:Destreza_Incarnon_Genesis`). So "current" is the final modded value and the cap is on the bonus (0.30 × 1.34 = 0.40;
0.25 × 1.40 = 0.35). In a form the perk reads the form's own chance.

What CC_x contains. The Sicarus page lists Galvanized Crosshairs (both parts, while aiming), Secondary Outburst, Cascadia
Overcharge, Arcane Avenger, Secondary Enervate, the passives of Yareli and Zephyr, Covenant's base value and Cat's Eye; not
King's Gambit, Cascadia Accuracy, Crystallize or Shadow Haze. The Vectis page says that "Critical chance from Primary Acuity
does not work, however Galvanized Scope does", which is the same rule: Acuity is a weak-point bonus (ΣCC_WP), and CC_x is
the value of a body hit. The Cestra page gives no list, so the rule is assumed there. No page names the target's Puncture
stacks; leaving them out is a Decision (UNVERIFIED, OQ-220). No weapon has both directions, so there is no loop.

Sources: `F:core` §13; `F:status` §2.1, §4.15; `W:Status_Effect` §Status Chance, §Multishot ("the status chance on a
listed weapon in the Arsenal is the probability that each pellet will individually proc"), §Average Procs, §Trivia
(per-pellet since U27.2; before U27.2 `1 − (1 − SC)^(1/pellets)`); `W:Damage/Tau_Damage` lines 13-17 ("10 % per stack
for up to 10 stacks ... multiplicative to the status chance of the source", 210 % → 315 % at 5 stacks, 420 % at 10;
"Forced Procs ... will not create additional procs due to this vulnerability"; U37); `JS L9888-9977`.

Bucket membership (not a complete list; values and the full catalogue in `04`). **Default rule** for an unlisted
unconditional line (conditional lines: section 1): "+X % Status Chance" is a ΣSC_rel entry unless the source says flat,
absolute, "added after mods" or "final"
(then ΣSC_abs) or "multiplicative" (then M_sc,w); "Increase Base Status Chance by +X" is SC0+. Lines of an evolution table
follow the rule of section 4.2: "Increase Status Chance by +X" is SC0+ too.

| Bucket | Members |
|---|---|
| SC0 | attack data `StatusChance` per pellet; Kohm family: the data's per-pellet value of the spool state (below) |
| SC0+ | evolution perks "Increase Base Status Chance by +X %" (Furis "Elemental Balance", Braton "Survivor's Edge", Boar, Strun, Kunai, Vasto, Lato, Boltor ...) and "Increase Status Chance by +X" (Despair, Sybaris "Survivor's Edge"), each with its value per pellet from E-2.11a; the cross-stat perks of Cestra, Sicarus and Vectis (E-2.11b) |
| ΣSC_rel | status chance mods incl. dual-stat elemental mods, Galvanized Aptitude/Savvy/Shot +0.8, Galvanized Elementalist, riven Status Chance, Weeping Wounds `0.4·(M − 1)`, Empowered Blades (heavy only), Condition's Perfection (Tennokai), Crimson shard (primary), Prismatic Gem, Vazarin Initiative, Primary Crux, Catalyzer Link family, Elemental Focus (aura, +0.12, "additive with other status chance mods", `W:Elemental_Focus`), Mark of the Beast (secondary, after 6 melee kills), Proton Jet (wall latch), Coda Motovore's trait, +1.00 while Slash is its largest modded physical type (`W:Coda_Motovore`: base 30 % is shown as 60 %; that it adds to mods is UNVERIFIED, D-207, OQ-242), custom p.j |
| ΣSC_abs | Entropy Burst (`W:Calculating_Bonuses` overview), Proton Snap +0.50 at max rank while active ("additive rather than multiplicative": Base × (1 + Normal Status Chance Mods) + Proton Snap, 96 % on a Galatine at 2.0x combo; it also gives status to attacks that have none, and a stance's status multiplier does not multiply it, `W:Proton_Snap` §Notes, rev 2804218; condition `04`), Phenmor "Survivor's Edge" +0.10, Phenmor and Laetum "Elemental Excess" +0.20 ("Bonuses are added after mods as a flat value", `W:Phenmor` L102-121, `W:Laetum` L122-127; U31.5.7 fix "Previously, the base stats were not additive", `W:Phenmor` L291-292), Felarx "Brutal Edge" (total +0.10) and "Racking Wrath" (total +0.20), per pellet by E-2.11a, Knell and Knell Prime "Death Knell" +0.20 per stack, 3 stacks ("increasing final status chance by 20%", `W:Knell`; "final" read as absolute like the crit formula of the same page; AC-87), custom p.l |
| M_sc,st (`sc_mult_stance`) | the multiplier of the stance hit, 1.25 to 2 (`07` §4.1) |
| M_sc,w (`sc_mult_w`) | Mandonel field ×2 ("+100 % Status Chance (multiplicative)", `W:Buffing_Fields`) |
| M_sc,t | Tau `1 + 0.1·n_TAU` (cap from `03`), custom p.k `(1 + x)`, Dante Pageflight status chance vulnerability (combination UNVERIFIED, OQ-207) |

Rules:

- Per pellet: SC is the chance of each pellet; shotguns are not special since U27.2.
- Tau uses the Tau stacks on the target before the instance (CD-04); the instance's own Tau proc does not raise its own
  SC. Whether sibling pellets of one shot see each other's Tau procs follows CD-04 (no; UNVERIFIED like OQ-028).
- Kohm family: "The listed status chance is for the first shot only, and is divided between the pellets the longer it
  is fired" (`W:Kohm` line 30; `F:weapon` §6). Data: Kohm "Single Pellet" SC 0.75, "Fully Spooled" `Multishot = 12`,
  SC 0.0625 = 0.75/12 (`Module:Weapons/data/primary`). Intermediate spool states (`06` `kohm_pellets` n_k of the
  k-th shot): `SC0 = SC0,first / n_k`.
  Multishot mods multiply the pellets without a further division (Decision, UNVERIFIED, OQ-208).
- Merged beams sum SC (E-2.3): a tick can exceed 100 % although one beam does not.
- Negative SC (kitgun loader offsets such as −0.08) cannot roll: SC_r = 0.

### 4.7 Procs of an instance (E-9)

#### 4.7.1 Rolled procs

```text
E-2.12  Count (MC) and generating function (EV)
  n = floor(SC_r), f = frac(SC_r)          (beams: SC_tick in place of SC_r)
  N = n + Bernoulli(f)                     mechanic id "sc_count"
  each of the N procs draws its type independently from w (mechanic id "sc_type"); duplicates allowed
  Γ(z) = E[z^N] = (1 − f)·z^n + f·z^(n+1)
  beams: Γ_beam(z) = Σ_b P(b)·Γ_{b·SC_r}(z)              (b distribution of E-2.3)
  E[N] = SC_r   (beams: E[b]·SC_r)
```

The expected count `SC` per pellet is sourced (`W:Status_Effect` §Average Procs: "Multishot × (Number of Forced Procs +
Status Chance per Projectile)"); the sampling rule `floor + Bernoulli(frac)` is not (UNVERIFIED, OQ-003). Each proc's
type is "independently drawn, so it is possible to apply the same status several times in one hit" (`W:Status_Effect`
§Status Chance).

```text
E-2.13  Type weights
  q⁺_t = max(0, q_t) for damage types t that have a status (IMP ... TAU, BIN, MAR, REN of 00 §2.2); TRU, FIN, CIN
         excluded
  w_s  = q⁺_s·[s ∉ Imm] / Σ_u q⁺_u·[u ∉ Imm]          (s = t)
  if the denominator is 0 (every type immune, or "all" immune): no rolled proc is delivered
  ragdolled target (RAG = 1 in the target state before the shot, 03 E-3.13): an IMP status is never delivered,
  whether rolled or forced (E-2.14) or added by Encumber (E-2.17); weights are NOT renormalized; the IMP draw or
  forced IMP still counts as an Impact proc for Internal Bleeding and Hemorrhage (E-2.15) and, by Decision, for
  Magnetic Welt.  δ_rag = w_IMP if RAG = 1, else 0
  ς_i = 0 (part r_i with status_ok = false, 05: Juggernaut parts other than maw and belly; or an is_object
  target, 05 E-5.24): the instance delivers no proc at all (rolled, forced, triggered, Encumber); it
  still rolls crit unless χ_i = 0 (E-2.6)
```

```text
E-2.13a Ragdoll state in the EV evaluator
  RAG is read from the state before the shot and entered only in P4b (03 E-3.13), so every instance of one proc event
  (08 §4.2) sees the same RAG. For each event e the EV evaluator computes every quantity of E-2.13 to E-2.18 twice,
  with RAG = 0 and with RAG = 1, and mixes the event's results:
      X_e = (1 − ρ_RAG,e)·X_e(RAG = 0) + ρ_RAG,e·X_e(RAG = 1)        ρ_RAG,e = P(RAG = 1 at t_e), 08 E-8.27
  for X = per-instance E[N_s], A_s, φ_s, π_any,i, e_i, e_s,i, P_enc,e, and every product over the instances of e
  (P_enc,e, e_i, the sibling CO count of 08 E-8.10). Mixing a_enc,i or A_s per instance before such a product is
  wrong (TV-02-25). Targets that cannot be ragdolled (03 E-3.13) have ρ_RAG,e = 0. 03 E-3.13 makes ragdoll immunity
  depend on og_present, which 00 §4.1 sets per layer view, so ρ_RAG,e is per view (0 in the overguard view of an
  enemy with overguard).
```

Combined physical types (AC-02, AC-03). q_t is the composition after the Tau step `01` E-1.16. A physical type that joined
Tau is gone from it, so the instance rolls Bind, Marrow or Rend with the whole combined share and never the physical
status: Braton Prime with Sawtooth Clip and Sensate Rounds (q = IMP 2, PUN 11, REN 77 of 32, 00 §3.2) rolls Rend with
0.8556 and no Bleed. There are 21 status types, at most 20 of them on a target at once (00 §2.2, `03` §4.1).

Negative types (AC-56). Since Update 45 every physical curse of a riven with three bonuses (−145.8 % to −178.2 %), and
most of those with two (−96.2 % to −117.6 %), pushes its type below zero unless a mod offsets it (`W:Riven_Mods`). Such
a type has weight 0 and does not dilute the others. 00 E-9 has the same clamp and the same excluded types. Whether the
negative type also lowers the hit total is not decided here: it does by default (UNVERIFIED, `01` OQ-106, test IGT-33),
and entry `negative_types` of T-44 switches it.

Sources: `W:Status_Effect` §Damage Distribution (`Proc Type Chance = Damage / Total Damage`, 20/5/10/25/50 example),
§Status Immunity Interactions ("modified by enemy status immunities ... excluded from proc type chance calculations";
"not altered by enemy resistances or weaknesses"), §Trivia (physical 4× weight before U27.2, obsolete);
`W:Damage/Impact_Damage` lines 25-26 (ragdoll: "Enemies that are currently ragdolled cannot be inflicted with Impact
statuses. Any status proc that rolls the Impact damage type will instead inflict no status. Hemorrhage and Internal
Bleeding can still trigger"); `F:status` §2.2. The first sentence covers forced Impact too. The page names only
Hemorrhage and Internal Bleeding; extending "can still trigger" to Magnetic Welt (the same mechanic on shotguns) and to
forced Impact is a Decision (UNVERIFIED, OQ-219). The ragdoll state RAG is `03`'s (§8.10 E-3.13; owner per 00 §7.1
and §7.2; duration UNVERIFIED, `03` OQ-326): entered in P4b of a shot by a forced "Ragdoll" proc (weapon or stance
data, `07` §4.1) or by a Lifted proc on a Lifted target, 3 s, never on ragdoll-immune targets. This document
reads it as an input, from the state before the shot (CD-04): a shot's own Ragdoll proc does not discard that shot's
Impact procs. The EV form is E-2.13a; `08` supplies ρ_RAG. Weights use the quantized composition
q_t (Decision D-024, UNVERIFIED, OQ-004); combined elements have replaced their components in q_t (`01`), so component
statuses cannot roll. Excluding non-status types from the denominator is a Decision (UNVERIFIED, OQ-206). Full status
immunity (Eidolons, Ropalolyst, Tusk Thumpers, Profit-Taker Orb, Exploiter Orb ..., `W:Status_Effect` §Status Immune
Enemies) is `Imm = all` in `05` data.

#### 4.7.2 Forced procs

A forced proc is "guaranteed to occur regardless of the status chance and damage distribution", "independent from
normally occurring procs which can also take place alongside", "not the same as having 100 % status chance"
(`W:Status_Effect` §Forced Procs). Per pellet (`W:Status_Effect` §Average Procs), per merged beam tick (E-2.3). Tau adds
none. A forced physical proc stays physical: "If a weapon inflicts a forced procs of any physical type damage, that
damage will not combine with Tau" (`W:Damage/Tau_Damage`), also when the attack's own physical share became Bind, Marrow
or Rend. A forced proc of an immune type is dropped; a forced IMP on a ragdolled target is not delivered (E-2.13); an
instance with ς_i = 0 delivers none. φ_s counts the delivered forced procs of s on the instance:

```text
E-2.14  φ_s = ς_i·Σ_sources (number of listed procs of s on the instance)·[s ∉ Imm]·[s ≠ IMP or RAG = 0]
        (no SC, no Tau, no weights);  beams: φ_s per merged tick, not × b
        φ_IMP^raw = the same count without the ragdoll factor (it still sets I in E-2.15)
```

Sources of φ:

| Source | Rule | Source of the rule |
|---|---|---|
| Weapon data `ForcedProcs` (716 attacks) | each listed proc once per instance | `DS:wiki` (Module:Weapons/data); `F:weapon` §10.1 |
| Lex and Latron Incarnon forms, every variant of both lines | 1 IMP on each direct hit of "Incarnon Form"; not on Latron's explosion | "guarantees Impact procs" (`W:Lex_Incarnon_Genesis`); "Collision deals Impact damage and have a guaranteed Impact proc" (`W:Latron_Incarnon_Genesis`), both stated for all variants. The data has the proc on Lex Prime and Latron Prime only; a missing field does not contradict the page (AC-177, ruling R-F), so Lex, Latron and Latron Wraith take it from the hand table (section 4.10) |
| Conditional weapon traits: distance (Catchmoon within 10 m, Arca Plasmor within 14 m, Fulmin within 9 m, Quellor within 18 m), direct hit (Acceltra, Kuva Ogris, Lenz, Purgator 1, Tombfinger, Stahlta alt-fire), full charge (Javlok alt-fire explosion), magazine event (Shedu "upon depleting mag"), alt-fire explosion (Scourge) | apply only when the condition holds; distance via T-27 (`06`), charge and last-shot flags from `06`; the data lists these procs unconditionally or not at all, so they come from the hand-authored table of section 4.10 | `W:Internal_Bleeding` §Tips L36-54, `W:Hemorrhage` tips, `W:Magnetic_Welt` tips |
| Evensong | 7 Puncture per direct hit and per explosion, "bypassing the normal limit of 5"; 5 on enemies capped at 4 (cap rule `03`); the data lists only 2 `Puncture` entries, so the count is a hand-table override (section 4.10) | `W:Evensong` lines 17, 42-44 |
| Cedo alt-fire explosion | 2 forced procs that SC cannot increase: first drawn with the normal weights over the modded elements and innate Blast, second uniform over HEA, COL, ELE, TOX (mechanic id "cedo_type") | `W:Cedo` lines 42-46 (D-202) |
| Nukor, Kuva Nukor | Microwave (MIC) on every hit (application rule UNVERIFIED, no data field) | `W:Microwave` (OQ-215) |
| Stance hits (07 data `Procs`) | each listed name once per hit | `07`; `F:melee` §2.1 |
| Buffs (04): Conductive Sphere +1 ELE per field; Toxic Lash forced TOX on its extra hit (E-14) | as catalogued | `F:buffs` §1.12, §1.4 |
| Mods (04 §5.3) adding one proc of a random type (Amanata Pressure on heavy attacks at M ≥ 8, Higasa Serration on the alternate fire) or ELE procs with a chance of their own (Prototype Shock Coils); Melee Scourge (arcane), several procs of random types with a chance | E-2.20 | `Module:Mods/data` descriptions; values, gates and the uniform type Decision `04` |

```text
E-2.20  Random-type and chance forced procs of 04 effects (mechanic ids "aug_type", "aug_ele", "scourge")
  qualifying instance i: the gate of the 04 §5.3 entry holds for i (Amanata Pressure: heavy-attack instance with the
          hit's combo multiplier M ≥ 8, 07; Higasa Serration: instance of the alternate-fire attack; Prototype Shock
          Coils: every instance of an attack of the weapon carrying the mod; Melee Scourge: melee instance with M < 6)
  random type: one proc per qualifying instance, type s uniform over ENC13 (E-2.17; draw "aug_type", 04 Decision)
  chance:      SC_aug = max(0, (0.20·(1 + ΣSC_rel) + ΣSC_abs)·M_sc,w·M_sc,t)       the buckets of E-2.11;
               independent of the roll of E-2.12 and of the weights w
               x_ele = floor(SC_aug) + Bernoulli(frac(SC_aug)) ELE procs per qualifying instance (draw "aug_ele"), i.e.
               per pellet and per merged beam tick (UNVERIFIED, OQ-234; more than one proc above 100 % by analogy with
               E-2.12, UNVERIFIED)
  several random types (Melee Scourge): y = Bernoulli(p_MS) per qualifying instance (draw "scourge"), p_MS = 0.15; on
               success m_MS procs (7 at max rank), each with its own type draw "aug_type", uniform over ENC13,
               duplicates allowed (Decision, UNVERIFIED, OQ-241)
  delivery: as every forced proc (E-2.14): dropped if s ∈ Imm, IMP not delivered if RAG = 1, nothing if ς_i = 0
  x_aug,s = the number of delivered procs of s (0 or 1; Melee Scourge 0 ... m_MS). Each is a forced proc of the
          instance for E-2.15 (an added IMP sets I, also when the ragdoll discards it; an added SLA / MAG sets
          S_r / M_r), E-2.16 (an added SLA suppresses Seeking Talons), E-2.17 (π_any) and E-2.17a/b
  EV: the draws are independent of every other draw of the instance. Condition E-2.15 to E-2.18 on the outcome o of
          the draw (random type: the 13 types, 1/13 each; chance: the numbers of ELE procs that SC_aug allows), with
          the added procs as forced procs, and average over o with P(o). ω_i of E-2.18 does not depend on o.
          E[x_aug,s] = ς_i·d_s / 13 (random type) ; SC_aug·ς_i·[ELE ∉ Imm] (chance, s = ELE) ;
                       p_MS·m_MS·ς_i·d_s / 13 (Melee Scourge)
          Melee Scourge, on success: P(≥ 1 draw of s) = 1 − (12/13)^m_MS ;  the outcomes that matter to E-2.15 are
          "no SLA drawn" (12/13)^m_MS and "neither IMP nor SLA drawn" (11/13)^m_MS
```

The three descriptions are "When Combo Multiplier reaches 8x, Heavy attacks apply a random Status Effect to enemies
hit", "Alternate Fire applies a random Status Effect to enemies hit" and "shots have a 20% base chance to apply extra
Electric status independent of modded damage types" (`M:Mods` L1746, L13114, L21199). The page of Prototype Shock
Coils adds that this chance "is an independent second roll which also scales with all sources of improved Status
Chance" (`W:Prototype_Shock_Coils` §Notes, rev 2814671): 0.60 at +200 %, not 0.20 (TV-02-30). "All sources" is read as
every bucket of E-2.11, flat bonuses and Tau included (UNVERIFIED). None of the texts states the type distribution or
whether a pellet or a shot rolls; the uniform type is `04`'s Decision, the rest this document's (OQ-234). Averaging
over o, not adding E[x_aug,s] to an unconditioned π_IB or A_s, is exact: an added IMP makes I certain and an added SLA
removes Internal Bleeding (TV-02-26: E[x_IB] 0.0525 against 0.035 when the added proc is ignored).

Melee Scourge: "adds a 15% chance to inflict random Status Effects on hit", 2 / 3 / 4 / 5 / 6 / 7 by rank; at 5× combo
it still works, "6x combo or higher will prevent it"; "Does not apply Tau, Bind, Marrow, Rend" (`W:Melee_Scourge`;
AC-29). The page does not say whether the seven types can repeat (OQ-241).

Two more triggers of Melee Scourge are on the page and are **not modelled**: "Blast proc damage can trigger the effect", and
it "applies to some Extra Hit effects" (Xata's Whisper "Works", Toxic Lash "Does not work"; the other tested rows are
Duviri decrees, except the untested Vulcan Blitz). Both are instances that roll no procs in this document (section 1): the
extra hit and its procs belong to `04` (E-14, E-4.13), the Blast detonation to `03`. The page does not say with which chance
or how often they trigger, and a Blast proc from the arcane could trigger it again. Until `04` has an entry for them, the
arcane is slightly too weak on a build with Blast or Xata's Whisper (Decision, UNVERIFIED, OQ-241).

Proc-name mapping (weapon and stance data). Names are normalised by removing spaces before the lookup (the data writes
"Tesla Chain" and "Big Stagger", `Module:Stances/data`, `Module:Weapons/data`): Impact, Knockback → IMP; Puncture,
Weakened → PUN; Slash, Bleed → SLA; Heat → HEA; Cold → COL; Electricity, TeslaChain → ELE; Toxin → TOX; Blast, Detonate
→ BLA; Radiation → RAD; Gas → GAS; Magnetic → MAG; Viral → VIR; Corrosive → COR; Void → VOI; Tau → TAU; Bind → BIN;
Marrow → MAR; Rend → REN; Microwave → MIC; Knockdown → KND; Lifted → LIF. An unknown name after normalisation is a
data-build error. Ragdoll, Stagger, BigStagger, Blind, Stun, Impair, Disarmed, Finisher and empty strings are
crowd-control-only: no StatusType, ignored by the damage engine except that Ragdoll enters the ragdoll state (`03`
E-3.13) and Stun's CO counting is `03`'s (OQ-216). Finisher occurs only on the ranged part of the Caustacyst heavy
attack (`Stances_data.lua` L1666, L1673: `{ "Knockback", "Finisher" }`); it opens the target to a finisher and is not a
status (`03` §4.2). This list and `03` §4.2 MUST agree. Sources: `W:Status_Effect` §General and §Independent from
Damage; `Module:Stances/data` and `Module:Weapons/data` proc-name counts (rechecked 2026-11-24: every name in either
module is in the mapping above or in this list; the weapon modules of 2026-12-28 add no name, and no attack forces Bind,
Marrow or Rend).

#### 4.7.3 Impact-triggered procs: Internal Bleeding, Hemorrhage, Magnetic Welt

```text
E-2.15  Per instance (mechanic ids "ib", "welt", "fb")
  I      = the instance carries ≥ 1 Impact status: a rolled IMP draw (also when the ragdoll rule discards it) or a
           non-immune forced IMP (φ_IMP^raw ≥ 1, also on a ragdolled target)
  p_IB   = p_IB0·(FR < 2.5 ? 2 : 1)             p_IB0 = 0.35 at max rank (04); strict "< 2.5"
           FR = 06's `fire_rate` of the attack: data FireRate (attack field first) × the fire-rate bucket incl. the
                bow ×2 weighting of 06 E-6.1; a child (radial) attack uses its parent attack's FR      (Decision)
  IB / Hemorrhage:  x_IB = Bernoulli(p_IB)  if I and not S_r       → one SLA (shared with Hunter Munitions, E-2.16)
  Magnetic Welt:    x_W  = Bernoulli(p_W)   if I and not M_r       → one MAG   (p_W like p_IB)
  S_r, M_r = the instance already carries a rolled or forced (weapon trait, stance) SLA / MAG proc
  Flashing Bleed (evolution perk of Magistar, Bo and Furax; melee):
                    x_FB = Bernoulli(p_FB)  if I and no SLA on the instance from any source, Seeking Talons included
                           (E-2.16; drawn after "st")               → one SLA         p_FB = 0.50 Magistar, 0.40 Bo, Furax
  at most one trigger per instance, regardless of the number of Impact procs
```

Only an Impact status sets I. An Impact share that joined Tau to Bind rolls Bind and triggers none of these procs, and a
Slash share that became Rend rolls no Slash, so it neither bleeds nor blocks them (AC-03). A forced Impact stays Impact
(section 4.7.2) and still sets I.

Flashing Bleed (AC-189): "Flashing Bleed can proc once for every hit, and only if there is no other Slash proc on the
hit. This makes it only 30% to 20% effective instead of the perceived 50%"; "More than one Impact proc will only roll
the chance once"; a hit with an Impact proc and a Slash proc, natural or from Seeking Talons, "will not roll Flashing
Bleed at all" (`W:Magistar_Incarnon_Genesis` §Known Bugs). So its chance per hit is `p_FB × P(at least one Impact proc
and no Slash proc on the hit)`. This is stated for Magistar. The pages of Bo and Furax give only the 40 %: the same rule
is `inferred` there, flagged (UNVERIFIED, OQ-241). On a knocked-down enemy "Impact effects will not apply but the bleed
still will" (`W:Bo_Incarnon_Genesis`), which fits I.

Sources: `F:addmul` §8; `W:Internal_Bleeding` (rifle, U29.10) and `W:Hemorrhage` (pistol, U29.10) §Notes: "chance is
doubled when the weapon's fire rate is below 2.5", "If the weapon's fire rate is exactly 2.5 it won't count",
"Proccing impact more than once ... will not allow this mod to proc more than once", "Fire Rate buffs ... can
negatively impact this mod", bow hidden fire rates (1.0; Cinta 1.5; Kuva Bramma and Nataruk 0.667), "Cannot produce
multiple procs in a single instance of damage alongside any other Slash sources, such as a weapon's innate Slash,
Hunter Munitions, or the debuff from Seeking Talons"; `W:Magnetic_Welt` (shotgun, U38), same notes for Magnetic;
`W:Damage/Impact_Damage` line 26; `JS L9853-9878`. The suppression by an already rolled SLA / MAG (`not S_r`) follows
the three mod pages and contradicts nothing on them; the Hunter Munitions page (E-2.16) states the other behaviour for
its own mod (OQ-204, closed); the alternative (the second Slash is allowed) is entry `second_slash` of T-44. Which
fire rate counts for charge and spool weapons: FR, not EFR (Decision, OQ-214).

Two source conflicts on the threshold (OQ-226):

- Equality. The Internal Bleeding, Hemorrhage and Magnetic Welt pages say "If the weapon's fire rate is exactly 2.5 it
  won't count" and label their worked cases "≥ 2.5" / "< 2.5" (`W:Internal_Bleeding` §Notes); the Hunter Munitions page
  labels the same worked cases "> 2.5" / "<= 2.5" (`W:Hunter_Munitions` L40). The engine uses strict `< 2.5` (three
  per-mechanic pages with an explicit sentence beat one label on another mod's page, 00 §1.4).
- Bow fire rates. `W:Internal_Bleeding` lists bow "hidden" fire rates "1; Cinta with 1.5 Fire Rate; Kuva Bramma and
  Nataruk with 0.667". The data has `FireRate = 0.667` on all three Cinta attacks; 1.5 is Cinta's Charged Shot
  `ChargeTime` (`M:Weapons` primary, Cinta block). The engine uses the data value (Decision: the page's 1.5 matches the
  charge time, and the data is the source every other weapon's FR comes from). Both values are below 2.5 unmodded; they
  differ once fire-rate mods (×2 for bows) are added.

#### 4.7.4 Hunter Munitions and the forced-Slash group

```text
E-2.16  Per instance (mechanic ids "hm", "st")
  x_HM = Bernoulli(p_HM) if k ≥ 1                 p_HM = 0.30 at max rank; primary weapons (incl. Artemis Bow since U33)
  forced SLA added if x_HM or x_IB                (at most one Slash from the pair; independent draws)
  Seeking Talons (target marked, 04):  x_ST = Bernoulli(p_ST) if no SLA on the instance from any source above
           p_ST = min(1, 0.75·Str)                   Str: Garuda's Ability Strength (04, T-20)
  Hunter Munitions is NOT suppressed by a rolled SLA (it stacks with a status-chance Slash)
  attack with the hand flag `no_talons` (Coda Bassocyst "Alt-Fire", W:Coda_Bassocyst §Known Bugs):  p_ST = 0
```

Sources: `W:Hunter_Munitions` (U22.3) §Notes: "30 % trigger chance is independent ... not affected by the weapon's
Status Chance, or damage type distribution", "Cannot produce multiple procs in a single instance of damage alongside
forced Slash from sources such as Internal Bleeding or ... Seeking Talons, but can stack with Slash statuses applied
using a weapon's innate status chance", "Procs of Hunter Munitions and Internal Bleeding are drawn independently, and
if both proc at the same time, only 1 slash proc is applied", worked probabilities 54.5 % (fast) and 79 % (slow), "On
direct hit, AoE weapons can potentially trigger Hunter Munitions twice" (direct and radial instances each roll);
`W:Seeking_Talons` info ("will not receive a forced slash proc from the ability on the same attack that naturally
triggered a slash proc through status chance, or from other sources of forced Slash statuses such as Hunter Munitions
and Internal Bleeding"; "Ability Strength 75 % chance to cause a Slash Status Effect"; "Status chance is capped at 100
%, achievable with 134 % Ability Strength", `W:Seeking_Talons` L22-24); `F:addmul` §8; `W:Multishot` §Continuous
Weapons (once per beam tick). One roll per crit instance regardless of tier: the page says "upon a Critical Hit", and
that the 30 % "is independent to itself" (§Notes, rev 2722408; 00 OQ-018, closed).

EV forms (independence of crit and status, CD-03):

```text
  P_c     = P(k ≥ 1)                                        (E-2.7)
  π_IB    = P(I ∧ ¬S_r)  = Γ(1 − w_SLA) − Γ(1 − w_IMP − w_SLA)     no forced IMP, no forced SLA
          = Γ(1 − w_SLA)                                            ≥ 1 forced IMP (φ_IMP^raw), no forced SLA
          = 0                                                       ≥ 1 forced SLA
  E[X_SLA]   = 1 − (1 − p_HM·P_c)·(1 − p_IB·π_IB)                    expected forced Slash from HM/IB
  E[c·X_SLA] = p_IB·π_IB·E[c] + p_HM·C1·(1 − p_IB·π_IB)               crit-weighted (for the Slash DoT seed)
  E[x_ST]    = p_ST·(1 − p_HM·P_c)·(Γ(1 − w_SLA) − p_IB·π_IB)         (no forced SLA; p_ST already capped at 1)
  E[c·x_ST]  = p_ST·(Γ(1 − w_SLA) − p_IB·π_IB)·(E[c] − p_HM·C1)
  Flashing Bleed: E[x_FB] = p_FB·(1 − p_ST·[target marked])·π_IB ;  E[c·x_FB] = E[x_FB]·E[c]     (melee: p_HM = p_IB = 0)
  Magnetic Welt: E[x_W] = p_W·π_W,  π_W = Γ(1 − w_MAG) − Γ(1 − w_IMP − w_MAG)  (variants as for π_IB)
  ragdoll: unchanged (an IMP draw or a forced IMP still counts as I)
  beams: evaluate every line above conditionally on the merged count b (SC_tick = b·SC_r, Γ = Γ_{b·SC_r}), then
         average: proc counts E[X] = Σ_b P(b)·X(b); DoT masses (seed × b) E[b·X] = Σ_b P(b)·b·X(b)
```

On beams the crit factor is the same for every b (one crit roll with one beam's CC), but π_IB, π_W and Γ depend on b,
so `E[b·X] ≠ E[b]·E[X]` (TV-02-10: 1.54815 vs 1.531875 for E[b·c·X_SLA]).

The wiki's worked check (crit and Impact certain): fast `1 − 0.7 × 0.65 = 0.545`, slow `1 − 0.7 × 0.3 = 0.79`
(TV-02-10).

#### 4.7.5 Secondary Encumber and other proc-triggered procs

```text
E-2.17  Secondary Encumber (per proc event; mechanic ids "enc", "enc_type")
  proc event e (08 §4.2): all instances of one shot that land at the same time (equal times on the integer microsecond
          grid of 00 CD-14, 08 E-8.0a): the pellets j = 0 .. n_pel − 1 (or the
          merged beam tick), then the zero-delay child instances in (p, q) order; a child with an explosion or embed
          delay forms its own event
  a_enc,i = c_enc × π_any,i           c_enc = 0.24 at max rank (04); π_any,i = P(instance i delivers ≥ 1 status)
  π_any,i = 0                         if ς_i = 0 (status_ok = false on r_i, or an is_object target; E-2.13)
          = 1                         else if i has ≥ 1 delivered forced proc (φ_s ≥ 1 for some s, E-2.14)
          = 0                         else if every status type is immune (all q⁺_u·[u ∉ Imm] = 0, or Imm = all)
          = 1 − Γ_i(δ_rag)            otherwise (Γ_i(δ_rag) = P(no rolled proc of i is delivered); δ_rag of E-2.13)
          (beams: Γ of the merged tick)
  the instances of e are tried in order, one draw "enc" each, keyed by the instance's anchor (08 E-8.0), until one
  succeeds; the success adds one proc to that instance, uniform over ENC13 = {IMP, PUN, SLA, HEA, COL, ELE, TOX, BLA,
  COR, MAG, VIR, GAS, RAD} (draw "enc_type"); dropped if immune, and IMP dropped if ragdolled; at most one per event
  e_i     = a_enc,i·Π_{i' before i in e}(1 − a_enc,i')          P(the event's Encumber proc lands on instance i)
  P_enc,e = 1 − E[ Π_{i ∈ e}(1 − a_enc,i) ]                      expectation over n_pel (E-2.2) and the child counts
  non-beam shot without zero-delay children, every pellet with the same a = a_enc,j:
          P_enc = 1 − ( (1 − f)·(1 − a)^n + f·(1 − a)^(n + 1) )      n, f of MS
```

Source: `W:Secondary_Encumber` §Notes ("only apply a max of 1 additional status effect per instant of time, similar to a
very short cooldown ... more multishot does allow more chances of an Encumber proc until one succeeds", average per shot
`1 − (1 − 24 % × min(statusChance, 1))^pelletCount`, "Explosions, Hitscan Punch Through ... and other simultaneous
attacks will only proc up to once on a single target at a time", "Projectile Multishot (Detron) will only proc once per
small target because the projectiles typically strike within Encumber's cooldown", "Delayed hits such as projectile
rebounds, embed delays ... can proc Encumber multiple times per shot", "Forced procs ... can trigger Encumber", "Random
proc is uniformly chosen from the following and is independent from the weapon's damage distribution" with the 13-entry
list, exalted weapons since U38.5). This settles the uniform choice of D-021, as 00 D-021 now records. The cooldown
length is not given; modelling "one instant" as `08`'s proc event (same shot, same time) is a Decision (UNVERIFIED,
OQ-231): a parent pellet and its zero-delay explosion share one Encumber proc, a delayed explosion has its own. The
Encumber proc is appended after E-2.15 and E-2.16 and triggers nothing in them, and the procs of E-2.15 and E-2.16
(Internal Bleeding, Hemorrhage, Magnetic Welt, Flashing Bleed, Hunter Munitions, Seeking Talons) do not count as a
delivered status for π_any (Decision, UNVERIFIED, OQ-218; the page names weapon forced procs only). The wiki's per-shot
formula uses `min(statusChance, 1)` as π_any; E-2.17 uses the exact P(≥ 1 delivered proc), which equals `min(SC, 1)` for
SC ≤ 1 without forced procs, immunity or ragdoll.

Other proc-triggered procs (catalogue and values `04`, effects `03`; this document only fixes their trigger
probabilities, which use `A_s = P(instance carries ≥ 1 proc of s)` of E-2.18):

- Secondary Cryogenic: on a Puncture status, Cold stacks (3 at max rank) on the target and enemies in 15 m
  (`W:Secondary_Cryogenic`). Decision: one trigger per instance with ≥ 1 PUN (UNVERIFIED).
- Archon Continuity and Archon Vitality (warframe mods; rule E-2.17a) act on ability procs and on **exalted-weapon**
  instances only; they never add procs to ordinary weapon instances (D-204).
- Primary Debilitate (primary arcane; rule E-2.17b). Faction three times on its DoT per its page, as 00 D-073 now
  decides (OQ-217 closed; the seed of its proc is `03`'s, `03` OQ-313).

```text
E-2.17a Archon Continuity / Archon Vitality (exalted-weapon instances only; no random draw)
  Continuity: instance carries ≥ 1 delivered TOX proc (any source of E-2.12 to E-2.17)  → + one COR proc
  Vitality:   instance carries ≥ 1 delivered HEA proc (any source of E-2.12 to E-2.17)  → + one HEA proc
  each at most once per instance, regardless of the number of TOX / HEA procs; dropped if immune
  EV: E[N_COR] += A_TOX ;  E[N_HEA] += A_HEA                     (A_s all sources, E-2.18)

E-2.17b Primary Debilitate (primary weapons; mechanic ids "deb", "deb_type", "deb_comp")
  Q_i = { s ∈ SE ∪ {BIN, REN} : the instance carries ≥ 1 delivered proc of s (E-2.12 to E-2.17a) and n_s ≥ 10 before
          it (CD-04) }                                          MAR never qualifies: its cap is 8
        a target limited to 4 stacks never gets there, unless a cap bonus lifts one status to 10 (Corrosive with two
        Tauforged Emerald shards, 03 E-3.2)
  if Q_i ≠ ∅:  x_deb = Bernoulli(p_deb); on success choose s uniformly in Q_i ("deb_type"), then one of the two
               components of s (00 §2.2: BLA = HEA+COL ... COR = ELE+TOX; BIN = IMP+TAU, REN = SLA+TAU)
               uniformly ("deb_comp"); add one proc of it
               (dropped if immune); at most once per instance
  EV, one qualifying type s:  E[added procs of each component of s] = p_deb·P(n_s ≥ 10)·A_s / 2
  EV, several: enumerate which qualifying types the instance carries (the N rolled draws are multinomial over w;
               forced and triggered procs are fixed per instance), with the target-state probabilities P(n_s ≥ 10)
               taken as independent across types (00 §4.2)
```

Sources: Archon Continuity "Abilities that proc a Toxin status effect will also proc a Corrosive status proc",
"Abilities that inflict multiple Toxin procs at once ... will only inflict a single Corrosive status proc", "All Exalted
Weapons when modded with Toxin, or when triggering a Toxin proc via Arcanes, such as Secondary Encumber"
(`W:Archon_Continuity` §Notes); Archon Vitality "Always inflicts exactly 1 additional heat stack per instance of heat
status being applied, regardless of how many heat stacks are applied at once", "All Exalted Weapons when modded with
Heat" (`W:Archon_Vitality` §Notes); the extra Heat proc "deals the same damage" (same DoT seed, `03`). Primary
Debilitate: "If an enemy has 10 stacks of a combined Status Effect, inflicting the same Status Effect again has a 100 %
chance to inflict one of the base Status Effects it is composed of" (`M:Arcane` L2018-2020; 50 % at rank 0 to 100 % at
rank 5, `W:Primary_Debilitate`), "will only activate once per damage instance". It "will not function on bosses who have a
reduced status cap, nor will it work on Marrow due to this status being capped to 8 stacks" and "will still work as
expected for Bind and Rend" (§Notes, rev 2832163), so Rend can add Slash. The parts of Bind and Rend are those of
`W:Damage/Tau_Damage`. One gap: the page says that a full stack of Blast can trigger the arcane too, "less often due to
all Blast stacks being consumed once the cap is reached"; here the tenth stack detonates at once, n_BLA is never 10 before
an instance, and Blast adds nothing (UNVERIFIED how the game orders the two). Which component, and which type when
several qualify, is not stated: uniform choices are a Decision (UNVERIFIED, OQ-232; `JS L10621-10639` makes the same
choice, no game source does). Counting every proc of the instance listed before it (incl. Magnetic Welt's MAG and an
Encumber proc of a combined type) as "inflicting the same Status Effect" is a Decision (OQ-232).

#### 4.7.6 Expected procs per instance (EV)

```text
E-2.18  Per instance i (non-beam). Beams: condition every line on the merged count b (Γ = Γ_{b·SC_r}, e_i of the tick)
        and average with P(b), as in E-2.16. Every line is conditional on RAG; E-2.13a mixes per proc event.
  A_s (rolled only)       = (1 − Γ(1 − w_s))·[delivered]       (ragdoll: A_IMP = 0)
  E[N_s] (rolled)         = SC_r·w_s·[delivered]               beams: E[b]·SC_r·w_s
                            [delivered] = ς_i·[s ∉ Imm]·[s ≠ IMP or RAG = 0]
  d_s                     = [s ∈ ENC13, s ∉ Imm, not (s = IMP and RAG = 1)]            (Encumber can deliver s)
  e_s,i                   = e_i·d_s / 13                       expected Encumber procs of s on i (e_i of E-2.17)
  ε_s,i                   = ω_i·c_enc·d_s / 13,  ω_i = Π_{i' before i in the event}(1 − a_enc,i')
                            (P(Encumber of s on i | i delivers a status); e_s,i = ε_s,i·π_any,i; ω_i was written r_i
                            before 2026-11-24, which is the part record)
  E[N_s] (all sources)    = rolled + φ_s + [s = SLA]·(E[X_SLA] + E[x_ST] + E[x_FB]) + [s = MAG]·E[x_W] + e_s,i
                            + E[x_aug,s] (E-2.20) + E-2.17a and E-2.17b additions + other proc-triggered arcanes (04)
  with an E-2.20 draw on i, every line of this equation is evaluated per outcome o of that draw and averaged (E-2.20)

  A_s (all sources up to E-2.17), with trigger t(SLA) = Internal Bleeding (p_IB, π_IB), t(MAG) = Magnetic Welt
  (p_W, π_W), no trigger for other s (p_t = 0); on a melee hit with Flashing Bleed t(SLA) = (p_FB, π_IB):
    A_s = 0                                       if ς_i = 0 (E-2.13), or s ∈ Imm
    A_s = 1                                       else if φ_s ≥ 1 (a delivered forced proc of s)
    A_s = 0                                       else if s = IMP and RAG = 1
    1 − A_s = H_s·( q0_s − ε_s,i·(q0_s − qnD_s) )  otherwise
      q0_s  = P(no rolled s, no trigger proc of s)                          = Γ(1 − w_s) − p_t·π_t
      qnD_s = P(no rolled s, no trigger proc of s, no delivered status)    = 0 if i has ≥ 1 delivered forced proc,
                                                                            else Γ(δ_rag) − p_t·(Γ(δ_rag) − Γ(0))
                                                                            (a forced IMP discarded by the ragdoll
                                                                            makes I certain: Γ(δ_rag)·(1 − p_t))
      H_SLA = (1 − p_HM·P_c)·(1 − p_ST·[target marked]) ;  H_s = 1 for s ≠ SLA
  A_S for a set S of types without a trigger (E-2.17a: S = {TOX, COR}): the same form with w_S = Σ_{s∈S} w_s,
    q0_S = Γ(1 − w_S), qnD_S as above with p_t = 0, ε_S,i = Σ_{s∈S} ε_s,i, H_S = 1
  A_s after E-2.17a: A_COR ← A_{TOX, COR} (Continuity), A_HEA unchanged (Vitality needs a HEA proc already)
  A_s after E-2.17b, and any union containing SLA or MAG with an active trigger: enumerate the instance's joint
    distribution (N ∈ {n, n + 1}, the N draws multinomial over the relevant types and "other", the independent
    Bernoulli draws of E-2.15 to E-2.17); the number of relevant categories is small
  per second: λ_s = Σ over instances per second (08)
```

Why the correction term: the Encumber proc can only land on an instance that delivers a status (E-2.17), and an
instance that rolled nothing is also one that rolled no s, so Encumber and the rolled procs are not independent. The
plain product `(1 − A_s,rolled)·(1 − e_s,i)·…` overstates A_s (TV-02-21: 0.0934 vs the exact 0.0895 confirmed by a
Monte Carlo run). The trigger procs of E-2.15 and E-2.16 are not Encumber triggers (OQ-218), so H_s factors out.

`A_s` per instance feeds `03` and `08` (distinct-status presence, CO count for later pellets, Secondary Cryogenic,
Encumber).

### 4.8 Order of operations for one shot

1. Shot from the schedule (`06`, `07`). Draw `n_pel` (E-2.2) or `b` (E-2.3); child attacks draw nothing (E-2.1).
2. For each pellet j = 0 ... n_pel − 1 in order (CD-04: each pellet reads the target state as it was before the
   shot for debuffs, and the CO count including earlier pellets, `04`):
   1. Hit context: own or donor stats (E-2.2a), part r_i (T-03 or `torso_only`, `05`; radial and `radial_parent_part`
      rules of E-2.10), χ_i and ς_i, RAG before the shot (`03` E-3.13), radial flag, combo M and heavy flag (`07`),
      active conditions (T-02).
   2. CC (E-2.4) → CC_r.
   3. CDM (E-2.5): conditional base addition from CC, quantization in f32, then mods, Cold, Doughty, field.
   4. Tier k (E-2.6): crit roll, Vigilante, promotion; k = 0 without draws when χ_i = 0.
   5. Part and h (E-2.10, E-2.8); crit factor c_k.
   6. SC (E-2.11) with Tau stacks before the shot.
   7. Rolled procs: N, then N type draws; immunity and ragdoll filtering (E-2.12, E-2.13).
   8. Forced procs (weapon traits, stance, buffs) (E-2.14), then the random-type and chance procs of E-2.20.
   9. Impact-triggered procs (E-2.15), then Hunter Munitions and Seeking Talons (E-2.16), then Flashing Bleed (E-2.15).
3. Zero-delay child instances of the same proc event (`08` §4.2), in (p, q) order: steps 2.1-2.9 with the radial rules.
4. Encumber, once per proc event over the instances of steps 2 and 3 in that order (E-2.17); then per instance Archon
   Continuity / Vitality (E-2.17a), Primary Debilitate (E-2.17b) and other proc-triggered arcanes (`04`).
5. Hand over (k, c_k, h, Part, proc list) of every instance to E-12/E-13/E-14; damage is applied before the procs
   (CD-04, `03`).
6. Beams: steps 2.1-2.9 once per tick with the merged instance, then step 4 with the tick as the only direct instance.
   Delayed children: steps 2.1-2.9 and 4 in their own proc event.

The draws listed with mechanic ids are the only random draws of this document; `08` fixes the keying `(seed, run,
attack, event index, mechanic id)` (U-6), with the instance anchor of `08` E-8.0. Draw order within one instance:
"crit_roll", "crit_vig", "sc_count", "sc_type" (one per proc), "cedo_type", "scourge", "aug_type" (one per proc),
"aug_ele", "ib", "welt", "hm", "st", "fb" ("aug_type" and "aug_ele" added 2026-11-24 for E-2.20, "scourge" and "fb" on
2026-12-30; their hashes belong in `08` TV-08-02); then per proc
event "enc" (one draw per instance tried, keyed by that instance's anchor, until one succeeds) and "enc_type" (one
draw, keyed by the anchor of the instance that succeeded, which receives the proc); then per instance "deb",
"deb_type", "deb_comp".

### 4.9 Summary of what the EV evaluator uses

| Quantity | EV form | Where |
|---|---|---|
| pellets per shot | `MS`; `E[n_pel²] = MS² + f(1 − f)` | E-2.2 |
| beam merged count | `E[b] = MS`, `E[b²] = MS² + f(1 − f)` (× h_t and × h_t² when several beams of the attack lie on the target; h_t = 1 by default) | E-2.3 |
| pellets with donor stats | own pellets `MS − E[n_gen]`, donor pellets `E[n_gen] = max(0, MS − n_in)`, each group with its own E[c], SC and base damage | E-2.2a |
| child instances per shot | `06` E-6.24 (launcher: `E[p] = MS`; hitscan parent: 1; × K_c) | E-2.1 |
| crit factor | `E[c] = c_0 + E[k]·(h·CDM − 1)`, averaged over n_PUN and n_COL | E-2.8, E-2.9 |
| crit-only proc mass | `C1 = E[c] − P(k = 0)·c_0` | E-2.8 |
| multiplier g(k) that depends on the tier (Phenmor and Laetum "Devouring Attrition", Felarx "Devastating Attrition"; E-2.19) | `E[c·g(k)] = Σ_k P(k)·c_k·g(k)`; for g that differs only at k = 0: `P(k = 0)·c_0·g(0) + C1·g_crit` | E-2.19 |
| status chance | `E[SC] = SC_w·E[M_sc,t]` (linear in n_TAU) | E-2.11 |
| procs of s per instance | `SC_r·w_s + φ_s + ...` | E-2.18 |
| any proc of s per instance | `1 − Γ(1 − w_s)` (rolled) and the all-source form of E-2.18 | E-2.12, E-2.18 |
| DoT mass of rolled procs | non-beam `E[c]·SC_r·w_s`; beam `E[c]·SC·w_s·E[b²]` | E-2.3, CD-10 |
| DoT mass of forced procs | non-beam `E[c]·φ_s`; beam `E[c]·φ_s·E[b]` | E-2.14 |
| DoT mass of HM/IB/ST/Flashing Bleed Slash | non-beam: E-2.16 crit-weighted forms; beam: `Σ_b P(b)·b·X(b)` with X(b) the crit-weighted form at SC_tick = b·SC_r (π_IB depends on b) | E-2.16 |
| Encumber per proc event | `P_enc,e`; attribution `e_s,i` | E-2.17, E-2.18 |
| ragdoll state | every proc quantity of the event at RAG = 0 and RAG = 1, mixed with ρ_RAG,e (`08`) | E-2.13a |
| random-type or chance forced proc of a `04` effect | every proc quantity of the instance per outcome of the draw, averaged | E-2.20 |
| crit-disabled part or object target | `E[c] = c_0`, `C1 = 0`, `P(k ≥ 1) = 0`; object or `status_ok = false`: no procs | E-2.6, E-2.13 |

```text
E-2.19  Tier-dependent multipliers (EV)
  For a weapon-side factor g(k) that depends on the instance's tier (Phenmor / Laetum Devouring Attrition and
  Felarx Devastating Attrition, normal and Incarnon form: "50% chance to deal +2000% damage on non-critical hits":
  g(0) = 1 + 0.5·20 = 11 in EV, g(k ≥ 1) = 1; multiplicative with base damage bonuses, W:Felarx; value `04`)
  E[c·g(k)] = Σ_k P(k)·c_k·g(k) = P(k = 0)·c_0·g(0) + C1·g_crit      when g(k) = g_crit for every k ≥ 1
  (the factor multiplies the crit factor, so E[c]·E[g] is wrong; TV-02-19)
```

Nonlinear functions of a target-state variable (Γ of an SC that depends on n_TAU, E[k] of a CC that depends on n_PUN,
the Prelude step of CDM) are averaged over that variable's distribution (CD-13). The steady-state Tau stack mean
depends on the Tau proc rate, which depends on E[SC]: `08` solves this fixed point by iteration (monotone in μ_TAU;
Decision).

### 4.10 Hand-authored attack data

Several rules of this document need per-attack facts that no data module encodes. Owner of the files: `docs/data`
(pipeline.md §5.3, §6.1); they live with the other attack overrides in `data/curated/overrides/attacks/<weapon-slug>.toml`.
This document fixes what the records must express; the exact schema is `docs/data`'s. Proposed record:

```text
[[attack]]
key            = weapon slug + data AttackName          (e.g. "fulmin" + "Semi-Auto Mode")
headshot_1x    = bool        E-2.10; OR-joined with data ExtraHeadshotDmg = −2; the import behind field BP-05 = `one_x`
one_x_variant  = standard | heads_only | no_conditions
                             E-2.10, only with headshot_1x: heads_only keeps P_p and ΣWP on non-head weak points
                             (Sporelacer); no_conditions also drops ΣHS and sets hs_i = 0 (Coda Bassocyst alt-fire)
hs_unique      = factor      M_hsu (Cernos Prime 1.5); otherwise a positive ExtraHeadshotDmg is a ΣHS entry (OQ-221)
speargun_throw = bool        E-2.1 (MS = 1)
no_multishot   = bool        E-2.1 (MS = 1; the data's `Multishot` is not a pellet count)
no_target_crit = bool        E-2.4, E-2.5: rad_i' = 0, no `punc_cc` and no `cold_cd` on a non-radial attack
no_talons      = bool        E-2.16: Seeking Talons never rolls
status_dur_flat = seconds    03 E-3.1: added to the base duration of every status the attack applies, before SD
radial_parent_part = bool    E-2.8, E-2.10: a radial child evaluated on its parent instance's part record (P, h,
                             tier_add, crit_disabled, status_ok), otherwise radial (06 §9.6, OQ-625); allowed only on a
                             child whose parent is a direct attack (data-build check)
torso_only     = bool        E-2.10: T-03 is ignored; every direct instance of the attack hits the body part
[[attack.forced]]            E-2.14 conditional or corrected forced procs
condition      = { kind, value }   kind ∈ always, distance_max (m, T-27), direct_hit (non-radial instance),
                                   full_charge (06 charge state), last_shot (06 last-shot flag, "upon depleting mag"),
                                   zoom (aiming, T-38; T-02 class b)
procs          = [ { type = StatusType, count = n } ]
replaces_data  = bool        the data's unconditional ForcedProcs entry of the same type is removed
rule           = optional special rule id ("cedo", "evensong", "microwave")
```

Rows the research identified: the 1×-headshot hand list of section 4.5 mapped to attacks (for example "Dread Incarnon
Genesis" → the Dread Incarnon-form attacks, "Lizzie's Primary Fire and Waves" → two attacks); speargun throw attacks
("Spear Throw", "Spear Throw Impact"); `no_multishot`, `no_target_crit` and `no_talons` on Coda Bassocyst "Alt-Fire"
(`W:Coda_Bassocyst`; its headshot rule is `one_x_variant = no_conditions`); `radial_parent_part` on Zymos "Headshot
Explosion" (`06` §9.6; not on its spore children, nor on Vectis "Incarnon Form Headshot AoE"); `torso_only` on every
attack of Regulators and Regulators Prime, Mesa's Peacemaker (`M:Weapons` secondary L6972, L7017; "Peacemaker targets
the enemy's torso", `W:Peacemaker` L84; `06` §7.5 names this document as the owner of the rule); conditional forced
procs of the `W:Internal_Bleeding`, `W:Hemorrhage` and `W:Magnetic_Welt` tips (distance, direct hit, full charge, last
shot, alt-fire explosion; section 4.7.2); the forced Impact proc of the Lex, Latron and Latron Wraith Incarnon forms
(section 4.7.2; `always`); Evensong 7 Puncture (the data lists 2); `status_dur_flat` 9 on "Radial Attack" of Bubonico
and Coda Bubonico (`03` §5); Cedo alt-fire explosion (rule `cedo`); Nukor and Kuva Nukor Microwave (rule `microwave`,
OQ-215). Weapon traits that change a bucket (AX-52 ΣCC_HS 4.0 while aiming, Synapse ΣHS 0.2) are effects in `04`'s
catalogue, not attack flags. The values of the behaviour fields (section 2), the donor records of E-2.2a among them,
are `10`'s records, not attack flags either. A data-build check MUST list every hand-list entry that maps to no
attack.

---

## 5. Worked example

Arithmetic checked with `python3` (numpy float32 for E-2.5). Weapon as in 00 §3.8: Braton Prime "Normal Attack"
(CC0 0.12, CDM0 2.0, SC0 0.26, MS0 1, composition q = IMP 2/32, PUN 11/32, SLA 19/32, COR 58/32), Point Strike
(ΣCC_rel 1.5), Vital Sense (ΣCD_rel 1.2), Split Chamber (ΣMS 0.9), Primary Acuity (ΣWP 3.5, ΣCC_WP 3.5, ms_lock), target
Grineer Lancer (head P = 3, head-crit h = 2), no Puncture, Cold or Tau stacks, T-03 `head` vs `body`.

| Step | Body hit | Head hit |
|---|---|---|
| MS (E-2.1) | Acuity lock: MS = MS0 = 1 (Split Chamber ignored) | same |
| CC (E-2.4) | 0.12 × (1 + 1.5) = 0.30 | 0.12 × (1 + 1.5 + 3.5) = 0.72 |
| CDM (E-2.5) | code 256, Q = 2.000488519668579, CDM = 4.401074743270875 | same |
| h | 1 | 2 |
| Part (E-2.10) | 1 | 3 + 1.5 × 3.5 = 8.25 |
| E[c] (E-2.8) | 1 + 0.30 × 3.401074743 = 2.020322423 | 1 + 0.72 × 7.802149487 = 6.617547630 |
| Part × E[c] per pellet | 2.020322423 | 54.594767950 |
| SC, E[procs] | 0.26; COR 0.167556, SLA 0.054889, PUN 0.031778, IMP 0.005778 | same |

Without Acuity the body shot would have MS 1.9 and `1.9 × 2.020322423 = 3.838612604` per shot; the head shot with Acuity
gives 54.59 per shot, a factor 14.2.

---

## 6. Edge cases

Each item: rule, then source. "→ nn" means the rule is owned by document nn and is listed here only because the
research put it near this topic.

Multishot

- **EC-02-01** Fractional multishot fires one extra pellet with probability `frac(MS)`; expected pellets = MS exactly.
  `W:Multishot` §Calculating Multishot; `F:core` §7.
- **EC-02-02** Multishot never below 1 after a riven curse (D-019), also for innate-multishot weapons (MS0 2 with
  ΣMS −0.6 gives 1, not 0.8). `W:Multishot` L197.
- **EC-02-03** Acuity mods set MS to base, ignoring every bonus and penalty (riven curse, MS0+); since U44 only Primary
  and Pistol Acuity. `W:Multishot` §Locking Multishot (U38); `W:Primary_Acuity` §Notes.
- **EC-02-04** Beams: one merged instance per tick, damage and SC summed over the b beams, one crit roll with one
  beam's CC, forced procs (incl. Hunter Munitions, Internal Bleeding, Seeking Talons) once per tick, DoT scales twice
  with multishot (EV uses E[b²]); also innate-multishot beams (Quanta). E-2.3; `W:Multishot` §Continuous Weapons.
- **EC-02-05** Spherical AoE of beams is not multiplied by multishot: it is a child attack (E-2.1). `W:Multishot`. Only
  Gaze (Primary) has such a child in the data. The blasts of Ignis, Ignis Wraith, Glaxion Vandal and Embolist are not
  modelled (no data attack); the children of Catabolyst and Cortege belong to their grenades. Whether beam and blast
  both hit one target is UNVERIFIED (OQ-237, IGT-76). CO on a blast: `04` §2.5, D4a.
- **EC-02-06** Child attacks never draw multishot: hitscan explosions (Opticor, Opticor Vandal, Trumna, Ferrox, Tenet
  Ferrox, Ambassador alt, Braton and Burston Incarnon radial) give one explosion per shot, launcher projectiles one per
  projectile (Tonkor with Split Chamber: 1.9 explosions per shot, not 3.61; UNVERIFIED that each explodes). E-2.1;
  `F:weapon` §10.1; instance counts `06` E-6.24.
- **EC-02-07** Speargun throw: multishot has no effect. `W:Multishot` §Spearguns.
- **EC-02-08** Kohm, Kuva Kohm, Kohmak, Twin Kohmak: per-pellet SC is the first-shot SC divided by the spool pellet
  count `kohm_pellets` n_k (data already divided for the fully spooled attack). `W:Kohm` line 30; `F:weapon` §6; spool
  steps → 06.
- **EC-02-09** Strun Incarnon "Blazing Barrel": +0.05 base multishot per stack, 5 stacks, lost on reload (MS0+).
  `W:Strun_Incarnon_Genesis`.
- **EC-02-10** Rules on "multishot-generated" pellets (E-2.2a). The perks of Braton Incarnon Evolution II and Torid
  Plentiful Mayhem act on the pellets j ≥ 1. Tenet Detron "Normal Attack" and Latron Prime's Incarnon form have a
  `donor` record instead: pellets above the innate count (j ≥ 10 and j ≥ 1) use the plain Detron's and the plain
  Latron's stats; no pellet has a weaker CO factor. `F:core` §3.1; `F:mods` §9; `W:Tenet_Detron`; `W:Latron_Prime`.
  Torid Plentiful Mayhem in Incarnon form "all multishot bonuses are increased by 60 %": ΣMS' = 1.6·ΣMS (E-2.1,
  Decision, OQ-230). Torid Final Fusillade: +3 MS0+ on the last shot of a magazine (E-2.1, Decision, OQ-230).
  `W:Torid_Incarnon_Genesis` L51-67.
- **EC-02-11** Spread and accuracy have no data: by default every pellet hits the single target. The user toggle T-41
  (pellet hit fraction, 00 §6.1; application `06`, `08`) removes the instances that miss; this document's rules apply
  to the instances that hit (E-2.2). `W:Multishot` §Mechanics.
- **EC-02-12** Every pellet rolls crit and status independently, also pellets of one shot. CD-03; `W:Multishot`.

Crit chance

- **EC-02-13** Relative bonuses multiply base CC; absolute bonuses are added after; negative absolute entries (Laetum
  −10 points) are allowed; CC ≤ 0 means no crit. `W:Critical_Hit`; `W:Calculating_Bonuses` overview (`F:core` §8).
- **EC-02-14** Smeeta Charm sets CC to 2.0 if lower; higher CC is unaffected; with Vigilante red crits are possible.
  Exception: bodyshots under King's Gambit (EC-02-78).
  `W:Charm` lines 34, 92-93, 105-106 (patch note fixing Charm lowering higher CC). `W:Universal_Weapon_Bonuses` "+200 %"
  loses (`F:buffs` Q5).
- **EC-02-15** Covenant: flat after mods; ×4 on weak-point hits; caps 0.5 body and 2.0 weak point; Sonar spots count as
  weak points. `W:Covenant` lines 17-20; `W:Enemy_Body_Parts` U44 (Covenant converted to weak points).
- **EC-02-16** Piercing Navigator: +0.5 per hit up to +2.5, **absolute after mods** since U40 ("Critical Chance is now
  additive"; Boltor `10 % × (1 + 150 %) + 250 %`), not affected by Strength. `W:Piercing_Navigator` §Notes and U40;
  `W:Critical_Hit` absolute list (revision 2026-09-02 "changed piercing navigator from percent to flat").
  `W:Calculating_Bonuses` §Exceptions ("applied before other bonuses") is outdated; 00 §2.4 lists it in `sum_cc_abs`
  (OQ-201 closed).
- **EC-02-17** Lanka zoom crit chance is flat after mods (+0.20 / 0.30 / 0.50) and applies if scoped when the shot hits;
  other sniper zoom bonuses are relative. `W:Lanka` lines 43-44; `F:weapon` §5.4.
- **EC-02-18** Weak-point crit chance (Acuity, Worthy Comradery, Cascadia Accuracy, riven) applies only on weak-point
  hits (head, non-head weak point, weak spot), never on radial instances (exception: BP-05 = `can_headshot`, E-2.10);
  additive with Point Strike. Headshot-only crit chance (AX-52 aimed headshots) applies only on headshot parts, never on
  non-head weak points, radial instances or body hits, also under T-02 `all_max`. Slide-only crit chance (Maiming
  Strike) applies only to `slide` instances. `W:Primary_Acuity`; `W:Enemy_Body_Parts`; `W:AX-52`; D-023, D-209.
- **EC-02-19** Puncture crit chance: absolute, from the stacks before the instance, not on radial instances or
  abilities; 6 stacks (+0.30) are possible while the weapon carries Piercing Caliber, Breach Loader, Bore or Auger
  Strike, and Evensong's 7 stacks give +0.35 (value and cap → 03; that the sixth stack is worth another 0.05 is stated
  nowhere: UNVERIFIED, IGT-32). `F:status` §4.2; `W:Evensong` line 17.
- **EC-02-20** Combo hooks: Blood Rush `0.4·(M − 1)`, Gladiator `0.1·pieces·(M − 1)`, Weeping Wounds `0.4·(M − 1)` in the
  relative buckets (additive since U26); True Steel family and melee riven CC doubled on heavies; pre- or post-
  consumption combo on heavies → 07; glaive airborne-throw explosions miss the heavy ×2 while Volatile explosions
  always get it (bugs, → 07). `F:addmul` §2; `F:melee` §4.1, §5, §11.
- **EC-02-21** Incarnon base additions ("Increase Base Critical Chance / Status Chance / Critical Damage Multiplier by
  +X") enter before mods; the CDM one before quantization; a status bonus is one total per perk and weapon variant,
  divided by the base pellets of the attack (E-2.11a, field BP-29; Vasto Prime's form with "Survivor's Edge" 6.67 % +
  10 % / 6 = 8.3 % per pellet, Kunai's form 16 % + 6 % = 22 %); some apply to one form only (perk table → 09/04). "Increase
  ... by +X" without the word "Base" is a base bonus too (section 4.2). `F:weapon` §13; `W:Critical_Hit` §Quantization;
  `W:Vasto_Incarnon_Genesis`; `W:Kunai_Incarnon_Genesis`.
- **EC-02-22** Prelude of Might is two perks with per-weapon data: Braton Incarnon θ_P 0.50, X 3.4 / 3.3 / 3.0 / 3.0 by
  variant; Furis Incarnon θ_P 0.40, X 3.0. The condition is strict (`CC < θ_P`) and uses the final CC of the instance,
  incl. Puncture, Covenant, Galvanized Scope and Acuity. A Furis Incarnon hit at CC 0.45 gets no Prelude bonus.
  `W:Braton_Incarnon_Genesis` L117-126; `Furis_Incarnon_Genesis.wiki` L98-102.
- **EC-02-23** Secondary Enervate: +0.10 absolute per hit (bucket sourced, `W:Secondary_Enervate` §Notes "Critical
  chance is an absolute bonus"; `04` §5.4, E-4.21), reset after 6 big crits (k ≥ 2). Hit counting for
  `04`'s stack model: hitscan attacks that hit several enemies at once (multishot, punch-through) count as one hit;
  projectile and non-chained beam attacks count as several; AoE attacks always count as one; Blast proc expiry counts,
  Blast detonation does not; delayed explosions that overlap count once; max 30 triggers per second (stack model → 04;
  P(k ≥ 2) from E-2.7). `W:Secondary_Enervate` §Notes.
- **EC-02-24** Kitgun and zaw: CC0, CDM0, SC0 are the assembled values (chamber or strike plus loader or link offsets;
  `06`, `07`); the assembled CDM0 is quantized as a whole (Decision). `F:weapon` §11.

Crit multiplier

- **EC-02-25** Base CDM is quantized on a 32/4095 grid in f32 before mods (2.0 → 2.000488519668579; 2.3 → 2.297435999;
  values above 32 clamp to 32); incremental base additions are quantized together with the base, summed in f32 in
  catalogue order. E-2.5; `W:Critical_Hit` §Quantization. One-ulp order ambiguity (codes of 1.5, 1.6, 1.9, 3.0, 3.4):
  section 4.3, TV-02-01.
- **EC-02-26** Cold crit damage is absolute, before tiers, not on radial instances; Frozen gives +1.0; 4-stack cap on
  bosses and overguarded units (values → 03). `F:status` §4.5; `W:Critical_Hit` absolute list.
- **EC-02-27** Arcane Crepuscular (+3.0 while invisible, not on Gyre abilities) and Tenacious Bond (+1.2 when the
  companion's CC ≥ 50 %) are absolute: their relative gain falls as CDM rises. `F:buffs` §8, §11 item 34.
- **EC-02-28** Buffing fields: Electric Shield, Energy Shell, Assimilate double crit damage multiplicatively and do not
  stack across shields; Mandonel ×1.5 per field; Mutalist Quanta and Simulor +0.25 additive; a projectile takes one
  field source only; melee swings get nothing. `W:Electric_Shield`; `W:Buffing_Fields`; `F:buffs` §1.12, §11 items 13-14.
- **EC-02-29** Melee Doughty: `round1(Puncture share × modded SC % × 0.1)`, cap +50 after rounding, only for the
  Puncture-bearing part of an attack (U38.6); evaluated per attack with that attack's share and weapon-side SC for the
  hit (Weeping Wounds at the current combo, heavy-only terms on heavies), without target-side Tau (Decision, OQ-209);
  negative types count as 0 in the share, and the bonus is 0 when Puncture became Marrow (UNVERIFIED, OQ-209).
  E-2.5a; `W:Melee_Doughty`.
- **EC-02-30** Spiteful Defilement +1.0 crit damage with fewer than 3 distinct statuses is a flat bonus after
  percentage modifiers (ΣCD_abs, as 00 D-067; condition → 04). `W:Phenmor` L133-139.
- **EC-02-31** A crit can lower damage when `h·CDM < 1`: a part with h < 1 (Ropalolyst head 0.2: c_1 = 0.880 at
  CDM 4.401) or data with CDM0 < 1. No clamp is applied. CDM0 1.0 is not such a case: it quantizes to Q = 1.000244.
  `W:Enemy_Body_Parts` §Critical Headshots; TV-02-05.

Crit tiers

- **EC-02-32** Tiers are unbounded; colours and "!" marks are display only (U21, U34); the overflow of numbers past
  ~255× is a display bug. `W:Critical_Hit` §Critical Tiers, §Bugs, §Patch History.
- **EC-02-33** Vigilante: +1 tier with 5 % per set piece (max 30 %), primaries only, crits only. `W:Vigilante_Set`;
  `W:Critical_Hit` §Critical Tiers.
- **EC-02-34** Critical Promotion parts (Rogue Culverin canisters, Scaldra backpacks, Techrot parts marked ¹, `Multis`
  "+1 Crit Tier"): +1 tier, a non-crit becomes tier 1; order with Vigilante UNVERIFIED (OQ-205).
  `W:Enemy_Body_Parts` §Critical Promotion.

Body part

- **EC-02-35** Head multiplier 3× since U32 for Grineer, Corpus, Infested, Sentient, Anarchs, Narmer, Corrupted;
  Murmur and Techrot about 1.5×; older pages saying 2× are outdated. `W:Enemy_Body_Parts` §Weak Point Hits, U32;
  `F:core` edge case 25. Data → 05.
- **EC-02-36** Weak-point damage bonuses count 1.5× on head weak points and 1.0× on non-head weak points (MOA rears
  except Anti, Disc, Fusion; Bursa rear panels; Severed Warden arms; Lumbering Fragment; Scaldra Harbinger balloon;
  Amalgam Heqet backpack; U44). `W:Primary_Acuity`; `W:Enemy_Body_Parts` footnote 2.
- **EC-02-37** Headshot-only effects (ΣHS) do not apply on non-head weak points. `W:Enemy_Body_Parts` ("Effects that
  specify headshots do not apply against non-headshot weak points").
- **EC-02-38** Head-crit only on parts with the head-crit flag: none on Corpus humanoids and ground units (even without
  helmets), most Murmur, much of Techrot, MOA "fanny pack"; Jordas Golem engines 1× but head-crit; Juggernaut maw and
  belly 10× with crit factor 4 (bodyshot locations); Ropalolyst head 0.2. `W:Critical_Hit` §Critical Headshots;
  `W:Enemy_Body_Parts`. Data → 05; h is the part's data value (00 §2.4 `headcrit`; OQ-203 closed).
- **EC-02-39** Sonar (U44) and Detect Vulnerability: spots are weak points (Acuity, Covenant, Worthy Comradery,
  Incarnon charge) with the part's original multiplier and headshot flag; multiplicative with the part multiplier and
  with each other; several Sonar nodes on one part multiply; a spot never changes h: it grants no head-crit to a part
  without it, and a head-crit head under a spot keeps h = 2 (Decision, UNVERIFIED, OQ-227; `W:Sonar` "Critical hits on
  Sonar spots will not become headcrits"); no natural head multiplier on other parts; a torso spot raises AoE damage
  aimed at the centre; spot location and node count come from T-32 (00 §6.1); DoTs inherit the multiplier of a Sonar spot
  (00 E-13, D-095), not that of Detect Vulnerability (`03` OQ-312); extra hits get Sonar again per `W:Sonar`
  vs forced 1× per `W:Extra_Hit` (→ 04 OQ-412, `F:buffs` Q3). `W:Sonar` info; `W:Enemy_Body_Parts` §Notes.
- **EC-02-40** Radial damage: the body part's P and h (1 and 1 for most enemies; Eidolon body 2× with 2× crit damage,
  `W:Eidolon_Teralyst` L77 via `05` §4.3), a torso weak spot, the Meticulous Aim bodyshot penalty (OQ-228),
  no headshot or weak-point conditions, no weak-point or headshot crit chance, no Puncture crit chance, no Cold crit
  damage, CO per the attack's `04` behaviour (00 E-11; `04` §2.5 catalogue and D2-D5b: slams, standalone AoE and
  radial children of projectile parents none, a hitscan explosion `adding` on the directly hit target, beam AoE
  `adding`, embedded clouds per their catalogue rows); the projectile itself can headshot. Two exceptions. A radial
  attack with field BP-05 = `can_headshot` is evaluated on the T-03 part like a direct hit; the only record is the area
  damage of Ignis Wraith (`known_bug`), which has no data attack yet. And the Zymos "Headshot Explosion"
  (`radial_parent_part`) takes P and h of its parent's head part (3 and 2 on a Grineer head) and is radial otherwise
  (no ΣWP, ΣHS or weak-point and headshot crit chance; Decision, UNVERIFIED, `06` OQ-625).
  `W:Enemy_Body_Parts` §Notes; `W:Area_of_Effect` U32; `F:status` §4.2, §4.5; `W:Zymos` L34.
- **EC-02-41** 1×-headshot attacks (list in 4.5; field BP-05 = `one_x`; plain Ignis is one, Ignis Wraith is not): P = 1
  and ΣWP ignored on weak points (incl. non-head weak points and weak spots: 1 on a non-head weak point, s_son on a
  Sonar limb), ΣHS still applies (every member, Decision, OQ-211), no head-crit even when ΣHS raises the multiplier;
  Deadhead makes them 1.3×. Sporelacer keeps P and ΣWP on non-head weak points; Coda Bassocyst's alt-fire takes no ΣHS
  either (section 4.5). `W:Enemy_Body_Parts` §Weapons and Sources With 1x Headshot Multiplier; `W:Critical_Hit`;
  `W:Primary_Deadhead` line 40.
- **EC-02-42** `ExtraHeadshotDmg`, read per attack: −2 marks a 1×-headshot attack (in the cached data: Alternox and
  Alternox Prime, Arca Plasmor, Tenet Arca Plasmor, Catchmoon (Primary) and Catchmoon (Secondary) normal attacks, Fulmin
  and Fulmin Prime "Semi-Auto Mode", Nataruk "Perfect Shot"); +0.2 (Synapse, Coda Synapse) and +0.5 (Kuva Chakkhurr)
  enter ΣHS; +0.5 on the two Cernos Prime attacks (uncharged and charged shot) is the unique multiplicative M_hsu. Sirocco, Afentis, Amprex and
  Telos Boltor carry no such field. `M:Weapons`; `W:Enemy_Body_Parts` weapon tables; `DS:wiki` (14 entries); semantics by
  `W:Primary_Deadhead` §Notes (OQ-221, closed).
- **EC-02-43** Meticulous Aim: −45 % on every non-headshot hit (incl. MOA backpacks and radial instances,
  OQ-228), +105 % headshot multiplier additive with zoom and Target Acquired; applied twice to Slash, Heat, Toxin and
  Blast procs, and to Electricity and Gas unless they come from a headshot (`03` §9.4). `W:Meticulous_Aim` §Notes.
- **EC-02-44** Electricity and Gas procs have their own 1× headshot multiplier, and headshot bonuses count twice on them
  (00 OQ-025, decided; the rule is `03` §9.3). `W:Enemy_Body_Parts` §Weapons and Sources With 1x Headshot Multiplier;
  `W:Primary_Deadhead` §Tips.
- **EC-02-45** Extra hits other than Xata's Whisper use a forced 1× weak-point multiplier (→ 04, E-14). `W:Extra_Hit`.
- **EC-02-46** `W:Damage/Calculation` §Weak Point Hit (`AvgShot × (WP mult + WP bonus)`) and §DoT
  (`WP mult × (1 + WP bonus)`) contradict `W:Enemy_Body_Parts`; the engine follows `W:Enemy_Body_Parts` (per-mechanic,
  newer, worked examples). `F:core` open 6.
- **EC-02-47** Body parts below 1 (armor plates 0.5×, Deimos Charger carapace 0.05×) and 0× bodies (Jordas Golem,
  Lephantis, Condrix) are ordinary P values; Acuity on a Sonar-highlighted 0.05× part gives `5 × (0.05 + 3.5)`.
  `W:Enemy_Body_Parts` tables; `W:Primary_Acuity` §Tips.

Status chance

- **EC-02-48** SC is per pellet since U27.2 (the old shotgun formula `1 − (1 − SC)^(1/n)` is obsolete).
  `W:Status_Effect` §Trivia, §Multishot.
- **EC-02-49** Tau: `SC × (1 + 0.1·n)`, max ×2 at 10 stacks (cap → 03), multiplicative; applies to merged beam SC;
  does not add forced procs; an instance's own Tau proc does not raise its own SC. `W:Damage/Tau_Damage`; CD-04.
- **EC-02-50** Field status multiplier (Mandonel ×2) multiplies SC. Some status chances are fixed: the field of Furax's
  Incarnon form keeps 50 % ("not affected by the Absolute Dominion evolution or mods": flag `sc_locked`, E-2.11), and
  Sagek Prime's passive sets SC to 5.00 for the next shot (→ 04 §5.12). `W:Buffing_Fields`; `W:Furax_Incarnon_Genesis`;
  `W:Sagek_Prime`.
- **EC-02-51** Negative SC (kitgun loader offsets) rolls as 0. `DS:wiki` (Splat loader StatusChance −0.08).
- **EC-02-52** Heavy-only and Tennokai-only status bonuses (Empowered Blades, Condition's Perfection) apply only to those
  hits (flags → 07). `F:buffs` §4; `F:melee` §4.2.
- **EC-02-53** Melee stance `StatusMultiplier` (6 uses in `Module:Stances/data`: 1.25, 1.5, 2) multiplies the modded
  status chance of that hit, but not Proton Snap's flat bonus: M_sc,st of E-2.11. `W:Proton_Snap` §Notes (rev 2804218);
  `W:Tranquil_Cleave`, `W:Blind_Justice`, `W:Decisive_Judgement` §Notes. The values, also those that only a stance page
  has, → `07` §4.1 (OQ-714). TV-02-07.

Procs

- **EC-02-54** SC above 1: `floor(SC)` guaranteed procs plus one with `frac(SC)`; types drawn independently, duplicates
  possible. `W:Status_Effect` §Status Chance; OQ-003.
- **EC-02-55** Weights from the modded composition after element combination and the Tau step; combined elements remove
  their components' procs, and Bind, Marrow and Rend remove the physical status they absorb; a negative type has weight
  0; resistances and armor do not change weights; physical 4× weighting ended in U27.2. E-2.13.
- **EC-02-56** Status immunity removes the type and renormalizes; forced procs of an immune type are dropped; "all"
  immunity gives no statuses at all. `W:Status_Effect` §Status Immunity Interactions, §Status Immune Enemies.
- **EC-02-57** Ragdolled target: no Impact status is inflicted, rolled, forced or from Encumber (no renormalization);
  Internal Bleeding and Hemorrhage still trigger, Magnetic Welt too by Decision. `W:Damage/Impact_Damage` lines 25-26.
  State RAG from `03` E-3.13 (forced Ragdoll or Lifted-on-Lifted, 3 s, read before the shot; owner `03` per 00 §7.2,
  duration `03` OQ-326); EV mixes each proc event over RAG with `08`'s ρ_RAG, per layer view (E-2.13a).
- **EC-02-58** Damage types without a status (True, Finisher, Cinematic) are not in the weights (Decision, OQ-206).
- **EC-02-59** Forced procs are independent of SC, coexist with rolled procs, count per pellet and per beam tick, are
  not multiplied by Tau; crowd-control-only names carry no StatusType. `W:Status_Effect` §Forced Procs, §Average Procs;
  `W:Damage/Tau_Damage` line 17.
- **EC-02-60** Conditional weapon-trait forced procs (distance, direct hit, full charge) need a hand-authored condition
  table; the wiki data lists them unconditionally. `W:Internal_Bleeding` tips list.
- **EC-02-61** Evensong: 7 forced Puncture per direct hit and per explosion (5 on 4-capped enemies). `W:Evensong`.
- **EC-02-62** Cedo explosion: 2 forced procs, first weighted over modded elements and innate Blast, second uniform
  over the four primaries; SC cannot add more. `W:Cedo` (D-202).
- **EC-02-63** Nukor and Kuva Nukor apply Microwave (counts for CO, → 03); no data field (OQ-215). `W:Microwave`.
- **EC-02-64** Conductive Sphere: +1 forced Electricity proc per field (→ 04). `W:Buffing_Fields`.
- **EC-02-65** Hunter Munitions: 30 % per critical instance on primary weapons (Artemis Bow since U33), independent of
  SC and weights, tier-independent (OQ-018), direct and radial instances each roll, once per beam tick. E-2.16.
- **EC-02-66** Internal Bleeding and Hemorrhage: 35 % per instance with ≥ 1 Impact status, doubled when the modded fire
  rate (`06` `fire_rate`, incl. the bow ×2 weighting; a child uses its parent's) is strictly below 2.5 (fire-rate buffs
  count); bows use their data FireRate (Cinta 0.667 in the data vs 1.5 on the mod page; HM page labels "<= 2.5":
  OQ-226); at most once per instance. E-2.15.
- **EC-02-67** Magnetic Welt (shotguns, U38): same as Internal Bleeding with Magnetic. `W:Magnetic_Welt`.
- **EC-02-68** Hunter Munitions and Internal Bleeding draw independently but add at most one Slash together (54.5 % /
  79 % examples). `W:Hunter_Munitions`; `W:Internal_Bleeding`.
- **EC-02-69** Internal Bleeding, Hemorrhage and Magnetic Welt add nothing when the instance already carries a rolled
  or weapon-forced proc of their type; Hunter Munitions stacks with a rolled Slash (OQ-204, closed). E-2.15, E-2.16.
- **EC-02-70** Seeking Talons' forced Slash is suppressed by any Slash on the instance (rolled, HM, IB); its chance
  `0.75·Str` is capped at 1 (134 % Strength). `W:Seeking_Talons` L22-24.
- **EC-02-71** Secondary Encumber: at most one extra proc per proc event (an "instant": the pellets of a shot and their
  zero-delay explosions; a delayed explosion is its own event), uniform over 13 statuses, instances tried in order until
  one succeeds, forced procs can trigger it, no proc on a target where every status is immune, exalted weapons since
  U38.5. E-2.17; `W:Secondary_Encumber`; OQ-231.
- **EC-02-72** Archon Continuity (+1 Corrosive per instance with Toxin) and Archon Vitality (+1 Heat per instance with
  Heat) affect ability procs and exalted-weapon instances only. E-2.17a; `W:Archon_Continuity`; `W:Archon_Vitality`
  (D-204).
- **EC-02-73** Secondary Cryogenic and Primary Debilitate are proc-triggered arcanes: trigger probabilities from
  E-2.18, effects → 04 and 03; Debilitate fires once per instance (beam ticks therefore gain less) and adds one
  component of a combined status that is at ≥ 10 stacks and present on the instance (E-2.17b). `W:Primary_Debilitate`;
  `M:Arcane`.
- **EC-02-74** Melee Duplicate triggers on tier-1 crits only (→ 04; P(k = 1) from E-2.7). `F:melee` §7.
- **EC-02-75** Heavy attacks roll normal status besides their class forced procs (Bleed on Claws, Nikanas, Rapiers,
  Scythes ...). `F:melee` §4.1; `F:status` §4.3. Data → 07.
- **EC-02-76** Per-hit and live stack caps (status-capped enemies 4: Kuva Liches, Acolytes, Archons; other bosses Cold
  and Blast 4 only, `03` E-3.2; overguarded units 4 Cold) are applied by 03 to the proc list produced here (CD-07,
  D-053). Parts with `status_ok = false` (Juggernaut outside maw and belly: "status only through weak points") and
  `is_object` targets deliver no procs (E-2.13).
  `05` §4.3-§4.4, E-5.24; `F:enemy` §9; `W:Damage/Object` L1.
- **EC-02-77** Quick shots and partial charges are separate attacks with their own CC, CDM, SC (Lanka partial charge:
  reduced crit chance; bow quick shots share crit and status with charged shots since U25.7, Epitaph does not); data → 06.
  `F:weapon` §3.3.
- **EC-02-78** Attacks that cannot crit (Exalted Blade's slam radial) carry CC0 = 0 in data (→ 07). Sicarus Incarnon's
  "King's Gambit" gives "x0 Critical Chance on Bodyshots, +150% Critical Chance on Weakpoint Hits": M_cc = 0 on
  instances with wp_i = 0, +1.50 in ΣCC_WP otherwise. A hit on a crystal growth of Crystallize still has CC 3.00 (CC_set,
  E-2.4). The floor of Smeeta's Charm does not lift the 0 (Decision, UNVERIFIED, OQ-243). That a non-head weak point is
  no bodyshot here is a Decision (UNVERIFIED). `F:melee` §13; `W:Sicarus_Incarnon_Genesis`; `W:Crystallize`; TV-02-06.
- **EC-02-79** Weapon traits and arcanes of `04`'s catalogue that change crit or procs: Gotva Prime (after a status,
  15 % chance that the next hit's CC is set to 3.00), Sagek Prime (after a crit, 6 % chance that the next shot's SC is set
  to 5.00), Melee Afflictions (+6 stacks of every present status on knockdown, ragdoll or lift; `F:melee` §7) and
  Cascadia Empowered. The last deals `750·(1 + F)·V·(type modifier, armor)·Part(body centre)` per delivered proc of any
  status type, physical ones included, except the Void proc of Xata's Whisper; it does not trigger on the Cold spores of
  Dual Coda Torxica. It takes nothing from G_F, G, crit or falloff, and uses the part at the centre of the main body,
  not the part that was hit ("Not affected by damage, element, physical, Galvanized Shot stacks, Synth Charge, or
  critical mods and bonuses"; "Affected by faction mods and bonuses once"). That it is outside all of G is an inference.
  This document supplies the proc count; the entry is `04`'s (§5.4). `W:Gotva_Prime`; `W:Sagek_Prime`;
  `W:Cascadia_Empowered`.
- **EC-02-80** Cascadia Accuracy (+3.00 crit chance on weak-point hits for 4 s after a roll) is weak-point crit
  chance (ΣCC_WP), not weak-point damage; on a Grineer head with Braton Prime, Point Strike and Primary Acuity it gives
  CC 1.08 and leaves Part at 8.25 (TV-02-05). `M:Arcane` L985-999; `W:Worthy_Comradery` L31.
- **EC-02-81** Instances that roll nothing here: DoT ticks, Blast fuse hits, Magnetic break procs; extra hits reuse
  the parent's crit (section 1). `W:Seeking_Talons`; 00 E-13, E-14.
- **EC-02-82** Detect Vulnerability (Helios precept) is a weak spot like Sonar: ×2.75 at max rank, weak point for
  Acuity, multiplicative with Sonar when both mark the same part (E-2.10). `W:Detect_Vulnerability`.
- **EC-02-83** Special parts that are neither the first head nor the first non-head weak point (Juggernaut maw and
  belly, crit-promotion parts listed later) are selected with T-03 `part(<name>)` (00 §6.1; OQ-229 closed). `05` §4.3.
- **EC-02-84** Crit-disabled parts (`05` `crit_disabled`: Scaldra TI-92 turret, "downgrades all hits to non-crits") and
  object targets (`05` `is_object`: "do not register Critical Hit damage nor Status Effects") give k = 0 on every hit,
  also on Critical Promotion and with Vigilante; on-crit triggers (Hunter Munitions) do not fire (Decision, OQ-233).
  Object targets also carry no procs of any source. E-2.6, E-2.13; `W:Enemy_Body_Parts` L925, L939; `W:Damage/Object` L1.
- **EC-02-85** Parts with `wp_bonus_ok = false` (H-09 Efervon Tank (Techrot) growths and proboscis): weak-point damage
  bonuses ΣWP do not raise Part_A; the part still counts as a weak point for weak-point crit chance and "on weak point
  hits" effects (Decision for the crit chance, OQ-233). E-2.10; `W:Enemy_Body_Parts` L38, L940.
- **EC-02-86** The stance proc name "Finisher" (Caustacyst heavy attack, ranged part) is crowd-control-only: no status,
  no CO count. Section 4.7.2; `Stances_data.lua` L1666, L1673; `03` §4.2.
- **EC-02-87** Amanata Pressure and Higasa Serration add one proc of a random type (uniform over ENC13, `04`
  Decision), Prototype Shock Coils ELE procs with a chance of 0.20 per instance that scales with the status chance
  bonuses, and Melee Scourge 7 procs of random types with chance 0.15 per hit while the combo multiplier is below 6;
  the added proc is a forced proc for Internal Bleeding, Seeking Talons and Encumber; EV averages over the draw's
  outcome (E-2.20, OQ-234; TV-02-26). `M:Mods` L1746, L13114, L21199.
- **EC-02-88** Peacemaker (Regulators, Regulators Prime) always hits the torso: T-03 does not apply (`torso_only`,
  E-2.10, section 4.10). `W:Peacemaker` L84; `06` §7.5.
- **EC-02-89** A conditional stat line ("On …", "When …", "Headshots …", "for N s" ...) that `04` does not catalogue
  enters no bucket of this document; the default rules cover unconditional lines only (section 1; `04` §5.3).
- **EC-02-90** Non-body hitboxes (`05` `non_body`: Symbilyst shield, Aerolyst canisters, Ghoul Expired bombs, Efervon
  Tank growths) are neither bodyshots nor headshots: Part_B = 1 (no Meticulous Aim penalty, no ΣHS or M_hsu); crits
  apply with the part's h; no procs (`status_ok = false`); wp_i follows `is_weak_point` (Efervon growths: ΣCC_WP and
  on-weak-point effects, no ΣWP). With Meticulous Aim a Symbilyst body hit has Part 0.55, its shield Part 1 (TV-02-05;
  `05` TV-05-42: 140.25 vs 170 on health). E-2.10; `W:Enemy_Body_Parts` L37-38.
- **EC-02-91** Flashing Bleed (Magistar 50 %, Bo and Furax 40 %) rolls once per hit, and only on a hit with an Impact
  status and no Slash status of any source; a stance hit with a forced Slash never triggers it (E-2.15; TV-02-28). Bo and
  Furax by analogy (UNVERIFIED, OQ-241). `W:Magistar_Incarnon_Genesis` §Known Bugs.
- **EC-02-92** Boar's Incarnon form has up to three beams; one of them hits a lone target by default (field BP-15; E-2.3,
  OQ-236). `W:Boar_Incarnon_Genesis`.
- **EC-02-93** Coda Bassocyst "Alt-Fire" (the mite): one instance on the target, never 6 and never raised by ΣMS (E-2.1);
  no Puncture crit chance and no Cold crit damage (E-2.4, E-2.5); no Seeking Talons (E-2.16); no headshot bonus or
  condition (EC-02-41). Magnetic Welt does not trigger from its statuses either; the forced Magnetic proc of the attack
  already blocks it (E-2.15). Primary Debilitate works on it (E-2.17b). Which other buffs reach the mite: `04`.
  `W:Coda_Bassocyst` §Characteristics, §Known Bugs.

Explicitly out of scope (with reason):

- Multiple enemies hit by one attack each roll separately (single target, 00 §1.3).
- Hits on objects that are not the scenario target (a Nullifier bubble in front of the target, Tornado): single target
  (00 §1.3). An object target itself (`05` `is_object`) and non-body hitboxes of the target (Symbilyst shield,
  Aerolyst canisters, Ghoul Expired bombs, Efervon Tank growths: `05` part flags) are in scope (EC-02-84, EC-02-85,
  EC-02-90).
- Enemy critical hits (removed in U35.0.9), ability crits, Breach Surge sparks, Zenurik Temporal Shot (amp only),
  Hard Engage (companion melee): ability, enemy or companion damage (00 §1.3).

---

## 7. Inspiration differences

Decisions about the game that this document takes, each with its game source. The rows D-0xx are the overview's (00
§5.2) restated with the detail the engine needs; the D-2xx rows are this document's. The column on the inspiration is
history: the site is no standard, and agreeing or disagreeing with it proves nothing (register, ruling R-E). Rows that
only described the site were removed on 2026-12-30: D-017, D-018, D-206. A Toggle cell starts with "User" when the user
can choose another behaviour, and is "—" otherwise.

| ID | Topic | Inspiration behaviour | Game behaviour (source) | Engine (game profile) | Toggle; compat emulation |
|---|---|---|---|---|---|
| D-003 | Base CDM quantization | none: `(crit_mult + flat_critmult)·(1 + Σ)` (JS L8268-8329; `I:stat` §9.2) | 32/4095 grid in f32 before mods (`W:Critical_Hit` §Quantization) | E-2.5 | — |
| D-010 | Riven Weak Point Critical Chance | stored under `SMITE`, no effect (JS L14722-14725) | relative crit chance on weak-point hits (`F:addmul` §11) | ΣCC_WP | — |
| D-011 | Riven Weak Point Damage | mapped to `mult_for_head` (headshot-multiplier bucket) (JS L14728) | ΣWP (`F:addmul` §10-§11; the spliced trait works since 44.1.1) | ΣWP | — |
| D-012 | Custom "Weak Point Increase Damage" (p.v) | raw value added to the head part `3 + x` while Acuity is stored as 5.25 = 1.5 × 3.5 (JS L9070-9076) | ΣWP counts 1.5× on head weak points | ΣWP (head gains 1.5 × value) | — |
| D-013 | Head-crit | every headshot crit uses `2·CDM` (JS L8319-8328) | only head-crit parts (`W:Critical_Hit`, `W:Enemy_Body_Parts`) | h from part data | — |
| D-014 | Absolute crit damage placement | added after the tier and after the head multiplier, Doughty unrounded (JS L8314-8327, L10777) | before tiers, inside CDM ("final" or flat bonuses to the multiplier itself: `W:Arcane_Crepuscular`, `W:Critical_Hit`); Doughty rounded to 0.1 (`W:Melee_Doughty`) | E-2.5, E-2.5a | — |
| D-015 | Cold crit damage (02 placement, 03 values) | added to the crit value after tier and head multiplier, also on AoE (JS L10821-10825) | absolute in CDM before tiers; not on radial (`F:status` §4.5) | E-2.5 | — |
| D-016 | Hunter Munitions | needs a crit, then rolls `0.3 × min(CC, 1)` (JS L10761-10766): P = 0.3·CC² below CC 1 | 30 % per critical instance (`W:Hunter_Munitions` lines 2, 38) | E-2.16 | — |
| D-019 | Multishot floor | none (JS L8983-9006) | ≥ 1 (`W:Multishot` §Sources) | E-2.1 | — |
| D-020 | Proc type selection | 100 rounded slots (JS L12239-12246, L10020-10032) | exact proportional weights (`W:Status_Effect`) | E-2.13 | — |
| D-021 | Secondary Encumber | one per pellet, with half weight for Impact and Viral (JS L9980-10041, L12863-12876) | per "instant" at most one, shared by simultaneous hits incl. explosions; uniform over 13 statuses (`W:Secondary_Encumber`; sourced, as 00 D-021 now records) | E-2.17 (one proc per `08` proc event) | — |
| D-023 | Weak-point crit chance multiplicative | optional factor `(1 + WP CC)` (JS L8201-8210) | additive (`W:Primary_Acuity`, `W:Enemy_Body_Parts`) | one additive bucket (E-2.4); no toggle | — |
| D-024 | Proc weights on quantized types | weights from unquantized modded damage (JS L10063-10077) | not stated | `q_t` (Decision, OQ-004) | — |
| D-201 | Prelude of Might condition (`flat_critmult_below_cchance`) | compared with the tier input of a failed roll (JS L8278-8286, L8868-8876) | final CC of the hit strictly below the per-weapon threshold (`W:Braton_Incarnon_Genesis` L117-126: 50 %; `Furis_Incarnon_Genesis.wiki` L98-102: 40 %) | E-2.5 with the instance CC | — |
| D-202 | Cedo explosion forced procs | one uniform base element plus one uniformly random damage key of the attack (JS L12854-12863) | first proc weighted over modded elements and innate Blast, second uniform over HCET primaries (`W:Cedo` lines 42-46) | 4.7.2 | — |
| D-203 | Tau status-chance vulnerability state | only the same attack's own Tau procs (JS L9987-9996) | every Tau stack on the target (any source), capped per `03`, read before the instance (`W:Damage/Tau_Damage`, CD-04) | E-2.11 with the target state; field BP-26 decides whether the weapon's own stacks count (default on, flagged) | User (BP-26) |
| D-204 | Archon Continuity / Vitality | add one Corrosive per hit with Toxin, one extra Heat per hit with Heat, for every weapon (JS L10029-10030, L10042-10043) | ability procs and exalted weapons only (`W:Archon_Continuity`, `W:Archon_Vitality`) | only on exalted-weapon instances | — |
| D-205 | Impact-triggered procs vs an already rolled proc of the same type | IB/Hemorrhage/Welt add their proc regardless; Hunter Munitions is skipped when IB fired (JS L9853-9878, L10761) | IB/Hemorrhage/Welt: no extra proc alongside a weapon's own Slash/Magnetic; HM stacks with a rolled Slash; HM and IB give one Slash together (mod pages) | E-2.15, E-2.16 (OQ-204, closed) | User (T-44, `second_slash`) |
| D-207 | Coda Motovore: bonus while Slash is the largest physical type | applied to the first attack only (JS L9459, L10001) | "Gains a bonus effect ... based on the highest physical damage mod type: ... Slash: +100% Status Chance"; without mods Slash is slightly the largest and the base 30 % is shown as 60 % (`W:Coda_Motovore`) | ΣSC_rel +1.00 on each attack whose largest modded physical type is Slash (r_t of `01`); the bucket beside status mods is UNVERIFIED (OQ-242) | — |
| D-208 | Vigilante on non-primary weapons | any weapon class (JS L9829, L10682) | "Critical Hits from Primary Weapons" only (`W:Vigilante_Set`) | p_vig = 0 for non-primary attacks | — |
| D-209 | Weak-point crit chance on radial attacks | `crit_chance_weakp` and `headCritChance` added whenever the headshot option is on, also for AoE attacks (JS L8195-8210; no AoE test) | radial damage cannot trigger weak-point conditions (`W:Enemy_Body_Parts` §Notes, U32) | wp_i = 0 for radial instances (exception: field BP-05 = `can_headshot`) | — |
| D-210 | Headshot bonuses on attacks flagged `no_headshot_mult` | the flag removes both the head multiplier and the Deadhead-type factor `ta` (JS L10358-10367) | 1×-headshot weapons keep ΣHS (`W:Enemy_Body_Parts` §Weapons and Sources With 1x Headshot Multiplier); radial attacks get neither | 1×-headshot: A = 1, B = 1 + ΣHS; radial: body part values (E-2.10) | — |
| D-211 | Head multiplier per enemy | 3 for every enemy (JS L5456, L9070-9076) | per part: 3.0 most heads, ~1.5 Murmur and Techrot, 1.0 or 1.875 on some heads, crit-promotion parts (`W:Enemy_Body_Parts`) | P_p from `05` | — |
| D-212 | Status-chance multipliers | one additive factor (JS L9891-9895) | Tau "multiplicative to the status chance of the source" (`W:Damage/Tau_Damage`); how two factors combine is not stated (OQ-207) | product of factors (E-2.11) | — |

Rows of other owners that touch E-4 to E-10: D-094 (`07`, custom crit chance on heavy attacks counted per slot) feeds
ΣCC_rel; D-067 (`04`, Spiteful Defilement) puts it in ΣCD_abs, as this document does (amended 2026-11-24; `04` OQ-406
closed); D-070 (`03`, Hunter Munitions proc as a stack) consumes the procs of E-2.16; D-030 (`03`, own-hit timing) also
covers Tau procs of the same shot.

---

## 8. Open questions

Questions of 00 §8 owned here, with this document's decision: OQ-003 (proc count sampling: `floor + Bernoulli`),
OQ-004 (weights from `q_t`), OQ-016 (head-crit doubles total CDM; field multiplier on CDM), OQ-018 (one Hunter
Munitions roll per crit instance), OQ-017 (Puncture and Cold carry into the DoT through the inducing hit's k and CDM,
consumed by `03`).

### 8.1 Former deviations from 00 (adopted)

Earlier rounds of this document proposed nine corrections to 00 (V-1 to V-9), each backed by a source of higher
precedence than the one behind 00's form (00 §1.4) or by an exact probability argument. 00 adopted all nine in its
revision of 2026-11-24 (00 Review notes, "Adopted"); this document now follows 00 on each point, and the markers
"deviation from 00 (§8.1)" are removed. Checked against 00 as it stands:

| # | Topic | Adopted in 00 | This document | OQ |
|---|---|---|---|---|
| V-1 | Piercing Navigator absolute after mods | §2.4 `sum_cc_abs` (no longer in `cc_base_add`) | E-2.4 table | OQ-201 (closed) |
| V-2 | Body and radial hits `P_body·(1 − ΣBP)·M_son`, ΣHS on headshot parts only | E-7 | E-2.10 | OQ-223 (closed) |
| V-3 | Head-crit factor h is the part's data value | §2.4 `headcrit` | E-2.8 | OQ-203 (closed) |
| V-4 | Internal Bleeding `p_IB·π_IB` once per instance | §2.4 `p_hunter`, `p_ib`; §4.2 "Proc counts" | E-2.15, E-2.16 | OQ-204 (closed) |
| V-5 | Crit-only procs carry C1; tier-dependent factors E[c·g(k)] | §4.2 "Crit tier"; CD-13 | E-2.8, E-2.16, E-2.19 | – |
| V-6 | Spiteful Defilement in ΣCD_abs | D-067; §2.4 `sum_cd_abs` | E-2.5 table | `04` OQ-406 (closed) |
| V-7 | Encumber uniform (sourced), one proc per `08` proc event | D-021 | E-2.17 | OQ-231 ("instant" still UNVERIFIED) |
| V-8 | Multishot floor 1 for every weapon | D-019; E-10 sources | E-2.1 | – |
| V-9 | T-03 part-name override; weak-spot location and node count | T-03 `part(<name>)`; T-32 | section 4.5, E-2.10 | OQ-229, OQ-225 (closed) |

No deviation from 00 is open. Refinements that do not contradict 00 and need no ruling: ΣCC_HS and ΣCC_SL
(hit-context parts of `sum_cc_rel`, as ΣCC_WP already is), E[k] with the 0 clamp and π_p (E-2.7), Detect
Vulnerability as a member of `sonar_mult`, the derivation of `ms_applies` (E-2.1), the crit-disabled and object
overrides χ_i and ς_i (E-2.6, E-2.13), E-2.20.

The three wording proposals of the previous round were adopted by 00 in its tail round (2026-11-24; 00 Review notes,
"Tail round"): E-7, §2.4 `headcrit` and T-03 name the `radial_parent_part` (Zymos) and `torso_only` (Peacemaker)
exceptions; E-7 has the branch `Part_B = 1` on a `non_body` part; §4.1 lists the overguard ragdoll immunity (RAG, and
ρ_RAG of E-2.13a) among the state that differs between layer views. No proposal to 00 is open.

### 8.2 Open questions of this document

| ID | Question | Current decision | Evidence that would settle it |
|---|---|---|---|
| OQ-201 | (Closed 2026-11-24: 00 §2.4 adopted it. Read again 2026-12-30: "The Critical Chance bonus is flat, applying after mods", 10 % × (1 + 150 %) + 250 % (`W:Piercing_Navigator` §Notes, rev 2805151)) Piercing Navigator: 00 §2.4 listed it under `cc_base_add` (before mods, from `W:Calculating_Bonuses`); `W:Piercing_Navigator` (U40 "Critical Chance is now additive") and `W:Critical_Hit` (2026-09-02) list it as absolute after mods | ΣCC_abs (00 §2.4 `sum_cc_abs`) | Boltor (CC0 0.10) with Point Strike under Navigator after 5 hits: HUD buff icon (shows final CC) 2.75 if absolute vs (0.10 + 2.5) × 2.5 = 6.5 if a base addition |
| OQ-202 | (Closed 2026-11-24: 00 E-13 and D-095 adopted it, for Sonar; `W:Sonar`, rev 2822948. Changed 2026-12-30: a Detect Vulnerability spot does not reach the DoT, `03` OQ-312, IGT-200) Does a DoT inherit the Sonar multiplier? `W:Sonar` (revision 2026-09-25, after the U44 rework: "All status DoTs are affected by Sonar now") vs `W:Damage_over_Time` and `W:Damage/Slash_Damage` (statement from 2023-03) | yes for a Sonar spot, no for a Detect Vulnerability spot (00 E-13, D-095; `03` §9.1); this document keeps M_son a separate factor of Part | Slash tick numbers from a hit on a Sonar spot vs the same hit off the spot, same crit tier |
| OQ-203 | (Closed 2026-11-24: 00 §2.4 `headcrit` adopted it. Read again 2026-12-30: `W:Enemy_Body_Parts` §Critical Headshots, rev 2839221. The same page (§Special Body Part Multipliers) gives the shard of an Archon 4.5× with the crit bonus "at a value of 3x, rather than 2x", which is `05` data) Head-crit factor beyond {1, 2}: Juggernaut 4, Ropalolyst 0.2, Eidolon/Lephantis/Hemocyte 2 on non-head weak points, `Multis` "1.5x Critical Damage" | h = data value (00 §2.4) | in-game crit numbers on Juggernaut maw and Ropalolyst head |
| OQ-204 | (Closed 2026-12-30: answered, suppressed: "Cannot produce multiple procs in a single instance of damage alongside any other Slash sources, such as a weapon's innate Slash" (`W:Internal_Bleeding` §Notes, rev 2770554; the same on `W:Hemorrhage`, rev 2816675, and for Magnetic on `W:Magnetic_Welt`, rev 2710514), while Hunter Munitions "can stack with Slash statuses applied using a weapon's innate status chance" (`W:Hunter_Munitions` §Notes, rev 2722408)) Internal Bleeding / Hemorrhage / Magnetic Welt when the instance already has a rolled Slash / Magnetic | suppressed, while Hunter Munitions stacks. The other behaviour can still be chosen (entry `second_slash` of T-44, 00 §6.1) | – |
| OQ-205 | (Checked 2026-12-30: the Vigilante half is answered: "X% chance for +100% flat crit chance on crits" (`W:Vigilante_Set` §Notes, rev 2800763), so not on a rolled non-crit. The order against a promoting part, and whether a promoted hit fires on-crit triggers, are unanswerable from the pages. For Braton Prime with Hunter Munitions on such a part (crit chance 12 %) the Slash procs per hit are 0.30 with the default and 0.036 without, −88 %) Order of Vigilante and Critical Promotion; does a promoted non-crit trigger "on crit" effects and Vigilante? | Vigilante on the rolled k0; promotion after; "on crit" reads the final k. Weak support: `W:Critical_Hit` §Notes says that an ability that cannot crit "may still be able to critically hit through enemy weakpoints with Critical Tier increase properties", so a promoted hit is a crit with its CDM; the sentence is about abilities, and the order with Vigilante and the on-crit triggers stay open | 0 % CC weapon with Hunter Munitions on Scaldra backpacks: Slash procs present or not |
| OQ-206 | (Checked 2026-12-30: changes no result: only Basmu's pulse deals True damage, up to 10 (`W:Damage/True_Damage` §Mechanics, rev 2834997), and no weapon attack has it in its composition) Do True, Finisher and Cinematic damage dilute proc weights? | excluded from the denominator | none known. The test proposed earlier (Basmu) is impossible: Basmu's attacks deal Electricity and Heat in the data, and no weapon attack has True damage in its composition |
| OQ-207 | (Checked 2026-12-30: testable, IGT-206. `W:Status_Effect` §Status Vulnerability (rev 2839202) names Tau and Pageflight as two sources of one "Status Vulnerability" and has no example with both: ×3.0 or ×2.5 at 10 Tau stacks and Pageflight at 50 %) How do Tau, custom "vulnerable to status chance" and Pageflight combine? | separate factors (00 §6.3) | IGT-206 |
| OQ-208 | (Checked 2026-12-30: the division by the spool count is answered (`W:Kohm` §Notes, rev 2789970; data 0.75 / 12). That multishot mods divide again is said nowhere, and "each projectile has an independent chance to proc Status Effects" (`W:Multishot`, rev 2839067) speaks against it; the rest is unanswerable. A second division would cost a Kohm with Hell's Chamber 55 % of its procs per shot) Kohm: is the per-pellet division by the spool pellet count or by the modded pellet count? | spool count (data), multishot mods add pellets without further division | Kohm at full spool with and without Split Chamber equivalent: procs per shot |
| OQ-209 | (Checked 2026-12-30: answered on `W:Melee_Doughty` §Notes (rev 2839281): the result is a "+10.1x Critical Multiplier", so absolute; the share is that of the modded, unquantized damage; the buff "is rounded to one decimal place"; the status chance is the modded one with Weeping Wounds at 12x. Testable: Marrow, IGT-10. Unanswerable: whether Tau on the target counts. On that Destreza Prime 10 Tau stacks would raise the bonus from 10.1 to 20.1 and the crit multiplier by 76 %) Melee Doughty: absolute or relative bucket; quantized or unquantized share; rounding of ties; which SC (arsenal value, per-attack value with combo and heavy-only terms, with or without target-side Tau) | absolute; unquantized share; half up; per attack, weapon-side SC_w of the hit (combo and heavy-only terms in, Tau and other M_sc,t out). Answered: stance physical bonuses count in the composition (`W:Melee_Doughty` §Notes). Negative types count as 0 (reading of two patch notes; the alternative is the unclamped share). Under Marrow the bonus is 0 | IGT-10 (Marrow); Destreza Prime with a negative Impact riven: 6.4 or 6.9 in the case of TV-02-14; the same weapon on a heavy attack with Empowered Blades and on a target with Tau stacks |
| OQ-210 | (Closed 2026-12-30: answered, yes to both: Braton "With Critical Chance Below 50%", 3.4 / 3.3 / 3.0 / 3.0 (`W:Braton_Incarnon_Genesis` §Evolutions, rev 2824593); Furis "below 40%", +3x, "affected by the critical chance increase effect of Puncture status" (`W:Furis_Incarnon_Genesis` §Evolutions, rev 2814461)) Prelude of Might is two perks: Braton Incarnon (θ_P 0.50, X 3.4 / 3.3 / 3.0 / 3.0) and Furis Incarnon (θ_P 0.40, X 3.0). Are the page values current, and does the Furis condition use the same final CC as Braton's (its page names only Puncture)? | per-weapon values from each page; both use the final CC of the instance | – |
| OQ-211 | (Checked 2026-12-30: the head-crit part is answered: a 1× weapon "will not benefit from the critical bonus, even if the headshot multiplier is raised" (`W:Critical_Hit` §Critical Headshots, rev 2839220), and these weapons "are not affected by the Weak Point Damage stat on Rivens and most other sources" (`W:Enemy_Body_Parts` §Weapons and Sources With 1x Headshot Multiplier, rev 2839221). Unanswerable: the non-head weak points and the ΣHS members the page does not name. On the rear of a MOA (3×) an Arca Plasmor would deal 200 % more if the part kept its multiplier) 1×-headshot attacks: on non-head weak points and weak spots; weak-point crit chance; which ΣHS members still apply (the page names only Deadhead) | P → 1 on every weak point (× M_son on spots); weak-point CC still applies; every ΣHS member applies. Exceptions by weapon page: Sporelacer keeps the multiplier of non-head weak points ("Non-headshot weak points ... still retain their weak point multipliers"), which speaks against the first Decision for other weapons too; Coda Bassocyst's alt-fire takes no ΣHS | Arca Plasmor on a MOA rear with Seek; Fulmin semi-auto headshots with Target Acquired vs Deadhead |
| OQ-212 | (Checked 2026-12-30: one explosion per projectile follows only from the general formula of `W:Damage/Calculation` §Average Shot/Hit (rev 2839192), which gives the direct and the area hit the full average shot each; the WFCD list confirms the other half, that explosions of hitscan shots take no multishot (r14, r28, r49, r167, r210). The rest is unanswerable: with a single explosion per shot an Ogris with Split Chamber would lose 47 % of its explosion damage) Each launcher pellet spawns its own explosion? Which pellets count for a perk on "projectiles created by multishot" on a weapon with MS0 > 1? (Closed 2026-12-30 for Tenet Detron: only the pellets above the innate 10, which use the plain Detron's stats, `W:Tenet_Detron`; E-2.2a, IGT-57 is a check only.) | yes; field BP-18, default all pellets but the first | Ogris with Split Chamber: explosion numbers per shot |
| OQ-213 | (Closed 2026-12-30: answered, merge: "multiple beams hitting the same target is considered a single damage instance" (`W:Multishot` §Continuous Weapons, rev 2839067); the sentence is newer than the Quanta example of the same page (May against April 2021)) Quanta example in `W:Multishot` says instances "always remain 2 per tick" while the same section says beams on one target merge | merge (CD-10) | – |
| OQ-214 | (Checked 2026-12-30: the stat counts, not the real cadence: for bows "the threshold is still depending of the Fire Rate, even if it is an hidden stat" (`W:Internal_Bleeding` §Notes, rev 2770554). Spool weapons are unanswerable from the page; on a Gorgon the choice doubles the Bleeds (+100 %) of the first shots of a spool-up only) Internal Bleeding threshold for charge and spool weapons: FR or effective fire rate; spool state | modded FR (06 `fire_rate`), full spool | Opticor (FR 1) with Internal Bleeding: Slash rate per Impact proc |
| OQ-215 | (Checked 2026-12-30: changes no result after the first ticks: Microwave "can proc" (`W:Nukor` §Notes, rev 2785513) without a rate, and it then lasts for good, so only the CO count of the first ticks depends on it) Microwave application on Nukor: every hit, per beam tick, or rolled? | forced on every instance (hand-authored) | CO-type damage increase on the first vs second tick of Nukor on a fresh target |
| OQ-216 | (Checked 2026-12-30: testable, IGT-205 (a); see `03` OQ-310) Stun: counted by CO (`W:Status_Effect` §Independent says yes; `F:addmul` §1.2 list says no); no StatusType exists | crowd-control-only here; `03` decides CO counting (proposal: STN in 00 §2.2 if counted) | IGT-205 (a) |
| OQ-217 | (Closed 2026-11-24: 00 D-073 now says three times. Read again 2026-12-30: the page now names "Slash, Heat, Electricity, and Toxin" (`W:Primary_Debilitate` §Notes, rev 2832163); the Slash comes from Rend, E-2.17b) Primary Debilitate: `W:Primary_Debilitate` says faction applies three times on its Heat/Electricity/Toxin DoT; D-073 decided twice | trigger rule here; faction three times (00 D-073); the seed of its proc → `03` (OQ-313) | Debilitate Heat tick vs ordinary Heat tick with Primed Bane |
| OQ-218 | (Checked 2026-12-30: unanswerable from the pages: `W:Hemorrhage` (rev 2816675) says "every Impact status effect", which would include one from Encumber, and nothing more. The default stays, UNVERIFIED. On a Furis with Hemorrhage and Encumber the Slash procs would rise by 2.8 %) Does an Encumber Impact trigger Internal Bleeding; is an immune Encumber type re-rolled; do Hunter Munitions, Internal Bleeding, Welt or Seeking Talons procs count as "a status" that can trigger Encumber? | no; dropped; no (only rolled and weapon/stance forced procs trigger it) | Secondary Encumber + Hemorrhage on a 0-Impact pistol: any Slash procs; 0 % SC pistol with Hunter Munitions-like forced Slash only: any Encumber procs |
| OQ-219 | (Checked 2026-12-30: the discard and the two triggers are answered (`W:Ragdoll`, rev 2827406; `W:Damage/Impact_Damage` §General, rev 2838909). The duration and Magnetic Welt are testable, IGT-205 (c)) Ragdoll state: duration and which forced Ragdoll procs (counts in `03` E-3.13) keep the target ragdolled; does Magnetic Welt still trigger on a discarded Impact; is a forced Impact also discarded | state model: `03` §8.10 E-3.13 (owner per 00 §7.1 and §7.2; 3 s, entered by forced Ragdoll or Lifted-on-Lifted; duration `03` OQ-326); this document consumes it and its EV form is E-2.13a with ρ_RAG,e per proc event and layer view from `08` E-8.27 (entry probabilities r_f; A-13). Rules: every Impact status (rolled, forced, Encumber) is discarded, `W:Damage/Impact_Damage` L25; Internal Bleeding and Hemorrhage still trigger (page); Welt too (Decision) | IGT-205 (c) |
| OQ-220 | (Checked 2026-12-30: testable, IGT-215 (a). The five perks and their caps stand on the pages (AC-168); `W:Cestra_Incarnon_Genesis` (rev 2814458) still has no list of sources.) (Mostly closed 2026-12-30: the pages name five perks, their rates and their caps; E-2.11b.) Cross-stat evolution perks: which sources does "current" crit chance contain on Cestra (Sicarus has a list; Vectis states the total, Primary Acuity out and Galvanized Scope in), and do the target's Puncture stacks count on any of the three? | the Sicarus rule for all three; Puncture stacks do not count | IGT-215 (a) |
| OQ-221 | (Closed 2026-12-30: answered: the bonus "stacks additively with Target Acquired, innate headshot damage bonuses on weapons such as Kuva Chakkhurr", and that of Cernos Prime "is unique and stacks multiplicatively" (`W:Primary_Deadhead` §Notes, rev 2812724)) `ExtraHeadshotDmg` semantics (0.2, 0.5, −2) | −2 → 1× flag; positive → ΣHS except Cernos Prime (unique factor) | – |
| OQ-222 | (Checked 2026-12-30: changes no result: `W:Critical_Hit` §Quantization (rev 2839220) gives the decode formula, and the order of its operations moves a crit by at most 1.2·10⁻⁷) Exact f32 decode order of the CDM quantization (one ulp) | correctly rounded quotient | in-game crit numbers at CDM0 1.5 with large damage (difference 1.2·10⁻⁷ relative; practically unobservable) |
| OQ-223 | (Closed 2026-11-24: 00 E-7 adopted it. Read again 2026-12-30: `W:Meticulous_Aim` §Notes, rev 2803276; its rule for DoTs is `03` §9.4) Overview E-7 said `Part = 1` on body hits; Meticulous Aim, body parts ≠ 1 and Sonar body spots need `P_body·(1 − ΣBP)·M_son` | E-2.10 = 00 E-7 (radial and body hits use the body part's P and h, as `05` §4.3 and its OQ-524 request) | Vulkar with Meticulous Aim body numbers (example on `W:Meticulous_Aim`: 596.25 → 327.93) |
| OQ-224 | (Checked 2026-12-30: Sonar is answered, yes: "A sonar spot on an enemy's torso will increase the damage of many AoE damage sources" (`W:Sonar`, rev 2822948). Detect Vulnerability is testable, IGT-200 (c); its page (rev 2824190) says nothing about area damage) Does radial damage take the weak-spot multiplier of a torso spot (`W:Sonar`: "A sonar spot on an enemy's torso will increase the damage of many AoE damage sources")? Does it apply to Detect Vulnerability spots too? | yes for both, when the spot is on the torso (L_σ = torso, or hit_part with T-03 = body) | IGT-200 (c) |
| OQ-225 | (Closed 2026-11-24: adopted as T-32, 00 §6.1.) A scenario input for weak spots. For each enabled source σ (Sonar `s_son = 2 / 3 / 4 / 5 × Str` by rank; Detect Vulnerability ×1.5 ... ×2.75 by rank): location `L_σ ∈ {hit_part, torso}` and node count ν_σ (Sonar: 1 by default, heads usually 1 node, other parts 2; Detect Vulnerability 1) | T-32; defaults `L_σ = hit_part`, ν = 1 (E-2.10) | none needed for the game facts (`W:Sonar`, `W:Detect_Vulnerability`); a UI decision |
| OQ-226 | (Closed 2026-12-30: answered, excluded: "exactly 2.5 it won't count" or "will not receive the 2x bonus" on three pages (`W:Internal_Bleeding`, rev 2770554; `W:Hemorrhage`, rev 2816675; `W:Magnetic_Welt`, rev 2710514). Cinta's 1.5 came into the page on 2024-03-24 with the comment "untested by me"; the attack records say 0.667) Internal Bleeding threshold at exactly 2.5 (IB, Hemorrhage, Welt pages: excluded; Hunter Munitions page: "<= 2.5"); bow fire rates (IB page: Cinta 1.5; data: 0.667 on all Cinta attacks, 1.5 is its charge time); fire rate of child attacks | strict `< 2.5`; data FireRate; child uses the parent's FR | – |
| OQ-227 | (Checked 2026-12-30: testable, IGT-202: 6,000 or 3,000 at a base of 100. `W:Enemy_Body_Parts` §Headshots (rev 2839221) says that nodes "retain their original body/head designation", `W:Sonar` (rev 2822948) that crits on them "will not become headcrits") A weak spot on a head-crit head: does the crit keep the head-crit factor (h = 2) or lose it (`W:Sonar`: "Critical hits on Sonar spots will not become headcrits")? | keeps h (a spot grants no head-crit but removes none) | IGT-202 |
| OQ-228 | (Closed 2026-12-30: answered, yes: "'Bodyshot' means anything but a headshot" (`W:Meticulous_Aim` §Notes, rev 2803276), and radial parts "cannot trigger headshot conditions" (`W:Enemy_Body_Parts` §Notes, rev 2839221)) Does the Meticulous Aim bodyshot penalty apply to radial instances ("'Bodyshot' means anything but a headshot")? | yes | – |
| OQ-229 | (Closed 2026-11-24: adopted as T-03 `part(<name>)`, 00 §6.1.) Let T-03 select any part by name (Juggernaut maw and belly, crit-promotion parts listed after the first head or weak point), not only the first head or first non-head weak point (`05` §4.3) | T-03 `part(<name>)` | none needed (UI decision) |
| OQ-230 | (Checked 2026-12-30: testable, IGT-214 (c). "All multishot bonuses are increased by 60%" (`W:Torid_Incarnon_Genesis` §Evolutions, rev 2814394) is a statement about the bonuses, which supports 1.6·ΣMS; for "+3 Multishot on last shot" the page does not say base or bonus) Torid Incarnon: is "+3 Multishot on last shot" a base addition or an addition after mods; does "all multishot bonuses are increased by 60 %" scale ΣMS or the final MS? | MS0+ = 3 on the last shot; ΣMS' = 1.6·ΣMS | IGT-214 (c) |
| OQ-231 | (Checked 2026-12-30: one proc per instant and for simultaneous explosions is answered (`W:Secondary_Encumber` §Notes, rev 2835214); the length of the "very short cooldown" is unanswerable. For a Kulstar rocket whose impact and explosion both apply a status, two separate procs would mean 14 % more Encumber procs per shot (0.48 against 0.42)) Encumber "instant": do a projectile pellet and its zero-delay explosion share one Encumber proc; how long is the cooldown; in which order are simultaneous instances tried? | one proc per `08` proc event; pellets then children in (p, q) order | Kulstar (a secondary with rocket and explosion) with Secondary Encumber: extra statuses per shot. The Tonkor named here before is a primary and cannot take the arcane |
| OQ-232 | (Checked 2026-12-30: the triggers are answered: any combined status at 10 stacks, Bind and Rend included, Marrow not, once per damage instance (`W:Primary_Debilitate` §Notes, rev 2832163; E-2.17b). The odds are testable: on the list of HUMAN-1 (#108, no. 9), which SPEC-98a words) Primary Debilitate: which component of the combined status is added; which type if several combined statuses qualify on one instance; do Magnetic Welt's Magnetic and an Encumber proc of a combined type count as "inflicting the same status again"? | uniform component, uniform qualifying type; yes | Corrosive weapon at 10 Corrosive stacks with Debilitate: Electricity vs Toxin proc counts; Welt shotgun at 10 Magnetic stacks |
| OQ-233 | (Checked 2026-12-30: the non-crit is answered: the turret "downgrades all hits to non-crits" (`W:Enemy_Body_Parts` §Special Body Part Multipliers, rev 2839221). Triggers and Acuity's crit chance are unanswerable from the page. For Braton Prime with Point Strike and Hunter Munitions the Slash procs on the turret would rise by 58 % if a downgraded crit still fired the mod) Part and target flags of `05`: does a `crit_disabled` part (Scaldra TI-92 turret) or an object target also suppress "on crit" triggers (Hunter Munitions, on-crit arcanes) and beat a Critical Promotion part? On a `wp_bonus_ok = false` part (Efervon growths), does Acuity's weak-point crit chance still apply? | k = 0 for every rule, promotion included; ΣCC_WP still applies, only ΣWP is dropped | Hunter Munitions Slash procs on the TI-92 turret; crit chance shown by hit colours on Efervon growths with Primary Acuity |
| OQ-234 | (Checked 2026-12-30: the scaling is answered: the chance of Prototype Shock Coils "is an independent second roll which also scales with all sources of improved Status Chance" (`W:Prototype_Shock_Coils` §Notes, rev 2814671); Amanata's type is random "for each enemy hit" (`W:Amanata_Pressure` §Notes, rev 2822659). Unanswerable: per pellet or per shot, and equal odds of the types. One roll per shot would give an EFV-8 Mars with Barrel Diffusion 55 % fewer of the extra procs) Random-type and chance procs of `04` effects (E-2.20): Prototype Shock Coils "shots have a 20% base chance": per pellet or per shot, and is the 0.20 scaled by status-chance bonuses or Tau? Type distribution of Amanata Pressure and Higasa Serration ("a random Status Effect") | per instance (pellet, merged beam tick); chance `(0.20·(1 + ΣSC_rel) + ΣSC_abs)·M_sc` (E-2.20; that flat bonuses and Tau count is read from "all sources", UNVERIFIED); types uniform over ENC13 (`04` Decision) | EFV-8 Mars with Prototype Shock Coils and a multishot mod on a target immune to nothing: extra Electricity procs per shot; Amanata heavy attacks at 8× on a fresh target: status type counts over 200 heavies |
| OQ-235 | (Checked 2026-12-30: testable, IGT-74; `W:Phantasma_Prime` (rev 2791923) is silent.) Does ΣMS on Phantasma Prime's beam scale from 6 or from 5 beams? (Phage and Phantasma: 6 and 5, stated on their pages.) | MS0 = 6 (field BP-17); alternative MS0 − 1 | IGT-74 on Phantasma Prime with Hell's Chamber: tick 13.2 / 6 = 2.20 or 12.0 / 6 = 2.00 times the unmodded one |
| OQ-236 | (Checked 2026-12-30: testable, R2-T8; `W:Boar_Incarnon_Genesis` (rev 2834840) is silent.) How many of the up to three beams of Boar's Incarnon form hit one lone enemy, and do they merge into one tick? | one (field BP-15); more would merge | R2-T8 |
| OQ-237 | (Checked 2026-12-30: testable, IGT-76 and IGT-75; `W:Ignis_Wraith` (rev 2827292) is unchanged.) Do the beam and the blast of Ignis, Ignis Wraith, Glaxion Vandal and Embolist both hit one target? Which headshot terms does the area damage of Ignis Wraith take ("Area of effect can headshot (bug)")? | the blasts are not modelled; once authored, Ignis Wraith's takes all terms of a direct hit on the T-03 part (P, h, ΣWP, ΣHS, ΣCC_WP), but no Puncture or Cold crit terms | IGT-76; IGT-75 (second half) |
| OQ-238 | (Checked 2026-12-30: testable, R2-T1; `W:Latron_Incarnon_Genesis` (rev 2815036) does not mention the flat.) Do the extra projectiles of Latron Prime's Incarnon form carry the Prime's Evolution II flat (+6) or Latron's (+48)? | +6 | R2-T1: small explosions of 86 or 128 |
| OQ-239 | (Checked 2026-12-30: testable, IGT-216; `W:Zymos` (rev 2824316) still has both wordings.) Zymos homing spores: (a) do two absolute crit bonuses add plainly, or is the first multiplied by the relative bonuses (`W:Zymos` §Tips, older than the tested note)? (b) "Critical Damage mods ... are applied twice": as `1 + 2·ΣCD_rel` (`WF` r365 "twice (2x) currently, sometimes ... twice (^2). Very volatile") or `(1 + ΣCD_rel)²` (formula on `W:Zymos`)? | (a) added plainly, 2·ΣCC_abs; (b) not applied: no behaviour field covers it, ΣCD_rel enters once | IGT-216 |
| OQ-240 | (Checked 2026-12-30: testable, R2-T3; the two pages (`W:Lato_Incarnon_Genesis`, rev 2814464; `W:Boltor_Incarnon_Genesis`, rev 2820962) are silent.) Is the status bonus of an evolution perk divided by the form's pellets on Lato (2) and Boltor (3)? | yes (field BP-29 `divided`); alternative `per_pellet` | R2-T3 |
| OQ-241 | (Checked 2026-12-30: testable, IGT-217; `W:Bo_Incarnon_Genesis` (rev 2824151), `W:Furax_Incarnon_Genesis` (rev 2837304) and `W:Melee_Scourge` (rev 2839327) are silent on these points.) (a) Does Flashing Bleed follow the Magistar rule on Bo and Furax? (b) Can the seven types of Melee Scourge repeat, and are they equally likely? (c) With which chance do Blast proc damage and Xata's Whisper trigger it (`W:Melee_Scourge` says that both can)? | (a) yes; (b) yes, uniform over ENC13; (c) not modelled | IGT-217 |
| OQ-242 | (Checked 2026-12-30: testable, IGT-218 (a); `W:Coda_Motovore` (rev 2829514) is silent.) Coda Motovore's "+100% Status Chance": additive with status mods or a factor ×2? Does the Impact of an Adversary bonus count when the largest physical type is found? | ΣSC_rel; the largest modded physical type, Adversary bonus included | IGT-218 (a): 0.78 or 0.96 |
| OQ-243 | (Checked 2026-12-30: testable, IGT-215 (b). The manager confirmed the default on 2026-12-30: a statement on the weapon beats general prose (`W:Sicarus_Incarnon_Genesis`, rev 2822006, against `W:Charm`, rev 2837530). It stays UNVERIFIED.) Sicarus "King's Gambit" with Smeeta's Charm: does the floor of 2.0 lift the ×0 on bodyshots? | no: the page calls such crits impossible and names only Crystallize as an exception; alternative CC 2.0 | IGT-215 (b) |
| OQ-244 | (Checked 2026-12-30: testable, IGT-219; `W:Coda_Bassocyst` (rev 2837462) does not say.) Coda Bassocyst "Alt-Fire": can several of the up to six mites of one shot latch on to the same enemy? | no: one instance on a lone target | IGT-219 |
| OQ-245 | (Checked 2026-12-30: testable, IGT-218 (b); the list on `W:Galariak_Prime` (rev 2837247) still leaves Blast out.) Galariak Prime's passive: does Blast count? (The page's list of 14 valid statuses leaves it out and names only Bind, Marrow and Rend as excluded.) Microwave, Knockdown and Lifted are not on the list either. | only the 14 listed types count; alternative: Blast too | IGT-218 (b) |

00 §3.8 prints CDM 4.4010747 (4.401074743270875), the value of E-2.5 (TV-02-01).

---

## 9. Test vectors

Tolerances: integers and f32 values (Q) must match bit for bit; f64 results within 1e-9 relative. Every value below was
computed with `python3` (numpy float32 for Q). Unless stated, M_cc = M_cdf = 1, no conditions, p_vig = 0, π_p = 0,
no stealth (c_0 = 1).

**TV-02-01 Crit multiplier quantization (E-2.5)**

| Input (CDM0 + CDM0+, ΣCD_rel, ΣCD_abs, M_cdf) | code | Q (f32, exact decimal) | CDM |
|---|---|---|---|
| 2.0, 1.2, 0, 1 | 256 | 2.000488519668579 | 4.401074743270875 |
| 1.6 + 0.4 (f32 sum = 2.0), 1.2, 0, 1 | 256 | 2.000488519668579 | 4.401074743270875 |
| 2.3, 0, 0, 1 (Kohm) | 294 | 2.297435998916626 | 2.297435998916626 |
| 1.5, 0, 0, 1 | 192 | 1.5003663301467896 | 1.5003663301467896 |
| 1.6, 0, 0, 1 | 205 | 1.6019536256790161 | 1.6019536256790161 |
| 40.0 (clamped), 0, 0, 1 | 4095 | 32.0 | 32.0 |
| 0.0, 0, 0, 1 | 0 | 0.0 | 0.0 |
| 1.5, 0, 3.0 (Crepuscular), 1 | 192 | 1.5003663301467896 | 4.5003663301467896; c_1, c_2, c_3 = 4.5003663301467896, 8.000732660293579, 11.501098990440369 |
| 2.0, 1.2, 0, 2 (Electric Shield) | 256 | 2.000488519668579 | 8.80214948654175 |
| 1.9, 0, 0, 1 | 243 | 1.898901104927063 | 1.898901104927063 |
| 3.0, 0, 0, 1 | 384 | 3.000732660293579 | 3.000732660293579 |
| 3.4, 0, 0, 1 | 435 | 3.3992674350738525 | 3.3992674350738525 |
| 2.0 + 3.0 (Furis Prelude, f32 sum 5.0), 0, 0, 1 | 640 | 5.001221179962158 | 5.001221179962158 |
| 2.0, 1.2, 1.0 (Spiteful Defilement), 1 | 256 | 2.000488519668579 | 5.401074743270875 (in ΣCD_rel instead: 6.401563262939454) |

One-ulp check of section 4.3: decoding with the pre-rounded constant `f32(code × f32(32/4095))` gives 1.500366449356079
(code 192), 1.6019537448883057 (205), 1.8989012241363525 (243), 3.000732898712158 (384), 3.3992676734924316 (435); for
codes 256 and 294 both orders agree. The engine MUST produce the Q column.

**TV-02-02 Crit tiers above 100 % (E-2.4, E-2.6 to E-2.8)**

Input: CC0 0.30, ΣCC_rel 1.5, ΣCC_abs 0.45 (Arcane Avenger), CDM from row 1 of TV-02-01, h = 1.
Expected: CC = 1.2; P(k = 1) = 0.8, P(k = 2) = 0.2 (f64: 0.19999999999999996); c_1 = 4.401074743270875,
c_2 = 7.802149486541749; E[k] = 1.2; E[c] = 5.08128969192505 (wiki 5.08129). Second input CC0 0.12 → CC = 0.75.

**TV-02-03 Vigilante and the Smeeta floor (E-2.7)**

| CC | p_vig | Distribution | E[k] |
|---|---|---|---|
| 1.5 | 0.3 | P1 0.35, P2 0.50, P3 0.15 | 1.8 |
| 0.4 | 0.3 | P0 0.60, P1 0.28, P2 0.12 | 0.52 (E[c] at CDM 3.0: 2.04) |
| 0.75 raised to 2.0 by CC_min = 2.0 | 0.3 | P2 0.70, P3 0.30 | 2.3 |
| 2.3 with CC_min = 2.0 (unchanged) | 0 | P2 0.70, P3 0.30 | 2.3 |

**TV-02-04 Critical Promotion part (E-2.6)**: CC 0.3, p_vig 0, π_p = 1 → P(k = 1) = 0.7, P(k = 2) = 0.3, E[k] = 1.3,
P(k ≥ 1) = 1. With Vigilante p_vig 0.3 (Vigilante reads k0, then promotion): P(k = 1) = 0.7, P(k = 2) = 0.21,
P(k = 3) = 0.09, E[k] = 1.39 = 0.3 + 0.3 × 0.3 + 1.

**TV-02-05 Body part (E-2.10) and head-crit**

| Case | Inputs | Part |
|---|---|---|
| head weak point | P 3, ΣWP 4.25 (Acuity 3.5 + Seek 0.75), ΣHS 0.7 (Deadhead 0.3 + Prowl 0.4) | 15.9375 |
| non-head weak point | P 3, ΣWP 4.25 | 7.25 |
| Sonar on a 1× limb | P 1, ΣWP 4.25, s_son 5, ν 1; × 40 base | 26.25 (× 40 = 1050) |
| Sonar on the head | P 3, ΣWP 4.25, s_son 5; × 40 | 46.875 (× 40 = 1875) |
| Acuity + Deadhead head | P 3, ΣWP 3.5, ΣHS 0.3 | 10.725 |
| Focus Fire (or Overkill, Crack Shot) head; non-head weak point | P 3, ΣWP 1.8 | 5.7; 4.8 |
| Exploitation (or Death Sender, Final Mercy) head, target open to a Mercy kill | P 3, ΣWP 3.0 | 7.5 (target not open: 3) |
| Focus Fire + Exploitation head | P 3, ΣWP 4.8 | 10.2 |
| Ignis Wraith head, unmodded (BP-05 `normal`) | P 3, h 2; CC 0.17, CDM0 2.5 (code 320, Q 2.500610589981079) | Part 3; Part × E[c] = 5.040622802 (as a 1× weapon it would be 1.255103800) |
| Ignis head, unmodded (BP-05 `one_x`) | P 3 → 1, h → 1; CC 0.11, CDM0 2.0 (Q 2.000488519668579) | Part 1; Part × E[c] = 1.110053737 |
| Sporelacer direct hit with Overkill (`heads_only`) | P 3, ΣWP 1.8 | head 1; non-head weak point 4.8 |
| Coda Bassocyst alt-fire with ΣHS 0.3 (`no_conditions`) | P 3, ΣHS 0.3 | head 1 (an ordinary 1× attack: 1.3) |
| Ignis Wraith area damage, once authored (BP-05 `can_headshot`) | P 3, h 2, ΣWP 1.8 | head 5.7 (a `body_only` radial: 1) |
| 1×-headshot weapon, head | P 3, ΣWP 3.5, ΣHS 0.3 | 1.3 (h = 1) |
| Cernos Prime head | P 3, ΣHS 0.3, M_hsu 1.5 | 5.85 |
| Meticulous Aim body | P 1, ΣBP 0.45 | 0.55 |
| Meticulous Aim head | P 3, ΣHS 2.35 (zoom 0.7 + MA 1.05 + TA 0.6) | 10.05 |
| radial | body part P_body 1, h 1 (Eidolon body: P 2, h 2) | 1 (Eidolon body: 2, with h = 2 in c_k) |
| Acuity + Cascadia Accuracy, Grineer head (Braton Prime, Point Strike) | P 3, ΣWP 3.5; ΣCC_rel 1.5, ΣCC_WP 3.5 + 3.0 | Part 8.25, CC 0.12 × 9 = 1.08 (body: Part 1, CC 0.30). Wrong bucket (Cascadia in ΣWP): Part 12.75, CC 0.72 |
| Sonar node on a Grineer head (Decision OQ-227) | P 3, ΣWP 3.5, s_son 5, h 2; CDM 4.401074743270875, k = 1 | Part 41.25; Part × c_1 = 363.08866631984716 (if the spot removed head-crit: 181.54433315992358) |
| Sonar and Detect Vulnerability on one 1× limb | P 1, ΣWP 4.25, s_son 5, s_dv 2.75 | 72.1875 |
| Sonar, 2 nodes on one limb | P 1, ΣWP 4.25, s_son 5, ν 2 | 131.25 |
| 1×-headshot attack on a non-head weak point | P 3, ΣWP 3.5 (not a headshot part) | 1 (with Meticulous Aim ΣBP 0.45: 0.55) |
| 1×-headshot attack on a Sonar limb | P 1, ΣWP 3.5, s_son 5 | 5 |
| Amprex head (regression: no 1×-headshot flag) | P 3, ΣWP 0, ΣHS 0, h 2 | 3 |
| radial with Meticulous Aim (OQ-228) | P_body 1, ΣBP 0.45 | 0.55 |
| radial with a torso Sonar spot (T-03 body, L = hit_part) | P_body 1, s_son 5; no ΣWP (wp_i = 0) | 5 |
| Ropalolyst head (h·CDM < 1) | h 0.2, CDM 4.401074743270875, k = 1 | c_1 = 0.8802149486541749 (a crit lowers damage) |
| Zymos "Headshot Explosion" on a Grineer head (`radial_parent_part`, Decision `06` OQ-625) | parent's part: head P 3, h 2; CDM0 2.3 (code 294, Q 2.297435998916626), no mods, k = 1; Secondary Deadhead ΣHS 0.3 not applied (hs_i = 0) | Part 3; Part × c_1 = 13.784615993499756 (unflagged radial: 1 × 2.297435998916626); EV at CC 0.05: Part × E[c] = 3.5392307996749874 |
| non-head weak point with `wp_bonus_ok = false` (illustrative P 1.5) | P 1.5, ΣWP 3.5; CC0 0.12, ΣCC_rel 1.5, ΣCC_WP 3.5 | Part 1.5 (with `wp_bonus_ok = true`: 5.0); CC 0.72 (ΣCC_WP kept, Decision OQ-233) |
| `non_body` part with Meticulous Aim (Symbilyst `part(Shield)`, EC-02-90) | P 1, not hs, not wp, ΣBP 0.45 | 1 (Symbilyst body hit: 0.55); `05` TV-05-42 on health: 200 × 0.85 = 170 vs (55 + 55) × 1.5 × 0.85 = 140.25 |
| `non_body` weak point (Efervon Tank growths: P 1, h 1, `wp_bonus_ok = false`) with Primary Acuity and Meticulous Aim | P 1, ΣWP 3.5, ΣBP 0.45; CC0 0.12, ΣCC_rel 1.5, ΣCC_WP 3.5 | Part 1 (read as a bodyshot it would be 0.55); CC 0.72 |

Head-crit: CDM 4.401074743270875, h = 2, k = 1 → c_1 = 8.80214948654175; with Part 8.25 (Acuity only) the hit factor is
72.61773326396943 (`F:core` §10: 72.618); E[c] on that head at CC 1.2 = 10.362579383850099. Juggernaut maw (selected
with T-03 `part(<name>)`, 00 §6.1; P 10, h 4, CDM0 2.0 quantized, no mods, k = 1): Part × c = 10 × (1 + (4 ×
2.000488519668579 − 1)) = 80.01954078674316.

**TV-02-06 Crit chance assembly (E-2.4)**

| Case | Inputs | CC |
|---|---|---|
| Covenant body | CC0 0.10, ΣCC_rel 1.5, v_cov ≥ 0.5, Avenger 0.45, wp 0 | 1.2 |
| Covenant weak point | same, wp 1 | 2.7 |
| Covenant uncapped | v_cov 0.2: body adds 0.2, weak point adds 0.8 | – |
| Acuity weak point | CC0 0.12, ΣCC_rel 1.5, ΣCC_WP 3.5, wp 1 | 0.72 (body 0.30) |
| Puncture 5 stacks | CC0 0.30, ΣCC_rel 1.5, punc_cc 0.25 | 1.0 (radial: 0.75) |
| Puncture 6 stacks (Piercing Caliber on the weapon; IGT-32) | CC0 0.30, ΣCC_rel 1.5, punc_cc 0.30 | 1.05 (radial: 0.75) |
| Hata-Satya at its cap (Soma Prime, `W:Hata-Satya`) | CC0 0.30, ΣCC_rel 5.0 + 1.5 | 2.25 |
| Zymos homing spore (BP-24 `twice`), Pistol Gambit, Arcane Avenger | CC0 0.05, ΣCC_rel 1.2, ΣCC_abs 0.45, ν_abs 2 | 1.01 (ν_abs 1: 0.56) |
| cross-stat perk "Decisive Stature" (Destreza Prime, ΣSC_rel 6.0) | SC0 0.20, SC_x 1.40; CC0+ = min(0.35, 0.25 × 1.40) | CC0+ 0.35 |
| Lanka max zoom | CC0 0.25, ΣCC_rel 1.5, ΣCC_abs 0.5 | 1.125 |
| melee combo | CC0 0.25, True Steel 1.2, Blood Rush 0.4 × 11, Gladiator 3 pieces 0.1 × 3 × 11, Avenger 0.45, M = 12 | 2.925 |
| Piercing Navigator | CC0 0.10, ΣCC_rel 1.5, ΣCC_abs 2.5 | 2.75 |
| negative absolute entry (Elemental Excess −10 points) | CC0 0.05 (illustrative), ΣCC_rel 0, ΣCC_abs −0.10 | CC −0.05, CC_r 0 (no crit) |
| AX-52 aimed, Point Strike | CC0 0.26, ΣCC_rel 1.5, ΣCC_HS 4.0 | head 1.69; body, non-head weak point and radial 0.65 (also under T-02 `all_max`) |
| Maiming Strike | CC0 0.25 (illustrative), ΣCC_SL 1.5 | slide instance 0.625; other instances 0.25 |
| Phenmor Survivor's Edge | CC0 0.20 (illustrative), ΣCC_rel 1.5, ΣCC_abs 0.10 | 0.6 |
| floor and custom multiplier | CC0 0.5, ΣCC_rel 1.0, M_cc 1.5, CC_min 2.0 | 2.0 (M_cc 2.5: 2.5) |
| King's Gambit (Sicarus Prime), Pistol Gambit, Arcane Avenger | CC0 0.25, ΣCC_rel 1.2, ΣCC_WP 1.5, ΣCC_abs 0.45 | body 0; weak point 1.375; crystal growth 3.00 |
| the same with Smeeta's Charm (Decision OQ-243) | CC_min 2.0 | body 0 (alternative 2.0); weak point 2.0; crystal growth 3.00 |

**TV-02-07 Status chance (E-2.11)**

| Case | Inputs | SC |
|---|---|---|
| Tau 5 stacks | SC_w 2.1, n_TAU 5 | 3.15 |
| Tau 10 stacks | SC_w 2.1, n_TAU 10 | 4.2 |
| Weeping Wounds | SC0 0.2, ΣSC_rel 0.6 + 0.4 × 3 (M = 4) | 0.56 |
| Kohm full spool | SC0 0.0625, ΣSC_rel 1.7; MS 12 × (1 + 1.2) = 26.4 | 0.16875 per pellet; E[procs per shot] 4.455 |
| Incarnon base addition | SC0 0.12, SC0+ 0.28, ΣSC_rel 0.9 | 0.76 |
| Perk share, Vasto Prime form "Survivor's Edge" | SC0 0.0667, T_p 0.10, MS0 6 | 0.083366667 per pellet (`per_pellet`: 0.1667) |
| Perk share, Kunai "Survivor's Edge" | T_p 0.12; form SC0 0.16, MS0 2 | form 0.22 per pellet (`per_pellet`: 0.28); normal attack (SC0 0.08, MS0 1) 0.20 |
| Perk share, Boar Prime "Elemental Balance" | T_p 0.96 (printed as +12 % and +96 %); normal SC0 0.1125, MS0 8; form SC0 0.24, MS0 1 | normal 0.2325 per pellet, form 1.20 |
| Perk share, Felarx "Brutal Edge" (ΣSC_abs), ΣSC_rel 0.9 | SC0 0.055, T_p 0.10, MS0 4 | 0.1295 per pellet (undivided: 0.2045) |
| Perk share, Boltor Prime form "Elemental Balance" (`inferred`, OQ-240) | SC0 0.20, T_p 0.18, MS0 3 | 0.26 per pellet (`per_pellet`: 0.38) |
| "Increase" without "Base": Sybaris Prime form "Survivor's Edge" | SC0 0.30, SC0+ 0.10 | 0.40 |
| Cross-stat perk, Sicarus Prime "Wiseman's Regard" | SC0 0.20, CC0 0.25, ΣCC_rel 1.5 → CC_x 0.625 | SC0+ 0.1875, SC 0.3875; at ΣCC_rel 4.34: CC_x 1.335, SC0+ 0.40 (cap) |
| Proton Snap active, Galatine at 2.0x combo (page example) | SC0 0.20, ΣSC_rel 0.90 + 0.40, ΣSC_abs 0.50 | 0.96 (as a relative bonus it would be 0.56); an attack with SC0 0: 0.50 |
| Stance hit, Nikana Prime, Blind Justice "Zatōs Creed", third hit of the third attack | SC0 0.28, ΣSC_rel 0.9, M_sc,st 2 | 1.064 (without the multiplier 0.532) |
| The same hit with Proton Snap active | ΣSC_abs 0.50 | 1.564 (if the multiplier reached Proton Snap: 2.064) |
| Knell "Death Knell", 3 stacks | SC0 0.05, ΣSC_abs 0.60 | 0.65 |
| Phenmor Survivor's Edge | SC0 0.30 (illustrative), ΣSC_rel 0.9, ΣSC_abs 0.10 | 0.67 |
| Kohm intermediate spool | SC0,first 0.75, n_k 4, ΣSC_rel 1.7 | SC0 0.1875; SC 0.50625 per pellet |
| Mandonel field and Tau | SC0 0.2, ΣSC_rel 1.0, M_sc,w 2, n_TAU 5 | SC_w 0.8; SC 1.2 |

**TV-02-08 Proc counts and types (E-2.12, E-2.13, E-2.18)**

Weights from 00 §3.8 (q = 2/32, 11/32, 19/32, 58/32): w = IMP 0.022222, PUN 0.122222, SLA 0.211111, COR 0.644444.

| SC | P(N = n), P(N = n + 1) | E[N_s] IMP, PUN, SLA, COR | A_s = 1 − Γ(1 − w_s) IMP, PUN, SLA, COR |
|---|---|---|---|
| 2.5 | P(2) 0.5, P(3) 0.5 | 0.055556, 0.305556, 0.527778, 1.611111 | 0.054573388, 0.276591907, 0.443346365, 0.914315501 |
| 0.26 | P(0) 0.74, P(1) 0.26 | 0.005778, 0.031778, 0.054889, 0.167556 | equal to E[N_s] (at most one proc) |

Further cases:

- True damage does not dilute weights (Decision, OQ-206): q IMP 0.5, SLA 0.25, TRU 0.25 → w_IMP 0.666667, w_SLA
  0.333333 (with TRU in the denominator they would be 0.5 and 0.25).
- Tau step: q = IMP 2/32, PUN 11/32, REN 77/32 (Braton Prime, Sawtooth Clip, Sensate Rounds, 00 §3.2) → w = 0.022222,
  0.122222, 0.855556; w_SLA = 0.
- Negative type: Braton Prime "Incarnon Form" (IMP 28, PUN 2.8, SLA 39.2) with a −178.2 % Impact curse: q = −10/32, 1/32,
  18/32 → w_IMP 0, w_PUN 1/19 = 0.052632, w_SLA 18/19 = 0.947368 (without the clamp −10/9, 1/9, 18/9).
- A forced IMP on an Impact-immune target: φ_IMP = 0; it sets no I for Internal Bleeding.
- Evensong direct hit, SC 0.5, w_PUN 0.2: E[N_PUN] = 0.1 + 7 = 7.1, A_PUN = 1.
- Cedo explosion: the second forced proc is HEA, COL, ELE or TOX with probability 0.25 each; E[N_HEA] from the pair =
  w_HEA (first, normal weights) + 0.25.
- Part with `status_ok = false`: E[N_s] = 0 and A_s = 0 for every s (rolled, forced, triggered); CC and E[c] unchanged.

**TV-02-09 Immunity and ragdoll (E-2.13)**

Damage 20 IMP, 5 PUN, 10 SLA, 25 HEA, 50 COR (`W:Status_Effect`): w = 0.181818, 0.045455, 0.090909, 0.227273, 0.454545.
Corrosive-immune target: w = 0.333333, 0.083333, 0.166667, 0.416667, 0. Ragdolled target (no immunity), SC 1.0: delivered
procs per instance 0.818182 (IMP draws dropped, no renormalization); P(Impact roll) for Internal Bleeding stays 0.181818.
Ragdolled target with one forced IMP per instance: φ_IMP = 0 delivered, but I = 1, so π_IB = Γ(1 − w_SLA).

**TV-02-10 Hunter Munitions and Internal Bleeding (E-2.15, E-2.16)**

- Wiki check, crit and Impact certain: fast weapon (p_IB 0.35) 0.545; slow weapon (p_IB 0.70) 0.79.
- EV per pellet: CC 0.5, CDM 3.0, h 1 (E[c] = 2.0, P(k = 0) = 0.5, C1 = 1.5); SC 0.3, w_IMP 0.4, w_SLA 0.1; p_HM 0.3,
  p_IB 0.35 (FR ≥ 2.5); no forced procs. π_IB = Γ(0.9) − Γ(0.5) = 0.12; E[X_SLA] = 0.1857; E[c·X_SLA] = 0.5151.
  Same weapon with FR 2.0 (p_IB 0.70): E[X_SLA] = 0.2214. Hunter Munitions alone: 0.15.
- SC 1.5, w_IMP 0.4, w_SLA 0.1: Γ(0.9) = 0.855, Γ(0.5) = 0.375, π_IB = 0.48.
- Seeking Talons and Magnetic Welt on the per-pellet inputs above, plus w_MAG 0.2 (other types 0.3), target marked,
  p_ST 0.75 (Str 1.0), p_W 0.35: E[x_ST] = 0.75 × 0.85 × (0.97 − 0.042) = 0.5916; E[c·x_ST] = 0.75 × 0.928 × (2.0 −
  0.45) = 1.0788; π_W = Γ(0.8) − Γ(0.4) = 0.12; E[x_W] = 0.042; A_SLA without Encumber = 1 − 0.928 × 0.85 × 0.25 =
  0.8028. At Str 2.0: p_ST = min(1, 1.5) = 1, E[x_ST] = 0.7888, A_SLA = 1.
- Beam (MS 2.5: b = 2 or 3 with 0.5 each), SC 0.3 per beam, same crit and weights, p_IB 0.35: π_IB(2) = 0.24,
  π_IB(3) = 0.36; X(2) = 0.2214, X(3) = 0.2571, E[X_SLA] = 0.23925; crit-weighted 0.5802 and 0.6453, DoT mass
  E[b·c·X_SLA] = Σ_b P(b)·b·(c·X)(b) = 1.54815 (E[b]·E[c·X_SLA] would give 1.531875).

**TV-02-11 Multishot and beams (E-2.1 to E-2.3)**

| Case | Inputs | Output |
|---|---|---|
| Lex | MS0 1, ΣMS 1.8 | MS 2.8; P(2) 0.2, P(3) 0.8; E[n_pel²] 8.0 |
| Hek + Hell's Chamber | MS0 7, ΣMS 1.2 | MS 15.4; P(15) 0.6, P(16) 0.4 |
| riven curse | MS0 1, ΣMS −0.6 | 1 (floor); with Split Chamber (ΣMS 0.3): 1.3 |
| Acuity | MS0 1, ΣMS 0.9, ms_lock | 1 |
| Phage + Hell's Chamber (BP-17 = MS0 − 1) | MS0 7, MS_s 6, ΣMS 1.2 | MS 14.2 (`W:Phage`); with MS_s = 7 it would be 15.4 |
| Phantasma beam + Hell's Chamber (BP-17 = MS0 − 1) | MS0 6, MS_s 5, ΣMS 1.2 | MS 12.0 (`W:Phantasma`) |
| Phantasma Prime beam + Hell's Chamber (default, OQ-235) | MS0 6, MS_s 6, ΣMS 1.2 | MS 13.2 (alternative 12.0) |
| base addition | MS0 1, MS0+ 0.25, ΣMS 1.2 | 2.75 |
| speargun throw | MS0 1, ΣMS 0.9, ms_applies false | 1 |
| Coda Bassocyst "Alt-Fire" + Hell's Chamber (`no_multishot`) | data `Multishot` 6, ΣMS 1.2 | 1 (read as pellets it would be 13.2) |
| riven curse on innate multishot | MS0 2, ΣMS −0.6 | 1 (floor; not 0.8) |
| base addition under Acuity | MS0 1, MS0+ 0.25, ΣMS 1.2, ms_lock | 1 |
| launcher child (Tonkor + Split Chamber) | MS0 1, ΣMS 0.9; child "Grenade Explosion" | grenades 1.9 per shot; explosions 1.9 per shot (child draws no multishot; not 3.61) |
| hitscan explosion child | parent MS 1.9; child K_c 1 | 1 explosion per shot |
| multishot-generated pellets | MS 1.9 | E[n_pel − 1] = 0.9 |
| Torid Final Fusillade (Decision OQ-230) | MS0 1, MS0+ 3 on the last shot, ΣMS 0.9 | last shot 7.6 (alternative reading 4.9); other shots 1.9 |
| Torid Plentiful Mayhem, Incarnon form (Decision OQ-230) | MS0 1, ΣMS 0.9 | ΣMS' 1.44, MS 2.44 (alternative reading 3.04) |
| Amprex beam | MS 2.5, SC 0.4 | b 2 or 3 (0.5 each); SC_tick 0.8 / 1.2; E[b] 2.5; E[b²] 6.5; E[procs per tick] 1.0; E[b·procs] 2.6 |

**TV-02-12 Secondary Encumber (E-2.17)**

MS 1.9, SC 0.5, no forced procs, c_enc 0.24: a = 0.12, P_enc = 1 − (0.1 × 0.88 + 0.9 × 0.88²) = 0.21504; per type
0.0165415385. Integer-pellet check (wiki formula, 2 pellets): 0.2256. MS 1, SC 2.0: 0.24. MS 7, SC 0.107: 0.166489026.

| Case | Inputs | Output |
|---|---|---|
| ragdolled target | MS 1, SC 0.5, w_IMP 0.4, no forced procs | π_any = 1 − Γ(0.4) = 0.3, P_enc = 0.072 (not ragdolled: 0.12) |
| every type immune | SC 0.5, Imm = all | π_any = 0, P_enc = 0 |
| forced proc only | SC 0, one non-immune forced IMP | π_any = 1, P_enc = 0.24 |
| launcher, zero-delay explosion in the same proc event | MS 1; pellet SC 0.5 (a 0.12), explosion SC 0.3 (a 0.072) | P_enc,e = 1 − 0.88 × 0.928 = 0.18336; e_pellet 0.12, e_explosion 0.06336 |
| the same with a delayed explosion (two proc events) | as above | expected Encumber procs per shot 0.12 + 0.072 = 0.192 |
| MS 1.9 launcher, zero-delay explosions | as above, MS 1.9 | P_enc,e = 1 − (0.1 × 0.81664 + 0.9 × 0.81664²) = 0.31812519936 (without explosions: 0.21504) |

**TV-02-13 Target-state averaging of crit (E-2.9, CD-13)**

CC without Puncture 0.9, punc_cc(n) = 0.05·n with n = min(N, 5), N ~ Poisson(2); p_vig 0.3; CDM0 2.0 quantized, no mods,
h 1. P(n) = 0.1353352832, 0.2706705665, 0.2706705665, 0.1804470443, 0.0902235222, 0.0526530173 (n = 0 ... 5);
E[n] = 1.97751200771565. E[k] = 1.290755483391586 (distribution) vs 1.2985382805015173 if evaluated at E[n];
E[c] = 2.291386042832549 vs 2.2991726419919454.

**TV-02-14 Cold placement and Melee Doughty (E-2.5, E-2.5a)**

- Kunai: CDM0 1.6 (code 205, Q 1.6019536256790161), Primed Target Cracker 1.1, 9 Cold stacks (cold_cd 0.5): CDM =
  3.864102613925934; tier 2 factor 6.728205227851868 (wiki without quantization: 3.86 and 6.72).
- Paris (CDM0 2.0) with cold_cd 0.5: tier 1 2.500488519668579, tier 2 4.000977039337158 (wiki 2.5 / 4.0).
- Paris radial instance on the same target: Cold is excluded (rad_i' = 0), tier 1 2.000488519668579.
- Melee Doughty, data-driven (Destreza Prime, Auger Strike +1.80 from the data, Drifting Contact, Weeping Wounds at 12×):
  share 119 × 2.8 / 384.2 = 0.8672566371681416; SC_w = 0.2 × (1 + 0.4 + 0.4 × 11) = 1.16; raw 10.060176991150442 →
  doughty 10.1 (wiki +10.1).
- Melee Doughty, formula vector with literal inputs (PUN bonus 1.20, the value of Auger Strike before Update 45): share
  119 × 2.2 / 312.8 = 0.8369565217391305; same SC_w; raw 9.708695652173915 → doughty 9.7. Cap: share 1.0, SC_w 6.0 → raw
  60.0 → doughty 50.
- Melee Doughty with a negative physical type (AC-57), SC_w 1.16: r = IMP −0.06, PUN 0.50, SLA 0.40 → share 0.50 / 0.90
  = 0.5555555555555556, raw 6.444444444444444 → doughty 6.4 (unclamped: share 0.5952, 6.9). r = IMP 0.40, PUN −0.10, SLA
  0.50 → share 0, doughty 0 (unclamped: −1.45). Puncture merged into Marrow (r_PUN = 0): doughty 0 (IGT-10).

**TV-02-15 Conditional base crit multiplier (E-2.5, D-201)**

CDM0 2.0, Prelude of Might X 3.4, threshold 0.5. Instance CC 0.45: x32 = 5.400000095367432, code 691, Q =
5.399755954742432. Instance CC 0.55: code 256, Q = 2.000488519668579. Instance CC exactly 0.50: strict condition fails,
Q = 2.000488519668579. At CC 1.2 the perk is off whatever the tier roll gives. Furis Incarnon (θ_P 0.40, X 3.0) on CDM0
2.0: CC 0.39 → x32 5.0, code 640, Q = 5.001221179962158; CC 0.40 and CC 0.45 → Q = 2.000488519668579 (a global 0.50
threshold would wrongly give 5.0012 at CC 0.45).

**TV-02-16 Worked example of section 5**: body E[c] 2.020322423, head E[c] 6.617547630, head Part × E[c]
54.594767950, body per shot without Acuity 3.838612604.

**TV-02-17 Stealth c_0 in the EV forms (E-2.8)**: melee stealth hit, SDB 7 (rank 30), CC 0.3, CDM 4.401074743270875,
h 1: E[c] = 8 + 0.3 × 3.401074743270875 = 9.020322422981263; C1 = E[c] − 0.7 × 8 = 3.420322422981263.

**TV-02-18 Prelude of Might through the target-state average (E-2.9)**: Braton Incarnon, θ_P 0.50, X 3.4, CDM0 2.0, no
mods, h 1, p_vig 0; CC without Puncture 0.40, punc_cc(n) = 0.05·n, n = min(N, 5), N ~ Poisson(2) (P(n) as TV-02-13).
CC(n) = 0.40, 0.45 (Prelude: Q 5.399755954742432), 0.50 (strict: no Prelude, Q 2.000488519668579), 0.55, 0.60, 0.65.
E[c] = 2.097172378388273 (distribution) vs 3.1949308934730523 if evaluated at E[n] = 1.97751200771565 (CC 0.4989 <
0.5, Prelude on): +52.3 %. E[k] = 0.49887560038578255.

**TV-02-19 Tier-dependent multiplier (E-2.19)**: Devouring Attrition (Phenmor, Laetum) or Devastating Attrition
(Felarx), EV factor g(0) = 11, g(k ≥ 1) = 1; CC 0.3, CDM 4.401074743270875, h 1: C1 = 1.3203224229812627; E[c·g] = 0.7 ×
11 + 1.3203224229812627 = 9.020322422981263 (E[c]·E[g] = 2.020322422981263 × 8.0 = 16.162579383850098 would be wrong).

**TV-02-20 Archon Continuity, Archon Vitality, Primary Debilitate (E-2.17a, E-2.17b)**

| Case | Inputs | Output |
|---|---|---|
| Continuity, exalted weapon | SC 0.5, w_TOX 0.3, w_COR 0.2, no forced procs, no Encumber | A_TOX 0.15 → +0.15 COR per instance; A_COR 0.1 before, A_{TOX,COR} = 1 − Γ(0.5) = 0.25 after |
| the same at SC 1.5 | Γ(z) = 0.5z + 0.5z² | A_TOX 0.405 (one extra COR, not two, when two TOX procs land); A_COR after 0.625 |
| Continuity on a non-exalted weapon | as above | no extra COR (D-204) |
| Vitality, exalted weapon | instance with 3 HEA procs | exactly one extra HEA |
| Debilitate, one qualifying type | Braton Prime weights (00 §3.8), SC 0.26, target at 10 COR stacks, p_deb 1.0 | A_COR 0.167556; extra ELE 0.083778 and extra TOX 0.083778 per pellet |
| Debilitate, below 10 stacks | target at 9 COR stacks | nothing |
| Debilitate with Rend | Braton Prime, Sawtooth Clip and Sensate Rounds (w_REN 77/90), SC 0.26, target at 10 REN stacks, p_deb 1.0 | A_REN 0.2224444444; extra SLA 0.1112222222 and extra TAU 0.1112222222 per pellet |
| Debilitate with Marrow, or on a target limited to 4 stacks | 8 MAR stacks; 4 COR stacks | nothing |

**TV-02-21 Any-proc probability with Encumber (E-2.18)**

- Per-pellet inputs of TV-02-10 with w_MAG 0.2, target marked (p_ST 0.75), p_W 0.35, Secondary Encumber c_enc 0.24,
  MS 1 (r = 1, ε_SLA = ε_MAG = 0.24/13 = 0.0184615385; e_i = 0.24 × 0.3 = 0.072, e_SLA = 0.072/13): q0_SLA = 0.928,
  qnD = Γ(0) = 0.7; A_SLA =
  1 − 0.85 × 0.25 × (0.928 − 0.0184615385 × 0.228) = 0.8036944615; A_MAG = 1 − (0.898 − 0.0184615385 × 0.198) =
  0.1056553846; E[N_SLA] = 0.03 + 0.1857 + 0.5916 + 0.072/13 = 0.8128384615.
- Correlation check (illustrative c_enc 1.0, outside the arcane's range, so the effect is visible): SC 0.3, w as above,
  p_HM 0, no Seeking Talons, p_IB 0.35: A_SLA exact = 0.0895384615; the plain product
  `1 − (Γ(0.9) − p_IB·π_IB)·(1 − c_enc·π_any/13)` = 0.0934153846 is wrong. Ragdolled target: q¬D = Γ(0.4) − 0.35 ×
  (Γ(0.4) − Γ(0)) = 0.778, A_SLA = 0.0835384615.

**TV-02-22 Monte Carlo cross-check of the EV forms of section 4.7**

The engine's MC evaluator, run on single instances (MS 1, non-beam) with the inputs of TV-02-21 (first bullet), MUST
give means within 4 standard errors (N ≥ 10⁶ instances) of the EV values: E[X_SLA] 0.1857, E[c·X_SLA] 0.5151, E[x_ST]
0.5916, E[c·x_ST] 1.0788, E[x_W] 0.042, A_SLA 0.8036944615, A_MAG 0.1056553846, E[N_SLA] 0.8128384615, P_enc 0.072;
on a ragdolled target A_SLA 0.8033884615 and P_enc 0.0432 (the other values unchanged). On the beam case of TV-02-10:
E[X_SLA] 0.23925, E[b·c·X_SLA] 1.54815. On the correlation case of TV-02-21: A_SLA 0.0895384615 (ragdolled
0.0835384615). Reference run for this review (numpy, 4·10⁶ to 4·10⁷ instances): 0.185854, 0.515445, 0.591143,
1.077571, 0.042061, 0.803543, 0.105744, 0.812844, 0.072069; beam 0.239243, 1.548413; correlation 0.089554,
ragdolled 0.083498. All within the tolerance.

**TV-02-24 Crit-disabled part and object target (E-2.6, E-2.13; Decision OQ-233)**

- Scaldra TI-92 turret (P 0.667, `crit_disabled`), crit inputs of TV-02-02 (CC 1.2, CDM 4.401074743270875): k = 0,
  P(k ≥ 1) = 0, E[k] = 0, E[c] = 1, C1 = 0, Part × E[c] = 0.667 (the same with an illustrative π_p = 1). Procs are
  unaffected; with the per-pellet proc inputs of TV-02-10 (SC 0.3, w_IMP 0.4, w_SLA 0.1, p_HM 0.3, p_IB 0.35):
  E[X_SLA] = p_IB·π_IB = 0.042 (on a part that can crit, P_c = 1: 0.3294).
- Object target (`is_object`), same inputs plus one forced IMP and Secondary Encumber: E[c] = 1; E[N_s] = 0, A_s = 0,
  φ_IMP = 0, π_any = 0, P_enc = 0, E[X_SLA] = 0.

**TV-02-25 Ragdoll state in EV (E-2.13a)**

Two pellets per shot (MS 2.0), SC 0.5 per pellet, w_IMP 0.4, no forced procs, c_enc 0.24, ρ_RAG = 0.5 at the event.
RAG = 0: a_enc = 0.12, P_enc = 0.2256, A_IMP = 0.2 per pellet, P(≥ 1 IMP delivered by the shot) = 0.36. RAG = 1:
a_enc = 0.072, P_enc = 0.138816, A_IMP = 0. Event mixture: P_enc = 0.182208, P(≥ 1 IMP by the shot) = 0.18, E[N_IMP]
= 0.1 per pellet. Mixing per instance before the product (wrong): a_enc 0.096 gives P_enc 0.182784, A_IMP 0.1 gives
0.19. Monte Carlo with one RAG draw per shot (4·10⁶ shots): 0.182099 and 0.179838.

**TV-02-26 Random-type and chance forced procs (E-2.20)**

One instance (MS 1, non-beam, not ragdolled, nothing immune), SC 0.5 (Γ(z) = 0.5 + 0.5z), p_HM 0, no Seeking Talons.

| Case | Inputs | Output |
|---|---|---|
| Amanata Pressure, qualifying heavy instance, no Internal Bleeding | w_IMP 0.2, w_SLA 0.3, other 0.5 | E[N_SLA] = 0.15 + 1/13 = 0.2269230769; A_SLA = 1 − 0.85 × 12/13 = 0.2153846154 |
| the same with Internal Bleeding (p_IB 0.35, FR ≥ 2.5) | outcome IMP (1/13): π_IB = Γ(0.7) = 0.85; outcome SLA (1/13): π_IB = 0; other 11/13: π_IB = Γ(0.7) − Γ(0.5) = 0.10 | E[x_IB] = 0.35 × (0.85 + 11 × 0.10)/13 = 0.0525 (ignoring the added proc: 0.035); A_SLA = (1 + 0.4475 + 11 × 0.185)/13 = 0.2678846154; E[N_SLA] = 0.2794230769 |
| Prototype Shock Coils without status chance bonuses (SC_aug 0.20), no Encumber | w_ELE 0.3 | E[N_ELE] = 0.15 + 0.20 = 0.35; A_ELE = 1 − 0.85 × 0.8 = 0.32 |
| the same with Secondary Encumber (c_enc 0.24) | ω = 1; outcome ELE (0.2): A_ELE = 1, π_any = 1; outcome none (0.8): π_any = 1 − Γ(0) = 0.5, ε_ELE = 0.24/13, 1 − A_ELE = Γ(0.7) − ε_ELE·(Γ(0.7) − Γ(0)) | π_any = 0.6; P_enc = 0.144; A_ELE = 0.3251692308; E[N_ELE] = 0.35 + 0.144/13 = 0.3610769231 |

Monte Carlo (numpy, 4·10⁶ instances): E[x_IB] 0.052591, A_SLA 0.268065, E[N_SLA] 0.279632; with Encumber A_ELE
0.324876, E[N_ELE] 0.360606, P_enc 0.143853. All within 2 standard errors.

**TV-02-27 Donor pellets (E-2.2a, fields BP-18 and BP-19)**

- Latron Prime "Incarnon Form", direct hit and explosion together, Evolution II flat +6 on both attacks, no other mods,
  h 1, no falloff. Own pellet: 202 damage, CC 0.44, CDM0 3.4 (Q 3.3992674350738525), mean 415.246889629. Donor pellet:
  142 damage, CC 0.32, CDM0 3.0 (Q 3.000732660293579), mean 232.913292084. Mean damage per shot:

  | MS | E[n_gen] | donor (default) | every pellet with the Prime's stats (BP-19 = own) | own / donor |
  |---|---|---|---|---|
  | 1.9 | 0.9 | 624.868852505 (625) | 788.969090296 (789) | 1.26 |
  | 2.2 | 1.2 | 694.742840130 (695) | 913.543157185 (914) | 1.31 |
  | 3.0 | 2.0 | 881.073473797 (881) | 1245.740668888 (1,246) | 1.41 |

- Tenet Detron "Normal Attack" with ΣMS 1.2: MS = 22, 10 own pellets and 12 donor pellets; unmodded expected rolled
  procs per shot 10 × 0.10 + 12 × 0.09 = 2.08. At ΣMS 0, and with an Acuity mod, no donor pellet exists. With ΣMS −0.35
  (riven curse) MS = 6.5 and n_gen = 0. Damage with Condition Overload: `04`.

**TV-02-28 Flashing Bleed (E-2.15)**

p_FB 0.50, SC 1.5, w_IMP 0.4, w_SLA 0.1 (Γ(0.9) = 0.855, Γ(0.5) = 0.375, π_IB = 0.48), no forced procs:

| Case | E[x_FB] | A_SLA | E[N_SLA] |
|---|---|---|---|
| no Seeking Talons | 0.24 (rolled per Impact proc, without the Slash condition, it would be 0.30) | 1 − (0.855 − 0.24) = 0.385 | 0.15 + 0.24 = 0.39 |
| target marked, p_ST 0.75 | 0.5 × 0.25 × 0.48 = 0.06 | 1 − 0.25 × 0.615 = 0.84625 | 0.15 + 0.64125 + 0.06 = 0.85125 |
| stance hit with a forced Slash | 0 | 1 | 1.15 |

Monte Carlo (numpy, 4·10⁶ hits): E[x_FB] 0.24006 and 0.05987, A_SLA 0.38529 and 0.84628.

**TV-02-29 Melee Scourge (E-2.20)**

p_MS 0.15, m_MS 7, M < 6, SC 0.5 (Γ(z) = 0.5 + 0.5z), w_IMP 0.2, w_SLA 0.3, nothing immune, no Seeking Talons. On
success: P(≥ 1 of a given type) = 1 − (12/13)⁷ = 0.4289616757; P(IMP and no SLA among the draws) = (12/13)⁷ − (11/13)⁷ =
0.2604784588.

| Case | Output |
|---|---|
| any type s | E[x_aug,s] = 0.15 × 7/13 = 0.0807692308 |
| without Flashing Bleed | A_SLA = 1 − 0.85 × (0.85 + 0.15 × 0.5710383243) = 0.2046926137; E[N_SLA] = 0.2307692308 |
| with Flashing Bleed 0.50 | P(I and no SLA) 0.10 (no success), 0.85 × 0.5710383243 − 0.75 × 0.3105598655 = 0.2524626765 (success); E[x_FB] = 0.0614347007; A_SLA = 0.2661273144; E[N_SLA] = 0.2922039315 |
| M = 6 | no effect |

Monte Carlo (numpy, 4·10⁶ hits): A_SLA 0.20488 and 0.26617, E[x_FB] 0.06130, E[N_SLA] 0.29219.

**TV-02-30 Prototype Shock Coils with status chance bonuses (E-2.20)**

EFV-8 Mars Normal Attack (IMP 20, PUN 55, SC0 0.17) with the mod's own Electricity +0.90 as only element: q IMP 9, PUN 23,
ELE 29 (/32), w_ELE = 29/61. One pellet, ΣSC_rel 2.0, ΣSC_abs 0; the Tau stacks come from another weapon.

| Tau stacks | SC | SC_aug | E[N_ELE] | A_ELE |
|---|---|---|---|---|
| 0 | 0.51 | 0.60 (a fixed chance would be 0.20) | 0.8424590164 | 0.6969836066 |
| 5 | 0.765 | 0.90 | 1.2636885246 | 0.9363688525 |
| 10 | 1.02 | 1.20 (one proc, a second with 0.20) | 1.6849180328 | 1 |

---

## Review notes

Two verifiers reviewed the draft (35 issues, some reported by both). Every issue was checked against the sources and applied; the notes below
record where the applied fix departs from the fix a verifier proposed, and why.

- Child multishot: `ms_applies` is not derived from `ShotType = "Thrown"` as proposed, because speargun throws are
  `ShotType = "Projectile"` in the data (`M:Weapons` primary L319-335); a hand flag identifies them (E-2.1, section 4.10).
- A_s from all sources: the proposed product `(Γ(1 − w_SLA) − p_IB·π_IB)·(1 − p_HM·P_c)·(1 − p_ST)·(1 − e_SLA,j)` treats
  Encumber as independent of the rolled procs, which it is not (Encumber needs a delivered status); E-2.18 uses the
  exact form with the term qnD, checked by Monte Carlo (TV-02-21, TV-02-22).
- D-014 compat: the proposed `Part·c_k + abs + ...` omits that the inspiration's Deadhead-type factor `ta` multiplies the
  absolute terms and Cold too (JS L10860-10864); the emulation is `Part_B·M_son·[(Part_A·c'_k + abs + doughty)·(1 + x) +
  cold]` (TV-02-23).
- Detect Vulnerability per-rank factor: its stats table writes "+150 % ... +275 %" while its notes say "2.75x damage" at
  max rank; the factor is read as 1.5 ... 2.75 (notes), with the value owned by `04`.
- Archon Continuity and Vitality are assigned to this document (proc-triggered procs on weapon instances, E-2.17a), not
  to `04`.
- Deviations from 00: instead of leaving 00's forms normative, section 8.1 makes this document's forms normative until the
  manager rules, because each is backed by a higher-precedence source or an exact probability argument.


Second review (three critics; three issues on this document, all checked against the sources and applied):

- Ragdoll: the state is consumed from `03` E-3.13 instead of being dormant. The proposed "P(RAG) for δ_rag" is not
  substituted into Γ: RAG is shared by every instance of a proc event, so E-2.13a mixes whole events (TV-02-25).
  ρ_RAG itself is `08`'s (defined since as `08` E-8.27).
- Zymos: the flag is `radial_parent_part`; it swaps the part record (P, h, `tier_add`, `crit_disabled`, `status_ok`)
  only, so ΣHS, ΣWP and weak spots follow the radial rules (Decision, `06` OQ-625).
- `05` flags: applied as proposed (χ_i, ς_i, `wp_bonus_ok`); the out-of-scope bullet that excluded objects and
  non-body hitboxes contradicted `05` and was narrowed to objects that are not the target.

Follow-up round (2026-11-24), applying what the round-1 revisions of other documents asked of this one:

- `00`: every former deviation V-1 to V-9 was checked against 00 as it stands and found adopted (section 8.1 lists
  where); the "deviation from 00" markers are removed and OQ-201, -202, -203, -217, -223, -225 and -229 are closed. The
  §8.1 normative override of the first review note is void. Checked against 00 E-7 (body and radial branches, h, ΣHS
  on headshot parts only), E-11 and §4.2 (Hunter Munitions and Internal Bleeding EV, C1): no numeric difference. Two
  wording proposals to 00 remain (section 8.1). E-11 uses κ for `co_ms_factor`, so this document's `crit_ok` is now χ_i;
  E-2.18's Encumber product, written r_i like the part record, is now ω_i. E-11's κ on pellets j ≥ 1 of Tenet Detron
  (MS0 10) is the OQ-212 reading `n_pel − 1`; the sentence "no such perk exists on an innate-multishot weapon" was
  wrong and is replaced. T-18 mode `covenant`, T-32, T-38 and T-41 of 00 §6.1 are wired in (E-2.4, E-2.10, E-2.2).
- `03`: the ragdoll state is `03`'s per 00 §7.2, so "provisional owner" is removed (OQ-219, EC-02-57); ρ_RAG is per
  layer view because `03` E-3.13 reads `og_present`. Finisher is crowd-control-only as in `03` §4.2; a recount of every
  proc name in both data modules found no other missing name. Proc events use the CD-14 grid (E-2.17).
- `04`: the exclusion rule for uncatalogued conditional lines (`04` §5.3) bounds every default rule (section 1,
  EC-02-89). `04` §5.3 also delegates three rolls to this document (Amanata Pressure, Higasa Serration, Prototype Shock
  Coils); they had no rule here, so E-2.20, OQ-234 and TV-02-26 (python3 and a Monte Carlo run) add one. The stale
  remarks on Secondary Enervate's bucket (now sourced in `04`) and on Spiteful Defilement and D-073 are updated.
- Not from a report: `06` §7.5 names this document as owner of Peacemaker's torso-only rule, which it lacked; it is the
  hand flag `torso_only` (section 4.10, EC-02-88).

Consistency round (2026-11-24), one critic, two issues, both checked against `05`, `00`, `03`, `04`, `08` and
`W:Enemy_Body_Parts` and applied:

- `non_body` (`05` §4.3, E-5.24, TV-05-42): E-2.10 gains the branch Part_B = 1 on `non_body` parts (L37 is specific
  to flagged hitboxes and outranks `W:Meticulous_Aim`'s general "anything but a headshot"); wp_i, h, π_p and crits
  follow the part; radial rows are unaffected. EC-02-90, two TV-02-05 rows (python3) and a wording proposal for 00
  E-7 (§8.1) are added.
- Stale statements: OQ-219 and the ρ_RAG references cite `08` E-8.27; EC-02-76 gives ordinary bosses only Cold and
  Blast 4 (CD-07, `03` E-3.2); EC-02-40 defers CO on radial damage to 00 E-11 and `04` §2.5 instead of "no CO".

Tail round (2026-11-24), one issue, checked against 00 E-7, §2.4 `headcrit`, T-03, §4.1 and 00's "Tail round" review
notes and applied:

- 00 adopted the three §8.1 wording proposals (`non_body` Part_B = 1, `radial_parent_part`, `torso_only`, overguard
  ragdoll immunity in the layer views). The section 4.5 paragraph on E-7 now lists those branches as 00's and keeps
  two refinements (`wp_bonus_ok = false`, the radial spot rule); §8.1 records the adoption and has no open proposal.

Update 45 round (2026-12-30), ticket SPEC-02, one line per cluster; the evidence is in the register and in the findings
it names. Wiki pages were read on that day, from the cache or live.

- AC-02: E-2.13 has BIN, MAR and REN and reads q_t after the Tau step `01` E-1.16; §4.7.2, forced physical procs stay
  physical.
- AC-03: §4.7.1 and §4.7.2, 21 status types, at most 20 at once, proc-name mapping; §4.7.3, a merged Impact or Slash share
  triggers and blocks nothing.
- AC-05: §4.3 and TV-02-14, the data-driven Melee Doughty vector (10.1) beside the old one with literal inputs. No other
  vector of this document uses a physical mod value.
- AC-20: E-2.4 names the caps 5, 6 and 7 behind `punc_cc`; TV-02-06.
- AC-29: §4.2, §4.3, §4.5, §4.6 name the Update 45 sources; E-2.20 has the roll of Melee Scourge (TV-02-29).
- AC-36: §4.9 and E-2.19, Felarx "Devastating Attrition".
- AC-37: EC-02-79, Cascadia Empowered.
- AC-40: §4.2, Hata-Satya with its cap.
- AC-56: E-2.13 and 00 E-9 agree (clamp at 0; TRU, FIN and CIN without weight); a note and a vector for negative types.
- AC-57: E-2.5a, clamped share; TV-02-14; OQ-209.
- AC-58: §4.5, E-2.10, EC-02-40, EC-02-41: plain Ignis is on the 1× list, Ignis Wraith is not; BP-05.
- AC-64: κ is gone; E-2.2a, donor record of Tenet Detron; EC-02-10; OQ-212.
- AC-87: Knell's status bonus in ΣSC_abs, its crit bonus sourced in ΣCD_abs.
- AC-89: E-2.1 reads BP-17; Phage and Phantasma; TV-02-11; OQ-235.
- AC-117: §4.1, EC-02-05: the blasts of four beams are not modelled; OQ-237.
- AC-119: OQ-205, OQ-206, OQ-209; EC-02-44 points to `03` §9.3 (00 OQ-025 is decided).
- AC-120: §4.5 cites the 1× list by its new section.
- AC-132: §2, §4.2, the three modes of T-18.
- AC-140: §4.5, Seek +0.75·Str; Biting Frost in §4.2 and §4.3. The other parts are `04`'s.
- AC-146: E-2.5a reads r_PUN after the Tau step; Galariak Prime's list of valid statuses in §4.2 (OQ-245).
- AC-161: §4.5, Nunchasa, Sporelacer and Coda Bassocyst. The last two differ from the general 1× rule by their own
  pages, so section 4.10 has `one_x_variant`.
- AC-168: OQ-220 mostly closed; E-2.11b.
- AC-173: E-2.2a, donor record of Latron Prime's Incarnon form; TV-02-27; OQ-238.
- AC-174: E-2.11a (BP-29), §4.6, EC-02-21; TV-02-07; OQ-240.
- AC-177: §4.7.2 and §4.10, forced Impact on every Lex and Latron form.
- AC-179: E-2.3 reads BP-15; Boar; OQ-236.
- AC-186: note at E-2.5; no change of the rule.
- AC-189: E-2.15, Flashing Bleed; EC-02-91; TV-02-28; OQ-241.
- AC-190: §4.2, §4.6, lines of an evolution table.
- NF-5: E-2.4 reads BP-24, Zymos; OQ-239. The page and the WFCD list also say that critical damage bonuses apply twice
  on the spores; no behaviour field covers that, so it is recorded in OQ-239 and not applied.
- Design (document 10 §8): BP-05, BP-15, BP-17, BP-18, BP-19, BP-24, BP-26 and BP-29 are read where section 2 says; entry
  `second_slash` of T-44 in OQ-204 and D-205.
- AC-01 for this document: the rows of sections 7 and 8.2 that cite a patch number are D-011 (44.1.1), D-209 (U32),
  OQ-201 (U40) and OQ-202 (U44). They were compared with the Update 45 page, its hotfix notes up to 45.0.5.1 and the
  current pages (`W:Riven_Mods`, `W:Enemy_Body_Parts`, `W:Piercing_Navigator`, `W:Sonar`). Update 45 changes none of
  them.
- Inspiration parity removed: the `Compat` cells of section 7, T-21 with its branch in E-2.4, TV-02-23, the compat
  values of TV-02-10 and TV-02-15, the rows D-017, D-018 and D-206, and the bullet on D-047 in section 6. Hooks that had
  no game source got one or went: `ifMaxStatSlash` is Coda Motovore's trait (D-207), `disableBodyCrit` is Sicarus
  "King's Gambit" (EC-02-78), `critFlatChancePerStatuses` is Galariak Prime's passive, `noIncrStatus` is the flag
  `sc_locked` (EC-02-50).
- Not applied in that ticket: Bind and Rend as triggers of Primary Debilitate (E-2.17b) and the scaling of Prototype Shock
  Coils with status chance (E-2.20). They come from research round three; ticket SPEC-11a wrote them (below).

Review of ticket SPEC-02 (2026-12-30), six issues, each checked against the page it cites and applied:

- Section 4.8 has its nested list back; the first commit had reflowed it into one paragraph.
- Coda Bassocyst "Alt-Fire" takes no multishot, no Puncture or Cold crit terms and no Seeking Talons: flags
  `no_multishot`, `no_target_crit` and `no_talons`, EC-02-93, OQ-244, TV-02-11.
- King's Gambit and Crystallize: the proposed exempt addend is not used. `W:Crystallize` says that its 300 % ignores every
  other modifier, and `04` §5.6 has it as a set value, so it left ΣCC_abs and is CC_set in E-2.4. The Charm floor does not
  lift the ×0 (OQ-243); TV-02-06.
- E-2.11b cites the Vectis page; OQ-220 is narrowed to Cestra and the Puncture stacks.
- Melee Scourge: the triggers by Blast proc damage and Xata's Whisper are named as not modelled (E-2.20, OQ-241).
- Galariak Prime: the closed list of statuses, without Blast (OQ-245).

Open questions checked (2026-12-30), ticket SPEC-11a, from research round three
(`research/findings/round3-open-questions-00-03.md`); every cited page was opened again on that day:

- 45 questions: 13 answered and closed (7 of them already on 2026-11-24, two of these are choices of our user interface),
  19 testable (the row names the test), 3 change no result (OQ-206, OQ-215, OQ-222), 10 unanswerable from the pages, each
  with the size of the uncertainty (OQ-205, OQ-208, OQ-209, OQ-211, OQ-212, OQ-214, OQ-218, OQ-231, OQ-233, OQ-234). A
  question with several parts is counted once, by the part that is still open. OQ-235 to OQ-245 are newer than the
  research; their pages were read again and say what the rows say.
- Rules changed: the chance of Prototype Shock Coils scales with status chance (R3-QA-03; E-2.20, TV-02-30); Bind and
  Rend trigger Primary Debilitate, Marrow and capped bosses do not (R3-QA-10; E-2.17b, TV-02-20); Proton Snap's status
  chance is flat, and a stance's status multiplier, which E-2.11 now has as M_sc,st, does not multiply it (R3-QA-11;
  §4.6, EC-02-53, TV-02-07); a Detect Vulnerability spot stays out of DoTs (R3-QA-01; §4.5);
  `status_dur_flat` of §4.10 (R3-QA-09).
- Marks removed (R3-QA-15): OQ-018, OQ-204, OQ-209 (bucket and share), OQ-210, OQ-213, OQ-221, OQ-228.
- Decisions without a question that the research looked at and that stay: Shotgun Vendetta adds to other multishot
  (its page is silent; `W:Calculating_Bonuses` §Percent Bonuses, rev 2839216, says that bonuses of one kind add);
  Secondary Cryogenic once per instance with Puncture (its page, rev 2791798, does not say).
