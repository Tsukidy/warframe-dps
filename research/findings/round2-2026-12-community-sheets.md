Status: cross-checked (2026-12-28, one verifier pass)

# Round 2, 2026-12-28: the community test spreadsheets behind the wiki's Condition Overload and Compression tables

"CO" = the bonus "+X% damage per status type on the target" (Galvanized Aptitude, Savvy, Shot; Condition Overload on melee). **Additive** = summed with Serration-type mods, **multiplicative** = a separate factor. "Our table" = `round2-2026-12-co-per-attack.md`. The wiki still decides every default; this file only reports.

## 1. Short answer

- All four spreadsheets were read, every tab, plus one more spreadsheet and two short documents they link to.
  - Verification: confirmed (2026-12-28): 35 cached tabs parsed with an own parser (all grid chunks of long tabs); tab lists compared with each file's menu, none missing.
- **Real damage readings exist** for 223 of our 867 gun attacks (142 primary, 81 secondary). All come from one tester (Prof_Blocks_007), from 2022 and April 2023. The other lists hold only verdicts.
  - Verification: confirmed (2026-12-28): rebuilt from PB22 and PB23: 223 attacks, 142 and 81. The unmodded and observed numbers of all cited rows equal the sheet.
- **The tick-only primaries are mostly confirmed.** Of the 24 primary projectile hits that rested on a tick alone, 18 have a reading and all 18 add at 100 %. Four more have a verdict "adds". Two (Simulor, Synoid Simulor) are contradicted: no contact damage.
  - Verification: confirmed, softened (2026-12-28): 18, 4 and 2 rebuilt. For the two Simulors the module lists Impact 0 for the orb launch and PB23 a base of 0, so "adds" and "nothing" give the same damage: a wording error of the wiki without effect on numbers.
- **All eight "open" attacks add** at 100 %; five by a reading, three by a verdict.
  - Verification: confirmed (2026-12-28): the eight rows of 5.2 read one by one.
- **The wiki's Scourge rows contradict its own sources.** The catalogue says the throw multiplies. Two sets of readings and every list say the throw adds and the primary fire multiplies.
  - Verification: confirmed, wording corrected (2026-12-28): the wiki lists only the throw (multiplying); it has no row for the primary fire, so "swapped" is an interpretation. All sheet rows read.
- **The Acceltra adds, on 26.** The reading is 134; 26 gives 134.4 and 28 gives 137.6. Acceltra Prime adds on its full 44, by verdict only.
  - Verification: confirmed (2026-12-28): 35 × 2.65 + 26 × 1.6 = 134.35; with 28: 137.55. PB22 r2 and PB23 r2 both read 134.
- **Four Incarnon forms change sides by verdict:** Gammacor, Synoid Gammacor, Ballistica and Rakta Ballistica multiply. Gorgon, Strun, Vectis, Lex and Torid's beam add. None of these has a reading, and the verdicts for the Ballistica, Gorgon and Vectis forms are second-hand.
  - Verification: confirmed, evidence kind corrected (2026-12-28): the verdicts stand in WF as quoted. The changelog (r5) says the week 9 Incarnons (Vectis, Ballistica) came from another person ("courtesy of jake"), and the keeper does not own the Gorgon form (Compression r47).
- **General question, readings only:** of 190 projectile direct hits where CO does something, 135 add and 55 multiply (29 %). Primaries 84 to 36, secondaries 51 to 19.
  - Verification: confirmed for the stated filter (2026-12-28): 84/36/5 and 51/19/1 rebuilt. The filter leaves out bomblets and the Trumna alt-fire; with them 140 add and 59 multiply (30 %), see section 8.
- **Compression** has no readings anywhere. A linked document says it "applies to both the radial and the direct hit that generated the radial". The keeper marks 19 rows as retested, beside a note "Last checked: u45.0"; the Stahlta alt-fire is one of them.
  - Verification: corrected (2026-12-28): the retest marks were missing from the first version (6.2).

## 2. Method and limits

**How the sheets were fetched.** The export links on `docs.google.com` redirect to `doc-*-sheets.googleusercontent.com`, which the network policy refuses (section 11). That host was not used. The same tabs are served by `docs.google.com` itself as a web view (`/htmlview/sheet?headers=true&gid=<gid>`), and that is what was read. Files: `research/external/cache/sheets/<code>.<gid>.html`. Parsed with `python3 -I`; merged cells, fill colours and text colours were kept.

**What the web view does not show:** cell notes. PB22 refers to notes on Acceltra, Miter, Ballistica Prime, Pox, Angstrum, Scourge Prime and Sporelacer; they were not read. Formulas and file dates are not shown either.

**Tick boxes.** Rainy's tabs from 31.2.0 on have a column "Check" and the WF *Compression* tab a column "retested". The web view shows whether each box is ticked. "Check" is not explained and is not used here (26 boxes ticked in RA31.2, 17 in RA32, none in RA38). (Added by verifier.)

**Matching.** A script matched sheet rows to our attacks. The matches for WF, AM22 and PB22 were read through completely, those for the older Rainy tabs mostly. A row that names "X (Prime)" was applied to X and X Prime only, never to a Wraith, Vandal or Mk1 that it does not name.
- Verification: confirmed (2026-12-28): all 1,130 pairs of sheet row and attack listed by an own script and read through; for PB23 also the sheet's base damage compared with the data module. No row is matched to a wrong weapon. One attack match needed a correction: the thrown Ferrox and Tenet Ferrox (section 7).

**These lists are not independent.** Rainy's first tab marks about 40 rows as copied from Prof_Blocks (RA31.1 K2, gold text). WF is a copy of Rainy's list, continued by another person (WF M2, N2: "Made by rainy", "Forked by aurelia"). The wiki was filled from these lists. Agreement between WF, Rainy and the wiki is therefore often one source seen three times. Rainy's note "32.2.10 sheet retest (~10 hours)" (WF changelog r63) suggests a second set of own tests.
- Verification: confirmed (2026-12-28): WF M2, N2 and the gold rows read. 42 rows of RA31.1 are gold.

**Age.** The readings are from Updates 31.1 to 33. The CO page's patch history names one gun of this group in a later fix: Update 36 fixed the Artemis Bow, so its four readings ("Doesn't Work") are out of date.
- Verification: corrected (2026-12-28): the patch history lists more than one later change. Updates 31.2 and 31.5 made CO include the innate bonus of Kuva and Tenet projectile weapons, and 31.1.7 did the same for hitscan ones; both came after PB22 (31.1.0). So the PB22 numbers of additive Kuva and Tenet weapons are out of date (Kuva Bramma 919, today's formula 995); PB23 read them again after the fix. Only in PB22: the Kuva Bramma and Kuva Zarr bomblets and Kuva Kohm. Whether they add or multiply is not affected.

### Codes

| Code | Meaning |
|---|---|
| PB22 | "Copy of Galvanized Status Mods", tabs Primaries, Secondaries, Hitscan. Readings by Prof_Blocks_007 for Update 31.1.0 |
| PB23 | "Galvanized Mods April 2023 retest", tabs Primaries, Secondaries. Readings by Prof_Blocks_007 |
| RA31.1, RA31.2, RA32, RA38 | Rainy's list, tabs "31.1.7", "31.2.0", "32.2.10", "38.0.12 Edition" |
| WF | WFCD maintained list, tab "CO sheet" unless another tab is named |
| AM22 | Arbitrary Mary's list, 2022, tabs Primaries, Secondaries, Hitscan |
| r12 | row 12 of that tab |
| A, M, N | additive, multiplicative, no effect |
| 35→134 | reading: damage without mods → damage with base damage mod, 2 (primary) or 3 (secondary) Galvanized stacks and 2 statuses. Some PB23 readings are critical hits; the sheet accounts for that |
| § | the sheet marks the row as second- or third-hand (gold text) |
| Hitscan rN | row N of the tab Hitscan of PB22 (added by verifier; the first version cited these rows without the tab name) |

Primary rows are in the tab Primaries, secondary rows in Secondaries.

**The build behind the readings.** PB22 states it in its headers: "+165% dmg and Galvanized 2proc/2stack" for primaries (K1), "+220% dmg and Galvanized 2proc/3stack" for secondaries (K1 of that tab). PB23 does not, but its expected values use the same factors (4.25 and 5.6). The target is an Infested Charger (PB23 E1). So an additive hit reads 4.25 × (primary) or 5.6 × (secondary) the unmodded number, and a multiplicative one 6.89 × or 10.88 ×. I recomputed the factor for every reading. The numbers fit the verdict words, except where the row contains another factor that the sheet does not separate: charge (Miter, Epitaph, Staticor, Ballistica Prime), zoom (Sporothrix), the progenitor bonus (PB22), Cedo's own status bonus and the hidden factor 10 on the Tenet Plinx alt-fire contact (WF r345). For those I took the sheet's word.
- Verification: corrected (2026-12-28): factor recomputed for all 405 readings. The Tenet Plinx factor was called a "magazine bonus"; 118 × 10 × 10.88 = 12,838 against 12,806 read, which is WF's "Contact damage deals 10x listed damage". In PB22 the CO part leaves out the progenitor bonus on additive projectiles (Kuva Bramma 919); in PB23 it is included (2090 on a critical hit of 2.1 = 995 = 234 × 4.25). The CO page dates this fix to Updates 31.2 and 31.5.

## 3. What each spreadsheet is

| | PB23 | PB22 | Rainy | AM22 | WF |
|---|---|---|---|---|---|
| Name on the wiki | "Prof_Blocks_007's list" | not cited; linked from Rainy's tabs (cell L2, K2 or P2) | "Rainy's list" | "Arbitrary Mary's Original List (2022 version, outdated)" | "WFCD maintained list" |
| Title | Galvanized Mods April 2023 retest | Copy of Galvanized Status Mods | Galvanized GunCO on Projectiles - 32.2.10 edition | Galvanized Status Mods | CO data sheet |
| Kept by, as the file says | Prof_Blocks_007 (named by the others) | data by "Wisdom; A Blessing", "update 31.1.0 additions by Prof_Blocks_007" (README r2) | rainy; 31.1.7 tab "vhwatgoes" | "Wisdom; A Blessing" (README r27). The file does not contain the name Arbitrary Mary | aurelia, from rainy's list; an older tab "Made by lia" |
| Last update shown | title only: April 2023 | Update 31.1.0 | RA31.1: 23/02/2022; RA31.2: 07/02/2023; RA38 has a note "40.0.0 sheet additions" | 2/9/22, "currently outdated" | changelog up to U43.0.1 (June 17th). Later entries exist: the Vondar rows (a weapon of U45), and beside the Compression tab the note "Last checked: u45.0" with 19 rows ticked "retested" |
| Guns | 144 primary rows (136 with a reading), 82 secondary rows (76) | 118 + 67 + 8 rows, all with a reading | 181, 204, 242 and 265 rows matched to our guns | 89 + 61 + 8 rows | 377 rows matched to our guns |
| Our attacks covered | 205 on 144 weapons | 193 on 138 weapons | 182, 208, 259, 288 | 153 (+8 hitscan) | 410 on 248 weapons |
| Readings or verdicts | **readings** with base, expected and observed damage | **readings** | verdicts and percentages | "Scales Off Of" values, no raw readings | verdicts and percentages |
| Game version per row | no | no | per tab | no | no |

**Tabs and columns**

- Verification: corrected (2026-12-28): row counts, coverage and titles rebuilt. Two corrections: AM22 Hitscan has 8 rows for 8 attacks, not 14; the "u45.0" note is a cell merged over six rows and seven columns beside the table, so it does not belong to one row.

- **PB23.** *Primaries*, *Secondaries*: family, name, attack, behaviour word ("Works" = additive 100 %, "Multiplicative", "Uses Quick Shot" = additive on the uncharged damage, "Exception Case", "Doesn't Work"), expected damage, observed damage, critical or not, ratio, damage by type, base, crit multiplier, unmodded damage. *Calculator*: scratch copy. *Melee Stances sheet v2*: per-hit melee readings. *Irregular Stance CO Mults*, *EffectiveCOmults*, *IrregularCOmultsCheck*: summaries of it. *Finishers Test Sheet*, *Finishers*: finisher readings. *Melee Stance Test Weapons*: base values. *AAAAAAAAAAAA*: a test of critical and slash rounding with one weapon.
- **PB22.** The 2022 columns of AM22, then the Update 31.1.0 reading. *Wednesday*: empty.
- **Rainy.** Per row: CO factor (percent of the attack's own base), damage math (adds, multiplies), single-target value, notes. RA32 and RA38 also hold melee, exalted weapons and stances.
- **AM22.** Base damage, the damage the bonus scales off, ratio, "Multiplicative to Base Damage Mods?", "Works". *Wednesday*: empty.
- **WF.** *CO sheet*: as Rainy, with arch-guns, companion weapons, amps. *Stance CO*, *Compression*, *Compression sheet (pre u43.0.5)*, *Changelog*, a guide and *How to test for CO values*.

**Two things about WF to know before using it.**

1. Its "CO factor" for explosions of hitscan shots is 100 % where the wiki prints 250 % (Opticor, Mausolon) or 350 % (Ferrox). WF counts relative to the hitscan damage, the wiki relative to the explosion's own damage. This is a change of definition, not a disagreement.
2. For genesis Incarnon weapons it lists one percentage per Evolution II perk. The changelog (r21) says these were added as formulas, "base / (base + evo bonuses)". They are computed, not measured.
   - Verification: confirmed (2026-12-28): both points. Changelog r21 speaks of the normal modes ("incarnoff"); the entries for the Incarnon forms are older and mostly stem from Rainy ("Incarnon entries for 20 / 23 ranged attacks", r51).

**AM22 explains an old wiki speculation.** In February 2022 many projectiles took CO from a small fixed number instead of their own damage: 10 for the Acceltra, Penta, Tetra and Supra, 8 for Boltor and Paris (AM22 C2 to C90). The CO page's note on Update 31.1 says the same ("a default CO damage of 10"). PB22 shows the state after that fix. AM22 is useful as history only.
- Verification: confirmed (2026-12-28): column C of AM22 read for the six named weapons.

## 4. Comparison with our table

### 4.1 Counts

Behaviour only (adds, multiplies, nothing), per sheet:

| Sheet | Our attacks covered | Same as ours | Settles an "open" one | Different |
|---|---|---|---|---|
| PB22 | 193 | 186 | 3 | 4 |
| PB23 | 205 | 194 | 5 | 6 |
| RA31.1 | 182 | 173 | 3 | 6 |
| RA31.2 | 208 | 196 | 5 | 7 |
| RA32 | 259 | 248 (+1 that holds both results) | 5 | 5 |
| RA38 | 288 | 280 | 5 | 3 |
| WF | 410 | 385 | 8 | 17 |
| AM22 (outdated) | 153 | 138 | 2 | 13 |
| AM22 Hitscan | 8 | 8 | 0 | 0 |

Using the newest verdict for each attack: **428 of 867 attacks are covered; 401 agree, 8 "open" ones are settled, 19 differ.** Not covered: 439, mostly explosions of projectiles (which the sheets leave out on purpose) and ordinary hitscan guns (for which RA38 r3 and r4 state "Most Hit-Scan Weapons, 100%, Adds"). Projectile hits on primaries and secondaries that no sheet names: Artemis Bow Prime (4), Gorgon Wraith, Latron Wraith, Mk1-Strun, Strun Wraith, Mk1-Paris and Mk1-Kunai Incarnon forms, Steflos Prime ("Not Owned", WF r199), Castanas and Sancti Castanas, and Noctua's Wordwarden.

Where a wiki catalogue row can be checked against a reading, the base it gives is right, apart from the cases in 4.2. Of our 209 rows with evidence T1 or T2, 112 have a reading.
- Verification: corrected (2026-12-28): the comparison was rebuilt per sheet with an own script. PB22, PB23, RA31.1, RA31.2, RA32, RA38, WF and AM22 give the same counts; AM22 Hitscan was wrong (14, is 8). The totals 428 = 401 + 8 + 19 hold. Rows whose comparison result differed from the researcher's: 0. The 19 differ from **our table**; one of them (Scyotid) does not contradict the wiki's own number.

### 4.2 Every disagreement

**A. Different behaviour (19 attacks)**

| # | Weapon, attack | Wiki or our table | Sheets | Sheet version | Verification (2026-12-28) |
|---|---|---|---|---|---|
| 1 | Scourge, throw | multiplicative 100 % (catalogue L345) | adds 100 %: PB22 r92 291→1235; PB23 r115 145→618; RA31.1 r71, RA31.2 r14, RA32 r19, RA38 r38, WF r21 | 31.1.0 to 43 | confirmed; all seven rows read |
| 2 | Scourge Prime, throw | multiplicative 100 % (L347) | adds 100 %: PB23 r113 194→823; RA38 r40; WF r23. PB22 r94 and RA31.1 r74: the charged throw added only 67 % at the time | 31.1.0 to 43 | confirmed. 581→2160 gives a base of 388, twice the quick throw (67 %). PB23 read a throw of 194 only; the charge levels were later removed (changelog r73) |
| 3, 4 | Simulor and Synoid Simulor, orb launch | checklist "Additive", ticked | 0 %, "No contact damage, only AOE": WF r192, r193. PB23 r117, r118 list base 0 | 39 or later | confirmed, without effect: the module lists 0 damage for this hit |
| 5 | Vondar, alternate fire | none (weapon page L26) | adds 100 %: WF r216§ | 45 or later | confirmed. The weapon is from U45, so the entry is from December 2026. The page's line was added on 2026-12-25 by an unregistered editor |
| 6 | Scyotid, alternate fire | none, 320 → 0 (L499) | two hits: WF r302 "Alt Fire Grab" 0 %, "320 unlisted base damage" (agrees with the wiki); WF r301 "Alt Fire" adds 100 % (the listed 40 Toxin) | 39 or later | **corrected**: not a contradiction of the wiki. The module lists the alternate fire with 40 Toxin; the wiki's 0 % row has 320 damage, which is the "Grab" of WF r302. So WF agrees with the wiki on the 320 hit and adds that the listed 40 hit takes CO |
| 7, 8 | Ballistica and Rakta Ballistica, Incarnon form | checklist "Additive" for the weapon, form not mentioned | multiplies: WF r242, r245 (second-hand) | 43 | confirmed; second-hand ("courtesy of jake", changelog r5) |
| 9, 10 | Gammacor and Synoid Gammacor, Incarnon form | checklist "Additive" for the weapon, typed "Hitscan" | multiplies: WF r257 | not dated | confirmed |
| 11 | Mutalist Quanta, infested orb | checklist "Additive" for the weapon | no effect: PB23 r79 10→27 (2.65 × 10 = 26.5; additive would read 43). The behaviour cell is empty | April 2023 | confirmed |
| 12 to 15 | Lizzie, four waves | checklist "Likely Additive", not ticked | multiplies: WF r33 "Lizzie Waves" | 39 or later | confirmed |
| 16 | Cortege (Atmosphere), alternate fire | checklist "alt-fire Multiplicative", not ticked | adds 100 %: WF r448 | 39 or later | confirmed |
| 17, 18 | Corvas in space, both shots | ours additive, assumed; the wiki tests only the atmosphere record | multiplies: WF r451, r452. In atmosphere it adds (r449, r450), as on the wiki | 39 or later | confirmed; r444: "Results for atmosphere mode unless stated otherwise" |
| 19 | Alternox, alternate-fire pulses | ours none, assumed | adds 100 % on the enemy the orb sticks to: PB23 r9 50→212; RA31.2 r18, RA32 r23, RA38 r42; WF r25, r27 (notes) | 31.2 to 43 | confirmed |

**B. Same behaviour, different base or percentage**

| # | Weapon, attack | Wiki | Sheets | Verification (2026-12-28) |
|---|---|---|---|---|
| 20, 21 | Opticor and Opticor Vandal, charged direct hit | both weapon pages: scales from the quick shot (50 %) | 100 %: PB22 Hitscan r5 1078→4582 and r6 419→1780, "Appears to work normally, unlike other charged weapons"; WF r167, r168§ "CO respects charge bonus". AM22 Hitscan r5, r6 has 50 % | confirmed. Also RA32 r115 and RA38 r138: the charged explosion is "Based on fullcharge hitscan damage" |
| 22 | Daikyu, charged shot | checklist "only applies to uncharged (base) damage"; weapon page "acts the same as ... Serration" | 100 %: PB22 r28 755→3207, PB23 r40 (critical hit, ratio 1.00), RA38 r112, WF r117. Only Daikyu Prime is 50 % (WF r119) | confirmed |
| 23 | Kulstar bomblets | 75 → 200, printed "257%" | 267 %: RA38 r265§, WF r344§; PB22 r32 75→720 gives a base of 200. The wiki's percentage is a slip (04 EC-04-05 already uses 2.6667) | confirmed; (720 − 240) / 2.4 = 200 |
| 24 | Zylok and Zylok Prime, Incarnon explosion | 776 → 700, 90 % | base of the direct hit, 500 on the Prime: 68.49 % (WF, How to test r48 to r51). Zylok: 59 %, "Based on 400 damage (same as direct hit)" (RA38 r213). The WF single-target value (79 %, r279) fits 500, not 700 | confirmed; 1000 / 1260 = 79 % |
| 25 | Despair, Incarnon form | 100 %, or 50 % with Evolution II perk 2 | 55 % or 50 % (WF r251), 54 % or 35 % (RA38 r204§) | confirmed |
| 26 | Acceltra | 74.3 %, base 26 | RA32 r5, r6: two rockets, "blue" adds 80 % on 28, "red" multiplies on 28. RA38 r25: 80 %, but its note says 26. WF r6: 74 %, 26. Readings: 26 (section 5.4) | confirmed |
| 27 | Opticor Vandal, charged explosion | 200 → 400, 200 % | RA32 r117, RA38 r140: 100 %, "Based on quickshot hitscan damage". WF r168§ (single-target 133 %) fits the wiki | confirmed; 800 / 600 = 133 % |
| 28 | Kuva Bramma bomblets | ours 382 % (computed 187/49) | 382 %: WF r138. RA38 r116: 492 %. Reading PB22 r45 61→462 gives a base of 187, as ours | confirmed; (462 − 161.65) / 1.6 = 187.7 |

**C. The wiki's own word against its own table**

| # | Weapon | Sheets | Verification (2026-12-28) |
|---|---|---|---|
| 29 | Mausolon: checklist "Multiplicative", catalogue "Adding" (250 %, 33 %) | adds: RA38 r20§, r21; WF r464, r465. The catalogue is right by both lists | confirmed |

**D. Earlier tabs later corrected by their own keepers.** Zakti and Zakti Prime add in RA31.1 and RA31.2, multiply since RA32 (changelog: "small number of mistakes from the first run, notibly Zakti, Zenistar, Contagion"); the readings multiply (PB23 r80, r81 30→326). Artemis Bow: no effect up to RA32, adds from RA38, after the Update 36 fix. AM22 differs in 13 cases, all from before Update 31.1.
- Verification: confirmed (2026-12-28): the Zakti, Artemis and Zenistar rows of every tab read; AM22 differs in 13 attacks.

**What "drifted".** The Scourge row has said "Throw, Multiplies" since the first version of the CO page (2594349, 2023-07-29, "Porting info"). The list it was taken from has "Scourge, Multiplies" directly above "Scourge Throw, Adds" (RA32 r18, r19). The most likely cause is that the wrong label was copied. The Opticor note (2023-08-23) matches the value that AM22 held before Update 31.1; whether it was copied from there is not shown.
- Verification: confirmed as an inference (2026-12-28): revision 2594349 has "Scourge Throw, 150, Multiplies" and no Scourge primary row; RA32 r18 to r21 as quoted. Both Opticor pages were edited by one user on 2023-08-23. That a label was copied wrongly is likely, not shown.

### 4.3 The full table

Our attacks with a row in PB22, PB23, Rainy or WF. "Rainy, newest tab" shows only the newest tab that has the attack.

- Verification: confirmed (2026-12-28): every cell of the 428 rows compared with the sheet by script (behaviour, numbers, percentage, second-hand mark): no wrong value. Changed: the tab name added to eight PB22 Hitscan rows, and the comparison cell of Scyotid, Ferrox and Tenet Ferrox.

| Weapon | Attack | Our result | Our evidence | PB22 | PB23 | Rainy, newest tab | WF | Comparison |
|---|---|---|---|---|---|---|---|---|
| Acceltra | Rocket Impact | additive, 74.3% | T1 | r2 A 35→134 | r2 A 35→134 | RA38 r25 A 80% | r6 A 74% | ok, base 26 by reading |
| Acceltra Prime | Rocket Impact | additive | T5 |  |  | RA38 r26 A 100% | r7 A 100% | ok |
| Aeolak | Normal Attack | multiplicative | T1 |  | r3 M 63→433 | RA38 r27 M 100% | r8 M 100% | ok |
| Aeolak | Alt-Fire | multiplicative | T1 |  | r4 M 111→1751 | RA38 r28 M 100% | r9 M 100% | ok |
| Afentis | Semi | additive | A |  | r5 A 105→445 | RA38 r29 A 100% | r10 A 100% | ok |
| Afentis | Spear Throw | additive | A |  | r6 A 438→1859 | RA38 r30 A 100% | r11 A 100% | ok |
| Afentis Prime | Semi | additive | A |  |  |  | r12 A 100% | ok |
| Afentis Prime | Spear Throw | additive | A |  |  |  | r13 A 100% | ok |
| Alternox | Normal Attack | multiplicative | T1 |  | r7 M 62→427 | RA38 r41 M 100% | r24 M 100% | ok |
| Alternox | Alt-Fire Contact | open | A |  | r8 A 52→219 | RA38 r43 A 100% | r25 A 100% | settles: additive |
| Alternox | Alt-Fire Damage over Time | none | A |  | r9 A 50→212 | RA38 r42 A 100% |  | **DIFF**: additive |
| Alternox Prime | Normal Attack | multiplicative | T1 |  |  |  | r26 M 100% | ok |
| Alternox Prime | Alt-Fire Contact | open | A |  |  |  | r27 A 100% | settles: additive |
| Ambassador | Charged AoE | additive, 75% | T1 |  |  | RA38 r44 A 75% | r28 A 100% | ok |
| Arca Plasmor | Normal Attack | multiplicative | T1 | r3 M 300→2067 | r10 M 300→2067 | RA38 r45 M 100% | r29 M 100% | ok |
| Artemis Bow | Base Uncharged Shot | additive, 31.25% | T1 | r4 N 244→646; r5 N 244→646 | r12 N 244→646 | RA38 r47 A 16% | r31 A N/A | ok (readings are from before the Update 36 fix) |
| Artemis Bow | Base Charged Shot | additive, 31.25% | T1 | r4 N 244→646 | r13 N 244→646 | RA38 r47 A 16% | r31 A N/A | ok (readings are from before the Update 36 fix) |
| Artemis Bow | Concentrated Arrow Uncharged Shot | none | T4 | r7 N 244→646 | r14 N 244→646 | RA38 r48 N 0% |  | ok |
| Artemis Bow | Concentrated Arrow Charged Shot | none | T4 | r6 N 244→646 |  | RA38 r48 N 0% |  | ok |
| Astilla | Slug Impact | additive | T5 | r8 A 70→297 | r19 A 70→297 | RA38 r56 A 100% | r36 A 100% | ok |
| Astilla Prime | Slug Impact | additive | T5 | r9 A 100→425 | r18 A 100→425 | RA38 r57 A 100% | r37 A 100% | ok |
| Attica | Normal Attack | additive | T5 | r10 A 84→356 | r20 A 84→356 | RA38 r49 A 100% | r38 A 100% | ok |
| Basmu | Auto | multiplicative | T1 | r11 M 39→269 | r21 M 39→269 | RA38 r59 M 100% | r45 M 100% | ok |
| Battacor | Normal Attack | multiplicative | T1 | r12 M 66→455 | r22 M 66→455 | RA38 r60 M 100% | r48 M 100% | ok |
| Battacor | Secondary Fire | additive | T4 |  |  | RA31.2 r34 A 100% | r49 A 100% | ok |
| Battacor | Secondary Fire AoE | additive, direct target only; 100% if it uses the parent b… | S2 |  |  | RA38 r61 A 100% | r49 A 100% | ok |
| Boar | Incarnon Form | additive | A |  |  |  | r54 A 75% / 56% / 65% | ok |
| Boar Prime | Normal Attack | additive | A |  |  |  | r53 A 80% / 63% / 71% | ok |
| Boar Prime | Incarnon Form | additive | A |  |  |  | r54 A 75% / 56% / 65% | ok |
| Boltor | Normal Attack | additive | A | r13 A 27→116 | r23 A 27→116 | RA38 r62 A 100% | r50 A 100% | ok |
| Boltor | Incarnon Form | additive | A |  |  | RA38 r65 A 95% / 92%§ | r56 A 95% / 97% / 90%; r58 A 83% / 91% / 71% | ok |
| Boltor Prime | Normal Attack | additive | A | r14 A 46→195 | r24 A 46→195 | RA38 r63 A 100% | r51 A 100%; r55 A 92% / 96% / 85% | ok |
| Boltor Prime | Incarnon Form | additive | A |  |  | RA38 r65 A 95% / 92%§ | r56 A 95% / 97% / 90% | ok |
| Braton | Incarnon Form | additive | S1 |  |  | RA38 r66 A 95%§ | r60 A 95% / 63% / 97%; r62 A 84% / 59% / 89% | ok |
| Braton Prime | Normal Attack | additive | A |  |  |  | r59 A 90% / 45% / 95% | ok |
| Braton Prime | Incarnon Form | additive | A |  |  | RA38 r66 A 95%§ | r60 A 95% / 63% / 97% | ok |
| Braton Vandal | Normal Attack | additive | A |  |  |  | r61 A 74% / 43% / 81% | ok |
| Braton Vandal | Incarnon Form | additive | A |  |  |  | r62 A 84% / 59% / 89% | ok |
| Bubonico | Auto | multiplicative | T1 | r15 M 45→313 | r26 M 45→313 | RA38 r75 M 100% | r93 M 100% | ok |
| Bubonico | Burst | multiplicative | T1 | r16 M 9→62 | r27 M 9→62 | RA38 r76 M 100% | r94 M 100% | ok |
| Burston | Incarnon Form | additive | A |  |  | RA38 r67 A 24%§ | r64 A 24% | ok |
| Burston Prime | Normal Attack | additive | A |  |  |  | r63 A 52% | ok |
| Burston Prime | Incarnon Form | additive | A |  |  | RA38 r67 A 24%§ | r64 A 24% | ok |
| Buzlok | Normal Attack | multiplicative | T1 | r17 M 62→426 | r28 M 62→1065 | RA38 r77 M 100% | r97 M 100% | ok |
| Buzlok | Beacon | multiplicative | T1 | r18 M 13→88 | r29 M 3→21 | RA38 r78 M 100% | r98 M 100% | ok |
| Carmine Penta | Grenade Impact | additive | T5 | r19 A 75→319 | r99 A 75→319 | RA38 r148 A 100% | r176 A 100% | ok |
| Catchmoon (Primary) | Normal Attack | multiplicative | T1 | r20 M 129→888 | r30 M 129→888 | RA38 r79 M 100% | r99 M 100% | ok |
| Cedo | Alt-Fire Glaive | multiplicative | T1 | r21 M 25→252 | r31 M 25→252 | RA38 r82 M 100% | r103 M 100% | ok |
| Cedo Prime | Alt-Fire Glaive | multiplicative | T1 |  |  |  | r104 M 100% | ok |
| Cernos | Uncharged Shot | additive | A | r23 A 193→820 | r36 A 193→820 | RA38 r85 A 100% | r105 A 100% | ok |
| Cernos | Charged Shot | additive, 50% | T1 | r22 A 386→1331 | r37 A 386→1331 | RA38 r86 A 50% | r106 A 50% | ok |
| Cernos Prime | Uncharged Horizontal/Vertical Shot | additive | A | r25 A 187→794 | r34 A 93→794 | RA38 r87 A 100% | r107 A 100% | ok |
| Cernos Prime | Charged Horizontal/Vertical Shot | additive, 50% | T1 | r24 A 374→1290 | r35 A 187→1290 | RA38 r88 A 50% | r108 A 50% | ok |
| Cinta | Quick Shot | multiplicative | T1 |  |  | RA38 r89 M 100% | r114 M 100% | ok |
| Cinta | Charged Shot | multiplicative | T1 |  |  | RA38 r91 M 100% | r116 M 100% | ok |
| Cinta | Perfect Shot | multiplicative | T1 |  |  | RA38 r90 M 100% | r115 M 100% | ok |
| Coda Bassocyst | Normal Attack | multiplicative | T1 |  |  | RA38 r58 M 100% | r46 M 100% | ok |
| Coda Bassocyst | Alt-Fire | none | T1 |  |  |  | r47 N 0% | ok |
| Coda Bubonico | Auto | multiplicative | S1 |  |  |  | r95 M 100% | ok |
| Coda Bubonico | Burst | multiplicative | S1 |  |  |  | r96 M 100% | ok |
| Coda Hema | Normal Attack | multiplicative | T1 |  |  |  | r158 M 100% | ok |
| Coda Sporothrix | Normal Attack | additive | T5 |  |  | RA38 r165 A 100% | r195 A 100% | ok |
| Corinth | Air Burst Projectile | additive | A | r26 A 100→425 | r39 A 100→425 | RA38 r83 A 100% | r140 A 100% | ok |
| Corinth Prime | Air Burst Projectile | additive | A | r27 A 100→425 | r38 A 100→425 | RA38 r84 A 100% | r141 A 100% | ok |
| Daikyu | Charged Shot | additive, uncharged base, value not given | T4 | r28 A 755→3207 | r40 A 755→6416 | RA38 r112 A 100% | r117 A 100% | DIFF base: checklist "uncharged", reading 100 % |
| Daikyu Prime | Quick Shot | additive | A |  |  |  | r118 A 100% | ok |
| Daikyu Prime | Charged Shot | additive, 50% | T1 |  |  |  | r119 A 50% | ok |
| Dera | Normal Attack | additive | A | r29 A 30→129 | r42 A 30→129 | RA38 r118 A 100% | r142 A 100% | ok |
| Dera | Incarnon Form | additive | A |  |  |  | r66 A 98% / 99% | ok |
| Dera Vandal | Normal Attack | additive | A | r30 A 33→138 | r41 A 33→138 | RA38 r119 A 100% | r65 A 84% / 89%; r143 A 100% | ok |
| Dera Vandal | Incarnon Form | additive | A |  |  |  | r66 A 98% / 99% | ok |
| Drakgoon | Uncharged Shot | additive | A | r32 A 46→197 | r43 A 46→196 | RA38 r120 A 100% | r144 A 100% | ok |
| Drakgoon | Charged Shot | additive, 57% | T1 | r31 A 89→316 | r44 A 89→316 | RA38 r121 A 57% | r145 A 57% | ok |
| Dread | Uncharged Shot | additive | A | r34 A 213→904 | r47 A 213→1808 | RA38 r99 A 100% | r67 A 71% / 77% / 63%; r120 A 100% | ok |
| Dread | Charged Shot | additive, 50% | T1 | r33 A 410→1413 | r48 A 410→2826 | RA38 r100 A 50% | r68 A 41% / 44% / 39%; r121 A 50% | ok |
| Dread | Incarnon Form Charged Shot | multiplicative | T1 |  |  | RA38 r68 M 100% | r69 M 100% | ok |
| Enkaus | Alt-Fire | additive | A |  |  |  | r148 A 100% | ok |
| Evensong | Quick Shot | additive | T3 |  |  | RA38 r101 A 100%§ | r122 A 100% | ok |
| Evensong | Charged Shot | additive, 65% | T1 |  |  | RA38 r102 A 65%§ | r123 A 65% | ok |
| Exergis | Normal Attack | multiplicative | T1 | r35 M 574→3953 | r49 M 574→3953 | RA38 r124 M 100% | r150 M 100% | ok |
| Felarx | Normal Attack | multiplicative | T1 |  | r50 M 211→1452 | RA38 r125 M 100% | r70 M 100% | ok |
| Felarx | Incarnon Form | multiplicative | T1 |  | r51 M 394→2713 | RA38 r126 M 100% | r71 M 100% | ok |
| Ferrox | Charged Shot | additive | A |  |  |  | r14 A 100% | ok |
| Ferrox | Radial Attack | additive, 350% | T1 |  |  | RA38 r31 A 350% | r14 A 100% | ok |
| Ferrox | Spear Throw | additive | A | r36 A 145→618 | r53 A 145→618 | RA38 r32 A 100% | r15 A 100% | ok for the contact hit (150); the listed 50-damage hit gets nothing (PB23 r52) |
| Fulmin | Semi-Auto Mode | multiplicative | T1 | r37 M 500→3445 | r56 M 500→3445 | RA38 r127 M 100% | r151 M 100% | ok |
| Fulmin Prime | Semi-Auto Mode | multiplicative | S1 |  | r57 M 550→3789 | RA38 r128 M 100%§ | r152 M 100% | ok |
| Gaze (Primary) | Normal Attack | additive | A |  |  |  | r100 A 100% | ok |
| Gaze (Primary) | Area of Effect | additive | S2 |  |  |  | r100 A 100% | ok |
| Glaxion Vandal | Normal Attack | additive | T5 |  |  |  | r153 A 100% | ok |
| Glaxion Vandal | Normal Attack Hitscan AoE | additive | T1 |  |  |  | r153 A 100% | ok |
| Gorgon | Incarnon Form | additive | A |  |  |  | r73 A 94% / 85% | ok |
| Haalvu | Alt-Fire | additive | A |  |  |  | r154 A 100% | ok |
| Harpak | Normal Attack | additive | T4 | r38 A 52→219 | r58 A 52→219 | RA38 r129 A 100% | r155 A 100% | ok |
| Harpak | Harpoon | multiplicative | T1 | r39 M 103→711 | r59 M 103→711 | RA38 r130 M 100% | r156 M 100% | ok |
| Hema | Normal Attack | multiplicative | T1 | r40 M 24→162 | r60 M 24→162 | RA38 r131 M 100% | r157 M 100% | ok |
| Higasa | Auto | additive | A |  |  | RA38 r132 A 100% | r159 A 100% | ok |
| Higasa | Charged Shot | additive | A |  |  | RA38 r133 A 100% |  | ok |
| Ignis | Normal Attack | additive | T5 |  |  |  | r160 A 100% | ok |
| Ignis Wraith | Normal Attack | additive | T5 |  |  |  | r161 A 100% | ok |
| Javlok | Projectile Impact | multiplicative | T1 | r41 M 200→1378 | r61 M 200→1378 | RA38 r35 M 100% | r18 M 100% | ok |
| Javlok | Spear Throw Impact | open | A | r42 A 314→1335 | r62 A 157→667 | RA38 r36 A 100% | r19 A 100% | settles: additive |
| Kohm | Single Pellet | additive | A | Hitscan r2 A 35→147 |  |  |  | ok |
| Komorex | Normal Attack | additive | T5 | r43 A 103→439 | r63 A 115→490; r64 A 115→490; r65 A 211→895 | RA38 r134 A 100% | r162 A 100% | ok |
| Kuva Bramma | Charged Shot | additive | A | r44 A 234→919 | r66 A 234→2090 | RA38 r115 A 100% | r137 A 100% | ok |
| Kuva Bramma | Cluster Bomb Contact | additive, parent base, 187/49 = 382% (computed) | S1 | r45 A 61→462 |  | RA38 r116 A 492%§ | r138 A 382% | ok |
| Kuva Chakkhurr | Normal Attack | additive | T5 | r46 A 776→2834 | r68 A 338→3300 | RA38 r117 A 100% | r139 A 100% | ok |
| Kuva Drakgoon | Uncharged Shot | additive | A | r48 A 42→154 | r45 A 42→177 | RA38 r122 A 100% | r146 A 100% | ok |
| Kuva Drakgoon | Charged Shot | additive, 50% | T1 | r47 A 85→271 | r46 A 85→295 | RA38 r123 A 50% | r147 A 50% | ok |
| Kuva Kohm | Single Pellet | additive | A | Hitscan r3 A 31→117 |  |  |  | ok |
| Kuva Ogris | Rocket Impact | additive | A | r49 A 35→128 | r87 A 35→149 |  | r166 A 100% | ok |
| Kuva Tonkor | Grenade Impact | additive | T5 | r50 A 77→280 | r134 A 77→815 | RA38 r177 A 100% | r208 A 100% | ok |
| Kuva Zarr | Cannon Mode Projectile | additive | A | r51 A 66→255 | r141 A 66→704 | RA38 r184 A 100% | r220 A 100% | ok |
| Kuva Zarr | Cannon Mode Cluster Bomb Contact | additive, 333% | T1 | r52 A 20→133 |  | RA38 r185 A 333% | r221 A 333% | ok |
| Kuva Zarr | Barrage Mode | additive | A | r53 A 68→263 | r143 A 68→290 | RA38 r186 A 100% | r222 A 100% | ok |
| Lanka | Partially Charged Shot | additive | A | r55 A 200→850 | r69 A 200→850 | RA38 r135 A 100% | r163 A 100% | ok |
| Lanka | Charged Shot | additive, 38% | T1 | r54 A 525→1711 | r70 A 525→1711 | RA38 r136 A 38% | r164 A 38% | ok |
| Latron | Incarnon Form | multiplicative | T1 |  |  | RA38 r69 M 100% | r75 M 100% | ok |
| Latron Prime | Normal Attack | additive | T4 |  |  |  | r74 A 94% | ok |
| Latron Prime | Incarnon Form | multiplicative | T1 |  |  | RA38 r69 M 100% | r75 M 100% | ok |
| Lenz | Charged Shot | additive | T5 | r56 A 50→212 | r71 A 50→425 | RA38 r113 A 100% | r124 A 100% | ok |
| Lizzie | Normal Attack | additive | A |  |  |  | r32 A 100% | ok |
| Lizzie | Viral Wave | additive | A |  |  |  | r33 M 100% | **DIFF**: multiplicative |
| Lizzie | Magnetic Wave | additive | A |  |  |  | r33 M 100% | **DIFF**: multiplicative |
| Lizzie | Cold Wave | additive | A |  |  |  | r33 M 100% | **DIFF**: multiplicative |
| Lizzie | Corrosive Wave | additive | A |  |  |  | r33 M 100% | **DIFF**: multiplicative |
| Miter | Uncharged Shot | additive | A | r58 A 119→504 | r72 A 117→504 | RA38 r141 A 100% | r76 A 56%; r169 A 100% | ok |
| Miter | Charged Shot | additive, 40% | T1 | r57 A 609→2005 | r73 A 305→2005 | RA38 r142 A 40% | r77 A 31%; r170 A 40% | ok |
| Miter | Incarnon Form | multiplicative | T1 |  |  | RA38 r70 M 100%§ | r78 M 100% | ok |
| Mk1-Paris | Uncharged Shot | additive | A | r60 A 120→512 | r95 A 120→512 | RA38 r103 A 100% | r129 A 100% | ok |
| Mk1-Paris | Charged Shot | additive, 50% | T1 | r59 A 237→818 | r96 A 237→818 | RA38 r104 A 50% | r132 A 50% | ok |
| Mutalist Cernos | Uncharged Shot | multiplicative | T1 | r62 M 208→1435 | r74 M 208→1435 | RA38 r95 M 100% | r112 M 100% | ok |
| Mutalist Cernos | Charged Shot | additive, 50% | T1 | r61 A 416→1437 | r75 A 416→1437 | RA38 r96 A 50% | r113 A 50% | ok |
| Mutalist Cernos | Toxin Cloud | mixed (multiplicative from the uncharged shot, additive fr… | T1 | r63 M 5→34; r64 A 5→341 | r76 M 5→69; r77 A 5→683 | RA38 r97 M 100%; r98 A 4100% |  | ok |
| Mutalist Quanta | Normal Attack | additive | A | r65 A 29→121 | r78 A 29→121 | RA38 r161 A 100% | r189 A 100% | ok |
| Mutalist Quanta | Infested Orb | additive | A |  | r79 N 10→27 |  |  | **DIFF**: none |
| Nagantaka | Semi-Auto | additive | A | r66 A 184→781 | r80 A 184→781 | RA38 r50 A 100% | r39 A 100% | ok |
| Nagantaka | Burst Shot | additive | A | r67 A 184→781 | r81 A 184→781 | RA38 r51 A 100% | r40 A 100% | ok |
| Nagantaka Prime | Semi-Auto | additive | A |  | r82 A 200→1953 | RA38 r52 A 100% | r41 A 100% | ok |
| Nagantaka Prime | Burst Shot | additive | A |  | r83 A 200→1953 | RA38 r53 A 100% | r42 A 100% | ok |
| Nataruk | Quick Shot | open | A | r68 A 464→1972 | r84 A 464→1972 | RA38 r109 A 100% | r126 A 100% | settles: additive |
| Nataruk | Charged Shot | multiplicative | T1 | r69 M 956→6589 | r85 M 956→6589 | RA38 r111 M 100% | r128 M 100% | ok |
| Nataruk | Perfect Shot | multiplicative | T1 | r69 M 956→6589 | r86 M 956→15806 | RA38 r110 M 100% | r127 M 100% | ok |
| Neutralizer | Normal Attack | additive | A |  |  |  | r34 A 100% | ok |
| Neutralizer | Cryo Grenade | none | A |  |  |  | r35 N 0% | ok |
| Nunchasa | Charged Shot | open | A |  |  |  | r130 A 100% | settles: additive |
| Nunchasa | Alt-Fire | multiplicative | T1 |  |  |  | r131 M 100% | ok |
| Ogris | Rocket Impact | additive | T5 | r70 A 100→425 | r88 A 100→425 |  | r165 A 100% | ok |
| Opticor | Charged Shot | additive, 50%  | S1 | Hitscan r5 A 1078→4582 |  |  | r167 A 100% | DIFF base: wiki page 50 %, reading 100 % |
| Opticor | Charged Shot AoE | additive, 250% | T1 |  |  | RA38 r138 A 250% | r167 A 100% | ok |
| Opticor | Quick Shot | additive | A |  |  |  | r167 A 100% | ok |
| Opticor | Quick Shot AoE | additive, direct target only; 250% if it uses the parent b… | S2 |  |  | RA38 r137 A 250% | r167 A 100% | ok |
| Opticor Vandal | Charged Shot | additive, 50%  | S1 | Hitscan r6 A 419→1780 |  |  | r168 A 100%§ | DIFF base: wiki page 50 %, reading 100 % |
| Opticor Vandal | Charged Shot AoE | additive, 200% | T1 |  |  | RA38 r140 A 100% | r168 A 100%§ | ok |
| Opticor Vandal | Quick Shot | additive | A |  |  |  | r168 A 100%§ | ok |
| Opticor Vandal | Quick Shot AoE | additive, direct target only; 200% if it uses the parent b… | S2 |  |  |  | r168 A 100%§ | ok |
| Panthera | Normal Attack | additive | A | r71 A 117→498 | r90 A 117→498 | RA38 r143 A 100% | r171 A 100% | ok |
| Panthera | Alt-Fire | additive | A | r72 A 127→538 |  |  |  | ok |
| Panthera Prime | Normal Attack | additive | A | r73 A 117→498 | r89 A 117→498 | RA38 r144 A 100% | r172 A 100% | ok |
| Panthera Prime | Alt-Fire | additive | A | r74 A 125→531 |  |  |  | ok |
| Paracyst | Normal Attack | additive | A | r75 A 33→140 | r91 A 33→140 | RA38 r145 A 100% | r173 A 100% | ok |
| Paracyst | Infested Harpoon | multiplicative | T1 | r76 M 15→103 | r92 M 15→103 | RA38 r146 M 100% | r174 M 100% | ok |
| Paris | Uncharged Shot | additive | S1 | r78 A 168→712 | r97 A 168→712 | RA38 r105 A 100% | r133 A 100% | ok |
| Paris | Charged Shot | additive, 50% | T1 | r77 A 330→1138 | r98 A 330→1138 | RA38 r106 A 50% | r134 A 50% | ok |
| Paris | Incarnon Form Charged Shot | multiplicative | T1 |  |  | RA38 r71 M 100%§ | r81 M 100% | ok |
| Paris Prime | Uncharged Shot | additive | A | r80 A 197→837 | r93 A 197→837 | RA38 r107 A 100%§ | r79 A 90% / 66% / 69% / 54%; r135 A 100% | ok |
| Paris Prime | Charged Shot | additive, 50% | T1 | r79 A 377→1300 | r94 A 377→1300 | RA38 r108 A 52%§ | r80 A 47% / 40% / 41% / 35%; r136 A 50% | ok |
| Paris Prime | Incarnon Form Charged Shot | multiplicative | T1 |  |  | RA38 r71 M 100%§ | r81 M 100% | ok |
| Penta | Grenade Impact | additive | T5 | r81 A 75→319 | r101 A 75→319 | RA38 r147 A 100% | r175 A 100% | ok |
| Phantasma | Plasma Bomb Impact | open | A | r82 A 165→701 | r102 A 165→701 | RA38 r153 A 100% | r181 A 100% | settles: additive |
| Phantasma | Cluster Bombs Impact | multiplicative | T1 | r83 M 3→21 | r103 M 3→21 | RA38 r154 M 100%§ | r182 M 100% | ok |
| Phantasma Prime | Plasma Bomb Impact | open | A |  | r104 A 165→701 | RA38 r155 A 100% | r183 A 100% | settles: additive |
| Phantasma Prime | Cluster Bombs Impact | multiplicative | T1 |  | r105 M 3→21 | RA38 r156 M 100% | r184 M 100% | ok |
| Phenmor | Normal Attack | additive | A |  | r106 A 164→697 | RA38 r157 A 100% | r82 A 100% | ok |
| Phenmor | Incarnon Form | additive | A |  | r107 A 129→549 | RA38 r158 A 100% | r83 A 100% | ok |
| Prisma Gorgon | Fully Spooled | additive | A |  |  |  | r72 A 82% / 64% | ok |
| Prisma Gorgon | Incarnon Form | additive | A |  |  |  | r73 A 94% / 85% | ok |
| Prisma Lenz | Charged Shot | additive | T5 |  |  | RA38 r114 A 100% | r125 A 100% | ok |
| Prisma Tetra | Normal Attack | additive | T5 | r84 A 38→161 | r131 A 38→161 | RA38 r172 A 100% | r203 A 100% | ok |
| Proboscis Cernos | Charged Shot | additive | T4 | r85 A 314→1334 | r108 A 314→1334 | RA38 r94 A 100% | r111 A 100% | ok |
| Purgator 1 | Normal Attack | additive | T5 |  |  |  | r185 A 100% | ok |
| Quanta | Cube (direct hit) | additive | A | r86 A 100→425 | r109 A 100→425 | RA38 r159 A 100% | r186 A 100% | ok |
| Quanta Vandal | Cube (direct hit) | additive | A | r87 A 100→425 | r110 A 100→425 | RA38 r160 A 100% | r188 A 100% | ok |
| Quellor | Alt-Fire | multiplicative | T1 | r88 M 1400→9646 | r111 M 1400→21257 | RA38 r162 M 100% | r190 M 100% | ok |
| Rakta Cernos | Uncharged Shot | additive | A | r90 A 239→1014 | r32 A 239→1014 | RA38 r92 A 100% | r109 A 100% | ok |
| Rakta Cernos | Charged Shot | additive, 50% | T1 | r89 A 477→1647 | r33 A 477→1647 | RA38 r93 A 50% | r110 A 50% | ok |
| Scourge | Projectile Impact | multiplicative | S1 | r91 M 70→482 | r114 M 70→482 | RA38 r37 M 100% | r20 M 100% | ok |
| Scourge | Spear Throw Impact | multiplicative | T1 | r92 A 291→1235 | r115 A 145→618 | RA38 r38 A 100% | r21 A 100% | **DIFF**: additive |
| Scourge Prime | Projectile Impact | multiplicative | S1 | r93 M 80→551 | r112 M 80→551 | RA38 r39 M 100% | r22 M 100% | ok |
| Scourge Prime | Spear Throw | multiplicative | T1 | r94 A 581→2160 | r113 A 194→823 | RA38 r40 A 100% | r23 A 100% | **DIFF**: additive |
| Secura Penta | Grenade Impact | additive | T5 | r95 A 75→319 | r100 A 75→319 | RA38 r149 A 100% | r177 A 100% | ok |
| Shedu | Normal Attack | multiplicative | T1 | r96 M 89→611 | r116 M 89→611 | RA38 r163 M 100% | r191 M 100% | ok |
| Simulor | Orb Launch | additive | T5 |  |  |  | r192 N 0% | **DIFF**: none |
| Soma | Incarnon Form | additive | A |  |  | RA38 r73 A 60% / 64% | r85 A 60% / 64% / 43% / 45% | ok |
| Soma Prime | Fully Spooled | additive | A |  |  |  | r84 A 50% / 55% / 33% / 35% | ok |
| Soma Prime | Incarnon Form | additive | A |  |  | RA38 r73 A 60% / 64% | r85 A 60% / 64% / 43% / 45% | ok |
| Sporelacer (Primary) | Normal Attack | multiplicative | T1 | r97 M 127→875 | r119 M 127→875 | RA38 r81 M 100% | r101 M 100% | ok |
| Sporothrix | Normal Attack | additive | T5 | r98 A 412→1749 | r120 A 412→1749; r121 A 412→2624 | RA38 r164 A 100% | r194 A 100% | ok |
| Stahlta | Auto | multiplicative | T1 | r99 M 59→409 | r122 M 59→409 | RA38 r166 M 100% | r196 M 100% | ok |
| Stahlta | Alt-Fire | multiplicative | T1 | r100 M 675→4651 | r123 M 675→13956 | RA38 r167 M 100% | r197 M 100% | ok |
| Steflos | Normal Attack | multiplicative | T1 |  | r124 M 390→2687 | RA38 r168 M 100% | r198 M 100% | ok |
| Strun | Incarnon Form | additive | A |  |  | RA38 r74 A 98%§ | r87 A 98% | ok |
| Strun Prime | Normal Attack | additive | A |  |  |  | r86 A 96% | ok |
| Strun Prime | Incarnon Form | additive | A |  |  | RA38 r74 A 98%§ | r87 A 98% | ok |
| Supra | Fully Spooled | additive | T5 | r101 A 41→175 | r126 A 41→175 | RA38 r169 A 100%§ | r200 A 100% | ok |
| Supra Vandal | Fully Spooled | additive | T5 | r102 A 41→175 | r125 A 41→175 | RA38 r170 A 100% | r201 A 100% | ok |
| Sybaris | Incarnon Form | additive | A |  |  |  | r89 A 88% / 79% | ok |
| Sybaris Prime | Normal Attack | additive | A |  |  |  | r88 A 85% / 75% | ok |
| Sybaris Prime | Incarnon Form | additive | A |  |  |  | r89 A 88% / 79% | ok |
| Synoid Simulor | Orb Launch | additive | T5 |  |  |  | r193 N 0% | **DIFF**: none |
| Telos Boltor | Normal Attack | additive | A | r103 A 30→127 | r25 A 30→127 | RA38 r64 A 100% | r52 A 100%; r57 A 88% / 94% / 79% | ok |
| Telos Boltor | Incarnon Form | additive | A |  |  |  | r58 A 83% / 91% / 71% | ok |
| Tenet Arca Plasmor | Normal Attack | multiplicative | T1 | r104 M 541→3728 | r11 M 541→7458 | RA38 r46 M 100% | r30 M 100% | ok |
| Tenet Envoy | Grenade Impact | multiplicative | T1 | r105 M 119→818 | r127 M 119→818 | RA38 r175 M 100% | r149 M 100% | ok |
| Tenet Ferrox | Charged Shot | additive | A |  |  |  | r16 A 100% | ok |
| Tenet Ferrox | Radial Attack | additive, 333% | T1 |  |  | RA38 r33 A 333% | r16 A 100% | ok |
| Tenet Ferrox | Spear Throw | additive | A |  | r55 A 343→1459 | RA38 r34 A 100% | r17 A 100% | ok for the contact hit (200); the listed 50-damage hit gets nothing (PB23 r54) |
| Tenet Quanta | Cube (direct hit) | additive | A |  |  |  | r187 A 100% | ok |
| Tenet Tetra | Normal Attack | additive | T3 | r106 A 71→266 | r128 A 71→301 | RA38 r173 A 100% | r204 A 100% | ok |
| Tenet Tetra | Grenade Impact | additive | T3 | r107 A 245→920 | r129 A 245→1042 | RA38 r174 A 100% | r205 A 100% | ok |
| Tenora | Charged Attack | additive | A | Hitscan r7 A 251→1068 |  |  |  | ok |
| Tenora Prime | Charged Attack | additive | A | Hitscan r8 A 293→1246 |  |  |  | ok |
| Tetra | Normal Attack | additive | T5 | r108 A 32→136 | r130 A 32→136 | RA38 r171 A 100% | r202 A 100% | ok |
| Tombfinger (Primary) | Normal Attack | multiplicative | T1 | r109 M 36→250 | r132 M 36→250; r133 M 38→259 | RA38 r80 M 100% | r102 M 100% | ok |
| Tonkor | Grenade Impact | additive | T5 | r111 A 75→319 | r135 A 75→319 | RA38 r176 A 100%§ | r207 A 100% | ok |
| Torid | Grenade Impact | multiplicative | T1 | r112 M 100→689 | r136 M 100→689 | RA38 r178 M 100% | r209 M 100% | ok |
| Torid | Poison Cloud | multiplicative | T1 | r113 M 40→276 | r137 M 40→551 |  |  | ok |
| Torid | Incarnon Form | additive | A |  |  | RA38 r72 A 63% / 50% | r90 A 63% / 50% | ok |
| Trumna | Auto | additive | A |  |  |  | r210 A 100% | ok |
| Trumna | Auto AoE | additive, 164% | T1 |  |  | RA38 r179 A 164% | r210 A 100% | ok |
| Trumna | Grenade Impact | multiplicative | T1 | r114 M 500→3445 |  | RA38 r180 M 100% | r211 M 100% | ok |
| Trumna Prime | Auto | additive | A |  |  |  | r212 A 100% | ok |
| Trumna Prime | Auto AoE | additive, direct target only; 170% if it uses the parent b… | S2 |  |  |  | r212 A 100% | ok |
| Trumna Prime | Grenade Impact | multiplicative | S1 |  |  |  | r213 M 100% | ok |
| Vadarya Prime | Primary Fire Lightning Strikes | none | T1 |  |  |  | r214 N 0% | ok |
| Vectis | Incarnon Form | additive | A |  |  |  | r92 A 60% / 43%§ | ok |
| Vectis Prime | Normal Attack | additive | A |  |  |  | r91 A 78% / 64% | ok |
| Vectis Prime | Incarnon Form | additive | A |  |  |  | r92 A 60% / 43%§ | ok |
| Vondar | Primary | additive | A |  |  |  | r215 A 100%§ | ok |
| Vondar | Alternate Fire | none | S1 |  |  |  | r216 A 100%§ | **DIFF**: additive |
| Zarr | Cannon Mode Projectile | additive | A | r115 A 25→106 | r138 A 25→106 | RA38 r181 A 100% | r217 A 100% | ok |
| Zarr | Cannon Mode Cluster Bomb Contact | additive, 167% | T1 | r116 A 15→80 |  | RA38 r182 A 167%§ | r218 A 167% | ok |
| Zarr | Barrage Mode | additive | A | r117 A 84→356 | r140 A 84→356 | RA38 r183 A 100% | r219 A 100% | ok |
| Zenith | Alt-fire Disk Bonk | multiplicative | T1 |  |  | RA38 r187 M 100% | r223 M 100% | ok |
| Zhuge | Normal Attack | additive | T5 | r118 A 105→445 | r144 A 105→445 | RA38 r54 A 100% | r43 A 100% | ok |
| Zhuge Prime | Arrow Impact | additive | T1 | r119 A 55→232 | r145 A 55→232 | RA38 r55 A 100% | r44 A 100% | ok |
| Acrid | Normal Attack | additive | T1 | r2 A 35→196 | r2 A 43→241 | RA38 r189 A 100% | r225 A 100% | ok |
| Aegrit | Direct Hit | multiplicative | T1 |  | r3 M 10→106 | RA38 r190 M 100% | r226 M 100% | ok |
| Akarius | Rocket Impact | multiplicative | T3 | r3 M 68→740 | r4 M 68→740 | RA38 r191 M 100% | r227 M 100% | ok |
| Akarius Prime | Rocket Impact | multiplicative | T1 |  |  | RA38 r192 M 100% | r228 M 100% | ok |
| Akbolto | Normal Attack | additive | T3 | r4 A 40→224 | r7 A 64→358 | RA38 r193 A 100%§ | r229 A 100% | ok |
| Akbolto Prime | Normal Attack | additive | T3 | r5 A 35→193 | r6 A 47→266 | RA38 r195 A 100% | r231 A 100% | ok |
| Aksondol | Normal Attack | additive | A |  |  |  | r233 A 100% | ok |
| Angstrum | Single Rocket Impact | additive | T2 | r38 A 200→1120 | r8 A 200→1120 | RA38 r197 A 100% | r234 A 100% | ok |
| Angstrum | Incarnon Form | multiplicative | T1 |  |  | RA38 r200 M 100%§ | r237 M 100% | ok |
| Atomos | Normal Attack | additive | A |  |  |  | r238 A 55% / 35% | ok |
| Atomos | Incarnon Form | additive, 100% or 81% | T1 |  |  | RA38 r201 A 81%§ | r239 A 81% / 65% | ok |
| Azima | Alt-Fire Turret Bullets | none | T1 |  |  | RA38 r199 N 0% | r280 N 0% | ok |
| Balefire Charger | Uncharged Shot | none | T1 |  | r10 N 500→1653 | RA38 r214 N 0% | r281 N 0% | ok |
| Balefire Charger | Charged Shot | none | T1 |  | r11 N 1000→3200 | RA38 r214 N 0% | r281 N 0% | ok |
| Balefire Charger | Alt Fire Shot | none | T5 |  |  | RA38 r214 N 0% | r281 N 0% | ok |
| Ballistica | Burst Shot | additive | T2 | r6 A 27→149 | r13 A 27→149 | RA38 r215 A 100% | r287 A 100% | ok |
| Ballistica | Charged Shot | additive, 25% | T1 | r7 A 109→416 | r12 A 109→416 | RA38 r216 A 25% | r288 A 25% | ok |
| Ballistica | Incarnon Form | additive | A |  |  |  | r242 M 100%; r245 M 100% | **DIFF**: multiplicative |
| Ballistica Prime | Normal Shot | additive | T2 | r8 A 46→255 | r14 A 44→260 | RA38 r219 A 100% | r240 A 93%; r291 A 100% | ok |
| Ballistica Prime | Charged Shot | additive, 50% | T1 | r9 A 166→742 | r15 A 83→742 | RA38 r220 A 50% | r241 A 49%; r292 A 50% | ok |
| Ballistica Prime | Incarnon Form | multiplicative | T1 |  |  |  | r242 M 100% | ok |
| Bolto | Normal Attack | additive | T3 | r10 A 40→224 | r18 A 64→358 | RA38 r196 A 100% | r232 A 100% | ok |
| Bronco | Incarnon Form | additive | A |  |  | RA38 r202 A 53%§ | r247 A 53% / 68% / 40% | ok |
| Bronco Prime | Normal Attack | additive | A |  |  |  | r246 A 63% / 76% / 49% | ok |
| Bronco Prime | Incarnon Form | additive, 100% or 53% | T1 |  |  | RA38 r202 A 53%§ | r247 A 53% / 68% / 40% | ok |
| Cantare | Normal Attack | additive | T5 |  |  | RA38 r221 A 100%; r222 A 100% | r293 A 100% | ok |
| Catabolyst | Primary | additive | A |  |  |  | r305 A 100% | ok |
| Catabolyst | Partial Reload Impact | multiplicative | T1 | r11 M 11→120 | r22 M 11→120 | RA38 r231 M 100% | r306 M 100% | ok |
| Catabolyst | Reload From Empty Impact | multiplicative | T1 | r11 M 11→120 | r23 M 11→120 | RA38 r231 M 100% | r306 M 100% | ok |
| Catchmoon (Secondary) | Normal Attack | multiplicative | T1 | r12 M 414→4504 | r24 M 414→4504 | RA38 r233 M 100% | r309 M 100% | ok |
| Cestra | Normal Attack | additive, 100% or 72.2% | T1 | r14 A 26→146 | r25 A 26→146 | RA38 r237 A 100% | r248 A 72%; r313 A 100% | ok |
| Cestra | Incarnon Form | additive, 100% or 83.3% | T1 |  |  |  | r249 A 83% | ok |
| Coda Catabolyst | Primary | additive | A |  |  |  | r307 A 100% | ok |
| Coda Catabolyst | Partial Reload Impact | multiplicative | A |  |  |  | r308 M 100% | ok |
| Coda Catabolyst | Reload From Empty Impact | multiplicative | A |  |  |  | r308 M 100% | ok |
| Coda Pox | Spore Impact | additive | A |  |  |  | r347 A 100% | ok |
| Coda Tysis | Normal Attack | additive | A |  |  |  | r361 A 100% | ok |
| Corecracker | Normal Attack | additive | T1 |  |  |  | r282 A 100% | ok |
| Corecracker | Alt-Fire | multiplicative | T1 |  |  |  | r283 M 100% | ok |
| Cyanex | Projectile Impact | multiplicative | T1 | r15 M 50→544 | r26 M 50→544 | RA38 r240 M 100% | r316 M 100% | ok |
| Cyanex | Burst Mode | multiplicative | T1 | r16 M 87→942 | r27 M 87→942 | RA38 r241 M 100% | r317 M 100% | ok |
| Despair | Normal Attack | additive | T2 | r17 A 60→335 | r28 A 60→335 | RA38 r223 A 100% | r250 A 54% / 49%; r294 A 100% | ok |
| Despair | Incarnon Form | additive, 100% or 50% | T1 |  |  | RA38 r204 A 54% / 35%§ | r251 A 55% / 50% | DIFF ratio: "100 % or 50 %" / 55 % or 50 % |
| Detron | Normal Attack | additive | T2 | r18 A 20→112 | r31 A 20→112 | RA38 r242 A 100%§ | r318 A 100% | ok |
| Dual Cestra | Normal Attack | additive | T3 | r19 A 26→146 | r33 A 26→146 | RA38 r238 A 100% | r314 A 100% | ok |
| Dual Toxocyst | Normal Attack | additive | A |  |  |  | r252 A 60% / 56% | ok |
| Dual Toxocyst | Incarnon Form | additive, 100% or 56% | T1 |  |  | RA38 r203 A 60% / 56%§ | r253 A 60% / 56% | ok |
| EFV-8 Mars | Alt-Fire | additive | A |  |  |  | r323 A 100% | ok |
| Embolist | Normal Attack | additive | T4 |  |  |  | r324 A 100% | ok |
| Embolist | Vile Discharge projectile (mod) | multiplicative | T4 |  |  | RA38 r247 M 100% | r325 M 100% | ok |
| Epitaph | Charged Shot | multiplicative | T1 | r20 M 628→6834 | r35 M 314→17783 | RA38 r249 M 100% | r327 M 100% | ok |
| Epitaph | Uncharged Direct Hit | multiplicative | T1 | r21 M 118→1282 | r36 M 108→1227 | RA38 r248 M 100% | r326 M 100% | ok |
| Epitaph Prime | Charged Shot | multiplicative | S1 |  |  | RA38 r251 M 100% | r329 M 100% | ok |
| Epitaph Prime | Uncharged Direct Hit | multiplicative | S1 |  |  | RA38 r250 M 100% | r328 M 100% | ok |
| Euphona Prime | Slug | additive | T2 | r22 A 330→1848 | r37 A 330→1848 | RA38 r252 A 100% | r330 A 100% | ok |
| Furis | Normal Attack | additive | A |  |  |  | r254 A 42% / 26% | ok |
| Furis | Incarnon Form | additive, 100% or 78% | T1 |  |  | RA38 r205 A 78% | r255 A 78% / 63% | ok |
| Fusilai | Full Auto Mode | additive | T3 | r23 A 89→499 | r38 A 89→499 | RA38 r224 A 100% | r295 A 100% | ok |
| Fusilai | Semi-Auto Mode | additive | T3 | r24 A 89→499 | r39 A 89→499 | RA38 r224 A 100% | r295 A 100% | ok |
| Gammacor | Incarnon Form | additive | A |  |  |  | r257 M 100% | **DIFF**: multiplicative |
| Glory | Normal Attack | none | T5 |  |  | RA38 r253 N 0% | r284 N 0% | ok |
| Glory | Alternate Fire | none | T5 |  |  | RA38 r253 N 0% | r284 N 0% | ok |
| Grimoire | Normal Attack | additive | S1 |  |  |  | r331 A 100% | ok |
| Grimoire | Active Attack | none | S1 |  |  |  | r332 N 0% | ok |
| Hikou | Normal Attack | additive | T3 | r25 A 30→166 | r41 A 30→166 | RA38 r225 A 100% | r296 A 100% | ok |
| Hikou Prime | Normal Attack | additive | T3 | r26 A 39→217 | r40 A 39→217 | RA38 r226 A 100% | r297 A 100% | ok |
| Hystrix | Poison Quill | additive | T3 | r27 A 37→205 | r46 A 37→205 | RA38 r257 A 100% | r336 A 100% | ok |
| Hystrix | Fire Quill | additive | T3 | r29 A 41→227 | r48 A 41→227 | RA38 r254 A 100% | r333 A 100% | ok |
| Hystrix | Electric Quill | additive | T3 | r29 A 41→227 | r49 A 41→227 | RA38 r256 A 100% | r335 A 100% | ok |
| Hystrix | Ice Quill | additive | T3 | r28 A 37→205 | r47 A 37→205 | RA38 r255 A 100% | r334 A 100% | ok |
| Hystrix Prime | Poison Quill | additive | T3 |  | r42 A 47→262 | RA38 r261 A 100% | r340 A 100% | ok |
| Hystrix Prime | Fire Quill | additive | T3 |  | r44 A 47→262 | RA38 r258 A 100% | r337 A 100% | ok |
| Hystrix Prime | Electric Quill | additive | T3 |  | r45 A 47→262 | RA38 r260 A 100% | r339 A 100% | ok |
| Hystrix Prime | Ice Quill | additive | T3 |  | r43 A 47→262 | RA38 r259 A 100% | r338 A 100% | ok |
| Kohmak | Single Pellet | additive | A | Hitscan r4 A 35→147 |  |  |  | ok |
| Kompressa | Normal Attack | additive | T3 | r30 A 4→24 | r50 A 1→6 | RA38 r262 A 100% | r341 A 100% | ok |
| Kompressa Prime | Normal Attack | additive | A |  |  |  | r342 A 100% | ok |
| Kulstar | Rocket Impact | additive | T2 | r31 A 200→1120 | r51 A 200→1120 | RA38 r264 A 100% | r343 A 100% | ok |
| Kulstar | Cluster Bombs | additive, 257% | T1 | r32 A 75→720 |  | RA38 r265 A 267%§ | r344 A 267%§ | DIFF ratio: 257 % / 267 % |
| Kunai | Normal Attack | additive | T1 | r33 A 47→266 | r53 A 47→266 | RA38 r228 A 100% | r258 A 40% / 37%; r299 A 100% | ok |
| Kunai | Incarnon Form | multiplicative | T1 |  |  | RA38 r206 M 100% | r259 M 100% | ok |
| Kuva Seer | Projectile Impact | multiplicative | T1 | r58 M 170→1847 | r61 M 170→1847 | RA38 r274 M 100% | r350 M 100% | ok |
| Laetum | Normal Attack | additive | T1 |  | r55 A 185→2283 | RA38 r266 A 100% | r260 A 100% | ok |
| Laetum | Incarnon Form | additive | T1 |  | r56 A 100→1234 | RA38 r267 A 100% | r261 A 100% | ok |
| Lato | Incarnon Form | additive | A |  |  | RA38 r207 A 87% | r263 A 98% / 68% / 75%; r265 A 78% / 55% / 86% / 64% | ok |
| Lato Prime | Normal Attack | additive | A |  |  |  | r262 A 97% / 63% / 70% | ok |
| Lato Prime | Incarnon Form | additive | A |  |  |  | r263 A 98% / 68% / 75% | ok |
| Lato Vandal | Normal Attack | additive | A |  |  |  | r264 A 68% / 43% / 79% / 52% | ok |
| Lato Vandal | Incarnon Form | additive, 100% or 87% | T1 |  |  | RA38 r207 A 87% | r265 A 78% / 55% / 86% / 64% | ok |
| Lex | Incarnon Form | additive | A |  |  | RA38 r208 A 98%§ | r267 A 98% / 92% | ok |
| Lex Prime | Normal Attack | additive | A |  |  |  | r266 A 90% / 64% | ok |
| Lex Prime | Incarnon Form | additive, 100% or 98% | T1 |  |  | RA38 r208 A 98%§ | r267 A 98% / 92% | ok |
| Mara Detron | Normal Attack | additive | T1 | r34 A 20→112 | r32 A 20→112 | RA38 r243 A 100% | r319 A 100% | ok |
| Mk1-Kunai | Normal Attack | additive | T2 | r35 A 41→231 | r54 A 41→231 | RA38 r227 A 100% | r298 A 100% | ok |
| Noctua | Normal Attack | additive, 80% | T1 |  |  |  | r285 A N/A | ok |
| Noctua | Active Attack | additive, 91% | T1 |  |  |  | r286 A N/A | ok |
| Onos | Normal Attack | multiplicative | S1 |  |  | RA38 r268 M 100% | r268 M 100% | ok |
| Onos | Incarnon Form Held Damage | open | A |  |  |  | r269 A 100% | settles: additive |
| Onos | Incarnon Form Charge Attack | additive | A |  |  |  | r270 A 100% | ok |
| Pox | Spore Impact | additive | T2 | r36 A 50→280 | r58 A 50→280 | RA38 r271 A 100% | r346 A 100% | ok |
| Pox | Poison Cloud | additive, 250% | T1 | r37 A 20→184 | r59 A 20→184 | RA38 r272 A 250% |  | ok |
| Prisma Angstrum | Single Rocket Impact | additive | T2 | r39 A 200→1120 | r9 A 200→1120 | RA38 r198 A 100% | r235 A 100%; r236 A 80% / 67% / 73% | ok |
| Prisma Angstrum | Incarnon Form | multiplicative | T1 |  |  | RA38 r200 M 100%§ | r237 M 100% | ok |
| Prisma Twin Gremlins | Normal Attack | additive | T3 | r40 A 32→177 | r77 A 32→177 | RA38 r283 A 100% | r359 A 100% | ok |
| Rakta Ballistica | Burst Shot | additive | T2 | r42 A 80→446 | r16 A 80→446 | RA38 r217 A 100% | r243 A 88%; r289 A 100% | ok |
| Rakta Ballistica | Charged Shot | additive, 25% | T1 | r41 A 305→1158 | r17 A 305→1158 | RA38 r218 A 25% | r244 A 24%; r290 A 25% | ok |
| Rakta Ballistica | Incarnon Form | additive | A |  |  |  | r245 M 100% | **DIFF**: multiplicative |
| Riot-848 | Normal Attack | additive | A |  |  |  | r348 A 100% | ok |
| Scyotid | Auto | additive | A |  |  |  | r300 A 100% | ok |
| Scyotid | Semi | none | T1 |  |  |  | r301 A 100% | **DIFF** with our table only: WF r301 is the listed 40-damage hit; the wiki's 320 hit is WF r302, N 0%, the same as the wiki |
| Secura Dual Cestra | Normal Attack | additive | T3 | r43 A 28→157 | r34 A 28→157 | RA38 r239 A 100% | r315 A 100% | ok |
| Seer | Normal Attack | multiplicative | T1 | r44 M 103→1116 | r60 M 103→1116 | RA38 r273 M 100% | r349 M 100% | ok |
| Sepulcrum | Primary-Fire | multiplicative | T1 | r45 M 51→555 | r62 M 51→1223 | RA38 r275 M 100% | r351 M 100% | ok |
| Sepulcrum | Lock-On Mode | multiplicative | T1 | r46 M 306→3330 | r63 M 102→3330 | RA38 r276 M 100% | r352 M 100% | ok |
| Sicarus | Incarnon Form | additive | A |  |  |  | r272 A 60% | ok |
| Sicarus Prime | Normal Attack | additive | A |  |  |  | r271 A 56% | ok |
| Sicarus Prime | Incarnon Form | additive | A |  |  |  | r272 A 60% | ok |
| Sonicor | Projectile Impact | none | T1 | r47 N 145→464 | r64 N 150→440 | RA38 r277 N 0% | r353 N 0% | ok |
| Spira | Normal Attack | additive | T3 | r48 A 94→524 | r65 A 94→524 | RA38 r229 A 100% | r303 A 100% | ok |
| Spira Prime | Normal Attack | additive | T3 | r49 A 66→367 | r66 A 66→367 | RA38 r230 A 100% | r304 A 100% | ok |
| Sporelacer (Secondary) | Normal Attack | additive, 63% | T1 | r65 A 261→972 | r67 A 261→2917 | RA38 r235 A 63% | r311 A 63% | ok |
| Sporelacer (Secondary) | Bomblet Impact | additive, 633% | T1 | r66 A 9→166 |  | RA38 r236 A 633%§ | r312 A 633%§ | ok |
| Staticor | Uncharged Projectile | additive | T2 |  | r69 A 22→142 | RA38 r279 A 100% | r355 A 100% | ok |
| Staticor | Fully Charged Projectile | additive | T2 | r50 A 88→493 | r70 A 44→493 | RA38 r280 A 100% | r356 A 100% | ok |
| Stug | Blob Embed | none | T1 | r51 N 4→13 | r71 N 4→13 | RA38 r281 N 0% | r273 N 0%; r357 N 0% | ok |
| Stug | Incarnon Form Blob Embed | none | T1 |  |  |  | r274 N 0% | ok |
| Synoid Gammacor | Normal Attack | additive | A |  |  |  | r256 A 67% / 77% / 43% | ok |
| Synoid Gammacor | Incarnon Form | additive | A |  |  |  | r257 M 100% | **DIFF**: multiplicative |
| Telos Akbolto | Normal Attack | additive | T3 | r52 A 47→263 | r5 A 70→392 | RA38 r194 A 100% | r230 A 100% | ok |
| Tenet Detron | Normal Attack | additive | T1 | r59 A 22→110 | r29 A 22→124 | RA38 r244 A 100% | r320 A 100%* | ok |
| Tenet Detron | Burst Shot | additive | T1 | r60 A 22→110 | r30 A 22→124 | RA38 r244 A 100% | r320 A 100%* | ok |
| Tenet Diplos | Normal Attack | additive | T2 | r61 A 38→193 | r73 A 35→213 | RA38 r245 A 100% | r321 A 100% | ok |
| Tenet Diplos | Lock-on Mode | multiplicative | T1 | r62 M 38→413 | r74 M 35→413 | RA38 r246 M 100% | r322 M 100% | ok |
| Tenet Plinx | Alt-Fire | multiplicative | T1 |  | r57 M 118→12806 | RA38 r270 M 100% | r345 M 100% | ok |
| Tenet Spirex | Slug Impact | multiplicative | T1 | r63 M 171→1860 | r75 M 171→1860 | RA38 r278 M 100% | r354 M 100% | ok |
| Tombfinger (Secondary) | Normal Attack | multiplicative | T1 | r64 M 74→804 | r76 M 54→592 | RA38 r234 M 100% | r310 M 100% | ok |
| Twin Gremlins | Normal Attack | additive | T3 | r53 A 38→210 | r78 A 38→210 | RA38 r282 A 100% | r358 A 100% | ok |
| Twin Kohmak | Single Pellet | additive | A | Hitscan r9 A 35→147 |  |  |  | ok |
| Tysis | Normal Attack | additive | T1 | r54 A 57→317 | r79 A 57→317 | RA38 r284 A 100% | r360 A 100% | ok |
| Tysis | Corrosive DoT | none | A | r55 N 27→86 |  |  |  | ok |
| Vasto | Incarnon Form | additive | A |  |  | RA38 r209 A 74%§ | r275 A 31% / 22%; r277 A 74% / 52% | ok |
| Vasto Prime | Normal Attack | additive | A |  |  |  | r276 A 82% / 63% | ok |
| Vasto Prime | Incarnon Form | additive, 100% or 74% | T1 |  |  | RA38 r209 A 74%§ | r277 A 74% / 52% | ok |
| Zakti | Dart Impact | multiplicative | T1 | r56 M 30→326 | r81 M 30→326 | RA38 r286 M 100% | r362 M 100% | ok |
| Zakti Prime | Normal Attack | multiplicative | T1 | r57 M 30→326 | r80 M 30→326 | RA38 r287 M 100% | r363 M 100% | ok |
| Zylok | Incarnon Form | additive | A |  |  | RA38 r212 A 84% | r279 A 94% / 85% | ok |
| Zylok | Incarnon Form Radial Attack | additive, 90% | T1 |  |  | RA38 r212 A 84%; r213 A 59% |  | DIFF ratio: 90 % / 59 to 68 % |
| Zylok Prime | Normal Attack | additive | A |  |  |  | r278 A 88% / 70% | ok |
| Zylok Prime | Incarnon Form | additive, 100% or 94% | T1 |  |  |  | r279 A 94% / 85% | ok |
| Zymos | Normal Attack | additive | T2 | r67 A 23→129 | r82 A 23→129 | RA38 r288 A 100% | r364 A 100% | ok |
| Zymos | Homing Spore Contact | multiplicative | T1 | r68 M 26→279 | r83 M 26→279 | RA38 r289 M 100% | r365 M 100% | ok |
| Arbucep (Atmosphere) | 1st Attack | multiplicative | T1 |  |  | RA38 r6 M 100%§ | r445 M 100% | ok |
| Arbucep (Atmosphere) | 2nd Attack | multiplicative | T1 |  |  | RA38 r6 M 100%§ | r445 M 100% | ok |
| Arbucep (Atmosphere) | 3rd Attack | multiplicative | T1 |  |  | RA38 r6 M 100%§ | r445 M 100% | ok |
| Arbucep (Atmosphere) | 4th Attack | multiplicative | T1 |  |  | RA38 r6 M 100%§ | r445 M 100% | ok |
| Arbucep (Atmosphere) | 5th Attack | multiplicative | T1 |  |  | RA38 r6 M 100%§ | r445 M 100% | ok |
| Arbucep (Atmosphere) | 6th Attack | multiplicative | T1 |  |  | RA38 r6 M 100%§ | r445 M 100% | ok |
| Cortege (Atmosphere) | Held | additive | A |  |  |  | r447 A 100% | ok |
| Cortege (Atmosphere) | Grenade Impact | multiplicative | A |  |  |  | r448 A 100% | **DIFF**: additive |
| Corvas | Uncharged Shot | additive | A |  |  |  | r451 M 100% | **DIFF**: multiplicative |
| Corvas | Charged Shot | additive | A |  |  |  | r452 M 100% | **DIFF**: multiplicative |
| Corvas (Atmosphere) | Uncharged Shot | additive | T1 |  |  |  | r449 A 100% | ok |
| Corvas (Atmosphere) | Charged Shot | additive | T1 |  |  |  | r450 A 100% | ok |
| Corvas Prime (Atmosphere) | Uncharged Shot | multiplicative | T1 |  |  | RA38 r10 M 100% | r453 M 100% | ok |
| Corvas Prime (Atmosphere) | Charged Shot | multiplicative | T1 |  |  | RA38 r11 M 100%§ | r454 M 100% | ok |
| Fluctus (Atmosphere) | Normal Attack | additive | T1 |  |  | RA38 r12 A 100%§ | r455 A 100% | ok |
| Grattler (Atmosphere) | Projectile Impact | multiplicative | T1 |  |  | RA38 r13 M 100%§ | r456 M 100% | ok |
| Kuva Ayanga (Atmosphere) | Grenade Impact | multiplicative | T1 |  |  |  | r458 M 100% | ok |
| Kuva Grattler (Atmosphere) | Projectile Impact | multiplicative | A |  |  |  | r457 M 100% | ok |
| Larkspur (Atmosphere) | Normal Attack | additive | A |  |  |  | r459 A 100% | ok |
| Larkspur (Atmosphere) | Alt-Fire Projectile Impact | multiplicative | A |  |  |  | r460 M 100% | ok |
| Larkspur Prime (Atmosphere) | Normal Attack | additive | A |  |  |  | r461 A 100% | ok |
| Larkspur Prime (Atmosphere) | Alt-Fire Projectile Impact | multiplicative | T1 |  |  | RA38 r16 M 100%§ | r462 M 100% | ok |
| Mandonel (Atmosphere) | Horizontal Spread | multiplicative | T1 |  |  | RA38 r17 M 100%§ | r463 M 100% | ok |
| Mausolon (Atmosphere) | Auto | additive | A |  |  |  | r464 A 100% | DIFF with the checklist word |
| Mausolon (Atmosphere) | Auto Radial Attack | additive, 250% | T1 |  |  | RA38 r20 A 250%§ | r464 A 100% | DIFF with the checklist word |
| Mausolon (Atmosphere) | Charged Shot Laser | additive | A |  |  |  | r465 A 100% | DIFF with the checklist word |
| Mausolon (Atmosphere) | Charged Shot Explosion | additive, 33% | T1 |  |  | RA38 r21 A 33% | r465 A 100% | DIFF with the checklist word |
| Morgha (Atmosphere) | Auto-Burst | additive | A |  |  |  | r466 A 100% | ok |
| Morgha (Atmosphere) | Charged Shot | additive | A |  |  |  | r467 A 100% | ok |
| Velocitus (Atmosphere) | Uncharged Shot | multiplicative | T1 |  |  | RA38 r22 M 100% | r468 M 100% | ok |
| Velocitus (Atmosphere) | Charged Shot | multiplicative | T1 |  |  | RA38 r23 M 100% | r469 M 100% | ok |

## 5. Where the wiki was weak

### 5.1 Primaries marked additive on a tick alone (24 projectile hits, T5)

- **Reading, adds at 100 % (18):** Astilla, Astilla Prime, Attica, Carmine Penta, Komorex, Kuva Chakkhurr, Kuva Tonkor, Lenz, Ogris, Penta, Prisma Tetra, Secura Penta, Sporothrix, Supra, Supra Vandal, Tetra, Tonkor, Zhuge.
- **Verdict only, adds at 100 % (4):** Acceltra Prime (RA38 r26, WF r7), Coda Sporothrix (RA38 r165, WF r195), Prisma Lenz (RA38 r114, WF r125), Purgator 1 (WF r185).
- **Contradicted (2):** Simulor, Synoid Simulor (4.2, 3 and 4).
- Cantare, the one secondary of this kind: verdict adds (RA38 r221, r222; WF r293).
- Verification: confirmed (2026-12-28): the 24 rows rebuilt from our table and read.

**Whole-weapon ticks** (additive projectile hits we marked "assumed"; three of them, Kuva Ogris, Vondar and Scyotid primary fire, rest on the page default G4, not on a tick): of the 65 on primaries, 40 have a reading, 14 a verdict, 6 a second-hand verdict (Vectis, Vectis Prime, Gorgon, Prisma Gorgon, Tenet Quanta, Vondar primary fire), 5 nothing. Boltor (3), Phenmor (both forms), Nagantaka (4), Panthera (2), the uncharged bow shots, Zarr (4), Dera (2) and the Ferrox throws all have readings. Exceptions to "adds": Mutalist Quanta's orb and Lizzie's waves. The 12 on secondaries have verdicts only; four of them multiply (Ballistica and Gammacor pairs).
- Verification: corrected (2026-12-28): 65 = 40 + 20 + 5 and 12 rebuilt. Three verdicts moved to second-hand: Tenet Quanta's cube ("not tested as I do not own it", changelog r16) and both Gorgon forms ("Not Owned").

So the wiki editor's bulk edit of 2026-12-22 was right for this group nearly everywhere.
- Verification: confirmed (2026-12-28): for this group, as far as readings and verdicts go.

### 5.2 The eight "open" projectile attacks: all add, 100 %

| Attack | Reading | Verdicts |
|---|---|---|
| Alternox, alt-fire contact | PB23 r8 52→219 | RA38 r43, WF r25 |
| Alternox Prime, alt-fire contact | none | WF r27 |
| Javlok, throw | PB23 r62 157→667; PB22 r42 314→1335 | RA38 r36, WF r19 |
| Nataruk, quick shot | PB23 r84 and PB22 r68 464→1972 | RA38 r109, WF r126 |
| Nunchasa, charged shot | none | WF r130 (row "Nunchasa"; the alt-fire row r131 multiplies) |
| Phantasma, plasma bomb | PB23 r102 and PB22 r82 165→701 | RA38 r153, WF r181 |
| Phantasma Prime, plasma bomb | PB23 r104 165→701 | RA38 r155, WF r183 |
| Onos, held fire of the Incarnon form | none | WF r269 ("Ticks") |

In each case the wiki's other named attack of the gun multiplies, as our table has it.
- Verification: confirmed (2026-12-28): all rows of the table read; the five readings give 4.21 to 4.25 × the unmodded number.

### 5.3 The 14 Incarnon forms without evidence

No sheet has a reading for any of them. PB23 does not contain the genesis weapons and covers only Felarx (multiplies, r51), Phenmor (adds, r107) and Laetum (adds, r56).

| Form | Verdict | Source |
|---|---|---|
| Gorgon, Prisma Gorgon | adds | WF r73. Counted as second-hand: the keeper's Compression tab says "Not Owned" for this form (r47) |
| Gorgon Wraith | not named | relative adds |
| Strun, Strun Prime | adds | RA32 r53§, RA38 r74§, WF r87 |
| Strun Wraith | not named | relative adds |
| Vectis, Vectis Prime | adds | WF r92§ (second-hand) |
| Gammacor, Synoid Gammacor | **multiplies** | WF r257 |
| Lex | adds | RA38 r208§, WF r267 |
| Torid, beam | adds | RA32 r51, RA38 r72, WF r90. "Always applies to AoE" |
| Ballistica, Rakta Ballistica | **multiplies** | WF r242, r245. Second-hand: the changelog (r5) says "added week 9 incarnons courtesy of jake. I will acquire Ballistica and Destreza at very least to confirm" |

Where a form adds, the bonus leaves out the flat damage of Evolution II (all of these rows: "CO doesn't get base dmg evo").
- Verification: corrected (2026-12-28): all rows read; no reading exists. Of the 14, eight add, four multiply and two are not named, as listed. Ballistica, Rakta Ballistica, Gorgon and Prisma Gorgon are second-hand, not first-hand verdicts.

### 5.4 Acceltra and Acceltra Prime

- **Base 26, by a reading.** Both PB22 (r2) and PB23 (r2) read 134 with 35 unmodded. 35 × 2.65 + 26 × 1.6 = 134.4. With 28 it would be 137.6, with 35 148.8, multiplicative 241.
- RA31.1 r4 explains the number: "Based on a finctional 26 damage value that is listed on the in-game UI. Weapon actually deals ~35 base".
- **The two rockets** appear in one tab only (RA32 r5, r6), which is where the wiki's rows of 2023 to 2025 came from. Rainy dropped them in the next tab, and no reading supports them.
- **Acceltra Prime:** adds at 100 % (RA38 r26 "Uses Correct base damage", WF r7). No reading. This speaks against both alternatives we record (0.743 and 0.591).
- Verification: confirmed (2026-12-28): all three points; RA31.1 r4, RA31.2 r4, RA32 r5 to r7, RA38 r25, r26, WF r6, r7 read. The wiki revision of 2023-07-29 has the same two rockets as RA32 (28, multiplying; 35 → 28, 80 %).

### 5.5 Opticor charged shot

100 % of the full charged damage, by a reading (4.2, 20 and 21). The reading is from Update 31.1.0; the newest list says the same. The two weapon pages disagree, and they are later than the reading, so the conflict stays.
- Verification: confirmed (2026-12-28): 1078 × 4.25 = 4,582 (PB22 Hitscan r5); half the base would read 3,719. RA32 r115 and RA38 r138 say the same of the explosion.

### 5.6 Weapons on which the wiki contradicts itself

| Weapon | What the sheets say |
|---|---|
| Scourge, Scourge Prime | settled by readings: primary fire multiplies (PB23 r114 70→482, r112 80→551), throw adds (4.2, 1 and 2) |
| Castanas, Sancti Castanas | nothing. PB23 lists them (r19 to r21) with an empty result; no other list names them. The checklist's tick has no source here, and neither has the catalogue's 0 % |
| Zenistar disc | adds, 1040 % (RA32 r306, RA38 r342, WF r443; 832 % in the two tabs before the retest). Verdict, no reading. It supports the catalogue against the weapon page |
| Mausolon | adds, all four hits (4.2, 29) |
| Innodem, aerial projectile | adds, 200 % (RA31.2 r242, RA32 r297, RA38 r333, WF r383). Supports the catalogue. WF adds: "Bugged sometimes in Simulacrum to always be at max falloff (100 damage.)" |

- Verification: confirmed (2026-12-28): each row read; Castanas appears only in PB23, with empty results.

## 6. Primary Compression

**Sources:** WF tab *Compression* ("Made by aurelia"), WF tab *Compression sheet (pre u43.0.5)* ("for archival purposes, do NOT use for current information"), and a linked document (cached as `compdoc.html`, linked from the changelog r7). **No damage reading is given anywhere**, only factors and one worked formula for Scourge Prime at rank 0.

### 6.1 Rules stated

| Question | Answer | Source |
|---|---|---|
| Does the direct hit benefit? | yes: "applies to both the radial and the direct hit that generated the radial" | document |
| Attacks without an explosion? | no: "Only applies to hits that have a radial attached to them as far as I can tell" | document |
| Adds or multiplies? | "Additive to Serration on hitscan weapons, all projectiles where compression works it's seemingly multiplicative to serration?" (its question mark) | document; every row of the tab agrees |
| Beams | explosion of a beam ignored | document; tab r52, r62, r63 |
| Radius counted | "meters lost", 0.8 × radius, not in steps; Firestorm raises it | document |
| Incarnon flat damage | "Does properly consider incarnon +base damage" | document |
| When is aiming checked? | "Snapshot" on every working row of the current tab except two: Mausolon primary fire "Stolen" and Trumna alt-fire "Merged" | tab column G |

The first two answers support our rule R2-CS-02 (the direct hit reads its explosion's radius) and the assumption that Stahlta's automatic fire gets nothing (CS-T09).
- Verification: confirmed, with a date (2026-12-28): all quotes read. The document describes the first days of U43: several lines are marked "Patched", and the "merged" radii it explains are no longer in the current tab. The two answers are not among the patched lines. "As far as I can tell" is the author's own limit.

### 6.2 Named weapons

- **Stahlta alt-fire:** 100 %, multiplies, Snapshot (r78, not marked second-hand, **ticked "retested"**, note "Last checked: u45.0"). The older tab also had it working (r43, "Dynamic"). The wiki row went from "0%, Doesn't Work" to "100%, Multiplies, Snapshot" on 2026-12-09 (revision 2827894, "short retest post u45 release"; the editor calls the sheet their own in the comment of revision 2792138). So this row does rest on a test, without a published number.
- **Acceltra (Prime):** 100 %, multiplies, Snapshot (r3§). Marked second-hand, but also ticked "retested"; the sheet does not say who retested it.
- **Rows ticked "retested" (19):** Acceltra, Aeolak alt-fire, Afentis throw, Ferrox, Ferrox throw, Mutalist Cernos, Morgha (atmosphere and space), Burston Incarnon, Torid Incarnon, Enkaus alt-fire, Lizzie, Ignis, Komorex, Sporothrix, Stahlta alt-fire, Torid, Trumna, Trumna alt-fire. All other rows are unticked, so nothing shows that they were looked at after Update 45. (Added by verifier.)
- **Arch-guns in atmosphere:** only Mausolon (100 % or 444 %, adds, r30), Mausolon alt-fire (100 %, adds, r31) and Morgha primary fire (100 %, multiplies, r32) have a result, plus Morgha in space (r40). Arbucep, Kuva Ayanga, Cortege (both fires), Grattler, Larkspur charged and Morgha alt-fire are **empty**. Larkspur: "There's a small chance it does work, but shooting it forces you to stagger and un-ads" (r29). Ammo efficiency "does work" on Arbucep, Kuva Ayanga, Grattler and Morgha (r23, r25, r28, r32).
- **Where the wiki's arch-gun rows come from** (added by verifier): the same edit of 2026-12-09 changed Arbucep, Kuva Ayanga, Cortege alt-fire, Grattler and both Morgha fires from "Doesn't Work" to "100%, Multiplies", with the comment "only ag i tested was morgha so ill test others later if no one else confirms". The empty sheet rows fit this: by that comment, the rows other than Morgha were not tested when they were changed.
- Verification: corrected (2026-12-28): each named row read; the retest column, which the first version did not see, was read from the page source.

### 6.3 Against the wiki's table (79 rows)

- **Different result (4 rows of the wiki):** Bubonico alt-fire (wiki "0%, Bugged"; sheet r54 100 %, multiplies), Shedu (wiki bugged; r74 100 %, multiplies), Trumna primary fire (wiki bugged; r83 100 %, adds), Trumna alt-fire (wiki bugged; r84 "127%*, Both, Merged"). The wiki says "Previously worked, recent hotfixes have left it bugged". **The wiki is the newer of the two:** it had all four as working until 2026-12-21 (revisions 2836597 and 2836731, two editors who tested), while the sheet's two Trumna rows are ticked beside "Last checked: u45.0" (the keeper's wiki edit about that retest is from 2026-12-09, before the hotfixes up to 45.0.5.1 of 2026-12-17). Bubonico and Shedu are not ticked.
- **No result in the sheet although the wiki cites it (13 rows):** Arbucep, Cortege primary fire, Cortege alt-fire, Grattler, Kuva Ayanga (2 rows), Larkspur (2 rows, one of them "Untested" on the wiki too), Morgha alt-fire, Gorgon Incarnon ("Not Owned"), Panthera ("Not Owned"), Gaze and Glaxion Vandal ("Not Owned"; the older tab adds "Not officially tested").
- **Small difference (1 row):** Battacor, wiki "Constant Check", sheet r44 "Snapshot".
- The remaining rows agree in effect and in adding or multiplying. Eight sheet rows are second-hand: Acceltra, Ambassador, Lenz, Zhuge, Astilla, Braton Incarnon, Vectis Incarnon, Mutalist Quanta.
- Verification: corrected (2026-12-28): all 79 wiki rows and 85 sheet rows compared again: 4 different, 13 without a result, 1 small difference, 61 the same. The order in time was a guess in the first version and is now dated from the page history (cached as `Primary_Compression@<revision>.wiki`).

## 7. Other content that bears on damage

Not worked through. "New" = a text search of `docs/mechanics/` found nothing; the search was by weapon name and may miss a differently worded rule.

- Verification: confirmed, three corrections (2026-12-28): the quoted rows of every line read; stance counts (533, 294, 297), the stance table (393 cells) and the finisher multipliers recomputed. Not checked: the melee readings one by one, and the statements about our own spec and the word "New". Corrected: Ghoulsaw, the row range of the finishers, the thrown Ferrox.

| Topic | Content | Where |
|---|---|---|
| **CO per single melee hit** | Readings for 63 stances: 533 inputs use the stance multiplier, 294 ignore it, 297 have a multiplier of 1 (no difference visible). The wiki prints only one percentage per combo | PB23 *Melee Stances sheet v2*, rows 2 to 3313; irregular hits listed in *Irregular Stance CO Mults* r2 to r121; short form in WF *Stance CO* |
| Wiki stance table | equals *EffectiveCOmults* in 393 of 394 cells; Ravenous Wraith heavy (100 %) is missing on the wiki, which has a 100 % under wall attack instead (probably shifted by one column) | PB23 *EffectiveCOmults* r2 to r64 |
| **CO on finishers** | New. On most finishers each hit gets the CO part of the whole finisher, not of that hit: Destreza Prime hits with multipliers 0.5, 1.5 and 6 all get CO as if 8. Ghoulsaw gets 2, except two hits with 8 (r60, r61). Our 07 §9.11 uses each hit's own multiplier | PB23 *Finishers* r4 to r64 (the rest is empty), *Finishers Test Sheet* |
| Glaives, thrown | New as numbers: contact adds 100 %. Orvius levitation 2150 % | WF r407 to r422 |
| Thrown shields | Argo & Vel 33 %; Cobra and Crane, Sigma and Octantis, Tak & Lug 100 %, the last with combo | WF r395 to r399 |
| Caustacyst trail | 850 %; Pressure Point does not work | WF r406 |
| Exalted blades | waves add 200 %, heavy waves multiply | WF r426 to r431 |
| Desert Wind waves | add 100 %, but the first heavy, slide and forward block waves get nothing | WF r432 |
| Nepheri, Verdilac, Syam, Corufell | multiply, as on the wiki. Stropha heavy 25 %, normal shots 100 % without the stance multiplier | WF r423, r435 to r439 |
| Tenet Agendus and Grigori disks | math "Unknown"; the note says no one can tell while melee damage does not work on them (the wiki says multiplying) | WF r393, r434 |
| Thalys shards | ignore CO, weapon damage, elemental, physical and faction mods, unless "Chain Shatter" detonates them (8 ×, CO then applies). This differs from our Incarnon record, which gives them base damage bonuses | document `thalysdoc.html`; WF r392 |
| Genesis melee | flat Evolution II damage is left out of CO and "also ignores stance multipliers"; it does not work at all on Destreza, Obex and Okina melee hits | WF r369 to r391 |
| CO and falloff | additive CO ignores falloff, also on projectiles such as Zarr's barrage; Evolution II damage ignores it too | WF r4, r5 |
| Beam explosions | always get CO, also without a direct hit | WF r32, r90, r100, r153, r160, r305, r324 |
| Hitscan explosions | no multishot; CO only on the enemy hit by the shot | WF r14, r28, r49, r167, r210 |
| Onos beam | warm-up runs from 100 % to 250 % | WF r269 |
| Displayed against real damage | contact deals more than listed: Ferrox throw 3 ×, Tenet Ferrox throw 4 ×, Morgha alt-fire, Cortege alt-fire and Mausolon alt-fire 5 ×, Tenet Plinx alt-fire 10 × (explosion 2 ×), Trumna Prime alt-fire 500 | WF r15, r17, r213, r345, r448, r465, r467 |
| Ferrox throw | **Two direct hits.** The sheet's "Spear Throw Embed Hit" has exactly the damage the module lists for the throw (35/5/10 = 50) and gets nothing: 52→139, Tenet 81→214. The "Additional Hit" of 150 (Tenet 200), which no module attack lists, adds. A calculator that puts CO on the listed 50 would be wrong | PB23 r52 to r55; WF r15, r17 |
| Tysis dart damage over time | gets nothing: 27→86 | PB22 Secondaries r55 |
| Tenet Detron | extra pellets use the base Detron's stats: 40 damage, 4 % crit, 9 % status | WF r320 |
| Zymos spores | "Gain CC and CD bonuses twice (2x) currently, sometimes applies them twice (^2)" | WF r365 |
| Boar "Reified Bane" | +14 after an empty reload, not +10 | WF r53, r54 |
| Miter Incarnon | the 20 % multishot perk "only adds 20 damage to all attacks" | WF r78 |
| Cedo | its own status bonus adds to Galvanized Savvy, and both multiply | WF r103, r104 |
| Low-health perks | Dread "Hitman's Opportunity" and Kunai "Swift Conclusion" add to CO | WF r69, r258, r259 |
| Ungilded kitguns | ungilded kitguns scale base damage mods and CO from the gilded base value | PB22 Primaries r110, Secondaries r13 |
| Shattering Frost on abilities | CO-like effects add to ability damage | WF r487, r488 |
| Companion weapons, amps | full lists, including all prisms and scaffolds | WF r470 to r485, r489 to r506 |

## 8. The general question, on readings only

Direct projectile hits with at least one reading (PB22, PB23). Left out: child projectiles (bomblets, Zymos spores) and the Trumna alt-fire, whose shot type the module does not give. Artemis Bow (4 attacks, fixed later) is counted as "nothing" here because that is what was read.

| | Add | of these at 100 % | with a smaller base | Multiply | Nothing | Share that multiplies (of those that do something) |
|---|---|---|---|---|---|---|
| **Primaries**, attacks | 84 | 71 | 13 | 36 | 5 | **30 %** |
| **Secondaries**, attacks | 51 | 47 | 4 | 19 | 1 | **27 %** |
| Together | 135 | 118 | 17 | 55 | 6 | **29 %** |
| Primaries, weapons | 66 | | | 30 | 2 | 8 weapons are in both |
| Secondaries, weapons | 38 | | | 15 | 1 | 1 weapon is in both |
| Primaries, weapon families (each counted once) | 33 only add | | | 20 only multiply | 1 | 8 more are mixed: 7 add and multiply, Quanta adds and gets nothing |
| Secondaries, weapon families (each counted once) | 24 only add | | | 12 only multiply | 1 | 1 more is mixed |
| With child projectiles and Trumna, attacks (verifier) | 87 + 53 = 140 | | | 39 + 20 = 59 | 6 | **30 %** |

- **Is it a fair sample?** Much better than the wiki's catalogue. PB22 and PB23 list projectile attacks whether they behave normally or not, so additive ones are not left out. They end in April 2023 and contain almost no Incarnon forms and no later weapons.
- **With verdicts added** (newest list per attack, projectile hits): primaries 112 add, 56 multiply (33 %); secondaries 69 and 34 (33 %); arch-guns 2 and 18. Incarnon forms alone: 17 add, 15 multiply.
  - Verification: confirmed (2026-12-28): 112/56, 69/34, 2/18 and 17/15 rebuilt with the same filter. Of the 18 arch-gun attacks 6 are Arbucep's and 2 are Corvas in space.
- **Smaller base:** 12 charged bow, Drakgoon, Lanka and Miter shots and the Acceltra on primaries; three Ballistica charged shots and Sporelacer on secondaries.
- **Conclusion.** CO works on nearly every projectile hit, but "projectiles multiply" is wrong for about two of three. The wiki's sentence "Most projectile-based weapons/attacks" (CO page, Application Behaviors) is not supported by its own sources; its statement that adding "is the most common way" is. WF says the same in other words: "Differences in how well CO works between weapons are caused by bugs" (How to test r8).
- **Stahlta** multiplies in both modes, by readings: 59→409 and a critical 675→13956 (PB23 r122, r123); 59→409 and 675→4651 (PB22 r99, r100).
- Verification: confirmed (2026-12-28): the table of section 8 rebuilt from the readings; the weapon family rows were counted in another way than the weapon rows and are now labelled. Stahlta: 59 × 6.89 = 407, 675 × 6.89 = 4,651, critical × 3 = 13,952.

## 9. Effect on the planned in-game tests

A reading already answers T-A (Acceltra), T-B (Stahlta), T-3 (Zarr barrage, adds, PB23 r140), T-5 (Daikyu, 100 %), T-6 (Opticor, 100 %), T-7 (Sporothrix, adds), T-8 (Phenmor, both forms add), T-9 (Scourge Prime primary fire multiplies) and the normal fire of T-10 (Boltor Prime adds, PB23 r24). The readings are from February 2022 and April 2023, so one or two control tests in the current version remain worthwhile. Still without any number: T-1 (Rakta Ballistica Incarnon), T-2 (Purgator 1), T-4 (Vondar), Boltor's Incarnon form, Acceltra Prime, and all forms in 5.3. New candidates: Gammacor Incarnon, Lizzie's waves, Cortege alt-fire.
- Verification: confirmed (2026-12-28): the readings named here exist as cited. The test file itself was not checked.

## 10. Rows whose evidence kind should change (251)

New kinds, proposed:

- **R** = tested, with a damage reading for this attack (PB22 or PB23).
- **V** = a tester's verdict for this attack, no number shown (WF or Rainy).
- **V2** = verdict that the sheet marks as second-hand, not officially tested, or computed from a formula, or for a weapon or form the keeper says elsewhere in the file they do not own.
- **conflict** = the wiki makes a clear statement and the sheets contradict it; the wiki's value stays until someone decides.

Rows of kind T1 and T2 are listed only where they conflict. A weaker sheet entry never replaces a stronger wiki one. For whole-weapon ticks the "to" result is given even where it differs from ours; those are the 27 rows whose result also changes or is newly in conflict (plus Alternox Prime's pulses).

- Verification: corrected (2026-12-28): all 251 rows rebuilt: the "from" value against our table, the source row and its numbers against the sheet, the kind against its definition. No row is missing and none lacks a source. 12 rows changed: 9 from V to V2, Ferrox, Tenet Ferrox and Scyotid split by hit. Now R 111, V 100, V2 35, conflict 5. The entries for Afentis Prime stay V but are weak: the U43 changelog says "without info as I do not own it yet", the rows were filled in later.

| Weapon | Attack | From | To | Source row |
|---|---|---|---|---|
| Scourge | Spear Throw Impact | T1, multiplicative | conflict (catalogue: multiplicative; reading and all lists: additive 100 %) | PB23 r115 A 145→618 |
| Scourge Prime | Spear Throw | T1, multiplicative | conflict (catalogue: multiplicative; reading and all lists: additive 100 %) | PB23 r113 A 194→823 |
| Simulor | Orb Launch | T5, additive | conflict (tick: additive; WF: no contact damage; the module lists 0 damage, so no effect on numbers) | WF r192 N 0% |
| Synoid Simulor | Orb Launch | T5, additive | conflict (tick: additive; WF: no contact damage; the module lists 0 damage, so no effect on numbers) | WF r193 N 0% |
| Vondar | Alternate Fire | S1, none | conflict (page: none; WF, second-hand: additive 100 %) | WF r216 A 100%§ |
| Scyotid | Semi | T1, none | split: V, additive for the listed hit of 40; the wiki's 320 hit stays none (T1, confirmed by WF r302) | WF r301 A 100% |
| Afentis | Semi | A, additive | R, additive | PB23 r5 A 105→445 |
| Afentis | Spear Throw | A, additive | R, additive | PB23 r6 A 438→1859 |
| Alternox | Alt-Fire Contact | A, open | R, additive | PB23 r8 A 52→219 |
| Alternox | Alt-Fire Damage over Time | A, none | R, additive, attached target only | PB23 r9 A 50→212 |
| Artemis Bow | Concentrated Arrow Uncharged Shot | T4, none | R, none | PB23 r14 N 244→646 |
| Artemis Bow | Concentrated Arrow Charged Shot | T4, none | R, none | PB22 r6 N 244→646 |
| Astilla | Slug Impact | T5, additive | R, additive | PB23 r19 A 70→297 |
| Astilla Prime | Slug Impact | T5, additive | R, additive | PB23 r18 A 100→425 |
| Attica | Normal Attack | T5, additive | R, additive | PB23 r20 A 84→356 |
| Boltor | Normal Attack | A, additive | R, additive | PB23 r23 A 27→116 |
| Boltor Prime | Normal Attack | A, additive | R, additive | PB23 r24 A 46→195 |
| Carmine Penta | Grenade Impact | T5, additive | R, additive | PB23 r99 A 75→319 |
| Cernos | Uncharged Shot | A, additive | R, additive | PB23 r36 A 193→820 |
| Cernos Prime | Uncharged Horizontal/Vertical Shot | A, additive | R, additive | PB23 r34 A 93→794 |
| Corinth | Air Burst Projectile | A, additive | R, additive | PB23 r39 A 100→425 |
| Corinth Prime | Air Burst Projectile | A, additive | R, additive | PB23 r38 A 100→425 |
| Daikyu | Charged Shot | T4, additive, uncharged base | R, additive 100 %, conflict with the checklist | PB23 r40 A 755→6416 |
| Dera | Normal Attack | A, additive | R, additive | PB23 r42 A 30→129 |
| Dera Vandal | Normal Attack | A, additive | R, additive | PB23 r41 A 33→138 |
| Drakgoon | Uncharged Shot | A, additive | R, additive | PB23 r43 A 46→196 |
| Dread | Uncharged Shot | A, additive | R, additive | PB23 r47 A 213→1808 |
| Ferrox | Spear Throw | A, additive | R, additive for the unlisted contact hit of 150; **none** for the listed hit of 50 | PB23 r53 A 145→618; PB23 r52 N 52→139 |
| Fulmin Prime | Semi-Auto Mode | S1, multiplicative | R, multiplicative | PB23 r57 M 550→3789 |
| Harpak | Normal Attack | T4, additive | R, additive | PB23 r58 A 52→219 |
| Javlok | Spear Throw Impact | A, open | R, additive | PB23 r62 A 157→667 |
| Kohm | Single Pellet | A, additive | R, additive | PB22 Hitscan r2 A 35→147 |
| Komorex | Normal Attack | T5, additive | R, additive | PB23 r63 A 115→490; PB23 r64 A 115→490 |
| Kuva Bramma | Charged Shot | A, additive | R, additive | PB23 r66 A 234→2090 |
| Kuva Bramma | Cluster Bomb Contact | S1, additive | R, additive | PB22 r45 A 61→462 |
| Kuva Chakkhurr | Normal Attack | T5, additive | R, additive | PB23 r68 A 338→3300 |
| Kuva Drakgoon | Uncharged Shot | A, additive | R, additive | PB23 r45 A 42→177 |
| Kuva Kohm | Single Pellet | A, additive | R, additive | PB22 Hitscan r3 A 31→117 |
| Kuva Ogris | Rocket Impact | A, additive | R, additive | PB23 r87 A 35→149 |
| Kuva Tonkor | Grenade Impact | T5, additive | R, additive | PB23 r134 A 77→815 |
| Kuva Zarr | Cannon Mode Projectile | A, additive | R, additive | PB23 r141 A 66→704 |
| Kuva Zarr | Barrage Mode | A, additive | R, additive | PB23 r143 A 68→290 |
| Lanka | Partially Charged Shot | A, additive | R, additive | PB23 r69 A 200→850 |
| Lenz | Charged Shot | T5, additive | R, additive | PB23 r71 A 50→425 |
| Miter | Uncharged Shot | A, additive | R, additive | PB23 r72 A 117→504 |
| Mk1-Paris | Uncharged Shot | A, additive | R, additive | PB23 r95 A 120→512 |
| Mutalist Quanta | Normal Attack | A, additive | R, additive | PB23 r78 A 29→121 |
| Mutalist Quanta | Infested Orb | A, additive | R, none | PB23 r79 N 10→27 |
| Nagantaka | Semi-Auto | A, additive | R, additive | PB23 r80 A 184→781 |
| Nagantaka | Burst Shot | A, additive | R, additive | PB23 r81 A 184→781 |
| Nagantaka Prime | Semi-Auto | A, additive | R, additive | PB23 r82 A 200→1953 |
| Nagantaka Prime | Burst Shot | A, additive | R, additive | PB23 r83 A 200→1953 |
| Nataruk | Quick Shot | A, open | R, additive | PB23 r84 A 464→1972 |
| Ogris | Rocket Impact | T5, additive | R, additive | PB23 r88 A 100→425 |
| Opticor | Charged Shot | S1, additive 50 % | R, additive 100 %, conflict with the page note | PB22 Hitscan r5 A 1078→4582 |
| Opticor Vandal | Charged Shot | S1, additive 50 % | R, additive 100 %, conflict with the page note | PB22 Hitscan r6 A 419→1780 |
| Panthera | Normal Attack | A, additive | R, additive | PB23 r90 A 117→498 |
| Panthera | Alt-Fire | A, additive | R, additive | PB22 r72 A 127→538 |
| Panthera Prime | Normal Attack | A, additive | R, additive | PB23 r89 A 117→498 |
| Panthera Prime | Alt-Fire | A, additive | R, additive | PB22 r74 A 125→531 |
| Paracyst | Normal Attack | A, additive | R, additive | PB23 r91 A 33→140 |
| Paris | Uncharged Shot | S1, additive | R, additive | PB23 r97 A 168→712 |
| Paris Prime | Uncharged Shot | A, additive | R, additive | PB23 r93 A 197→837 |
| Penta | Grenade Impact | T5, additive | R, additive | PB23 r101 A 75→319 |
| Phantasma | Plasma Bomb Impact | A, open | R, additive | PB23 r102 A 165→701 |
| Phantasma Prime | Plasma Bomb Impact | A, open | R, additive | PB23 r104 A 165→701 |
| Phenmor | Normal Attack | A, additive | R, additive | PB23 r106 A 164→697 |
| Phenmor | Incarnon Form | A, additive | R, additive | PB23 r107 A 129→549 |
| Prisma Tetra | Normal Attack | T5, additive | R, additive | PB23 r131 A 38→161 |
| Proboscis Cernos | Charged Shot | T4, additive | R, additive | PB23 r108 A 314→1334 |
| Quanta | Cube (direct hit) | A, additive | R, additive | PB23 r109 A 100→425 |
| Quanta Vandal | Cube (direct hit) | A, additive | R, additive | PB23 r110 A 100→425 |
| Rakta Cernos | Uncharged Shot | A, additive | R, additive | PB23 r32 A 239→1014 |
| Scourge | Projectile Impact | S1, multiplicative | R, multiplicative | PB23 r114 M 70→482 |
| Scourge Prime | Projectile Impact | S1, multiplicative | R, multiplicative | PB23 r112 M 80→551 |
| Secura Penta | Grenade Impact | T5, additive | R, additive | PB23 r100 A 75→319 |
| Sporothrix | Normal Attack | T5, additive | R, additive | PB23 r120 A 412→1749; PB23 r121 A 412→2624 |
| Supra | Fully Spooled | T5, additive | R, additive | PB23 r126 A 41→175 |
| Supra Vandal | Fully Spooled | T5, additive | R, additive | PB23 r125 A 41→175 |
| Telos Boltor | Normal Attack | A, additive | R, additive | PB23 r25 A 30→127 |
| Tenet Ferrox | Spear Throw | A, additive | R, additive for the unlisted contact hit of 200; **none** for the listed hit of 50 | PB23 r55 A 343→1459; PB23 r54 N 81→214 |
| Tenet Tetra | Normal Attack | T3, additive | R, additive | PB23 r128 A 71→301 |
| Tenet Tetra | Grenade Impact | T3, additive | R, additive | PB23 r129 A 245→1042 |
| Tenora | Charged Attack | A, additive | R, additive | PB22 Hitscan r7 A 251→1068 |
| Tenora Prime | Charged Attack | A, additive | R, additive | PB22 Hitscan r8 A 293→1246 |
| Tetra | Normal Attack | T5, additive | R, additive | PB23 r130 A 32→136 |
| Tonkor | Grenade Impact | T5, additive | R, additive | PB23 r135 A 75→319 |
| Zarr | Cannon Mode Projectile | A, additive | R, additive | PB23 r138 A 25→106 |
| Zarr | Barrage Mode | A, additive | R, additive | PB23 r140 A 84→356 |
| Zhuge | Normal Attack | T5, additive | R, additive | PB23 r144 A 105→445 |
| Akarius | Rocket Impact | T3, multiplicative | R, multiplicative | PB23 r4 M 68→740 |
| Akbolto | Normal Attack | T3, additive | R, additive | PB23 r7 A 64→358 |
| Akbolto Prime | Normal Attack | T3, additive | R, additive | PB23 r6 A 47→266 |
| Bolto | Normal Attack | T3, additive | R, additive | PB23 r18 A 64→358 |
| Dual Cestra | Normal Attack | T3, additive | R, additive | PB23 r33 A 26→146 |
| Fusilai | Full Auto Mode | T3, additive | R, additive | PB23 r38 A 89→499 |
| Fusilai | Semi-Auto Mode | T3, additive | R, additive | PB23 r39 A 89→499 |
| Hikou | Normal Attack | T3, additive | R, additive | PB23 r41 A 30→166 |
| Hikou Prime | Normal Attack | T3, additive | R, additive | PB23 r40 A 39→217 |
| Hystrix | Poison Quill | T3, additive | R, additive | PB23 r46 A 37→205 |
| Hystrix | Fire Quill | T3, additive | R, additive | PB23 r48 A 41→227 |
| Hystrix | Electric Quill | T3, additive | R, additive | PB23 r49 A 41→227 |
| Hystrix | Ice Quill | T3, additive | R, additive | PB23 r47 A 37→205 |
| Hystrix Prime | Poison Quill | T3, additive | R, additive | PB23 r42 A 47→262 |
| Hystrix Prime | Fire Quill | T3, additive | R, additive | PB23 r44 A 47→262 |
| Hystrix Prime | Electric Quill | T3, additive | R, additive | PB23 r45 A 47→262 |
| Hystrix Prime | Ice Quill | T3, additive | R, additive | PB23 r43 A 47→262 |
| Kohmak | Single Pellet | A, additive | R, additive | PB22 Hitscan r4 A 35→147 |
| Kompressa | Normal Attack | T3, additive | R, additive | PB23 r50 A 1→6 |
| Prisma Twin Gremlins | Normal Attack | T3, additive | R, additive | PB23 r77 A 32→177 |
| Secura Dual Cestra | Normal Attack | T3, additive | R, additive | PB23 r34 A 28→157 |
| Spira | Normal Attack | T3, additive | R, additive | PB23 r65 A 94→524 |
| Spira Prime | Normal Attack | T3, additive | R, additive | PB23 r66 A 66→367 |
| Telos Akbolto | Normal Attack | T3, additive | R, additive | PB23 r5 A 70→392 |
| Twin Gremlins | Normal Attack | T3, additive | R, additive | PB23 r78 A 38→210 |
| Twin Kohmak | Single Pellet | A, additive | R, additive | PB22 Hitscan r9 A 35→147 |
| Tysis | Corrosive DoT | A, none | R, none | PB22 r55 N 27→86 |
| Acceltra Prime | Rocket Impact | T5, additive | V, additive | WF r7 A 100% |
| Afentis Prime | Semi | A, additive | V, additive | WF r12 A 100% |
| Afentis Prime | Spear Throw | A, additive | V, additive | WF r13 A 100% |
| Alternox Prime | Alt-Fire Contact | A, open | V, additive | WF r27 A 100% |
| Battacor | Secondary Fire | T4, additive | V, additive | WF r49 A 100% |
| Battacor | Secondary Fire AoE | S2, additive | V, additive | WF r49 A 100% |
| Boar | Incarnon Form | A, additive | V, additive | WF r54 A 75% / 56% / 65% |
| Boar Prime | Incarnon Form | A, additive | V, additive | WF r54 A 75% / 56% / 65% |
| Boltor | Incarnon Form | A, additive | V, additive | WF r56 A 95% / 97% / 90%; r58 A 83% / 91% / 71% |
| Boltor Prime | Incarnon Form | A, additive | V, additive | WF r56 A 95% / 97% / 90% |
| Braton | Incarnon Form | S1, additive | V, additive | WF r60 A 95% / 63% / 97%; r62 A 84% / 59% / 89% |
| Braton Prime | Incarnon Form | A, additive | V, additive | WF r60 A 95% / 63% / 97% |
| Braton Vandal | Incarnon Form | A, additive | V, additive | WF r62 A 84% / 59% / 89% |
| Burston | Incarnon Form | A, additive | V, additive | WF r64 A 24% |
| Burston Prime | Incarnon Form | A, additive | V, additive | WF r64 A 24% |
| Coda Bubonico | Auto | S1, multiplicative | V, multiplicative | WF r95 M 100% |
| Coda Bubonico | Burst | S1, multiplicative | V, multiplicative | WF r96 M 100% |
| Coda Sporothrix | Normal Attack | T5, additive | V, additive | WF r195 A 100% |
| Daikyu Prime | Quick Shot | A, additive | V, additive | WF r118 A 100% |
| Dera | Incarnon Form | A, additive | V, additive | WF r66 A 98% / 99% |
| Dera Vandal | Incarnon Form | A, additive | V, additive | WF r66 A 98% / 99% |
| Enkaus | Alt-Fire | A, additive | V, additive | WF r148 A 100% |
| Evensong | Quick Shot | T3, additive | V, additive | WF r122 A 100% |
| Ferrox | Charged Shot | A, additive | V, additive | WF r14 A 100% |
| Gaze (Primary) | Normal Attack | A, additive | V2, additive | WF r100 A 100% (Compression r60: "Not Owned") |
| Gaze (Primary) | Area of Effect | S2, additive | V2, additive | WF r100 A 100% (Compression r60: "Not Owned") |
| Glaxion Vandal | Normal Attack | T5, additive | V2, additive | WF r153 A 100% (Compression r61: "Not Owned") |
| Gorgon | Incarnon Form | A, additive | V2, additive | WF r73 A 94% / 85% (Compression r47: "Not Owned") |
| Haalvu | Alt-Fire | A, additive | V, additive | WF r154 A 100% |
| Higasa | Auto | A, additive | V, additive | WF r159 A 100% |
| Higasa | Charged Shot | A, additive | V, additive | RA38 r133 A 100% |
| Ignis | Normal Attack | T5, additive | V, additive | WF r160 A 100% |
| Ignis Wraith | Normal Attack | T5, additive | V, additive | WF r161 A 100% |
| Lizzie | Normal Attack | A, additive | V, additive | WF r32 A 100% |
| Lizzie | Viral Wave | A, additive | V, multiplicative | WF r33 M 100% |
| Lizzie | Magnetic Wave | A, additive | V, multiplicative | WF r33 M 100% |
| Lizzie | Cold Wave | A, additive | V, multiplicative | WF r33 M 100% |
| Lizzie | Corrosive Wave | A, additive | V, multiplicative | WF r33 M 100% |
| Neutralizer | Normal Attack | A, additive | V, additive | WF r34 A 100% |
| Neutralizer | Cryo Grenade | A, none | V, none | WF r35 N 0% |
| Nunchasa | Charged Shot | A, open | V, additive | WF r130 A 100% |
| Opticor | Quick Shot | A, additive | V, additive | WF r167 A 100% |
| Opticor | Quick Shot AoE | S2, additive | V, additive | WF r167 A 100% |
| Prisma Gorgon | Incarnon Form | A, additive | V2, additive | WF r73 A 94% / 85% (Compression r47: "Not Owned") |
| Prisma Lenz | Charged Shot | T5, additive | V, additive | WF r125 A 100% |
| Purgator 1 | Normal Attack | T5, additive | V, additive | WF r185 A 100% |
| Soma | Incarnon Form | A, additive | V, additive | WF r85 A 60% / 64% / 43% / 45% |
| Soma Prime | Incarnon Form | A, additive | V, additive | WF r85 A 60% / 64% / 43% / 45% |
| Strun | Incarnon Form | A, additive | V, additive | WF r87 A 98% |
| Strun Prime | Incarnon Form | A, additive | V, additive | WF r87 A 98% |
| Sybaris | Incarnon Form | A, additive | V, additive | WF r89 A 88% / 79% |
| Sybaris Prime | Incarnon Form | A, additive | V, additive | WF r89 A 88% / 79% |
| Telos Boltor | Incarnon Form | A, additive | V, additive | WF r58 A 83% / 91% / 71% |
| Tenet Ferrox | Charged Shot | A, additive | V, additive | WF r16 A 100% |
| Tenet Quanta | Cube (direct hit) | A, additive | V2, additive | WF r187 A 100% (changelog r16: "not tested as I do not own it") |
| Torid | Incarnon Form | A, additive | V, additive | WF r90 A 63% / 50% |
| Trumna | Auto | A, additive | V, additive | WF r210 A 100% |
| Trumna Prime | Auto | A, additive | V, additive | WF r212 A 100% |
| Trumna Prime | Auto AoE | S2, additive | V, additive | WF r212 A 100% |
| Trumna Prime | Grenade Impact | S1, multiplicative | V, multiplicative | WF r213 M 100% |
| Aksondol | Normal Attack | A, additive | V, additive | WF r233 A 100% |
| Balefire Charger | Alt Fire Shot | T5, none | V, none | WF r281 N 0% |
| Ballistica | Incarnon Form | A, additive | V2, multiplicative | WF r242 M 100%; r245 M 100% (changelog r5: "courtesy of jake") |
| Bronco | Incarnon Form | A, additive | V, additive | WF r247 A 53% / 68% / 40% |
| Cantare | Normal Attack | T5, additive | V, additive | WF r293 A 100% |
| Catabolyst | Primary | A, additive | V, additive | WF r305 A 100% |
| Coda Catabolyst | Primary | A, additive | V, additive | WF r307 A 100% |
| Coda Catabolyst | Partial Reload Impact | A, multiplicative | V, multiplicative | WF r308 M 100% |
| Coda Catabolyst | Reload From Empty Impact | A, multiplicative | V, multiplicative | WF r308 M 100% |
| Coda Pox | Spore Impact | A, additive | V, additive | WF r347 A 100% |
| Coda Tysis | Normal Attack | A, additive | V, additive | WF r361 A 100% |
| EFV-8 Mars | Alt-Fire | A, additive | V, additive | WF r323 A 100% |
| Embolist | Normal Attack | T4, additive | V, additive | WF r324 A 100% |
| Embolist | Vile Discharge projectile (mod) | T4, multiplicative | V, multiplicative | WF r325 M 100% |
| Epitaph Prime | Charged Shot | S1, multiplicative | V, multiplicative | WF r329 M 100% |
| Epitaph Prime | Uncharged Direct Hit | S1, multiplicative | V, multiplicative | WF r328 M 100% |
| Gammacor | Incarnon Form | A, additive | V, multiplicative | WF r257 M 100% |
| Glory | Normal Attack | T5, none | V, none | WF r284 N 0% |
| Glory | Alternate Fire | T5, none | V, none | WF r284 N 0% |
| Grimoire | Normal Attack | S1, additive | V, additive | WF r331 A 100% |
| Grimoire | Active Attack | S1, none | V, none | WF r332 N 0% |
| Kompressa Prime | Normal Attack | A, additive | V, additive | WF r342 A 100% |
| Lato | Incarnon Form | A, additive | V, additive | WF r263 A 98% / 68% / 75%; r265 A 78% / 55% / 86% / 64% |
| Lato Prime | Incarnon Form | A, additive | V, additive | WF r263 A 98% / 68% / 75% |
| Lex | Incarnon Form | A, additive | V, additive | WF r267 A 98% / 92% |
| Onos | Normal Attack | S1, multiplicative | V, multiplicative | WF r268 M 100% |
| Onos | Incarnon Form Held Damage | A, open | V, additive | WF r269 A 100% |
| Onos | Incarnon Form Charge Attack | A, additive | V, additive | WF r270 A 100% |
| Rakta Ballistica | Incarnon Form | A, additive | V2, multiplicative | WF r245 M 100% (changelog r5: "courtesy of jake") |
| Riot-848 | Normal Attack | A, additive | V, additive | WF r348 A 100% |
| Scyotid | Auto | A, additive | V, additive | WF r300 A 100% |
| Sicarus | Incarnon Form | A, additive | V, additive | WF r272 A 60% |
| Sicarus Prime | Incarnon Form | A, additive | V, additive | WF r272 A 60% |
| Synoid Gammacor | Incarnon Form | A, additive | V, multiplicative | WF r257 M 100% |
| Vasto | Incarnon Form | A, additive | V, additive | WF r275 A 31% / 22%; r277 A 74% / 52% |
| Zylok | Incarnon Form | A, additive | V, additive | WF r279 A 94% / 85% |
| Cortege (Atmosphere) | Held | A, additive | V, additive | WF r447 A 100% |
| Cortege (Atmosphere) | Grenade Impact | A, multiplicative | V, additive | WF r448 A 100% |
| Corvas | Uncharged Shot | A, additive | V, multiplicative | WF r451 M 100% |
| Corvas | Charged Shot | A, additive | V, multiplicative | WF r452 M 100% |
| Kuva Grattler (Atmosphere) | Projectile Impact | A, multiplicative | V, multiplicative | WF r457 M 100% |
| Larkspur (Atmosphere) | Normal Attack | A, additive | V2, additive | WF r459 A 100% (note "Ditto below" = "Not officially tested") |
| Larkspur Prime (Atmosphere) | Normal Attack | A, additive | V, additive | WF r461 A 100% |
| Mausolon (Atmosphere) | Auto | A, additive | V, additive | WF r464 A 100% |
| Mausolon (Atmosphere) | Charged Shot Laser | A, additive | V, additive | WF r465 A 100% |
| Morgha (Atmosphere) | Auto-Burst | A, additive | V, additive | WF r466 A 100% |
| Morgha (Atmosphere) | Charged Shot | A, additive | V, additive | WF r467 A 100% |
| Boar Prime | Normal Attack | A, additive | V2, additive | WF r53 A 80% / 63% / 71% |
| Braton Prime | Normal Attack | A, additive | V2, additive | WF r59 A 90% / 45% / 95% |
| Braton Vandal | Normal Attack | A, additive | V2, additive | WF r61 A 74% / 43% / 81% |
| Burston Prime | Normal Attack | A, additive | V2, additive | WF r63 A 52% |
| Opticor Vandal | Quick Shot | A, additive | V2, additive | WF r168 A 100%§ |
| Opticor Vandal | Quick Shot AoE | S2, additive | V2, additive | WF r168 A 100%§ |
| Prisma Gorgon | Fully Spooled | A, additive | V2, additive | WF r72 A 82% / 64% |
| Soma Prime | Fully Spooled | A, additive | V2, additive | WF r84 A 50% / 55% / 33% / 35% |
| Strun Prime | Normal Attack | A, additive | V2, additive | WF r86 A 96% |
| Sybaris Prime | Normal Attack | A, additive | V2, additive | WF r88 A 85% / 75% |
| Vectis | Incarnon Form | A, additive | V2, additive | WF r92 A 60% / 43%§ |
| Vectis Prime | Normal Attack | A, additive | V2, additive | WF r91 A 78% / 64% |
| Vectis Prime | Incarnon Form | A, additive | V2, additive | WF r92 A 60% / 43%§ |
| Vondar | Primary | A, additive | V2, additive | WF r215 A 100%§ |
| Atomos | Normal Attack | A, additive | V2, additive | WF r238 A 55% / 35% |
| Bronco Prime | Normal Attack | A, additive | V2, additive | WF r246 A 63% / 76% / 49% |
| Dual Toxocyst | Normal Attack | A, additive | V2, additive | WF r252 A 60% / 56% |
| Furis | Normal Attack | A, additive | V2, additive | WF r254 A 42% / 26% |
| Lato Prime | Normal Attack | A, additive | V2, additive | WF r262 A 97% / 63% / 70% |
| Lato Vandal | Normal Attack | A, additive | V2, additive | WF r264 A 68% / 43% / 79% / 52% |
| Lex Prime | Normal Attack | A, additive | V2, additive | WF r266 A 90% / 64% |
| Sicarus Prime | Normal Attack | A, additive | V2, additive | WF r271 A 56% |
| Synoid Gammacor | Normal Attack | A, additive | V2, additive | WF r256 A 67% / 77% / 43% |
| Vasto Prime | Normal Attack | A, additive | V2, additive | WF r276 A 82% / 63% |
| Zylok Prime | Normal Attack | A, additive | V2, additive | WF r278 A 88% / 70% |
| Larkspur (Atmosphere) | Alt-Fire Projectile Impact | A, multiplicative | V2, multiplicative | WF r460 M 100% |
| Alternox Prime | Alt-Fire Damage over Time | A, none | V, additive, attached target only | WF r27 (note in column J) |

## 11. Hosts refused, and what is still unread

| Host | Message | What it would give |
|---|---|---|
| `doc-*-sheets.googleusercontent.com` (seen: `doc-00-0s`, `doc-04-c0`, `doc-0c-b0`, `doc-0o-1g`, `doc-0g-7g`) | "CONNECT tunnel failed, response 403"; proxy: "this session's network settings don't allow this host" | the original xlsx files, with the **cell notes** (the testers' explanations for Acceltra, Miter, Ballistica Prime, Pox, Angstrum, Scourge Prime and Sporelacer) and formulas. The host name changes per file, so a wildcard such as `*.googleusercontent.com` would be needed. The table data itself was readable without it |

Not tried: `forums.warframe.com` (one thread on the Tenet Detron, linked from RA31.1 I158) and Discord. Also on `docs.google.com` but outside this task, not read: the kitgun comparison and the kitgun and zaw guide cited on the wiki's Kitgun page, the sheets cited on Enemy Level Scaling and Blood Rush.

**Open points**

1. Everything measured dates from 2022 and April 2023, from one tester. PB22 and PB23 show the same number for 124 of the 175 attacks they share, which is what an unchanged game gives, but a copied value would look the same. The other 51 differ through critical hits, changed base damage or the progenitor bonus, so at least these were measured again.
2. The Incarnon forms, the 2023 to 2026 weapons and all Compression rows have no readings anywhere.
3. Who tested the WF entry for Gorgon's form is unknown (5.3).
4. The Scyotid's alternate fire: the sheet and the damage numbers point to two hits, 40 listed and 320 unlisted (4.2, 6). The weapon page says its damage takes no mods at all; a test should decide for the 40.
5. (added by verifier) The Ferrox throw: which of its two hits the calculator models (section 7).
6. (added by verifier) Primary Compression on arch-guns other than Morgha and Mausolon rests on no test after Update 45 that we can find.

- Verification: confirmed (2026-12-28): the open points follow from the sheets; the refused host was not tried again.

## Refuted during verification

| Statement in the first version | Why it is wrong |
|---|---|
| "one Compression row 'Last checked: u45.0'" | the note is a cell beside the table, merged over six rows and seven columns; the per-row information is the column "retested", with 19 ticks |
| "Acceltra: the keeper did not test it" (Compression) | the row is marked second-hand and also ticked "retested"; the sheet does not say who tested |
| Scyotid: the sheet and the wiki disagree or are ambiguous on the 320 hit | WF r302 is that hit (0 %, "320 unlisted base damage"); r301 is the listed 40 damage |
| "the pulsing hit while embedded gets nothing" (Ferrox) as the description of PB23 r52 and r54 | "pulsing" is not in the sheet. The hit has exactly the damage the module lists for the throw, so it is the listed attack that gets nothing |
| the extra factor in the Tenet Plinx reading is a "magazine bonus" | it is a hidden factor 10 on contact damage (WF r345) |
| AM22 Hitscan covers 14 attacks | 8 rows, 8 attacks |
| first-hand verdicts for the Ballistica, Rakta Ballistica, Gorgon and Prisma Gorgon forms, Tenet Quanta's cube, Gaze, Glaxion Vandal and the Larkspur beam | the file itself says they came from others, were not tested, or are not owned |
| Ghoulsaw finisher hits all get CO as if 2 | two of them get 8 (r60, r61) |

## Verification

Done on 2026-12-28 by a second agent with own scripts, without running the researcher's.

**Rebuilt by script**

- All 35 cached tabs parsed again (long tabs are split into several tables in the page source), with text colours and tick boxes. No file was missing; none was fetched again.
- The 428 rows of 4.3: 1,130 cell values compared with the sheets. Wrong values: 0. Wrong weapon: 0. Rows whose behaviour comparison differs from the researcher's: 0. Labels corrected: 8 (missing tab name), comparison cells: 3.
- Every attack match of PB23 checked against the base damage in the data module. All differences are progenitor bonuses, kitgun parts, charge factors or the thrown Ferrox pair.
- The additive, multiplicative or "nothing" reading of each of the 405 number pairs recomputed from the two numbers. No behaviour word contradicts its numbers once charge, zoom, progenitor and hidden factors are allowed for.
- Counts of 4.1, 5.1, 6.3 and 8, and the 251 rows of section 10.

**Read by eye:** the headers, legends, README, changelog and test guide of all lists; PB22 and PB23 completely (guns); WF *CO sheet* and both Compression tabs completely; RA38 to row 275; every row cited in 4.2, 5 and 6; both linked documents.

**New sources used:** the edit history of the wiki's Primary Compression page (revisions 2824829, 2827894, 2836597, 2836731, cached), and those of the Opticor, Opticor Vandal and Vondar pages (dates only).

**Not checked:** the cell notes (not in the web view), the melee readings one by one, the claims about our own spec in section 7, the test numbers of section 9, the scratch tabs, and whether any number is right in the game.
