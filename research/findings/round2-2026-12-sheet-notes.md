Status: draft

# Round 2, 2026-12-28: the cell notes in the community test spreadsheets

This adds the testers' cell notes, hidden tabs, hidden columns and formulas to `round2-2026-12-community-sheets.md` ("the sheets file" below), which was written from a web view that shows none of them. The codes PB22, PB23, RA, WF and AM22 and the notation (35→134, r12, A, M, N) are the ones defined there. RA31.1, RA31.2, RA32 and RA38 are the four tabs of RA. "CO" is the bonus "+X% damage per status type on the target".

## 1. Short answer

- All five spreadsheets downloaded as .xlsx; none was refused. They hold **300 cell notes**: PB22 35, PB23 57, RA 89, WF 112, AM22 7. All are in the appendix, word for word.
- **No note changes a result (adds, multiplies, nothing) that the sheets file recorded.** Several change how much weight a row carries, and three explain a disagreement away.
- **Notes with real numbers** exist for the Acceltra, Miter, Ballistica Prime, Scourge Prime, Pox (cloud) and Sporelacer (secondary). They add six readings to the ones on record. All fit the values we already have.
- **Scourge and Scourge Prime:** the second tester marked all four rows (primary fire and throw, both weapons) as retested. The sheets file did not know what that tick meant. The throw adding is now supported by two testers.
- **Acceltra, "two rockets":** both rows are also marked as retested, so they were not a slip. They have no numbers. Three extra readings in PB22 exclude 28 and fit 26.
- **Zylok pair, Incarnon explosion:** the wiki's row mixes two weapons. Its 776 is 700 (Zylok Prime) + 76 (the bonus of the normal Zylok). The formulas in two sheets give 500 / 730 for the Prime and 400 / 676 for the Zylok.
- **Despair, Incarnon form:** no disagreement. The 55 % is perk 1 (+50 damage), the 50 % is perk 2 (+60). The wiki lists only perk 2.
- **Castanas pair:** two notes say "Castanas and Talons are AoE only". That supports the wiki's 0 % and speaks against the tick.
- **No note exists** on Daikyu, Vondar, Scyotid, Gammacor or Lizzie, nor in the current Compression tab on Stahlta, Acceltra, Trumna, Shedu, Bubonico or any arch-gun except Mausolon.
- **New and not in our spec:** four PB23 notes say that a cloud or pulse hits the attached target **twice** per tick, once without CO and once with it (section 6).

## 2. Files

| Code | Title of the file | Id | Size (bytes) | Notes |
|---|---|---|---|---|
| PB22 | Copy of Galvanized Status Mods | `1KRUQMOOAFesMPfbjEs3DbCZoqfvFOUrvvoszWa6vyIE` | 1,178,740 | 35 |
| PB23 | Galvanized Mods April 2023 retest | `1FJ_RIEG2mlFGBQ__szeGoFM6azj23n0CqelBFO_MGGw` | 1,227,747 | 57 |
| RA | Galvanized GunCO on Projectiles - 32.2.10 edition | `1ryemX4Y2vWy9LjuJ355bWVNuBhzLaHTTFqPeTNto9RA` | 203,394 | 89 |
| WF | CO data sheet | `1VsEoCYhZmmPNgfqQksMnZFSFiTWaXDavulsghO-_QNE` | 319,833 | 112 |
| AM22 | Galvanized Status Mods | `1jFIcb4W_KeZ5glapDLgFasmcOt8tp_lcpId82UQSv2c` | 1,138,334 | 7 |

Saved in `research/external/cache/sheets/xlsx/<id>.xlsx`. The id of PB22 comes from the link in RA. All downloads answered 200 through `doc-*-sheets.googleusercontent.com`.

Notes per tab:

| File | Tabs with notes |
|---|---|
| PB22 | README 1, Primaries 14, Secondaries 15, Hitscan 5 |
| PB23 | Primaries 12, Secondaries 10, Melee Stance Test Weapons 1, Melee Stances sheet v2 3, EffectiveCOmults 1, Finishers Test Sheet 24, Finishers 2, Melee Stances (hidden tab) 4 |
| RA | 38.0.12 25, 32.2.10 21, 31.2.0 29, 31.1.7 14 (mostly the same notes carried over) |
| WF | CO sheet 79, Compression 9, Compression sheet (pre u43.0.5) 22, Changelog 1, How to test 1 |
| AM22 | README 1, Primaries 3, Secondaries 3 |

**Limits.** The files contain plain notes only. There are no threaded comments, and no note carries an author or a date. The files hold no "last edited" date (no document properties; the time stamps inside are those of the download). Whether the live sheets have comment threads that the export leaves out could not be checked.

## 3. How and when readings were taken

| Subject | What the note says | Where |
|---|---|---|
| Target, all of PB22 | "vs. Infested Chargers, typically non crit bodyshots" | Primaries I1, Secondaries I1, Hitscan G1 |
| Secondary hitscan rows of PB22 | the column says +165 %, "Magnum force on secondaries, in this case" | Hitscan H1 |
| Opticor, Opticor Vandal | "Full charge" | PB22 Hitscan G5, G6 |
| Javlok throw, Staticor (88→493) | "Fully charged"; "Fully charged shot" | PB22 Primaries I42, Secondaries I50 |
| Angstrum | "a fully charged shot with 1 round left in the chamber" | PB22 Secondaries I38 |
| Kuva Chakkhurr, Sepulcrum alt-fire | "Critical hit" | PB22 Primaries I46, Secondaries I46 |
| Buzlok beacon, Kompressa | 10 Viral stacks on the target, to reduce rounding error | PB22 Primaries I18, Secondaries I30 |
| Sonicor | fired "from pretty much *inside* the charger"; the bonus does not apply there or from a short distance | PB22 Secondaries I47 |
| Kuva Bramma, Tenet Arca Plasmor, Kuva Seer, Kuva Kohm | expected value adjusted for "missing Tenet/Kuva bonus" | PB22 Primaries K44, K104, Secondaries K58, Hitscan I3 |
| Cedo | expected value includes its own 60 % per status | PB22 K21, L21; PB23 E31 |
| Sporothrix, 2.7x zoom | the 1.5x shot combo applies at once when scoped | PB23 D121 |
| Miter, Ballistica Prime | the doubled charge damage was "verified vs object health Nullifier Bubbles" | PB22 Primaries O57, Secondaries O9 |

**The tick column "Check" in RA is explained by a note** (the sheets file, section 2, says it is not):

- RA31.2 G1: "This marks what has been retested between 31.1.7 and 32.0.12. This validates all notes on a weapon too, such as if falloff is still the same."
- RA32 A1 and RA38 A1: the same text, "between 32.2.10 and Citrine".

The version ranges are only roughly right. RA31.2 also has ticks on the Tenet Ferrox and Tenet Plinx, which its own changelog adds under "32.2"; RA32 has ticks on Cinta, Prisma Lenz and Incarnon forms, added under "33.0.0". So read a tick as "tested by Rainy after 31.1.7" and "after 32.2.10". RA38 has no tick at all, so it shows no retest.

| Tab | Rows ticked |
|---|---|
| RA31.2 (26) | Afentis shot and throw; Ferrox and Tenet Ferrox throw; Javlok shot and throw; **Scourge shot and throw; Scourge Prime shot and throw**; Alternox shot, pulses, alt-fire; Bubonico both fires; Phantasma Prime bomb and bomblets; Aegrit; Azima turret; Hystrix Prime, four quills; Tenet Plinx alt-fire; Tatsu and Tatsu Prime souls |
| RA32 (17) | **Acceltra blue and red rocket**; Latron, **Torid**, Soma, Furis and Kunai Incarnon forms; Cinta, three shots; Prisma Lenz; Trumna hitscan explosion; Kuva Zarr bomblets; Ack & Brunt Incarnon axes; Corufell heavy; Edun throw; Syam heavy wave |

**Hints in the data about the date of PB23.** Its hidden tab "Weapons Data" ends with weapons of Hotfix 32.0.9 (2022-10-05). The game data under the readings is therefore from after that date, which agrees with the title "April 2023". No formula fills the "Observed" columns of PB22 and PB23; all readings are typed in.

## 4. Notes that mark a row as second-hand, uncertain, bugged or changed

| Row | Note | Where |
|---|---|---|
| Every row in gold text, RA | "Based on sources that aren't myself. (Probably Prof_Blocks)" | RA C1 or B1 of each tab |
| Every row in gold text, WF *CO sheet* | "Based on sources that aren't myself. (Some entries remain verified by Prof_Blocks, newer gold entries are people within WFCD (probably jak or jake))" | WF *CO sheet* B1 |
| Every row in gold text, WF *Compression* | "(probably people within WFCD (probably jak or jake))" | WF *Compression* C1 |
| All "100 %" factors | "100% values can and are rounded by a percentage or two" | WF *CO sheet* C2, RA D2 |
| Arbucep (gold) | "This weapon gave the tester PTSD, it is very annoying to get a straight answer out of it." | RA38 C6 |
| Astilla (gold) | Rainy on the other tester's value: "Probably more credible than mine." | RA31.1 I13 |
| Sporelacer (secondary) bomblets | "Assumed bomblet damage is ~1/10 of normal contact dmg." This concerns the single-target column only; the 9→166 of PB22 is a reading | RA31.2 F157, RA32 F207, RA38 F236, WF E312 |
| Kuva and Tenet weapons, "now include progenitor bonus" | "Likely all Lich weapons do, these ones were tested": Kuva Chakkhurr, Drakgoon, Zarr, Tenet Detron, Tetra, Agendus | WF AA141, RA38 N99, RA32 N72, RA31.2 K46 |
| Kuva Bramma arrow and bomblets, Kuva Zarr bomblets: progenitor bonus in the CO part | "Not Tested", note "Likely full" | RA31.2 E72, E73, E132 (hidden column) |
| Tenet Detron | "caused by a single line that says it should shoot CannonProjectileMS (base detron ms) instead of CrpBEDetronProjectileMS" | WF F320 |
| Tenet Diplos 35→213 | put down to rounding; the game shows 38 unmodded, the sheet 35 | PB23 Secondaries D73 |
| Exalted Blade waves | "Multiplicative on wave projectiles, % number not properly representative" | PB23 *EffectiveCOmults* A59 |
| Compression of Mausolon | 100 % while aiming, 444 % when aiming during the alt-fire | WF *Compression* D30 |

A reading of the last-but-one row: the wiki's stance table prints 122 % to 130 % for the Exalted Blade from this tab. The author says these numbers do not mean what the column says. WF and Rainy list the light waves as adding 200 % and the heavy waves as multiplying (WF r426, r427), which is a different claim from "multiplicative". Not resolved here.

## 5. The weapons the earlier agents named

| Weapon | What the note says | What it means for us |
|---|---|---|
| **Acceltra** (PB22 Primaries O2) | first guess: base 10; then "Re-checking with GA alone hit for 77 with 2 status"; "Re-tested with 4 procs: 35 + (26 x 3.2) = 118.2 (118 observed)"; "the base damage listed in the arsenal is 26 (which chargers are neutral to, so there's a hidden multiplier somewhere that only regular base damage knows about"; "Final test, with Serration + Heavy Caliber and GA with 4 procs: 35 x (2.65 + 1.65) + (26 x 3.2) = 233.7 / 234 observed" | Three more readings (77, 118, 234) next to the 134. 26 predicts 76.6, 118.2, 233.7. A base of 28 predicts 79.8, 124.6, 240.1 and is excluded. It adds to Serration and Heavy Caliber |
| **Miter**, charged (PB22 O57; PB23 D73) | "actually gain a 2x multiplier on the Arsenal listed damage"; "Formula is effectively (500 * base damage) + (200 * GalvCO damage)"; "The hidden multiplier is present even on minimally charged shots" | Confirms 200 of 500 = 40 % (wiki and spec row 51 already hold the doubled values). 609 × (2.65 + 0.4 × 1.6) = 2003.6 against 2005 read |
| **Ballistica Prime**, charged (PB22 O9; PB23 C14) | the same doubling; "166 x 3.2 + (46 x 2.4 x 2) = 752, which is close enough to 742" | Adds, on the uncharged damage, doubled. The reading itself gives 53 %, between the wiki's 50 % and the note's 55 %; the difference in total damage is under 2 % |
| **Pox**, cloud (PB22 A37, O37; PB23 C59, D59) | "Only works on targets hit by the main spore"; "20 x 3.2 + (50 x 2.4) = 184"; two instances, see section 6 | Exact match with 250 % of 20 |
| **Angstrum** (PB22 O38; PB23 C8) | "The individual damage of each rocket (both the impact and explosion) is multiplied based on a combination of the total number of rockets currently loaded, *and* the charge percentage": 3 rockets deal 3x each, 5 rockets 5x each; "(This is very likely all unintended behaviour)"; the bonus applies "properly to the impact across all charge ranges" | CO unchanged: adds, 100 %. The multiplier per rocket is **not in our spec** (06, EC-06-44, covers only its charge time). State of Update 31.1.0; later lists say only "Same for 1/3 and 3/3 charge" (RA38 r197) |
| **Scourge Prime**, throw (PB22 O94) | "Quick shot" 200, rising to just under 400; full charge 300 doubled; "581 x 2.65 + (200 x 1.6 x 2) = 2179.65"; the normal Scourge has the same base for both, "so it manages to scale properly" | Explains the 67 % of 2022. The charge levels were later removed (RA38 N83), and PB23 reads 194→823, 100 %. Adds in every case |
| **Sporelacer**, secondary (PB22 O65; PB23 D67) | grip Haymaker, base 261: 398 with 3 stacks and 2 procs; "261 x 3.2 + (57 x 2.4) = 972 (972 observed)"; 4 procs "1109 observed"; with Magnum Force "1539 observed"; "Appears to scale based on the 'default' (unmodified by Grips) damage value" | Three more readings. The base is a fixed 57 for every grip, as in our spec (row 136). The **63 % printed in the sheets is true for one grip only** (57 of about 91); for the grip that was read it is 57 / 261 = 22 % |

Sporelacer (primary) and Tombfinger have only notes that give the order of the grips for the single-target column.

## 6. New information about damage, not about CO

1. **Attached clouds and pulses hit twice.** PB23 Primaries C9 (Alternox pulses), C76 (Mutalist Cernos cloud, both shots), C137 (Torid cloud), Secondaries C59 (Pox cloud): "The DoT spawns 2 instances / An AoE effect that behaves normally (unaffected by GalvCO) / An additional DoT on the target the grenade is attached to which is affected by GalvCO". Mutalist Cernos adds "(negated by punchthrough)". If this still holds, the attached target takes two hits at every tick, one with and one without CO. Our spec (04 §2.13, rule D5) has one tick, with CO. One tester, April 2023; no other sheet mentions a second tick. **Needs a test**; it doubles the cloud damage on that target.
2. **Damage rises with charge up to 2x**, also at the smallest charge: Miter, Ballistica Prime, Epitaph, Staticor (PB23 D73, C14, C35, C69). This bears on OQ-607, which assumes no value in between.
3. **Angstrum:** each rocket is multiplied by the number of rockets fired (section 5).
4. **Tenet Plinx, alt-fire:** 10x the listed damage on contact "likely due to charging 10 ammo into the shot", 2x on the explosion, and magazine size multiplies both (PB23 C57). The first version of the sheets file called this a magazine bonus; the tester has the same guess.
5. **Ferrox and Tenet Ferrox, throw** (PB23 C52 to C55). This answers open point 5 of the sheets file. The hit with the listed damage falls on "an enemy that it sticks to" and gets no CO. The unlisted hit of 150 (Tenet: 200) falls on "any enemy the spear hits" and adds.
6. **Javlok, throw:** "Full-magazine throw has +360 explosion damage." (WF E19, RA38 F36)
7. **Corinth pair, air burst:** "Contact damage will disarm explosion." (WF E140, E141)
8. **Finishers** (PB23 *Finishers Test Sheet* A815, A845): Desert Wind and Valkyr's Talons have a stealth bonus of 4x instead of 8x, added to the critical multiplier (1 + 3 + 3.5 = 7.5x). The Talons have +300 % finisher damage, added to Finishing Touch; neither applies to the CO part. Gunblade front finishers use the damage of one shot as base; Stropha uses 800 instead of the listed 700 (D904, D914, D924, D934, D944).

## 7. What the notes change in the sheets file

### 7.1 Rows

| Weapon | Attack | What the file says | What the note says | Consequence |
|---|---|---|---|---|
| Scourge | throw | adds; reading by one tester, other lists treated as copies | retested by Rainy (RA31.2 r14 ticked, G1); the row was never gold, not even in RA31.1 (r71) | evidence rises to a reading plus a marked retest by a second tester. The conflict with the wiki remains, the wiki side is weaker |
| Scourge Prime | throw | the same | RA31.2 r16 ticked; PB22 O94 explains the old 67 % | the same |
| Scourge, Scourge Prime | primary fire | multiplies, reading | RA31.2 r13, r15 ticked | second tester, same result |
| Acceltra | rocket impact | base 26 by one reading, seen twice; two rockets "in one tab only", dropped later | three more readings (PB22 O2); both rockets ticked (RA32 r5, r6) | result unchanged and stronger. The two rockets are a first-hand verdict without numbers, not a slip. It dates from between 2023-02-07 (version 32.2.10) and 2023-07-29 (first wiki revision with it), so it may be later than PB23. The readings contradict its 28, and both newer lists (RA38, WF) return to one rocket on 26 |
| Acceltra | rocket impact | RA38: "80 %, but its note says 26" | the cell still holds the old formula `=28/35` | the 80 % is a leftover; the text (26) is the later statement. The disagreement (4.2, 26) falls away |
| Zylok Prime | Incarnon explosion | 90 % on the wiki against 68.49 % | WF E279 is computed as `500*2/(500+700+30*2)`; bonus 30, base 500 | see 8. The wiki's 776 is 700 + 76, and 76 is the bonus of the other Zylok |
| Zylok | Incarnon explosion | 59 %, "Based on 400 damage" | RA38 D213 is `=400/676`, that is 600 + 76 | agrees exactly with the data module (400 direct, 600 explosion) and the +76 on the Genesis page |
| Zylok Prime | both | RA has no value | "Not Owned" (RA32 r186, RA38 r210, r211) | the Prime value is WF's own, first listed for U39.1.3 |
| Despair | Incarnon form | wiki "100 % or 50 %" against 55 % or 50 % | WF C251: "Fatal Affliction / Stalker's Vendetta"; formulas 60/(60+50), 60/(60+60) | no disagreement: same rule, base 60 without the flat bonus. The wiki leaves out perk 1. RA's 54 % / 35 % uses older numbers (58) |
| Opticor, Opticor Vandal | charged direct hit | 100 % by reading; WF row for the Vandal second-hand | "Full charge" (PB22 G5, G6) | certain that the reading is of the charged shot. The Vandal has a first-hand reading whatever WF's gold mark says |
| Castanas, Sancti Castanas | all | "nothing", the tick and the 0 % both without a source | "Castanas and Talons are AoE only." (RA all tabs, WF A293) | supports 0 %: no contact hit that could take CO. A statement by two list keepers, no reading |
| Sporelacer (secondary) | normal attack | additive, 63 % | fixed 57 for all grips (three more readings) | store the 57, never the 63 %. Our spec does |
| Azima turret; Cinta (3 shots); Prisma Lenz; Latron, Soma, Furis, Kunai and Torid Incarnon forms; Kuva Zarr bomblets | | verdict without a version | ticked "retested" (section 3) | first-hand verdict, after 31.1.7 (Azima) or 32.2.10 (the others). Still no numbers |
| Kuva Bramma, Kuva Zarr | bomblets | numbers read in 31.1.0 | progenitor share "Not Tested", "Likely full" | whether the progenitor bonus of the main shot goes into the bomblets' CO is open |
| Arbucep | all six shots | multiplies, RA38 second-hand | hard to test, see section 4 | keep, with low confidence |
| Ferrox, Tenet Ferrox | throw | two hits, open which is which | see 6, point 5 | open point 5 answered |

### 7.2 Percentages with several values

The sheets file copies cells such as "80% / 63% / 71%" for genesis Incarnon weapons without saying what each number belongs to. 49 notes in column C of the WF *CO sheet* name the perk of each value (appendix, WF, C53 to C279). All are of the form base / (base + flat bonus), so our spec needs only the rule "flat Incarnon damage is left out of the CO base".

### 7.3 The cases still in conflict, one by one

| Case | Note found? | Result |
|---|---|---|
| Opticor, Opticor Vandal charged shot | yes, "Full charge" | 100 % stands |
| Daikyu | **no note in any sheet** | the two readings (755→3207; 755→6416 critical) stand alone; 100 % |
| Scourge, Scourge Prime | yes | throw adds, primary fire multiplies |
| Zylok pair, Incarnon explosion | only perk names; the formulas decide | direct hit's base: 500 and 400 |
| Despair Incarnon | yes, perk names | no conflict |
| Acceltra, base and two rockets | yes, long | base 26, one behaviour |
| Vondar | no note; both rows are gold | stays second-hand, "probably jak or jake" |
| Scyotid | no note; rows not gold | WF's own verdict: 40 hit adds, 320 grab gets nothing |
| Castanas pair | yes, "AoE only" | none |
| Compression: Stahlta alt-fire | no note; ticked, not gold | unchanged: 100 %, multiplies |
| Compression: Acceltra | no note; ticked and gold | unchanged: retested, tester not named |
| Compression: arch-guns | only Mausolon | the empty rows stay empty: no test |
| Compression: Trumna | no note in the current tab. 127 % is the formula (1.6 + 6) / 6 | computed from the two radii. Ticked, but older than the wiki's "bugged" |
| Compression: Shedu, Bubonico | no note, not ticked | nothing against the newer wiki entry "bugged" |

The notes on the headers of the *Compression* tab define its words. "Snapshot": the radius of the current firing mode, "depending on ads state when fired". "Stolen": "able to use another firing mode's radius". "Merged": "Uses bonuses from multiple firing modes". General rule (E2): "seems to be entirely true, hitscan weapons have it add to damage%, while projectile weapons have compression be a unique multiplier". The older tab's notes describe the merged radii of the first days of U43 and are marked as out of date by the file itself.

## 8. Defaults to reconsider, from the notes alone

| Weapon, attack | Now | Proposal | Evidence |
|---|---|---|---|
| Scourge and Scourge Prime, throw | multiplies (wiki catalogue) | **adds, 100 %** | PB22 r92, PB23 r113, r115 (readings); RA31.2 r14, r16 (retested by a second tester). The wiki row cites these lists |
| Opticor and Opticor Vandal, charged direct hit | 50 % (weapon pages) | **100 %** | PB22 Hitscan r5, r6 with "Full charge"; WF r167. The weapon pages show no test |
| Zylok Prime, Incarnon explosion | 0.90 (700 of 776) | **base 500 of 730 = 0.685** (0.714 without Evolution II) | WF r279, How to test r48 to r51. The wiki row mixes two weapons |
| Zylok, Incarnon explosion | 0.90, same row | **base 400 of 676 = 0.592** (0.667 without Evolution II) | RA38 r213 |
| Daikyu, charged | uncharged base (checklist) | 100 %, from the readings; no note adds to it | PB22 r28, PB23 r40 |

The Zylok change also matches the rule our spec uses for every other hitscan explosion (04, D4: the base of the direct hit).

**Keep as they are:** Acceltra 26 of 35 adding; Castanas pair none; Sporelacer secondary fixed 57; Despair 60 without flat bonus; Vondar alternate fire none (second-hand sheet row against the page, neither with a test); Scyotid; all Compression rows.

**Not a default yet, but worth an in-game test:** the second tick of attached clouds (6, point 1), Angstrum's multiplier per rocket (6, point 3), Exalted Blade waves (section 4).

## 9. What the web view had hidden

- **Visible tabs: nothing missed.** Every text cell of every visible tab (about 26,000 of more than three characters) was looked up in the saved web pages. One label in a hidden column of a scratch tab was the only one missing. Numbers were not compared again.
- **Seven hidden tabs in PB23**, not mentioned in the sheets file:

| Hidden tab | Content | Use |
|---|---|---|
| Weapons Data (725 rows), Melee Data (289) | copy of the wiki's weapon data, up to 32.0.9 and 31.3 | dates the base values; old data, do not use |
| Primaries Filter, Secondaries Filter, Melees Filter | excerpts that feed the visible tabs | none |
| Stances CSV Export | the same readings as *Melee Stances sheet v2* | easier to parse |
| Melee Stances | first version of the stance test, 4 notes | superseded by v2 |

- **Hidden columns in PB23** (Primaries and Secondaries V, Y to AM): the arithmetic behind "Expected". Each damage type is rounded to 1/16 of the base damage, then multiplied for the Infested Charger: Slash 1.25, Heat 1.25, Gas 1.75, Radiation 0.5, Viral 0.5, all others 1. "Expected" is always the additive result, times the critical multiplier if the hit was critical.
- **Hidden column E in RA31.2, "Progenitor Math"**: whether the progenitor bonus goes into the CO part. "Full" for 17 rows (Tenet Arca Plasmor, Kuva Chakkhurr, both Kuva Drakgoon shots, both Tenet Tetra attacks, Tenet Envoy, Kuva Tonkor, Kuva Zarr shot and barrage, Tenet Detron, both Tenet Diplos modes, Kuva Seer, Tenet Spirex, Tenet Agendus, Tenet Grigori); "Not Tested" for Kuva Bramma (arrow, bomblets) and the Kuva Zarr bomblets. PB23 r66 later read the Bramma's arrow with the bonus included.
- **Formulas**, which decide the Acceltra (RA38 D25), Zylok (RA38 D212, D213; WF E279), Despair and Trumna cases above.
- Hidden rows: none. Dates in cells: only the release dates in the two data tabs.

## Appendix: all 300 notes

Extracted by script. Line breaks are shown as " / ". Notes with the same text in one file are joined; the cell list gives every place. The text is by the sheet authors, quoted as data. In the RA file the tab is given by its version number. In the melee and finisher tabs the row column gives the nearest weapon or stance heading above the cell. AA to AB cells of the WF *Compression* tab are a stray copy of a changelog.

### PB22: 35 notes, 26 different texts

| Cell | Row (weapon, attack or header) | Note |
|---|---|---|
| README B17 | Another "exception" is the AoE at the end of beams such as I | I believe the reason for this is that they are not truly AoE, just the hitbox being expanded. / This is just a hypothesis however. |
| Primaries F1; Secondaries F1 | header "Works" | Note that this column is not true in the fullest sense. / Galvanized Status mods do not truely work correctly on any projectile weapon. / A better description would be "worth using on this weapon?" |
| Primaries I1; Secondaries I1; Hitscan G1 | header Unmodded damage | vs. Infested Chargers, typically non crit bodyshots |
| Primaries O2 | Acceltra (remarks) | Appears to be following a formula based on the pre-31.1.0 "Scales off of" value of 10, matching: / 35 x 2.65 + (10 x 2.65 x 1.6) = 135.15 / It appears to be the *only* weapon that does this / Edit: Re-checking with GA alone hit for 77 with 2 status, matching: / 35 + (10 x 2.65 x 1.6) = 77.4, so it's likely scaling off of 26 / 35 + (26 x 1.6) = 76.6 / Re-tested with 4 procs: / 35 + (26 x 3.2) = 118.2 (118 observed) / Scratch that - the base damage listed in the arsenal is 26 (which chargers are neutral to, so there's a hidden multiplier somewhere that only regular base damage knows about / Final test, with Serration + Heavy Caliber and GA with 4 procs: / 35 x (2.65 + 1.65) + (26 x 3.2) = 233.7 / 234 observed / Well that's that then |
| Primaries I18 | Buzlok (Alt Fire) (Unmodded damage) | 10 stacks Viral primer, to reduce the deviation from quantization/rounding stuff |
| Primaries K21; Primaries L21 | Cedo (Alt Fire) (Expected with +165% dmg and Galv); Cedo (Alt Fire) (Expected if double dip) | Modified to include Cedo's innate CO effect |
| Primaries I42 | Javlok (Alt Fire) (Unmodded damage) | Fully charged |
| Primaries K44; Primaries K104; Secondaries K58; Hitscan I3 | Kuva Bramma (Expected with +165% dmg and Galv); Tenet Arca Plasmor (Expected with +165% dmg and Galv); Kuva Seer (Expected with +220% dmg and Galv); Kuva Kohm (Expected with +165% dmg and Galv) | Modified formula to acccount for missing Tenet/Kuva bonus in calculation, when determining expected values |
| Primaries I46; Secondaries I46 | Kuva Chakkhurr (Unmodded damage); Sepulcrum (Alt-Fire) (Unmodded damage) | Critical hit |
| Primaries O57 | Miter (remarks) | Charged shots of Miter (and Ballistica Prime) actually gain a 2x multiplier on the Arsenal listed damage (verified vs object health Nullifier Bubbles) / This 2x multiplier appears to be added to the bonus damage from GA, which is also multiplied by 2 / (following numbers vs. Infested Chargers) / 609 x 2.65 + (118 x 1.6 x 2) = 1991.45, which is close enough to 2005 / As such, Miter's fully charged shot likely scales based on the minimum uncharged shot damage |
| Primaries A63 | Mutalist Cernos Cloud (Uncharged) (Weapon) | Only work on targets hit by the "real" arrow |
| Primaries O94 | Scourge Prime (Alt Fire) (remarks) | Unlike its vanilla variant, Scourge Prime's throw appears to function more like the Miter/Ballistica Prime / "Quick shot" starts at base 200 and scales up to just shy of 400 at ~99% charged / Fully charged shot takes the base charged throw damage of 300, and doubles it / Galvanized Aptitude appears to scale the charged throw based on the "Quick shot" base damage, which then also gets doubled in the final damage / 581 x 2.65 + (200 x 1.6 x 2) = 2179.65 / Scourge has the same listed base damage for "Quick shot" and "Charged shot" (150 and 150), and also doubles (to 300) at full charge, but has no difference in base damage between the two throw levels, so it manages to scale properly |
| Primaries A113 | Torid Cloud (Weapon) | Only works on the target hit by the main spore |
| Secondaries O9 | Ballistica Prime (Charged) (remarks) | Charged shots of Ballistica Prime (and Miter) actually gain a 2x multiplier on the Arsenal listed damage (verified vs object health Nullifier Bubbles) / This 2x multiplier appears to be added to the bonus damage from GS, which is also multiplied by 2 / (following numbers vs. Infested Chargers) / 166 x 3.2 + (46 x 2.4 x 2) = 752, which is close enough to 742 / As such, Ballistica Prime's fully charged shot likely scales based on the minimum uncharged shot damage |
| Secondaries I30 | Kompressa (Unmodded damage) | Damage values with 10 Viral stacks from Kompressa itself |
| Secondaries N30 | Kompressa (Check) | Rounding skewed the result a bit, but it's still within anticipated range |
| Secondaries A37 | Pox (Cloud) (Weapon) | Only works on targets hit by the main spore |
| Secondaries O37 | Pox (Cloud) (remarks) | Same as before, only works on targets hit by the main projectile / The damage of the cloud appears to scale with the unmodded damage of the throw / 20 x 3.2 + (50 x 2.4) = 184 / not as "WTF" as Mutalist Cernos, as the damage difference between the main projectile and the cloud isn't as big, but I'm still putting it in the same category |
| Secondaries I38 | Angstrum (Unmodded damage) | Specifically a fully charged shot with 1 round left in the chamber - I'll explain why later |
| Secondaries O38 | Angstrum (remarks) | Angstrum is quite special / The basics: it can fire up to its entire magazine worth in rockets, based on the amount charged / Clicking once fires a single rocket when it reaches the needed charge / Holding until it fires fires the entire magazine / Releasing partially charged fires part of the magazine, equivalent to the amount charged, e.g. for a 3 round magazine, releasing between 33% and 65% fires 1 rocket, and between 66% and 99% fires 2 rockets. / Now for the fun part / The individual damage of each rocket (both the impact and explosion) is multiplied based on a combination of the total number of rockets currently loaded, *and* the charge percentage. / For example, with 3 rockets in the magazine: / - at exactly 33% charge (the game goes slightly over by default), it fires 1 rocket at 1x damage / - up to 65% charge, it fires 1 rocket at up to ~1.95x damage / - at exactly 66% charge, it fires 2 rockets at 2x damage each / - up to 99% charge, it fires 3 rockets at up to ~2.97x damage each / - at 100% charge, it fires 3 rockets at 3x damage each / This scales with magazine mods, so with 5 rockets (Primed Slip Magazine), it fires up to 5 rockets at 5x damage each. / Multishot mods apply normally after this (e.g. +100% multishot would give 10 rockets at 5x damage each) / As rockets are fired and the amount in the magazine goes down, the multiplier changes accordingly / (This is very likely all unintended behaviour) / As far as the Galvanized Shot is concerned though, the damage increase appears to apply properly to the impact across all charge ranges, increasing it as expected. |
| Secondaries I47 | Sonicor (Unmodded damage) | Fired from pretty much *inside* the charger, due to the 0 falloff starting point on the projectile impact damage (with PT fitted) / Without PT fitted it has to be fired from a short distance or it doesn't appear to hit / The damage increase does not seem to apply in either case |
| Secondaries I50 | Staticor (Unmodded damage) | Fully charged shot |
| Secondaries A54 | Tysis (Weapon) | Does not work on the dart's Corrosive DoT |
| Secondaries O65 | Sporelacer (remarks) | "Acceltra is the only weapon that does this" / So I fired the Sporelacer at an Infested Charger and got the listed base value of 261 (as chargers are neutral to Impact damage) / With 3 stacks of Galvanized Shot and 2 procs, I got 398 / 398 - 261 = 137 / 137 / 2.4 = 57 (damage gained per 1x of GS bonus) / 261 x 3.2 + (57 x 2.4) = 972 (972 observed) / Second test, with 4 procs: / 261 x 3.2 + (57 x 4.8) = 1108.8 / 1109 observed / Final test with Magnum force as well: / 261 x (3.2 + 1.65) + (57 x 4.8) = 1539.45 / 1539 observed |
| Hitscan H1 | header Expected with +165% dmg | Magnum force on secondaries, in this case |
| Hitscan G5; Hitscan G6 | Opticor (Unmodded damage); Opticor Vandal (Unmodded damage) | Full charge |

### PB23: 57 notes, 47 different texts

| Cell | Row (weapon, attack or header) | Note |
|---|---|---|
| Primaries C9 | Alternox, Orb DoT (Attack Name) | The DoT spawns 2 instances / An AoE effect that behaves normally (unaffected by GalvCO) / An additional DoT on the target the orb is attached to which is affected by GalvCO |
| Primaries E31 | Cedo, Alt-Fire Glaive (Expected Damage vs Infested Char) | Modified to account for Cedo's 60% "Condition-Overload" effect (120% at 2 staus procs) |
| Primaries C52; Primaries C54 | Ferrox, Spear Throw Embed Hit (Attack Name); Tenet Ferrox, Spear Throw Embed Hit (Attack Name) | The damage the Ferrox throw deals to an enemy that it sticks to, uses the damage listed in the arsenal |
| Primaries C53 | Ferrox, Spear Throw Additional Hit (Attack Name) | Damage the Ferrox throw deals to any enemy the spear hits / Stats appear to match Scourge's throw damage |
| Primaries C55 | Tenet Ferrox, Spear Throw Additional Hit (Attack Name) | Damage the Ferrox throw deals to any enemy the spear hits / Stats appear to match Scourge Prime's throw damage |
| Primaries W65 | Komorex, 3.5x Zoom (Base Damage) | Cell modified to original base damage |
| Primaries D73 | Miter, Charged Shot (Galvanized Damage Bonus Behaviou) | Gains up to a 2x "hidden" multiplier, based on charge amount / Formula is effectively (500 * base damage) + (200 * GalvCO damage) / The hidden multiplier is present even on minimally charged shots, which is why the observed uncharged shot value is slightly higher than expected |
| Primaries C76 | Mutalist Cernos, Uncharged Shot DoT Cloud (Attack Name) | In both cases, the DoT spawns 2 instances / An AoE effect that behaves normally (unaffected by GalvCO) / An additional DoT on the target the Arrow is embeded to (negated by punchthrough), which is affected by GalvCO |
| Primaries D77 | Mutalist Cernos, Charged Shot DoT Cloud (Galvanized Damage Bonus Behaviou) | GalvCO uses the 205 base damage of the uncharged shot |
| Primaries D121 | Sporothrix, 2.7x Zoom (Galvanized Damage Bonus Behaviou) | 1.5x shot combo (at 1 hit) applies immediately on the first shot when scoped |
| Primaries C137 | Torid, DoT Cloud (Attack Name) | The DoT spawns 2 instances / An AoE effect that behaves normally (unaffected by GalvCO) / An additional DoT on the target the grenade is attached to which is affected by GalvCO |
| Secondaries C8 | Angstrum, Single Rocket Impact (Attack Name) | Angstrum has a hidden multiplier based on charge amout |
| Secondaries C14 | Ballistica Prime, Normal Shot (Attack Name) | Scales up to 2x damage based on charge amount (hidden multiplier) |
| Secondaries C35 | Epitaph, Charged Shot (Attack Name) | Gains up to 2x "hidden" multiplier based on charge amount |
| Secondaries C57 | Tenet Plinx, Alt Fire Impact (Attack Name) | Deals 10x the arsenal listed damage on impact, likely due to charging 10 ammo into the shot / On a related note, the AoE deals 2x the listed damage, likely the same "hidden" 2x multiplier other weapons have / Magazine capacity applies an additional multiplier to both (which does make sense) |
| Secondaries C59 | Pox, DoT Cloud (Attack Name) | The DoT spawns 2 instances / An AoE effect that behaves normally (unaffected by GalvCO) / An additional DoT on the target the spore sac is attached to which is affected by GalvCO |
| Secondaries D59 | Pox, DoT Cloud (Galvanized Damage Bonus Behaviou) | Scales off of the contact base damage (50) instead of the cloud damage (20) |
| Secondaries D67 | Sporelacer (Secondary), Normal Attack (Galvanized Damage Bonus Behaviou) | Appears to scale based on the "default" (unmodified by Grips) damage value of the Sporelacer chamber |
| Secondaries C69 | Staticor, Uncharged Projectile (Attack Name) | Gains up to a 2x "hidden" multiplier based on charge amount, adds some bonus damage even when charged minimally |
| Secondaries D73 | Tenet Diplos, Normal Attack (Galvanized Damage Bonus Behaviou) | I'm gonna put this one down to rounding differences in game vs this spreadsheet, as the unmodded base damage observed in game is 38, vs 35 on sheet |
| Secondaries C79 | Tysis, Normal Attack (Attack Name) | Tysis' extra 2 DoT hits are unaffected |
| Melee Stance Test Weapons W35 | 21.875 | No slash boost for overguard |
| Melee Stances sheet v2 R1328 | Machete, Sundering Weave: 738.0 | Seemingly very small hitbox |
| Melee Stances sheet v2 I1521 | Sword and Shield, Eleventh Storm: 377.0 | Tiny hitbox? |
| Melee Stances sheet v2 C2640 | Exalted Blade, Exalted Blade: Wave (99.5%) | To account for marginal falloff, on point blank hits |
| EffectiveCOmults A59 | Exalted Blade | Multiplicative on wave projectiles, % number not properly representative (as the code is comparing the damage added as though it was standard +% damage, not total mult) |
| Finishers Test Sheet D244 | Redeemer, Leaper, Front Finisher | Look into other gunblades later / Update: Gunblade frontal finisher tests at bottom of this sheet |
| Finishers Test Sheet D388 | Machete, Charger, Rear Finisher (Stealth ver.) | Has a different animation to the non-stealth finisher |
| Finishers Test Sheet D436 | Ninkondi, Tar Mutalist Moa, Rear Finisher | Has 2 different animations, seemingly played at random (not tied to stealth/non-stealth) / Both have 1 hit at the end, so no damage difference |
| Finishers Test Sheet D466; Finishers Test Sheet D586; Finishers Test Sheet D646; Finishers Test Sheet D736; Finishers Test Sheet D864 | Tonbo, Tar Mutalist Moa, Rear Finisher; MK-1 Bo, Tar Mutalist Moa, Rear Finisher; Silva & Aegis, Tar Mutalist Moa, Rear Finisher; Kronen, Tar Mutalist Moa, Rear Finisher; Valkyr Prime Talons, Charger, Rear Finisher | Finisher openers do not work (tried Rest, Naramon's Sling Stun, Bronco's Dizzying Rounds) |
| Finishers Test Sheet D492 | Destreza Prime, Leaper, Rear Finisher (Stealth ver.) | Rapier stealth finishers don't have the forced slash proc |
| Finishers Test Sheet D624 | Skana, Charger, Rear Finisher | Visually misses lmao (doesn't play the hit sound either) |
| Finishers Test Sheet D628 | Skana, Charger, Rear Finisher (Stealth ver.) | Different finisher anim for stealth ver, same as Machete (this one does visually hit properly :P) |
| Finishers Test Sheet D706 | Quassus, Tar Mutalist Moa, Rear Finisher | Has 2 different animations, seemingly tied to stealth/non-stealth / No difference in multipliers |
| Finishers Test Sheet D714 | Quassus, Charger, Rear Finisher | Seemingly uses same animation as Swords, including the wonky offset causing it to visually miss |
| Finishers Test Sheet D718 | Quassus, Charger, Rear Finisher (Stealth ver.) | Can't actually perform stealth finishers (vs paused AI) - this is the only case that I've noticed, but I haven't been looking for it |
| Finishers Test Sheet A815 | Desert Wind Prime, Leaper, Desert Wind Prime | Desert Wind has a 4x stealth bonus instead of 8x, applied to both finishers and regular attacks / This is in addition to the critical multiplier (same as the normal stealth bonus), as per the wiki (e.g. 1 + 3x + 3.5 = 7.5x, with 3.5x crit damage) / Also of note, activating an Exalted weapon while enemies with Paused AI are active will result in the stealth melee multiplier not being disabled (The same happens with normal melee when using the arsenal (and modifying something) after spawning the Paused AI) |
| Finishers Test Sheet B817 | Desert Wind Prime, Leaper, 3.5 | Shards |
| Finishers Test Sheet A845 | Valkyr Prime Talons, Leaper, Valkyr Prime Talons | Same as Desert Wind, Valkyr's Talons have a 4x stealth bonus instead of 8x, applied to both finishers and regular attacks / This is in addition to the critical multiplier (same as the normal stealth bonus), as per the wiki (e.g. 1 + 3x + 3.5 = 7.5x, with 3.5x crit damage) / Also of note, activating an Exalted weapon while enemies with Paused AI are active will result in the stealth melee multiplier not being disabled (The same happens with normal melee when using the arsenal (and modifying something) after spawning the Paused AI) / Valkyr's Talons also have a +300% finisher damage bonus (additive with Finishing Touch) while they are equipped (i.e. the weapon name is displayed). Like Finishing Touch, this bonus does not apply to CO |
| Finishers Test Sheet D904 | Stropha, Leaper, Front Finisher | Stropha uses 800 for the frontal (gunshot) finisher, instead of the listed 700 damage / The actual shot deals 700 as normal / No idea why xD |
| Finishers Test Sheet F907 | Stropha, Leaper, 1.749368351 | why / It's either 1.75x (instead of 8x), or scaling off of 175, instead of 800 / i.e. it either uses the same 800 base damage, with an unusual 1.75x mult / or / an unusual 175 base damage, with the expected 8x mult / No idea which tbh    *sobbing* |
| Finishers Test Sheet D914; Finishers Test Sheet D924; Finishers Test Sheet D934; Finishers Test Sheet D944 | Redeemer, Leaper, Front Finisher; Redeemer Prime, Leaper, Front Finisher; Vastilok, Leaper, Front Finisher; Sarpa, Leaper, Front Finisher | The gunblade frontal finisher performs a gunshot, using the weapon's shot damage (single shot/pellet) as the base damage / The finisher also fires a shot in the direction you're aiming in. The shot can benefit from the stealth multiplier, but only under usual stealth damage conditions |
| Finishers Test Sheet G947 | Sarpa, Leaper, 0.9932105405 | Rounding :) |
| Finishers F21 | 0.5 | Modified for no stealth multiplier on paused AI |
| Finishers E60 | 788.0 | 8 hits, total 4x |
| Melee Stances J6; Melee Stances J8 | Sword, Crimson Dervish: 10531.0; Sword, Crimson Dervish: 10534 | Modified for 2x slash on final hit |
| Melee Stances I65; Melee Stances J65 | Dual Swords, Carving Mantis: E3, Hit 1; Dual Swords, Carving Mantis: E3, Hit 2 | 2 of the same strike (both swords swing simultaneously) |

### RA: 89 notes, 36 different texts

| Cell | Row (weapon, attack or header) | Note |
|---|---|---|
| 38.0.12 A1; 32.2.10 A1 | header Check | This marks what has been retested between 32.2.10 and Citrine. / This validates all notes on a weapon too, such as if falloff is still the same. |
| 38.0.12 C1; 32.2.10 C1; 31.2.0 B1; 31.1.7 B1 | header Weapon | Alphabetical until major weapon groups, which give priority to keeping groups together. / GOLD = Based on sources that aren't myself. (Probably Prof_Blocks) |
| 38.0.12 F1; 32.2.10 F1 | header Single-Target Value | (Contact / totalDamage) / This is for players wondering if GunCO is worth using on their explosive weapons. / To be very clear: GUNCO DOES NOT WORK ON EXPLOSIONS. / Actual mod value will be different depending if the effect adds or multiplies with damage mods. |
| 38.0.12 M1; 32.2.10 M2 | header Made by rainy | discord: rainyaura |
| 38.0.12 D2; 32.2.10 D2; 31.2.0 C2; 31.1.7 C2 | header CO Factor | The important column which DE has been working on. This shows how effective a CO bonus is on a projectile strike relative to its starting damage! / 100% values can are rounded by a percentage or two. |
| 38.0.12 E2; 32.2.10 E2; 31.2.0 D2; 31.1.7 D2 | header +Damage Math | If you have 80% from a CO bonus and another +165% Damage from a mod you'll get: / ADDS = 1 + 80% + 165% = 345% / MULTIPLIES = (1 + 80%) x (1 + 165%) =  477% / UNKNOWN = idk. some attacks don't even work with +damage, only CO, lol. |
| 38.0.12 G3 | General | Every time i get a comment about this, im increasing the font size by 1 point |
| 38.0.12 C6 | Arbucep | This weapon gave the tester PTSD, it is very annoying to get a straight answer out of it. |
| 38.0.12 P12; 38.0.12 N52; 32.2.10 N32; 31.2.0 K28 | beside Fluctus: UI Moment; beside Nagantaka Prime: UI Moment; beside Zhuge: UI Moment | Arsenal Lies |
| 38.0.12 F36; 32.2.10 F17; 31.2.0 F12 | Javlok Throw | Full-magazine throw has +360 explosion damage. |
| 38.0.12 L52 | beside Nagantaka Prime: None | Look mom, it's me, the Second/Third Source! |
| 38.0.12 F80; 38.0.12 F81; 32.2.10 F59; 32.2.10 F60; 31.2.0 F43; 31.2.0 F44 | Tombfinger Primary; Sporelacer Primary | Brash, Palmaris, Shrewd, Steadyslam, Tremor |
| 38.0.12 F83; 38.0.12 F84; 32.2.10 F62; 32.2.10 F63; 31.2.0 F46; 31.2.0 F47 | Corinth Airbonk; Corinth Prime Airbonk | Contact damage will disarm explosion. |
| 38.0.12 N99; 32.2.10 N72; 31.2.0 K46 | beside Dread Uncharged Arrow: Kuva Chakkhurr, Drakgoon, Zarr, Tenet De; beside Rakta Cernos Charged: Kuva Chakkhurr, Drakgoon, Zarr, Tenet De; beside Corinth Airbonk: Kuva Chakkhurr, Drakgoon, Zarr, Tenet De | Likely all lich weapons now do. These were the ones tested. |
| 38.0.12 B141; 32.2.10 B118 | Miter Quickshot Sawblade | The Ripper / Razorjack is the Unreal Tournament weapon that inspires the Miter and Panthera. Digital Extremes previously worked on Unreal Tournament. |
| 38.0.12 B221; 32.2.10 B194; 31.2.0 A163; 31.1.7 A148 | Cantare; Despair | Kunais, Despair, Hikous, and Spirexes are nearly identical in everything but mastery. Fusilai breaks the mold by not being puncture-focused, and includes a fun alt-fire. / Castanas and Talons are AoE only. / Staticor doesn't count. |
| 38.0.12 F234; 38.0.12 F235; 32.2.10 F205; 32.2.10 F206; 31.2.0 F155; 31.2.0 F156 | Tombfinger Pistol; Sporelacer Pistol | Gibber, Ramble, Ulnaris, Lovetap, Haymaker |
| 38.0.12 F236; 32.2.10 F207; 31.2.0 F157 | Sporelacer Pistol Bomblets | Assumed bomblet damage is ~1/10 of normal contact dmg. |
| 38.0.12 C246; 32.2.10 C217 | Tenet Diplos ADS | ADS is an acronym used in first-person-shooter video games, meaning "Aim-Down-Sights". It is the right-click to scope/zoom feature. / In Warframe, sometimes it's "zoomy eyes". |
| 38.0.12 F288; 32.2.10 F257; 31.2.0 F210 | Zymos | Bodyshot, Headshot |
| 38.0.12 C291; 32.2.10 C260; 31.2.0 B214 | Normal Melee Hits; Melee Multi-Hit Presses | Where pressing your melee attack ones causes more than one hit on an enemy. |
| 31.2.0 F1 | header Single-Target Value | This is for players wondering if GunCO is worth using on their explosive weapons. / To be very clear: GUNCO DOES NOT WORK ON EXPLOSIONS. / Actual mod value will be different depending on whether the effect adds or multiplies with damage mods. |
| 31.2.0 G1 | header Check | This marks what has been retested between 31.1.7 and 32.0.12. / This validates all notes on a weapon too, such as if falloff is still the same. |
| 31.2.0 K1 | header Updated on 07/02/2023 (32.2.10) | Note to self: update this |
| 31.2.0 E2; 31.1.7 E2 | header Progenitor Math | DEDUCTED = The weapon's should-be CO bonus is divided by the progenitor element bonus. This does not mean it only applies to the non-progenitor elements. It will affect your base elements depending on the health types resist your total modded damage. / FULL = The Progenitor bonus actually applies fully to the CO bonus! |
| 31.2.0 I31; 31.1.7 G14 | beside Astilla Prime: Falloff no longer exists?; Astilla Prime | The projectile, not the explosion |
| 31.2.0 E72; 31.2.0 E73 | Kuva Bramma Direct; Kuva Bramma Bomblets | Likely full |
| 31.2.0 A91; 31.1.7 A82 | Miter Quickshot | They just happen to align alphabetically. / The Ripper / Razorjack is the Unreal Tournament weapon that inspires the Miter and Panthera. Digital Extremes formerly worked on Unreal Tournament. |
| 31.2.0 E132 | Kuva Zarr Cannon Bomblets | Likely full. |
| 31.2.0 B175; 31.1.7 B160 | Tenet Diplos ADS | ADS is a first-person-shooter term for "Aim-Down-Sights", the right-click to scope/zoom feature. / In Warframe, sometimes that's just zoomy eyes. |
| 31.2.0 H223; 31.1.7 F193 | Arum Spinosa Heavy 1 | 80 vs charger. 70 was determined after figuring out what the quantized value was, and apparently dividing that value by 2.5 and 5 resulted in the observed difference. / It also happens to be the base damage of these daggers according to the wiki, which could have only been data mined... |
| 31.2.0 H225; 31.1.7 F195 | Quassus Heavy 1 | 87.5 vs charger. 76 was determined after figuring out what the quantized value was, and apparently dividing that value by 2.5 and 5 resulted in the observed difference. |
| 31.2.0 H227; 31.1.7 F197 | Caustacyst Sludge Trail | indicated by making the 800% hard to read |
| 31.1.7 I13 | beside Astilla: None | Probably more credible than mine. |
| 31.1.7 A164 | Hystrix Heat | Yes but khora prime when |
| 31.1.7 B181 | Stug | Inspired by the Unreal Tournament Bio Rifle. |

### WF: 112 notes, 69 different texts

| Cell | Row (weapon, attack or header) | Note |
|---|---|---|
| CO sheet B1 | header Weapon | Alphabetical until major weapon groups, which give priority to keeping groups together. / GOLD = Based on sources that aren't myself. (Some entries remain verified by Prof_Blocks, newer gold entries are people within WFCD (probably jak or jake)) |
| CO sheet E1 | header Single-Target Value | (Contact / totalDamage) / This is for players wondering if GunCO is worth using on their explosive weapons. / To be very clear: GUNCO DOES NOT WORK ON EXPLOSIONS FROM PROJECTILES. / Actual mod value will be different depending if the effect adds or multiplies with damage mods. |
| CO sheet C2 | header CO Factor | The important column which DE has been working on. This shows how effective a CO bonus is on a projectile strike relative to its starting damage! / 100% values can and are rounded by a percentage or two. |
| CO sheet D2 | header +Damage Math | If you have 80% from a CO bonus and another +165% Damage from a mod you'll get: / ADDS = 1 + 80% + 165% = 345% / MULTIPLIES = (1 + 80%) x (1 + 165%) =  477% / UNKNOWN = idk. some attacks don't even work with +damage, only CO, lol. |
| CO sheet L2 | header Made by rainy | discord: rainyaura |
| CO sheet M2; Compression M2 | header Forked by aurelia; header Made by aurelia | discord: puppyaurelia |
| CO sheet E19 | Javlok Throw | Full-magazine throw has +360 explosion damage. |
| CO sheet M41 | Nagantaka Prime: UI Moment | Arsenal Lies |
| CO sheet C53; CO sheet C54 | Boar Prime; Boar (Prime) Incarnon Form | Reified Bane / Reified Bane + reload from empty / Fortress Salvo |
| CO sheet C55; CO sheet C56; CO sheet C57; CO sheet C58 | Boltor Prime; Boltor (Prime) Incarnon Form; Telos Boltor; (Telos) Boltor Incarnon Form | Hunter's Mantra / Crimson Overture / Crimson Overture fully stacked |
| CO sheet C59; CO sheet C60; CO sheet C61; CO sheet C62 | Braton Prime; Braton (Prime) Incarnon Form; Braton Vandal; Braton (Vandal) Incarnon Form | Daring Reverie / Daring Reverie with a true channel active / Munitions Grit |
| CO sheet C65; CO sheet C66 | Dera Vandal; Dera (Vandal) Incarnon Form | Crimson Overture / Paragon Essence |
| CO sheet C67; CO sheet C68 | Dread Uncharged; Dread Charged | Hitman's Opportunity / Stalker's Resentment / Stalker's Resentment fully stacked |
| CO sheet C72; CO sheet C73 | Prisma Gorgon; (Prisma) Gorgon Incarnon Form | Both / Hoplite's Virtue after shield break |
| CO sheet C79; CO sheet C80 | Paris Prime Uncharged; Paris Prime Charged | Both / Guardian's Might with overshields / Both + Striking Succession fully stacked / Guardian's Might with overshields + Striking Succession fully stacked |
| CO sheet C84; CO sheet C85 | Soma Prime; Soma (Prime) Incarnon Form | Fortress Salvo / Fortifying Bloodshed / Fortress Salvo + Fresh Havoc fully stacked / Fortifying Bloodshed + Fresh Havoc fully stacked |
| CO sheet C88; CO sheet C89 | Sybaris Prime; Sybaris (Prime) Incarnon Form | Both / Well Rehearsed fully stacked |
| CO sheet C90 | Torid Incarnon Form | Plentiful Mayhem / Final Fusillade |
| CO sheet C91; CO sheet E91; CO sheet C92 | Vectis Prime; Vectis (Prime) Incarnon Form | Lone Enforcer / Inciting Incident |
| CO sheet E92 | Vectis (Prime) Incarnon Form | Lone Enforcer with headshot AoE / Inciting Incident with headshot AoE / Lone Enforcer w/o headshot AoE / Inciting Incident w/o headshot AoE |
| CO sheet E101; CO sheet E102 | Sporelacer; Tombfinger | Brash, Palmaris, Shrewd, Steadyslam, Tremor |
| CO sheet E113 | Mutalist Cernos Charged | Cloud is 5 base scaling off 205 (uncharged arrow damage), makes for a very wacky coeff that doesn't do much in practice. |
| CO sheet E140; CO sheet E141 | Corinth Airbonk; Corinth Prime Airbonk | Contact damage will disarm explosion. |
| CO sheet AA141; Compression AB57; Changelog B113 | Corinth Prime Airbonk: Kuva Chakkhurr, Drakgoon, Zarr, Tenet De; Corinth (Prime) Alt Fire (stray copy of the changelog); Kuva Chakkhurr, Drakgoon, Zarr, Tenet Detron, Tetra, Agendus | Likely all Lich weapons do, these ones were tested. |
| CO sheet A169 | Miter Quickshot | The Ripper / Razorjack is the Unreal Tournament weapon that inspires the Miter and Panthera. Digital Extremes previously worked on Unreal Tournament. |
| CO sheet C236 | Prisma Angstrum Rockets | Haven Foray / Haven Foray with overshields / Paladin Virtue |
| CO sheet C238; CO sheet C239; CO sheet C266; CO sheet C267 | Atomos; Atomos Incarnon Form; Lex Prime; Lex (Prime) Incarnon Form | Both / Hoplite Virtue after shield break |
| CO sheet C246; CO sheet C247 | Bronco Prime; Bronco (Prime) Incarnon Form | Speeding Bullet / Infused Shot / Infused Shot fully stacked |
| CO sheet C250; CO sheet C251 | Despair; Despair Incarnon Form | Fatal Affliction / Stalker's Vendetta |
| CO sheet C252; CO sheet C253 | Dual Toxocyst; Dual Toxocyst Incarnon Form | Carnage Reign / Fevered Frenzy |
| CO sheet C254; CO sheet C255 | Furis; Furis Incarnon Form | Both / Haven Foray with overshields |
| CO sheet C256 | Synoid Gammacor | Sage's Resolve / Infused Shot / Infused Shot fully stacked |
| CO sheet C258 | Kunai | Swift Conclusion / Sage's Resolve |
| CO sheet C262 | Lato Prime | Both / Haven Foray with overshields  / Reified Bane + reload from empty |
| CO sheet C263 | Lato (Prime) Incarnon Form | Both / Haven Foray with overshields / Reified Bane + reload from empty |
| CO sheet C264; CO sheet C265 | Lato Vandal; Lato (Vandal) Incarnon Form | Haven Foray / Haven Foray with overshields / Reified Bane / Reified Bane after empty reload |
| CO sheet C275; CO sheet C276; CO sheet C277 | Vasto Incarnon Form; Vasto Prime; Vasto (Prime) Incarnon Form | Both / Lone Gun without a primary |
| CO sheet C278; CO sheet C279 | Zylok Prime; Zylok (Prime) Incarnon Form | Both / Precision's Payoff fully stacked |
| CO sheet A293 | Cantare | Kunais, Despair, Hikous, and Spirexes are nearly identical in everything but mastery. Fusilai breaks the mold by not being puncture-focused, and includes a fun alt-fire. / Castanas and Talons are AoE only. / Staticor doesn't count. |
| CO sheet E308 | Coda Catabolyst Bladder | Assuming you hit all 3 nades directly |
| CO sheet E310; CO sheet E311 | Tombfinger Pistol; Sporelacer Pistol | Gibber, Ramble, Ulnaris, Lovetap, Haymaker |
| CO sheet E312 | Sporelacer Pistol Bomblets | Assumed bomblet damage is ~1/10 of normal contact dmg. |
| CO sheet F320 | Tenet Detron | This bug is caused by a single line that says it should shoot CannonProjectileMS (base detron ms) instead of CrpBEDetronProjectileMS (tenet detron ms), however CrpBEDetronProjectileMS does not exist anyway. |
| CO sheet E364 | Zymos | Bodyshot, Headshot |
| CO sheet B367 | Normal Melee Hits | Where pressing your melee attack once causes more than one hit on an enemy. |
| CO sheet C374 | Bo Prime | Stalwart Oak / Swordsman's Flourish |
| CO sheet C375 | Ceramic Dagger | Gun and Blade / Breacher's Opportunity / Breacher's Opportunity after shield break |
| CO sheet C380 | Furax Wraith | Swordsman's Flourish / Kill Joy |
| CO sheet C390 | Sibear | Both / Thane's Wrath with Armor > 450 |
| CO sheet C391 | Prisma Skana | Guardian's Promise / Wartime Nerve |
| Compression C1 | header Weapon | Alphabetical until major weapon groups, which give priority to keeping groups together. / GOLD = Based on sources that aren't myself. (probably people within WFCD (probably jak or jake)) |
| Compression D2; Compression sheet (pre u43.0.5) C2 | header Compression Factor | Similar to CO factor, shows how much bigger/smaller the radius Compression considers under specific conditions is compared to how much it should be considering. |
| Compression E2 | header +Damage Math | General rule of thumb that seems to be entirely true, hitscan weapons have it add to damage%, while projectile weapons have compression be a unique multiplier. |
| Compression F2 | header Radius Taken | On weapons with multiple firing modes that have radials attached to them, Compression has 3 main ways of dealing with how to determine which radius to use when. / Snapshot = It uses the radius of the current firing mode for that firing mode's damage depending on ads state when fired. / Stolen = able to use another firing mode's radius for it's compression bonus. / Merged = Uses bonuses from multiple firing modes. / Doesn't Work = self explanatory, Compression does not count this radial for a variety of reasons. |
| Compression D30; Compression sheet (pre u43.0.5) C21 | Mausolon; Mausolon (Atmosphere) | ads / ads during alt-fire |
| Compression D76; Compression sheet (pre u43.0.5) C48 | (Synoid) Simulor; (Synoid) Simulor Uncombined Orbs | 1 ms ball / 2 ms ball / 3 ms ball / 4 ms ball / 5 ms ball / 2 ms ball + Primed Firestorm / 3 ms ball + Primed Firestorm / 4 ms ball + Primed Firestorm / 5 ms ball + Primed Firestorm |
| Compression D77 | (Coda) Sporothrix | base / volatile variant / volatile variant + r10 primed firestorm |
| How to test for CO values E140 | Kuva Chakkhurr, Drakgoon, Zarr, Tenet Detron, Tetra, Agendus | Likely all lich weapons now do. These were the ones tested. |
| Compression sheet (pre u43.0.5) B1 | header Weapon | Alphabetical until major weapon groups, which give priority to keeping groups together. / GOLD = Based on sources that aren't myself. Probably from people within WFCD (probably jak.) |
| Compression sheet (pre u43.0.5) D2 | header Radius Taken | On weapons with multiple firing modes that have radials attached to them, Compression has 3 main ways of dealing with how to determine which radius to use when (determined when you begin ads'ing) / Snapshot = It uses the radius of the firing mode when ads'd for every firing mode. / Doesn't Work = self explanatory, Compression does not count this radial for a variety of reasons. / Dynamic = Lingering or delayed AoE that has it's Compression dynamically respond to whether you're ads'd or not, all bonuses and maluses change in response to current state regardless of whether a weapon is dynamic or snapshot, but these cases are more sensitive to ads state as they take longer. / Merged = Some weird bullshit where it uses the radial of the firing mode when you began ads'ing + 0.2 * other firing mode(s?) radius(es?). I don't think there's a primary or archgun with >2 radial firing modes to confirm. |
| Compression sheet (pre u43.0.5) K2 | header Made by lia | discord: pup.lia |
| Compression sheet (pre u43.0.5) A7 | Artemis Bow (Concentrated Arrow) | Includes Crossbows this time as there's only 1 crossbow with a radial anyway. (Zhuge) |
| Compression sheet (pre u43.0.5) C22 | Mausolon Alt-Fire (Atmosphere) | ads / ads during alt-fire then shoot |
| Compression sheet (pre u43.0.5) C23; Compression sheet (pre u43.0.5) C24; Compression sheet (pre u43.0.5) C25; Compression sheet (pre u43.0.5) C26; Compression sheet (pre u43.0.5) C30; Compression sheet (pre u43.0.5) C31; Compression sheet (pre u43.0.5) C32; Compression sheet (pre u43.0.5) C50; Compression sheet (pre u43.0.5) C51 | Morgha (Atmosphere); Morgha (Atmosphere) Alt-Fire; Morgha (Space); Morgha (Space) Alt-Fire; Javlok Throw; Scourge (Prime); Scourge (Prime) Throw; Trumna (Prime); Trumna (Prime) Alt-Fire | ads then alt-fire / ads during alt-fire then shoot |
| Compression sheet (pre u43.0.5) C29 | Javlok | ads then alt-fire / ads during alt-fire then  shoot |
| Compression sheet (pre u43.0.5) C45 | (Coda) Sporothrix | No Volatile Variant / Volatile Variant / Volatile Variant + Primed Firestorm |
| Compression sheet (pre u43.0.5) C46 | Quanta (Vandal) Cube | Bonk / Shot by player |
| Compression sheet (pre u43.0.5) C52 | Tombfinger Quickshot | ads / ads during charged shot |
| Compression sheet (pre u43.0.5) C53 | Tombfinger Charged | ads during charged shot / ads |

### AM22: 7 notes, 6 different texts

| Cell | Row (weapon, attack or header) | Note |
|---|---|---|
| README B14 | Another "exception" is the AoE at the end of beams such as I | I believe the reason for this is that they are not truly AoE, just the hitbox being expanded. / This is just a hypothesis however. |
| Primaries F1; Secondaries F1 | header "Works" | Note that this column is not true in the fullest sense. / Galvanized Status mods do not truely work correctly on any projectile weapon. / A better description would be "worth using on this weapon?" |
| Primaries A47 | Mutalist Cernos Cloud (Weapon) | Only work on targets hit by the "real" arrow |
| Primaries A86 | Torid Cloud (Weapon) | Only works on the target hit by the main spore |
| Secondaries A33 | Pox (Cloud) (Weapon) | Only works on targets hit by the main spore |
| Secondaries A50 | Tysis (Weapon) | Does not work on the dart's Corrosive DoT |
