Status: reviewed (design, 2026-12-28; one review pass), revised on 2026-12-28 after the owner's rule on the wiki (R-F) and research round two, and again after his rule on tested spreadsheet data (R-G) (neither revision has had a review pass); not yet applied to 00 section 6.1 or the architecture documents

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
finding goes to the in-game test list and is not a spec fix. `R2-CO`, `R2-IN` and `R2-CS` are the round-two files
`research/findings/round2-2026-12-{co-per-attack, incarnon-catalogue, case-studies}.md`; `SH §n` is section n of the fourth,
`round2-2026-12-community-sheets.md`, which also defines the sheet codes PB22, PB23, RA and WF. `WF r21` is row 21 of the WFCD list.

**Two rules of the owner of 2026-12-28 decide the automatic values.** **R-F:** "The Wiki has final say on everything." (a) A row for the
specific attack beats an entry for the whole weapon; (b) an entry for the weapon beats general prose; (c) between two statements
on the same point the more recently maintained one wins; (d) only if that leaves a conflict, or the wiki is silent, does a value
keep a default, get flagged and go on the test list. It replaces R-C and narrows R-B to (d). **R-G**, given later that day: "If there is a known spreadsheet with up to date tested data we should rely on
the more recent data finding until proven false", "So long as it seems reputable". Tested data with a date beats an untested entry, wherever it
sits; between two tested results the more recent decides; where nothing newer was tested, the wiki decides as in R-F. Full text and the
verdict per sheet: register section 5.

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
4. **Attention is scarce.** The tool asks the user to look only when neither a test nor the wiki settles a value,
   and only when the alternative changes the result (7.4).
5. **A test decides, then the wiki, and we say how well it is known.** A recent tested result from the wiki or a reputable community sheet
   is the default (R-G). Without one, what the wiki states is, also when the evidence is a tick or one editor's note (R-F). The kind of
   evidence and the date of a test are part of the row (3.2), so weak or old evidence is never shown as strong. Only what both leave open keeps
   today's rule and is flagged.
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
| BP-01 | `co_mode` (attack) | **`adding`**, `multiplying`, `none` | behaviour of 00 E-11, 04 E-4.3 | a CO source is equipped (C > 0 possible) | CO-02, CO-03, CO-04, CO-07, CO-09, CO-10, CO-11, CO-12, CO-15; CO §5 TG-1; R2-CO-01 to R2-CO-09, R2-IN-03; SH §4, §5 |
| BP-02 | `co_ratio` (attack, advanced) | number ≥ 0, **1.0** | ρ_co of E-11 and 04 §2.6; not used on `co_ref = fixed` rows until the user sets it | as BP-01 and mode ≠ `none` | CO-03, CO-06, CO-15; CO §5 TG-1; R2-CO-02, R2-CO-04, R2-CO-08, R2-CS-05, R2-CS-13 |
| BP-03 | `compression_mode` (attack) | `multiplicative` (04 §3.1, G_F), `additive` (bucket A), **`none`** | which bucket takes Primary Compression's `0.8·R` | Primary Compression is equipped, and the attack has an explosion radius, an explosion child, or a row in the page's table | CO-13, WB-13, GC-15, R2-CS-02, R2-CS-03, R2-CS-06 |
| BP-04 | `compression_radius` (attack, advanced) | metres, **the attack's own modded radius; for a direct hit the modded radius of its explosion child** | `R_read`, which replaces `R_mod·eff_a` in 04 §3.1 | as BP-03 | WB-13, R2-CS-02; WB §3.1 (Quanta, Vectis form, Sporothrix, Simulor, Mausolon) |

Four points on these fields:

- `co_ref`, `co_base_abs`, `co_omit` and `direct_target_only` belong to the record behind BP-01 and are not separate
  controls. When the user forces a mode that differs from the automatic one, the forced mode is the plain form of E-11:
  ρ_co = 1.0 (CO §5 TG-1; the user may then change BP-02), `co_ref = self`, no fixed base, empty `co_omit`.
  `direct_target_only` stays, because it says which target is meant. This is what T-04 does today.
- `co_omit` must also work on `multiplying` rows: the Tenet Agendus disk needs a CO term without the combo multiplier
  (CO-01). It may also name the body part and the stance: Innodem's page gives a formula in which neither multiplies the CO
  term (CO-15). For every other weapon 00 OQ-001 stays open.
- `compression_mode = none` still gives the ammo efficiency, 0.055 per metre of `0.8·R_mod` at rank 5: it "is always
  granted based on radius lost" (CO-13, WB-13). It gives no radius change on the bugged rows (CO-13). BP-04 does not act
  on this part. Beams get none: the page says that the arcane "does not work on Continuous Weapons" (WB-13).
- An `adding` CO term skips the Compression factor (CO page §Math), so on the Acceltra's impact the two do not multiply each
  other; on a `multiplying` attack such as the Stahlta's charged shot they do (R2-CS-03).

**Hit location and base damage**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-05 | `headshot_rule` (attack) | direct attacks: **`normal`**, `one_x`; radial attacks: **`body_only`**, `can_headshot` | 02 §4.5 flag, 00 E-7, 06 §9.6 | T-03 is not `body`; never on a `torso_only` or `radial_parent_part` attack (02 §4.10), whose record stands | DP-12, RG-30; DP §3 |
| BP-06 | `incarnon_flat` (attack) | **`applies`**, `does_not_apply`, `once` (once per shot or detonation, not per pellet or stack: Lato Vandal's form, Stug) | which attacks receive X of 01 E-1.3 | an installed perk gives flat base damage | WB-15, ML-12, ML-33, CO-07, R2-IN-05 |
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
| BP-15 | `hits_on_target` (attack) | integer from 0 to the record's maximum, **1** | child instance count of 06 E-6.24 for bounces, repeat explosions, fragments and waves | the record's maximum is above 1 | RG §3 Table 3.D, RG-10, ML-30, R2-IN-09 |
| BP-16 | `burst_or_direct` (attack) | **`both`**, `direct_only`, `burst_only` | whether a delayed explosion and the direct hit both count, 06 §9.2 | Corinth air burst, Morgha mortar, Kuva Grattler (Atmosphere), Mutalist Cernos cloud, the Acceltra pair | RG §3 Table 3.D; RG §5 TG-RG-05; R2-CS-04 |
| BP-17 | `multishot_base` (attack) | **MS0**, MS0 − 1 | the base that ΣMS multiplies, 02 E-2.1 | Phage and the Phantasma family | RG-25 |
| BP-18 | `generated_pellets` (weapon) | **all pellets but the first**, only pellets above the innate count | which pellets count as made by multishot, 02 §4.1 (OQ-212) | innate multishot above 1 and a perk or bug that names such pellets | CO-05, DP §5 |
| BP-19 | `extra_pellet_stats` (attack) | **the attack's own**, `donor` (the record's values, below) | replaces κ of 00 E-11 | Tenet Detron, Latron Prime's Incarnon form | CO-05, R2-IN-01 |

The `donor` record of Tenet Detron "Normal Attack" holds explicit numbers, because it is not simply Detron's attack:
damage 40, crit chance 4 %, crit multiplier 1.5, status chance **9 %** per pellet (0.90 / 10, not Detron's own 12.86 %),
and a CO base that stays at Tenet Detron's 26. It applies to the pellets that BP-18 selects (j ≥ 10); pellets 0 to 9 are
normal. The progenitor bonus applies to the 40 (WF r320: "including Valence%").

The `donor` record of Latron Prime "Incarnon Form" and its blast is the plain Latron's attack: 50 and 80 damage, crit chance 32 %,
crit multiplier 3.0, status chance 24 %, for every projectile beyond the first (R2-IN-01). The flat stays the Prime's +6; whether
the extra projectiles carry Latron's +48 is not stated.

**Firing**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-20 | `gauge_fill` (attack) | `computed` from own hits, `manual` (T-42), **`single_use`** | 06 E-6.14a | gauge-gated attacks | RG-09, GC §3 (Vondar) |
| BP-21 | `aim_state` (firing attack; children follow it) | **follows T-38**, `aimed`, `hip` | `while_aiming` and hip-fire effects, 06 §5.9 | the build has such an effect, or the record fixes the state | RG-27 |
| BP-22 | `trigger_use` (attack) | **`hold`**, short bursts of N shots | spool state at each shot, 06 §7.3, §7.4 | Phenmor form (spools down), Kohm family (single pellets) | RG-12; RG §5 TG-RG-11 |
| BP-23 | `beam_ramp_start` (attack, advanced) | fraction, **0.20** | 06 E-6.15 | held beams, except Onos's form, which has its own ramp (RG-15, record data) | RG-14, R-F |

**Crit, status and state**

| Id | Field (scope) | Values | Selects | Shown when | Findings |
|---|---|---|---|---|---|
| BP-24 | `absolute_crit` (attack) | **once**, twice | how often ΣCC_abs enters 00 E-4 | Zymos homing spores with an absolute crit bonus | WB §3.1 |
| BP-25 | `tau_combination` (attack) | plain Tau, Bind, Marrow, Rend; no fixed fallback, the rule in 3.4 always answers | the new composition step of DP-01 / GC-06 | the build has a Tau bonus | DP-01, GC-06 |
| BP-26 | `tau_self` (weapon) | **`on`**, `off` | whether the weapon's own Tau stacks raise its status chance (`M_sc,t`, 02 E-2.11) | the weapon has a Tau source | DE-01; DE §5, §6 test 14 |
| BP-27 | `incarnon_use` (weapon) | melee: `off`, `on`; guns: **`form_only`**, `full_cycle` (fill, transform, form; always counts the switch time, T-39 acts on `form_only` alone) | melee: 07 §9.10; guns: 06 §6.6 plus the cycle metric of RG-31 | an Incarnon form is available | ML-12, RG-31 |
| BP-28 | `passive_state` (weapon, one row per passive) | off, on, stack count, uptime; **follows T-02** | the passive's effect record (04 §5.12) | the weapon has a passive with a damage or timing effect | RG-01, RG-23, ML-11, ML-19 |
| BP-29 | `perk_status_share` (attack) | **`divided`** (the perk's total over the attack's base pellets), `per_pellet` | how SC0+ and ΣSC_abs of an evolution perk enter 02 §4.6 | a perk gives a base or absolute status bonus and the attack has more than one base pellet | R2-IN-02 |

BP-28 is a view, not a second store. A weapon passive is an ordinary effect with a T-02 class, and `conditions.overrides`
already holds a per-effect override (domain-model §9.4). The profile row reads and writes that entry. It also covers
Dread's hit counter (counted, or fixed at ×1, ×2 or ×3), Reconifex's active reload and Tatsu's stored charges.

There are 29 fields. A weapon shows few of them: "Shown when" excludes the rest, and 7.1 folds away the settled ones.

### 2.3 What is not a field

| Kind | Examples | Where it goes |
|---|---|---|
| Decided by data or a rule | child counts, crossbow fire-rate doubling, Lanka, battery delays, the split of kitgun chambers into a direct hit and an explosion (RG-02; RG §5, last paragraph); two hits per Warfan slam (ML-15); weak-point weight, Acuity's multishot lock (DP §5) | the owning document's rule |
| One sourced value, nothing to choose | the shrunken falloff range under Primary Compression (R2-CS-07), whole shots per magazine (R2-CS-01), base bonuses of perks without the word "Base" (R2-IN-16), fixed charge or burst times (RG-28), one deployed field at a time (RG-18), the weapons that borrow a stance (ML-17), multiplicative attack speed (ML-13), the buckets and arcanes Glory's alternate fire ignores beyond BP-09 (RG-33) | record data (3.5), no control |
| A data number on which page and module disagree | Kuva Nukor ammo cost 0.5 or 1 (RG-29), Halikar's bounce explosion (ML-27), Furis' falloff and Despair's blast (R2-IN-10), the forced Impact proc that the module lacks on Lex, Latron and Latron Wraith (R2-IN-07) | `data/curated/overrides/`, listed in the data report |
| An effect that does not work at all | Lex "Executioner's Dawn", Melee Careen on Shadow Clones (WB §3.1, §3.2); the missing second strike of Azothane's heavy 2 (ML-29); Ready Retaliation on Dual Toxocyst and Miter, Bo's Swordsman's Flourish (R2-IN-12, R2-IN-14); Double Tap on the direct hit of Latron's form (R2-IN-06) | an effect record tagged as a bug with its date; `conditions.overrides` can force it on |
| Which arcanes an attack can trigger | Coda Bassocyst mites and Phantasma sparks never trigger Shotgun Chipflip, Sporelacer bounces count as one hit (WB §3.1) | record data read by the effect's `hit_unit` |

## 3. Automatic resolution

### 3.1 Precedence

The order follows R-G and R-F: first a dated test of this attack, then what the wiki says about this attack, then about the weapon, then in
general; our own inference answers only where none of these does.

```text
E-10.1  resolve(weapon w, attack a, field f):          the first step that answers wins
  1  user override for (w, a, f)                                        → user
  2  this attack
     2a a tested result: the wiki's published numbers, a reading or a
        first-hand verdict of a reputable sheet; of several, the most
        recent that no later patch made wrong                           → measured, reading or verdict
     2b the wiki without a test: a table row, a data-module field or
        a page sentence that names it                                   → listed, stated, rule or known_bug
  3  wiki, whole weapon: a checklist or list entry, a page sentence     → listed or stated
  4  wiki, in general: a rule for this class of attacks, or what the
     page tells readers to assume                                       → stated or wiki_assumed
  --- only when 2 to 4 are silent, or contradict each other after R-F (a) to (c) ---
  5  a recorded in-game test of ours (it also replaces an older
     reading or verdict in 2a)                                          → measured
  6  a contradiction: the value a curator chose                         → conflict
  7  inference from a relative or a data pattern (3.4)                  → inferred
  8  fallback default of 2.2                                            → guess; situational for BP-15, 16, 20, 22, 27; rule for
                                                                          BP-21, which only passes T-38 through
```

**How the build does it.** Steps 2 and 3 are read from the imported tables (3.6), the data module and the hand-kept records, which also hold
every result taken from a sheet; steps 4 and 7 are the rules of 3.4. The tables of 3.4 name the step's source: "wiki" rules belong to step 4, "ours" to step 7.

- **A hand-kept record** (3.5), or a reviewed row of 04 §2.14, holds the outcome of a reading of the wiki. It may quote a page sentence
  that no table has, choose between statements by (a) to (d), move a page row to the right attack (CO page row 82, CO-02), or take a
  perk out of a printed number (the Incarnon radial rows, CO-06). It may **not** replace a wiki value because the value looks weak.
- **Tested beats untested (R-G).** A reading or first-hand verdict for the attack beats a tick, a filled-in word, a whole-weapon entry and a
  copied label, whatever their edit dates. A wiki statement beats a reading only when its edit says that it was tested and it is newer:
  Primary Compression on Trumna, Shedu and the Bubonico alt-fires is the present case. The date of the test stays with the value.
- **Where a tested result does not settle it.** A verdict without a number against a page sentence that names the same attack gives `conflict`
  with the wiki's value (Scyotid); a reading against such a sentence gives `conflict` with the reading's value (Opticor, Daikyu). In both cases
  the other value is the alternative.
- **Second-hand rows never set a value** and never raise a level. Where such a row is all that anyone reports about the attack itself, and the
  wiki's own answer is only an assumption, the wiki's value gets the level `second_hand`.
- **The newest wiki text wins** (c). A record names the page revision it rests on. When the imported row changes after that
  revision, the imported value is used and the data report lists the record as stale; the two corrections named above stay until a
  curator has looked. So 04 §2.14 no longer wins over a newer page row.
- **An in-game test of ours** replaces an older reading or verdict from a sheet ("until proven false"). It never overrides a wiki statement by
  itself: a result that contradicts the wiki goes to the owner.
- Only a curator gives the level `conflict`. Two tables that differ are not enough, because (a) to (c) may already decide.

A row of 04 §2.14 has the level `measured`, except: arch-gun rows, which hold a percentage without numbers, are `verdict` where the WFCD list
has a first-hand row and else `listed`; row 74 on Steflos Prime is `stated`; row 202 (Kuva Bramma's bomblets) is a `reading` (PB22 r45: 61 → 462);
rows 188 and 189 on blades other than Exalted Umbra Blade are `verdict` (WF r426 to r431). Rows 68 and 69 (the Scourge throws) are wrong: they
were copied, not tested, and the readings say `adding`. The rows named in CO-01, CO-02, CO-05 and CO-06 (165-166, 82, 114, 11, 14, 148)
are wrong today too. All of these must be corrected before the resolver reads them; everything below assumes the corrected rows.

Some automatic values depend on the build: `tau_combination` on the mods, `compression_radius` on radius mods,
`gauge_fill` on hits per second, Noctua's fragments on punch through (RG-10). For these, steps 2 to 7 give a formula, not
a constant, and the engine evaluates it per build.

### 3.2 Evidence levels

The level says **how the value is known**. A value from a test carries the date and the game version of the test (`tested`, 3.5).

| Level | Meaning | Shown in the UI | Flagged |
|---|---|---|---|
| `user` | the user chose this value | "set by you" | no |
| `measured` | the wiki publishes numbers for this attack (a catalogue row with damage values, a worked number); or, where the wiki leaves the point open, an in-game test of ours | "measured, wiki" or "measured, our test" | no |
| `reading` | a tester's numbers for this attack in a reputable community sheet: damage without mods, expected and observed. The readings used are of February 2022 (PB22, Update 31.1.0) and April 2023 (PB23) | "measured by a community tester, April 2023" | no |
| `verdict` | a first-hand result for this attack in the WFCD list without a published number, or a row it ticks "retested" | "tested by a community tester; no numbers published", with the update if the sheet gives one | no |
| `listed` | a wiki tick, table word or percentage without a published number, for this attack or for the whole weapon | "listed by the wiki; no numbers published" | no |
| `stated` | a sentence on a page, in a patch note or in the page's rule for a class of attacks | "stated by the wiki"; the page on expand | no |
| `rule` | a data field states it, or a formula of ours with no known counterexample on the attacks it covers | nothing; the rule on expand | no |
| `wiki_assumed` | the wiki has no result for this attack and says what to assume: its rule for unlisted attacks, an entry marked "Likely", a tick whose shot type is not this attack's, or a text about the weapon that does not name this attack | "assumed by the wiki; no test reported" | no |
| `situational` | no source can know it, because it depends on aim, distance or play | "depends on how you play" | no |
| `known_bug` | the wiki reports that the game deviates from the described or intended behaviour; the value follows the game. Carries the date the bug was last reported and the intended value | "known bug, reported <date>" | no |
| `inferred` | the wiki is silent on this attack; the value is copied from a relative, or follows a pattern of ours | "inferred from ..." | **yes** |
| `second_hand` | the value is the wiki's assumption (`wiki_assumed`); the only report about this attack itself is one a sheet marks as second-hand, not owned or not officially tested | "assumed by the wiki; only a second-hand report" | **yes** |
| `guess` | the wiki is silent and nothing suggests a value, so the default was applied | warning | **yes** |
| `conflict` | the sources still contradict each other after R-G and R-F (a) to (c), or a reading contradicts a later wiki text that names no test; the value is the one 3.1 names, else the curator's choice, and the other value is stored as an alternative with its source | warning, both sources named | **yes** |

The kinds of evidence, strongest first: numbers (`measured` on the wiki, `reading` in a sheet), a test without numbers (`verdict`), a tick or
whole-weapon entry (`listed`), prose (`stated`), an assumption (`wiki_assumed` when the wiki makes it, `inferred` and `guess` when we do).
Hearsay (`second_hand`) adds nothing. For CO each record also keeps the code of the round-two table (T1 to T5, S1, S2, A), so the report can tell a tick for one attack (T4) from a tick for a weapon with several
attacks (code A there, `listed` here), and for a sheet result the code of `SH §10` (R, V, V2) with tab and row.

Every record or rule of a flagged level names the alternatives worth comparing. Where 3.4 names none, it is the other value of a
two-valued field; for R6 and R7 it is the other of `adding` and `multiplying`. An unflagged row may carry an alternative too, for
example the older wiki value of the Acceltra.

The user's attention is drawn only for flagged levels (7.4). When an override replaces a value of any level, the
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
(CO-05, WF r320; intended: the attack's own), and Latron Prime's extra Incarnon projectiles use Latron stats (R2-IN-01); Corecracker's alt-fire multiplies CO (DP-08, CO-09; intended: `adding`); the
Evolution II flats of Obex and Destreza do not function (WB-15, notes of 2026-10-28); Ack & Brunt's flat ignores the stance
multiplier (ML-02; the other Genesis melee weapons do the same by a verdict, BP-07); Beguiling Lantern does not reach overguard (FB-12); Ignis Wraith's area damage can headshot (DP-12).

### 3.4 Detection rules

Rules are tried in the order listed for each field. "Wiki" rules are step 4 of E-10.1, "ours" step 7. "Accuracy" is quoted only where an audit measured it. Field names are
those of `Module:Weapons/data` unless stated.

**BP-01, BP-02 (CO mode and ratio).** The per-attack answers are in the round-two table (`round2-2026-12-co-per-attack.md` §2: 867 rows),
corrected by the sheet results of `SH §4.3` and `SH §10` (428 attacks covered; 251 rows change their level, 19 their value or gain a conflict); these rules
reproduce it. An attack's kind always comes from the module's `ShotType`, never from the CO page's "Projectile Type"
column, which is wrong for six hitscan forms (R2-CO-06).

| Rule | Source | Predicate | Result, level | Notes |
|---|---|---|---|---|
| W1 | sheet or wiki, attack | (weapon, `AttackName`) has a hand record (sheet results are hand records), a catalogue row, or a checklist entry whose wording names this attack or mode. " (Atmosphere)" is stripped only if `ShotType` is equal in both records; kitgun grip names are stripped | the row: `measured`, `reading`, `verdict`, `listed` or `stated` | the space record of an arch-gun is `inferred`, except Corvas, which was tested there: the checklist's heading is "Archgun (Atmosphere)". The `ShotType` condition matters for 7 arch-guns (CO-04) |
| W2 | wiki, general | explosion of a projectile | `none`, `stated` | "Projectile Explosion Radius" gets no CO; 17 of 17 tested. Torid's and Mutalist Cernos' clouds have rows |
| W3 | wiki, general | explosion of a hitscan shot | `adding`, directly hit target only, `stated`; the ratio by W1, else W6 | 16 of 16 tested, all listed ones on the parent's damage; Vulcax AoE is `none` by row. The explosion of a **beam** takes it on every target, also without a direct hit (04 D4a; WF r32, r90, r153, r160, r324) |
| W4 | wiki, general | embedded cloud: gun attack, `ShotType = AoE`, `EffectDuration` present, parent is Projectile | `adding` on the embedded target, `stated`; ratio as W3 | Ferrox and Tenet Ferrox "Attraction Field" are `none` (named on the page); all three tested clouds differ from each other |
| R0 | ours | melee slam or other melee radial; `ShotType = DoT`; any other AoE without its own row | `none`, `rule` | no known error. The Alternox pair's pulses have no `ShotType` (only `Trigger = "DoT"`), so they need their record below |
| W5 | wiki, weapon | a checklist entry for the whole weapon, and the attack is a direct hit | its word: "Additive" `adding` 1.0, "Multiplicative" `multiplying`, "No Effect" `none`; `listed` with a tick, `wiki_assumed` with "Likely" or when the entry's shot types do not include the attack's kind | "Multiplicative" is not carried to a hitscan or beam attack, nor to an attack of a weapon whose catalogue rows or page name another attack as the multiplying one: the first go on down this list, the second are flagged (table below) |
| W6 | wiki, general | any other primary or secondary attack, and any ratio the rules above leave open | `adding` 1.0, `wiki_assumed` | "Anything not listed should be assumed to be Additive with +100% bonus" (CO page §Primaries, §Secondaries). The parent ratio (own explosion) or a relative's ratio is stored as the alternative |
| R2 | ours | arch-gun, exalted, robotic or melee attack with the same non-empty `Family`, `AttackName` and `ShotType` as an attack with a row | that attack's mode, ratio, `co_ref`, fixed base and `co_omit`, `inferred` | 56 of 57 tested pairs of relatives agree; the exception is Sporelacer. Not used on primaries and secondaries, where W6 answers |
| R4a | ours | melee strike (stance hit, slide, aerial, heavy; no `ShotType` in the data) | `adding` 1.0 times the stance ratio r_in of 07 E-7.21, `rule`; the hit's own CO multiplier instead of r_in for the inputs that PB23 lists, `reading` | the melee formula of `W:Condition_Overload` §Notes (04 §2.4); per hit: AC-192 |
| R4 | ours | any other `ShotType = Hit-Scan` | `adding` 1.0, `rule` | no hitscan attack is listed as multiplying |
| R6 | ours | companion weapon (`Slot = Robotic`) and Projectile | `multiplying`, `guess` | 9 of 10 tested; Stinger is the exception |
| R7 | ours | everything else: projectiles of arch-guns and exalted weapons, thrown and projected melee attacks | `adding` 1.0, `guess` | the CO page has no default sentence for them |

Applying W5's last sentence: no attack is flagged by it any more. The eight attacks it concerned were tested and all add (`SH §5.2`).

Retired: R3 (charge ratio from an uncharged sibling) and R5, R5c (parent ratio), because W1 and W6 answer first wherever they applied.
Without the catalogue, the old defaults reproduce 276 of the 380 tested gun attacks; with it 358 (round-two CO §3.3). No property of
the data separates multiplying from adding projectiles, and the share depends on the sample: in the readings of 2022 and 2023,
the only unselected one, 55 of 190 projectile hits multiply (29 %, `SH §8`). The UI may quote that with its date.

Hand records for CO, after R-F and R-G. All are `co_mode` unless stated. A date is the date of the test. The table lists the records that
differ from what the rules would give or need an alternative; the other readings and verdicts of `SH §10` confirm a rule's value and only raise its
level, and they are kept as records too:

| Weapon, attack | Value | Level | Basis |
|---|---|---|---|
| Fulmin Prime (Semi-Auto Mode), Akarius (Rocket Impact) | `multiplying` | `reading`, 2023-04 | PB23 Primaries r57 550 → 3,789; Secondaries r4 68 → 740 (Akarius also PB22 r3) |
| Coda Bubonico (Auto, Burst), Trumna Prime (Grenade Impact), Epitaph Prime (both shots), Onos (Normal Attack), Coda Catabolyst (both reload impacts) | `multiplying` | `verdict` | WF r95, r96, r213, r328, r329, r268, r308; CO-03, R2-CO-07 |
| Steflos Prime | `multiplying` | `stated` | CO-03, R2-CO-07; WF r199: not owned |
| Latron Wraith and Mk1-Paris (Incarnon Form) | `multiplying` | `listed` | CO-03; named in no sheet |
| Stahlta, both direct hits | `multiplying` | `reading`, 2023-04 | PB23 r122 59 → 409, r123 675 → 13,956 (critical); catalogue rows, page and checklist agree |
| Scourge and Scourge Prime, primary fire | `multiplying` | `reading`, 2023-04 | PB23 r114 70 → 482, r112 80 → 551; both weapon pages agree (CO-15) |
| Scourge "Spear Throw Impact", Scourge Prime "Spear Throw" | `adding` 1.0 | `reading`, 2023-04 | PB23 r115 145 → 618, r113 194 → 823; PB22 r92; WF r21, r23. Catalogue rows 68 and 69 say multiplying; they were copied from a list whose own throw row says "Adds" |
| Acceltra, Rocket Impact | `adding`, ratio 0.743 (26 of 35) | `reading`, 2023-04 | PB22 r2 and PB23 r2: 35 → 134 (28 would read 137.6, multiplying 241); the wiki's current row and WF r6 agree. The earlier wiki values (28; a second, multiplying rocket, until 2025-05-22) have no reading: history only (R2-CO-04, R2-CS-13) |
| Acceltra Prime, Rocket Impact | `adding`, ratio 1.0 | `verdict` | WF r7, 100 % on its own 44; no reading. The alternatives 0.743 and 0.591 (R2-CS-05) are dropped |
| **Flagged:** Opticor and Opticor Vandal, Charged Shot (direct hit) | `adding`, ratio 1.0; alternative 0.5 | `conflict` | reading of 2022-02 (Update 31.1.0): PB22 Hitscan r5 1,078 → 4,582, r6 419 → 1,780; WF r167 "CO respects charge bonus". Both pages, since 2023-08-23, without a test: "scales from the quick shot damage" (R2-CO-02) |
| **Flagged:** Daikyu, Charged Shot | `adding`, ratio 1.0; alternative 0.5 | `conflict` | readings: PB22 r28 755 → 3,207 (2022-02), PB23 r40 755 → 6,416 (2023-04, critical); WF r117. The checklist, later, without a test: "only applies to uncharged (base) damage" (R2-CO-08) |
| Evensong, Quick Shot | `adding` | `verdict` | WF r122; wiki edit of 2025-07-11 (R2-CO-05) |
| Kuva Bramma, Cluster Bomb Contact | `adding`, parent base (ratio 3.82) | `reading`, 2022-02 | PB22 r45 61 → 462 gives a base of 187; named on the CO page |
| Castanas and Sancti Castanas | `none` | `measured` | rows 102 to 104 beat the whole-weapon tick |
| Mausolon, both radials | `adding`, ratios 2.5 and 0.33 | `verdict` | WF r464, r465; rows 180, 181 beat the whole-weapon entry |
| Tenet Agendus, Energy Disk | `multiplying`, ratio 0.2, `co_omit = {combo}` | `measured` | CO-01 |
| Braton and Burston families, Incarnon radial | `adding`, own base, ratio 1.0, direct target only | `measured` | CO-06; own base and parent base are equal |
| Ballistica Prime and the Kunai pair, Incarnon Form | `multiplying`, flat included | `measured` | R2-IN-18 |
| Innodem, Dagger Projectile | `adding`, ratio 2.0, `co_omit = {body part, stance}` | `measured`; the omissions `stated` | row 156 and the page's formula (CO-15); WF r383 confirms 200 %; the omissions also hold for its strikes |
| Destreza pair, spectral rapiers | `adding`, ratio 2.0 | `measured` | row 153 |
| Orvius, Hover Attack (10 per tick, AC-151) | `adding`, ratio 21.5 (on the quick throw's 215) | `verdict` | WF r416 |
| Exalted Blade family, light / heavy waves | `adding` 2.0 / `multiplying` | `measured` (Umbra); `verdict` | rows 188, 189; WF r426 to r431 for all three blades |
| Desert Wind waves | `adding` 1.0, not times r_in; the waves of the first heavy, slide and forward block: `none` | `verdict` | WF r432 (AC-196) |
| Stropha, heavy shot / normal shots | `adding` 0.25 with `co_omit = {combo}` / `adding` 1.0 with `co_omit = {stance}` | `measured`, the omission `verdict` / `verdict` | row 162, WF r437, r438 |
| Shield throws of Cobra & Crane pair, Sigma & Octantis, Tak & Lug | `adding` 1.0 | `verdict` | WF r396 to r399 |
| Okina pair "Spectral Dagger", Ack & Brunt "Spectral Axe", Tatsu pair "Soul Swarm Projectile" | `multiplying` | `stated` | CO-07; for the axe the page beats the checklist's "No Effect" for the weapon. WF r389, r372, r440 confirm 100 %, and for Okina that universal damage multiplies it |
| Ceramic Dagger "Spectral Dagger" | `multiplying` | `stated` | CO-07; WF r376 second-hand |
| **Flagged:** Caustacyst "Corrosive Wave" | `multiplying`, ratio 1.0; alternative ratio 8.5 | `conflict` | the checklist's tick for the weapon and a page note copied from a gun, against WF r406 "Sludge Trail", 850 %, first-hand, math unknown. Coda Caustacyst follows by R2, `inferred` |
| Corecracker, Alt-Fire | `multiplying`, intended `adding` | `known_bug` | CO-09, DP-08; WF r283 |
| Grimoire "Active Attack" / "Normal Attack" | `none` / `adding` 1.0 | `verdict` | WF r332, r331; CO-09 |
| **Flagged:** Vondar "Alternate Fire" | `none`; alternative `adding` 1.0 | `conflict` | a page line of 2026-12-25 (CO-09) against WF r216, which is second-hand and never sets a value |
| **Flagged:** Vondar "Primary" | `adding` 1.0; alternative `multiplying` | `second_hand` | W6; WF r215 second-hand |
| Artemis Bow "Concentrated Arrow ..." | `none` | `verdict` | WF r31, also readings PB23 r14 and PB22 r6. The readings of the bow without the augment are from before the Update 36 fix and are not used |
| Alternox pair "Alt-Fire Contact", Javlok "Spear Throw Impact", Nataruk "Quick Shot", Nunchasa "Charged Shot", Phantasma pair "Plasma Bomb Impact", Onos "Incarnon Form Held Damage" | `adding` 1.0 | `reading`, 2023-04 (Alternox, Javlok, Nataruk, Phantasma pair); `verdict` (Alternox Prime, Nunchasa, Onos) | the eight attacks that were open: PB23 r8, r62, r84, r102, r104; WF r27, r130, r269 |
| Alternox pair "Alt-Fire Damage over Time" (pulses) | `adding` 1.0 on their own 50, `direct_target_only` (the enemy the orb sticks to) | `reading`, 2023-04; Prime `verdict` | PB23 r9 50 → 212; WF r25, r27; no `ShotType` in the data |
| Mutalist Quanta, Infested Orb | `none` | `reading`, 2023-04 | PB23 r79 10 → 27; adding would read 43 |
| Gammacor and Synoid Gammacor, Incarnon Form | `multiplying` | `verdict` | WF r257, first-hand; the checklist's "Additive" speaks for the weapon and names "Hitscan" |
| Lizzie, the four waves | `multiplying` | `verdict` | WF r33; the checklist's "Likely Additive" is not ticked |
| Cortege (Atmosphere), Grenade Impact | `adding` 1.0 | `verdict` | WF r448; the checklist's "alt-fire Multiplicative" is not ticked. The space record follows, `inferred` |
| Corvas, both shots: space / atmosphere | `multiplying` / `adding` 1.0 | `verdict` | WF r451, r452 / r449, r450 |
| Ferrox and Tenet Ferrox, "Spear Throw" (listed 50) / its contact hit (150; 200; hand-authored child, AC-191) | `none` / `adding` 1.0 | `reading`, 2023-04 | PB23 r52, r54 / r53, r55; WF r15, r17 |
| Simulor pair, Orb Launch | `none` | `verdict` | WF r192, r193: no contact damage; the module lists 0, so no number changes |
| **Flagged:** Scyotid "Semi", the listed 40-damage hit | `none`; alternative `adding` 1.0 | `conflict` | the weapon page: "Damage is not affected by mods"; WF r301 says 100 %, first-hand. The unlisted 320-damage grab is `none` in both (row 140, WF r302) |
| Zenistar, Disc Impact | `adding`, ratio 10.4 | `measured` | row 169, confirmed first-hand by WF r443 (1,040 %); the weapon page's undated sentence "does not affect the disc's damage output" names no test and loses under R-G (CO-15, ML-32) |
| **Flagged:** Ballistica and Rakta Ballistica, Incarnon Form | `multiplying`, alternative `adding` | `conflict` | the edit that added the Prime's row says "ballistica incarnon is multico"; the rule for unlisted attacks says adding (R2-IN-03). WF r242, r245 say multiplying, second-hand |
| **Flagged:** Gorgon line (3) and Vectis pair, Incarnon Form | `adding`, alternative `multiplying` | `second_hand` | W5 (the entry names only "Hitscan"); WF r73 (form not owned), r92 (gold) |
| **Flagged:** Zylok pair, Incarnon Form Radial Attack | `adding`, own base, ratio 1.0; alternative parent base (0.667 Zylok, 0.714 Prime) | `conflict` | row 148's 776 → 700 mixes the two variants; WF *How to test* r48 to r51 and RA38 r213 name the direct hit's base (500; 400) |
| **Flagged:** Hate "Spectral Blade" | `adding`, alternative `multiplying` | `guess` | the page says CO applies, not how; the checklist is empty (CO-07); WF r382 says 100 %, math "Unknown". The two are equal without universal weapon damage |

The Incarnon forms of Strun and Strun Prime, Lex and the Torid beam (`verdict`: WF r87, r267, r90) and the normal attack of Dera and Dera Vandal
(`reading`: PB23 r42, r41) add as W5 says. Strun Wraith and Mk1-Strun are named in no sheet: W5, `wiki_assumed` (R2-CO-09, R2-IN-03). For the
normal fire of Genesis guns the WFCD list prints percentages computed from base damage; they are no tests and change no level.

**BP-03 (Primary Compression mode)**, from CO-13, WB §4 D1, GC §4 and round two:

| Rule | Source | Predicate | Result, level | Notes |
|---|---|---|---|---|
| C1 | wiki, sheet | (weapon, attack) is in the page's table | the row, `listed`, or `verdict` when the WFCD list ticks it "retested"; "Bugged" gives `none`, `known_bug`; "Doesn't Work" gives `none` | nothing here is a `reading`: no source publishes a number. The 19 ticked rows (note beside them: "Last checked: u45.0") are in `SH §6.2`, among them Stahlta alt-fire, Acceltra, Komorex, Torid and Morgha primary fire. The bugged rows beat the sheet's older ticks. Rows without a test after Update 45 (Arbucep, Kuva Ayanga, Grattler, Cortege, Larkspur, Morgha alt-fire) decide like the others |
| C2 | wiki | trigger Held, or a beam attack with an area component | `none`, `stated` | "Does not work on Continuous Weapons or beam attacks with an AoE component" |
| C2a | ours | no AoE child; a radial whose own parent is a cluster child (the explosion or contact of a bomblet, 06 §9.1); a radial with `EffectDuration` (cloud or field) | `none`, `rule` | Torid's cloud multiplies (by C1); Stahlta's automatic fire falls here (CS-T09); the sheet keeper's document agrees: "Only applies to hits that have a radial attached to them as far as I can tell" |
| C3 | ours | AoE child of a Projectile | `multiplicative`, `inferred` | the direction is right on all 72 weapon rows with a known parent (CO-13) |
| C4 | ours | AoE child of a Hit-Scan attack | `additive`, `inferred` | right on every additive row |
| C5 | wiki rows, sheet | a direct hit with an explosion child | the child's mode; BP-04 = the child's modded radius; the child's level | the rows read "Alt-Fire + AoE", "Primary Fire + AoE" (R2-CS-02), and the keeper's document says "applies to both the radial and the direct hit that generated the radial" (`SH §6.1`). Stahlta's charged hit × 6.76, Acceltra's impact × 4.2 at rank 5 |
| – | | parent without a `ShotType` and without a row | `none`, `guess` | step 8 |

Kitguns: the table's kitgun rows (GC §4) join with the grip name stripped, after the chamber has been split into a
direct hit and an explosion (RG-02). No audit quotes their values, so they are unknown here. A row that names one charge
state answers for that explosion only; the other one, and a chamber without a row, falls to C3 or C4 through its parent.

**Other fields**

| Field | Rule, in order | Level | Accuracy and known errors |
|---|---|---|---|
| BP-04 | record radius (Quanta 0.5 m, Simulor 5.0 m, Mausolon primary while aiming in alt-fire 8.0 m, Vectis headshot explosion reads the embed, Sporothrix without Volatile Variant's +4 m); a direct hit: its explosion child's modded radius (C5); else own modded radius | `stated`; `rule` | WB-13: 80 % per metre read holds on every table row except Battacor, a page error |
| BP-05 | `ExtraHeadshotDmg = -2` → `one_x` | `rule` | 9 attacks, no known error (DP §4 P-7) |
| | row of the 1× list of `W:Enemy_Body_Parts`, or a record (Athodai Prime alt-fire, Nunchasa alt-fire, both Sporelacer direct hits, Coda Bassocyst alt-fire: DP-12, RG-30) | `listed`; records `stated` | about 15 attacks from the list. Ignis: `one_x` (the list, changed on 2026-12-23, is newer than the weapon page that says it can headshot). Ignis Wraith: `normal`, and its area damage `can_headshot`, `known_bug` (DP-12) |
| | radial attack → `body_only`; `torso_only` and `radial_parent_part` attacks (Regulators, Zymos "Headshot Explosion") keep their record of 02 §4.10 and have no row | `rule` | children named "… Headshot …" are headshot-only by name (7 attacks, all right, RG §4 P-13); that is data, not this field |
| | any other direct attack → `normal` | `rule` | the 1× list names the exceptions (DP §4 P-7) |
| BP-06 | spectral projectiles of Ack & Brunt (+150), Hate (+30) and Ceramic Dagger (+100, +120) → `does_not_apply`; Ceramic Dagger's +80 → `applies` to the daggers | `stated` | WB-15, ML-33. Whether the +80 reaches the dagger's explosion is not stated: it follows the dagger, `guess` |
| | Okina pair: daggers → `applies`, melee hits → `does_not_apply`; Stug → `once` | `stated` | WB-15 |
| | Obex pair and Destreza pair, melee strikes and rapiers → `does_not_apply` | `known_bug`, intended `applies` | the pages of 2026-10-28; for Destreza they beat DE's older 43.0.7 note (WB-15) |
| | Lato Vandal form → `once` (+22 per shot, 11 per pellet), alternative per pellet; Lato and Lato Prime form → `once` | `measured`; `inferred` | the catalogue's 152 and 174; the Lato page does not say "per pellet" (R2-IN-05) |
| | a page or a printed total covers the attack (round-two Incarnon catalogue, line "Flat damage of Evolution II reaches", marks S and T) → `applies` | `stated`, `measured` | among them Soma, Vectis, Sybaris, Braton, Burston, Zylok, Atomos, Bronco, Vasto |
| | any other attack of the weapon → `applies` | `wiki_assumed` | the perk text raises the weapon's base damage; on 22 of the 45 lines no page names every attack, mostly the blast of a projectile form (R2-T11) |
| BP-07 | every Genesis melee weapon `no` (Ack & Brunt included), alternative `yes` | Ack & Brunt `known_bug`; the others `verdict` | WF r369 on Genesis melee weapons in general: "The added damage also ignores stance multipliers". The pages of the others are silent (ML-02) |
| BP-08 | Miter Plentiful Mayhem `after_damage_mods`; Secondary Dauntless `base` | `stated` | the Dauntless page says "increase the weapon's base damage" (DP-07); whether per pellet and inside the CO base stays open (IGT-47) |
| BP-09 | melee `AttackName` starts with "Spectral" → `universal_only` | `stated` | 4 weapon families, 5 records, all confirmed by their pages (WB §4 D2) |
| | records: Tenet Agendus and Tenet Grigori disks, Tatsu souls, Caustacyst pair "Corrosive Wave" → `universal_only`; "Corrosive Pool" → `melee_only`; Wolf Sledge → `two_bucket`; Exodia Epidemic → `single_bucket`; Glory alternate fire → `no_base_mods`; Scyotid alternate fire → `no_base_mods`, and its record also sets `unmoddable_damage` (RG-08) | `stated`; Wolf Sledge `verdict`; Exodia Epidemic `guess` | ML-04, CO-07, RG-33, RG-08; WF r442 ("Weapon Damage is multiplicative to Melee Damage and CO"). Exodia Epidemic: no statement found (ML-04), so today's value stays; alternative `universal_only` |
| | glaive throws and their explosions, Exodia Contagion → `two_bucket` (04 §3.4 M1, M2) | `rule` | – |
| | other melee projectile → `standard` (04 M4); strikes, slams and gun attacks → `standard` | `guess`; `rule` | 04 OQ-405; alternative `universal_only`, which every melee projectile with a page statement turned out to be. Destreza's rapiers: alternative `melee_only` (WF r378, second-hand). Corufell's projectile is confirmed `standard` for Pressure Point (WF r423) |
| BP-10 | `m·Str − 1` | `guess` | 01 OQ-109. The inspiration uses `m·Str` for Corecracker but not for Neutralizer, so it is no evidence either way (DP-08) |
| BP-11 | stance entry with D % > 0, its hand-named data attack with total T, Normal total N: abs(T/(N·D/100) − 1) ≤ 0.02 → `as_data`; else abs(T/N − 1) ≤ 0.005 and D ≠ 100 → `scaled`; else a record is required | `inferred` | ML §4 P-05, 22 entries. Vinquibus "Gunshot" matches `scaled` without any page behind it: `guess`, alternative `as_data` |
| | records: Verdilac "Energy Wave", Argo & Vel "Heavy Attack Glaive" and its AoE (3×), Hate "Spectral Blade" and its explosion (by the launching strike) → `scaled`; Arum Spinosa, Quassus pair, Tenet Agendus, Tenet Grigori, Caustacyst pair, Tatsu pair, Zenistar → `as_data` | `stated` for `scaled`; `inferred` | ML-05, ML-06, ML-33; 07 table 9-C for the rest. Sigma & Octantis stays unmapped (07 OQ-727) |
| BP-12 | records of ML-10: Arum Spinosa, Quassus, Argo & Vel and Corufell take combo, damage and crit; Syam combo and crit; Destreza's rapiers nothing; Zenistar's disc nothing (ML-32); Edun combo only | `inferred`; Syam, Destreza, Zenistar `stated`; Edun and Quassus `situational` | no page names True Steel for the "crit" of the first group (ML-10) |
| | other rows from heavies → {combo multiplier} | `guess`, alternative: all of the set | 07 OQ-717. Who gets the Tennokai bonus is stated only for Edun (not), so it is off everywhere |
| BP-13 | Jat Kusar's heavy explosion → `flat` | `stated` | needs the target within range of the player (ML-09) |
| | Azothane, Block combo → `flat`, 85 Heat with a forced Impact and 4 combo; alternative value 170 | `stated`; the value `conflict` | its input has no direct strike, and the page gives damage and combo "for each enemy hit" (ML-09); the same page also gives 50 % of the slam damage |
| | Gram Prime, Masseter, Masseter Prime, Paracesis (alternative `scaled`) and Korumm's Block combo (alternative `flat`, 1,040 Electricity) → `off` on the struck target | `stated` | the hits exist, but the stance module says that "the radial slam is not applied on direct hit" of a target (07 §7.1). They count for other enemies |
| | any other weapon → `off` | `rule` | the pages say such hits deal minimal damage (ML-08) |
| BP-14 | Vastilok and Sarpa 1 per pellet or bullet; Redeemer 1 per shot; Redeemer Prime 5 per shot; Stropha 1 per pellet | `stated`; `rule` for Stropha | each weapon's own page; the 10 points on the stance page `W:True_Punishment` lose (ML-23) |
| BP-15 | record of RG Table 3.D → 1, with its maximum | `situational` | bounces and repeat explosions depend on geometry |
| | Noctua fragments → 0, alternative 4; fixed 0 when modded punch through is above 0 | `guess`; `stated` | whether fragments can return to the struck enemy is not stated (RG-10) |
| | Boar's Incarnon form, beams on the target → 1, maximum 3 | `guess` | "up to 3 beams"; how many hit a lone target is not stated (R2-IN-09) |
| | Exalted Blade heavy waves → 2, maximum 4 | `conflict` | two pages disagree (ML-30) |
| BP-16 | Corinth (20 m), Morgha mortar (14 m): `burst_only` if T-27 is 0 or at least the arming distance; else `direct_only` | `stated`; Morgha `inferred` | T-27 = 0 counts as "no distance given" **for this rule only** (the audit's default is the burst, RG §5); falloff still reads 0 m. For a point-blank shot the user picks `direct_only`. That the direct hit and the burst exclude each other is stated for Corinth and carried over to Morgha (RG Table 3.D) |
| | Acceltra pair (7 m): `direct_only` when 0 < T-27 < 7 m, else `both` | `stated` | "will not explode if they make contact ... within that range" (R2-CS-04) |
| | Kuva Grattler (Atmosphere), Mutalist Cernos cloud: `both`, as today | `situational` | they need a surface behind or near the target |
| BP-17 | Phage, Phantasma → MS0 − 1; Phantasma Prime → MS0, alternative MS0 − 1 | `stated`; `guess` | the weapon pages give numbers (7.0 to 14.2, 6.0 to 12.0) and beat the general formula (RG-25); the Prime's page is silent |
| BP-18 | Tenet Detron and Latron Prime's form → only pellets above the innate count (j ≥ 10; j ≥ 1); else all but the first | `stated`; `guess` | the two readings are equal when the innate count is 1 |
| BP-19 | Tenet Detron "Normal Attack" → `donor`; every other attack, its "Burst Shot" included → its own | `known_bug`; `rule` | CO-05 |
| | Latron Prime, Incarnon Form and its blast → `donor` (plain Latron) | `known_bug` | both pages' §Bugs (R2-IN-01) |
| BP-20 | gauge record that fills by own hits or time (Noctua, Grimoire, Nunchasa, Vondar) → `computed`: uses per second = (per_second + per_hit · hits per second) / size, with the numbers of RG-09; by kills → `single_use`, and T-42 adds further uses as today. Glory's alternate fire needs marks from earlier shots, and no fill model is proposed → `single_use`. Guard: `AmmoCost = 0` with `Magazine > 0` requires a record | `stated`; by kills `situational`; Vondar and Glory `guess` | the guard finds 10 records and misses Trumna, Battacor, Noctua, Grimoire, Nunchasa, Vondar and Glory (RG §4 P-08). Vondar: whether each projectile counts is unknown (RG-09) |
| BP-21 | record of RG-27; name contains "While Aiming", "Lock-on" or "Zoom" → `aimed`; else T-38 | `stated`; `rule`; `rule` | the name pattern misses Quatz and every "cannot zoom" mode (RG §4 P-14) |
| BP-22 | `hold` | `situational` | the shape of Phenmor's decline is assumed linear (RG-12) |
| BP-23 | the 21 weapons of RG Table 3.B whose page gives another start than 0.20 (0.15 to 0.45) → the page value | `stated` | R-F (c): the weapon page beats the U22.14 patch note. Below 0.5 % of window DPS (RG-14) |
| | other held beams → 0.20 | `stated` (`W:Continuous_Weapon`) | Onos's held beam has no such ramp: record of RG-15 (up to 2.5×) |
| BP-24 | Zymos homing spores → twice | `stated` | WB §3.1 |
| BP-25 | T > 0 and a physical type named by an active physical mod or riven row, with B'_p > 0 and total bonus above −100 %: first in slot order, last listed first inside one mod → Bind, Marrow or Rend; else plain Tau. Per attack, never per weapon | `stated`; two physical traits on a riven, or an ineligible first type: `guess` | DP §4 P-1 to P-3, GC-06. For Rending Strike the wiki's example gives Marrow |
| BP-26 | `on` | `conflict` | `W:Status_Effect` (rewritten 2026-12-23) speaks for it, the Tau page says "from all other status sources" (DE-14) |
| BP-27 | melee with `IncarnonDuration` (24 records) or Praedos, Innodem, Ruvox, Thalys: `on` when Evolution I is installed; guns: `form_only` | `situational` | ML §4 P-13, RG §4 P-06 |
| BP-28 | the record's class, evaluated by T-02 exactly as 00 §6.2 says: class (b) passives follow the attack's own events under `simulated`, class (c) passives take the user's stack and uptime inputs, default maximum | the record's level | RG §5 TG-RG-01; ML §5. See 3.7 for the audits' different default under `simulated` |
| | passives that need a special action → off in every mode until the user switches them on: Coda Bassocyst's mercy kill, the sprint reload of Acceltra and Akarius. Reconifex's active reload → on under `all_max` only | the record's level | RG §5 TG-RG-01, -07. The Reconifex row also decides its Heat extra hit (BI-03) |
| | Dread, normal form → counted by the schedule under `all_max` and `simulated`, like T-12, and off under `none`: ×2 from the third consecutive hit, ×3 after 90, reset after 5 s or a full miss; the user may fix ×1, ×2 or ×3 | `stated` | RG-01, RG §5 TG-RG-02. One uncited page note, which decides under R-F: "After landing 2 consecutive hits ... all subsequent shots". The Incarnon form does not use it |
| | Tatsu pair, stored charges at the start → 5 under `all_max`, 0 under `simulated` and `none`; up to 9 with Revenant; the first slide spends them and one living target gives none back | `stated` | ML-19, ML §5 |
| BP-29 | Boar, Strun, Ballistica Prime, Kunai, Vasto, Felarx → `divided`; Lato and Boltor forms → `divided`, alternative `per_pellet` | `stated`; `inferred` | R2-IN-02. The pages of Boar and Strun already print the divided value; the record stores the total per variant |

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
value = "multiplying"
level = "stated"
evidence = "S1"                       # code of the round-two table
sources = ["W:Scourge", "AUD-CO-15"]
alternatives = []

[[field]]
field = "co_mode"
attack = "spear_throw_impact"
value = "adding"
level = "reading"
evidence = "R"                        # code of community-sheets section 10
tested = "2023-04"                    # date of the test; "" when the sheet gives none
sheet = "PB23 Primaries r115"
reading = [145, 618]                  # damage without mods, damage observed
alternatives = []

[[watch]]                             # the sentence this record rests on
page = "Scourge"
revision = 0                          # filled in by the build tool
sentence = "multiplicative to base damage sources on direct hits from primary fire"
```

- **Results from sheets** are always hand-kept records, copied from `research/findings/round2-2026-12-community-sheets.md` (sections 4.3 and 10);
  the build does not fetch the spreadsheets. `tested` and `sheet` are required at the levels `reading` and `verdict` (`tested` may be empty for a
  verdict). A record is stale when the wiki's row for the attack changes with an edit that mentions a test, or when a patch note names the
  attack; the data report lists it.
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
| `Condition_Overload_(Mechanic)`, CO Attack Catalog | table | BP-01, BP-02, level `measured`; arch-gun rows, which have only a percentage, `listed`. A sheet record for the attack beats a row that was copied or has no numbers (3.1) |
| the CO Testing page (checklist) | table, one entry per weapon | BP-01, level `listed`, never `measured`: a tick and one word are no numbers (R2-CO-01). An entry without a tick or marked "Likely" is read too, level `wiki_assumed`. It speaks only for direct hits without a hand record and without a row; explosions, clouds, slams, strikes and child projectiles go to the rules. "Additive" gives `adding` 1.0. "Multiplicative" follows W5; "... Multiplicative on Incarnon" speaks for the Incarnon projectile. "only applies to uncharged" gives the uncharged damage as the base of the **charged** attack and says nothing about the uncharged one, which gets `wiki_assumed`. When the "Projectile Types" column does not contain the attack's `ShotType`, the level is `wiki_assumed` (R2-CO-09). An entry without an Incarnon remark says nothing about an Incarnon form of another kind (CO-15: Ballistica). A `reading` or `verdict` record for the attack beats the entry |
| `Primary_Compression` | table | BP-03, BP-04, level `listed`; `verdict` for the rows the WFCD list ticks as retested |
| `Enemy_Body_Parts`, "1x Headshot Multiplier" | list | BP-05 |
| weapon pages | text | watched sentences and guards only, never values |

Rules for the importer:

1. Pages are fetched by revision and pinned in `data/sources.lock.toml`, like modules.
2. Columns are found by title, not position: the CO page moved a column in December (CO-16). Lists are found by section
   heading: the 1× list got its own section on 2026-12-27 (DP-19).
3. Synonyms are declared: "Adds" and "Additive", "Multiplies" and "Multiplicative", "Doesn't Work", "Bugged", "N/A"
   (GC-15); on the Testing page "No Effect" is `none` and "Likely …" is read as above; "Unknown", "Special" and an empty cell give no
   answer and are listed for a curator. An unknown word is an error, never a default.
4. Rows join on (weapon, `AttackName`). 181 of today's non-melee CO rows join directly (CO-16); the rest go through the
   hand map in `data/curated/overrides/co_names.toml`.
5. **The newest page row wins.** 04 §2.14 stays the reviewed table, but when the page's current row differs from it, the page's value is used
   (R-F (c)) and the data report lists the difference so that 04 can follow. Exceptions are the hand records that correct a mapping or a
   printed total, and sheet records, which only a newer *tested* wiki edit replaces (3.1).
6. **Compression rows do not.** The spec holds only the meaning of that table (04 §3.1), so the import is its source, and
   its page date is kept as the date of the bugged rows.
7. A `none` row may not resolve to a weapon's only firing attack unless reviewed (CO-02). Vadarya Prime's row is about its
   lightning, which has no data attack; it joins the hand-authored child "Lightning Strike" (RG-20) and nothing else.
8. If a page's columns no longer match during an in-app refresh, the embedded table stays in use and the refresh report
   says so. A developer build fails.

Results are written to `data/generated/behaviour/*.json`, so a changed wiki row shows up in review as a changed line.

### 3.7 The nine deviations from the audits, decided again under R-F

The first version kept today's rule in nine places against an audit's proposal, because of ruling R-B. Under R-F each was decided again from
what the wiki says. Two follow the audit now (Beguiling Lantern, Paralysis) and one
half does (Azothane); the mini-slams and Korumm are settled as they were; three stayed flagged (stance on the flat, Noctua, Hate); two
are not questions for the wiki. R-G then decided the first of the three.

| Case | Before | Now | Wiki statement |
|---|---|---|---|
| Stance multiplier on the Incarnon flat, Genesis melee weapons other than Ack & Brunt (BP-07) | applied, `guess` | **not applied** (changed by R-G), `verdict` | silent; only the Ack & Brunt page speaks about light strikes. The WFCD list says it of Genesis melee weapons in general (WF r369). At a 200 % strike the two readings differ by 33 % on Ack & Brunt's numbers |
| Combo mini-slams of four heavy blades (BP-13) | off, `guess` | **off, settled** (`stated`) | the stance module: "a combo with a slam attack will only produce one damage instance on direct hit of a target; the radial slam is not applied on direct hit". The weapon pages scale the slam, they do not say that the struck target takes it |
| Korumm and Azothane Block shockwaves (BP-13) | off, `guess` | Korumm **off, settled**, by the same sentence; Azothane **on** (changed), its value flagged | Azothane's input has no direct strike; the page gives the shockwave damage and combo "for each enemy hit", once as 85 Heat and once as 50 % of the slam damage |
| Noctua fragments on the struck target (BP-15) | 0, `guess` | **unchanged, flagged** | silent on the enemy that was struck ("Multiple fragments may target the same enemy"); up to 5 times |
| Beguiling Lantern on overguard (BI-04) | applies, `conflict` | **does not apply** (changed), `known_bug` | the page's §Bugs line "Does not work on Overguard" beats the U37 patch line on the same page (c) |
| Paralysis on overguard (BI-04) | does not apply, `guess` | **applies** (changed), `stated` | "Enemies with Overguard are affected by the Melee Vulnerability, but not by the slow." The same step sets Sea Snares and Sentient Wrath to applies |
| Weapon passives fed by blocking, kills or another weapon, under `simulated` (BP-28) | T-02 as 00 §6.2 defines it | **unchanged, not a wiki question** | it asks how the app simulates play. The two audits disagree, and a different default for passives than for mods would change T-02 |
| Kuva Grattler (Atmosphere) explosion and Mutalist Cernos cloud together with the direct hit (BP-16) | both, `situational` | Kuva Grattler: **unchanged**, `situational`; the page says that it "cannot explode on enemies but must hit a surface", so the explosion counts only with a surface behind the target. Mutalist Cernos: the same, "On contact with surfaces, arrows spawn a small Toxin cloud" | both conditions are stated; whether a surface is near is the player's situation, not a gap of the wiki |
| Hate "Spectral Blade" CO (BP-01) | `adding`, `guess` | **unchanged, flagged** | the page says that CO applies, not how. No difference without universal weapon damage |

### 3.8 Expected results

An implementation must reproduce these.

| Weapon, attack | Field | Automatic value | Level |
|---|---|---|---|
| Vadarya Prime, Normal Attack | `co_mode` | `adding`, 1.0 | `listed` (W5) |
| Vadarya Prime, Lightning Strike (hand-authored child) | `co_mode` | `none` | `measured` (catalogue row 82, moved to this attack) |
| Skana, any stance hit | `co_mode` | `adding`, 1.0 · r_in | `rule` (R4a) |
| Tenet Detron, Normal Attack | `co_mode` | `adding`, 1.0 on 26, for every pellet | `measured` |
| Tenet Detron, pellets j ≥ 10 | `generated_pellets`, `extra_pellet_stats` | above the innate count, `donor` | `stated`, `known_bug` |
| Coda Bubonico, Auto | `co_mode` | `multiplying` | `verdict` |
| Cernos, Charged Shot | `co_mode` | `adding`, 0.5 | `measured` |
| Braton Prime, Incarnon radial | `co_mode` | `adding`, 1.0, own base | `measured`, hand record over the page ratio |
| Kuva Ogris, Rocket Impact | `co_mode` | `adding`, 1.0 | `reading`, 2023-04 (PB23 r87) |
| Kuva Quartakk, Full-Auto | `co_mode` | `adding`, 1.0 | `wiki_assumed` (W6), not flagged |
| Boltor Prime, Normal Attack / Incarnon Form | `co_mode` | `adding`, 1.0 | `reading`, 2023-04 / `verdict` (WF r56) |
| Gorgon, Incarnon Form / its blast | `co_mode` | `adding`, 1.0, alternative `multiplying` / `none` | `second_hand`, flagged / `stated` (W2) |
| Trumna Prime, Auto AoE | `co_mode` | `adding`, 1.0, alternative ratio 1.7 | `stated` (W3); the ratio `wiki_assumed` |
| Stahlta, Alt-Fire direct hit / explosion | `co_mode` | `multiplying` / `none` | `reading`, 2023-04 / `stated` |
| Acceltra, Rocket Impact | `co_mode` | `adding`, ratio 0.743 | `reading`, 2023-04 |
| Opticor, Charged Shot / Charged Shot AoE | `co_mode` | `adding`, 1.0, alternative 0.5 / `adding`, 2.5 | `conflict`, flagged / `measured` |
| Nataruk, Quick Shot | `co_mode` | `adding`, 1.0 | `reading`, 2023-04 |
| Gammacor, Incarnon Form | `co_mode` | `multiplying` | `verdict` |
| Mutalist Quanta, Infested Orb | `co_mode` | `none` | `reading`, 2023-04 |
| Ferrox, Spear Throw / its contact hit | `co_mode` | `none` / `adding`, 1.0 | `reading`, 2023-04 |
| Scourge, primary fire | `co_mode` | `multiplying` | `reading`, 2023-04 |
| Scourge, Spear Throw Impact | `co_mode` | `adding`, 1.0 | `reading`, 2023-04 |
| Zenistar, disc contact | `co_mode` | `adding`, ratio 10.4 | `measured` |
| Ballistica, Incarnon Form | `co_mode` | `multiplying`, alternative `adding` | `conflict`, flagged |
| Redeemer, slam | `co_mode` | `none` | `rule` (R0) |
| Trumna, primary explosion | `compression_mode` | `none`, intended `additive` | `known_bug` |
| Tombfinger (Primary), direct hit / charged or quick explosion | `co_mode` | `multiplying` / `none` | `measured` (row 77) / `stated` (W2) |
| Tombfinger (Primary), charged or quick explosion | `compression_mode` | the table's row; without one `multiplicative` on its own 6.2 m or 1.7 m | `listed`; `inferred` (C3) |
| Stahlta, Alt-Fire direct hit | `compression_mode`, `compression_radius` | `multiplicative`, 7.2 m (the explosion's) | `verdict` (C1, C5) |
| Stahlta, Auto | `compression_mode` | `none` | `rule` (C2a) |
| Braton Prime, Normal Attack with T-03 = `head` | `headshot_rule` | `normal` | `rule` |
| Tenet Agendus, Energy Disk | `damage_buckets` | `universal_only` | `stated` |
| Ceramic Dagger, Spectral Dagger | `co_mode`; `damage_buckets` | `multiplying`; `universal_only` | `stated` |
| Ceramic Dagger, Spectral Dagger | `incarnon_flat` | +100 and +120 do not apply, +80 applies | `stated` |
| Ignis / Ignis Wraith | `headshot_rule` | `one_x` / `normal` | `listed` / `listed` |
| Phantasma / Ignis / Synapse | `beam_ramp_start` | 0.15 / 0.35 / 0.20 | `stated` |
| Phage / Phantasma Prime | `multishot_base` | MS0 − 1 / MS0, alternative MS0 − 1 | `stated` / `guess`, flagged |
| Destreza Prime, melee strike with an Evolution II flat | `incarnon_flat` | does not apply | `known_bug` |
| Lato Vandal, Incarnon Form with Haven Foray | `incarnon_flat` | `once`: 174 per shot | `measured` |
| Latron Prime, Incarnon Form, second projectile | `extra_pellet_stats` | `donor` | `known_bug` |
| Vasto Prime, Incarnon Form with Survivor's Edge | `perk_status_share` | `divided`: 8.3 % per pellet | `stated` |
| Acceltra at T-27 = 5 m / 0 m | `burst_or_direct` | `direct_only` / `both` | `stated` |
| Redeemer / Redeemer Prime | `combo_gain` | 1 / 5 per shot | `stated` |
| Ack & Brunt / Skana with an Evolution II flat | `flat_takes_stance` | `no` / `no`, alternative `yes` | `known_bug` / `verdict` |
| Dread, normal form | `passive_state` (hit counter) | counted; ×1 on hits 1 and 2, ×2 from hit 3, ×3 after 90 | `stated` |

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
Strength for the whole window, with level `guess` (the Snapshotting page is silent on it, R-F (d)), and the user can switch it to `snapshot`. The lists are those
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
| BI-04 | **Reach of a debuff** (advanced, per debuff): affects overguard, affects DoT ticks, affects weapon damage | the mask of 04 §5.7; Beguiling Lantern does not raise DoT except Blast | carries a level like a profile field: Beguiling Lantern on overguard off, `known_bug`; Paralysis, Sea Snares and Sentient Wrath on overguard on, `stated`; Splinter Storm on weapon damage on, `stated` (`W:Damage_Vulnerability` lists it as a general vulnerability); Webbed Embrace, Demonium and Narin's debuffs on overguard off, `guess` (FB-12, FB-13, FB-29) |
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
| CO TG-2 | Disputed CO rows | merged | the flagged levels on BP-01; a separate toggle would repeat it |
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
| RG TG-RG-12 | Beam ramp source | field | BP-23; every weapon takes its own page's value (R-F), so there is no source to switch |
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

Round two adds one field that no audit proposed, BP-29, and no toggle.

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
| `overguard_break` | the excess carries over / is lost | `conflict` | the target has overguard | DE-03: the Overguard page implies carry-over, a module sentence speaks of no "damage spillover"; neither says what happens to the excess. Affects TTK only |
| `health_rounding` | whole numbers per damage instance, in the depleting (`layered`) pass only / off | `stated` | always | `W:Damage/Calculation`; DE-06, DP-14. Both audits round the health deducted there; DE-06 would also round per-hit and DPS figures, DP-14 would not, so those stay unrounded as today. For direct hits the page is not explicit (DP-14) |
| `dot_groups` | grouped by source and pulse or slot / one group per proc | `stated` | the attack procs Slash, Toxin, Electricity or Gas | DE-05; the page does not define "source" |
| `tick_count` | floor / ceil, for Electricity and Gas at fractional duration | Gas `stated`, Electricity `guess` | Electricity or Gas procs with a duration that is not a whole number of seconds | DE-04: `W:Lasting_Sting` names Gas among the effects that round down; Electricity is named nowhere |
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
2. **"Show n settled settings":** the other rows whose "Shown when" holds (`measured`, `reading`, `verdict`, `listed`, `stated`, `rule`,
   `wiki_assumed`, and flagged rows below the threshold of 7.4). Each shows its level in words (3.2) and, for a test, its date, so a tick never looks like a
   measurement and an old measurement never looks new. Every one can be changed there. BP-02 and BP-04 sit inside the
   row they refine, never as rows of their own; BP-23 appears only in this tier.
3. **"Show what does not apply":** the rest of this weapon's rows, with the reason ("needs Primary Compression").

### 7.2 One row

```text
Weapon behaviour                                            1 needs a look · 0 changed by you   [collapse]
  How bonuses stack
  ! Galvanized Shot on Incarnon Form               [ Multiplies         v ]
      The wiki disagrees with itself. Used here: multiplies other damage bonuses, as an editor of the Condition Overload
      page noted for the Ballistica. The page's rule for attacks it does not list says that it adds.
      One plain body hit, 2 statuses:   Multiplies 6,963     Adds 3,584
      Window DPS if it adds:            -n %
      [Use for the whole weapon]   [Sources]
  Show 3 settled settings
```

A row shows the setting in plain words with the attack's name; the value as a control; one line with the reason for the
automatic value, by level (3.2); and, when changed, "Automatic: <value>" with **Reset**. Expanding it shows the sources as
page links with their date, the alternatives, the DPS difference and any known-bug date.

- The hit example is for `co_mode`, so that a user can settle the question with one shot in the Simulacrum (CO §5 TG-1).
  6,963 and 3,584 are the numbers of test IGT-59 (Ballistica, base 640, Hornet Strike, C = 2.4).
- A settled row with a tested value names the test on expand, for example "Measured by a community tester in April 2023; the game has changed
  since".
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

A row is marked when its level is flagged (`inferred`, `guess`, `second_hand` or `conflict`: no test and no clear statement, or sources that contradict each other), the user has not changed it, it is shown for the current build,
and at least one alternative changes the window DPS of the affected attack by 1 % or more. Below 1 % the row keeps its
text but raises no mark. Rows that a test or the wiki decides never raise a mark, however weak or old the evidence: `measured`, `reading`, `verdict`,
`listed`, `stated`, `rule` and `wiki_assumed` say how the value is known, and that is all. Neither do `known_bug` and `situational` rows.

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
- At most 8 alternatives are computed with a normal request, flagged rows first. The others, and any that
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
| Kuva Ogris, Galvanized Aptitude | 0 | 0 | 2 (CO on Rocket Impact, `reading`, and on the explosion) | 1 |
| Nataruk, Galvanized Aptitude | 0 | 0 | 3 (CO on the quick, the charged and the perfect shot) | 3 |
| Opticor, Galvanized Aptitude | 1 (CO on Charged Shot, `conflict` over the ratio) | 1 | 3 (CO on its explosion, on Quick Shot and on its explosion) | 4 |
| Trumna Prime, Galvanized Aptitude, Primary Compression | 0 | 4 (two bugged Compression rows, grenade bounces, grenade gauge) | 6 (CO ×4, aim state ×2) | 5 (BP-02 ×3, BP-04 ×2) |

Marked rows are also open rows. The panel is collapsed until the user opens it, so all six builds show one header line
by default. A perk that depends on the player's state (for example a channelled ability) adds the one section 4 input it
reads.

## 8. Changes this design requires in other documents

Listed, not made. The fixes that the audits ask for in their own right (new statuses, wrong rows, missing catalogue
entries, the baseline) are separate tickets; only changes caused by this design are here.

**`00-overview.md`**
0. §1.4: replace the source order by R-F and R-G as written in `docs/project/decisions.md` (a dated test on the wiki or in a reputable
   sheet first, then the wiki read by (a) to (d); in-game tests for what is left open; the inspiration is no source).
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
E-2.11 reads BP-26; §4.6 reads BP-29.

**`03-status-effects.md`**: §7.1 P4a, §7.3 and §9.5 name the T-44 entries `extra_hit_order`, `tick_count` and
`dot_groups`.

**`04-conditional-bonuses-and-buffs.md`**
1. §2.5: replace D1 to D6 by a pointer to 3.4 (W1 to W6 and the rules of ours) and `co_tested` by the evidence level; the reason for the
   `adding` default is the CO page's own sentence.
2. §2.6 and §2.14: the resolution rule accepts the page import, and a newer page row wins over 04 (3.6). The row corrections of CO-01, CO-02, CO-05 and CO-06
   (rows 165-166, 82, 114, 11, 14, 148) are audit fixes with their own tickets, but **must land first** (3.1), and so must rows 68 and 69
   (Scourge throws, `adding`).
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
   `profile: Vec<ProfileEntry>` with `ProfileEntry { field, value or rule id, level, source, tested, alternatives,
   intended, reported }`.
2. New section "Behaviour profile": the closed enum `BehaviourField` (BP-01 to BP-29), `BehaviourValue`, `EvidenceLevel`
   (fourteen values), and `BehaviourFieldDef { scope, values, visible_if, group, advanced }` in `Rules`.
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
  level: "measured" | "reading" | "verdict" | "second_hand" | "listed" | "stated" | "rule" | "wiki_assumed" | "inferred" | "situational" | "known_bug" | "guess" | "conflict";  // of auto
  changed: boolean /* true = level "user" */; marked: boolean; reason: Message;
  sources: { page: string; revision?: number; date?: string }[]; tested?: { by: "wiki" | "sheet" | "own"; date?: string; game?: string }; bug?: { reported: string; intended: ParamValue };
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
test that every record or rule of a flagged level has an alternative, every `known_bug` record a date, every `reading` a date, a sheet row
and its two numbers, and that no value rests on a second-hand row.

**`docs/architecture/work-breakdown.md`**

| Task | Change |
|---|---|
| T01d | the model types above, T-04 `ImportOnly`, T-44, `state`, `behaviour`; API types and `behaviour.*` message keys |
| T03b | owns `rules/behaviour_fields.toml` (definitions of BP-01 to BP-29) and the descriptors of T-44 and SI |
| T05 | fetches and parses wiki page tables and weapon page text by revision |
| T06, T13 | profile resolution at L0; stages read resolved values |
| T07 | T-23 overrides, Mercy flag, T-44 `overguard_break` |
| T08a, T08b | BP-15, 16, 20 to 23 and 27; BP-07, 11 to 14, T-11 `simulated`, `zenistar_disc` |
| T10 | `behaviour` in the build code; `o.md` conversion |
| T14 | BP-17 to BP-19, BP-24, BP-26, BP-29, magazine-element slot, echo, T-44 entries of 02 and 03 |
| T17 | `BehaviourRow` output and the alternatives |
| T18 | rules W1 to W6, R0, R2, R4, R4a, R6, R7, C1 to C5 and the other rules of 3.4; joins; `data/generated/behaviour/` |
| T19 | loader, guards and watch check for `data/curated/behaviour/` |
| T20 to T22, T29 | the behaviour files of their weapon slots, passives included |
| T24, T25 | Strength source rows; `str_read`, reach and counts of buffs; Invigoration |
| T30, T31 | behaviour panel; state panel, buff inputs, enemy overrides, marks on attack cards |
| T33 | alternatives for finalists |
| T34 | `want.alternatives` |

## 9. Open decisions and unverified points

### 9.1 Decisions for the owner

R-F decides OD-1 and OD-2, so they are removed. **OD-1** (stance multiplier on the Incarnon flat of the other Genesis melee weapons): the
wiki is silent; R-G decided it, by a tester's general statement: not multiplied (BP-07). **OD-2** (effects not proven to reach the struck target): the wiki settles the
heavy-blade mini-slams and Korumm's shockwave (off) and Azothane's (on); Noctua's fragments stay off, flagged. OD-3 to OD-6 are choices about
the app, which the wiki cannot answer; their recommendations stand.

| Id | Question | Recommendation |
|---|---|---|
| OD-3 | Should the app remember behaviour changes per weapon on this computer, so that a corrected weapon stays corrected? | Yes, always visible as "changed by you". |
| OD-4 | Mark a guess only if the alternative changes DPS by at least 1 %? | Yes; the row keeps its explanation either way. Since R-F far fewer rows can be marked, because a wiki value is never flagged. |
| OD-5 | Leave out a single "treat all known bugs as fixed" switch? | Yes; each bug can be switched in its row. R-F fits: the default follows the game as the wiki reports it. |
| OD-6 | Make Ability Strength follow the equipped mods by default instead of a typed 100 %? | Yes, once the Strength table (FB-02) exists. |

### 9.2 Points for the manager

- The audits disagree on where whole-number rounding applies. 6.3 applies it in the depleting pass only; `08` should
  confirm.
- With the owner: where a weapon page and the wiki data module give different numbers, the page value is the default, flagged. The eight open CO
  attacks are settled (they add, R-G). A test of ours that contradicts the wiki goes to the owner (register section 5, end of R-F).
- Four applications of R-G go beyond the manager's list and need a look: the stance multiplier on the flat of all Genesis melee weapons (BP-07) and
  Wolf Sledge's buckets (BP-09), each on one general or single verdict; Zenistar's disc no longer flagged; Scyotid, Zylok's blast and Caustacyst's
  wave newly flagged.
- W6 also gives unlisted hitscan explosions and clouds the ratio 1.0 (Trumna Prime, Battacor, Opticor's quick shots, Onos' charged blast, Gaze,
  Coda Pox), although every listed relative uses the parent's damage. That follows the page's sentence literally; the parent ratio is the
  alternative.
- `inferred` values now raise a mark, because the wiki is silent on them. If that is too noisy for unlisted Compression rows, the
  threshold of 7.4 is the place to change.
- The toggle T-44 and the exceptions to T-02 need the manager's entry in 00 §6 (00 §0.3 reserves toggle ids).
- 3.6 rule 5 now lets a newer page row win over 04 §2.14 at once. The cost is that one bad wiki edit reaches the numbers; the data
  report lists every such change.

### 9.3 Unverified

| Id | Point | Settled by |
|---|---|---|
| OQ-1001 | CO of the flagged attacks: mode of the two Ballisticas, the Gorgon and Vectis forms, Vondar, Scyotid's listed hit, Hate's blade; ratio of the Opticor pair, Daikyu, Caustacyst's wave and Zylok's blast; and the `guess` and `inferred` attacks of arch-gun (space), exalted, robotic and melee projectiles | IGT-58, IGT-59 with round-two T-1, IGT-60, T-4 to T-6, R2-T2, SH-T1 |
| OQ-1002 | (settled by R-F: the page's current rows decide, bugged or untested) whether Stahlta's automatic fire takes Primary Compression: the sheet keeper's document says no | CS-T09 as a check |
| OQ-1003 | (settled by R-F: none, the page excludes beams) | – |
| OQ-1004 | BP-07 (a verdict without a number); BP-11 for Vinquibus; the inferred half of BP-12; Azothane's value (BP-13) | IGT-40, IGT-52, IGT-55; none listed for Vinquibus |
| OQ-1005 | BP-15 Noctua, Boar's beams and bounces, BP-17 for Phantasma Prime, BP-22 curve, Vondar's gauge | IGT-62, IGT-65, IGT-66, R2-T8 |
| OQ-1006 | whether Dauntless' flat counts per pellet and inside the CO base; BP-25 for rivens and ineligible first types | IGT-08, IGT-47 |
| OQ-1007 | BP-26 | DE §6 test 14 |
| OQ-1008 | T-44 entries | DE §6 tests 3 to 8, FB §6 T1, DP §6 Q-4; `second_slash` has none (02 OQ-204) |
| OQ-1009 | BI-02 beyond one melee copy and on slams, BI-04 masks, BI-05 stage, whether Sangodae shares BI-03 | FB §6 T2, T4 to T7 |
| OQ-1010 | when a buff that the Snapshotting page does not list reads Strength | unknown (FB-14) |
| OQ-1011 | which enemies show a Mercy prompt | the unit list of `W:Parazon` (DP-20) |
| OQ-1012 | the cost estimate of 7.5 | a benchmark in T17 |
| OQ-1013 | whether Ceramic Dagger's +80 reaches the dagger's explosion (settled: the progenitor bonus applies to Tenet Detron's donor pellets, WF r320) | no test listed yet (WB-15) |
| OQ-1014 | the kitgun rows of the Primary Compression table | read by the import (3.6); not quoted in any audit |
| OQ-1015 | (settled by R-F: `W:Dread` states the rule; ×2 from the third hit) | IGT-64 as a check |
| OQ-1016 | whether the body part and the faction bonus multiply the CO part of an `adding` attack (00 OQ-001); Innodem's page says no for body part and stance. A **critical hit does**: PB23 r40, r47, r66 (AC-197) | IGT-01 |
| OQ-1019 | Thalys: which bonuses scale the shards and the Chain Shatter detonation (AC-194); five times the listed damage on the gauge-fed alternate fires of Mausolon, Cortege and Morgha (AC-195) | SH-T2, SH-T3 |
| OQ-1017 | Lato and Lato Prime: flat per shot or per pellet; Lato and Boltor: perk status divided by the pellets | R2-T3, R2-T4 |
| OQ-1018 | which flat Latron Prime's extra projectiles carry; whether Dual Ichor's 440 is before or after the form's +100 % | R2-T1, R2-T6 |

## Review notes

### Revision of 2026-12-28 after the owner's rule on tested data (R-G)

Made after the R-F revision, without a second reviewer. Every row quoted was read in the cached sheets.

- **Order and levels.** E-10.1 step 2 is split: a tested result for the attack (2a) comes before an untested wiki entry (2b). New levels
  `reading` (numbers, with date), `verdict` (first-hand, no numbers) and `second_hand` (flagged; never sets a value). Records carry `tested` and
  `sheet` (3.5).
- **Changed values.** Scourge throws `adding`; Alternox pulses `adding` on the stuck enemy; Mutalist Quanta orb `none`; Gammacor pair's form,
  Lizzie's waves and Corvas in space `multiplying`; Cortege (Atmosphere) grenade `adding`; Ferrox throws split into two hits; Opticor pair and
  Daikyu charged shots ratio 1.0 (`conflict`); Genesis melee flat without the stance multiplier (BP-07); Wolf Sledge `two_bucket` (BP-09); Orvius,
  Desert Wind and Stropha records.
- **No longer flagged:** the eight open attacks, Zenistar's disc. **Newly flagged:** Vondar (both fires), the Gorgon and Vectis forms, Scyotid's listed
  hit, Zylok's blast, Caustacyst's wave.
- **Interface.** The example of 7.2 is now the Ballistica (the Nataruk is settled), 7.8 gained the Opticor, and a tested value shows its age.

### Revision of 2026-12-28 after the owner's rule (R-F) and research round two

Made after the review pass below, without a second reviewer. Statements below that differ from the sections above are history.

- **Order and levels.** E-10.1 follows R-F: the wiki on this attack, on the weapon, in general; then our test, the curator's choice,
  inference, fallback (3.1). New levels `listed` (a tick or whole-weapon entry) and `wiki_assumed` (the wiki says what to assume); only
  `inferred`, `guess` and `conflict` are flagged (3.2, 7.4). A newer page row wins over 04 §2.14 (3.6).
- **CO.** The default for an unlisted primary or secondary attack is the wiki's sentence, not our guess. Decided: Scourge pair
  `multiplying`, Castanas pair `none`, Mausolon and Innodem by their rows, Ack & Brunt's axe `multiplying`, Acceltra 26 of 35, Daikyu 0.5.
  New: Opticor pair 0.5. (Opticor, Daikyu, Zenistar and the eight were changed by R-G, above.) Flagged: Zenistar, two Ballisticas, eight attacks marked open in round two, Hate.
- **Nine deviations** (3.7): Beguiling Lantern, Paralysis and Azothane changed; mini-slams and Korumm settled as off; stance on the flat, Noctua and
  Hate stay flagged; two are not wiki questions.
- **Other defaults changed:** beam ramp starts of 13 more weapons (BP-23), Phage and Phantasma multishot (BP-17), Destreza's flat (BP-06), gunblade
  combo gain (BP-14), Ignis `one_x` without a warning (BP-05), Sea Snares and Sentient Wrath on overguard (BI-04).
- **Round two:** radius of a direct hit under Primary Compression (BP-04, C5), Latron Prime's borrowed stats (BP-19), perk status per pellet
  (BP-29, new), Lato's flat once per shot (BP-06), Boar's beams (BP-15), the Acceltra's arming distance (BP-16).
- **Owner decisions:** OD-1 and OD-2 removed.

### The review pass before that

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
