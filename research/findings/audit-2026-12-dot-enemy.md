Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: status effects, damage over time and enemy defences

## 1. Scope and method

**Read.** Spec 03 (all sections), spec 05 (all sections), spec 00 sections 1.1, 1.4, 2.2, 2.4 (status and enemy
symbols), 3.4 to 3.7, 5.2 (D-013 to D-074, D-086, D-089, D-095), 6.1 and 8.

**Main result.** The arithmetic of 03 and 05 is sound: every test vector recomputes. What is wrong is the baseline. The
spec was closed on 2026-11-24 for Hotfix 44.1.4. Since then Update 45 ("Tau") shipped, and the wiki rewrote the DoT
section, the level-scaling section and the Eximus calculator that 03 and 05 cite.

**Sources.**

- Wiki pages, raw text fetched 2026-12-28 into `research/external/cache/wiki/`. Cache file names replace `/` by `__`
  (`Damage/Calculation` is `Damage__Calculation.wiki`). Quotes below are verbatim, with wiki markup removed.
- Wiki revision history through the wiki API, to find what changed after 2026-11-24. A reviewer can diff these pairs at
  `https://wiki.warframe.com/index.php?diff=<new>&oldid=<old>`:

| Page | Revision the spec used | Current revision |
|---|---|---|
| Damage/Calculation | 2823041 (2026-11-04) | 2831612 (2026-12-14) |
| Enemy Level Scaling | 2795886 (2026-07-29) | 2831429 (2026-12-14) |
| MediaWiki:Gadget-enemyinfoboxslider.js | 2816353 (2026-10-07) | 2825620 (2026-11-27) |
| Module:DamageTypes/data | 2824189 (2026-11-13) | 2838886 (2026-12-27) |
| Status Effect | a November 2026 revision (id not identified) | 2838020 (2026-12-25) |

- Pages with no revision since 2026-11-10, so the spec's reading still refers to the current text: Armor,
  Damage/Magnetic Damage, Damage/Viral Damage, Archon Hunt, Eximus/Compatibilities, Hemocyte, Demolisher, Orphix,
  Treasurer, Hound, Module:Enemies/infobox.
- All 14 enemy modules, parsed with a script: 1,101 records.
- Inspiration bundle, cited as `JS(v5.07)`, and its `enemies-min.json` (531 enemies).

**Recomputation (python3, numpy float32 for level scaling).** No mismatch in any recomputed value.

| Set | Coverage |
|---|---|
| TV-03-01 to TV-03-40 | 34 by script (80 values); TV-03-16, 18, 24, 25, 26 and 28 (event order and cap look-ups) followed by hand. All 40 reached |
| 03 section 15 worked example | all six steps |
| TV-05 vectors | 46 level-scaled values bit for bit, and 70 armor, strip, attenuation, Orphix, routing and DR values. TV-05-06, 09, 37, 39 included |
| 05 section 20 worked example | steps 1 to 5, 7 and 8. Step 6 (the decomposition against the old inspiration) not repeated |
| Not recomputed | TV-05-32 (part selection against the body-part table, only its Eidolon line checked), TV-05-35, 40 and 41 (rule look-ups without arithmetic) |

"No mismatch" means the vectors agree with the spec's own formulas. Findings 02, 05, 12 and 13 say which of those
formulas should change, and so which vectors must be regenerated; finding 04 would add two more if its test succeeds.

**Wiki worked numbers against the spec's formulas.**

| Wiki number | Spec formula gives |
|---|---|
| Heavy Gunner level 69 raw health 27722.783203125 (talk page of the gadget, 2026-07-28) | 27722.783203125 |
| Lephantis level 30: 88,033.005; level 125 Steel Path: 3,890,303.011 (`Lephantis`, calculator, f64) | 88,032.97; 3,890,303.75 (binary32) |
| Hemocyte level 117: 2,472,207 | 2,472,176.75; the known 16.1 against 16.0998 conflict, D-044 |
| Heavy Gunner reaches the 2,700 armor cap at level 57 (`Damage/Corrosive_Damage`) | 2,768.7 at level 57, 2,688.3 at level 56 |
| 1, 10 and 14 Corrosive stacks on capped armor: about x2.3, x6, and x1.67 for 14 against 10 | 2.258, 5.975, 1.674 |
| Heat strip steps on capped armor: x1.7, x2.5, x3.1, x3.6 | 1.747, 2.432, 3.060, 3.636 |
| Shield multiplier passes health "above level 2025" | default classes cross between q = 2025 and q = 2026 |

**Not covered.** Mod-side consequences of Update 45 (element combination order, IPS mod values, rivens, new arcanes)
belong to the composition and mods audits; only the status and enemy side is here. Body-part data for the new factions:
the modules carry no `Multis` for them. No in-game test was run. No host was refused by the proxy; a few pages do not
exist (404): `Drowner_Ionyx`, `Bladeswarm`, `Bloodfrenzy`, `Hotfix_45`.

## 2. Findings

### AUD-DE-01 The Tau update's status types and Tau mods are missing from the status model
- Severity: critical
- Kind: outdated
- Spec location: 00 §1.1 (line 89), 00 §2.2 (`DamageType`, `StatusType`); 03 §4.1 (line 152), §4.2, E-3.12 (line 1145: "n ≤ 17"), §8.4
- Spec says: baseline Hotfix 44.1.4. 18 damage types and 18 status types. The only Tau sources are special cases.
- Evidence:
  - `Update_45:_Tau` "TAU DAMAGE EXPANSION": seven Sensate mods add Tau to every weapon class ("+90% Tau Damage", "+120%" for archgun and archmelee). "Bind Damage: Tau + Impact ... stacks up to 10x", "Marrow Damage: Tau + Puncture ... Stacks up to 8x", "Rend Damage: Tau + Slash ... Stacks up to 10x".
  - Condition Overload: `Condition_Overload_(Mechanic)` "What Counts As A Status Effect?" now lists "Bind procs", "Marrow procs", "Rend procs" beside Tau and Void.
  - Forced procs: `Damage/Tau_Damage`: "If a weapon inflicts a forced procs of any physical type damage, that damage will not combine with Tau."
  - None of the four names appears in 03 (grep of `docs/mechanics/` for marrow, bind, rend).
- Proposed correction: add three members to `DamageType` and `StatusType` and these rows to table 4.1. None has a damage function on a single target, but all three count in n, take proc weight and are SD-scaled debuffs.

| s | Proc | D0 | Cap | Stacking | Effect | Source |
|---|---|---|---|---|---|---|
| BIN | Implode | 7 s on the Bind page, 8 s in the `Status_Effect` table (conflict) | 10 | independent timers | pulls enemies on death; no damage effect | `Damage/Bind_Damage` §Status Effects |
| MAR | Divert | 8 s | 8 | "lasting for 8 seconds and can be refreshed"; refresh or independent timers unclear | redirects damage the player takes; player-side, out of scope | `Damage/Marrow_Damage` |
| REN | Siphon | 8 s | 10 | independent timers | orb drops; no damage effect | `Damage/Rend_Damage` |

  Then: n ≤ 20. Forced IMP, PUN and SLA procs stay IMP, PUN and SLA. Internal Bleeding, Hemorrhage and Magnetic Welt trigger on Impact procs, and an Impact share merged into Bind (only when the build has both an Impact mod and Tau) gives none (derived; UNVERIFIED). A Slash share merged into Rend likewise gives no Bleed DoT, which lowers damage for Slash builds that add Tau. The SC factor `tau_sc` becomes relevant to ordinary builds, up to x2.
- Confidence: high for existence, caps and CO membership; low for the Bind duration (7 or 8 s) and Marrow's timer rule.
- Verification: confirmed (2026-12-28): `Update_45:_Tau`, the Bind, Marrow, Rend and Tau pages, the CO list and `Module:Mods/data` (seven Sensate mods: five at +90 %, two at +120 %) say what is quoted. grep of `docs/mechanics/` for Sensate, Bind, Marrow and Rend finds nothing. n ≤ 20 is right (21 types, KND and LIF exclusive). Clarified in the text: the merge needs an IPS **mod** as well as Tau. The Bind duration stays a conflict; the "7" was added in the page's 2026-12-22/23 edits.

### AUD-DE-02 Eximus units scale from base level 1, and their step factor uses the absolute level
- Severity: major
- Kind: outdated
- Spec location: 05 E-5.4 and E-5.5 (lines 657, 702), §8, OQ-501; 00 OQ-009, OQ-010, D-043
- Spec says: "d_exi = L − L0 (gadget `lvl_diff`; Decision per D-043, UNVERIFIED)", and every Eximus curve uses q = L − L0.
- Evidence:
  - The spec's own source changed. Gadget revision 2825620: "Dynamically update base level to 1 if eximus is checked": `if (is_eximus === true) { base_lvl = 1; }`, used for health, shield, armor and overguard; the step factor now tests `curr_lvl`. Edit comments: "intervals where off by 1 as they used lvl_diff ... Using curr_lvl instead" and "fix for eximus base level always being 1 even on units whose base level is 8".
  - The inspiration does the same: `JS(v5.07) L11249` in `showEnemy`: `currEnemyEximusStatus && (currEnemy.b_lvl = 1)`; `enemyEximusLevelBonus` (L10873) takes the absolute level.
  - It explains the existing overguard rule: with base level 1, q = L − 1 for every Eximus.
- Proposed correction: when `eximus`, use `L0_eff = 1` in q for health, shield and armor, and `k_exi(L)`. Overguard for Eximus stays q = L − 1. Close OQ-501, OQ-009 (first half, for Eximus) and OQ-010.
- Size (Eximus Heavy Gunner, L0 8, normal path; python3):

| Level | Spec health | Corrected health | Ratio | Armor, spec to corrected |
|---|---|---|---|---|
| 30 | 4,060.9 | 11,191.6 | 2.76 | 1058 to 1406 |
| 58 | 82,304.5 | 113,997.9 | 1.39 | 2700 |
| 80 | 219,299.0 | 401,621.2 | 1.83 | 2700 |
| 100 | 482,789.1 | 530,073.9 | 1.10 | 2700 |
| 150 | 686,735.1 | 710,881.1 | 1.04 | 2700 |

  76 of 1,101 records have L0 > 1, and 31 of those have Eximus fields (among them Heavy Gunner, Bombard, Napalm, Scorch, Scorpion, Roller, Commander, Tech, Nullifier, Mutalist MOA, Boiler and Brood Mother records). For L0 = 1 units only the step moves by one level: +7.1 % at level 30, +3.1 % at 50, 0 above 101.
- New vector values: TV-05-05 HP 113997.875, armor 2700. TV-05-07(a) HP 7310367.0. TV-05-19(a) HP 66416.3203125, SH 13412.34375; (b) HP 20220.07421875.
- Confidence: medium-high (two implementations agree; no published in-game readout). One health readout settles it, see section 6.
- Verification: corrected (2026-12-28): fetched and diffed gadget revisions 2816353 and 2825620; both changes and the edit comments are there, and `JS(v5.07)` L10873 and L11249 do the same. Reran the size table and the TV-05-05, 07(a) and 19 values: all reproduced. The wiki page itself still never states base level 1; the evidence is the gadget plus the site. Changed: the family list was incomplete, and the level domain also changes (AUD-DE-21).

### AUD-DE-03 Damage that breaks an enemy's overguard should carry over, not be discarded
- Severity: major
- Kind: contradiction
- Spec location: 05 E-5.25 (line 1337), 00 CD-08 (line 654), D-049 (line 962), OQ-011; TV-05-24
- Spec says: "overflow discarded: CD-08, D-049", from the module text "Prevents ... damage spillover to Shields and Health" (UNVERIFIED).
- Evidence: a DE patch note on `Overguard`, patch history 33.6, "Overguard Depletion Protection": "This window will prevent players with Overguard from being one-shot, as damage to Overguard will no longer carry over into your Health or Shield pool once depleted. ... NOTE: This Overguard Depletion Protection applies only to Player Overguard, not Overguard seen on enemies." "No longer carry over" says it did carry over; the note excludes enemies from the change. The same page, §Enemy: "Enemies do not have any invulnerability gating when their Overguard is depleted." Patch notes rank above modules (00 §1.4). The module sentence can be read as "while overguard is up". The note is not mentioned in `docs/mechanics/` (grep). The inspiration now spills 100 % of the excess into the next layer (`calcTTKWithStatusUnified`, `JS(v5.07) L19027`: `jb = 0 === K ? 1 : oa.body`).
- Proposed correction: on OG break, `a_og = OG / Z`; route the remaining fraction (1 − a_og) of the instance to SH, or to HP if SH = 0, with the next layer's own multipliers, as E-5.25 already does for shields. The gate does not apply on the OG to SH step; if that remainder also breaks the shield, the shield gate applies as usual. TV-05-24 becomes: Z = 1500, a_og = 2/3, one third of the instance reaches health (IMP 266.67, TOX 133.33, VOI 66.67 before health-layer factors).
- Confidence: medium-high. The 2023 note implies rather than states the enemy rule. Offer the toggle in section 5.
- Verification: confirmed (2026-12-28): the 33.6 note and the §Enemy sentence are verbatim on `Overguard`; `docs/mechanics/` never mentions the note; the site spills at factor 1 from overguard (L19027). TV-05-24 remainders recomputed. The rule is an inference from the note, against a module sentence that names no source, so keep it UNVERIFIED with test 3.

### AUD-DE-04 Electricity and Gas may gain a tick at fractional status duration (open question)
- Severity: major
- Kind: flaw
- Spec location: 03 E-3.1 (line 246), §7.3 (line 533), OQ-307; 00 CD-06
- Spec says: `N_s = floor(6·(1 + SD_p) + ε)` for SLA, TOX, ELE and GAS.
- Evidence:
  - `Damage_over_Time` §Calculating: "Total Ticks = floor(Tick Rate × (Duration − Delay Time)) + 1", with the example "tick rate of 2 and a total duration of 3.4s, the first tick will occur at 0 seconds ... the total number of ticks that occurred is 7". For ELE and GAS (delay 0) at D = 8.7 s this gives 9. For SLA and TOX (delay 1) it gives 8.
  - The base case is consistent: at D = 6 the page's seventh tick lands exactly at expiry and "last tick deals no damage", leaving 6.
  - The inspiration changed to the same rule: `getStatusTickTiming` (`JS(v5.07) L17731`) uses `ceil(D)` when the delay is 0 and `floor(D − delay) + 1` otherwise.
  - Against: the spec's source, `Lasting_Sting` §Notes, lists "the number of ticks associated with DoT effects (Slash, Toxin, Gas, and Heat)" and says +100 % and +110 % perform the same because status duration is "always rounding down". Under ceil, Gas would get 12 and 13 ticks.
  - Against: the DoT page's table says "last tick deals no damage" for Electricity and Gas, without limiting it to whole-second durations.
- Proposed correction: none until tested. Keep `floor` for all four statuses, add the site's behaviour and the DoT-page formula to OQ-307 and CD-06, raise the test's priority, and offer the toggle in section 5. If the test shows the extra tick: `N = floor(D + ε)` for SLA and TOX (unchanged), `N = ceil(D − ε)` for ELE and GAS.

| SD | D | SLA, TOX | ELE, GAS spec (floor) | ELE, GAS alternative (ceil) |
|---|---|---|---|---|
| 0 | 6.0 | 6 | 6 | 6 |
| +0.45 | 8.7 | 8 | 8 | 9 |
| +0.55 | 9.3 | 9 | 9 | 10 |
| +1.10 | 12.6 | 12 | 12 | 13 |
| −0.90 | 0.6 | 0 | 0 | 1 (the immediate tick) |

  The question now matters for ordinary builds: Update 45 put "+45% Status Duration" on Fanged Fusillade, Sweeping Serration, Maim and Buzz Kill. The Magnetic break proc (E-3.10) uses the same ELE count. TV-03-13 and TV-03-25(b) would change under ceil.
- Confidence: low in either direction. Settled by counting Electricity ticks at +45 %.
- Verification: unverifiable (2026-12-28): the source does not settle it, so do not change E-3.1 yet. The DoT-page formula and example are quoted correctly, but the same page says of Electricity and Gas "No delay, last tick deals no damage". Read as "the final counted tick never damages", 8.7 s gives 9 − 1 = 8, the spec's value; read as "only a tick landing at expiry", it gives 9. Spec 03 §7.3 already discusses this formula, and OQ-307 already holds the ceil alternative (9 or 10 at +55 %). `Lasting_Sting` was misreported: its §Notes list Gas by name among the effects whose tick number grows, then say ranks 9 and 10 (+100 %, +110 %) do not differ; ceil would give Gas 12 and 13. Only the site's code clearly supports ceil. Proposed correction, toggle default and confidence rewritten.

### AUD-DE-05 The DoT tick formula and the tick groups changed on the wiki
- Severity: major
- Kind: outdated
- Spec location: 03 E-3.4, E-3.5 (line 855), §9.5, §9.6, OQ-301, OQ-328; 00 E-13, D-025
- Spec says: `(S_p + 1) · K_s · (1 + E) · (1 + F) · (1 + A_sd)`. Each SLA or TOX proc is its own tick group. ELE and GAS group only procs with identical landing times.
- Evidence (`Damage/Calculation` §Damage Over Time, revision 2831612; it replaces the text the spec cites as L619-635):
  - "Unrounded Tick Damage = max(1, (1 + Σ S_i) × C) × M. Here, S_i is each stored damage seed (already including Status Damage bonuses), C is 0.5 ... or 0.35 for Slash, and M is the product of the remaining applicable modifiers, such as Elemental Damage bonuses and an additional Faction Damage bonus."
  - "Electricity and Gas tick on a shared pulse, but stacks from different sources form separate tick groups, each with its own initial 1."
  - "Slash and Toxin cycle through 10 timing slots (advancing to the next slot on updates after a stack is added). Stacks added before the next update share a slot even below 10 stacks, and stacks ticking in the same slot are further grouped by source, with each group receiving its own initial 1."
- Proposed correction:

```text
S_p   = Y·(1 + F)·G·b·c_k·Part_dot·(1 + A_sd + A_sd,s)          status damage moves into the seed
tick  = max(1, (Σ_{p∈group} S_p + 1)·K_s) · (1 + E^dot_s)·(1 + F_tick) · V_sd · M_tick
group = same target, same status, same source ("source" undefined; read as source attack, UNVERIFIED), same pulse (ELE, GAS) or same timing slot (SLA, TOX)
HEA   = one group for the pool
```

  - All SLA (or TOX) procs of one shot then share one group (they land before the next update; derived, UNVERIFIED, test 6): one "+1", one armor floor, one attenuation instance. The spec makes each pellet's proc separate.
  - Where V_sd (Burning Hate, Pageflight) sits is not stated; leave it outside the "+1" and mark UNVERIFIED.
  - `max(1, ·)` binds only when Σ S_p < 1 (K 0.5) or Σ S_p < 1.857 (K 0.35).
- Size: small per tick, but it breaks every vector with A_sd > 0. TV-03-03 Slash 298.27525 (spec 298.68475), Heat 809.60425 (810.71575), Gas 3701.672 (3704.012); TV-03-36 74.3925 (74.50625); section 15 pulse 21,347.3959 (21,348.5074). A hundred Slash stacks of seed 20 in ten groups tick for 703.5, not 735.0 (−4.3 %).
- Unknown: how the shared pulse moves the tick times of procs that join it, and whether a slot shifts a stack's own ticks. Keep E-3.6's times, marked UNVERIFIED.
- Confidence: medium. It is the per-mechanic calculation page and newer than the text the spec adopted, but the same few editors wrote both.
- Verification: corrected (2026-12-28): fetched both page revisions; formula, minimum of 1, seed wording and slot text are as quoted. Recomputed 298.27525, 809.60425, 3701.672, 74.3925, 21,347.3959 and 703.5 against 735.0: all match. Changed: the page says "source" without defining it, so "same source attack" and "all procs of one shot share a group" are readings, now marked UNVERIFIED.

### AUD-DE-06 The game rounds health damage to whole numbers; the spec never rounds
- Severity: major
- Kind: contradiction
- Spec location: 00 §2.1 U-5 (line 179), 03 §9.5 ("Display rounding ... is display only"), 05 §6.4 ("depletion arithmetic is f64"), 08 §8.12 (line 1275: "Engine values are never rounded")
- Spec says: rounding `floor(x + 0.5)` is display only.
- Evidence: the page the spec took that from reversed itself. Old text: "This is a display-formatting rule only; it does not imply that the underlying raw damage value or the target's health change is rounded". Current text (revision 2831612): "After all applicable multipliers and target defenses are applied, non-negative raw Health damage is rounded to a whole number ... both the damage pop-up and the actual Health deducted from the target use this rounded integer value."
- Proposed correction: in the layered pass, round each damage instance's total health damage with `floor(x + 0.5)` just before it is deducted, after attenuation. In the per-hit and DPS metrics apply the same rounding to the evaluated instance value (EV: per crit tier, before taking the expectation, since rounding is not linear). Shield and overguard deductions: the page speaks only of health; leave unrounded, UNVERIFIED.
- Size: at most 0.5 per instance. Examples for Slash ticks: raw 7.35 becomes 7 (−4.8 %); raw 14.35 becomes 14 (−2.4 %); raw 175.35 becomes 175 (−0.2 %). It is visible on fast, low-damage weapons against armor.
- Confidence: medium. Not stated: whether rounding is per instance or per damage type.
- Verification: confirmed (2026-12-28): both the old sentence (revision 2823041) and the new one (2831612) are verbatim, and the spec lines cited say what is claimed. No page gives a test for the reversal; keep test 7.

### AUD-DE-07 Two new factions: no damage table, no faction-bonus rule, and Tau is no longer neutral
- Severity: major
- Kind: outdated
- Spec location: 01 Table 4.15-C; 05 §4.2 (line 246), §5.1 (line 502: "Types not shown (Tau, True, Cinematic, Finisher) are x1.0 for every faction"), §6.1, EC-05-11; 00 §2.2
- Spec says: 17 factions; every one neutral to Tau.
- Evidence: `Module:DamageTypes/data` and the pages `Damage/Sump_Dazannah` and `Damage/Fornax_Drowners`; patch note: "Vulnerable to Cold and Electricity, resistant to Toxin" and "Vulnerable to Impact and Tau, resistant to Radiation". I rebuilt the whole table from the module: every other row equals spec table 5.1.
- Proposed correction: add

| damage_faction | x1.5 | x0.5 | Records |
|---|---|---|---|
| Fornax Drowners | COL, ELE | TOX | 24 |
| Sump Dazannah | IMP, TAU | RAD | 16 |

  - Add a TAU column to table 5.1. Bind, Marrow and Rend have no modifiers in the module (`Positives` commented out): treat as x1.0, UNVERIFIED.
  - Add both strings to the 4.2 mapping. Scaling class: Default for health and shield, because neither the page nor `Module:Enemies/infobox` lists them (UNVERIFIED).
  - **Faction damage bonus** (owner: 01 §4.15, Table 4.15-C). Add the row `faction_group(Fornax Drowners) = Sentient`, and Sump Dazannah = none. Add a per-enemy override of `faction_group` (called `bonus_faction` below), because the table cannot express two older cases: Wolf of Saturn Six and Shadow Stalker take Sentient bonuses, while their factions (Neutral and Stalker) map to none. `Faction_Damage_Bonus`: "Grineer, Corpus, Infested, and Sentient Faction Mods do apply to Kuva Grineer, Corpus Amalgam, Infested Deimos, and Fornax Drowners enemies, respectively". `Hokra_Brothers`: "As Sentients, they take increased damage from Sacrificial and Kinbound mods". `JS(v5.07) L12914` `getFactionMod` maps "Fornax Drowners" to "Sentient". The same bonus page adds: "Sentient Faction Mods do work against the Wolf of Saturn Six and Shadow Stalker". Sump Dazannah: no source; use none.
- Confidence: high for the modifiers and the Sentient bonus; low for the scaling class.
- Verification: confirmed (2026-12-28): module `Positives`/`Negatives`, both faction pages, `Faction_Damage_Bonus`, `Hokra_Brothers` and `getFactionMod` agree; 24 and 16 records counted. Two notes: 01 OQ-113 already asks about the Wolf of Saturn Six, for a different reason (its Grineer type override), and the page now answers it; the new Sentient sources (Kinbound mods) are handled in the direct-pipeline and game-changes audits.

### AUD-DE-08 Four common mods raise the Puncture cap by one
- Severity: major
- Kind: outdated
- Spec location: 03 E-3.2 (line 295), table 4.1 (PUN cap 5), `punc_cc`; 00 CD-07
- Spec says: PUN cap 5, or 7 with Evensong. Only Corrosive has a cap bonus.
- Evidence: `Module:Mods/data`: Piercing Caliber (rifle), Breach Loader (shotgun), Bore (pistol) and Auger Strike (melee) "Increase max stacks of Puncture Status by +1". `Evensong`: "Piercing Caliber's bonus effect will not increase the number of Puncture stacks applied by the radial attack" and, about enemies capped at 4, "Piercing Caliber's additional Puncture stack will not increase such enemies past 5 stacks". The inspiration adds the bonus to both caps (`getStatusStackBonuses`, `statusStackLimit`, `JS(v5.07) L14077-14089`).
- Proposed correction: β_PUN = 1 if the weapon that applies the proc carries one of the four mods.

```text
PUN, not Evensong:  cap = min(5, ecap_PUN) + β_PUN          normal 6 (+30 % CC); capped-at-4 enemy 5 (site code only, UNVERIFIED)
PUN, Evensong:      cap = 7 on normal enemies, 5 on capped or overguarded ones; β_PUN adds nothing
```

  The patch note adds that Marrow's cap is meant to rise too, "but this will require a code change": do not apply it yet.
- Confidence: high for normal enemies; low for capped ones (no page states it); unknown for a VIP with overguard (3 or 4).
- Verification: corrected (2026-12-28): all four module descriptions, the Evensong quotes and the site code are as stated; the spec has no Puncture cap bonus. Changed: "capped-at-4 enemy 5" for a weapon other than Evensong is not on any page (the Evensong sentence is about Evensong's own stacks); it rests on the site's code alone and is now marked UNVERIFIED. The patch note prints "+180% Impact" for these four mods; the module says Puncture.

### AUD-DE-09 `EximusHealth` in the new enemy modules is already the increased value
- Severity: major
- Kind: flaw (data ingestion)
- Spec location: 05 §4.1 (`eximus_health`), E-5.4 (line 652)
- Spec says: B_H = `EximusHealth` if > 0, then the Eximus base increase E-5.5 is applied.
- Evidence: comparing `EximusHealth` with `max(1.1·H, c·(H + 900))` over all modules: 210 records have it equal to `Health`, as the rule needs. In the two new modules, 14 of 16 positive values equal the already-increased level-1 value truncated to an integer. Examples: Sump Arcus Health 150, EximusHealth 262 (0.25 × 1050 = 262.5); Drowner Clotholyst 375 and 412 (1.1 × 375 = 412.5). Three older records match the same pattern (Basal Diploid, Syzygy Prod Crewman, Syzygy Sniper Ranger). `Enemy_Level_Scaling`: "the health values listed in the Codex are not an Eximus unit's base health before this base health increase."
- Proposed correction: in the data build, if |EximusHealth − max(1.1·H, c·(H + 900))| ≤ 1, ignore `EximusHealth`, use `Health`, and log a warning. Sump Cataphract (250 → 262) and Sump Grenadier (200 → 262) do not fit; they repeat the 262 of the 150-health units, so treat them the same way by hand. Drowner Vomvalyst has −1: ignored already.
- Size: Sump Arcus Eximus is 10.7 % too healthy at levels 30, 50 and 100 without the fix.
- Confidence: medium-high (arithmetic pattern; no editor statement).
- Verification: confirmed (2026-12-28): own script over all 14 modules gives 210 equal records, 17 matches, 14 of the 16 positive values in the new modules, and the two exceptions (262 against 287.5 and 275). Sump Arcus Eximus recomputed: 43,724 and 48,388 at level 50, +10.7 % at 30, 50 and 100.

### AUD-DE-10 Damage adaptation: new non-adaptable types and the Hokra Brothers
- Severity: major
- Kind: outdated
- Spec location: 05 E-5.23 (line 1239), §4.1 group "Sentient adaptation", §4.5
- Spec says: adaptation never picks TRU, FIN or CIN.
- Evidence: `Sentient` §Damage Adaptation: "cannot adapt to the following damage types: Bind, Marrow, Rend, True, Finisher, and Cinematic". (One editor widened this on 2026-12-25 from a test with a single weapon and asked for correction.) `Hokra_Brothers` §Damage Adaptation: gates at 90, 75, 65 and 45 % of health remaining; resistances 95, 95, 90, 90 %. Per-instance maximum: "10% at full health; 15% between 90% & 75%; 10% between 75% & 65%; 20% between 65% & 45%", no limit after. The inspiration has the same gates and resistances in `enemies-min.json`.
- Proposed correction: add BIN, MAR and REN to the exclusion list. Add an `adaptation` data row for `fornaxdrowners:` Hokra-Ruuv, -Skoth, -Sten, -Vekk, -Zef and Hokra-Zef's Drone: gates (health lost) 0.10, 0.25, 0.35, 0.55; res 0.95, 0.95, 0.90, 0.90; no 40 % layer; hit caps 0.10, 0.15, 0.10, 0.20. E-5.23's data shape can hold this. Other Drowners do not adapt (`Sentient`: "nor do Fornax civilians and Drowners").
- Confidence: high for Hokra gates and resistances; medium for the exclusion of Bind, Marrow and Rend.
- Verification: confirmed (2026-12-28): `Sentient` and `Hokra_Brothers` quotes, gates, resistances and per-hit maxima checked, and equal to `enemies-min.json` for the five brothers. The drone is covered by `Hokra-Zef` ("separate health, armor, and Sentient adaptation") although the site has no row for it. The edit comment of 2026-12-25 confirms the single-weapon test.

### AUD-DE-11 The inspiration rewrote its enemy and status model; many register rows describe code that no longer exists
- Severity: major
- Kind: outdated
- Spec location: 00 §5.2, 00 §4.6; 03 §17; 05 §22
- Spec says: the rows below document the inspiration's behaviour, and the compat profile reproduces it so that the site can serve as a test oracle.
- Evidence (`JS(v5.07)`). The old bundle cannot be downloaded any more (`research/external/STATUS.md`).

| Row | Behaviour now | Where |
|---|---|---|
| D-026 | four-step Heat strip up and down, with SD, as the wiki | `heatArmorStage` L14327, `refreshHeatArmor` L14376 |
| D-034 | Blast: 10-stack cap, detonation, own fuse, no elemental scaling, in TTK | `calcTTKWithStatusUnified` L18765, `getTickStatusDmg` L12974 |
| D-036 | durations no longer truncated to integers | L12900 |
| D-042, D-043, D-045 | binary32 smoothstep; overguard on L − 1; Eximus as AUD-DE-02; no armor bonus | L10855-10892 |
| D-044 | matches the page except Infested 16.1, Techrot shield E1 1.75, and Orokin shields on the default curve | L10893, L10929 |
| D-046 | Amalgam now has Magnetic; still wrong: Sentient +Magnetic, Scaldra resists Toxin instead of Gas | L7978 |
| D-047 | attenuation for 10 enemies, adaptation for the 5 Hokra | L18621-18763 |
| D-048, D-049 | shield gate 0.1 s, 5 % body, 100 % weak point, slams blocked; overflow spills | `ENEMY_GATE` L7918, L19027 |
| D-054 | Magnetic break modelled, see AUD-DE-15 | L18242-18286 |
| D-055 | Steel Path flat health added before x2.5 (but after the Eximus base increase) | L11667 |

  Still as described: D-029 (last multiplier sticks, L14958), D-030 (a hit sees its own procs), D-032 (Puncture 6 s), D-033 (Impact 1 s), D-038 (innate DR squared, L15079), D-039 (x3 on shields, L14679), D-040 (type modifier twice, L13015), D-015 (Cold, L15010).
  New differences with no row: Marrow, Bind and Rend last 10 s (wiki 7 to 8); Marrow cap 8 agrees.
- Proposed correction: re-derive the enemy and status rows against v5.07, drop the "Compat" switch from rows where the site now follows the game, and pin the oracle to a stored copy of one bundle version.
- Confidence: high.
- Verification: confirmed (2026-12-28): every row of the table and every "still as described" row was opened in `JS(v5.07)` and matches (for D-034 the tick value was read; the detonation path inside the TTK function only by its entry points). One nuance added to D-055: the site adds the flat bonus after the Eximus base increase, the spec before it; no record with a flat bonus has Eximus fields, so nothing changes today.

### AUD-DE-12 Blast detonation: the wiki conflict is resolved in favour of the spec
- Severity: minor
- Kind: outdated
- Spec location: 03 §11 (line 1064), D-306, OQ-306, EC-03-21
- Spec says: two pages disagree on host damage at detonation; Decision follows the Blast page, UNVERIFIED.
- Evidence: `Damage/Calculation` revision 2831612 now says "When triggered at the stack cap on a living target, each cleared stack also deals its individual expiry damage max(1, 0.3 × H_i) to the primary target", and that the radial is dealt "to other enemies within 5 m (ignoring the primary target)". H is stored "already including Status Damage bonuses".
- Proposed correction: no change of behaviour. Close OQ-306 (1), (3) and (4), remove the "alternative 0" values from TV-03-12 and TV-03-23, and mark D-306 settled. OQ-306 (2), whether H is the modded-base product, stays open.
- Confidence: high.
- Verification: confirmed (2026-12-28): quote verbatim in revision 2831612.

### AUD-DE-13 Level-scaling arithmetic order changed (visible on overguard only)
- Severity: minor
- Kind: outdated
- Spec location: 05 E-5.2 (line 602), 00 NP-2, D-045, TV-05-07
- Spec says: `f_i = f32(1 + C·q^E)`, `s = t²·(3 − 2t)`, `Λ = f1 + (f2 − f1)·s`, and forbids other orders.
- Evidence: `Enemy_Level_Scaling` now blends the growth terms without the 1 and adds it last: `Multiplier = f32(f32(f32(f32(f32(g2 − g1) × f32(3 − f32(2t))) × f32(t × t)) + g1) + 1)`, and says not to "pre-group s = t²(3−2t)".
- Size (python3, q = 0 to 9998): overguard differs at 9,673 levels, at most 0.06 %, never at q ≤ 300. Each health, shield and armor class differs at no more than 6 levels, by less than 2e-6. New vector values: TV-05-07(a) OG 1562124.0 (spec 1562112.0) and 1552908.0; (b) 12582924.0 (12582912.0). All other scaling vectors are unchanged.
- Proposed correction: adopt the new order. Close the Anarchs half of OQ-503: the page now lists "Anarchs, Corrupted" together for both health and shields, as the spec chose.
- Confidence: medium. The gadget still uses f64, and a wiki admin proposed removing the f32 detail from the page (talk page, 2026-12-09), so archive the current text.
- Verification: confirmed (2026-12-28): formula and "pre-group" sentence on the page; reran q = 0 to 9998: overguard differs at 9,673 levels, first at q = 326, at most 0.0596 %; other classes at 6 levels at most. New vector values reproduced. The f32 proposal is on the gadget's talk page, 2026-12-09.

### AUD-DE-14 Open questions the wiki now answers in the spec's favour
- Severity: minor
- Kind: outdated
- Spec location: 03 E-3.11, §8.8, §8.4, OQ-305, OQ-311
- Spec says: UNVERIFIED decisions.
- Evidence and correction:

| Question | New evidence (`Status_Effect` §General, 2026-12-23) | Result |
|---|---|---|
| OQ-305, timers of the 3 thaw stacks | "3 stacks will remain with a full 6 second duration" | settled: fresh timers |
| OQ-305, n_COL while Frozen | "On Frozen enemies (10 stacks), the Critical Multiplier is increased to +1.0" | supports 10; Secondary Shiver still untested |
| OQ-311, Void stacking | Max Stacks 1, 3 s; module `MaxStacks = 1, Duration = 3` | settled: one instance |
| OQ-311, Tau self-application | "The victim receives 10% increased Status Chance per stack"; patch note: "10% more likely to receive a Status Effect per stack" | supports yes. The Tau page still says "from all other status sources" |

- Confidence: medium-high. OQ-311's Tau part matters far more now that any weapon can carry Tau, so keep it on the test list.
- Verification: confirmed (2026-12-28): Cold, Void and Tau rows of `Status_Effect` and the patch note read as quoted.

### AUD-DE-15 The inspiration's Magnetic break proc is larger than the wiki's and depends on the weapon
- Severity: minor
- Kind: gap (register)
- Spec location: 03 §13, D-054
- Spec says: the inspiration does not model it.
- Evidence: `getMagneticProfile` and `scheduleMagneticBreakTicks` (`JS(v5.07) L18242-18286`). It adds an immediate Electricity "packet" beside the ticks, and scales both by `n/(1 + w·k)`, where w is a per-weapon value (0.2, 0.4, 0.5 or 1; default 0) and [k, n] a per-enemy value (default [1, 2]). For 1,000 shields, 10 stacks and no mods: packet 100 plus ticks 6 × 50 = 400 at w = 0, and 333.3 at w = 0.2. The wiki gives 300 ("a total of 3% of the target's maximum ... per Magnetic status effect").
- Proposed correction: keep the wiki formula. Replace the D-054 text and record the packet as an open question (section 6).
- Confidence: high that the code does this; no game source for the packet or the table (UNVERIFIED).
- Verification: confirmed (2026-12-28): code read; 100 + 6 × 50 = 400 and 83.3 + 250 = 333.3 follow from it. Wiki: 3 % per stack over 6 s, no packet.

### AUD-DE-16 Attenuation parameters exist as estimates for enemies the spec flags unknown
- Severity: minor
- Kind: gap
- Spec location: 05 §15.1, §15.2, §4.5, OQ-510; 00 OQ-022
- Spec says: only Hemocyte, Lephantis and Eidolons have known fractions; the per-second cap is not modelled.
- Evidence: `enemies-min.json` now has `damageAttenuation` for 10 enemies: Archons 25 % of health per hit and 25 % per second; Acolytes 10 (1000 %) per hit with floor 1,000, per second 100 % falling to 30 % at level 100, applied to shields; Hemocyte 20 % falling to 5 % per hit at level 50; The Fragmented One 0.217 % and 0.371 %, marked `estimated: true`. `createDamageAttenuation` (L18659) implements the per-second cap as a 1 s sliding window whose peak decays with constant 2/3, the constant `Archon` publishes ("Exponential Decay Constant = λ = 2/3").
- Proposed correction: do not adopt the numbers as game truth (CLAUDE.md). Offer them as user-entered values: make `p_att` and a per-second fraction editable per enemy, with "unknown" as the default. See section 5.
- Confidence: high that the values exist; their origin is unknown.
- Verification: confirmed (2026-12-28): the ten entries and `createDamageAttenuation` read as described; λ = 2/3 is on `Archon`.

### AUD-DE-17 New bosses and vehicles need hand rows: flags, immunities and health gates
- Severity: minor
- Kind: gap
- Spec location: 05 §4.1 (`boss` = exact `General.Type`), §4.4, §4.5
- Spec says: `boss` is derived from `General.Type`, with an empty override list.
- Evidence:
  - The Hokra Brothers and Hokra-Zef's Drone have `Type = ""`, so the rule makes them non-boss: they could freeze, take 10 Cold and be Eximus. The page calls them "Steel Path Bosses".
  - `Salvaged_Bolkor`: hull "immune to all status effects except Heat, Electricity, and Corrosive"; the module record has no `ProcResists`.
  - `Ancient_Thumper`: "body takes no damage"; "Its health cannot fall below 75%, 50%, 25% and 1% until the next step begins". The spec has no health-gate field for non-adapting enemies.
  - `Drowner_Alkonost`: up to three allies get "complete damage immunity" (an aura, like Guardian Eximus).
- Proposed correction: add the Hokra ids to the `boss` override list; a `status_immune` row for Salvaged Bolkor; an optional `health_gates` list (fraction, clamp) with Ancient Thumper as its first user, or a result flag "phase gates not modelled"; no action for the Alkonost aura beyond a note.
- Confidence: high for the page statements. Whether Cold and Blast caps of 4 hold for the Hokra is UNVERIFIED.
- Verification: confirmed (2026-12-28): empty `Type` on all six Hokra records; Bolkor, Thumper and Alkonost statements are on their pages; the Bolkor record has no `ProcResists`.

### AUD-DE-18 Two more faction strings have no mapping
- Severity: minor
- Kind: gap
- Spec location: 05 §4.2 (lines 241-253)
- Spec says: a closed list of 22 strings, without a rule for unknown ones.
- Evidence: `Module_Enemies_data_unaffiliated.lua` has `Faction = "Bladeswarm"` (20 records) and `"Bloodfrenzy"` (17), introduced in 43.0: adversary armies made of Grineer, Corpus and Infested units. `Module:DamageTypes/data` has no table for either.
- Proposed correction: map both to Neutral for damage type, scaling class Default (what `Module:Enemies/infobox` falls back to), with a data warning. State that any unknown string does the same and is reported by the data build.
- Confidence: medium; the game's real modifiers for them are UNVERIFIED.
- Verification: confirmed (2026-12-28): 20 and 17 records counted, `Introduced` 43.0, no table in the damage module.

### AUD-DE-19 Unrecorded wiki conflict on Heat armor recovery (2 s or 6 s)
- Severity: minor
- Kind: contradiction
- Spec location: 03 §10.4
- Spec says: armor returns in four steps of 1.5 s, 6 s in total.
- Evidence: `Status_Effect` §General (rewritten 2026-12-23): "Once the Heat status ends, their armor is gradually restored over 2 seconds". `Damage/Heat_Damage` §Armor Stripping still says "every 1.5 seconds for 6 seconds", and `Module:DamageTypes/data` (2026-12-27) has `EffectRecoveryTime = 1.5, EffectSteps = 4`.
- Proposed correction: keep 6 s (per-mechanic page plus module) and add the conflict to the register.
- Confidence: high.
- Verification: confirmed (2026-12-28): both page texts and the module values checked.

### AUD-DE-20 Line citations and record counts are stale
- Severity: minor
- Kind: outdated
- Spec location: throughout 03 and 05
- Spec says: `W:Status_Effect` lines 292-354, `W:Damage/Calculation` lines 613-645, `W:Enemy_Level_Scaling` L14-103, `G:slider` L120-234; "12 live modules, 1020 records"; "Stats.Overguard (12 entries)".
- Evidence: all four pages were rewritten (section 1), so those line numbers no longer match. There are now 14 modules, 1,101 records and 15 `Overguard` entries (new: Sump Captor 4, Sump Cataphract 12, Sump Grenadier 4).
- Proposed correction: cite section names and a revision id instead of line numbers. Pin the data build to a module revision.
- Confidence: high.
- Verification: confirmed (2026-12-28): 14 modules, 1,101 records, 15 `Overguard` entries. Also stale: `FactionDamageOverride` now has 154 entries (128 empty), the spec says 152 (126).

### AUD-DE-21 With AUD-DE-02, the level domain and defaults for Eximus change too (added by verifier)
- Severity: minor
- Kind: outdated
- Spec location: 05 §6.5 ("requires `L0 ≤ L ≤ 9999`"), EC-05-01, EC-05-18, TV-05-30
- Spec says: a scenario with L < L0 is rejected, for every enemy.
- Evidence: gadget revision 2825620 sets `base_lvl = 1` for Eximus first and only then tests `if (curr_lvl < base_lvl) { return; }`. A base-level-8 unit is therefore valid from level 1 when it is Eximus.
- Proposed correction: use `L0_eff` (1 when `eximus`) in the domain check and the UI clamp. Reword EC-05-01 (the blend sits at levels 71 to 81 for every Eximus) and close EC-05-18.
- Confidence: medium-high, as AUD-DE-02.
- Verification: confirmed (2026-12-28): read in the gadget diff.

## 3. Per-weapon and per-attack exceptions

| Weapon / attack | Behaviour | Source | Detection from data | In the spec today? | Verification |
|---|---|---|---|---|---|
| Any weapon with Piercing Caliber, Breach Loader, Bore or Auger Strike | Puncture cap +1 on its procs | `Module:Mods/data`; mod pages | mod description contains "max stacks of Puncture Status by +1" (all four in the module) | no (AUD-DE-08) | confirmed; strip the `<DT_..._COLOR>` markup before matching |
| Evensong, direct hit and radial | 7 Puncture, 5 on capped or overguarded enemies; not raised by the mods above; its forced Puncture never becomes Marrow | `Evensong` | hand trait | cap yes (03 §6.1); the rest no | confirmed for the radial and for capped enemies; the page does not say whether the four mods add to the direct hit's 7 |
| Any attack with a forced IMP, PUN or SLA proc | the forced proc stays physical when the weapon has Tau | `Damage/Tau_Damage` | `ForcedProcs` contains Impact, Puncture or Slash | no (AUD-DE-01) | confirmed; the page adds that a weapon with other physical damage can still combine that part |
| Weapons with Fanged Fusillade, Sweeping Serration, Maim or Buzz Kill | +0.45 status duration on every proc of the weapon | `Update_45:_Tau`; `Module:Mods/data` | description contains "Status Duration" | no; feeds SD in 03 §5 | confirmed in the module; no spec document gives these mods status duration |
| Adversary weapons with an Impact progenitor | Impact alone does not combine with Tau; an Impact mod is also needed | `Damage/Tau_Damage` | progenitor element = Impact | no (belongs to 01) | confirmed |
| Haalvu, Grimoire | no base physical damage, so no Bind, Marrow or Rend | `Update_45:_Tau` | no IPS in the base damage | no (belongs to 01) | confirmed |
| Venato Prime; Dabormu slide | Tau as status only, no Tau damage | `Damage/Tau_Damage` §Weapons | Tau in `ForcedProcs`, not in `Damage` | no | confirmed on the page; neither the forced procs nor Dabormu appear in the spec |
| Nightwatch Napalm Heat procs | base duration 3 s | `JS(v5.07)` halves the Heat duration too (L19327: `h.Heat.curr_duration / 2`) | hand rule | yes (03 §5) | code confirmed; spec row is in 03 §5 |
| Harmony heavy attack | detonates DoTs | `Damage_over_Time` §DoT Detonation | hand trait `dot_detonate` | yes (03 §9.7) | confirmed (`Harmony`, 03 §9.7) |

**Enemy exceptions**

| Enemy | Behaviour | Source | In the spec today? | Verification |
|---|---|---|---|---|
| Hokra Brothers | adaptation with own gates; Sentient faction bonus; bosses | `Hokra_Brothers` | no | confirmed |
| Other Fornax Drowners | Sentient faction bonus, no adaptation, can be Eximus | `Sentient`, `Eximus` | no | confirmed |
| Salvaged Bolkor | only HEA, ELE and COR statuses land | page | no | confirmed (hull only; the autocannon has its own health bar) |
| Ancient Thumper | health gates; only legs take damage | page | no | confirmed |
| Scaldra Harbinger | immune to IMP, MAG, VIR, COR and VOI status | `ProcResists` | data-driven, yes | confirmed |
| Jeldrin, Zoff, Jeldrin & Zoff | Steel Path +440,000 base health; invulnerable phase at half health | module; page | bonus data-driven; phase no | confirmed |
| Dax Malleus | overguard only in the Undercroft and the Circuit | `Overguard` | yes | confirmed |

## 4. Detection patterns

Rules apply in this order; a hand row always wins over a derived value.

| # | Predicate | Behaviour | Covers | Wrong when | Verification |
|---|---|---|---|---|---|
| 1 | scenario `eximus = true` | L0_eff = 1 for every curve and for the level domain; step factor on L | changes 76 records by L0, and all Eximus by one step level | never, if AUD-DE-02 holds | confirmed: 76 records |
| 2 | abs(`EximusHealth` − max(1.1·H, c·(H + 900))) ≤ 1 and `EximusHealth` ≠ `Health` | use `Health` instead | 17 records | misses Sump Cataphract and Sump Grenadier; a real override that happens to match would be lost (none known) | confirmed: 17 records, both misses reproduced |
| 3 | `FactionDamageOverride` present, else `Faction` | damage-type table | 154 overrides | 6 overrides are internal paths: Neutral with a warning | confirmed: 154 and 6 |
| 4 | `Faction = "Fornax Drowners"`, or id is Wolf of Saturn Six or Shadow Stalker | `bonus_faction = Sentient` | 26 records | other hidden cases are not listed anywhere | confirmed: 24 + 2 records |
| 5 | faction string not in the map | Neutral, class Default, data warning | 37 records today | if the game has a table the wiki lacks | confirmed: 20 + 17 records |
| 6 | `General.Type` is one of the four boss strings, or id in the override list | `boss`: Cold 4, Blast 4, not Eximus, CC-immune | 106 by type, 6 more by list | empty `Type` on new bosses; also Orphix and Tusk Thumper have an empty type | confirmed: 106 by type, 6 Hokra records; Orphix and the Tusk Thumpers have an empty type |
| 7 | `Stats.ProcResists` non-empty | status immunity | 48 records | pages list immunities the module lacks (Salvaged Bolkor) | confirmed: 48 records |
| 8 | page transcludes `Sentient#Damage Adaptation` or `Hokra Brothers#Damage Adaptation` | adaptation kind | Hokra pages, plus the spec's 12 | transclusion must be read from page text, not from the module | corrected: the Hokra pages do, but `Damage_Reduction` and `Paracesis` transclude it too, so restrict the scan to enemy pages; the 12 Sentient pages were not re-read |
| 9 | mod description has "max stacks of <status> Status by +N" | cap bonus for that status | 4 mods | archon shards (Corrosive +2, +3) are not in mod data | corrected: match after removing the `<DT_..._COLOR>` markup, on "max stacks of X Status by +N"; the four mods are the only hits |
| 10 | DoT group key = (status, source attack, pulse or slot) | one "+1", one rounding, one instance | every DoT build | slot timing above 10 stacks is not documented | corrected: "source attack" is a reading of the page's undefined "source" (AUD-DE-05) |

## 5. Toggle candidates

| Proposed toggle | Scope | Default | How the default can be set |
|---|---|---|---|
| Overguard break: excess damage carries over / is lost | global (enemy options) | carries over | fixed by AUD-DE-03; only TTK uses it |
| Attenuation for enemies with unknown fractions: off / user value (per hit %, per second %) | per enemy | off, with the existing `attenuation_unknown` flag | filled from data for Hemocyte, Lephantis and Eidolons; the field stays editable |
| Round damage to whole numbers | global, advanced | on in the game profile, off for comparison with other calculators | fixed |
| DoT "+1" and grouping: grouped by source and slot / one group per proc | global, advanced | grouped | fixed; useful until the slot rule is tested |
| Electricity and Gas tick count at fractional duration: ceil / floor | global, advanced | floor (the spec's rule; changed by the verifier, AUD-DE-04) | fixed; remove after the test in section 6 |
| Tau stacks raise the same weapon's own status chance | per weapon | on | show it only when the weapon has a Tau source |
| Puncture cap bonus (+0 / +1) | per weapon | automatic | from the equipped mods; lets a user model a squadmate's weapon |
| Enemy override panel: health, armor, shield, overguard, status cap, status immunity, flat DR, type resistance, "armor cannot be stripped" | per enemy | all empty (= data) | every placeholder shows the derived value. The site has this as "Advanced enemy settings" (`JS(v5.07) L10986-11080`), so it is also feature parity |

T-06, T-07, T-23, T-26, T-28 and T-43 already cover external Viral, external strip, enemy options, Heat inherit, unique
DR and external statuses. No new toggle is needed for them.

## 6. Open questions for in-game testing

| # | Test | Expected under each hypothesis |
|---|---|---|
| 1 | Eximus Heavy Gunner, level 58, normal path, Simulacrum: read health | 113,998 (base level 1, AUD-DE-02); 86,694 (absolute step, L − 8 curve); 82,305 (current spec) |
| 2 | Same unit, level 30 | 11,192; 6,480; 4,061 |
| 3 | Eximus with overguard X left and no shield: one non-crit hit of about 3X overguard damage | health drops by the excess (carry over), or health untouched (discard) |
| 4 | Weapon with one Electricity source, no crit, Fanged Fusillade (+45 % SD), one proc: count ticks | 9 (ceil) or 8 (floor). Same with Slash: 8 in both cases |
| 5 | Slash tick, seed 40, Rifle Elementalist (+90 %), no faction bonus | (40 × 1.9 + 1) × 0.35 = 26.95, or (40 + 1) × 0.35 × 1.9 = 27.265: both show 27. Use seed 100 with +180 % status damage: 98.35 (shows 98) or 98.98 (shows 99) |
| 6 | Weapon that lands 8 pellets, all proccing Slash on one shot, seed 10 each | one number (80 + 1) × 0.35 = 28.35, or eight numbers of 3.85 |
| 7 | Enemy with known health, many hits of raw 1.4 each | health falls by 1 per hit (rounded) or 1.4 per hit |
| 8 | Two Electricity procs 0.5 s apart, same weapon | one number per second (shared pulse) or two |
| 9 | Break 1,000 shields with 10 Magnetic stacks, no mods | six Electricity numbers of 50 (wiki), or an extra number at the break (inspiration: 100, or 83.3 for a w = 0.2 weapon) |
| 10 | Piercing Caliber weapon: Puncture stacks on a normal enemy, an Acolyte, an Eximus with overguard | 6; 5 or 4; 6, 5 or 4 |
| 11 | Bind proc duration, no duration mods | 7 s or 8 s |
| 12 | Bane, Roar and Kinbound against a Drowner Clotholyst; any faction mod against a Sump Bushi | Sentient bonuses apply to the first; none expected on the second |
| 13 | Sump Arcus Eximus, level 50, normal path | 43,724 (Health 150 as base) or 48,388 (262 as base) |
| 14 | Weapon with only a Tau source, 100 % status chance, ten hits: Tau stacks and later procs per hit | rises towards 2 procs per hit if self-applying; stays at 1 otherwise |

## 7. Checked and found correct

- DoT coefficients 0.35 (Slash), 0.5 (Heat, Toxin, Electricity, Gas) and 0.3 (Blast): pages and `Module:DamageTypes/data` (`TickDamage`).
- Faction bonus twice on every DoT and on Blast; once for the inherited part of Heat (`Heat_Damage` §Heat Inherit; TV-03-06 reproduces 696 and 237).
- Heat: pool, shared refreshed timer, longest duration wins (E-3.7).
- Heat strip 0, 15.9, 29.3, 40.5, 50 % in 0.5 s steps, back in 1.5 s steps (E-3.8).
- Viral and Magnetic 2.0 to 4.25; Corrosive 26 % + 6 %, 80 % at 10, 100 % at 14.
- Cold +0.10, +0.05 per stack, +0.50 at 9, +1.0 Frozen; cap 4 on bosses and with overguard (module `MaxStacksOverguard = 4`).
- Durations of the 15 older statuses against `Status_Effect` and the module.
- Blast fuse 1.5 s, 10 stacks, x3 to others, no falloff, no elemental scaling.
- Magnetic break total: 3 % per stack, status damage twice (x3.61), faction twice (TV-03-11 gives the page's 1,083 with the +90 % mod).
- Gas scales with literal Gas only; forced primary-element procs scale with that element's mods even when combined.
- Same-shot Viral is not seen by sibling pellets; the first Electricity or Gas tick sees it.
- Faction table 5.1: all 14 rows with modifiers rebuilt from the module, no difference.
- Curve coefficients of 05 §6.1 for every class, including overguard.
- Armor: floor, 200 to 2,700 clamp, 0.9·sqrt(A/2700); overguard uses L − 1 for all Eximus.
- Steel Path x2.5 on health and shield, none on armor; +100, +50, +20 level offsets.
- Sentient adaptation gates, resistances and per-hit caps against the current page.
- Shield gate 0.1 s, 5 %, weak points bypass, slams blocked: the inspiration now uses the same values.
- 00 against 03 and 05: E-12, E-13, E-15, CD-04 to CD-09 and the §2.4 status symbols agree with the topic documents. The contradictions I found are between the spec and current sources, not between the documents.

## 8. Refuted during verification

No finding was refuted outright. One claim inside a finding was, and should not be raised again without an in-game test:

- "Electricity and Gas should tick ceil(duration) times" (AUD-DE-04 as first written, with ceil as the new default). The
  wiki text allows both counts, and `Lasting_Sting` names Gas in the note that supports `floor`. It stays an open
  question (OQ-307), not a spec correction.
