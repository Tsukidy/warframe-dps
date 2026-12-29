Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: cross-check of the testers' cell notes, and a place for every lead

This is the research pass of ticket RES-5. It checks `round2-2026-12-sheet-notes.md` ("the notes file") against the five spreadsheets, the wiki and today's data
module, and gives each lead a verdict and a place. A second agent cross-checked it on the same day: "Verification" lines, section 9 (what was rebuilt) and section 10 (refuted statements).

Sheet codes (PB22, PB23, RA31.1 to RA38, WF, AM22) and the row notation are those of `round2-2026-12-community-sheets.md` section 2. A = sum of the base damage mods,
C = Condition Overload (CO) sum. "Module" = `Module:Weapons/data`, cached 2026-12-28.

**Kinds of evidence.** *Reading*: numbers typed in by the tester. *Verdict*: a tester states a result without numbers. *Guess*: marked as such by its author.
*Stated*: a wiki page says it. *Inferred*: our own conclusion.

## 1. Scope and method

- **Notes against files.** An own parser (zip and XML, `python3 -I`) read every note of the five .xlsx files, and a script compared each with the notes file's appendix on
  sheet, cell and text (line breaks and spaces normalised). **300 notes in the files, 300 found, 300 equal, 0 corrected, 0 missing.** All 300 were also sorted into groups (section 3); none is left over.
- **Readings against today's data.** For all 212 complete readings of PB23 (Primaries, Secondaries) a script compared the observed damage with the expected one, and the sheet's base damage with
  the module. Every deviation above 5 % was looked at. This went beyond the ticket and produced R3-NT-01 (and, in the verifier's own run, R3-NT-13).
- **Formulas and tabs behind the notes:** PB23 *Melee Stances sheet v2*, *EffectiveCOmults*, *Finishers*, *Finishers Test Sheet*; WF *CO sheet*, *Stance CO*, *How to test for CO values*; RA38.
- **Wiki:** the pages of every weapon and ability named here, the CO page with its old revisions, `W:Finisher`, `W:Stealth`, and the edit histories of the CO page, the secondary module, Epitaph, Staticor and Ballistica Prime
  (saved in `research/external/cache/wiki-history/`).
- **Not covered:** the forum threads that patch notes link to (`forums.warframe.com` is refused by the proxy); the 63 stances of AC-192 apart from Exalted Blade and Desert Wind; the Compression readings (AC-07); AM22 beyond its seven notes.
- The ticket asks for edits in the notes file and in the in-game test list. My instructions allow only this file, so the changes for both are proposed in sections 6 and 7.
- Verification: confirmed (2026-12-29): own parser and own comparison: 300 notes in the files, 300 in the appendix, 300 equal (white space, line breaks and escape characters normalised); 212 complete PB23 readings, as stated.

**How the target distorts a reading.** PB22 and PB23 shot an Infested Charger. PB23's hidden columns multiply Slash by 1.25 and Radiation by 0.5 (all other types used below by 1). "Module on a Charger" below is the module damage after that step,
with the sheet's rounding to 1/16.

## 2. The leads

Places: **rule** = a finding here changes the spec; **covered** = the register or spec already has it; **test** = section 6; **none** = no effect on a number.

| # | Lead | Who, when, kind | The wiki today | Verdict | Place | Verification (2026-12-29) |
|---|---|---|---|---|---|---|
| L01 | Clouds and pulses hit the attached target twice per tick, once without CO (Alternox, Mutalist Cernos, Torid, Pox) | PB23 Primaries C9, C76, C137, Secondaries C59; April 2023; verdict, four separate notes | silent on a second instance. Lists "Embedded Cloud, only on directly-embedded target" and "Embedded Cloud Radius on every non-directly hit target" as two things (`W:Condition_Overload_(Mechanic)` §Mechanics) | confirmed as a verdict; no numbers for the second hit | rule R3-NT-02, test IGT-160 | confirmed |
| L02 | Angstrum: each rocket multiplied by the rounds loaded | PB22 Secondaries O38 (February 2022), verdict with factors; PB23 C8, verdict; RA38 r197 and WF r234, verdict that a multiplier exists | silent ("Fully charged shot consumes the entire magazine") | confirmed for the full charge; how a single tap changes as the magazine empties is contradictory | rule R3-NT-03, test IGT-161 | confirmed |
| L03 | Zylok pair, base of the blast | WF *How to test* r48 to r51 (worked example), RA38 r213 `=400/676`; verdicts; formulas | row "776 → 700", added 2024-12-02 | the sheets are right; the wiki's 776 cannot occur on either weapon | rule R3-NT-05; IGT-58 becomes a check | corrected: the row dates from 2024-12-02 |
| L04 | Charged shots deal twice the listed damage (Miter, Ballistica Prime, Epitaph, Staticor) | PB22 and PB23, **readings on both dates**; RA38 r220, r249, r280 and WF r292, r327, r356, verdicts | Epitaph and Epitaph Prime pages: "For charged shots bonus is multiplied by charge bonus (2x)"; the CO row of the Miter: "has innate 2x damage multiplier when fully charged"; Staticor page: the charge raises "explosion damage by 20%" (88 to 106), nothing on the direct hit; Ballistica Prime silent | confirmed and **larger than noted**: the module holds the doubled value for Miter only. Staticor is 4x the module, not 2x | rule R3-NT-01, test IGT-162 | corrected: the wiki is not silent on Miter and Staticor |
| L04b | The multiplier is "present even on minimally charged shots" | the same rows; readings | silent | confirmed: 1.01 to 1.15 on quick shots, different in each session | flagged only, R3-NT-01 | confirmed |
| L05 | Javlok, full-magazine throw: +360 explosion damage | RA31.2, RA32, RA38, WF E19; verdict | "Explosion deals 20% additional damage per round in the magazine" (`W:Javlok` L12) | confirmed: 300 × 0.20 × 6 = 360 | covered: **AC-83**. The gap list's "not found" is outdated | confirmed |
| L06a | Desert Wind and Valkyr Talons: stealth bonus 4x, not 8x | PB23 *Finishers Test Sheet* A815, A845, r814 to r830, r844 to r851; **readings** | contradicts itself: Exalted Blade 3200 % (fits 4x), Serene Storm 6400 % (fits 8x) | confirmed by readings | rule R3-NT-08, test IGT-164 | confirmed |
| L06b | Valkyr Talons: +300 % finisher damage, not on CO | A845; verdict; the readings do not contain it | front and back 16x, stealth 4x | not decidable from the cells | R3-NT-11, test IGT-166 | confirmed |
| L06c | Gunblade front finishers use one shot's damage; Stropha 800 | r904 to r951; **readings**, five weapons | class 8x, silent on the base | confirmed | rule R3-NT-10 | confirmed |
| L07 | Tenet Plinx alternate fire: 10x on contact, 2x on the explosion, times magazine | PB23 C57, r57: 1,280 expected, 12,806 read; WF r345; the cause is a guess | states the same and why: 100 and 100, "multiplied by the magazine capacity" (`W:Tenet_Plinx` L40) | confirmed; the guess about the cause is right | covered: **AC-75**, AC-198 (c) | confirmed |
| L08 | Exalted Blade waves: percentages "not properly representative" | PB23 *EffectiveCOmults* A59; **readings** r2625 to r2667 | stance table 128 / 125 / 129 / 130 / 122 %; rows for waves of Umbra | confirmed, and the reason found: the percentages average blade hits (100 %) with waves | rules R3-NT-04 and R3-NT-07, test IGT-163 | confirmed |
| L09 | Corinth pair: contact disarms the explosion | RA31.2, RA32, RA38, WF E140, E141; verdict | "will not explode if hitting a surface, an enemy or a corpse" (`W:Corinth` L56; Prime L54) | confirmed | covered: **NF-2**, document 10 **BP-16** | confirmed |
| L10 | Ferrox and Tenet Ferrox: which throw hit takes CO | PB23 C52 to C55, readings | silent | confirmed | covered: **AC-191** | confirmed |
| L11 | Acceltra: base 26 | PB22 O2; readings 77, 118, 134, 234 | base 26 | confirmed | covered: **AC-69** (7) | confirmed |
| L12 | Scourge Prime throw, old charge levels | PB22 O94; reading | charging removed in Update 32 | confirmed, history only | covered: **AC-69** (1) | confirmed |
| L13 | Tenet Diplos: game shows 38, sheet 35 | PB23 D73; reading; the cause is a guess | – | confirmed: the sheet's 1/16 rounding gives 35.2; 1/32 rounding and no rounding both give 37.7 | none; excludes 1/16, agrees with the 1/32 grid of the spec (E-3) without proving it | corrected: does not prove the 1/32 grid |
| L14 | Sporothrix, scoped: 1.5x combo on the first shot | PB23 D121; **reading** 1,749 expected, 2,624 read | combo minimum 1 (module) | confirmed: factor 1.500 | rule R3-NT-12 (closes one part of OQ-607) | confirmed |
| L15 | Tysis: "extra 2 DoT hits" without CO | PB23 C79, PB22 A54, AM22 A50; verdict | "dealt in 3 ticks of 27 damage" | CO part confirmed; the spec's tick count is wrong | rule R3-NT-09, test IGT-167 | confirmed |
| L16 | Pox and Mutalist Cernos clouds use the parent's damage for CO | PB22 O37, PB23 D59, D77; readings 184, 341, 683 | rows with 50 and 205 | confirmed | covered: 04 §2.14 rows 27, 28, 130 | confirmed |
| L17 | Clouds take CO only on the enemy that was struck | PB22, AM22, six notes; verdict | same | confirmed | covered: 04 D5 | confirmed |
| L18 | Sporelacer secondary: fixed 57 for every grip | PB22 O65, PB23 D67; readings | row 57 | confirmed | covered: row 136 | confirmed |
| L19 | Progenitor bonus in the CO part | RA, WF; tested for the listed weapons; "Likely full" (guess) for the bomblets of Kuva Bramma and Kuva Zarr | "never broken on multiplicative cases", fixed in 31.1.7 to 31.5 | confirmed for shots; bomblets open | covered: 04 §2.6; bomblets are an open point | confirmed |
| L20 | Cedo's own +60 % per status is in the numbers | PB22, PB23; readings | same | confirmed | covered: 04 §2.2 | confirmed |
| L21 | Tenet Detron: extra pellets come from the base Detron | WF F320; verdict and cause | 65 % on extra pellets | confirmed | covered: document 10 BP-19 | confirmed |
| L22 | Mausolon Compression 100 % / 444 %, and the other *Compression* notes | WF; verdicts | page table | as in round two | covered: AC-07, EC-04-32 | notes seen; the percentages were not rechecked |
| L23 | Castanas pair "AoE only" | RA, WF; verdict | row 0 % | confirmed | covered: AC-69 | confirmed |
| L24 | Arum Spinosa and Quassus heavies: CO on 70 and 76 | RA31.1, RA31.2; readings of 80 and 87.5 on a Charger | Arum Spinosa 20 % / 10 %, Quassus Prime 40 % / 20 % | Quassus confirmed (76 / 190). Arum Spinosa **superseded**: RA32, RA38 and WF r400, r401 have 20 % and 10 %, half of the note | covered: 04 §2.14 rows 158 to 161, AC-61. RA31.2 I223 adds "CO seems to factor stealth bonus", which agrees with 04 E-4.16 | confirmed |
| L25 | Arbucep is hard to test | RA38 C6 | – | weight of a row only | keep the row at low confidence | confirmed |
| L26 | Exalted weapons in the Simulacrum with paused AI keep the stealth multiplier | PB23 A815, A845; verdict | says only that the stealth bonus needs AI enabled | plausible | none for the engine; a warning for our own tests (section 6) | confirmed |

## 3. All 300 notes by group

| Notes | Group | Place |
|---|---|---|
| 4 + 6 | two instances per tick; clouds work only on the struck enemy | L01, L17 |
| 3 | Angstrum | L02 |
| 6 | charge multiplier | L04 |
| 4 | Javlok | L05 |
| 2 + 8 | exalted stealth and Talons bonus; gunblade finishers | L06 |
| 16 | finisher animations, openers that do not work, method | no damage effect. "Rapier stealth finishers don't have the forced slash proc" agrees with `W:Finisher` ("Rapier front and back finishers proc Slash") |
| 1, 2, 8, 4 | Tenet Plinx; Exalted Blade waves; Corinth; Ferrox | L07, L08, L09, L10 |
| 1, 1, 1, 1, 3 | Acceltra; Scourge Prime; Tenet Diplos; Sporothrix; Tysis | L11 to L15 |
| 2, 2, 2 | CO base of Pox, Mutalist Cernos, Sporelacer secondary | L16, L18 |
| 16, 3, 1 | progenitor; Cedo; Tenet Detron | L19 to L21 |
| 25 | Compression | L22 |
| 5, 4, 4 | Castanas; Arum Spinosa and Quassus; weight of a row | L23 to L25 |
| 56 | names of the Incarnon perk behind each percentage | the rule "flat is left out of the CO base" (04 E-4.3) covers them |
| 20 | order of kitgun grips, "assumed bomblet damage" | single-target column only |
| 7 | reading aids in the melee stance tabs | none |
| 17 | how a reading was taken | none |
| 60 + 5 | legends, credits, jokes, column aids | none |
| **300** | | |

- Verification: confirmed (2026-12-29): the counts add up to 300; the groups that a keyword search can isolate were recounted (two instances 4, Angstrum 3, charge 6, Javlok 4, exalted stealth 2, Corinth 8, Ferrox 4, progenitor 16, Cedo 3, Castanas 5) and agree. The split of the remaining groups (legends, method, perk names) was not recounted.

## 4. Results in numbers

### 4.1 Charge multiplier: observed damage over module damage

| Weapon, attack | Module | Module on a Charger | Reading (sheet, build) | Factor |
|---|---|---|---|---|
| Epitaph "Charged Shot" | 300 | 314.1 | PB22 Secondaries r20: 628, no mods | **2.000** |
| | | | PB22 r20: 6,834, A 2.2, C 2.4, multiplying | **2.000** |
| | | | PB23 r35: 17,783, the same, critical hit 2.6x | **2.002** |
| Ballistica Prime "Charged Shot", per bolt | 76 | 83.1 | PB22 r9: 166, no mods | **1.997** |
| | | | PB22 r9, PB23 r15: 742, A 2.2, C 2.4 | **2.000** with a CO base of 40; 2.029 with 38 |
| Staticor "Fully Charged Projectile" | 44 | 22 | PB22 r50: 88, no mods | **4.000** |
| | | | PB22 r50, PB23 r70: 493, A 2.2, C 2.4 | **4.002** |
| Miter "Charged Shot" | **500** | 609.4 | PB22 Primaries r57: 609, no mods | **0.999** |
| | | | PB22 r57, PB23 r73: 2,005, A 1.65, C 1.6, CO base 40 % | **1.000** |
| Quick shots: Epitaph / Staticor / Ballistica Prime / Miter | 100 / 44 / 40 / 100 | 107.8 / 22 / 43.8 / 117.2 | PB22 and PB23 | 1.05 to 1.09 / 1.15 / 1.04 to 1.06 / 1.01 to 1.02 |

- **Miter is right already.** The arsenal value in PB23's base data is 250; the module now holds 500.
- **Staticor.** PB23 lists the charged hit with a base of 88 and calls the rest "2x"; its own copy of the wiki data (*Weapons Data* r548) and today's module say 44. RA38 and WF give "~3.66x" and do not say relative to what.
- **Two other charged attacks with a reading deviate:** Tenet Plinx (AC-75) and the **Phantasma pair**, "Plasma Bomb Impact": module 15, unmodded reading 165 = 11 × 15 (R3-NT-13; missed at first, added by verifier). All others agree after the progenitor bonus and the stated CO base: bows, Lanka, Drakgoon pair, Lenz, Ogris, Aeolak, Quellor, Stahlta, Ballistica and Rakta Ballistica (PB23), Opticor and Tenora pairs (PB22).
  Charged attacks that **no reading** covers: Ambassador, Battacor's secondary fire, the charged beam of Ferrox and Tenet Ferrox, Cinta, Daikyu Prime, Evensong, Higasa, Nunchasa, Vadarya Prime, Epitaph Prime, Prisma Lenz, EFV-5 Jupiter, Balefire Charger Prime, Artemis Bow Prime, the charged Incarnon forms (Dread, Mk1-Paris, Paris and Paris Prime, Ballistica family, Zylok pair, Onos), the quick shots of the Opticors, and all arch-guns except Mausolon, Cortege and Morgha (AC-195) (list extended by verifier).
- Verification: corrected (2026-12-29): all 212 PB23 readings and the unmodded readings of PB22 recomputed against the module. Factors confirmed: Epitaph 2.000 / 2.000 / 2.002, Ballistica Prime 1.997 / 2.000, Staticor 4.000 / 4.002, Miter 0.999 / 1.000. Corrected: 2.017 to 2.029, and Phantasma added. Bow readings at twice the module (Cernos Prime 374 in PB22) are marked as critical hits in PB23 and are no hidden factor.

### 4.2 Attached clouds: one tick on the struck enemy

A = 1.65, C = 1.6 on primaries (Serration, Galvanized Aptitude with 2 stacks, 2 statuses); A = 2.2, C = 2.4 on the Pox.

| Cloud | With CO (spec today) | Second instance, no CO | Sum | Change |
|---|---|---|---|---|
| Torid "Poison Cloud" 40 | 275.6 | 106.0 | 381.6 | +38 % |
| Pox "Poison Cloud" 20 | 184.0 | 64.0 | 248.0 | +35 % |
| Alternox pulse 50 | 212.5 | 132.5 | 345.0 | +62 % |
| Alternox Prime pulse 70 | 297.5 | 185.5 | 483.0 | +62 % |
| Mutalist Cernos 5, from an uncharged arrow | 34.45 | 13.25 | 47.7 | +38 % |
| Mutalist Cernos 5, from a charged arrow | 341.25 | 13.25 | 354.5 | +4 % |
| any of them, without CO | x | x | 2x | +100 % |

The notes file says the second tick "doubles the cloud damage". That is true only without CO.

- Verification: confirmed (2026-12-29): all seven rows recomputed; module damages and the CO rows (04 §2.14 rows 27, 28, 79, 130; AC-69 for the pulses) checked. The "with CO" values of Torid, Pox and Mutalist Cernos are themselves PB23 readings (551 critical, 184, 69 and 683 critical; pulse 212). The radial instance has falloff: these sums hold at its centre.

### 4.3 Angstrum: direct impact plus explosion (450 per rocket), per magazine

| Rounds loaded | Single taps | Full charge, spec today | Full charge, n rockets at n times the damage |
|---|---|---|---|
| 3 | 1,350 | 1,350 | **4,050** (3x) |
| 5 | 2,250 | 2,250 | **11,250** (5x) |
| 8 | 3,600 | 3,600 | **28,800** (8x) |

With 3 rounds, and assuming a cycle of 0.5 s per rocket + 0.5 s + 2.5 s reload, a full charge gives about 900 damage per second against about 245 for single taps. The 0.5 s per rocket is stated ("an additional rocket for every 0.5 seconds the trigger is held", `W:Angstrum` L56; 0.2 s for Prisma, L51 of its page); the pause of 0.5 s after the shot (1 / fire rate 2) is assumed.

- Verification: corrected (2026-12-29): numbers confirmed (900 and 245.5 per second); the charge time has a source and is no assumption.

### 4.4 Exalted Blade and Desert Wind: CO multiplier per hit

Computed from PB23 *Melee Stances sheet v2* as (observed / unmodded − (1 + A)) / C, with A = 1.0 and C = 2.4 (Exalted Blade's unmodded readings also contain a factor of 1.1, which the sheet divides out).

| Weapon | Hits | CO multiplier relative to the hit's own damage |
|---|---|---|
| Exalted Blade | every blade strike of five input groups (r2625 to r2667) | **1.00** (0.999 to 1.001) |
| Exalted Blade | every light and slide wave | **2.00** (2.003 to 2.007) if read as adding; exactly what "multiplying" gives at A = 1.0 |
| Desert Wind | every fist or kick strike (r2717 to r2758) | **1.00** |
| Desert Wind | every wave | **0.00** in April 2023; WF r432 later: adds 100 %, except the first heavy, slide and forward block |

The wiki's stance percentages are averages over blade and wave together. They can be rebuilt:

- Exalted Blade Neutral: blade 3+3+1+1+3 = 11 at 100 %; waves 17.25 (4.75 for a 300 % wave, 1.5 for a 100 % wave). (11 + 17.25) / 22 = **1.2841**, the sheet's cell. Forward: (4 + 4 × 1.5) / 8 = **1.25**.
- Desert Wind Neutral: 6 strikes at 1, 4 waves at 0: 6 / 10 = **0.60**. Forward 3 / 6 = **0.50**. Forward block 7 / 11 = **0.636**. Block 9 / 13 = **0.692**. Slide 6 / 7 = **0.857**.

WF *Stance CO* says it directly: r124 Exalted Blade neutral 1.0, forward 1.0, heavy 1.0; r120 Desert Wind neutral 1.0, forward 1.0, heavy 0.5. The 0.5 is the total of the whole heavy combo, `(5+1*5)/(5+3*5)`; the cell below "Heavy Input 2 Hits 1-5" gives the value of those hits: **1/3** (F121 `=1/3`), CO on 100 % instead of 300 %.

- Verification: corrected (2026-12-29): all 34 hits of Exalted Blade (17 strikes, 17 waves) and 34 of Desert Wind (17 and 17) recomputed from r2624 to r2667 and r2716 to r2758: strikes 0.999 to 1.001, Exalted Blade waves 2.003 to 2.007, Desert Wind waves 0.000. The ten stance percentages rebuild exactly; the sheet credits a 200 % wave with 3.25 (forward block 15.5 / 12 = 1.2917, block 20.75 / 16 = 1.2969; slide 5.5 / 4.5 = 1.2222 if its strike counts as 2.25). These credits are read back from the results, no cell states them. Corrected: heavy input 2. Two limits: the factor 1.1 of Excalibur's passive is in the unmodded readings but not in the modded ones, and the sheet does not say why; and **Update 38.5 "Fixed Baruuk's Serene Storm wind waves not benefiting from Condition Overload"** (`W:Exalted_Weapon` L290), which explains 0.00 in 2023 against 100 % in WF, and means that the wiki's Desert Wind percentages describe the state before that fix (added by verifier).

### 4.5 Finisher readings

| Weapon (PB23 *Finishers Test Sheet*) | Reading | Formula that fits |
|---|---|---|
| Desert Wind Prime, front (r814) | 1,950 / 1,950 / 9,101, critical 3.5x | 250 × (1.2, 1.2, 5.6) × (1 + 3 + 2.5) = 1,950 / 1,950 / 9,100 |
| Valkyr Prime Talons, front and rear (r844, r848) | 10,001, critical 2x | 250 × 8 × (1 + 3 + 1) = 10,000 |
| Redeemer, front (r914) | 1,920 | 30 × 8 × 8 = 1,920 |
| Redeemer Prime (r924) | 5,120 | 80 × 8 × 8 = 5,120 |
| Vastilok (r934) | 4,416 | 69 × 8 × 8 = 4,416 |
| Sarpa (r944) | 2,240 | 35 × 8 × 8 = 2,240 |
| Stropha (r904) | 60,154, critical 2.4x | 800 × 8 × (1 + 7 + 1.4) = 60,160 |

- Verification: confirmed (2026-12-29): every row recomputed from the cells; also the rear finisher of Desert Wind (r818: 2,600 / 10,401 = 1.6 and 6.4 times 250 × 6.5).

## 5. Findings

### R3-NT-01 (major) Three weapons' charged shots deal 2 to 4 times the module's damage

- **Spec:** 04 §3.2 (no such factor in `G`), §2.7 ("Bow charge scaling ... is therefore 1 for every data attack"), §2.14 rows 98, 117; 06 §6.4 and OQ-607; pipeline.md §7. In no register row.
- **Evidence:** the table in 4.1: readings of February 2022 and April 2023, exact to 0.2 %, PB22 O9 and O57 "verified vs object health Nullifier Bubbles"; verdicts in RA38 and in WF, which is maintained to Update 43 to 45;
  `W:Epitaph` L65 (absent on 2023-05-01, present on 2023-05-25) and `W:Epitaph_Prime` L57 "For charged shots bonus is multiplied by charge bonus (2x)" (a line about the Galvanized Shot bonus; that the shot itself is doubled is our reading of it). WF and RA38 give Staticor "~3.66x" without saying of what; 4.0 is the reading. No patch note on the four pages changes it.
- **Effect:** Epitaph's charged shot has no other hit, so its **whole damage is halved** today; Ballistica Prime's charged shot likewise. Staticor's charged direct hit is a quarter (44 instead of 176).
- **Correction:** a hand-authored factor `m_charge`, member of `G` (it multiplies the CO part, as the readings show), relative to the module value:

| Weapon | Attack | m_charge | Level |
|---|---|---|---|
| Epitaph | "Charged Shot" | 2 | reading 2022, 2023; stated |
| Epitaph Prime | "Charged Shot" | 2 | stated (its page); no reading |
| Ballistica Prime | "Charged Shot" | 2 | reading 2022, 2023 |
| Staticor | "Fully Charged Projectile" | 4 | reading 2022, 2023 |
| Staticor | "Fully Charged Explosion" | 1, flagged; alternatives 2 and 4 | stated: the charge raises "explosion damage by 20%" (`W:Staticor` L15; 88 to 106); nobody read it |
| Miter | "Charged Shot" | 1 | the module already holds it |

  The data build must check the module values that the factors belong to (300, 315, 76, 44, 106, 500) and fail if one changes; otherwise a wiki correction would double the damage a second time. Quick shots keep 1.0, with a note that readings lie 1 to 15 % higher.
- **Default now?** Yes, by the owner's rule (readings with a date). Test IGT-162, mainly for the Staticor explosion and Epitaph Prime.
- **Confidence:** high for Epitaph, Ballistica Prime and the Staticor direct hit; medium-high for Epitaph Prime; unknown for the Staticor explosion.
- Verification: confirmed, with corrections (2026-12-29): readings, module values, page texts and patch histories of the four pages checked; no spec or register row has the factor (AC-195 and AC-75 are the same kind of rule for other weapons and should share its field). Corrected: the Staticor page does speak about the charged explosion, which supports 1 as its default; the wording of the Epitaph pages. Default now: yes for the three attacks with readings; Epitaph Prime flagged.

### R3-NT-02 (major) An attached cloud or pulse makes two hits per tick on the struck enemy

- **Spec:** 04 §2.5 (D5), §2.13, §2.14 rows 27, 28, 79, 130; 06 §9.2 (E-6.24), §9.4 (E-6.25), OQ-611.
- **Evidence:** PB23, four notes: "The DoT spawns 2 instances / An AoE effect that behaves normally (unaffected by GalvCO) / An additional DoT on the target the grenade is attached to which is affected by GalvCO"; Mutalist Cernos "(negated by punchthrough)".
  Later sheets say only that the cloud is improved on the attached target (WF r25, r112, r209, r346) and neither confirm nor deny a second hit. Two things fit two instances without proving them: the CO page's two entries, and Hotfix 32.0.7, which
  fixed Torid, Mutalist Cernos and Pox "being unable to deal damage with their **radial attack**".
- **Effect:** table 4.2: +35 % to +62 % per tick in a usual build, +4 % for charged Mutalist Cernos, +100 % without CO.
- **Correction:** on the struck enemy, each tick is two instances: (a) the attached one with the row's CO; (b) the radial one with CO `none` and the cloud's falloff at the target's distance. Other enemies get (b) only. Each instance rolls its own crit and status (`inferred`).
  Weapons: Torid (normal form), Pox, Alternox (`verdict`); Mutalist Cernos (`verdict`; only (b) when the arrow passes through); Coda Pox and Alternox Prime (`inferred`). Store it as an instance count per attack, so that it can be set to 1.
- **Default now?** Yes: a first-hand verdict with a date beats a silent wiki. Flag it, since there is one tester, no numbers and an age of three and a half years. Alternative: one instance. Test IGT-160.
- **Confidence:** medium.
- Verification: confirmed as a verdict (2026-12-29): the four notes read as quoted; PB22, AM22, RA38 and WF have no second instance and do not deny one. Weak signs against it, added by verifier: `W:Mutalist_Cernos` "deals 5 Toxin damage per second" and `W:Torid` "guarantee that the enemy will take the maximum possible damage" describe one cloud. None is a test, so the dated verdict stays the default, flagged.

### R3-NT-03 (major) Angstrum's full charge multiplies every rocket by the number of rounds loaded

- **Spec:** 06 §4.3, §6.4, EC-06-44; register NF-1, which records only that a full charge empties the magazine; 04 §3.2.
- **Evidence:** PB22 O38: "at exactly 66% charge, it fires 2 rockets at 2x damage each ... at 100% charge, it fires 3 rockets at 3x damage each / This scales with magazine mods, so with 5 rockets (Primed Slip Magazine), it fires up to 5 rockets at 5x damage each";
  "both the impact and explosion"; "Multishot mods apply normally after this". PB23 C8 repeats the multiplier. The readings themselves (200 → 1,120) were taken with one round left, where it is 1.
- **Effect:** table 4.3: 3 times the damage of a magazine at base, 5 times at 5 rounds.
- **Correction:** a second firing mode, "Full Charge", for Angstrum and Prisma Angstrum: ammo cost n = the modded magazine, charge time n × CT, n rockets times multishot, factor n in `G` on impact and explosion; CO on the impact stays `adding` 1.0.
  A partial charge x fires floor(n·x) rockets at factor n·x (the note contradicts itself for 66 % to 99 %: first "fires 2 rockets", then "fires 3 rockets at up to ~2.97x"; 2 taken). The single tap keeps factor 1. Not for the Incarnon form.
- **Conflict:** PB22 says a tap fires at 1x whatever is loaded. RA38 r197 and WF r234 say "Shots do increasingly higher damage in magazine as it depletes". Keep 1x, flagged.
- **Default now?** Yes, flagged (verdict with factors, no raw numbers). Test IGT-161.
- **Confidence:** medium-high that the multiplier exists; medium for the factor n; low for taps.
- Verification: confirmed (2026-12-29): the note was read in full and gives factor = rounds loaded × charge fraction, for impact and explosion; arithmetic recomputed; both weapon pages are silent on a multiplier; neither the spec nor the register has it. The conflict about taps is real. Default as proposed, flagged.

### R3-NT-04 (major) The stance CO ratios of Exalted Blade and Desert Wind mix strikes with waves

- **Spec:** 07 §7.6 (E-7.21), §9.8 (E-7.43), EC-07-66, TV-07-22; 04 §2.12, EC-04-14, TV-04-46; register AC-192.
- **Evidence:** table 4.4. The author's own note on the row: "Multiplicative on wave projectiles, % number not properly representative (as the code is comparing the damage added as though it was standard +% damage, not total mult)". WF *Stance CO* r120, r124.
- **What is wrong:** the spec applies 1.22 to 1.30 (Exalted Blade) and 0.50 to 0.86 (Desert Wind) to the strikes and handles the waves separately, so the waves count twice. AC-192 replaces the ratio by values per hit, but says "the total of a whole combo stays right"; for these two weapons it does not,
  because the waves have their own rows.
- **Effect** on a strike with C = 1.6: Exalted Blade 11 % too high at A = 1.65, 17 % at A = 0; Desert Wind Neutral 15 % too low at A = 1.65, 25 % at A = 0.
- **Correction:** CO multiplier of every blade, fist and kick strike of both stances = the hit's own stance multiplier (ratio 1.0); Desert Wind "Heavy" input 2, hits 1 to 5: ratio **1/3** (WF *Stance CO* F121; CO on 100 % of a 300 % hit). The spec uses 1.0 there (blank column), which is 34 % too high at A = 1.65 and 70 % at A = 0. Waves only from their rows (04 §2.14 rows 188 and 189, AC-196).
  In TV-07-22 the blade strike is 750 + 750 × 1.6 = **1,950**, not 2,286. Remove the "r_in 1.28" alternatives of OQ-741 (b).
- **Default now?** Yes (readings per hit beat a percentage computed from them).
- **Confidence:** high.
- Verification: confirmed, with a correction (2026-12-29): readings and effects recomputed. Corrected: heavy input 2 of Desert Wind is 1/3 per hit, not 0.5 (0.5 is the total of the combo). AC-192 already replaces r_in by values per hit from the same tab, so an import by hit gives the right strikes; what it lacks is that the wave readings of both stances must not be imported with them, the sentence on the combo total, and the vectors.

### R3-NT-05 (major) Zylok pair: the blast takes CO from the direct hit's 500 or 400

- **Spec:** 04 §2.9, §2.14 row 148; register AC-65 (kept the wiki row, "conflict"); IGT-58.
- **Evidence.** (a) *The wiki row contradicts itself.* It says "Listed Values for Zylok Prime" with 776. `W:Zylok_Incarnon_Genesis` gives +76 to the Zylok and **+30** to the Prime, and the module has blasts of 600 and 700. So the Prime shows 730, the Zylok 676, and 776 = 700 + 76 exists on neither. It is a calculation error, not a reading.
  (b) *The same page's other rows* for hitscan explosions with an unequal base (Ambassador, Ferrox, Opticor, Opticor Vandal, Trumna) all say "CO-bonus scales off hitscan damage".
  (c) The keeper of WF "filled in info for Zylok Incarnon" in Update 39.1.3 (changelog r33) and explains it in *How to test* r48 to r51: "it scales off 500 damage when it should be scaling off 700+30", 0.685. RA38 r213: 400 / 676. Both rows are first-hand, not gold.
  (d) *Dates.* The wiki row came on **2024-12-02** (revision 2646636, comment "Added more hitscan aoes to the list", no test named). The Genesis page had +30 for the Prime since 2023-10-18, so 776 was wrong when it was written. The WF row ("Filled in info for Zylok Incarnon", Update 39.1.3) is later than the wiki's; RA has the Zylok only in its tab 38.0.12, not in 32.2.10, so its exact date is open.
- **Effect** at A = 2.2, C = 2.4 with the flat: Zylok Prime 3,536 instead of 4,016 (−12 %), Zylok 3,123 instead of 3,603 (−13 %).
- **Correction:** row 148: `adding`, `co_ref = parent`, `direct_target_only`, `flat_excluded`, bonus 500 (Prime) and 400 (Zylok), ratio to the unflatted blast 0.7143 and 0.6667. Alternative: own base.
- **Default now?** Yes: two first-hand verdicts beat a wiki entry whose number is impossible. This changes AC-65's position, so the manager should confirm it.
- **Confidence:** high that the wiki's number is wrong; medium-high for 500 and 400 (no raw reading).
- Verification: confirmed, with a correction (2026-12-29): cells, formulas, font colours (neither row is gold), Genesis values and arithmetic checked. Corrected: the date of the wiki row, found by reading the page revisions; 2699056 only added the row of the direct hit. The correction strengthens the finding: AC-65's reason for keeping the row ("neither side can be dated") no longer holds, and WF's later first-hand verdict wins by the owner's rule. It still reverses a register position, so the manager confirms it.

### R3-NT-06 (major) The Alternox pulses are not scheduled at all

- **Spec:** 06 §9.4, last sentence: "Alternox/Simulor singularity attacks, are not scheduled (flagged as unsupported)". AC-69 (3) gives the pulses a CO row and AC-82 a limit of one sphere, but neither schedules them.
- **Evidence:** the module has "Alt-Fire Damage over Time" with `EffectDuration = 10`, `FireRate = 1` and a parent link; `W:Alternox` L9: "pulses once per second over 10 seconds before exploding".
- **Effect:** per alternate fire on the struck enemy, 10 × 50 of 650 damage are missing (77 %); with R3-NT-02, 1,000 of 1,150.
- **Correction:** schedule them by E-6.25 (10 ticks, 1 per second), at most one sphere, explosion at 10 s or when the next alternate fire detonates it. The fields come from the module, although it gives the attack no `ShotType`.
- **Confidence:** high; the time of the first pulse is not stated.
- Verification: confirmed (2026-12-29): spec sentence, module fields (`EffectDuration` 10, `FireRate` 1, `Trigger` "DoT", no `ShotType`; explosion delay 10) and page checked; 500 of 650 = 77 %. PB23 r9 is a reading of one pulse (50 to 212). Added by verifier: the same sentence leaves out the Synoid Simulor's singularity, which the module lists as "Fully Stacked Orb Singularity", 50 per tick, `FireRate` 4, `EffectDuration` 20, so up to 80 ticks or 4,000 damage; the plain Simulor has the state on its page (L46) but no attack in the module. That is no lead of the notes and was not worked out; it needs its own look.

### R3-NT-07 (major, needs a test) Exalted Blade light waves: multiplying, or adding twice

- **Spec:** 04 §2.14 row 188 (adding, 2.0), register AC-196 ("settled"), 07 OQ-741.
- **Evidence:** the reading of April 2023 (11,256 from 1,819) fits **both**: at A = +100 % "multiplying" gives (1 + 1)(1 + C) and "adding 200 %" gives 1 + 1 + 2C, which are equal. Its author calls it multiplicative. The other side is one chain of copies: RA38 r303 (`=500/250`, "CO scales off of 500 Damage instead of 250", Update 38.0.12), then WF r426, then the wiki (2026-09-07).
  WF's present keeper added only the **heavy** wave himself (changelog r37, Update 39.1.3), and that one "Multiplies" (r427). RA38 r304 also claims 400 % for direct contact, which PB23 and WF *Stance CO* r124 contradict. Both light-wave results are older than the wave changes of Update 38.5.
- **Effect** at C = 1.6: multiplying is 38 % lower than adding 2.0 at A = 0, equal at A = 1, 18 % higher at A = 1.65, 39 % higher at A = 2.65.
- **Correction:** keep `adding` 2.0 (the later first-hand verdict, and the wiki's row), change its state from settled to `conflict`, alternative `multiplying` 1.0. Test IGT-163 is the most useful one of this list after the clouds and Angstrum.
- **Confidence:** low which is right.
- Verification: confirmed (2026-12-29): 11,256 fits both rules exactly (2.003 as adding, 1.001 of "multiplying"); the four percentages recomputed; the wiki row dates from 2026-09-07 (revision 2806085). Added by verifier: the checklist `W:Condition_Overload_(Mechanic)/Testing` L1282 marks the Exalted Blade family as tested, "Multiplicative". It speaks for the whole weapon and ranks below the row of the attack, so adding 2.0 stays the default, but the wiki too has both answers: `conflict` is right.

### R3-NT-08 (minor, only with the stealth switch on) Exalted melee weapons have a stealth multiplier of 4, not 8

- **Spec:** 04 §7.1 (E-4.16), §7.2 (E-4.17); 07 OQ-721.
- **Evidence:** readings in 4.5 for Desert Wind Prime and Valkyr Prime Talons; the notes say "applied to both finishers and regular attacks". `W:Exalted_Blade` L41 gives 3200 % for a prompted finisher = class multiplier 8 × 4, which fits. `W:Serene_Storm` L38 gives 6400 % = 8 × 8, which the reading refutes.
- **Effect** with stealth on: non-critical hits half of today's value; critical hits at 2x: 5 instead of 9.
- **Correction:** SDB = 3 for the exalted melee weapons at maximum rank (instead of 7). `reading` for Desert Wind and Valkyr Talons, `inferred` for Exalted Blade (from its page; `W:Finisher` L146 disagrees with 16x and a final 128x, that is 8x), Iron Staff and Shadow Claws. The formula by rank is unknown.
- **Default now?** Yes. The readings are older than the exalted rework of Update 38.5, whose notes name no stealth change. Test IGT-164.
- **Confidence:** high for the two weapons in 2023; medium today and for the others.
- Verification: confirmed (2026-12-29): readings recomputed; quotes of both ability pages checked; the notes on Update 38.5 on `W:Exalted_Weapon` do not mention stealth. Added: the table of `W:Finisher` contradicts the ability page for Exalted Blade, so its value is flagged and not only inferred.

### R3-NT-09 (major) Tysis deals three ticks, not two

- **Spec:** 06 §9.4 (fallback for `FireRate` 0; "Tysis: 2 ticks over `EffectDuration` 2"), OQ-611, TV-06-27 (c). In no register row.
- **Evidence:** `W:Tysis` L29: "The 81 Corrosive damage is dealt in 3 ticks of 27 damage, over the course of 2 seconds", and L31: with punch through "they will instead receive 1 tick". WF r361 counts 59 × 3 for the Coda Tysis. PB23 C79 speaks of "extra 2 DoT hits", which would fit one tick at the hit and two after it.
- **Effect:** 49 + 54 = 103 instead of 49 + 81 = 130 per dart (−21 %).
- **Correction:** tick count 3 for Tysis and Coda Tysis (h, h + 1, h + 2), by hand; 1 on enemies that are passed through; CO stays `none`.
- **Default now?** Yes (the wiki states it with numbers). Test IGT-167 is a check.
- **Confidence:** high for Tysis; high for the Coda too: "The 177 Corrosive damage is dealt in 3 ticks of 59 damage over the course of 2 seconds" (`W:Coda_Tysis`, Notes; missed at first).
- Verification: confirmed (2026-12-29): both pages, the module (27 and 59, `FireRate` 0, `EffectDuration` 2) and E-6.25 checked; no register row. E-6.25 gives ceil(2 × 1) = 2 ticks, so the count must be a field of its own. That the first tick falls on the hit is inferred. The Coda page adds that a dart hitting a wall or the floor explodes and gives everybody touched the full DoT.

### R3-NT-10 (minor, finisher mode only) Gunblade front finishers use the damage of one pellet

- **Spec:** 04 E-4.17 (uses the melee attack's Y), 07 §9.11.
- **Evidence:** 4.5; note D924: "performs a gunshot, using the weapon's shot damage (single shot/pellet) as the base damage". The five shot values equal today's module, except Stropha: 800, listed 700.
- **Effect:** the spec gives 6.0 times too much for Redeemer, 2.7 for Redeemer Prime, 4.0 for Vastilok, 4.6 for Sarpa, and 0.28 of the real value for Stropha.
- **Correction:** front finisher of a gunblade: base = "Ranged Attack" of one pellet; Stropha 800. The extra shot fired in the aim direction is one normal pellet and is left out. Stropha's CO multiplier is 1.75 instead of 8 (r907); the tester has no explanation.
- **Confidence:** high for the numbers of 2023.
- Verification: confirmed (2026-12-29): five weapons recomputed from the cells; ratios 6.00, 2.65, 4.04, 4.57 and 0.275; `W:Finisher` gives gunblades 8x and no base.

### R3-NT-11 (minor, finisher mode only) Valkyr Talons: two descriptions of the finisher

- **Spec:** 07 table 9-E, 04 E-4.17.
- **Evidence:** the wiki has a stealth finisher of 4x ("32x" in the end) and front and back finishers of 16x. The sheet reads one hit of 8 with a stealth multiplier of 4, front and rear. The products agree without a crit (4 × 8 = 8 × 4 = 32) and differ with one: 4 × (7 + 2) = 36 against 8 × (3 + 2) = 40, and the reading is 40.0.
  The +300 % of the note is **not** in that reading; the note ties it to the moment "the weapon name is displayed".
- **Correction:** 8 × with SDB = 3; +3.00 in Σ finisher as an option, off, flagged. Test IGT-166.
- **Confidence:** high for 8 × 4; low for the +300 %.
- Verification: confirmed (2026-12-29): 10,001 / 250 = 40.0 for front and rear; 4 × (8 + 1) = 36, 8 × (4 + 1) = 40; the note's +300 % is not in the reading.

### R3-NT-12 (minor) Small corrections

1. **Ballistica Prime charged, CO base** (row 98: 38, ratio 0.5): the reading 742 is met exactly by the quick shot's **40** (2 × (83.125 × 3.2 + 43.75 × 2.4) = 742.0); 38 gives 731.5. Ratio 40 / 76 = 0.5263. Effect 1.4 % at that build.
2. **Flat Incarnon damage under the charge multiplier.** Miter's Evolution II gives +77. The spec adds it to 500 (577). If the doubling also covers it, the shot is (250 + 77) × 2 = 654 (+13 %). WF assumes that for the Miter (r77: 100 / (250 + 77)) but not for Ballistica Prime (r241: 80 / (160 + 3)). Nobody measured it. Keep 577, flagged; test IGT-165.
3. **Sniper combo counts the current shot** (first item of OQ-607): Sporothrix (combo minimum 1) reads 2,624 on the first scoped shot against 1,749, factor 1.500 (PB23 r121, April 2023). Close that item as `reading`.
4. **1/32 grid.** Tenet Diplos (28 base, 27.6 % Cold) gives 37.7 on a Charger with 1/32 steps and 35.2 with the sheet's 1/16; the game showed 38. Without any rounding the sum is 37.7 as well, so the reading excludes 1/16 but does not prove 1/32. The sheets' "expected" values carry this error (7 % here).
- Verification: corrected (2026-12-29): (1) 735.5 to 731.5 and "under 1 %" to 1.4 %; (2) +77 (`W:Miter_Incarnon_Genesis` L50) and +3 for Ballistica Prime checked, 654 / 577 = +13.3 %; how WF meant its two formulas is our inference; (3) factor 1.500 confirmed, `SniperComboMin` = 1; (4) weakened as above.

### R3-NT-13 (major) The Phantasma pair's plasma bomb is evaluated at one round's damage (added by verifier)

- **Spec:** 06 EC-06-45, OQ-607 ("data attack as is", CT 1, cost 2, impact 15, explosion 73). The spec knows that the damage depends on the charge and does not model it; no register row.
- **Evidence.** *Readings:* PB22 Primaries r82 and PB23 r102, r104: unmodded impact **165**, 701 with A = 1.65 and C = 1.6 (165 × 4.25 = 701.25), on both weapons. 165 = 11 × 15, and the magazine is 11. *Stated:* `W:Phantasma` "Damage dealt by the plasma bomb is directly proportional
  to the amount of ammo consumed during the charge", "Charge rate consumes a set 11 ammo per second", "Modding to increase magazine capacity will allow a longer total charge, and thus more damage". *Verdicts:* bomblets do "not scale with charge level" (RA38 r154, r156; RA31.1.7 r95), against the page's "the explosion and its projectiles".
- **Consequence.** The data attack mixes three states: the damage of 1 round, the cost of a tap (2) and the time of a full magazine (1 s).
- **Correction:** firing mode "Full Charge": cost n = modded magazine, charge time n / 11 s (not changed by fire rate), impact 15 · n, explosion 73 · n, five bomblets unchanged; CO on the impact `adding` 1.0 on 15 · n. A tap: 2 rounds, impact 30.
  The factor on the explosion is **flagged**: the page names 15 and 73 together, which gives 73 per round (803 at 11); WF r181 and RA38 r153 count a tap as 30 / (30 + 73), which gives 36.5 per round (401.5 at 11).
- **Effect** without mods, one target, with the bomblets (105): 1,073 or 671.5 per full charge against 193 per data attack. With an assumed cycle of charge + 0.5 s + 0.5 s reload that is 4.4 or 2.8 times today's damage per second.
- **Default now?** Yes for the impact (readings of two dates and the wiki), yes but flagged for the explosion. Test IGT-168.
- **Confidence:** high for the impact; medium for the explosion.
- Verification: added by verifier (2026-12-29); one pass, nobody has checked it a second time.

### R3-NT-14 (minor) Exalted Blade Neutral: two percentages of the stance data differ from the readings (added by verifier)

- **Spec:** 07 §9.8 (E-7.43 takes the `Ranged` percentages of `Module:Stances/data`), OQ-736.
- **Evidence:** PB23 *Melee Stances sheet v2* r2625, unmodded, April 2023: blade and wave of inputs 1 to 5 are 300 / 300, 300 / 300, 100 / 100, 100 / 100, 300 / 300. The module has 300 / 300, 300 / **100**, **200** / 100, 100 / 100, 300 / 300. In all 17 pairs of the sheet the wave equals the blade (0.993, the distance), as
  `W:Exalted_Blade` L19 says: waves "have the same base damage as the attacks that release them". Forward, Forward Block and Block agree with the module. The sheet also reads a wave on the slide, which supports the Decision of E-7.43; its slide value is 214 % against the module's 200 % and is not explained.
- **Effect:** one Neutral loop adds up to 2,200 % instead of 2,100 % (+5 % without mods).
- **Correction:** light waves take the percentage of the strike that releases them; Neutral input 3 is 100 %, alternative 200 % (module), flagged. The module has no test behind it, but the stance may have changed since 2023; the notes on Update 38.5 name no change of multipliers. Read together with IGT-163.
- **Confidence:** high for the waves (reading and page); medium for the blade of input 3.
- Verification: added by verifier (2026-12-29); one pass.

## 6. In-game tests

Proposed for a new "Session 19: leads from the testers' cell notes", in the form of IGT-41. Read non-critical hits on an unarmored target that is neutral to the damage type, unless the text says otherwise.
**Warning for every test with an exalted melee weapon:** by PB23 A815, activating it while enemies with paused AI are present leaves the stealth multiplier on. Activate it first, then spawn, and check one plain hit.

### IGT-160 Does an attached cloud hit the struck enemy twice per tick?

- Status: **needed**: one tester's verdict of April 2023 without numbers; the wiki is silent.
- Settles: R3-NT-02; part of OQ-611
- Impact: +35 to +62 % per tick on Torid, Pox, Alternox and Mutalist Cernos clouds with CO, +100 % without
- Setup: one enemy alone, no multishot, no damage mod. Galvanized Aptitude at 2 stacks (Pox: Galvanized Shot at 3), 2 statuses from another source. Fire one shot that sticks to the enemy and list the numbers of a single tick. Repeat without CO and count the numbers per tick. For Alternox also count the pulses of one sphere.
- Expected:
  - two instances: Torid 104 and up to 40 (the radial one falls off with distance); Pox 140 and 20; Alternox 130 and up to 50; Mutalist Cernos charged 333 and 5, uncharged 13 and 5
  - one instance (spec): only 104; 140; 130; 333 or 13
  - without CO: two numbers per tick, or one
- Source: PB23 Primaries C9, C76, C137, Secondaries C59
- Result:

### IGT-161 What does each Angstrum rocket deal at full charge, and does a tap change as the magazine empties?

- Status: **needed**: factors stated in February 2022 without raw numbers; two sheets disagree on the tap.
- Settles: R3-NT-03; NF-1 (Angstrum)
- Impact: 3 times the damage of a magazine, 5 times with 5 rounds
- Setup: Angstrum, no mods, 3 rounds, normal form. (a) Full charge at a large target close by; read each impact and explosion. (b) Release between 66 % and 99 %. (c) Three taps in a row, noting each. (d) Repeat (a) with a magazine mod.
- Expected:
  - (a) impact 600 and explosion 750, three times (PB22); 200 and 250, three times (spec)
  - (b) two rockets of 400 to 594 impact (PB22); 200 (spec)
  - (c) 200 / 200 / 200 (PB22, spec); rising (RA38, WF)
  - (d) impact 200 × rounds loaded
- Source: PB22 Secondaries O38; RA38 r197; WF r234
- Result:

### IGT-162 Do charged shots deal more than the listed damage?

- Status: **partly answered by a reading of February 2022 and April 2023 (R-G)**: Epitaph, Ballistica Prime and the Staticor direct hit. Still needed for the Staticor explosion and Epitaph Prime.
- Settles: R3-NT-01; OQ-607 (charge)
- Impact: factor 2 on Epitaph and Ballistica Prime, factor 4 on Staticor's charged direct hit
- Setup: no mods, body shots, full charge. Read direct hit and explosion separately, then a quick tap.
- Expected:
  - Epitaph 600 (reading) or 300 (module); Epitaph Prime 630 or 315; Ballistica Prime 152 per bolt or 76
  - Staticor direct hit 176 (reading) or 44; its explosion 106 (module), 212 (2x) or 424 (4x)
  - quick shots: 100, 44 and 40, or up to 15 % more
- Source: PB22 Secondaries r9, r20, r50; PB23 Secondaries r15, r35, r70
- Result:

### IGT-163 Does Condition Overload add or multiply on Exalted Blade's light waves?

- Status: **needed**: the readings fit both rules, because they were taken at +100 % damage.
- Settles: R3-NT-04, R3-NT-07, R3-NT-14; AC-196, OQ-444, OQ-736 (percentages), OQ-741
- Impact: 38 % lower to 39 % higher on every light wave
- Setup: Excalibur (its passive gives +10 % melee damage), Strength 1.0, Exalted Blade with Condition Overload only, 2 statuses (C = 1.6). Neutral input 1 (300 %) at point blank. Read blade and wave separately. Repeat with Primed Pressure Point.
- Expected:
  - wave: 3,225 (adding 2.0); 2,145 (multiplying); 2,025 (adding 1.0)
  - blade: 2,025 (ratio 1.0); 2,361 (spec, 1.28)
  - with Primed Pressure Point, wave: 4,462.5 (adding 2.0); 5,362.5 (multiplying); 3,262.5 (adding 1.0). This is the stronger half of the test: without a damage mod "multiplying" and "adding 1.0" are only 6 % apart (added by verifier)
  - if the passive does not count, as in PB23's modded readings: 3,150 / 1,950 / 1,950 and 4,387.5 / 5,167.5 / 3,187.5 (added by verifier)
  - without mods, inputs 2 and 3: wave of input 2 825 (reading) or 275 (module); blade of input 3 275 or 550 (R3-NT-14, added by verifier)
- Source: PB23 *Melee Stances sheet v2* r2625 to r2629; WF r426, r427
- Result:

### IGT-164 Is the stealth multiplier of exalted melee weapons 4 or 8?

- Status: **partly answered by a reading of April 2023 (R-G)**: 4 for Desert Wind and Valkyr Talons. Needed for Exalted Blade, Iron Staff and Shadow Claws, and as a check after Update 38.5.
- Settles: R3-NT-08; OQ-721
- Impact: factor 2 on non-critical hits while the stealth switch is on
- Setup: maximum rank, no mods, Strength 1.0, a blinded enemy. One 100 % strike, compared with the same strike on an alerted enemy.
- Expected: 1,000 against 250 (4x); 2,000 (spec, 8x). Excalibur's passive raises both by 10 %.
- Source: PB23 *Finishers Test Sheet* A815, A845
- Result:

### IGT-165 Does the charge multiplier also double the flat damage of an Incarnon perk?

- Status: **needed**: WF assumes it for the Miter and not for Ballistica Prime; no numbers.
- Settles: R3-NT-12 (2)
- Impact: 13 % on Miter's charged shot with Evolution II
- Setup: Miter with the Incarnon adapter and the +77 perk, normal form, no mods, full charge. The same with Ballistica Prime (+3).
- Expected:
  - Miter 654 (doubled) or 577 (spec)
  - Ballistica Prime per bolt 158 (doubled), 155 (not doubled) or 79 (no charge multiplier)
- Source: WF r77, r241
- Result:

### IGT-166 What do Valkyr's and a gunblade's front finishers deal?

- Status: **partly answered by a reading of April 2023 (R-G)**. Needed for the +300 % of the Talons.
- Settles: R3-NT-10, R3-NT-11
- Impact: finisher mode only; factor 4 for the Talons, 0.28 to 6 for gunblades
- Setup: no mods, Strength 1.0, stealth conditions met. (a) Valkyr Talons drawn, front finisher. (b) Redeemer Prime, front finisher.
- Expected:
  - (a) 8,000 (8 × 4); 32,000 (with the +300 %)
  - (b) 5,120 (one pellet) or 13,568 (spec)
- Source: PB23 *Finishers Test Sheet* A845, D924
- Result:

### IGT-167 How many ticks does a Tysis dart deal?

- Status: **settled by the wiki (R-F)**: `W:Tysis` L29, three ticks of 27. A check only.
- Settles: R3-NT-09; part of OQ-611
- Impact: 21 % of the damage of a dart
- Setup: one dart, no mods, one enemy; count the Corrosive numbers and note when the first appears.
- Expected: three of 27 (wiki); two (spec)
- Source: `W:Tysis`; PB23 Secondaries C79
- Result:

### IGT-168 What does the Phantasma's plasma bomb deal at full charge? (added by verifier)

- Status: **partly answered by a reading of February 2022 and April 2023 (R-G)**: impact 165 at 11 rounds. Needed for the explosion and the bomblets.
- Settles: R3-NT-13; OQ-607 (Phantasma), EC-06-45
- Impact: factor 11 on the impact, 5.5 or 11 on the explosion
- Setup: no mods, full magazine of 11, not Revenant. (a) Tap the alternate fire at one enemy and note the rounds used. (b) Hold until the magazine is empty. Read impact, explosion and one bomblet each time, at a body shot.
- Expected:
  - (a) with 2 rounds: impact 30, explosion 146 (73 per round) or 73 (36.5 per round)
  - (b) impact 165; explosion 803 (73 per round), 401.5 (36.5 per round) or 73 (no scaling)
  - bomblets 3 and 18 in both cases (RA), or more in (b) (page)
- Source: PB22 Primaries r82; PB23 Primaries r102, r104; `W:Phantasma`, Notes; WF r181
- Result:

**IGT-58 (Zylok)** exists; with R3-NT-05 its status would become "answered by a verdict (R-G)". Session 19 would add 9 tests: 4 needed (160, 161, 163, 165), 4 partly answered by a reading (162, 164, 166, 168), 1 settled by the wiki (167).

- Verification: corrected (2026-12-29): every expected number recomputed; ids 160 to 169 are free and reserved for this ticket (`docs/project/ticket-plan.md`). IGT-163 extended, IGT-168 added. For IGT-160 note that the cloud itself applies a status, so prime with that type among the two.

## 7. Corrections to earlier files

| File | Says | Correct |
|---|---|---|
| notes file §1, §6 (1) | the second tick "doubles the cloud damage" | only without CO; +4 to +62 % with it (4.2) |
| notes file §4, Exalted Blade | "a different claim from multiplicative. Not resolved here" | at the tester's +100 % damage the two claims give the same number; the percentages are explained in 4.4 |
| notes file §5, Ballistica Prime | the reading "gives 53 %, between the wiki's 50 % and the note's 55 %" | it is 40 / 76 = 52.6 %, the quick shot |
| notes file §6 (2) | the four charged shots as one group with "up to 2x" | relative to today's module: Miter 1x, Epitaph and Ballistica Prime 2x, Staticor 4x |
| notes file §4, Tenet Diplos | "put down to rounding" | true: the sheet rounds to 1/16; the game does not (1/32 fits) |
| `gap-analysis-2026-12.md` GAP-05 | Javlok's +360 "not found" | AC-83 has it. The points on Tenet Plinx (AC-75) and Corinth (NF-2, BP-16) are covered too |
| register AC-65 | "neither side can be dated against the other" | the wiki row dates from 2024-12-02, before the WF row (Update 39.1.3), and its 776 is impossible (R3-NT-05) |
| register AC-192 | "the total of a whole combo stays right" | not for Exalted Blade and Desert Wind (R3-NT-04) |
| register AC-196 | Exalted Blade waves settled | conflict (R3-NT-07) |

- Verification: corrected (2026-12-29): each "Says" compared with its file; AC-65 date corrected. AC-192 stays right for the stances without waves.

## 8. Open points

1. **Do the readings still hold?** All are from February 2022 or April 2023. No patch note on the weapon pages reverses one, but undocumented changes are possible.
2. **Staticor's charged explosion.** Unknown whether the 4x applies. If it does, the explosion is 424 instead of 106. The page's "+20%" speaks for 106.
3. **Charged attacks without a reading** (list in 4.1). A hidden multiplier there would be unnoticed. Cinta, Evensong, Nunchasa, Vadarya Prime and Velocitus deserve one unmodded reading each in IGT-162.
4. **Crit and status of the second cloud instance** are assumed to be rolled separately. UNVERIFIED.
5. **Stealth bonus of exalted weapons below maximum rank:** no source.
6. **Kuva Bramma and Kuva Zarr bomblets:** whether the progenitor bonus enters their CO part is "Not Tested", "Likely full" (RA31.2 E72, E132). The spec includes it; keep, `inferred`.
7. **Phantasma's charge:** now worked out in R3-NT-13; open are the factor of the explosion and whether the bomblets scale.
8. **The wiki modules changed today.** Revision 2839254 (2026-12-29) of the secondary module sets a fire rate of 1.5 for Zylok and Zylok Prime (cached: 1.8) and says "Tested: Kuva Nukor uses 0.5 ammo per tick"; revisions 2839253 and 2839255 changed the primary and melee modules. The cache of 2026-12-28 no longer matches. (Verified: revisions and comments seen; the comment names the Public Export and the Arsenal as the source of 1.5.)
9. **Synoid Simulor's singularity** is not scheduled either (see the verification of R3-NT-06). Added by verifier.
10. **Why Excalibur's +10 % is missing from the modded readings** of PB23 (4.4) is unknown. Added by verifier.

## 9. Verification

One pass on 2026-12-29 with own scripts; nothing in `docs/`, the notes file or the test list was changed.

| Rebuilt | Rows | Differed |
|---|---|---|
| Cell notes against the appendix of the notes file | 300 | 0 |
| PB23 readings against the sheet's base, the sheet's "expected" formula and the module | 212 | 1 missed deviation (Phantasma pair) |
| PB22 unmodded readings against the module | all rows of three tabs | the same one; the rest are crits, progenitor bonuses, damage types or later weapon changes |
| 4.1 charge factors | 13 | 1 (2.017, now 2.029) |
| 4.2, 4.3 | 10 | 0 numbers; 1 wrong label ("assumption") |
| 4.4 readings and stance percentages | 68 and 10 | 1 (heavy input 2 of Desert Wind) |
| 4.5 finishers | 7 | 0 |
| Expected values of the tests | 8 tests | 0; one extended (163), one added (168) |

By hand: the wiki pages and module fields behind every finding; the revisions of the CO page for the Zylok, Miter, Epitaph and Exalted Umbra Blade rows; revisions of the Zylok Genesis and Epitaph pages; font colours of the WF and RA38 rows; the spec sections and register rows named in each finding.

**Verdicts.** 14 findings: 7 confirmed as written (02, 03, 06, 07, 08, 10, 11), 5 confirmed or kept with a correction (01, 04, 05, 09, 12), 2 added by verifier (13, 14). None refuted. 29 lead rows: 25 confirmed, 3 corrected (L03, L04, L13), 1 only partly checked (L22).

**Not checked:** forum threads (refused by the proxy); the percentages of the *Compression* tabs (L22); the split of the smaller note groups in section 3; the 61 other stances of AC-192; whether any reading of 2022 or 2023 still holds in the game.

## 10. Refuted during verification

- "The wiki row [Zylok] came on 2025-10-10 (revision 2699056)": it is in the page since revision 2646636 of 2024-12-02.
- "Desert Wind 'Heavy' input 2, hits 1 to 5: ratio 0.5": 0.5 is the total of the whole heavy combo; the hits have 1/3.
- "No other charged attack with a reading deviates, apart from Tenet Plinx": the Phantasma pair reads 11 times the module's impact.
- "38 gives 735.5 ... Effect under 1 %" (Ballistica Prime): 731.5, 1.4 %.
- "This supports E-3" (Tenet Diplos): the unrounded sum gives the same 37.7.
- "The 0.5 s is our assumption" (Angstrum's charge per rocket): it is stated on the weapon's page.
- "the others silent" (wiki on Miter and Staticor): the Miter's CO row states the 2x, the Staticor's page states +20 % for the charged explosion.
