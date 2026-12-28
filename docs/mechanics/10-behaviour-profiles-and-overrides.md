Status: reviewed (design, 2026-12-28; one review pass; not yet applied to 00 section 6.1 or the architecture documents)

# Damage-calculation spec, part 10: behaviour profiles and overrides

How warframe-dps decides, per weapon and per attack, which variant of a damage rule applies, how the user sees that
decision, and how the user changes it.

This is a design document. It follows the template of 00 §0.4 where that fits; sections 7 and 8 (user interface, changes
to other documents) replace the worked examples and test vectors. Nothing here is implemented yet.

**Citation keys.** `CO`, `WB`, `FB`, `RG`, `ML`, `DP`, `DE`, `GC` are the eight audit files of 2026-12-28
(`research/findings/audit-2026-12-{co-family, weapon-bonuses, frame-buffs, ranged, melee, direct-pipeline, dot-enemy,
game-changes}.md`). `CO-15` means finding AUD-CO-15; `CO §4 R2` means rule R2 in section 4 of that file. Where a
Verification line changed a finding, the changed form is used. `R-A` to `R-D` are the manager rulings of 2026-12-28:
R-A the baseline moves to Hotfix 45.0.5.1 (separate tickets); R-B where sources are evenly split or silent, the
automatic value is what the spec does today, marked as conflict or guess; R-C beam ramp starts; R-D an "unverifiable"
finding goes to the in-game test list and is not a spec fix.

**Identifiers defined here.** `BP-nn` behaviour-profile field, `SI-nn` scenario-state input, `BI-nn` buff input, `E-10.k`
resolution rule, `OQ-10nn` open question, and one proposed toggle, `T-44`.

---

## 1. Purpose and principles

The game applies the same effect differently on different attacks. Galvanized Aptitude adds on one projectile and
multiplies on the next, and no public data field says which (CO §4, "found none"). The spec handles part of this with
catalogues and the rest with a few global toggles. One global switch cannot fix one weapon without breaking others,
cannot turn CO off or on for one attack, and cannot say which values are guesses (CO-10).

The design has one mechanism, the **behaviour profile**: for each attack a small set of named fields, each resolved to a
value with a recorded reason, each overridable.

1. **Right by default.** An ordinary user picks a weapon and opens nothing.
2. **One mechanism.** A new quirk is a new record, or at most a new field. It is a new toggle only if it does not belong
   to a weapon or an attack.
3. **Every value says where it came from.** The evidence level (3.2) is part of the result, not a comment in the data.
4. **Attention is scarce.** The tool asks the user to look only when the automatic value is a guess or a conflict, and
   only when the alternative changes the result (7.4).
5. **No false certainty.** Under R-B an unsettled behaviour keeps today's rule and is marked. A plausible but unproven
   improvement is offered as the alternative, not applied silently.
6. **Not every exception is a field.** A behaviour becomes a field only if (i) its value is a guess or sources conflict,
   for at least one attack, (ii) it depends on what the player does or where the shot lands, or (iii) it is an in-game
   bug that a hotfix can change. Everything else is record data with no control (2.3).

## 2. The behaviour profile

### 2.1 Structure

A profile entry is `(weapon, attack or whole weapon, field) → value, level, source, alternatives`. "Selects" names the
spec formula that reads the value. "Shown when" is the visibility rule: a field that cannot change the result of the
current build is not shown. The value in **bold** is the fallback when no record, data field or rule answers (3.1 step
6).

### 2.2 Fields

**Condition Overload family and Primary Compression**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-01 | `co_mode` (attack) | **`adding`**, `multiplying`, `none` | behaviour of 00 E-11, 04 E-4.3 | a CO source is equipped (C > 0 possible) | CO-02, CO-03, CO-04, CO-07, CO-09, CO-10, CO-11, CO-12, CO-15; CO §5 TG-1 |
| BP-02 | `co_ratio` (attack, advanced) | number ≥ 0, **1.0** | ρ_co of E-11 and 04 §2.6; not used on `co_ref = fixed` rows until the user sets it | as BP-01 and mode ≠ `none` | CO-03, CO-06, CO-15; CO §5 TG-1 |
| BP-03 | `compression_mode` (attack) | `multiplicative` (04 §3.1, G_F), `additive` (bucket A), **`none`** | which bucket takes Primary Compression's `0.8·R` | Primary Compression is equipped, and the attack has an explosion radius or a row in the page's table | CO-13, WB-13, GC-15 |
| BP-04 | `compression_radius` (attack, advanced) | metres, **the attack's own modded radius** | `R_read`, which replaces `R_mod·eff_a` in 04 §3.1 | as BP-03 | WB-13; WB §3.1 (Quanta, Vectis form, Sporothrix, Simulor, Mausolon) |

Three points on these fields:

- `co_ref`, `co_base_abs`, `co_omit` and `direct_target_only` belong to the record behind BP-01 and are not separate
  controls. When the user forces a mode that differs from the automatic one, the forced mode is the plain form of E-11:
  ρ_co = 1.0 (CO §5 TG-1; the user may then change BP-02), `co_ref = self`, no fixed base, empty `co_omit`.
  `direct_target_only` stays, because it says which target is meant. This is what T-04 does today.
- `co_omit` must also work on `multiplying` rows: the Tenet Agendus disk needs a CO term without the combo multiplier
  (CO-01).
- `compression_mode = none` still gives the ammo efficiency, 0.055 per metre of `0.8·R_mod` at rank 5: it "is always
  granted based on radius lost" (CO-13, WB-13). It gives no radius change on the bugged rows (CO-13). BP-04 does not act
  on this part. For beams it is UNVERIFIED (WB-13).

**Hit location and base damage**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-05 | `headshot_rule` (attack) | direct attacks: **`normal`**, `one_x`; radial attacks: **`body_only`**, `can_headshot` | 02 §4.5 flag, 00 E-7, 06 §9.6 | T-03 is not `body`; never on a `torso_only` or `radial_parent_part` attack (02 §4.10), whose record stands | DP-12, RG-30; DP §3 |
| BP-06 | `incarnon_flat` (attack) | **`applies`**, `does_not_apply`, `once` (once per detonation whatever the stack count; Stug only) | which attacks receive X of 01 E-1.3 | an installed perk gives flat base damage | WB-15, ML-12, ML-33, CO-07 |
| BP-07 | `flat_takes_stance` (weapon) | **`yes`** `S_j·(B + X)`, `no` `S_j·B + X` | 07 E-7.20 | melee, and as BP-06 | ML-02, WB-15 |
| BP-08 | `flat_stage` (weapon, one row per flat source) | **`base`** (inside X), `after_damage_mods` (not multiplied by `1 + A`) | 01 §4.6; the second value needs a new ST-4 term (01 OQ-120) | Secondary Dauntless or Miter's Plentiful Mayhem is active | DP-07, WB §3.2 (Miter) |
| BP-09 | `damage_buckets` (attack) | **`standard`**, `two_bucket`, `single_bucket`, `universal_only`, `melee_only` (`1 + A_m`), `no_base_mods` | `mproj_mode` of 04 §3.4, extended by the last two | melee projectiles and radials, and attacks with a record | CO-01, CO-07, WB-04, ML-04, RG-33, RG-08 |
| BP-10 | `exalted_form` (weapon) | **`m·Str − 1`**, `m·Str` | 01 §4.3, model 2 | Neutralizer, Lizzie, Corecracker | DP-08; DP §5 (OQ-109) |

- BP-06 is recorded per flat line (EffectKey), because one attack can take one line of a perk and not another: Ceramic
  Dagger's daggers miss the +100 and +120 but take the +80 of Breacher's Opportunity (WB-15). The user's override is one
  switch for the attack: `applies` turns every line on, `does_not_apply` turns every line off.
- For the Ignis pair the area damage has no data attack of its own (DP-13), so `can_headshot` has nothing to act on until
  that attack is authored.

**Melee projectiles, slams and combo**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-11 | `projectile_multiplier` (attack) | **`as_data`**, `scaled` (by the strike that launched it) | s_j of 07 table 9-C | the attack is in table 9-C | ML-05, ML-06, ML-33; ML §3 Table B (Vinquibus) |
| BP-12 | `heavy_takes` (attack) | any subset of {combo multiplier, heavy-only damage mods, doubled crit mods, Tennokai bonus}; **{combo multiplier}** | `heavy_combo` and `heavy_bonus` of 07 §9.7, the latter split in three | heavy projectile of table 9-C, except gunblade shots and exalted waves, whose rules 07 §9.5 and §9.8 stay | ML-10, ML-32 |
| BP-13 | `slam_extras` (weapon) | **`off`**, `flat` (Slam Damage and faction only, status chance locked, no CO), `scaled` (S_j·B with the combo multiplier and crits; whether melee damage mods apply is not stated, so they are applied and marked UNVERIFIED) | `Slam`-typed stance entries and unique shockwaves, 07 §7.1, §8.1 | the selected combo or heavy contains one | ML-08, ML-09 |
| BP-14 | `combo_gain` (weapon) | **1 per pellet**, or N points per shot | 07 E-7.13 | gunblades | ML-23 |

**What lands on the target**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-15 | `hits_on_target` (attack) | integer from 0 to the record's maximum, **1** | child instance count of 06 E-6.24 for bounces, repeat explosions, fragments and waves | the record's maximum is above 1 | RG §3 Table 3.D, RG-10, ML-30 |
| BP-16 | `burst_or_direct` (attack) | **`both`**, `direct_only`, `burst_only` | whether a delayed explosion and the direct hit both count, 06 §9.2 | Corinth air burst, Morgha mortar, Kuva Grattler (Atmosphere), Mutalist Cernos cloud | RG §3 Table 3.D; RG §5 TG-RG-05 |
| BP-17 | `multishot_base` (attack) | **MS0**, MS0 − 1 | the base that ΣMS multiplies, 02 E-2.1 | Phage and the Phantasma family | RG-25 |
| BP-18 | `generated_pellets` (weapon) | **all pellets but the first**, only pellets above the innate count | which pellets count as made by multishot, 02 §4.1 (OQ-212) | innate multishot above 1 and a perk or bug that names such pellets | CO-05, DP §5 |
| BP-19 | `extra_pellet_stats` (attack) | **the attack's own**, `donor` (the record's values, below) | replaces κ of 00 E-11 | Tenet Detron | CO-05 |

The `donor` record of Tenet Detron "Normal Attack" holds explicit numbers, because it is not simply Detron's attack:
damage 40, crit chance 4 %, crit multiplier 1.5, status chance **9 %** per pellet (0.90 / 10, not Detron's own 12.86 %),
and a CO base that stays at Tenet Detron's 26. It applies to the pellets that BP-18 selects (j ≥ 10); pellets 0 to 9 are
normal. Whether the progenitor bonus applies to the 40 is unknown (CO-05).

**Firing**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-20 | `gauge_fill` (attack) | `computed` from own hits, `manual` (T-42), **`single_use`** | 06 E-6.14a | gauge-gated attacks | RG-09, GC §3 (Vondar) |
| BP-21 | `aim_state` (firing attack; children follow it) | **follows T-38**, `aimed`, `hip` | `while_aiming` and hip-fire effects, 06 §5.9 | the build has such an effect, or the record fixes the state | RG-27 |
| BP-22 | `trigger_use` (attack) | **`hold`**, short bursts of N shots | spool state at each shot, 06 §7.3, §7.4 | Phenmor form (spools down), Kohm family (single pellets) | RG-12; RG §5 TG-RG-11 |
| BP-23 | `beam_ramp_start` (attack, advanced) | fraction, **0.20** | 06 E-6.15 | held beams, except Onos's form, which has its own ramp (RG-15, record data) | RG-14, R-C |

**Crit, status and state**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-24 | `absolute_crit` (attack) | **once**, twice | how often ΣCC_abs enters 00 E-4 | Zymos homing spores with an absolute crit bonus | WB §3.1 |
| BP-25 | `tau_combination` (attack) | plain Tau, Bind, Marrow, Rend; no fixed fallback, the rule in 3.4 always answers | the new composition step of DP-01 / GC-06 | the build has a Tau bonus | DP-01, GC-06 |
| BP-26 | `tau_self` (weapon) | **`on`**, `off` | whether the weapon's own Tau stacks raise its status chance (`M_sc,t`, 02 E-2.11) | the weapon has a Tau source | DE-01; DE §5, §6 test 14 |
| BP-27 | `incarnon_use` (weapon) | melee: `off`, `on`; guns: **`form_only`**, `full_cycle` (fill, transform, form; always counts the switch time, T-39 acts on `form_only` alone) | melee: 07 §9.10; guns: 06 §6.6 plus the cycle metric of RG-31 | an Incarnon form is available | ML-12, RG-31 |
| BP-28 | `passive_state` (weapon, one row per passive) | off, on, stack count, uptime; **follows T-02** | the passive's effect record (04 §5.12) | the weapon has a passive with a damage or timing effect | RG-01, RG-23, ML-11, ML-19 |

BP-28 is a view, not a second store. A weapon passive is an ordinary effect with a T-02 class, and `conditions.overrides`
already holds a per-effect override (domain-model §9.4). The profile row reads and writes that entry. It also covers
Dread's hit counter (counted, or fixed at ×1, ×2 or ×3), Reconifex's active reload and Tatsu's stored charges.

There are 28 fields. A weapon shows few of them: "Shown when" excludes the rest, and 7.1 folds away the settled ones.

### 2.3 What is not a field

| Kind | Examples | Where it goes |
|---|---|---|
| Decided by data or a rule | child counts, crossbow fire-rate doubling, Lanka, battery delays, the split of kitgun chambers into a direct hit and an explosion (RG-02; RG §5, last paragraph); two hits per Warfan slam (ML-15); weak-point weight, Acuity's multishot lock (DP §5) | the owning document's rule |
| One sourced value, nothing to choose | fixed charge or burst times (RG-28), one deployed field at a time (RG-18), the weapons that borrow a stance (ML-17), multiplicative attack speed (ML-13), the buckets and arcanes Glory's alternate fire ignores beyond BP-09 (RG-33) | record data (3.5), no control |
| A data number on which page and module disagree | Kuva Nukor ammo cost 0.5 or 1 (RG-29), Halikar's bounce explosion (ML-27) | `data/curated/overrides/`, listed in the data report |
| An effect that does not work at all | Lex "Executioner's Dawn", Melee Careen on Shadow Clones (WB §3.1, §3.2); the missing second strike of Azothane's heavy 2 (ML-29) | an effect record tagged as a bug with its date; `conditions.overrides` can force it on |
| Which arcanes an attack can trigger | Coda Bassocyst mites and Phantasma sparks never trigger Shotgun Chipflip, Sporelacer bounces count as one hit (WB §3.1) | record data read by the effect's `hit_unit` |

## 3. Automatic resolution

### 3.1 Precedence

```text
E-10.1  resolve(weapon w, attack a, field f):          the first step that answers wins
  1  user override for (w, a, f)                       → level user
  2  hand-kept record: a file of 3.5, else a reviewed row of 04 §2.14 (BP-01, BP-02)   → the record's level
  3  imported wiki row (3.6): the row for this attack, else the Testing page's entry   → measured or stated
  4  data field that states the value                  → rule
  5  detection rules of 3.4, in their listed order     → the rule's level
  6  fallback default of 2.2                           → guess; situational for BP-15, 16, 20, 22, 27; rule for BP-21,
                                                         which only passes T-38 through
```

The tables of 3.4 list the answers of all steps for a field together. Entries called "record", "row" or "list" belong to
steps 2 and 3 and are read first, wherever they stand in the table; the listed order decides only among the rules of
step 5. A field whose table ends in an "any other" rule never reaches step 6.

This merges the orders the audits propose (CO §5 table; WB §4 "Precedence"; RG §4; DP §4; DE §4). A hand record stands
above an imported row because its job is to correct one: CO page row 82 is mapped onto the wrong attack (CO-02) and the
three Incarnon radial rows carry a wrong ratio (CO-06). An in-game measurement (source rank 1 of 00 §1.4) is a hand
record of level `measured` that cites its file in `research/test-cases/`.

A row of 04 §2.14 has the level `measured`, except: row 202 (computed) and rows 188 and 189 on blades other than Exalted
Umbra Blade are `inferred`. The rows named in CO-01, CO-02, CO-05 and CO-06 (165-166, 82, 114, 11, 14, 148) are wrong
today and must be corrected before the resolver reads them; everything below assumes the corrected rows.

If a hand record and an imported row disagree, the hand record wins and the data report lists the pair. Only a curator
gives a value the level `conflict`; two tables that differ are not enough, because the CO Testing page speaks about whole
weapons and can fit both readings (CO-15, Scourge).

Some automatic values depend on the build: `tau_combination` on the mods, `compression_radius` on radius mods,
`gauge_fill` on hits per second, Noctua's fragments on punch through (RG-10). For these, steps 2 to 5 give a formula, not
a constant, and the engine evaluates it per build.

### 3.2 Evidence levels

| Level | Meaning | Mark in the UI |
|---|---|---|
| `user` | the user chose this value | "set by you" |
| `measured` | an in-game test of ours, or a row of a wiki table of measurements, for this attack, with no page against it | none |
| `stated` | a weapon page, patch note or the CO Testing page says so; no measurement table | none; source on expand |
| `rule` | a data field states it, or a detection rule with no known counterexample on the attacks it covers | none |
| `inferred` | copied from a measured relative, or a rule with known exceptions | "inferred from …" |
| `situational` | no source can know it, because it depends on aim, distance or play | "depends on how you play" |
| `known_bug` | the game deviates from the described or intended behaviour; the value follows the game. Carries the date the bug was last reported and the intended value | "known bug, reported <date>" |
| `guess` | no source states the value for this attack, so the default was applied; or the only source is a note that an audit wants tested before it is trusted (today: Dread's hit counter, RG-01) | warning |
| `conflict` | game sources disagree, or an audit asks for a warning because the inspiration does it differently (Rending Strike, DP §5); the value is the choice of 00 §1.4 or R-B, and the other value is stored as an alternative with its source | warning, both sources named |

Every record or rule of level `guess` or `conflict` names the alternatives worth comparing. Where 3.4 names none, it is
the other value of a two-valued field; for R6 and R7 it is the other of `adding` and `multiplying`.

The user's attention is drawn only for `guess` and `conflict` (7.4). When an override replaces a value of any level, the
row still shows the automatic value and its level.

### 3.3 Known bugs

A `known_bug` value follows the game, as WB §5 proposes ("on (follow the game)"). The record holds `reported` (the date of
the page edit or patch note), `intended` (the value if DE fixes it) and the source. The data report lists every such
record whose date is older than the newest hotfix, so a curator re-checks it. Until then the user can switch the row to
the intended value. No global "ignore bugs" switch is needed.

Current records: Primary Compression on the Trumna family (primary and alt-fire), the Bubonico family's alt-fire and
Shedu gives nothing (edits of 2026-12-21 to 27: CO-13, WB-13, GC-15; intended: `additive` on the Trumna primary,
`multiplicative` on the Bubonico alt-fires and Shedu, as before the bug; the Trumna alt-fire's old row read "both,
merged", so its intended value is unknown and C3 stands in for it); Tenet Detron's extra pellets use Detron stats
(CO-05; intended: the attack's own); Corecracker's alt-fire multiplies CO (DP-08, CO-09; intended: `adding`); Obex's
Evolution II flat does not function (WB-15, one editor's note of 2026-10-28); Ack & Brunt's flat ignores the stance
multiplier (ML-02).

### 3.4 Detection rules

Rules are tried in the order listed for each field. "Accuracy" is quoted only where an audit measured it. Field names are
those of `Module:Weapons/data` unless stated.

**BP-01, BP-02 (CO mode and ratio)**, from CO §4 in its verified order. R1 is steps 2 and 3 of E-10.1, the rest step 5:

| Rule | Predicate | Result, level | Accuracy and known errors |
|---|---|---|---|
| R1 | (weapon, `AttackName`) has a hand record, a catalogue row or, for attacks without either, a tested entry on the Testing page (3.6). " (Atmosphere)" is stripped only if `ShotType` is equal in both records; kitgun grip names are stripped | the row, at its own level | 216 attacks have a catalogue row. The `ShotType` condition matters for 7 archguns (CO-04) |
| R2 | same non-empty `Family`, same `AttackName`, same `ShotType` as a catalogued or tested attack | that attack's mode, `inferred`. Ratio recomputed where R3 or R5 applies, else copied together with `co_ref`, the fixed base and `co_omit` | 225 of 228 tested same-family pairs agree. Never match an empty `Family` (9 guns). Known exceptions: Sporelacer primary against secondary, and Acceltra Prime (ratio not measured, CO-15), which gets a `conflict` record, so R2 never answers for it |
| R0 | melee slam or other melee radial | `none`, `rule` | no known error. Must come before R3 to R5a: 8 slams of Redeemer, Redeemer Prime, Sarpa and Vastilok otherwise match R5 |
| R3 | `ShotType = Projectile`, name contains "Charged" but not "Uncharged" or "Partially", and a sibling projectile of the same form is named "Uncharged …", "Partially Charged …", "Quick Shot", "Burst Shot" or "Normal Shot" | `adding`, ρ = sibling damage / own damage, `inferred` | 15 of 17 catalogued charge ratios. Wrong ratio: Miter, Ballistica Prime. Wrong mode: Cinta, Nataruk, Epitaph, Epitaph Prime, Corvas Prime, Velocitus. R1 or R2 answers first for all of these |
| R4 | `ShotType = Hit-Scan` | `adding` 1.0, `rule` | 247 of 248 tested attacks; the one miss was a spec error (CO-02) |
| R4a | melee strike (stance hit, slide, aerial, heavy; no `ShotType` in the data) | `adding` 1.0 times the stance ratio r_in of 07 E-7.21, `rule` | the melee formula of `W:Condition_Overload` §Notes (04 §2.4). Not one of the CO §4 rules, which let strikes fall to R7 (review note 1) |
| R5 | `ShotType = AoE`, parent (06 E-6.23) is Hit-Scan | `adding`, directly hit target only, ρ = parent / own, `inferred`; Incarnon radials use their own base, ρ = 1 (CO-06) | matches the 16 catalogued attacks; 8 more are uncatalogued. Vulcax AoE is `none`; Zylok shows that the parent ratio is not universal |
| R5a | gun attack, `ShotType = AoE`, `EffectDuration` present, parent is Projectile | embedded cloud: `adding`, parent base, `inferred` | Ferrox and Tenet Ferrox "Attraction Field" are `none`; Torid's cloud multiplies. Both by R1 |
| R5b | any other AoE, or `ShotType = DoT` | `none`, `rule` | no known error |
| R5c | non-radial child projectile of a projectile parent (04 D5a), parent read as the nearest non-AoE ancestor (RG-03) | `adding`, ρ = parent / own, `inferred` | the Phantasma pair multiplies (by R1) |
| R6 | companion weapon (`Slot = Robotic`) and Projectile | `multiplying`, `guess` | 9 of 10 tested; Stinger is the exception |
| R7 | everything else: gun projectiles, thrown and projected melee attacks | `adding` 1.0, `guess` | wrong for about one in three: 89 multiply and 4 are `none` of 275 tested. 26 primary and secondary attacks rest on it today (CO-14) |

On the 539 tested attacks the rules without the catalogue get the mode right for 433 (80 %) as the spec stands, and for
480 (89 %) with R2 and R3, each attack predicted only from its relatives. "Every projectile multiplies" would be worse:
350 of 539 (CO §4).

Hand records for CO that the audits call for. All are `co_mode` unless stated:

| Weapon, attack | Value | Level | Basis |
|---|---|---|---|
| Coda Bubonico (Auto, Burst), Fulmin Prime (Semi-Auto Mode), Trumna Prime (Grenade Impact), Epitaph Prime (both shots), Akarius (Rocket Impact), Coda Catabolyst (both reload impacts), Latron Wraith and Mk1-Paris (Incarnon Form), Onos (Normal Attack) | `multiplying` | `stated` | CO-03 |
| Daikyu, Charged Shot | `adding`, ratio 0.5 | `stated` | CO-03 |
| Tenet Agendus, Energy Disk | `multiplying`, ratio 0.2, `co_omit = {combo}` | `measured` | CO-01 |
| Braton, Burston and Zylok families, Incarnon radial | `adding`, own base, ratio 1.0, direct target only | `measured` | CO-06 |
| Okina pair and Ceramic Dagger "Spectral Dagger", Tatsu pair "Soul Swarm Projectile", Caustacyst "Corrosive Wave" | `multiplying` | `stated` | CO-07; Coda Caustacyst follows by R2 |
| Ack & Brunt "Spectral Axe" | `multiplying`, alternative `none` | `conflict` | the Genesis page against the Testing page (CO-07) |
| Hate "Spectral Blade" | `adding`, alternative `multiplying` | `guess` | the page says CO applies, not how (CO-07); R-B. The two are equal without universal weapon damage |
| Corecracker, Alt-Fire | `multiplying`, intended `adding` | `known_bug` | CO-09, DP-08 |
| Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow …" | `none` | `stated` | CO-09 (Vondar and Grimoire: informal player notes) |
| Grimoire, Normal Attack | `adding` 1.0 | `stated` | CO-09 |
| Scourge pair, primary fire | `adding`, alternative `multiplying` | `conflict` | CO-15, R-B |
| Zenistar, Disc Impact | `adding`, ratio 10.4, alternative `none` | `conflict` | CO-15, ML-32 |
| Castanas pair | `none`, alternative `adding` | `conflict` | CO-15 |
| Mausolon, both radials | `adding` as catalogued, alternative `multiplying` | `conflict` | CO-15 |
| Innodem, Dagger Projectile | `adding`, ratio 2.0, alternative ratio 1.0 | `conflict` | "sometimes doubled" (CO-15) |
| Acceltra Prime, Rocket Impact | `adding`, ratio 1.0, alternative ratio 0.743 | `conflict` | CO-15 |

**BP-03 (Primary Compression mode)**, from CO-13, WB §4 D1 and GC §4:

| Rule | Predicate | Result, level | Accuracy and known errors |
|---|---|---|---|
| C1 | (weapon, attack) is in the page's table (steps 2 and 3 of E-10.1) | the row, `measured`; "Bugged" gives `none`, `known_bug`; "Doesn't Work" gives `none`, `measured` | Arbucep, Kuva Ayanga, Grattler, Cortege and Komorex were entered without a test (GC-15): `stated` |
| C2 | trigger Held; no AoE child; a radial whose own parent is a cluster child (the explosion or contact of a bomblet, 06 §9.1); a radial with `EffectDuration` (cloud or field) | `none`, `rule` | Torid's cloud multiplies (by C1) |
| C3 | AoE child of a Projectile | `multiplicative`, `inferred` | the direction is right on all 72 weapon rows with a known parent (CO-13). It cannot see attacks that get nothing: Enkaus alt-fire, Larkspur (Atmosphere), Proboscis Cernos appendages and the bugged rows, all in C1. Vectis form gets the mode right but reads another radius (BP-04) |
| C4 | AoE child of a Hit-Scan attack | `additive`, `inferred` | right on every additive row; Trumna is bugged (C1) |
| – | parent without a `ShotType` and without a row (for example Cortege, Morgha alt-fire before their hand value of RG-06) | `none`, `guess` | step 6 |

Kitguns: the table's kitgun rows (GC §4) join with the grip name stripped, after the chamber has been split into a
direct hit and an explosion (RG-02). No audit quotes their values, so they are unknown here. A row that names one charge
state answers for that explosion only; the other one, and a chamber without a row, falls to C3 or C4 through its parent.

**Other fields**

| Field | Rule, in order | Level | Accuracy and known errors |
|---|---|---|---|
| BP-04 | record radius (Quanta 0.5 m, Simulor 5.0 m, Mausolon primary while aiming in alt-fire 8.0 m, Vectis headshot explosion reads the embed, Sporothrix without Volatile Variant's +4 m); else own modded radius | `measured`; `rule` | WB-13: 80 % per metre read holds on every table row except Battacor, a page error |
| BP-05 | `ExtraHeadshotDmg = -2` → `one_x` | `rule` | 9 attacks, no known error (DP §4 P-7) |
| | row of the 1× list of `W:Enemy_Body_Parts`, or a record (Athodai Prime alt-fire, Nunchasa alt-fire, both Sporelacer direct hits, Coda Bassocyst alt-fire: DP-12, RG-30) | `stated` | about 15 attacks from the list. Ignis: `one_x`, `conflict`, because its own page says it can headshot. Ignis Wraith: `normal` (DP-12) |
| | radial attack → `body_only`; `torso_only` and `radial_parent_part` attacks (Regulators, Zymos "Headshot Explosion") keep their record of 02 §4.10 and have no row | `rule` | children named "… Headshot …" are headshot-only by name (7 attacks, all right, RG §4 P-13); that is data, not this field |
| | any other direct attack → `normal` | `rule` | the 1× list names the exceptions (DP §4 P-7) |
| BP-06 | spectral projectiles of Ack & Brunt (+150), Hate (+30) and Ceramic Dagger (+100, +120) → `does_not_apply`; Ceramic Dagger's +80 → `applies` to the daggers | `stated` | WB-15, ML-33. Whether the +80 reaches the dagger's explosion is not stated: it follows the dagger, `guess` |
| | Okina pair: daggers → `applies`, melee hits → `does_not_apply`; Stug → `once` | `stated` | WB-15 |
| | Obex → `does_not_apply` | `known_bug` | WB-15 |
| | Destreza → `applies` | `conflict` | the page against DE's 43.0.7 note, which ranks higher (WB-15) |
| | any other attack of the weapon → `applies` | `rule` | none known |
| BP-07 | Ack & Brunt `no`; every other Genesis melee weapon `yes` | `known_bug`; `guess` | the pages of the other weapons are silent (ML-02), so R-B keeps today's rule. See OD-1 |
| BP-08 | Miter Plentiful Mayhem `after_damage_mods`; Secondary Dauntless `base` | `stated`; `guess` | the Dauntless page has no notes (DP-07) |
| BP-09 | melee `AttackName` starts with "Spectral" → `universal_only` | `stated` | 4 weapon families, 5 records, all confirmed by their pages (WB §4 D2) |
| | records: Tenet Agendus and Tenet Grigori disks, Tatsu souls, Caustacyst pair "Corrosive Wave" → `universal_only`; "Corrosive Pool" → `melee_only`; Exodia Epidemic, Wolf Sledge → `single_bucket`; Glory alternate fire → `no_base_mods`; Scyotid alternate fire → `no_base_mods`, and its record also sets `unmoddable_damage` (RG-08) | `stated`; the two `single_bucket` rows `guess` | ML-04, CO-07, RG-33, RG-08. No page statement was found for Exodia Epidemic and Wolf Sledge (ML-04), so today's value stays; alternative `universal_only` |
| | glaive throws and their explosions, Exodia Contagion → `two_bucket` (04 §3.4 M1, M2) | `rule` | – |
| | other melee projectile → `standard` (04 M4); strikes, slams and gun attacks → `standard` | `guess`; `rule` | 04 OQ-405; alternative `universal_only`, which every melee projectile with a page statement turned out to be |
| BP-10 | `m·Str − 1` | `guess` | 01 OQ-109. The inspiration uses `m·Str` for Corecracker but not for Neutralizer, so it is no evidence either way (DP-08) |
| BP-11 | stance entry with D % > 0, its hand-named data attack with total T, Normal total N: abs(T/(N·D/100) − 1) ≤ 0.02 → `as_data`; else abs(T/N − 1) ≤ 0.005 and D ≠ 100 → `scaled`; else a record is required | `inferred` | ML §4 P-05, 22 entries. Vinquibus "Gunshot" matches `scaled` without any page behind it: `guess`, alternative `as_data` |
| | records: Verdilac "Energy Wave", Argo & Vel "Heavy Attack Glaive" and its AoE (3×), Hate "Spectral Blade" and its explosion (by the launching strike) → `scaled`; Arum Spinosa, Quassus pair, Tenet Agendus, Tenet Grigori, Caustacyst pair, Tatsu pair, Zenistar → `as_data` | `stated` for `scaled`; `inferred` | ML-05, ML-06, ML-33; 07 table 9-C for the rest. Sigma & Octantis stays unmapped (07 OQ-727) |
| BP-12 | records of ML-10: Arum Spinosa, Quassus, Argo & Vel and Corufell take combo, damage and crit; Syam combo and crit; Destreza's rapiers nothing; Zenistar's disc nothing (ML-32); Edun combo only | `inferred`; Syam, Destreza, Zenistar `stated`; Edun and Quassus `situational` | no page names True Steel for the "crit" of the first group (ML-10) |
| | other rows from heavies → {combo multiplier} | `guess`, alternative: all of the set | 07 OQ-717. Who gets the Tennokai bonus is stated only for Edun (not), so it is off everywhere |
| BP-13 | Jat Kusar's heavy explosion → `flat` | `stated` | needs the target within range of the player (ML-09) |
| | Gram Prime, Masseter, Masseter Prime, Paracesis (alternative `scaled`) and the Block combos of Korumm and Azothane (alternative `flat`) → `off` | `guess` | that these hits exist is sourced; that the struck target also takes them is not (ML-08, ML-09). `flat` is 1,040 Electricity on Korumm and 85 Heat on Azothane (170 by the same page's other sentence). See OD-2 |
| | any other weapon → `off` | `rule` | the pages say such hits deal minimal damage (ML-08) |
| BP-14 | Vastilok and Sarpa 1 per pellet or bullet; Redeemer and Redeemer Prime 1 per pellet; Stropha 1 per pellet | `stated`; `conflict`; `rule` | Redeemer: 1, 5 or 10 points per shot by page (ML-23). Stropha: 07 §6.3, nothing against it |
| BP-15 | record of RG Table 3.D → 1, with its maximum | `situational` | bounces and repeat explosions depend on geometry |
| | Noctua fragments → 0, alternative 4; fixed 0 when modded punch through is above 0 | `guess`; `stated` | whether fragments can return to the struck enemy is not stated (RG-10). See OD-2 |
| | Exalted Blade heavy waves → 2, maximum 4 | `conflict` | two pages disagree (ML-30) |
| BP-16 | Corinth (20 m), Morgha mortar (14 m): `burst_only` if T-27 is 0 or at least the arming distance; else `direct_only` | `stated`; Morgha `inferred` | T-27 = 0 counts as "no distance given" **for this rule only** (the audit's default is the burst, RG §5); falloff still reads 0 m. For a point-blank shot the user picks `direct_only`. That the direct hit and the burst exclude each other is stated for Corinth and carried over to Morgha (RG Table 3.D) |
| | Kuva Grattler (Atmosphere), Mutalist Cernos cloud: `both`, as today | `situational` | they need a surface behind or near the target |
| BP-17 | Phage, Phantasma → MS0, alternative MS0 − 1; Phantasma Prime → MS0 | `conflict`; `guess` | page notes against the general rule; RG-25 asks for the test first |
| BP-18 | Tenet Detron → only pellets above the innate count (j ≥ 10); else all but the first | `stated`; `guess` | the two readings are equal when the innate count is 1 |
| BP-19 | Tenet Detron "Normal Attack" → `donor`; every other attack, its "Burst Shot" included → its own | `known_bug`; `rule` | CO-05 |
| BP-20 | gauge record that fills by own hits or time (Noctua, Grimoire, Nunchasa, Vondar) → `computed`: uses per second = (per_second + per_hit · hits per second) / size, with the numbers of RG-09; by kills → `single_use`, and T-42 adds further uses as today. Glory's alternate fire needs marks from earlier shots, and no fill model is proposed → `single_use`. Guard: `AmmoCost = 0` with `Magazine > 0` requires a record | `stated`; by kills `situational`; Vondar and Glory `guess` | the guard finds 10 records and misses Trumna, Battacor, Noctua, Grimoire, Nunchasa, Vondar and Glory (RG §4 P-08). Vondar: whether each projectile counts is unknown (RG-09) |
| BP-21 | record of RG-27; name contains "While Aiming", "Lock-on" or "Zoom" → `aimed`; else T-38 | `stated`; `rule`; `rule` | the name pattern misses Quatz and every "cannot zoom" mode (RG §4 P-14) |
| BP-22 | `hold` | `situational` | the shape of Phenmor's decline is assumed linear (RG-12) |
| BP-23 | the 8 weapons released after the U22.14 note (Phantasma, Phantasma Prime, Spectra Vandal, Tenet Cycron, Glaxion Vandal, Kuva Nukor, Tenet Quanta, Cortege) → page value of RG Table 3.B | `stated` | R-C |
| | the other 13 weapons of Table 3.B → today's value, alternative the page value | `conflict` | R-C. Below 0.5 % of window DPS (RG-14) |
| | other held beams → today's value | `rule` | Onos's held beam has no such ramp: record of RG-15 (up to 2.5×) |
| BP-24 | Zymos homing spores → twice | `stated` | WB §3.1 |
| BP-25 | T > 0 and a physical type named by an active physical mod or riven row, with B'_p > 0 and total bonus above −100 %: first in slot order, last listed first inside one mod → Bind, Marrow or Rend; else plain Tau. Per attack, never per weapon | `rule`; two physical types on one mod: `conflict` | DP §4 P-1 to P-3, GC-06. For Rending Strike the wiki gives Marrow and the inspiration Rend |
| BP-26 | `on` | `guess` | DE §6 test 14 |
| BP-27 | melee with `IncarnonDuration` (24 records) or Praedos, Innodem, Ruvox, Thalys: `on` when Evolution I is installed; guns: `form_only` | `situational` | ML §4 P-13, RG §4 P-06 |
| BP-28 | the record's class, evaluated by T-02 exactly as 00 §6.2 says: class (b) passives follow the attack's own events under `simulated`, class (c) passives take the user's stack and uptime inputs, default maximum | the record's level | RG §5 TG-RG-01; ML §5. See 3.7 for the audits' different default under `simulated` |
| | passives that need a special action → off in every mode until the user switches them on: Coda Bassocyst's mercy kill, the sprint reload of Acceltra and Akarius. Reconifex's active reload → on under `all_max` only | the record's level | RG §5 TG-RG-01, -07. The Reconifex row also decides its Heat extra hit (BI-03) |
| | Dread, normal form → counted by the schedule under `all_max` and `simulated`, like T-12, and off under `none`: ×2 from the third consecutive hit, ×3 after 90, reset after 5 s or a full miss; the user may fix ×1, ×2 or ×3 | `guess`, alternative ×1 | RG-01, RG §5 TG-RG-02. The rule rests on one uncited page note, and whether the second hit already counts is RG §6 test 2. The Incarnon form does not use it |
| | Tatsu pair, stored charges at the start → 5 under `all_max`, 0 under `simulated` and `none`; up to 9 with Revenant; the first slide spends them and one living target gives none back | `stated` | ML-19, ML §5 |

### 3.5 Hand-kept records

```text
data/curated/behaviour/<slot>/<slug>.toml        one file per weapon, or per family where all variants behave alike
```

One file holds everything reviewed for a weapon: its field records, its record-only data (2.3) and its passives as
ordinary effect definitions (domain-model §11). This is the "one curated record per weapon" of RG §4 and ML §4. Attack
names below are illustrative.

```toml
schema = 1
id = "/Lotus/…"                       # UniqueName; variants = ["/Lotus/…"] for a family file
name = "Scourge"
reviewed = "2026-12-28"               # a file with no [[field]] and no [[passive]] means "checked, no exceptions"

[[field]]
field = "co_mode"
attack = "projectile_impact"          # AttackKey slug; "*" for weapon-scope fields
value = "adding"
level = "conflict"
sources = ["W:Condition_Overload_(Mechanic)", "AUD-CO-15"]
alternatives = [{ value = "multiplying", sources = ["W:Scourge"] }]

[[watch]]                             # the sentence this record rests on
page = "Scourge"
revision = 0                          # filled in by the build tool
sentence = "multiplicative to base damage sources on direct hits from primary fire"
```

- **Watched sentences.** The build stores each quoted sentence with its page revision and warns when a later revision
  changes it (RG §4). A changed sentence marks the record stale; its value stays.
- **Guards.** A developer build fails when a weapon needs a record and has none: a new melee record (ML §4), a weapon page
  that matches the passive text pattern RG §4 P-12, a melee record whose `DefaultUpgrades` signals a passive (ML §4 P-10),
  a gauge pattern (RG §4 P-08), a table 9-C attack in the third branch of BP-11, or a parent attack without `ShotType`
  (RG-06). An in-app refresh never fails for this: the new weapon runs on rules and defaults, and its rows show the levels
  those give.
- **The text patterns find candidates, not values.** P-12 fires on 187 of 404 weapon pages and about half the hits are not
  passives, so its result always needs review (RG §4).

### 3.6 Importing wiki tables

`docs/data/pipeline.md` reads wiki Lua modules and tables from our own spec. The profile needs a third kind of input: a
table or list on a wiki **page**.

| Page | Read as | Feeds |
|---|---|---|
| `Condition_Overload_(Mechanic)`, CO Attack Catalog | table | BP-01, BP-02, level `measured` |
| the CO Testing page | table, one entry per weapon | BP-01, level `stated`. It speaks only for Hit-Scan and Projectile attacks that have no parent attack, no hand record and no catalogue row; radials, slams, melee strikes and child projectiles go to the rules. "Additive" gives `adding` 1.0. "Multiplicative" on a weapon without any catalogue row applies to its projectiles, "… Multiplicative on Incarnon" to the Incarnon projectile, "only applies to uncharged" gives 0.5 on the charged attack (method of CO §4). Entries without a tested mark are skipped, and an entry without an Incarnon remark says nothing about the Incarnon attacks (CO-14, CO-15: Ballistica) |
| `Primary_Compression` | table | BP-03, BP-04 |
| `Enemy_Body_Parts`, "1x Headshot Multiplier" | list | BP-05 |
| weapon pages | text | watched sentences and guards only, never values |

Rules for the importer:

1. Pages are fetched by revision and pinned in `data/sources.lock.toml`, like modules.
2. Columns are found by title, not position: the CO page moved a column in December (CO-16). Lists are found by section
   heading: the 1× list got its own section on 2026-12-27 (DP-19).
3. Synonyms are declared: "Adds" and "Additive", "Multiplies" and "Multiplicative", "Doesn't Work", "Bugged", "N/A"
   (GC-15); on the Testing page also "Likely …", "Unknown", "Special" and "No Effect", which give no answer and are listed
   for a curator. An unknown word is an error, never a default.
4. Rows join on (weapon, `AttackName`). 181 of today's non-melee CO rows join directly (CO-16); the rest go through the
   hand map in `data/curated/overrides/co_names.toml`.
5. **CO rows have a reviewed home.** 04 §2.14 remains the reviewed table and wins where both have a row. The page import
   adds rows that 04 lacks and lists every difference in the data report for review.
6. **Compression rows do not.** The spec holds only the meaning of that table (04 §3.1), so the import is its source, and
   its page date is kept as the date of the bugged rows.
7. A `none` row may not resolve to a weapon's only firing attack unless reviewed (CO-02). Vadarya Prime's row is about its
   lightning, which has no data attack; it joins the hand-authored child "Lightning Strike" (RG-20) and nothing else.
8. If a page's columns no longer match during an in-app refresh, the embedded table stays in use and the refresh report
   says so. A developer build fails.

Results are written to `data/generated/behaviour/*.json`, so a changed wiki row shows up in review as a changed line.

### 3.7 Where R-B replaces an audit's proposed default

The audits proposed their defaults before ruling R-B. In these cases the sources are silent or split on the deciding
point, so the automatic value is today's rule and the audit's proposal is the alternative. The passives row rests on
T-02 instead.

| Case | Audit default | Automatic value here | Possible effect |
|---|---|---|---|
| Stance multiplier on the Incarnon flat, Genesis melee weapons other than Ack & Brunt (BP-07) | not applied (ML-02) | applied | on Ack & Brunt's numbers, today's rule is 33 % higher at a 200 % strike |
| Combo mini-slams of four heavy blades (BP-13) | on, scaled (ML §5) | off | up to 4.2 times, an upper bound (ML-08) |
| Korumm and Azothane Block shockwaves (BP-13) | on (ML §5) | off | Korumm's Block loop 1,300 or 2,340 unmodded (ML-09) |
| Noctua fragments on the struck target (BP-15) | 4 (RG §5) | 0 | up to 5 times (RG-10) |
| Beguiling Lantern on overguard (BI-04) | does not apply (FB-12) | applies; the U37 patch line also says so | ×2 on overguard |
| Paralysis on overguard (BI-04) | applies (FB-13) | does not apply | ×1.5 on overguard, melee |
| Weapon passives fed by blocking, kills or another weapon, under `simulated` (BP-28) | 0 (ML §5); follows T-02 (RG §5) | T-02 as 00 §6.2 defines it: the user's input, default maximum | per passive. The two audits disagree, and a different default for passives than for mods would change T-02 |
| Kuva Grattler (Atmosphere) explosion and Mutalist Cernos cloud together with the direct hit (BP-16) | burst only (RG §5) | both | not stated in the audit |
| Hate "Spectral Blade" CO (BP-01) | `multiplying`, untested (CO-07) | `adding` | none without universal weapon damage |

### 3.8 Expected results

An implementation must reproduce these.

| Weapon, attack | Field | Automatic value | Level |
|---|---|---|---|
| Vadarya Prime, Normal Attack | `co_mode` | `adding`, 1.0 | `stated` (Testing page; R4 agrees) |
| Vadarya Prime, Lightning Strike (hand-authored child) | `co_mode` | `none` | `measured` (catalogue row 82, moved to this attack) |
| Skana, any stance hit | `co_mode` | `adding`, 1.0 · r_in | `rule` (R4a) |
| Tenet Detron, Normal Attack | `co_mode` | `adding`, 1.0 on 26, for every pellet | `measured` |
| Tenet Detron, pellets j ≥ 10 | `generated_pellets`, `extra_pellet_stats` | above the innate count, `donor` | `stated`, `known_bug` |
| Coda Bubonico, Auto | `co_mode` | `multiplying` | `stated` |
| Cernos, Charged Shot | `co_mode` | `adding`, 0.5 | `measured` |
| Braton Prime, Incarnon radial | `co_mode` | `adding`, 1.0, own base | `measured`, hand record over the page ratio |
| Kuva Ogris, Rocket Impact | `co_mode` | `adding`, 1.0 | `guess` (R7) |
| Scourge, primary fire | `co_mode` | `adding`, alternative `multiplying` | `conflict` |
| Scourge, Spear Throw Impact | `co_mode` | `multiplying` | `measured` |
| Zenistar, disc contact | `co_mode` | `adding`, ratio 10.4, alternative `none` | `conflict` |
| Ballistica, Incarnon Form | `co_mode` | `multiplying` | `inferred` (from Ballistica Prime) |
| Redeemer, slam | `co_mode` | `none` | `rule` (R0, not R5) |
| Trumna, primary explosion | `compression_mode` | `none`, intended `additive` | `known_bug` |
| Tombfinger (Primary), direct hit / charged or quick explosion | `co_mode` | `multiplying` / `none` | `measured` (row 77) / `rule` (R5b) |
| Tombfinger (Primary), charged or quick explosion | `compression_mode` | the table's row; without one `multiplicative` on its own 6.2 m or 1.7 m | `measured`; `inferred` (C3) |
| Braton Prime, Normal Attack with T-03 = `head` | `headshot_rule` | `normal` | `rule` |
| Tenet Agendus, Energy Disk | `damage_buckets` | `universal_only` | `stated` |
| Ceramic Dagger, Spectral Dagger | `co_mode`; `damage_buckets` | `multiplying`; `universal_only` | `stated` |
| Ceramic Dagger, Spectral Dagger | `incarnon_flat` | +100 and +120 do not apply, +80 applies | `stated` |
| Ignis / Ignis Wraith | `headshot_rule` | `one_x` / `normal` | `conflict` / `stated` |
| Phantasma / Ignis | `beam_ramp_start` | 0.15 / 0.20, alternative 0.35 | `stated` / `conflict` |
| Ack & Brunt / Skana with an Evolution II flat | `flat_takes_stance` | `no` / `yes` | `known_bug` / `guess` |
| Dread, normal form | `passive_state` (hit counter) | counted; ×1 on hits 1 and 2, ×2 from hit 3, ×3 after 90 | `guess`, alternative ×1 |

## 4. Scenario state that is not per weapon

### 4.1 Inputs

These describe the player, the target or the loadout. They go into the scenario, not the profile, because changing
weapon does not change them. An input is shown only while an equipped effect reads it; an ordinary build shows none.
"Unset" means that T-02 decides alone.

| Id | Input | T-02 class it answers | Read by | Automatic value |
|---|---|---|---|---|
| SI-01 | **Player resources:** energy (current, maximum), shields, overshields, overguard, current health, armor, sprint speed | (c): `energy_level`, `shield_level`, `armor_level`, `health_level`, `while_overshields`; plus overguard and sprint speed (new) | Primary Bulwark, Overcharge; Secondary Dauntless (36 per hit at 18 overguard, so overguard / 18 empowered hits); Melee Retaliation; Dreadful Killshot (current health, WB-19); Paladin Virtue (> 700 energy), Carnage Reign (≥ 200 maximum energy), Haven Foray, Guardian's Might, Fortress Salvo, Thane's Wrath, Swift Punishment and Deadly Pace (sprint speed ≥ 1.1) (WB §3.2, §5) | unset; see 4.2 |
| SI-02 | **Player flags:** invisible, channelled ability draining energy, airborne, sliding | (c): `while_invisible`, `while_airborne`; channelling and sliding (new) | Primary Darkshot (which also needs a target with overguard), Sage's Resolve, Daring Reverie, Swooping Lunge, Agile Executor and similar (WB §3.2, WB-24) | unset |
| SI-03 | **Target health:** automatic, undamaged, above half, below half, open to a Mercy Kill | (a): `target_health_below`; undamaged and `target_mercy_open` (new) | Vicious Promise, Feigned Retreat; Exploitation, Death Sender, Final Mercy (WB §3.2, DP-20) | `layered` pass: from the target's actual health. Other views: see 4.3 |
| SI-04 | **Loadout statements:** Dread, Hate and Despair together; Evensong, Cantare and Harmony together; no primary equipped; melee held; weapon just drawn from the primary | static fact, or (c) for the time after a swap | Stalker's Vendetta, Stalker's Resentment, Lone Gun, Edge of Justice, Deathtrap Trigger (WB §3.2); Evensong and Cantare (RG Table 3.A) | off. The app models one weapon, so it cannot know |
| SI-05 | **Other enemies nearby:** a count | (c), new sub-kind "needs a second enemy" | Prolific Perforation, Ardent Trigger, Impaler's Ferocity, Kill Joy, Critical Mutation, Rain & Shine (WB §3.2, §5; GC §3). Lone Enforcer needs the opposite: no other enemy counted here and T-27 above 5 m, since the target itself counts (WB §3.2) | `all_max`: as many as the effect needs; `simulated`: 0 |
| SI-06 | **Warframe identity** (`build.warframe.frame`, exists) | gate, never assumed | signature weapon bonuses (RG after Table 3.A; ML-24); native or subsumed buff values (5.1); Hildryn and Lavos have no energy for Primary Overcharge (WB §3.1) | the build's frame, else none |

### 4.2 Relation to T-02

```text
E-10.2  state of a conditional effect e:       the first that answers wins
  1  the user's override for e (conditions.overrides: force, stacks, uptime)
  2  T-02 = none: off, as 00 §6.2
  3  an SI value the user set: the condition is evaluated against it
  4  a fact that settles it: SI-06 (frame), SI-04 (loadout statement)
  5  the T-02 mode, exactly as 00 §6.2, with the exceptions listed under T-02 in 6.2
```

- Setting one number in SI-01 answers about 20 effects at once (WB §5). Leaving it empty changes nothing. A typed
  value never switches an effect on while T-02 is `none`: "conditions off" keeps its meaning.
- **Base stats of the selected frame are shown as placeholders in SI-01.** A placeholder is not a set value, so it never
  switches an effect off. The stats are available (WFCD
  `Warframes.json`: `health`, `shield`, `armor`, `power`, `sprintSpeed`; `research/findings/data-source-wfcd.md`), but the
  app does not add up warframe mods, so "700 energy not reached" from base stats alone would be wrong for many builds. The
  effect stays as T-02 says, with a note that base stats do not reach the threshold. The exception is a fact no mod
  changes: a frame without energy.
- `all_max` does not switch on SI-04 statements: they describe a different loadout, not an uptime (WB §5).
- If overguard and "own shields just broken" are both assumed, the row warns: they exclude each other in practice (WB §5).

### 4.3 Target health outside the layered pass

The views without depletion have no health course, and "below half" and "undamaged" cannot both hold (WB §5). Under
`all_max`, conditions of the form "below x % health" count as met, as 00 §6.2 says today, and `undamaged` effects are off.
The user can select "undamaged" instead, which reverses both. Under `simulated` the target stays at full health in these
views (04 §4.3), so the "below" conditions do not hold, and `undamaged` holds only up to the first instance that damages
health or shields (overguard damage does not count): Vicious Promise reaches "only the hits before the first health or
shield damage" (WB §3.2), not the whole window.

"Open to a Mercy Kill" is computed where possible: health at or below 40 % (Corpus without shields 60 %, Eximus 80 %),
plus 8 % per Impact stack up to 80 % (Corpus and Eximus 100 %), only on certain heavy units, never with active overguard
(DP-20). Under `all_max` it is on for enemies flagged as such units and off for the others. The flag comes from the unit
list of `W:Parazon`; an enemy without a reviewed flag counts as off, level `guess`. DP §5 wants "on under `all_max`" and
GC §5 "off"; the gate on the unit satisfies both.

## 5. Buff inputs

### 5.1 Derived from the build

| Value | Derived from | Rule |
|---|---|---|
| Ability Strength | mods, arcanes, shards, auras, focus, Invigoration | `UpgradeTypes` contains `AVATAR_ABILITY_STRENGTH`, `Type` is Warframe, Tome or the frame, not Conclave: 14 records. Energy Conversion, Growing Power, Power Donation, Warrior's Rest and augments have no such tag and need rows. Precision Intensify counts only if the ability is the frame's 4th (FB-02, FB §4 P1) |
| Value of Roar, Eclipse, Xata's Whisper, Toxic Lash, Nourish, Resupply | frame identity and Strength | listed value (native if the frame owns the ability, else subsumed) × Strength (FB-18) |
| Which weapons a buff reaches | weapon class | class rules with named exceptions: elemental augments exclude `Class = "Exalted Weapon"`, so Garuda Talons are included (FB-24); archguns are not "primary" for Teeming Virulence; spearguns double Tharros Lethality (FB §3, §4 P6) |
| Shard, aura and arcane values; Helminth host rule; frame passives | the equipped items, the identity | catalogue rows (FB §5) |

When the Strength table exists, `derive` becomes the default of T-33, so that a build with Intensify is right without
typing. With no source it gives 1.0, as today. T-20 is then the manual override of that value and stays the mode for
imported links.

**Cast or live Strength.** The Snapshotting page names buffs that keep the Strength of the cast and others that follow
it live (FB-14). Each buff record gets `str_read` = `snapshot`, `dynamic` or `unknown`. A `snapshot` buff has a
"Strength at cast" value, by default the derived Strength without next-cast sources; the user marks which next-cast
sources (Molt Vigor, Energy Conversion, Empower and others) were used. An `unknown` buff keeps today's E-4.10, one
Strength for the whole window, with level `guess` (R-B), and the user can switch it to `snapshot`. The lists are those
of FB-14: `snapshot` for exalted weapons, Cathode Grace, Silken Stride, Penance, Vex Armor, Peacemaker, Noctua, Elusive
Retribution, Razorwing Blitz and Blazing Glory; `dynamic` for Wrathful Advance and Shock Trooper; all others `unknown`.
Without a next-cast or timed Strength source the three readings give the same number, so an ordinary build shows no
choice here.

### 5.2 Typed or chosen by the user

| Id | Input | Default | Notes |
|---|---|---|---|
| BI-01 | **Helminth Invigoration:** one offense and one utility bonus | none | a random weekly offer, so it cannot be derived. Weapon damage +2.50 (A), crit chance +2.00 (relative), Strength +2.00, reload +0.75 (FB-03) |
| BI-02 | **Blood Gambit:** on or off, Strength | off; suggested when the frame is Brysko | ΣMS + min(2.00, 0.75·Str), on Corecracker min(4.00, 1.50·Str). Sub-switch "melee copies", on with the buff: copy i deals `FollowThrough^i` with its own crit and status rolls. More than one copy is UNVERIFIED and continues the series; slams get no copies until FB §6 T2 is run; thrown glaives and Exodia Contagion get none (FB-06) |
| BI-03 | **Magazine element:** none, Silken Stride, Resupply, Demonium (Reconifex: by its passive) | none; suggested from the frame | one slot, because these override each other: Silken Stride beats the other three, and between Resupply and Demonium the latest wins (FB-07). Resupply needs an element and doubles on sniper rifles and Neutralizer; no effect on archguns, battery weapons and Incarnon forms (FB-20, FB §3). Reconifex is not chosen here: it is active while its BP-28 row is on and no other entry is chosen; how it meets Resupply or Demonium is UNVERIFIED (FB-07). Whether Sangodae shares the slot is UNVERIFIED, so it stays separate |
| BI-04 | **Reach of a debuff** (advanced, per debuff): affects overguard, affects DoT ticks, affects weapon damage | the mask of 04 §5.7; Beguiling Lantern does not raise DoT except Blast | carries a level like a profile field: Beguiling Lantern on overguard `conflict`; Paralysis, Sea Snares and Sentient Wrath on overguard `guess`, off as today; Splinter Storm on weapon damage `conflict`, on as today (FB-12, FB-13, FB-29) |
| BI-05 | **Damage echo (Takedown)** | off; suggested when the frame is Brysko | min(1, 0.50·Str) of the damage of each second, no armor, no status, not on overguard; mitigation stage UNVERIFIED (FB-17) |
| BI-06 | **Counts and stacks per buff:** thralls, Airburst hits, Undying Rampage kills, Furious Javelin hits, Blazing Glory kills, and existing ones such as Vex Armor charge, Absorb damage, Amp sound level | the cap where one exists, else 1 | the class (u) input `m_e` of 04 §4.1 with a range per buff (FB-04, FB §5) |

"Suggested" in this section and in 6.2 means a hint beside the control. It never switches a buff on, because no frame
ability is on by default today (T-13 to T-17). Buff inputs appear only after the user adds the buff.

An ally's Strength and the uptimes `u_e` stay as they are (T-33, 04 §4.3).

## 6. Consolidated toggle table

### 6.1 Mapping

Every candidate from section 5 of the eight audits, one row each. Candidates that carry no id in their file are numbered
in their order there (`WB-T1` is the first row of WB §5). Duplicates of one proposal have the same destination. "Merged"
means that the candidate needs no control of its own.

| Source | Candidate | Outcome | Destination |
|---|---|---|---|
| CO TG-1 | CO behaviour per attack | field | BP-01, BP-02 |
| CO TG-2 | Disputed CO rows | merged | the level `conflict` on BP-01; a separate toggle would repeat it |
| CO TG-3 | Tenet Detron extra pellets use Detron stats | field | BP-19 |
| CO TG-4 | Primary Compression per attack | field | BP-03 |
| CO TG-5 | Status count, natural maximum 20 | existing | T-05: meaning unchanged; the natural maximum rises from 17 to 20 (CO-08) |
| WB-T1 | Compression mode and the radius it reads | field | BP-03, BP-04 |
| WB-T2 | Perk flat damage applies | field | BP-06 |
| WB-T3 | Player state panel | scenario input | SI-01, SI-02 |
| WB-T4 | Target health band | scenario input | SI-03 |
| WB-T5 | Loadout conditions | scenario input | SI-04 |
| WB-T6 | Punch-through and multi-enemy triggers | scenario input | SI-05 |
| WB-T7 | Chipflip pellet source | existing | T-02: per-effect override; the automatic state follows T-03 and the pellet count (6.2) |
| WB-T8 | Zymos double absolute crit, Mausolon radius, other single-weapon oddities | field | BP-24; Mausolon in BP-04 |
| WB-T9 | "Bug as in game" switch | merged | the level `known_bug`, switchable per row (3.3) |
| FB TC-1 | Value mode auto or manual | existing | T-13 to T-17: gain `auto` (new default) and `manual`; Resupply is in BI-03 with the same mode |
| FB TC-2 | Cast Strength | existing | T-33: gains Strength at cast, next-cast switches and `str_read`; `derive` becomes the default |
| FB TC-3 | Invigoration | buff input | BI-01 |
| FB TC-4 | Blood Gambit with melee copies | buff input | BI-02 |
| FB TC-5 | Magazine-element slot | buff input | BI-03 |
| FB TC-6 | Extra hit sees its parent's procs | new toggle | T-44 `extra_hit_order` |
| FB TC-7 | Toxic Lash: target has Spores | existing | T-16: sub-option; the direct extra hit counts twice, the forced Toxin proc once (FB-16) |
| FB TC-8 | Split of the flat crit toggle | existing | T-18: modes `covenant`, `wrathful_advance` (melee only) and `flat` with a weapon scope (FB-19) |
| FB TC-9 | Vulnerability applies to overguard, to DoT | buff input | BI-04 |
| FB TC-10 | Splinter Storm raises weapon damage | buff input | BI-04 |
| FB TC-11 | Takedown echo | buff input | BI-05 |
| FB TC-12 | External status presets | existing | T-43: a preset list fills the stack counts, which stay editable (FB-27) |
| FB TC-13 | Stack or count inputs | buff input | BI-06; Thermodynamic orbs are an arcane's stacks, see GC-T6 |
| RG TG-RG-01 | Weapon passive off, on or stacks | field | BP-28 |
| RG TG-RG-02 | Dread consecutive-hit combo | field | BP-28 (stack count) |
| RG TG-RG-03 | Hits per projectile | field | BP-15 |
| RG TG-RG-04 | Recall hits on reload | existing | T-41: the recall becomes a child attack with its own hit fraction; its default comes from the record (Riot-848 1, Cantare 0) |
| RG TG-RG-05 | Direct hit or air burst | field | BP-16 |
| RG TG-RG-06 | Gauge fill | field | BP-20; T-42 is its manual value |
| RG TG-RG-07 | Active reload hit (Reconifex) | field | BP-28 |
| RG TG-RG-08 | Aim state per attack | field | BP-21. The audit allows an override only where the state is `any`; here every row can be overridden, since a record can be wrong |
| RG TG-RG-09 | Equipped Warframe | scenario input | SI-06 |
| RG TG-RG-10 | Incarnon form only or full cycle | field | BP-27 |
| RG TG-RG-11 | Trigger discipline | field | BP-22 |
| RG TG-RG-12 | Beam ramp source | field | BP-23; R-C decides per weapon, so a global source switch would be wrong for one group |
| ML-T1 | Ability combo simulated or fixed | existing | T-11: the default changes from off (1×) to `simulated`, starting at the build's Initial Combo; 1 to 12 fixes it. The cast interval is T_cyc of T-30 `cycle_loop`, 1.0 s (ML-01, ML-14) |
| ML-T2 | Weapon passive active | field | BP-28 |
| ML-T3 | Heavy-only bonuses on the heavy projectile | field | BP-12 |
| ML-T4 | Combo mini-slams | field | BP-13 |
| ML-T5 | Combo and unique shockwaves | field | BP-13 |
| ML-T6 | Incarnon form active | field | BP-27 |
| ML-T7 | Stance multiplier applies to the Incarnon flat | field | BP-07; per weapon, because the only source is about one weapon |
| ML-T8 | Zenistar disc deployed | existing | T-30: new plan parameter; in for light plans, out after the first heavy (ML-18) |
| ML-T9 | Tatsu charges at start | field | BP-28 (0 to 5, 9 with Revenant); read by T-30 `slide_loop` |
| ML-T10 | Pellets, spines, waves or daggers that hit | existing | T-41: extended to table 9-C attacks; the number of Exalted Blade waves is BP-15 |
| ML-T11 | Combo points per gunblade shot | field | BP-14 |
| ML-T12 | Signature warframe | scenario input | SI-06 |
| ML-T13 | Combo used, ranked | existing | T-30: K unchanged; the row can show the DPS of the four combos through 7.5 |
| DP-T1 | Tau combination | field | BP-25 |
| DP-T2 | Headshot behaviour | field | BP-05 |
| DP-T3 | Target open to a Mercy Kill | scenario input | SI-03 |
| DP-T4 | Overguard available for Dauntless, and its form | scenario input | SI-01 (overguard); the form is BP-08 |
| DP-T5 | Shotgun Chipflip buffs | existing | T-02, as WB-T7 |
| DP-T6 | Primary Darkshot uptime | existing | T-02: per-effect override; class (c), informed by SI-02. On under `all_max` (DP §5); GC §5 says off, but T-02 keeps one meaning for all arcanes |
| DP-T7 | Negative damage types | new toggle | T-44 `negative_types` |
| DP-T8 | Exalted model 2 form | field | BP-10 |
| DP-T9 | Pellets created by multishot | field | BP-18 |
| DP-T10 | Slash from Internal Bleeding on a hit that rolled Slash | new toggle | T-44 `second_slash` |
| DE-T1 | Overguard break | new toggle | T-44 `overguard_break` |
| DE-T2 | Attenuation for unknown enemies | existing | T-23: part of the enemy overrides (6.2) |
| DE-T3 | Round damage to whole numbers | new toggle | T-44 `health_rounding` |
| DE-T4 | DoT "+1" and grouping | new toggle | T-44 `dot_groups` |
| DE-T5 | Electricity and Gas tick count | new toggle | T-44 `tick_count` |
| DE-T6 | Tau stacks raise the weapon's own status chance | field | BP-26 |
| DE-T7 | Puncture cap bonus | existing | T-43: N_PUN may reach 6 for a squadmate's stacks. The weapon's own cap follows its mods by rule (DE-08) and needs no control |
| DE-T8 | Enemy override panel | existing | T-23: gains per-enemy overrides (6.2) |
| GC-T1 | Primary Compression mode | field | BP-03 |
| GC-T2 | Target open to Mercy | scenario input | SI-03 |
| GC-T3 | Shotgun Chipflip Heads and Tails | existing | T-02, as WB-T7 |
| GC-T4 | Primary Darkshot active | existing | T-02, as DP-T6 |
| GC-T5 | Secondary Dauntless active | scenario input | SI-01 (overguard); default as DP-T6 |
| GC-T6 | Arcane Thermodynamic stacks | existing | T-02: per-effect stack override; an equipped arcane is class (c), so the general defaults of T-02 apply (GC §5 proposes 0 under `simulated`) |
| GC-T7 | Undying Rampage and Blazing Glory stacks | buff input | BI-06 |
| GC-T8 | Blood Gambit on, Takedown share | buff input | BI-02; Takedown is BI-05 |
| GC-T9 | Rain & Shine Sunshower | scenario input | SI-05; matters only in finisher mode (T-34) |
| GC-T10 | Fornax bonuses (The Fornax Ante) | rejected | the row was not verified and the buckets are not documented (GC §5); T-26 custom stats can stand in |
| GC-T11 | Black Rain | rejected | no values are published (GC §5) |
| GC-T12 | Enemy scaling class override | existing | T-23: part of the enemy overrides (GC-12) |

Totals over 82 candidates: 21 existing toggle, 30 behaviour-profile field, 20 scenario or buff input, 7 new toggle (all
entries of T-44), 4 rejected or merged. CO §5 also lists the Galvanized stack count as "not a toggle"; it stays condition
state under T-02.

### 6.2 Existing toggles that change

| Toggle | Change |
|---|---|
| T-02 | the three modes and four classes keep their meaning; the evaluation order is E-10.2. **Exceptions, to be written into 00 §6.2:** (i) SI-04 statements are off in every mode until stated; (ii) an effect that needs a second enemy (SI-05) is 0 under `simulated`, not the maximum, because the scenario has one target; (iii) `undamaged` is off under `all_max`, since it cannot hold together with "below half" (4.3); (iv) the special-action passives, Reconifex, Dread and Tatsu rows of BP-28; (v) an effect that counts hits within one shot (Shotgun Chipflip) is on under `all_max` only if the pellets that hit (multishot × T-41) reach its threshold, and only the buff that fits the T-03 location is on, because the two are gates, not uptimes (WB §5, DP §5, GC §5). Archguns and the exceptions of WB §3.1 never trigger it |
| T-04 | see 6.4 |
| T-05 | natural maximum of n is 20 |
| T-11 | default `simulated` |
| T-13 to T-17 | value mode `auto` or `manual`; for an ally's Roar `auto` uses the caster Strength input and the subsumed value, today's 0.30, unless the user picks native |
| T-16 | sub-option "target has Spores", off; suggested when the frame is Saryn |
| T-18 | three modes, the last with a weapon scope |
| T-23 | `overrides`: health, armor, shield, overguard, status cap, status immunity, flat DR, type resistance, "armor cannot be stripped", attenuation per hit and per second, scaling class. Each empty by default, with the derived value as placeholder (DE §5) |
| T-27 | meaning unchanged for falloff; 0 also means "no distance given" for BP-16 only |
| T-30 | `zenistar_disc`; T_cyc is a user value where the record has `NO_ATTACK_SPEED` (ML-14) |
| T-33 | default `derive`; Strength at cast per snapshotting buff |
| T-38 | the default for attacks whose BP-21 does not fix the state |
| T-39 | acts on `form_only`; `full_cycle` always includes the switch time (BP-27) |
| T-41 | the default per attack comes from the record, else 1; the only record that differs is Cantare's recall, 0; covers table 9-C attacks and recalls |
| T-42 | 0 (the default) changes nothing. A value above 0 selects `manual` for every gauge-gated attack whose BP-20 row the user has not set: first use at once, then the given uses per minute, as today |
| T-43 | Puncture up to 6; presets |

T-10 keeps its meaning but must also feed the upper combo gate of Melee Scourge (ML-20).

### 6.3 New toggle

**T-44 Unsettled game rules** (global, advanced). Some open behaviours hold for every weapon, so a per-weapon profile
cannot express them. They share one toggle with one entry per rule. Each entry has a level and alternatives like a profile
field and uses the same row in the UI, but it never raises a mark (7.4): it would do so on almost every build.

| Entry | Options (default first) | Level | Shown when | Basis |
|---|---|---|---|---|
| `overguard_break` | the excess carries over / is lost | `conflict` | the target has overguard | DE-03: a DE patch note implies carry-over, a module sentence says otherwise; patch notes rank higher. Affects TTK only |
| `health_rounding` | whole numbers per damage instance, in the depleting (`layered`) pass only / off | `stated` | always | DE-06, DP-14. Both audits round the health deducted there; DE-06 would also round per-hit and DPS figures, DP-14 would not, so those stay unrounded as today. For direct hits the page is not explicit (DP-14) |
| `dot_groups` | grouped by source and pulse or slot / one group per proc | `stated` | the attack procs Slash, Toxin, Electricity or Gas | DE-05; the page does not define "source" |
| `tick_count` | floor / ceil, for Electricity and Gas at fractional duration | `conflict` | Electricity or Gas procs with a duration that is not a whole number of seconds | DE-04, unverifiable: the spec stays, the test goes on the list (R-D) |
| `negative_types` | subtract / count as 0 | `guess` | the build has a negative type | DP-10 |
| `second_slash` | blocked / allowed | `guess` | Internal Bleeding is equipped and the attack can roll Slash | DP §5 (02 OQ-204) |
| `extra_hit_order` | Sangodae only / every extra hit / none sees its parent's procs | `stated` for Sangodae, `guess` for the rest | an extra-hit source is active | FB-08; for the rest the default is today's order |

When a test settles an entry, the rule moves into its owning document and the entry is deleted.

### 6.4 What happens to T-04

T-04 is removed from the options panel. "CO multiplicative" is replaced by BP-01, per attack, which can also say
`adding` and `none`. The id stays reserved for link import only: an inspiration link with `o.md` set becomes explicit
overrides `co_mode = multiplying`, `co_ratio = 1` on every attack of the weapon whose automatic mode is `adding`. That
is what T-04 does today (forcing a mode clears `co_omit` and the fixed base, 2.2), and `none` stays `none`. The import
report says how many attacks were changed.

## 7. User interface

### 7.1 Where it appears

- **Weapon behaviour panel**, in the Loadout pane under the weapon and its variant controls. Collapsed by default. The
  header shows the number of settings that need a look and the number changed by the user, or neither.
- **On an attack card** in the Results pane: a small mark, only when a row of that attack needs attention (7.4). It opens
  the panel at that row.
- **Player and target state** (section 4) sits with the conditions control in the Target pane, buff inputs (section 5) in
  the buffs panel, and T-44 under "Advanced" in the options panel.

Rows are grouped by what the user thinks about: "How bonuses stack", "What hits the target", "Firing", "Passives". The
opened panel has three tiers:

1. **Open rows:** marked (7.4), changed by the user, `known_bug`, or `situational`. These are the ones a user may have a
   reason to touch.
2. **"Show n settled settings":** the other rows whose "Shown when" holds (`measured`, `stated`, `rule`, `inferred`, and
   `guess` or `conflict` rows below the threshold of 7.4). Every one can be changed there. BP-02 and BP-04 sit inside the
   row they refine, never as rows of their own; BP-23 appears only in this tier.
3. **"Show what does not apply":** the rest of this weapon's rows, with the reason ("needs Primary Compression").

### 7.2 One row

```text
Weapon behaviour                                            1 needs a look · 0 changed by you   [collapse]
  How bonuses stack
  ! Galvanized Aptitude on Primary fire            [ Adds               v ]
      Sources disagree. Used here: adds to other damage bonuses (Condition Overload page).
      The Scourge page says it multiplies.
      One plain body hit, 2 statuses:   Adds 297.5     Multiplies 482.3
      Window DPS if it multiplies:      +n %
      [Use for the whole weapon]   [Sources]
  Show 3 settled settings
```

A row shows the setting in plain words with the attack's name; the value as a control; one line with the reason for the
automatic value, by level (3.2); and, when changed, "Automatic: <value>" with **Reset**. Expanding it shows the sources as
page links with their date, the alternatives, the DPS difference and any known-bug date.

- The hit example is for `co_mode`, so that a user can settle the question with one shot in the Simulacrum (CO §5 TG-1).
  297.5 and 482.3 are the numbers of CO-15 (Scourge primary fire, 70 damage, Serration, C = 1.6).
- Labels avoid internal terms: "Adds to other damage bonuses" and "Multiplies them", with "adding" and "multiplying" in
  the help text, since the community uses "GunCO" and "multico" (CO §4).

### 7.3 Changing and resetting

- Choosing the automatic value is the same as Reset. The document never holds an override equal to the automatic value.
- **Use for the whole weapon** copies the value to every attack of the weapon that has the row and whose automatic value
  is not `none` by rule, so explosions and slams are not switched on by accident. It writes one entry per attack: Cedo,
  Trumna, Kunai, Basmu, Battacor and Harpak mix behaviours (CO §5), and the user must still be able to correct one of
  them.
- **Reset all** in the panel header clears every override of the weapon. Every change can be undone (frontend §5).

### 7.4 When the tool asks for attention

A row is marked when its level is `guess` or `conflict`, the user has not changed it, it is shown for the current build,
and at least one alternative changes the window DPS of the affected attack by 1 % or more. Below 1 % the row keeps its
text but raises no mark. Beam ramp starts, for example, change DPS by less than 0.5 % (RG-14). `known_bug`, `inferred`
and `situational` rows never raise a mark.

A gauge-gated attack has no window DPS (06 §6.7), so damage per use is compared instead. The same test applies to a
BI-04 row of a debuff the user has added. T-44 entries never raise a mark.

A way to dismiss a mark without changing the value is out of scope for the first version: no audit asks for it.

### 7.5 DPS difference between alternatives

Adopted for marked rows and for a row the user expands.

**Cost.** One alternative needs one more scenario compile (microseconds) and one `WindowExact` run for one attack and
one view: about 42 µs for 300 shots (engine §7.8). A full recalculation may take 5 ms (engine §13). With at most 8
alternatives per request the addition is about 0.4 ms at that size. This is an estimate from the documented targets, not
a measurement.

**Rules.**

- EV only, never Monte Carlo, so the difference is free of noise.
- Each row is compared on its own, with all other settings as they are.
- At most 8 alternatives are computed with a normal request, `guess` and `conflict` rows first. The others, and any that
  would exceed 2 ms in total, return without a number and are computed when their row is opened. A row without a number is
  marked as if it mattered.
- The optimizer uses the effective profile during the search. For its finalists it recomputes the score under each
  alternative of a marked row and reports whether the best build would lose first place. It does not search again.

### 7.6 Strings

Every label, value, reason, level name and help text goes through the i18n layer (`behaviour.<field>.label`,
`behaviour.<field>.value.<value>`, `behaviour.level.<level>`). The server sends message keys with arguments (weapon,
attack, page, date), never English text (frontend §8). Quoted wiki sentences stay in the data files and are not sent to
the UI.

### 7.7 Saving and sharing

- Overrides belong to the build: `build.behaviour`, a map from attack to field to value. They are part of the build link,
  which already omits defaults. Only differences from automatic are stored, so a build without overrides has no
  `behaviour` key.
- Attack keys use the slug, then the index, as other references do (domain-model §2). An override whose attack or field no
  longer exists, or whose value now equals the automatic one, is dropped on decode; the first two cases give a warning.
- Sections 4 and 5 and T-44 are stored with the scenario, also only where they differ from the default.
- Overrides do not carry over to another weapon. If OD-3 is accepted, the app also remembers them per weapon in the
  browser's local storage and applies them again when that weapon is chosen, visible as "n changed by you". Without it
  they live only in the build.

### 7.8 How much an ordinary user sees

Counted by the rules of 2.2, 3.4, 7.1 and 7.4, body shots, default toggles. Section 4 and 5 inputs shown: 0 in every row.

| Build | Marked | Open rows | Settled rows (folded) | Advanced (inside rows) |
|---|---|---|---|---|
| Braton Prime, Serration, Split Chamber, Galvanized Aptitude; no Incarnon form | 0 | 0 | 1 (CO on Normal Attack) | 1 (BP-02) |
| the same with the Incarnon form and an Evolution II flat that has no player condition | 0 | 1 (form only or full cycle) | 6 (CO ×3, flat ×3) | 3 |
| Kuva Ogris, Galvanized Aptitude | 1 (CO on Rocket Impact, `guess`) | 1 | 1 (CO on the explosion) | 1 |
| Trumna Prime, Galvanized Aptitude, Primary Compression | 0 | 4 (two bugged Compression rows, grenade bounces, grenade gauge) | 6 (CO ×4, aim state ×2) | 5 (BP-02 ×3, BP-04 ×2) |

Marked rows are also open rows. The panel is collapsed until the user opens it, so all four builds show one header line
by default. A perk that depends on the player's state (for example a channelled ability) adds the one section 4 input it
reads.

## 8. Changes this design requires in other documents

Listed, not made. The fixes that the audits ask for in their own right (new statuses, wrong rows, missing catalogue
entries, the baseline) are separate tickets; only changes caused by this design are here.

**`00-overview.md`**
1. §0.3: add `BP-nn`, `SI-nn`, `BI-nn`, `E-10.k`, `OQ-10nn` and their home, this document.
2. §3.3 E-11: κ is removed (BP-19 replaces it); `co_omit` is allowed on `multiplying` rows; "every attack whenever the
   conditions toggle is `none`" stays.
3. §6.1: T-04 becomes "link import only, converted to BP-01 overrides"; change T-02, T-05, T-11, T-13 to T-18, T-23, T-27,
   T-30, T-33, T-38, T-39, T-41, T-42 and T-43 as in 6.2; add T-44 with its entries.
4. §6.2: add the evaluation order E-10.2 and the five exceptions listed under T-02 in 6.2.
5. New §6.4 "Behaviour profile" and §6.5 "Player, target and loadout state; buff inputs", each a pointer to this document.
6. §7.1: "nine topic documents" becomes ten. New row `10`: owns the field list, evidence levels, resolution order,
   scenario state inputs and the import of wiki page tables; not the formulas a field selects. §7.2: add "Which variant
   of a rule an attack uses: owner `10`; consumers `01` to `08`".
7. §5.2 D-057: the Toggle column changes from T-04 to BP-01.

**`01-damage-composition.md`**: §4.3 reads BP-10; §4.6 reads BP-06 and gains the `after_damage_mods` place for BP-08
(closes OQ-120 by definition); §4.12 reads BP-25; Table 4.8-A's Compression row points to BP-03.

**`02-crit-status-multishot.md`**: §4.1 reads BP-17, BP-18 and BP-19; the 1× list of §4.5 and §4.10 (`headshot_1x`)
becomes the import behind BP-05, while `torso_only` and `radial_parent_part` stay where they are; E-2.4 reads BP-24;
E-2.11 reads BP-26.

**`03-status-effects.md`**: §7.1 P4a, §7.3 and §9.5 name the T-44 entries `extra_hit_order`, `tick_count` and
`dot_groups`.

**`04-conditional-bonuses-and-buffs.md`**
1. §2.5: replace D1 to D6 by a pointer to 3.4 (R0 to R7, R4a) and `co_tested` by the evidence level; keep the reasoning
   for the `adding` default.
2. §2.6 and §2.14: the resolution rule accepts the page import (3.6). The row corrections of CO-01, CO-02, CO-05 and CO-06
   (rows 165-166, 82, 114, 11, 14, 148) are audit fixes with their own tickets, but **must land first** (3.1).
3. §2.10: drop "with T-04 on".
4. §3.1: `R_mod·eff_a` becomes `R_read` (BP-04); the hand lists of "Adds" and "Doesn't Work" attacks go, the meaning
   stays.
5. §3.4: `mproj_mode` becomes BP-09 with two more values; M1 to M4 point to 3.4.
6. §4.1: add the triggers `overguard_level`, `sprint_speed`, `while_channelling`, `while_sliding`, `target_undamaged`,
   `target_mercy_open` and `needs_second_enemy`. §4.3: add E-10.2.
7. §4.4: `derive` as the default of T-33, `str_read`, Strength at cast, and value mode `auto` for T-13 to T-17.
8. §5.7: per-debuff reach fields (BI-04). §6.1: the magazine-element slot (BI-03).

**`05-enemies.md`**: §4.1 gains the "shows a Mercy prompt" flag and the T-23 override fields; §17 names T-44
`overguard_break`; §15.1 and §15.2 accept user-entered fractions.

**`06-ranged-firing-model.md`**: §5.9 reads BP-21 before T-38; §6.6 gains the full-cycle metric (BP-27); §6.7 and
E-6.14a gain the hit-filled gauge and BP-20; §7.1 reads BP-23; §7.3 allows falling spool curves and BP-22; §9.2 reads
BP-15 and BP-16; the recall child class with a T-41 default.

**`07-melee.md`**: E-7.20 reads BP-07; E-7.13 reads BP-14; §6.10 uses T-11 `simulated` by default; §7.1 and §8.1 read
BP-13; §9.7 reads BP-11 and splits `heavy_bonus` into BP-12's parts; §9.10 reads BP-27; §8.1 gains `zenistar_disc`, and
`slide_loop` reads the charge count of BP-28.

**`08-evaluation-and-outputs.md`**: add the output "difference per alternative" (EV, `dps_window` of the attack, one
setting at a time); §7 names T-44 `overguard_break` and `health_rounding`; state that overrides never count as
compatibility deviations.

**`09-build-rules.md`**: state that a behaviour override is not a build rule and never causes a violation; the frame
identity of §2.2 now also decides native or subsumed values and signature bonuses; Invigoration (BI-01) is a scenario
input, not a slot.

**`docs/architecture/domain-model.md`**
1. §4: `CoSpec` loses `ms_proj_factor`; `compression_eff` is removed; `Attack` and `Weapon` gain
   `profile: Vec<ProfileEntry>` with `ProfileEntry { field, value or rule id, level, source, alternatives, intended,
   reported }`.
2. New section "Behaviour profile": the closed enum `BehaviourField` (BP-01 to BP-28), `BehaviourValue`, `EvidenceLevel`
   (nine values), and `BehaviourFieldDef { scope, values, visible_if, group, advanced }` in `Rules`.
3. §5: `Frame` gains base energy, health, shield, armor and sprint speed; the sentence that they are not stored goes. The
   enemy gains the Mercy flag.
4. §9.1: `BuildDoc.behaviour`; `ScenarioDoc.state` (SI-01 to SI-05); `EnemySetup.overrides`; `BuffPick` gains
   `value_mode`, `str_cast` and `reach`.
5. §9.3: T-04 with status `ImportOnly`; `toggles.rules` for T-44; new defaults of T-11 and T-33.
6. §9.4 and §12.2: the order E-10.2.

**`docs/architecture/server-api.md`**: `BuildDoc`, `ScenarioDoc` and `Toggles` as above (§4); `/api/schema` gains
`behaviour_fields`, `state_inputs` and the T-44 entries (§5.6); `/api/calc` gains `want.alternatives: "unsettled" | {
attack?, field }` and `CalcReport.behaviour: BehaviourRow[]` (§6.1); decoding converts `o.md` and reports it (§7).

```ts
type BehaviourRow = { field: string; attack?: { slug: string; idx: number }; effect?: string /* EffectKey, BP-08, BP-28 */;
  value: ParamValue | string[]; auto: ParamValue | string[];
  level: "measured" | "stated" | "rule" | "inferred" | "situational" | "known_bug" | "guess" | "conflict";  // of auto
  changed: boolean /* true = level "user" */; marked: boolean; reason: Message;
  sources: { page: string; revision?: number; date?: string }[]; bug?: { reported: string; intended: ParamValue };
  alternatives: { value: ParamValue | string[]; dps_delta?: number; plain_hit?: number }[] };
```

**`docs/architecture/engine.md`**: §3 L0 resolves the profile once per build skeleton, so constant fields cost nothing per
candidate; formula fields are evaluated at L2 or L3. §4 reads resolved values instead of `CoSpec` defaults. §9 adds
`behaviour` to `CalcReport`. §13 adds the 2 ms limit for alternatives. §15: `rule.unverified` is not sent for a field that
already has a marked row.

**`docs/architecture/optimizer.md`**: §7 diagnostics gain "score under each alternative of a marked setting" (7.5).

**`docs/architecture/frontend.md`**: §3 and §4 add `<BehaviourPanel>` with `<BehaviourRow>` in the Loadout pane, the
mark on `<AttackCard>`, `<StatePanel>` beside `<ConditionsControl>`, and enemy overrides in `<EnemyPanel>`; §5 adds the
actions `setBehaviour`, `applyToWeapon`, `resetBehaviour` and the per-weapon memory; §6 row 20: T-04's control is
replaced by the panel; §7 lists it as beyond parity; §8 adds the string namespace.

**`docs/data/pipeline.md`**: §1 and §3.2 add wiki pages as a source, by revision; new §5.4 "Wiki page tables" (3.6);
§6.1 adds `data/curated/behaviour/`; the hand tables of 06 §4.3 that are profile fields move there from
`overrides/weapons/`, and `headshot_1x` of 02 §4.10 from `overrides/attacks/`; §7 adds the guards of 3.5, the
watched-sentence check, the "older than the newest hotfix" list and the `none`-row check; §8.1 adds
`data/generated/behaviour/`; §9.2: keep the embedded table when a page's columns change.

**`docs/architecture/testing.md`**: add the table of 3.8 as a fixture test, the counts of 7.8 as a second one, and a
test that every `guess` or `conflict` record or rule has an alternative and every `known_bug` record a date.

**`docs/architecture/work-breakdown.md`**

| Task | Change |
|---|---|
| T01d | the model types above, T-04 `ImportOnly`, T-44, `state`, `behaviour`; API types and `behaviour.*` message keys |
| T03b | owns `rules/behaviour_fields.toml` (definitions of BP-01 to BP-28) and the descriptors of T-44 and SI |
| T05 | fetches and parses wiki page tables and weapon page text by revision |
| T06, T13 | profile resolution at L0; stages read resolved values |
| T07 | T-23 overrides, Mercy flag, T-44 `overguard_break` |
| T08a, T08b | BP-15, 16, 20 to 23 and 27; BP-07, 11 to 14, T-11 `simulated`, `zenistar_disc` |
| T10 | `behaviour` in the build code; `o.md` conversion |
| T14 | BP-17 to BP-19, BP-24, BP-26, magazine-element slot, echo, T-44 entries of 02 and 03 |
| T17 | `BehaviourRow` output and the alternatives |
| T18 | rules R0 to R7 and R4a, C1 to C4 and the other rules of 3.4; joins; `data/generated/behaviour/` |
| T19 | loader, guards and watch check for `data/curated/behaviour/` |
| T20 to T22, T29 | the behaviour files of their weapon slots, passives included |
| T24, T25 | Strength source rows; `str_read`, reach and counts of buffs; Invigoration |
| T30, T31 | behaviour panel; state panel, buff inputs, enemy overrides, marks on attack cards |
| T33 | alternatives for finalists |
| T34 | `want.alternatives` |

## 9. Open decisions and unverified points

### 9.1 Decisions for the owner

| Id | Question | Recommendation |
|---|---|---|
| OD-1 | Incarnon melee flat damage and the stance multiplier: the melee audit would drop the multiplier on all Genesis melee weapons; one page supports this, for Ack & Brunt only. | Keep today's rule on the others, marked as a guess, until ML §6 test 1 is run on a second weapon. |
| OD-2 | Three effects that may multiply damage but are not proven to reach the struck target: heavy-blade mini-slams (up to 4.2×), Korumm and Azothane shockwaves, Noctua fragments (up to 5×). | Off by default and marked. The tool then shows too little rather than too much if they do land. Test these first (ML §6 tests 3 and 10, RG §6 test 1). |
| OD-3 | Should the app remember behaviour changes per weapon on this computer, so that a corrected weapon stays corrected? | Yes, always visible as "changed by you". |
| OD-4 | Mark a guess only if the alternative changes DPS by at least 1 %? | Yes; the row keeps its explanation either way. |
| OD-5 | Leave out a single "treat all known bugs as fixed" switch? | Yes; each bug can be switched in its row. |
| OD-6 | Make Ability Strength follow the equipped mods by default instead of a typed 100 %? | Yes, once the Strength table (FB-02) exists. |

### 9.2 Points for the manager

- The audits disagree on where whole-number rounding applies. 6.3 applies it in the depleting pass only; `08` should
  confirm.
- Nine automatic values differ from an audit's proposed default (3.7), each because of R-B or because T-02 keeps its
  meaning.
- The toggle T-44 and the exceptions to T-02 need the manager's entry in 00 §6 (00 §0.3 reserves toggle ids).
- 3.6 rule 5 makes 04 §2.14 win over a newer page row until someone reviews it. The cost is a delay after wiki edits.

### 9.3 Unverified

| Id | Point | Settled by |
|---|---|---|
| OQ-1001 | CO mode of every attack at level `guess`, and of the `conflict` cases Scourge, Zenistar, Castanas, Mausolon, Innodem, Acceltra Prime and Ack & Brunt's axe | CO §6 tests 3, 7, 10, 11, 12 |
| OQ-1002 | whether the bugged Primary Compression rows still hold, and the rows entered without a test (Arbucep, Kuva Ayanga, Grattler, Cortege, Komorex) | WB §6 tests 4 and 12 |
| OQ-1003 | ammo efficiency of Primary Compression on beams | no test listed yet (WB-13) |
| OQ-1004 | BP-07, BP-11 (Verdilac, Argo & Vel, Vinquibus), BP-12, BP-13, BP-14 | ML §6 tests 1, 2, 3, 6, 10, 11; none listed for Vinquibus |
| OQ-1005 | BP-15 Noctua and bounces, BP-17, BP-22 curve, BP-23, Vondar's gauge | RG §6 tests 1, 3, 4, 6, 10, 13 |
| OQ-1006 | BP-05 for both Ignis variants; BP-08 for Dauntless; BP-25 order inside one mod | DP §6 tests Q-1, Q-5, Q-6 |
| OQ-1007 | BP-26 | DE §6 test 14 |
| OQ-1008 | T-44 entries | DE §6 tests 3 to 8, FB §6 T1, DP §6 Q-4; `second_slash` has none (02 OQ-204) |
| OQ-1009 | BI-02 beyond one melee copy and on slams, BI-04 masks, BI-05 stage, whether Sangodae shares BI-03 | FB §6 T2, T4 to T7 |
| OQ-1010 | when a buff that the Snapshotting page does not list reads Strength | unknown (FB-14) |
| OQ-1011 | which enemies show a Mercy prompt | the unit list of `W:Parazon` (DP-20) |
| OQ-1012 | the cost estimate of 7.5 | a benchmark in T17 |
| OQ-1013 | whether Ceramic Dagger's +80 reaches the dagger's explosion; whether the progenitor bonus applies to Tenet Detron's donor pellets | no test listed yet (CO-05, WB-15) |
| OQ-1014 | the kitgun rows of the Primary Compression table | read by the import (3.6); not quoted in any audit |
| OQ-1015 | Dread's hit counter: whether the rule exists, and whether the second hit counts | RG §6 test 2 |

## Review notes

One review pass, 2026-12-28. The reviewer read the eight audits (of the game-changes audit, the sections this document
cites), 00 §0.3, §1.4, §3.3, §6 and §7, and the parts of 02, 04, 06 and 07 named below. No in-game test and no new
research. "Critical" means that an ordinary build would get a wrong number or a false warning by default.

### Checks

- **Completeness.** A script compared section 5 of each audit with the table of 6.1: 82 candidates (CO 5, WB 9, FB 13,
  RG 12, ML 13, DP 10, DE 8, GC 12), all present once, each with one outcome. None was missing. The totals below the
  table are right.
- **Fidelity.** Every rule of 3.4 was compared with the verified audit text. Deviations are in the list below.
- **Consistency.** T-04, T-05, T-41 and T-43 keep their meaning. T-02 did not; see 10, 11 and 12.

### The seven walk-throughs

| Case | Result as written before this review | Result now |
|---|---|---|
| Vadarya Prime, main shot and lightning (CO) | main shot `none`, because row 82 of 04 §2.14 is wrong and that table wins; lightning not covered | main shot `adding` 1.0, `stated` (step 3, Testing page; R4 agrees), once row 82 is corrected; lightning child `none`, `measured` |
| Tenet Detron, pellet made by multishot (CO) | "the base weapon's" stats: status 12.86 % and an unclear CO base | mode `adding`, `measured`, CO base 26; pellets j ≥ 10 use the donor record (40, 4 %, 1.5×, 9 %), `known_bug` |
| Trumna with Primary Compression | `none`, `known_bug`; intended value given for the primary only | `none`, `known_bug`; ammo efficiency stays, no radius change; intended `additive` on the primary, unknown on the alt-fire; no warning |
| Scourge, primary fire (CO) | `adding`, `conflict` | the same; alternative `multiplying`; marked, because the two differ by 62 % in the 297.5 / 482.3 example. The throw is `multiplying`, `measured` |
| Ceramic Dagger, Spectral Dagger | bucket `universal_only`; +100 and +120 not applied, +80 applied; CO fell to R7, `adding`, `guess` | the same bucket and flats, `stated`; CO `multiplying`, `stated`; whether the +80 reaches the explosion is unknown (OQ-1013) |
| Tombfinger kitgun primary | CO of the direct hit `multiplying`; Compression undefined for kitguns | split by RG-02 (data, no control); direct hit `multiplying`, `measured`; explosion `none` for CO and headshots, `rule`; Compression from the table's row, else `multiplicative`, `inferred`. No audit quotes the row (OQ-1014) |
| Dread's hit counter | followed T-02, so ×3 from the first hit in the default mode; level `guess` against the definition of `guess` | counted by the schedule, ×2 from hit 3, ×3 after 90; `guess`, alternative ×1, marked |

### What was changed and why

Critical, all fixed:

1. Melee strikes have no `ShotType`, so every ordinary stance hit fell to R7 and was marked as a guess. Added R4a from the
   melee formula in 04 §2.4.
2. BP-05 had no closing rule, so with T-03 on a head every ordinary attack was a `guess` with a warning. Added one.
3. Dread's counter, see the walk-through.

Major, all fixed:

4. The hand records that CO-03, CO-07, CO-09 and CO-15 require were not listed, and five conflict cases had no value.
   Added a table in 3.4.
5. Tenet Detron's donor values (CO-05 as verified) were missing. Added in 2.2.
6. The document relied on 04 §2.14 rows that the audits call wrong. 3.1 and section 8 now say they must be corrected
   first.
7. R0 stood before R1 and contradicted E-10.1. CO §4 only asks for it before R5 and R5a. Moved behind R1 and R2.
8. The rule tables mixed steps 2, 3 and 5 of E-10.1 without saying so. Explained in 3.1.
9. BP-12's default would have removed the heavy bonuses of gunblade shots (07 §9.5). Gunblades and exalted waves are
   excluded.
10. A typed player value switched effects on while T-02 was `none`. E-10.2 now tests T-02 `none` first.
11. External weapon passives were 0 under `simulated`, which changes T-02 silently. They follow T-02 again (3.7), and the
    remaining exceptions are listed openly in 6.2.
12. `undamaged` held for the whole window under `simulated`. It now ends with the first damaging instance (WB §3.2).
13. What a forced CO mode does with `co_omit`, `co_ref` and the fixed base was undefined. Defined in 2.2 so that 6.4
    equals T-04.
14. "Radial → `body_only`" overrode the `radial_parent_part` and `torso_only` records of 02 §4.10. They are excepted.
15. "Additive" on the Testing page had no meaning in 3.6, and the page could answer for radials and strikes. Defined.
16. The opened panel listed every visible row (7 for a Braton Prime with its Incarnon form). It now has three tiers (7.1).

Minor, all fixed:

17. BP-16: T-27 = 0 read as "no distance" is now stated as an exception, and Morgha is `inferred`.
18. BP-10 was a `conflict` on the inspiration's word; DP-08 says that is no evidence. Now `guess`.
19. BP-11: values for the third-branch attacks and Hate's stance scaling (ML-33) added; page-stated rows are `stated`.
20. BP-13: Korumm and Azothane have the alternative `flat`, not `scaled` (ML-09).
21. BP-06: levels per weapon instead of "as listed".
22. C2 had no testable predicate for bomblets, and kitguns had no Compression rule.
23. Intended values of the bugged Compression rows added.
24. Section 4 inputs had no visibility rule. They appear only when an effect reads them.
25. T-44 entries never raise a mark, and each has a "Shown when".
26. Reconifex had two controls (BP-28 and BI-03). Now one.
27. BI-02: no copies on slams, thrown glaives and Exodia Contagion (FB-06).
28. BI-04: Sea Snares and Sentient Wrath added (FB-13).
29. 5.1: the lists of snapshot and dynamic buffs added (FB-14).
30. Lone Enforcer needs T-27 above 5 m, not a count.
31. Frame base stats are placeholders, not values.
32. `health_rounding`: one scope chosen (the depleting pass), instead of leaving it open.
33. T-39, T-41 and T-42: how they act with BP-27, recalls and BP-20.
34. Marks on gauge-gated attacks compare damage per use, since those have no window DPS.
35. The Scourge example used an attack name that is not in the data.
36. The per-weapon memory was described as decided; it depends on OD-3.
37. Excess: the "Keep this" button is removed and noted as out of scope. No audit asks for it.

Section 7.8 with the control counts, OQ-1013 to OQ-1015 and the added rows of 3.7 and 3.8 are new.

### Not settled

- The seven `conflict` families of OQ-1001 and all `guess` values need the tests named in 9.3.
- The kitgun rows of the Primary Compression table are not quoted in any audit (OQ-1014).
- Many melee projectiles rest on "standard" for the damage bucket (04 OQ-405) and will be marked when a Pressure Point
  type mod is equipped. That is correct by the rules, but no audit lists a test for those that lack a page statement.
- The levels of Vondar's and Grimoire's CO rows are `stated` although CO-09 calls them informal player notes.
- 07 §9.7 and the audits do not say who gets the Tennokai bonus on heavy projectiles, except Edun. It is off everywhere.
