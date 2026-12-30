Status: draft (tests proposed 2026-12-28, revised the same day after the owner's two rules on sources, R-F and R-G; session 21 added 2026-12-30; no results of our own yet)

# In-game tests proposed by the 2026-12 audits and research round two

**Tests are needed only where neither a recent tested result nor the wiki answers.** The owner decided on 2026-12-28 that the wiki has the
final say (ruling R-F) and, later that day, that recent tested data from a reputable spreadsheet is relied on until proven false (ruling R-G;
both in the [register](../../docs/mechanics/audit-2026-12-register.md) section 5). Each test has a "Status" line:

- *needed*: silence, a contradiction, or only a second-hand report;
- *partly settled* or *partly answered*, with the part that is still open;
- *settled by the wiki (R-F)*, with the page that settles it;
- *answered by a reading of <date> (R-G)*: a tester published the numbers; *answered by a verdict (R-G)*: a tester published only the result.
  Rows are named as in `research/findings/round2-2026-12-community-sheets.md` §2.

Settled and answered tests stay here as checks that nobody has to run, except the two control tests below. Nothing waits for a test. A result
that contradicts a reading or a verdict replaces it; one that contradicts the wiki goes to the owner and does not change a number by itself.

**Control tests.** The readings are from February 2022 and April 2023. Two short tests in the current version show whether they still hold:
**IGT-03** (Scourge: the primary fire multiplies, the throw adds) and **T-6** (Opticor charged shot: 100 % or 50 %). If either fails, the
other readings need a fresh look before they are trusted.

| | Tests | Needed | Partly open | Settled by the wiki | Answered by a reading | Answered by a verdict |
|---|---|---|---|---|---|---|
| First round, IGT-01 to IGT-83 | 83 | 33 | 11 | 34 | 2 | 3 |
| Round two (T-A to T-10, R2-T1 to R2-T12, CS-T01 to CS-T15) | 39 | 6 | 3 | 12 | 14 | 4 |
| Spreadsheets (SH-T1 to SH-T3) | 3 | 2 | 1 | 0 | 0 | 0 |
| Session 21, IGT-200 to IGT-219 | 20 | 20 | 0 | 0 | 0 | 0 |
| Total | 145 | 61 | 15 | 46 | 16 | 7 |

**Why the needed ones matter.** They cover the points where our numbers rest on an assumption. Rules that had only the inspiration as a
source will be added here by the spec tickets (sessions 16 to 18). Where an "Expected" line below names the inspiration, it is one possible
explanation, not evidence; "spec" and "current" mean the spec as it was before the audit.

**For the person running the tests.** Run each test in the Simulacrum unless it says otherwise. Fill in the "Result:" line with
the date, the game version (hotfix number), the exact build (weapon, mods with ranks, arcanes, frame and Ability Strength), the
enemy with its level and options, and the raw numbers you read, not only which hypothesis won. Say how many repeats you made,
and note anything that differed from the setup. If the numbers fit no hypothesis, write them down anyway: that is a result too.

Unless a test says otherwise: one target, unarmored, of a type that is neutral to the damage used, no weak-point hit, non-critical
numbers, before display rounding. "2 statuses" means two different statuses applied beforehand by another source; C is the
Condition Overload sum. "Spec" is what the damage spec does today, "page" is a wiki page.

The first 83 tests are in 15 sessions, merged from the 96 proposals in section 6 of the eight audit files; the 39 tests of round two
and three tests from the spreadsheets (SH-T1 to SH-T3) follow after the sessions under their own ids. Session 21 holds 20 tests for the
open questions of documents 00 to 03 (research round three and round 2 of the tickets). Sessions, and tests inside a session, are
ordered roughly by how much the answer changes damage numbers and how many weapons it affects; each session groups tests that
share weapons or targets. `AC-nn` is a cluster of the
[register](../../docs/mechanics/audit-2026-12-register.md). "Source" names the audit and the number of the proposal in its section 6
(CO co-family, DP direct-pipeline, DE dot-enemy, FB frame-buffs, GC game-changes, ML melee, RG ranged, WB weapon-bonuses).

## Session 1: Condition Overload basics (rifles and pistols with a Galvanized mod)

Needs: Any adding-CO weapon with a Galvanized mod, Scourge, Vadarya Prime, Kuva Ogris or another untested projectile weapon; two different statuses applied beforehand by another source.

### IGT-01 Does the body-part multiplier apply to the CO part of a hit on an adding weapon?

- Status: **needed**: no page states it in general; the Innodem page says no for that weapon. The same question for critical hits is answered (CS-T05).
- Settles: AC-69; OQ-001
- Impact: every head or weak-point hit on every adding-CO attack
- Setup: Any weapon whose CO behaviour is adding, Galvanized mod at full stacks. One head hit and one body hit, each with CO and without CO.
- Expected:
  - spec: the CO part scales with the head multiplier
  - Innodem page formula: the CO part does not scale with it
- Source: CO 11
- Result:

### IGT-02 Does a projectile weapon without any CO evidence add or multiply?

- Status: **answered by a reading of April 2023 (R-G)**: Kuva Ogris' rocket itself, 35 → 149 = 4.25 × base, adding (PB23 Primaries r87).
- Settles: AC-60, AC-114; OQ-409
- Impact: factor 1.6 to 1.9; 26 attacks without evidence, about one gun projectile in three
- Setup: Kuva Ogris rocket impact, Coda Tysis, Riot-848 or another weapon of the list in finding AUD-CO-14. Serration or Hornet Strike plus the Galvanized mod at full stacks, 2 statuses.
- Expected:
  - rifle (C = 1.6): 4.25 × base if adding, 6.89 × base if multiplying
  - pistol (C = 2.4): 5.6 × base if adding, 10.88 × base if multiplying
- Source: CO 10
- Result:

### IGT-03 Does the Scourge primary fire add or multiply CO?

- Status: **answered by a reading of April 2023 (R-G)**: the primary fire multiplies (PB23 r114: 70 → 482), the throw **adds** (r115: 145 → 618). **Kept as control test 1**: the readings are more than three years old, and this one gun shows both behaviours.
- Settles: AC-69
- Impact: factor 1.62 on both fires of Scourge and Scourge Prime (defaults since R-G: primary fire multiplying, throw adding)
- Setup: Scourge primary fire direct hit (70 base), Serration, Galvanized Aptitude at 2 stacks, 2 statuses. Repeat with the spear throw (150 base).
- Expected:
  - primary fire adding: 297.5; multiplying: 482.3
  - spear throw adding: 637.5; multiplying: 1,033.5
- Source: CO 3
- Result:

### IGT-04 Does Vadarya Prime's own shot receive CO?

- Status: **settled by the wiki (R-F)**: the CO page's `/Testing` list and `W:Vadarya_Prime`: adding, 1,700. Not needed; a check only.
- Settles: AC-62
- Impact: factor 1.6 on one sniper rifle
- Setup: Vadarya Prime body shot (400 base), Serration, Galvanized Aptitude at 2 stacks, 2 statuses.
- Expected:
  - adding: 1,700
  - none (current catalogue row): 1,060
- Source: CO 2
- Result:

## Session 2: Tau and the combined types Bind, Marrow and Rend

Needs: A melee weapon with all three physical types (Lesion, also used for the attack-speed test), Fragor Prime, Desert Wind or another pure-Impact weapon, a weapon with only a Tau source, Destreza Prime; Sensate Strike, Rending Strike, Heavy Trauma, Auger Strike.

### IGT-05 Do combined types lose the faction modifier of their physical part?

- Status: **needed**: the pages give no modifiers for the combined types.
- Settles: AC-02, AC-04
- Impact: factor 1.5 on every Tau + physical build against a faction with a physical modifier
- Setup: Pure-Impact weapon (Desert Wind without augments, or a slam), Heavy Trauma + Sensate Strike, unarmored Grineer target.
- Expected:
  - Bind is neutral: 3.406 × Y0
  - Bind keeps Impact's ×1.5: 5.109 × Y0
- Source: DP Q-2
- Result:

### IGT-06 Does Tau raise the same weapon's own status chance?

- Status: **needed**: `W:Status_Effect` and the Tau page contradict each other.
- Settles: AC-03, AC-123; OQ-311
- Impact: up to factor 2 on rolled status chance in every build with a Tau mod
- Setup: Weapon with only a Tau source and 100 % status chance; ten hits on one target. Count Tau stacks and later procs per hit.
- Expected:
  - self-applying: procs per hit rise towards 2
  - not self-applying: they stay at 1
- Source: DE 14
- Result:

### IGT-07 Which physical type combines when one mod gives two?

- Status: **settled by the wiki (R-F)**: `W:Damage/Tau_Damage` (example): Marrow. Not needed; a check only.
- Settles: AC-02
- Impact: the damage type and the Slash procs of every build with Rending Strike and a Tau mod
- Setup: Lesion or any melee weapon with all three physical types; only Rending Strike and Sensate Strike. Read the arsenal.
- Expected:
  - Marrow (last listed line first; wiki)
  - Rend (inspiration)
- Source: GC 2; DP Q-1
- Result:

### IGT-08 How do riven physical traits, positive and negative, take part in the Tau combination?

- Status: **partly settled by the wiki (R-F)**: (b) by `W:Damage/Bind_Damage` §Tips: combines only above −100 %. Still needed for: (a) and (c). A first type that is absent from the weapon is not part of (c): the next type takes over (`W:Deconstructor`).
- Settles: AC-02; OQ-126
- Impact: damage type of every riven build with a Tau mod
- Setup: (a) Riven with two physical traits plus a Sensate mod. (b) Riven with a −146 % to −178 % physical curse plus a Sensate mod, then with an offsetting physical mod that lifts the total above −100 %. (c) Two physical mods; the first named type is present on the weapon, but its total bonus is at or below −100 %. Read the arsenal.
- Expected:
  - (a) the last displayed trait wins, as for riven elements, or the first
  - (b) plain Tau with the curse alone; the combined type with the offsetting mod
  - (c) the second type combines (spec), or none does and Tau stays plain
- Source: GC 3; DP Q-3
- Result:

### IGT-09 What is left of Phoenix Talons when its type is merged into Bind?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-21; OQ-127
- Impact: up to 30 % of base on physical melee builds with Phoenix Talons and Tau
- Setup: Fragor Prime (IMP 189, PUN 40.5, SLA 40.5), Heavy Trauma + Sensate Strike, Phoenix Talons on and off, neutral target.
- Expected:
  - the Impact share stays as a separate Impact number beside Bind (spec): total 885.9
  - only the Impact-weighted share is lost: 818.4
  - the +30 % is lost completely: 801.6
  - no Impact number, but the total stays near 886: the share is spread over Puncture and Slash
- Source: GC 4
- Result:

### IGT-10 Does Melee Doughty give nothing when Puncture became Marrow?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-57, AC-146
- Impact: the whole Melee Doughty bonus on Puncture melee builds with Tau
- Setup: Destreza Prime, Auger Strike, Sensate Strike, Melee Doughty. Compare the critical multiplier with and without Sensate Strike.
- Expected:
  - the bonus drops to 0
  - the bonus stays
- Source: DP Q-9
- Result:

### IGT-11 How long does a Bind proc last?

- Status: **needed**: the Bind page and `W:Status_Effect` contradict each other, both edited on 22 and 23 December.
- Settles: AC-03
- Impact: uptime of one status for the CO count
- Setup: Bind proc without duration mods; read the status icon timer.
- Expected:
  - 7 s (Bind page)
  - 8 s (`Status_Effect` table)
- Source: GC 9; DE 11
- Result:

### IGT-12 Is Lesion's attack-speed buff multiplicative?

- Status: **settled by the wiki (R-F)**: `W:Lesion`: multiplicative, 1.7825. Not needed; a check only.
- Settles: AC-104
- Impact: 4.9 % attack speed on Lesion; the same rule makes the Ruvox form 35 % slower
- Setup: Lesion with Primed Fury and an active Frenzy. Time 20 loops of one combo with and without the buffs.
- Expected:
  - speed ratio 1.7825 (multiplicative)
  - speed ratio 1.70 (additive)
- Source: ML 9
- Result:

## Session 3: Eximus, new factions and enemy health readouts

Needs: No particular weapon; Simulacrum with Eximus Heavy Gunner, Sump and Drowner units, normal path.

### IGT-13 Which base level and step level do Eximus units use?

- Status: **settled by the wiki (R-F)**: the level-scaling gadget of `W:Enemy_Level_Scaling`: base level 1, 113,998 and 11,192. Not needed; a check only.
- Settles: AC-11; OQ-009, OQ-010, OQ-501
- Impact: up to factor 2.76 on the health of Eximus units with a base level above 1 (76 records)
- Setup: Eximus Heavy Gunner, normal path. Read its health at level 58 and at level 30.
- Expected:
  - level 58: 113,998 (base level 1); 86,694 (absolute step, L − 8 curve); 82,305 (current spec)
  - level 30: 11,192; 6,480; 4,061 (same order)
- Source: DE 1; DE 2
- Result:

### IGT-14 Which level-scaling class do Sump Dazannah and Fornax Drowners use?

- Status: **needed**: the wiki is silent.
- Settles: AC-14
- Impact: factor 2.33 on the health of 40 enemy records
- Setup: Level 100, no Steel Path, not Eximus. Read the health of a Sump Marauder (base 325) and a Drowner Clotholyst (base 375).
- Expected:
  - Sump Marauder: 35,033 (Default); 81,537 (Orokin, as the Anarchs)
  - Drowner Clotholyst: 40,423 (Default); 94,082 (Orokin)
- Source: GC 1
- Result:

### IGT-15 Does damage that breaks an enemy's overguard carry over?

- Status: **needed**: `W:Overguard` and the data module's text point in different directions; neither says what happens to the excess.
- Settles: AC-17; OQ-011
- Impact: time to kill of every overguarded enemy, largest with heavy single hits
- Setup: Eximus with a known overguard remainder X and no shield. One non-critical hit worth about 3X overguard damage.
- Expected:
  - carry over: health drops by the excess
  - discard (current spec): health untouched
- Source: DE 3
- Result:

### IGT-16 Is `EximusHealth` of the new factions already increased?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-16
- Impact: 10.7 % on 17 enemy records
- Setup: Sump Arcus Eximus, level 50, normal path. Read its health.
- Expected:
  - 43,724 (`Health` 150 is the base)
  - 48,388 (`EximusHealth` 262 is the base)
- Source: DE 13
- Result:

### IGT-17 Do Sentient bonuses reach the Drowners, and does any faction mod reach the Dazannah?

- Status: **settled by the wiki (R-F)**: `W:Faction_Damage_Bonus`: yes for the Drowners, none for the Dazannah. Not needed; a check only.
- Settles: AC-04, AC-12
- Impact: the faction multiplier on 40 enemy records, twice on DoT
- Setup: Bane-type mod, Roar and a Kinbound mod against a Drowner Clotholyst; any faction mod against a Sump Bushi.
- Expected:
  - Sentient bonuses apply to the Drowner
  - no faction mod applies to the Sump Bushi
- Source: DE 12
- Result:

### IGT-18 Does a Hokra brother cap damage per hit?

- Status: **settled by the wiki (R-F)**: `W:Hokra_Brothers`: 10 % cap. Not needed; a check only.
- Settles: AC-15
- Impact: time to kill of six enemy records
- Setup: One overkill hit on a Hokra brother at full health.
- Expected:
  - 10 % of its maximum health is removed (cap applies)
  - more than 10 % is removed (no cap)
- Source: GC 11
- Result:

## Session 4: Primary Compression and arch-guns

Needs: Trumna, Shedu, a Bubonico, Mausolon and Grattler; Primary Compression at rank 5.

### IGT-19 Does Primary Compression work on Trumna, Shedu and Bubonico, and does it still give ammo efficiency there?

- Status: **settled by the wiki (R-F)**: `W:Primary_Compression`: bugged, and the ammo efficiency is always granted. Not needed; a check only.
- Settles: AC-07
- Impact: several hundred percent of base damage on three weapon families
- Setup: Trumna primary and alt-fire, Shedu and the Bubonico alt-fire, aiming against hip fire, rank 5; repeat after the next hotfix. For ammo efficiency count the rounds used over 100 shots with the Trumna alt-fire (6 m radius).
- Expected:
  - bugged (page): same damage
  - working (spec): the damage bucket gains 0.8 × radius
  - ammo efficiency 0.055 × 4.8 = 26.4 % on the Trumna alt-fire (page)
- Source: GC 10; WB 4
- Result:

### IGT-20 Does Primary Compression work on arch-guns on foot after Update 45?

- Status: **settled by the wiki (R-F)**: `W:Primary_Compression` (table) and the Update 45 notes: × 8.2 on Grattler. Not needed; a check only.
- Settles: AC-07
- Impact: factor 8.2 on Grattler; similar on the arch-gun rows that nobody tested
- Setup: Mausolon and Grattler on foot, aiming against hip fire.
- Expected:
  - Grattler (9 m): × 8.2 (1 + 7.2)
  - no change if the fix does not reach it
- Source: WB 12
- Result:

## Session 5: Extra hits and ability buffs

Needs: The frames named per test and any weapon with damage of a neutral type.

### IGT-21 Does an extra hit see the procs of its own parent hit?

- Status: **partly settled by the wiki (R-F)**: Sangodae by `W:Narin/Abilities/Passive`: after the parent's procs, 100. Still needed for: Toxic Lash, Xata's Whisper and the other sources.
- Settles: AC-47
- Impact: up to factor 2 on every extra hit while Viral builds up
- Setup: Clean unarmored target, weapon with a forced or > 100 % Viral status, one pellet. Record the first hit and the first extra hit, for Toxic Lash, Xata's Whisper and Sangodae. The extra hit's type must be neutral on the target. H = parent health damage without Viral, p = fraction.
- Expected:
  - before the parent's procs: p·H (Toxic Lash 30, Xata's Whisper 26, Sangodae 50 per 100)
  - after them: 2·p·H (60, 52, 100)
- Source: FB T1
- Result:

### IGT-22 Which debuffs raise damage to the overguard layer?

- Status: **partly settled by the wiki (R-F)**: Beguiling Lantern ×1 by its §Bugs line, Paralysis ×1.5 by `W:Paralysis`, Sea Snares ×2 by `W:Sea_Snares`. Still needed for: Webbed Embrace and Demonium.
- Settles: AC-49, AC-51, AC-129
- Impact: factor 1.5 to 2 on overguard for five debuffs
- Setup: Overguarded Eximus. One shot on the overguard with and without Beguiling Lantern, Sea Snares, Webbed Embrace and Demonium; one melee hit with and without Paralysis.
- Expected:
  - Beguiling Lantern ×2 or ×1
  - Paralysis ×1.5 or ×1 (melee)
  - Sea Snares ×2 or ×1
  - Webbed Embrace and Demonium ×1.5 or ×1
- Source: FB T5
- Result:

### IGT-23 How does Blood Gambit repeat melee hits?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-45
- Impact: 1.60 to 2.20 times melee damage for Brysko
- Setup: Brysko at 267 % Strength (cap +200 %), a melee weapon with FollowThrough 0.6, one target, no crits. Repeat with a slam.
- Expected:
  - geometric: 100, 60, 36
  - each copy uses the factor once: 100, 60, 60
  - at most one copy: 100, 60
- Source: FB T2
- Result:

### IGT-24 Does Strength multiply Magnetize's factor or its bonus?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-140; OQ-417
- Impact: 33 % on every hit into a Magnetize bubble at that Strength
- Setup: Magnetize on one target at 200 % Strength.
- Expected:
  - ×4.0 (Strength multiplies the factor)
  - ×3.0 (Strength multiplies the bonus)
- Source: FB T3
- Result:

### IGT-25 Does Splinter Storm raise weapon damage?

- Status: **settled by the wiki (R-F)**: `W:Damage_Vulnerability`: ×1.35. Not needed; a check only.
- Settles: AC-141
- Impact: 35 % for every weapon with that debuff
- Setup: Gara, Splinter Storm on an enemy at 100 % Strength; one shot before and after.
- Expected:
  - ×1.35 (raises weapon damage; current decision)
  - ×1.00
- Source: FB T4
- Result:

### IGT-26 Is Takedown's pulse taken from damage before or after armor?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-54
- Impact: up to the enemy's armor reduction on the echoed half
- Setup: Takedown on one armored enemy at 100 % Strength. Compare the pulse with the displayed damage.
- Expected:
  - 50 % of the displayed damage
  - 50 % of the damage before armor
- Source: FB T6
- Result:

### IGT-27 Can Sangodae and Resupply be active together?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-46
- Impact: one extra hit more or less for Narin with Cyte-09
- Setup: Pick up a Sangodae rune while Resupply Heat is active.
- Expected:
  - both extra hits appear
  - only one appears (shared slot)
- Source: FB T7
- Result:

### IGT-28 Which buckets do Zid-An Asheir and Blazing Glory use?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-32, AC-44
- Impact: status chance 40 % or 310 % on low-status weapons
- Setup: (a) Zid-An Asheir at +300 % on a weapon with 10 % status chance. (b) Blazing Glory on a melee weapon with a Cold mod.
- Expected:
  - (a) 40 % if relative, 310 % if absolute
  - (b) Blast if its Heat combines, separate Heat if not
- Source: FB T8
- Result:

### IGT-29 Do several Elemental Focus auras add up in a squad?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-27
- Impact: 0.12 relative status chance per extra aura
- Setup: Two Elemental Focus auras in a squad; read the status chance.
- Expected:
  - +12 %
  - +24 %
- Source: FB T10
- Result:

### IGT-30 Do Grave Spirit's two values add up on Doomed targets?

- Status: **needed**: the wiki is silent on this point.
- Settles: no cluster; OQ-440
- Impact: 0.50 × Strength of critical damage on Dagath
- Setup: Grave Spirit against a Doomed target. The page lists 50 % and 100 % without saying whether they add; the audit gives no expected number.
- Expected:
  - the +100 % replaces the +50 % (current decision)
  - the two add
- Source: FB T9
- Result:

## Session 6: Physical stack cap and negative damage

Needs: Braton Prime with Piercing Caliber; Braton Prime Incarnon Form with a −178.2 % Impact riven.

### IGT-31 Which Puncture cap applies with a cap mod?

- Status: **partly settled by the wiki (R-F)**: 6 on a normal enemy by `W:Piercing_Caliber`. Still needed for: enemies with a lower cap.
- Settles: AC-20
- Impact: +5 points of flat critical chance against the target
- Setup: Piercing Caliber on a Braton Prime. Count the stacks shown on a normal enemy, an Acolyte, and an Eximus with overguard.
- Expected:
  - normal enemy: 6
  - Acolyte: 5 or 4
  - Eximus with overguard: 6, 5 or 4
- Source: GC 5; DE 10
- Result:

### IGT-32 Does the sixth Puncture stack add another 5 points of critical chance?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-20
- Impact: up to 5.9 % average damage in the spec's example build
- Setup: Rifle with a low critical chance and Piercing Caliber, target kept at 6 Puncture stacks, hitscan body hits, 1,000 hits.
- Expected:
  - weapon chance + 30 points
  - weapon chance + 25 points
- Source: DP Q-8
- Result:

### IGT-33 Does a negative damage type subtract from the hit?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-56; OQ-106
- Impact: factor 2.1 in this case; every build with an uncompensated physical riven curse
- Setup: Braton Prime Incarnon Form with a −178.2 % Impact curse, no other mods, neutral target (Y0 = 70).
- Expected:
  - 19.7 if negative types subtract (current decision)
  - 41.6 if they count as 0
- Source: DP Q-4
- Result:

## Session 7: DoT ticks and rounding

Needs: A weapon with one Electricity source, a Slash weapon, a Toxin source, a multi-pellet weapon; Fanged Fusillade, Rifle Elementalist.

### IGT-34 How many ticks do Electricity and Gas deal at a fractional duration?

- Status: **needed**, for Electricity **and Gas**: `W:Damage_over_Time` (sentence of 2026-12-28, and its older example of 7 ticks at 2 per second in 3.4 s) speaks for the extra tick, `W:Lasting_Sting` (2021) against it for Gas; no page has a fractional example for either status (ruling R-H (a)).
- Settles: AUD-DE-04 (register section 4.1), R3-QA-04; OQ-307, OQ-005
- Impact: up to one extra tick per Electricity or Gas proc (9 instead of 8 at +45 %), also the Magnetic break proc
- Setup: Weapon with one Electricity source, no crit, Fanged Fusillade (+45 % status duration), one proc. Count the ticks. Repeat with a Gas proc, and with Slash as the control.
- Expected:
  - Electricity 9, Gas 9 (rounded up; spec, default)
  - Electricity 8, Gas 8 (rounded down; the other reading)
  - Slash 8 in both cases (control)
- Source: DE 4; R3-QA-04
- Result:

### IGT-35 Do the Slash procs of one shot share one tick and one "+1"?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-18
- Impact: up to 8 % at this low seed, 4.3 % for a hundred stacks of seed 20; also the count of damage instances
- Setup: Weapon that lands 8 pellets, all proccing Slash on one shot, seed 10 each.
- Expected:
  - one number (80 + 1) × 0.35 = 28.35
  - eight numbers of 3.85
- Source: DE 6
- Result:

### IGT-36 Is status damage applied before or after the "+1"?

- Status: **settled by the wiki (R-F)**: `W:Damage/Calculation` §Damage Over Time: status damage is inside the seed, 14 and 98. Not needed; a check only.
- Settles: AC-18; OQ-301
- Impact: below 1 % for normal seeds
- Setup: No elemental or faction bonus. (a) Toxin, seed 10, +165 % status damage. (b) Slash, seed 100, +180 % status damage. (Seed 40 with +90 % shows the same rounded number under both rules, so it does not decide.)
- Expected:
  - (a) new formula 13.75, shown as 14; old 14.575, shown as 15
  - (b) new 98.35, shown as 98; old 98.98, shown as 99
- Source: GC 8; DE 5
- Result:

### IGT-37 Is the health deducted per instance a whole number?

- Status: **settled by the wiki (R-F)**: `W:Damage/Calculation` §Damage Over Time: rounded. Not needed; a check only.
- Settles: AC-19
- Impact: at most 0.5 per instance; visible only on fast, low-damage weapons
- Setup: Enemy with known health and a weapon that deals a small fractional amount per hit (raw 1.4, or any value ending in .4), many hits.
- Expected:
  - rounded: health falls by 1 per hit of 1.4
  - not rounded: health falls by 1.4 per hit
- Source: DE 7; DP Q-10
- Result:

### IGT-38 Do two Electricity procs of one weapon tick on a shared pulse?

- Status: **settled by the wiki (R-F)**: `W:Damage/Calculation` §Damage Over Time: one shared pulse. Not needed; a check only.
- Settles: AC-18
- Impact: tick times and the number of "+1" terms
- Setup: Two Electricity procs 0.5 s apart from the same weapon.
- Expected:
  - one number per second (shared pulse)
  - two numbers per second
- Source: DE 8
- Result:

### IGT-39 Does a Magnetic shield break deal an extra immediate packet?

- Status: **settled by the wiki (R-F)**: `W:Damage/Magnetic_Damage`: six numbers of 50; an extra packet has no game source. Not needed; a check only.
- Settles: AC-22
- Impact: one third more break damage against shields if the packet exists
- Setup: Break 1,000 shields with 10 Magnetic stacks, no mods.
- Expected:
  - six Electricity numbers of 50 (wiki)
  - an extra number at the break: 100, or 83.3 on a weapon with w = 0.2 (inspiration)
- Source: DE 9
- Result:

## Session 8: Melee Incarnon flats and projectiles

Needs: Skana, Ack & Brunt, Ceramic Dagger, Okina, Tenet Agendus, Tatsu, Zenistar; Primed Pressure Point, Condition Overload.

### IGT-40 Does the light stance multiplier multiply the Incarnon flat damage?

- Status: **answered by a verdict (R-G)**: the WFCD list says of Genesis melee weapons in general that the added damage "also ignores stance multipliers" (r369): 340 on Skana; Ack & Brunt by its Genesis page: 448. No number is published, so the Skana half is still worth running.
- Settles: AC-35, AC-94; OQ-725
- Impact: up to 50 % on strikes of 300 %; 24 Genesis melee records
- Setup: Skana Incarnon Genesis with an Evolution II perk (X = 100, B = 120), form off, one 200 % strike of a Sword stance. Repeat with Ack & Brunt (B = 149, X = 150).
- Expected:
  - Skana: 440 if multiplied (spec), 340 if not
  - Ack & Brunt: 598 if multiplied, 448 if not
- Source: ML 1
- Result:

### IGT-41 Do melee damage mods reach the spectral daggers, and does CO multiply on them?

- Status: **settled by the wiki (R-F)**: `W:Okina_Incarnon_Genesis`, `W:Ceramic_Dagger_Incarnon_Genesis`: 364 and unchanged. Not needed; a check only.
- Settles: AC-66, AC-93
- Impact: factor 1.6 to 2.65 on the projectiles of four Incarnon families
- Setup: (a) Okina Incarnon "Spectral Dagger" (140) with Primed Pressure Point and Condition Overload, 2 statuses. (b) Ceramic Dagger in Incarnon form without mods, then with Primed Pressure Point.
- Expected:
  - (a) 364 (pages: universal only, CO multiplying); 595 (spec)
  - (b) unchanged (pages); ×1.825 if the form's +100 % also applied; ×2.65 if it did not (spec)
- Source: CO 6; WB 3
- Result:

### IGT-42 Do melee damage mods and the combo multiplier reach the Tenet Agendus disk, and do mods reach Tatsu's souls?

- Status: **settled by the wiki (R-F)**: `W:Condition_Overload_(Mechanic)` §Melees, `W:Tenet_Agendus`, `W:Tatsu`: 2,880 both times, 35,481.6 at 12x, 96 both times. Not needed; a check only.
- Settles: AC-67, AC-93
- Impact: factor 2.65 with Primed Pressure Point; 29 % on the CO term at 12x
- Setup: Tenet Agendus heavy disk within 10 m, progenitor bonus excluded: without mods, with Primed Pressure Point, and with Condition Overload alone at 2 statuses (C = 1.6) at 1x and at 12x combo. Tatsu Soul Swarm (96) with and without Primed Pressure Point.
- Expected:
  - disk without CO: 2,880 with and without Pressure Point (pages), or 2,880 and 7,632 (spec)
  - disk with CO at 1x: 3,801.6 either way
  - disk with CO at 12x: 35,481.6 (CO without combo) or 45,619.2 (with combo)
  - Tatsu: 96 both times, or 96 and 254.4
- Source: CO 1; ML 5
- Result:

### IGT-43 Does the Zenistar disc take Condition Overload?

- Status: **answered by a verdict (R-G)**: the WFCD list has the disc at 1,040 % (r443), as row 169: 1,323.
- Settles: AC-69, AC-110
- Impact: factor 17.6 on one attack
- Setup: Zenistar disc contact (75), Condition Overload, 2 statuses.
- Expected:
  - none (weapon page): 75
  - row 169: 1,323
- Source: CO 7
- Result:

### IGT-44 Do the Obex and Destreza flat perks do anything?

- Status: **settled by the wiki (R-F)**: `W:Obex_Incarnon_Genesis`, `W:Destreza_Incarnon_Genesis`: the flat does nothing on either. Not needed; a check only.
- Settles: AC-35
- Impact: 42 % of base damage on Obex
- Setup: Obex (base 120) with Evolution II on against off; the same on Destreza.
- Expected:
  - Obex: 120 and 120 (page)
  - Obex: 120 and 170 (perk works)
  - Destreza: no number in the audits; compare on against off
- Source: WB 11
- Result:

## Session 9: Ability combo and combo gain

Needs: Landslide Fists, Shadow Clones, Redeemer, Sarpa.

### IGT-45 Does Initial Combo raise the ability combo, and how much combo does one Blade Storm hit give?

- Status: **partly settled by the wiki (R-F)**: the Initial Combo by `W:Landslide_Fists`: 700. Still needed for: the combo of one Blade Storm hit.
- Settles: AC-10
- Impact: factor 2 on the first cast, up to 12x in a sustained loop; 8 pseudo-exalted records
- Setup: Landslide with Corrupt Charge, first cast. Blade Storm: read the counter after one enemy hit.
- Expected:
  - Landslide: 700 (2x) or 350 (1x; spec)
  - Blade Storm: 3 or 20
- Source: ML 7
- Result:

### IGT-46 How much combo does one gunblade shot give, and do Sarpa's ten-bullet stance attacks deal full damage per bullet?

- Status: **partly settled by the wiki (R-F)**: Redeemer 1 point by `W:Redeemer`, Sarpa 5 points per shot by `W:Sarpa`. Still needed for: High Noon Neutral.
- Settles: AC-95, AC-149, AC-157; OQ-704
- Impact: factor 2 on Sarpa stance shots; the speed of the combo ramp
- Setup: Redeemer: one full-hit shot at 5 m. Sarpa: one shot; then one High Noon Neutral shot.
- Expected:
  - Redeemer: 1, 5 or 10 points
  - Sarpa: 5 points per shot
  - High Noon Neutral: ten numbers of about 35, or of about 17.5 (test from the finding, not from section 6)
- Source: ML 6
- Result:

## Session 10: New arcanes and faction sets on pistols

Needs: Lex, Furis, Bronco; Secondary Dauntless, Kinbound and Sacrificial mods; a frame with overguard.

### IGT-47 Where does Secondary Dauntless add its +36, and per pellet or per shot?

- Status: **partly settled by the wiki (R-F)**: a base addition by `W:Secondary_Dauntless`: 179.2 and 148.4 on Furis, 115.2 on Lex. Still needed for: Bronco: per pellet or per shot.
- Settles: AC-26, AC-30
- Impact: up to factor 1.8 on a 20-damage pistol with Hornet Strike
- Setup: Furis (base 20) with overguard, with and without Hornet Strike (+220 %), then with a +165 % Heat mod; Lex as a second weapon. Bronco with 300 overguard for the hit unit: overguard lost per shot and damage per pellet.
- Expected:
  - Furis, base addition: 56 and 179.2 with Hornet Strike; after damage mods: 56 and 100
  - Furis with the Heat mod: 148.4 (56 × 2.65) or 89 (20 × 2.65 + 36)
  - Lex with Hornet Strike: difference 115.2 (multiplied) or 36
  - Bronco: 18 overguard per shot or 18 × pellets; +36 per pellet or split
- Source: GC 7; WB 9; DP Q-5
- Result:

### IGT-48 What do two Kinbound (or Sacrificial) mods give against Sentients?

- Status: **needed**: the pages do not say per mod or total; the default for the Kinbound pair is now 1.70.
- Settles: AC-12, AC-13; OQ-415
- Impact: 1.70 to 2.40, and squared on DoT, against Sentients and Drowners
- Setup: Kinbound Hornet Strike and Kinbound Gunslinger at rank 10 on a Lex without crits against an unarmored Drowner Soldato, compared with a neutral target of equal health. Repeat with the Sacrificial pair (table ×1.65).
- Expected:
  - each mod alone ×1.33
  - both: 1.825 (0.4125 per mod, additive; default)
  - both: 1.70 (the table value is the total)
  - both: 2.40 (the table value is per mod)
- Source: GC 6; WB 6
- Result:

## Session 11: Heavy attacks, slams and special combos

Needs: Paracesis, Verdilac, Argo & Vel, Prisma Machete, Korumm, Azothane, Gunsen, Quassus Prime, Arum Spinosa, Syam, Corufell; level 1 unarmored target, combo below 20 unless stated.

### IGT-49 Do the mini-slams of Paracesis scale with the combo multiplier?

- Status: **settled by the wiki (R-F)**: the stance module ("the radial slam is not applied on direct hit") and `W:Paracesis`: no number on the struck target; scaled on other enemies. Not needed; a check only.
- Settles: AC-99; OQ-710
- Impact: up to 4.2 times one combo loop; four heavy blades
- Setup: Paracesis (B = 222), Tempo Royale Neutral at 12x combo, one target. Repeat with Pressure Point.
- Expected:
  - about 2,664 per mini-slam (scaled)
  - 222 (unscaled)
  - no number (the struck target is not hit)
- Source: ML 3
- Result:

### IGT-50 Do Verdilac's waves scale with the stance multiplier?

- Status: **settled by the wiki (R-F)**: `W:Verdilac`: 852, 426 and 1,065. Not needed; a check only.
- Settles: AC-96
- Impact: factor 1.40 on the Block loop
- Setup: Verdilac, Block combo waves.
- Expected:
  - 852, 426 and 1,065
  - 213 each (spec)
- Source: ML 2
- Result:

### IGT-51 Does Argo & Vel's heavy glaive have its 3x multiplier?

- Status: **settled by the wiki (R-F)**: `W:Argo_&_Vel`: 600. Not needed; a check only.
- Settles: AC-97
- Impact: factor 3 on the glaive hit
- Setup: Argo & Vel heavy attack, thrown glaive.
- Expected:
  - 600
  - 200 (spec)
- Source: ML 2
- Result:

### IGT-52 Does the Korumm Block shockwave hit the struck target, and what does Azothane's deal?

- Status: **partly settled by the wiki (R-F)**: Korumm's shockwave by the stance module: not on the struck target. Still needed for: Azothane: 85 or 170.
- Settles: AC-100
- Impact: factor 1.8 on the unmodded Korumm Block loop
- Setup: Korumm Block combo on one target, then with Seismic Wave. Azothane Block combo shockwave.
- Expected:
  - Korumm: a third number of 1,040, and 3,120 with Seismic Wave; or no third number
  - Azothane: 85 or 170
- Source: ML 10
- Result:

### IGT-53 Do warfan slams hit twice, and with which combo multiplier?

- Status: **settled by the wiki (R-F)**: `W:Gunsen` and four more warfan pages: two hits, the second of a heavy slam with the stats of a normal slam. Not needed; a check only.
- Settles: AC-106
- Impact: factor 2 on normal slams, 1.67 on heavy slams; 6 warfans
- Setup: Gunsen (160): normal slam at the centre, then a heavy slam. Repeat with Quassus Prime.
- Expected:
  - normal slam: two numbers of 320, or one
  - heavy slam: 480 and 320, or 480 alone
- Source: ML 8
- Result:

### IGT-54 Is the Machete first heavy 5x or 6x?

- Status: **settled by the wiki (R-F)**: `W:Melee` §Heavy Attack Damage: 5x. Not needed; a check only.
- Settles: AC-98
- Impact: 20 % on the first heavy of 10 machetes and machete zaws
- Setup: Prisma Machete (193), first heavy attack.
- Expected:
  - four numbers of 241.25 (sum 965)
  - four numbers of 289.5 (sum 1,158; spec)
- Source: ML 4
- Result:

### IGT-55 Which heavy-only bonuses reach heavy projectiles?

- Status: **settled by the wiki (R-F)**: `W:Arum_Spinosa`, `W:Syam`: the spines gain Killing Blow; 0.748. Not needed; a check only.
- Settles: AC-101; OQ-717
- Impact: 1.5 times the critical chance on Syam waves; Killing Blow on five weapon families
- Setup: Arum Spinosa first heavy with and without Killing Blow. Syam wave critical rate with True Steel (critical chance 0.22).
- Expected:
  - Arum Spinosa: the spines gain Killing Blow, or do not
  - Syam: 0.748 (doubled True Steel) or 0.484
- Source: ML 11
- Result:

### IGT-56 Does one Corufell heavy fire one or two projectiles?

- Status: **needed**: the wiki is silent on this point.
- Settles: no cluster
- Impact: factor 2 on the projectile part of one weapon pair
- Setup: One Corufell heavy input ("up to two consecutive" on the page).
- Expected:
  - one projectile
  - two projectiles
- Source: ML 12
- Result:

## Session 12: CO on single projectile weapons

Needs: Tenet Detron, Zylok Prime, Ballistica, Acceltra Prime, Vondar, Grimoire; Galvanized mods, 2 statuses.

### IGT-57 Do Tenet Detron's extra pellets use the Detron record?

- Status: **settled by the wiki (R-F)**: `W:Tenet_Detron`: 88.4 and 102.4. Not needed; a check only.
- Settles: AC-64; OQ-212
- Impact: 25 % on nine of ten pellets, 35 % on extra pellets
- Setup: Tenet Detron primary, one multishot mod, Galvanized Shot at 3 stacks, 2 statuses (C = 2.4), no damage mod, progenitor bonus counted out. Note the critical rate of the extra pellets (4 % expected).
- Expected:
  - innate pellets 88.4, extra pellets 102.4 (page)
  - 66.6 for pellet 2 and up (spec)
- Source: CO 4
- Result:

### IGT-58 Which base does CO use on the Zylok Incarnon radial?

- Status: **needed**: the catalogue row (own base, 2,380) and the WFCD list's worked example (parent base, 1,900) contradict each other, and neither can be dated.
- Settles: AC-65
- Impact: 7 to 25 % on the Zylok family (on Braton and Burston both bases are equal)
- Setup: Zylok Prime Incarnon radial on the directly hit target, Galvanized Shot at 3 stacks, 2 statuses, an Evolution II perk without flat damage (or subtract it).
- Expected:
  - own base: 2,380
  - parent base: 1,900
  - spec row: 2,215.5
- Source: CO 5
- Result:

### IGT-59 Does the Ballistica Incarnon form multiply CO?

- Status: **needed**: an edit comment and the page's rule for unlisted attacks contradict each other; the WFCD list says multiplying, but second-hand (r242, r245). Merge with T-1 below.
- Settles: AC-61, AC-69
- Impact: factor 1.94 on two weapons
- Setup: Ballistica Incarnon (640), Hornet Strike (2.2), Galvanized Shot at 3 stacks, 2 statuses.
- Expected:
  - adding: 3,584
  - multiplying: 6,963.2 (family rule)
- Source: CO 8
- Result:

### IGT-60 Do Vondar's and Grimoire's alternate fires take the Galvanized bonus?

- Status: **partly answered (R-G)**: Grimoire by its page and a first-hand verdict (r331, r332): no change on the active attack, the control rises. Still needed for: Vondar, where the page says no change and a second-hand row says 100 %.
- Settles: AC-68
- Impact: the whole CO bonus on two alternate fires
- Setup: Vondar "Alternate Fire" (240 per the data) and Grimoire "Active Attack" (350 per the data, 280 per its page), Galvanized mod on and off, 2 statuses. Grimoire "Normal Attack" (100) as control.
- Expected:
  - no change: `none` (pages)
  - a rise: the CO bonus applies
  - the control should rise
- Source: CO 9
- Result:

### IGT-61 Is Acceltra Prime's CO ratio 1 or 0.743?

- Status: **answered by a verdict (R-G)**: ratio 1, 114.4 (WFCD list r7, 100 %). CS-T14 below takes its place, because it also tells the third reading apart. Not needed; a check only.
- Settles: AC-69
- Impact: 19 % on one weapon
- Setup: Acceltra Prime rocket impact (44), Galvanized Aptitude at 2 stacks, 2 statuses, no damage mod.
- Expected:
  - ratio 1: 114.4
  - ratio 0.743 (as Acceltra): 96.3
- Source: CO 12
- Result:

## Session 13: Ranged weapons with special rules

Needs: Noctua, Dread, Vondar, Tombfinger, Phenmor, Miter, Latron, Trumna, Attica, Phage, Onos, Riot-848, Bubonico, Kuva Nukor, Knell; one target, body shots, no mods unless stated.

### IGT-62 Do Noctua's fragments return to the struck enemy?

- Status: **needed**: the wiki is silent on the struck enemy.
- Settles: AC-74
- Impact: up to factor 5
- Setup: One enemy only, one primary shot; repeat with a second enemy 5 m away.
- Expected:
  - 1 number (fragments ignore the struck enemy)
  - up to 5 equal numbers (all return)
- Source: RG 1
- Result:

### IGT-63 Does Tombfinger primary have a separate explosion?

- Status: **settled by the wiki (R-F)**: `W:Tombfinger`: direct 38, explosion 30 and 412. Not needed; a check only.
- Settles: AC-09; OQ-617
- Impact: up to factor 11.8 on five kitgun grips
- Setup: Tombfinger primary per grip, quick shot and full charge; arsenal and damage numbers.
- Expected:
  - Brash: direct 38, explosion 30 (quick) and 412 (charged)
  - a single number of 38 (spec)
- Source: RG 5
- Result:

### IGT-64 Does Dread double its damage after consecutive hits?

- Status: **settled by the wiki (R-F)**: `W:Dread`: 2X from the third hit. Not needed; a check only.
- Settles: AC-08
- Impact: factor 2 (3 after 90 hits)
- Setup: Uncharged Dread shots at a high-health target, 3 s apart, then a pause of 6 s.
- Expected:
  - shot 1: X; shot 2 or 3: 2X; X again after the pause
  - always X (spec)
- Source: RG 2
- Result:

### IGT-65 How is Vondar's gauge filled, what is its falloff, and how often does its alt-fire hit a lone target?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-73, AC-90
- Impact: up to factor 4 on the alt-fire and factor 6 on its rate
- Setup: Vondar: count trigger pulls (all 6 projectiles hitting) until the gauge is full; damage at 20, 25, 30 and 40 m; numbers of one alt-fire on a lone target.
- Expected:
  - full after 3 pulls (projectiles count) or after 18
  - alt-fire: 6 to 24 numbers
  - falloff: unknown, the data hold a placeholder
- Source: RG 10
- Result:

### IGT-66 How often do bouncing shots explode on one target?

- Status: **needed**: the wiki is silent on this point.
- Settles: NF-2 (register section 2.3)
- Impact: up to factor 8 on the radial part
- Setup: Miter and Latron Incarnon forms and the Trumna grenade: lone target on open ground, one shot. Count the radial numbers.
- Expected:
  - Miter 1 or 2
  - Latron 1 to 6
  - Trumna 1 to 8
  - (the spec counts 1 each)
- Source: RG 13
- Result:

### IGT-67 Is Knell's status bonus absolute or relative?

- Status: **settled by the wiki (R-F)**: `W:Knell`: "final status chance", about 65 %. Not needed; a check only.
- Settles: AC-87
- Impact: factor 8 on the status chance of two pistols
- Setup: Knell at 3 stacks without status mods; count the procs over 200 shots.
- Expected:
  - about 65 % (absolute)
  - about 8 % (relative; spec)
- Source: RG 8
- Result:

### IGT-68 Does Onos' held beam ramp to 2.5×, and does a 20 % start exist?

- Status: **partly settled by the wiki (R-F)**: the ramp to 2.5× by `W:Onos`. Still needed for: whether a separate 20 % start exists, and the charge time.
- Settles: AC-79; OQ-616
- Impact: factor 2.5 on the beam part
- Setup: Onos Incarnon beam: tick damage at the start and just before the charged shot, and the time between them.
- Expected:
  - ratio 2.5 (page, no 20 % start)
  - ratio 12.5 (both)
- Source: RG 14
- Result:

### IGT-69 Does Phenmor's form spool down?

- Status: **settled by the wiki (R-F)**: `W:Phenmor`: spools down to 60 %, about 92 (only the linear shape is ours). Not needed; a check only.
- Settles: AC-76
- Impact: up to 55 % overstated DPS on one weapon
- Setup: Hold the trigger for 10 s and read the charge counter.
- Expected:
  - 133 rounds used (no spool-down; spec)
  - about 92 (linear to 60 %)
- Source: RG 3
- Result:

### IGT-70 Do crossbows get doubled fire-rate mods?

- Status: **settled by the wiki (R-F)**: `W:Attica` and four more crossbow pages: doubled, 2.35 s. Not needed; a check only.
- Settles: AC-77; OQ-613
- Impact: 38 % more fire rate with Speed Trigger; five crossbows
- Setup: Attica with Speed Trigger rank 5; empty the 20-round magazine.
- Expected:
  - 19 intervals in 3.24 s at ×1 (spec)
  - 2.35 s at ×2 (pages)
- Source: RG 7
- Result:

### IGT-71 Do Riot-848's lodged rounds explode in the enemy on reload?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-86
- Impact: 80 % of the listed damage of one weapon
- Setup: Fire 16 rounds into an enemy, then reload.
- Expected:
  - 16 explosions of 48
  - none
- Source: RG 12
- Result:

### IGT-72 Does the Bubonico battery recharge faster when emptied?

- Status: **settled by the wiki (R-F)**: `W:Bubonico`, `W:Coda_Bubonico`: 3.1 s. Not needed; a check only.
- Settles: AC-81
- Impact: 14 % sustained DPS on two weapons
- Setup: Time from the last shot of a full magazine to a full battery.
- Expected:
  - 3.1 s (page exception)
  - 4.5 s (spec)
- Source: RG 11
- Result:

### IGT-73 Does Kuva Nukor use half a round per tick?

- Status: **needed**: page and data module contradict each other.
- Settles: AC-160
- Impact: about 11 % sustained DPS on one weapon
- Setup: Magazine 77, hold until empty.
- Expected:
  - 7.7 s (cost 1; module)
  - 15.4 s (cost 0.5; page)
- Source: RG 9
- Result:

### IGT-74 Does Phage's multishot scale from 6 or 7 beams?

- Status: **settled by the wiki (R-F)**: `W:Phage`, `W:Phantasma`: one beam less, ratio 2.03. Phantasma Prime's page is silent. Not needed; a check only.
- Settles: AC-89
- Impact: 8.5 to 10 %, twice on beam DoT; three weapons
- Setup: Phage with Hell's Chamber only: merged tick against the unmodded tick.
- Expected:
  - ratio 2.03 (14.2 / 7; page)
  - ratio 2.20 (spec)
- Source: RG 6
- Result:

## Session 14: Flamethrowers and beams

Needs: Ignis, Ignis Wraith, Embolist.

### IGT-75 Can Ignis and Ignis Wraith headshot, and does their area damage headshot?

- Status: **settled by the wiki (R-F)**: `W:Enemy_Body_Parts` (Ignis 1×, Ignis Wraith not) and `W:Ignis_Wraith` (its area damage can headshot, a bug). Not needed; a check only.
- Settles: AC-58, AC-161
- Impact: factor 3 to 4 on head hits of two weapons
- Setup: Unmodded Ignis and Ignis Wraith at full ramp on a Grineer head, non-critical. Then hit the floor next to the head so that only the area damage touches it.
- Expected:
  - Ignis 33 (1×) or 99
  - Ignis Wraith 35 (1×) or 105
  - area damage: 1× or 3×
- Source: DP Q-6
- Result:

### IGT-76 Do beam and blast both hit one target?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-117
- Impact: up to factor 2 on six beam weapons with a blast
- Setup: Ignis on one target, close and at maximum range.
- Expected:
  - one number per tick
  - two numbers per tick
- Source: DP Q-7
- Result:

### IGT-77 Is the value that a weapon page prints for its beam ramp the level of the first tick?

- Status: **partly settled by the wiki (R-F)**: the values stand on `W:Ignis_Wraith`, `W:Embolist` and the pages of 19 more beams, and on `W:Convectrix` and `W:Phage`. Still needed for: whether the printed value is the first tick itself (ruling R-H (b), inferred) or the start of a ramp whose first tick lies one interval higher.
- Settles: AC-78, R3-QA-08; OQ-013, OQ-629
- Impact: below 0.5 % of window DPS, up to 12.5 % in the first 0.6 s; 22 beams
- Setup: Ignis Wraith, Embolist, Convectrix (primary fire) and Phage on a fresh unarmored target; first damage number divided by the number on the plateau.
- Expected:
  - the printed value is the first tick (spec): Ignis Wraith 0.35, Embolist 0.45, Convectrix 0.60, Phage 0.70
  - the printed value plus one ramp interval: Ignis Wraith 0.485, Embolist 0.565, Convectrix 0.656, Phage 0.742
  - the general start, 0.20 (patch note U22.14)
- Source: RG 4; R3-QA-08
- Result:

## Session 15: Conditional mods and perks

Needs: Flux Rifle, Sporothrix, Cestra, Dual Toxocyst, a rifle with Primary Acuity, a melee weapon with 25 % critical chance; unarmored level 30 target.

### IGT-78 Do Exploitation and Primary Acuity add, and at which health does the bonus start?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-28
- Impact: factor 2.4 on weak-point hits with both mods
- Setup: Rifle with and without Primary Acuity against a target below its Mercy threshold, weak-point hits. Note the health share at which the bonus starts.
- Expected:
  - additive: weak-point bonus +6.50 (3.50 + 3.00)
  - multiplicative: 4.50 × 4.00 = ×18
- Source: WB 10
- Result:

### IGT-79 What does Cestra's Steadfast Grit ("x3 Critical Damage") do?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-33
- Impact: factor 1.6 to 3 on critical damage of one weapon family
- Setup: Cestra with base critical damage D0 = 2.0 and one +60 % critical damage mod (3.2). Read the critical damage after a shield break.
- Expected:
  - 5.2 or 6.2 (absolute +2 or +3)
  - 9.6 (final ×3)
  - 7.2 (relative +2)
- Source: WB 5
- Result:

### IGT-80 How does Flux Overdrive enter status chance?

- Status: **settled by the wiki (R-F)**: `W:Flux_Overdrive`: 81.6 % and about 122.7 %. Not needed; a check only.
- Settles: AC-38
- Impact: 31 % more procs on one weapon
- Setup: Flux Rifle with rank 5 Flux Overdrive and one +90 % status mod. Read the arsenal while not firing, then count procs per tick over 60 s.
- Expected:
  - page: arsenal 81.6 %, mean about 122.7 % (if the swing is linear)
  - spec: mean 93.6 %
- Source: WB 1
- Result:

### IGT-81 Does Volatile Variant's status bonus sit on the explosion or on the barb?

- Status: **settled by the wiki (R-F)**: `W:Volatile_Variant`: on the explosion. Not needed; a check only.
- Settles: AC-39
- Impact: which half of the weapon gains 50 % status chance
- Setup: Sporothrix with and without the mod; compare the share of impacts and explosions that proc.
- Expected:
  - page: impact 53 %, explosion 79.5 %
  - spec: the reverse
- Source: WB 2
- Result:

### IGT-82 Does Neurotoxin's Toxin combine with modded elements?

- Status: **needed**: the wiki is silent on this point.
- Settles: AC-34; OQ-104, OQ-024
- Impact: damage and status types of one weapon for 3 s after a headshot
- Setup: Dual Toxocyst with one Cold mod (+90 %): headshot, then a body shot within 3 s, once with Neurotoxin and once without it. The passive Frenzy is active in both and adds +1.00 Toxin that combines, so a growing Viral share alone proves nothing. Shares are fractions of the base damage.
- Expected:
  - without the perk: Viral 61/32
  - with it, combines (spec): Viral 83/32
  - with it, separate: Viral 61/32 and a Toxin number of 22/32
- Source: WB 8
- Result:

### IGT-83 Is the Gladiator set 10 % × (M − 1) or 10 % × M?

- Status: **settled by the wiki (R-F)**: `W:Gladiator_Set` (table of 2026-12-23): 10 % × M, 55 %. Not needed; a check only.
- Settles: AC-169
- Impact: 5 % critical chance with one mod
- Setup: Weapon with 25 % critical chance, one Gladiator mod, combo 12×; arsenal or stat screen.
- Expected:
  - 52.5 % (25 % × 2.10; spec)
  - 55 % (25 % × 2.20; edited page)
- Source: WB 7
- Result:

## Session 21: open questions of documents 00 to 03

Needs: Helios with Detect Vulnerability, Banshee, Mirage, Dante, Baruuk, Volt, a Smeeta Kavat; Furis, Lato,
Cestra, Sicarus, Torid and Miter with their Incarnon Genesis; Braton Prime, Tonkor, Zymos, Coda Bassocyst, Ruvox, Fragor Prime, Tatsu, Desert Wind,
Venato, Furax, Coda Motovore, Galariak Prime.

`research/findings/round3-open-questions-00-03.md` §6 proposed most of these tests; the others come from the list on issue #108 (HUMAN-1). "Spec" is
the default of the documents since 2026-12-30. Tests of the same questions that SPEC-98a words (session 16) are not here: the position of Frenzy, the
faction bonus on overguard, the odds of Primary Debilitate, the seed of its proc, the Heat pulse grid, Burning Hate with Pageflight.

### IGT-200 What does a marked weak spot give to status damage and explosions?

- Status: **needed**: two pages say no for both abilities, the Sonar page says yes for its own; no page has a test since Update 44.
- Settles: R3-QA-01, R3-QA-02; OQ-312, OQ-224, OQ-202
- Impact: factor 2.75 on every DoT from a Detect Vulnerability spot; factor 5 on the Electricity and Gas ticks from a Sonar spot
- Setup: (a) Helios with Detect Vulnerability at rank 5; weapon with base 100 that applies Slash; hit the marked part (1× multiplier) and read the ticks. (b) Sonar at rank 3, 100 % Strength, one node on the body part; base 100; one Electricity proc; read the ticks on that same enemy, then a Slash proc of the same kind. (c) Launcher with explosion damage 100 on a target whose torso carries the Detect Vulnerability mark.
- Expected:
  - (a) not in the DoT (spec): hit 275, ticks 35; in the DoT: hit 275, ticks 97
  - (b) Electricity: spot counted twice (spec) 1,253; once 251; not at all 51. Slash: 175 (spec) or 35
  - (c) the explosion takes the mark (spec): 275; it does not: 100
- Source: round three, T01 and T02
- Result:

### IGT-201 Do elements scale with the Incarnon flat, and how does it split over the damage types?

- Status: **needed**: no page gives a number for either point.
- Settles: OQ-101, OQ-102, OQ-030
- Impact: up to factor 1.57 on a small pistol; damage types and proc weights of every weapon with a flat perk
- Setup: Furis Normal Attack (Impact 3, Puncture 14, Slash 3) with the +28 perk. (a) Primed Heated Charge as the only mod, neutral target. (b) No mods, on unarmored Corpus flesh (Puncture ×1.5).
- Expected:
  - (a) elements on the base with the flat (spec): 127.5; on the original base: 81.1
  - (b) flat in proportion to the types (spec): 64.5; split evenly: 60; all of it Puncture: 69
- Source: round three, T03 (high priority)
- Result:

### IGT-202 Does a crit on a marked head keep the head-crit factor?

- Status: **needed**: `W:Sonar` ("will not become headcrits") and `W:Enemy_Body_Parts` (nodes "retain their original body/head designation") allow both readings.
- Settles: OQ-227
- Impact: factor 2 on critical hits on a head that Sonar marks
- Setup: Grineer head (3×) marked by Sonar ×5, weapon with base 100 and crit multiplier 2.0×; one yellow crit.
- Expected:
  - head-crit factor kept (spec): 6,000
  - lost: 3,000
- Source: round three, T08
- Result:

### IGT-203 Do base damage mods multiply the flat part of Phoenix Talons?

- Status: **needed**: `W:Focus/Madurai` says only "added as a flat bonus after physical mods".
- Settles: OQ-020, OQ-108
- Impact: 15 % on a purely physical melee build with one base damage mod
- Setup: Ruvox (170 Impact), Madurai with Phoenix Talons, neutral target, first hit of the same input each time: without mods, then with Pressure Point (+120 %), each with and without Phoenix Talons. Compare the ratio with and without the talons.
- Expected:
  - scaled (spec): ratio 1.3125 with and without Pressure Point (490.9 against 374.0 before the stance multiplier)
  - flat: ratio 1.3125 without the mod, 1.142 with it (427.1 against 374.0)
- Source: round three, T06
- Result:

### IGT-204 Does weapon range falloff lower the DoT of the hit?

- Status: **needed**: stated for the explosion of Larva Burst only.
- Settles: OQ-330
- Impact: up to factor 2 on DoTs at range
- Setup: Any hitscan gun with a damage falloff to 50 % and a Slash proc; hit of 100 at point-blank and one beyond the end of the falloff (hit of 50); read the Slash ticks.
- Expected:
  - falloff is in the DoT (spec): ticks 35 and 18
  - it is not: ticks 35 and 35
- Source: round three, T05
- Result:

### IGT-205 Which crowd-control states count for Condition Overload, and how long do they last?

- Status: **needed**: `W:Status_Effect` and the CO page contradict each other on Stun, `W:Lifted` and `W:Melee` on Lifted; no page gives the other times.
- Settles: OQ-216, OQ-219, OQ-309, OQ-310, OQ-326
- Impact: one more or one less distinct status (factor 1.8 on the first) for daggers, slams and heavy slams
- Setup: Condition Overload as the only mod, no stance, target without any other status. Discard every run in which the target shows another status icon before the hit that you read: the slam, the souls and the test hits all roll statuses of their own. In (a) and (c) hit every half second after the state begins. (a) Stun by Tatsu's souls (they force nothing else). (b) Knockdown by a slam of Fragor Prime; Lifted by a heavy slam at combo 1× and at 4×. Only one test hit per run, half a second later from run to run: Fragor Prime has 18 % status chance per hit, so after a series of six hits only 30 % of the runs would still be clean; with one hit it is the 90 % in which the slam (10 %) applied nothing. (c) Ragdoll by a slam of Desert Wind: film how long the enemy lies and when Impact icons appear again; the same with a shotgun with Magnetic Welt.
- Expected:
  - (a) Stun does not count (spec): ×1.0; it counts: ×1.8
  - (b) Knockdown: ×1.8 falls to ×1.0 after 3 s (spec, a guess) or at another time; Lifted: after 1 and 4 s (spec) or after 2 and 5 s
  - (c) no Impact status for 3 s (spec, a guess) or for another time; Magnetic procs during it (spec) or none
- Source: round three, T07 and T11
- Result:

### IGT-206 Do Tau stacks and Pageflight multiply or add?

- Status: **needed**: `W:Status_Effect` names both as one "Status Vulnerability" without an example.
- Settles: OQ-207
- Impact: 20 % on the number of procs with both
- Setup: Weapon with exactly 100 % status chance and one element, target held at 10 Tau stacks from another weapon and made vulnerable by Pageflight at 50 %; count the procs over 50 hits.
- Expected:
  - multiplied (spec): 3.0 per hit, 150 in 50 hits
  - added: 2.5 per hit, 125 in 50 hits
- Source: round three, T09
- Result:

### IGT-207 Where does the ×2 of Electric Shield enter an orange crit?

- Status: **needed**: the page says "multiplicative to all other sources" and "doubling the damage of critical hits", which differ from tier 2 up.
- Settles: OQ-016
- Impact: 17 % on tier 2 crits, more above
- Setup: Weapon with crit multiplier 2.0× and 100 to 200 % critical chance, fired through one Electric Shield; compare orange crits with white hits through the same shield (its +50 % Electricity is in both; the white hit needs a build with less critical chance).
- Expected:
  - factor on the multiplier (spec): orange = 7× the white number
  - factor on the whole crit: 6×
- Source: round three, T10
- Result:

### IGT-208 What do special enemies do with full Cold and Puncture stacks?

- Status: **needed**: the Cold table stops at 9 stacks; the wiki editor tested an enemy with overguard and a VIP, not a VIP with overguard.
- Settles: R3-QA-06; OQ-305, OQ-314, OQ-321
- Impact: 17 % of a crit on Demolishers; up to 10 points of critical chance on a VIP with overguard
- Setup: (a) Demolisher with 10 Cold stacks, weapon with crit multiplier 2.0×; one yellow crit against a white hit. (b) A VIP, for example Lieutenant Lech Kril, while he has overguard (from an Ancient Protector, if he can receive it); count the Puncture stacks after many procs without a cap mod. Control: an ordinary enemy with overguard.
- Expected:
  - (a) +0.50 (spec): 2.50× the white number; +0.55: 2.55×; +1.0: 3.00×
  - (b) VIP with overguard 5 (spec) or 3; control 5
- Source: round three, T16 and the note of its verifier
- Result:

### IGT-209 Does the Heat armor strip go on from its current step when Heat starts again?

- Status: **needed**: the pages describe strip and recovery, not a new proc during the recovery.
- Settles: OQ-303
- Impact: armor in the 6 s after a Heat proc ends
- Setup: Level-locked armored target; ignite it, wait until the burn ends, ignite it again 3.2 s later without status duration mods; film the armor.
- Expected:
  - goes on (spec): 71 % of the full armor at re-ignition, 50 % after 1 s
  - starts over: the armor jumps to 100 % first and reaches 50 % after 2 s
- Source: round three, T13
- Result:

### IGT-210 Do proc weights use the rounded damage shares?

- Status: **needed**: no page says which values the weights use.
- Settles: R3-QA-13; OQ-004
- Impact: at most 2.3 percentage points of proc share
- Setup: Braton Prime Normal Attack (Impact is 5 % of its base; no forced procs) with a riven that lowers Impact, ranked so that the arsenal shows about −80 %, and no other mod; 500 procs on one target without immunities.
- Expected:
  - weights from the unrounded shares: about 5 Impact procs
  - from the rounded shares (spec): none
- Source: round three, T14; it replaces the test with Nagantaka Prime, whose shots force Impact
- Result:

### IGT-211 Do the pellets of one shot profit from each other's Corrosive procs?

- Status: **needed**: stated for Viral only (`W:Damage/Viral_Damage`: no).
- Settles: OQ-028
- Impact: the first shot of a shotgun on armored targets
- Setup: Armored target (1,355 armor), shotgun with certain Corrosive procs, all pellets on the target; read the numbers of the first shot one by one. The same with Heat, Cold and Puncture if time allows.
- Expected:
  - no benefit (spec): every pellet shows the same number
  - benefit: the second pellet shows 1.25 times the first, later ones more
- Source: round three, T17
- Result:

### IGT-212 Does holding fire on a Tonkor add a delay before the reload?

- Status: **needed**: `W:Reload` and `W:Tonkor` differ.
- Settles: OQ-015
- Impact: 16 % of the fire rate for a player who only holds the trigger; none for one who presses reload
- Setup: Tonkor without mods; hold fire for 10 shots without touching the reload key; film it.
- Expected:
  - no delay (spec): 1.70 s per shot
  - delay of one shot interval: 2.02 s per shot
- Source: round three, T18 (low priority)
- Result:

### IGT-213 What do Reactive Storm and Sentient Incision do against the new factions and against enemies without a health type?

- Status: **needed**: the Reactive Storm page has no entry for Update 45, the Sentient Incision page none for enemies without a health type, and neither speaks of these points.
- Settles: OQ-110, OQ-122, OQ-125
- Impact: damage type of two weapons; factor 1.85 in (b), 2.2 in (c), 3.75 on Heat ticks in (d)
- Setup: (a) Desert Wind with Reactive Storm and no other mod against a Drowner and against a Sump Bushi; read the damage type and the procs. (b) Venato with Sentient Incision (rank 5) against a Sump Bushi, first without other mods, then with Heavy Trauma (+150 % Impact). (c) Venato with Sentient Incision against a Specter. (d) Desert Wind with Reactive Storm against an Infested, Heat ticks without and with Primed Heavy Trauma (+275 % Impact).
- Expected:
  - (a) Drowner: Electricity (spec) or Cold; Sump Bushi: Impact (spec) or Tau
  - (b) with Heavy Trauma, Impact ×1.5: Incision's Impact not scaled by the mod (spec) 701; scaled 1,299 (first hit, before the stance multiplier)
  - (c) nothing added (spec): 220; a fallback element: 481
  - (d) the tick stays the same (spec); it grows by the factor 3.75
- Source: HUMAN-1 list of 2026-12-30, no. 4 and 5; question tables of `01`
- Result:

### IGT-214 How do flat damage and multishot perks of Incarnon weapons work with multishot, and does Eclipse reach the flat?

- Status: **needed**: the perk texts do not say it. Run R2-T4 first: (a) builds on its result.
- Settles: OQ-128, OQ-230
- Impact: (a) 24 % per extra pellet, (b) 8 % on the extra pellet, (c) up to 55 % on the last shot of one weapon
- Setup: (a) Plain Lato in Incarnon form, Haven Foray without overshields, body hits, then the same with a multishot mod: read the number of every pellet. (b) Miter with Plentiful Mayhem and Split Chamber as the only mod, uncharged body shots under Mirage's Eclipse at 100 % Strength (+200 %). The perk raises the base damage from 100 to 157 on every pellet and gives +20 only to the pellet that multishot adds: read both numbers of a shot with two pellets, without crits. (c) Torid with Split Chamber (+90 %) and Final Fusillade: projectiles of the last shot in the magazine, average of 20 magazines; then Plentiful Mayhem in Incarnon form: tick with against without Split Chamber.
- Expected:
  - (a) each extra pellet carries its share (spec): 84; the full flat: 104; none: 64
  - (b) first pellet 456 in both cases; extra pellet: Eclipse multiplies the +20 (spec) 514; it does not 476
  - (c) last shot 7.6 (+3 is a base bonus, spec) or 4.9; tick ×2.44 (the bonuses grow by 60 %, spec) or ×3.04
- Source: HUMAN-1 list of 2026-12-30, no. 6 and 7; question table of `02`
- Result:

### IGT-215 What do two Incarnon perks of pistols do with other sources of critical chance?

- Status: **needed**: the Cestra page has no list of sources; the Sicarus page names only Crystallize as an exception. The manager confirmed the default of (b) on 2026-12-30 (R-F (b)) and asks for the test.
- Settles: OQ-220, OQ-243
- Impact: (a) status chance 0.33 to 0.58 on Cestra; (b) factor 3 on bodyshots of Sicarus under one buff
- Setup: (a) Cestra in Incarnon form with Wiseman's Regard and no mods, 200 body hits each: without a buff, with Cascadia Accuracy (+300 % weak-point critical chance) active, and with 5 Puncture stacks held on the target; count the procs. (b) Sicarus in Incarnon form with King's Gambit while Smeeta's Charm gives its critical chance buff (minimum 200 %); hit the body.
- Expected:
  - (a) neither counts (spec): 66 procs in each run; Cascadia counts: 116; Puncture counts: 81
  - (b) white hits, critical chance 0 (spec); orange hits, 2.0
- Source: HUMAN-1 list of 2026-12-30, no. 8 and 14
- Result:

### IGT-216 How often do critical bonuses apply to the homing spores of Zymos?

- Status: **needed**: the page has both wordings.
- Settles: NF-5; OQ-239
- Impact: factor 1.4 to 1.6 on the crit multiplier of one weapon's spores
- Setup: Zymos, homing spores only, 200 of them each: Pistol Gambit (+120 %) with Arcane Avenger (+45 %) active; then Target Cracker (+60 %), one yellow crit against a white hit.
- Expected:
  - critical chance 1.01 (the flat bonus twice, spec): every spore crits; 1.55 (the first flat bonus also multiplied) or 1.68 (formula of the page): 55 % or 68 % of them are orange
  - crit multiplier 3.68 (mod once, spec); 5.05 (twice, added); 5.88 (squared)
- Source: HUMAN-1 list of 2026-12-30, no. 10
- Result:

### IGT-217 When do Flashing Bleed and Melee Scourge trigger?

- Status: **needed**: the rule of (a) is stated for Magistar only; the arcane's page is silent on (b) and names no chance for (c).
- Settles: OQ-241
- Impact: (a) up to factor 1.6 on the Bleeds of two weapons; (b), (c) number of statuses from one arcane
- Setup: (a) Furax with Flashing Bleed (40 %): hits without a Slash proc, 100 with one Impact proc and 100 with two. (b) Melee Scourge at rank 5 on a weapon without status chance, combo below 6×: count the different new statuses per trigger on fresh targets, 50 triggers. (c) The same weapon, 300 hits with Xata's Whisper and 300 without: share of hits that trigger.
- Expected:
  - (a) Slash on 40 % of both groups (one roll per hit, spec); 64 % of the hits with two Impact procs (one roll per proc)
  - (b) 5.6 on average (types can repeat, spec); always 7
  - (c) 0.15 in both runs (not modelled, spec); 0.28 with Xata's Whisper
- Source: HUMAN-1 list of 2026-12-30, no. 11 and 12
- Result:

### IGT-218 How do the status bonus of Coda Motovore and the critical bonus of Galariak Prime count?

- Status: **needed**: the Motovore page does not name the bucket; the Galariak Prime page lists 14 valid statuses and does not mention Blast.
- Settles: OQ-242, OQ-245
- Impact: 23 % on the status chance of one weapon; 10 points of critical chance on another
- Setup: (a) Coda Motovore with a Slash mod and one +60 % status chance mod; read the arsenal. (b) Galariak Prime without crit mods on a target that has only a Blast status, 200 hits.
- Expected:
  - (a) added to status mods (spec): 0.78; a factor of its own: 0.96
  - (b) Blast does not count (spec): 19 %, 38 crits; it counts: 29 %, 58 crits
- Source: HUMAN-1 list of 2026-12-30, no. 13 and 16
- Result:

### IGT-219 Can several mites of one Coda Bassocyst shot sit on the same enemy?

- Status: **needed**: the page says "latches up to 6 enemies".
- Settles: OQ-244
- Impact: factor 6 on the alternate fire against a lone target
- Setup: Coda Bassocyst alternate fire (303 per mite) on a lone enemy, no mods; count the damage numbers per second for 10 s.
- Expected:
  - one per second (spec)
  - six per second
- Source: HUMAN-1 list of 2026-12-30, no. 15
- Result:

## Round two, part 1: Condition Overload on single guns (T-A to T-10)

Source: `research/findings/round2-2026-12-co-per-attack.md` §6, ids and numbers unchanged. Session numbers 16 to 18 stay free for the spec
tickets.

**Setup.** Simulacrum, "Pause AI" on, one *Deimos Runner* at level 100 (not checked whether it can be spawned; any unarmored enemy
will do, then use the ratio), body shots, white numbers. Only the named mods, all maxed; no multishot, elements, faction or critical mods, no arcane.
Kill three weak enemies for full Galvanized stacks (20 s on primaries, 14 s on pistols). First a **reference shot** at a fresh target without
statuses, then a **test shot** at a target with exactly **two** statuses from another weapon (Impact, Puncture, Slash, Toxin or Electricity; not
Viral, Magnetic, Cold or Corrosive; no knockdown, which counts as a hidden status). Only the first hit counts.

**The ratio test shot / reference shot decides alone:** 2.60 on a primary (3.40 on a secondary) is multiplicative; 1.60 (1.75) is additive at
100 %; less is additive with a smaller base; 1.00 is no effect.

### T-A Acceltra, rocket impact (stand within 7 m: the rocket does not explode there): additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: Acceltra 35 → 134, adding on 26 (PB22 r2 and PB23 r2). The Prime by a verdict: adding on its own 44, 187.0 (WFCD list r7).
- Settles: AC-69
- Setup: Serration, Galvanized Aptitude; base per projectile 35. Why this weapon: named by the owner; the wiki changed its mind
- Expected:
  - reference 92.8; additive 134.4 at 74.3 % (today's wiki row); 148.8 at 100 %; multiplicative 241.2
  - second part: Acceltra Prime, rocket impact, within 7 m, Serration, Galvanized Aptitude; base 44; reference 116.6; additive 168.9 at 74.3 %; 187.0 at 100 %; multiplicative 303.2
- Result:

### T-B Stahlta, primary fire: additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: both modes multiply (PB23 r122: 59 → 409; r123: 675 → 13,956, critical).
- Settles: no cluster (the CO behaviour of the Stahlta)
- Setup: Serration, Galvanized Aptitude; base per projectile 52 (50.4 quantized). Why this weapon: named by the owner
- Expected:
  - reference 133.5; additive 214.1; multiplicative 347.1
  - second part: Stahlta, alt-fire direct hit, Serration, Galvanized Aptitude; base 600; reference 1,590; additive 2,550; multiplicative 4,134
- Result:

### T-1 Rakta Ballistica, Incarnon form: additive or multiplicative?

- Status: **needed**: the edit comment "ballistica incarnon is multico" and the page's rule for unlisted attacks contradict each other; the WFCD list says multiplying, second-hand. Same question as IGT-59; one of the two is enough.
- Settles: AC-69
- Setup: Hornet Strike, Galvanized Shot; base per projectile 744 (734 + 10 from Evolution II). Why this weapon: no evidence of its own; Ballistica Prime multiplies
- Expected:
  - reference 2,381; additive 4,142; multiplicative 8,095
- Result:

### T-2 Purgator 1: additive or multiplicative?

- Status: **answered by a verdict (R-G)**: adding (WFCD list r185); also ticked on the wiki.
- Settles: AC-114
- Setup: Serration, Galvanized Aptitude; base per projectile 781. Why this weapon: tick only
- Expected:
  - reference 2,070; additive 3,319; multiplicative 5,381
- Result:

### T-3 Zarr, Barrage mode (10 pellets, read the lowest number): additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: adding (PB23 r140: 84 → 356).
- Settles: AC-114
- Setup: Serration, Galvanized Aptitude; base per projectile 80. Why this weapon: whole-weapon tick; the entry may mean only the cannonball
- Expected:
  - reference 212; additive 340; multiplicative 551
- Result:

### T-4 Vondar, primary fire (6 pellets): additive or multiplicative?

- Status: **needed**: the page's rule for unlisted attacks says adding, and the only other word is second-hand (WFCD list r215); flagged.
- Settles: AC-60
- Setup: Primed Point Blank, Galvanized Savvy; base per projectile 128. Why this weapon: listed on the checklist without a tick or a result
- Expected:
  - reference 339; additive 544; multiplicative 882
- Result:

### T-5 Daikyu, charged shot: additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: adding at 100 %, 3,068 (PB23 r40: 755 → 6,416, critical; PB22 r28: 755 → 3,207). The later checklist text says the uncharged base (2,490) without naming a test, so the value is flagged; worth running after T-6.
- Settles: AC-61
- Setup: Serration, Galvanized Aptitude; base per projectile 700 (721.9 quantized). Why this weapon: two pages disagree on the base
- Expected:
  - reference 1,913; additive 2,490 at 50 % (checklist); 3,068 at 100 % (weapon page); multiplicative 4,974
- Result:

### T-6 Opticor, fully charged, the direct (Puncture) number: additive or multiplicative?

- Status: **answered by a reading of February 2022 (R-G)**: adding at 100 %, 4,250 (PB22 Hitscan r5: 1,078 → 4,582; Vandal r6: 419 → 1,780). **Kept as control test 2**: the reading is the oldest one used, and both weapon pages later said 50 % (3,450) without naming a test.
- Settles: AC-172
- Setup: Serration, Galvanized Aptitude; base per projectile 1,000. Why this weapon: a statement the spec does not know
- Expected:
  - reference 2,650; additive 3,450 at 50 % (weapon page); 4,250 at 100 % (spec); multiplicative 6,890
- Result:

### T-7 Sporothrix: additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: adding (PB23 r120: 412 → 1,749).
- Settles: AC-114
- Setup: Serration, Galvanized Aptitude; base per projectile 371. Why this weapon: tick only
- Expected:
  - reference 983; additive 1,577; multiplicative 2,556
- Result:

### T-8 Phenmor, normal and Incarnon form: additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: both forms add (PB23 r106: 164 → 697; r107: 129 → 549).
- Settles: AC-114
- Setup: Serration, Galvanized Aptitude; no Devouring Attrition; base per projectile 140. Why this weapon: whole-weapon tick, Incarnon
- Expected:
  - reference 371; additive 595; multiplicative 965
- Result:

### T-9 Scourge Prime, primary fire (not the throw): additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)**: multiplying (PB23 r112: 80 → 551). Same question as IGT-03.
- Settles: AC-69
- Setup: Serration, Galvanized Aptitude; base per projectile 80. Why this weapon: weapon page against catalogue
- Expected:
  - reference 212; additive 340; multiplicative 551
- Result:

### T-10 Boltor Prime, normal and Incarnon form: additive or multiplicative?

- Status: **answered by a reading of April 2023 (R-G)** for the normal form: adding (PB23 r24: 46 → 195); the Incarnon form by a verdict: adding (WFCD list r56).
- Settles: AC-114
- Setup: Serration, Galvanized Aptitude; Evolution II "Crimson Overture" (adds no damage on the Prime); base per projectile 46; 24 in Incarnon form. Why this weapon: the page's example of a normal projectile; stands for the whole tick-only group
- Expected:
  - reference 121.9; 63.6; additive 195.5; 102.0; multiplicative 316.9; 165.4
- Result:

Notes for these tests (from the source, shortened; the numbers are the source's):

- **T-A.** Within 7 m the rocket does not explode. Rockets force an Impact proc, so make Impact one of the two statuses. Fire at least six
  single rockets. If the 2023 rows still hold, two values alternate: 192.9 and 137.6, and the reference shots between 74.2 and 92.8. From 10 m the
  explosion should read 116.6; 187.0 or 303.2 would mean that explosions get the bonus.
- **T-B.** The explosion comes 0.36 s later: 3,180 without CO, 5,100 or 8,268 with it.
- **T-1.** Evolution II adds 10 base damage whichever perk is chosen; the additive number leaves it out of the bonus, the multiplicative one includes it.
- **T-3 and T-4.** Take the lowest pellet number (T-3), or use Impact and Puncture as the two statuses (T-4).
- **The eight attacks that were open in AC-69** are answered: all add, five by readings of April 2023, three by verdicts (Alternox Prime, Nunchasa,
  Onos). Numbers for two, if anyone wants a check: Nataruk quick shot 1,913 additive / 3,101 multiplicative, Nunchasa charged shot 1,700 / 2,756
  (same setup).
- Worth adding, from the source: Gorgon Wraith, Incarnon form, direct hit; ratio 1.60 or 2.60. No sheet names it; the wiki's entry (adding) decides
  the default, but it names only the hitscan attack.

## Round two, part 2: Incarnon weapons (R2-T1 to R2-T12)

Source: `research/findings/round2-2026-12-incarnon-catalogue.md` §7, ids, text and numbers unchanged. Setup unless stated: Simulacrum,
unarmored target without weakness to the types used, body shots, non-crit numbers. The predictions include the rounding of damage types to 1/32.

### R2-T1 Do Latron Prime's extra projectiles use the plain Latron's stats? (R2-IN-01)

- Status: **settled by the wiki (R-F)**: `W:Latron_Prime`, `W:Latron_Incarnon_Genesis` (bug present). It would also show which flat the extra projectile carries, which is open.
- Settles: AC-173

Latron Prime in the form, an Evolution II perk (+6), Split Chamber, no damage mods. Write down the explosion numbers of many shots.
- Bug present: explosions of 146 and also 86 (or 128, if the extra one carries Latron's +48); crits of the small ones are about 3.0×, of the large ones 3.4×.
- Fixed: only 146.

- Result:

### R2-T2 Does the CO bonus multiply on the untested forms? (R2-IN-03)

- Status: **partly answered (R-G)**: Phenmor, Laetum and Dera add by readings of April 2023; Strun, the Torid beam and Lex add and **Gammacor multiplies** (870) by first-hand verdicts (WFCD list r87, r90, r267, r257). Still needed for: Gorgon and Vectis, whose rows are second-hand (r73, r92), flagged. Gammacor is worth running too, because its default changed without a number.
- Settles: AC-114

**Count the statuses first** (added by verifier): the predictions hold for exactly two distinct statuses on the target when the shot lands, and most of these forms add their own. Apply two statuses with another weapon, choose them from the
list, and read the first shot only: Gorgon Heat (forced by the blast) and Impact, Strun Impact and Blast, Vectis Cold (forced) and any other, Torid Toxin and any other, Gammacor Impact and Cold (both forced), Lex Impact and Radiation,
Phenmor Radiation and Slash, Laetum Impact and Radiation. With three statuses the numbers are 5.05 × or 9.01 × the base for primaries, 6.8 × or 14.72 × for secondaries.

Two statuses kept on the target, full Galvanized stacks, no Evolution II flat (or a perk whose flat you subtract), read the direct hit. Primaries: Serration (or Primed Point Blank) +165 %, two stacks (C = 1.6). Secondaries: Hornet Strike +220 %, three stacks (C = 2.4). One mode per line is enough to settle a family.

| Form | Direct hit base | If adding | If multiplying |
|---|---|---|---|
| Gorgon | 100 (shows 97: 20 / 60 / 20 rounds to 6 + 19 + 6 parts of 32) | 412 | 667 |
| Strun | 100 | 425 | 689 |
| Vectis Prime (below the first combo step) | 150 | 638 | 1,034 |
| Torid beam, fully ramped | 51 | 217 | 351 |
| Gammacor | 80 | 448 | 870 |
| Lex | 1,000 | 5,600 | 10,880 |
| Control, projectile the wiki says adds: Phenmor | 140 | 595 | 965 |
| Control, projectile the wiki measured as adding: Laetum | 100 | 560 | 1,088 |
| Normal attack of Dera | 30 | 128 | 207 |

If the two controls multiply, the wiki's "adding" entries for projectiles are out of date, and Atomos, Cestra, Despair, Lex Prime and Boltor have to be measured as well before the owner's rule can be called free of exceptions. If the controls add, the
wiki's entries stand and the unsettled forms are read one by one.

- Result:

### R2-T3 Is the status perk divided by the form's pellets on Lato and Boltor? (R2-IN-02)

- Status: **needed**: the pages of Lato and Boltor are silent.
- Settles: AC-174

Read the arsenal's form status chance and count procs over 200 hits.
- Boltor, Elemental Balance: 16 % per pellet if divided, 29.3 % if not: 32 or 59 procs in 200 pellet hits, a clear difference. Lato, Survivor's Edge: 12 % or 18 %: 24 or 36 in 200, which chance can blur; take 500 pellet hits (60 or 90).

- Result:

### R2-T4 Does Lato's flat count once per pellet? (R2-IN-05)

- Status: **partly settled by the wiki (R-F)**: the catalogue's 174 decides once per shot for Lato Vandal (87). **Needed** for plain Lato.
- Settles: AC-175

Lato Vandal form, Haven Foray, no overshields, no mods. One pellet on the body: 98 (per pellet) or 87 (once per shot). Plain Lato: 104 or 84.

- Result:

### R2-T5 Does Double Tap raise the direct hit of the form? (R2-IN-06)

- Status: **settled by the wiki (R-F)**: `W:Double_Tap` §Bugs names the direct hit (56).
- Settles: AC-176

Latron Prime form, +6 perk, 20 stacks. Direct hit 56 (page) or 280 (spec); explosion 730 in both cases.

- Result:

### R2-T6 Does the form's +100 % reach Dual Ichor's cloud a second time?

- Status: **needed**: the page says that the bonus applies, not whether 440 already contains it; the default is 880.
- Settles: AC-178

In the form, an Evolution II perk, no mods, status-immune or fresh target inside a cloud. 440 (the page's figure is final) or 880 (it is a base value).

- Result:

### R2-T7 Which falloff does Furis' form have? (R2-IN-10)

- Status: **needed**: page and data module contradict each other; the default is the page's 80.
- Settles: AC-180

Furis form (100), no flat perk, target at 16 m: 80 (page) or 52 (module).

- Result:

### R2-T8 How many of Boar's beams hit one enemy? (R2-IN-09)

- Status: **needed**: the wiki is silent on how many beams hit one enemy.
- Settles: AC-179

Boar form, no perks or mods, lone target, fully ramped. One number of 20 per tick; three numbers of 20, or 60, if all three beams lock on.

- Result:

### R2-T9 Does Miter's Ready Retaliation work? (R2-IN-12)

- Status: **settled by the wiki (R-F)**: `W:Miter` (does not work, 2.0 s).
- Settles: AC-33

Empty the magazine, time two reloads in a row: 2.0 s (does not work) or 1.0 s.

- Result:

### R2-T10 Does either Evolution II perk of Bo raise combo gain? (R2-IN-14)

- Status: **partly settled by the wiki (R-F)**: Swordsman's Flourish gives nothing (`W:Bo_Incarnon_Genesis`, `W:Bo_Prime`). **Needed** for Stalwart Oak, where the pages disagree.
- Settles: AC-103

Melee held, 20 single hits of 100 % strikes: 20 points (no effect) or 40 (Swordsman's Flourish works). Repeat with Stalwart Oak while blocking, armor over 450 (80 points if its +300 % works).

- Result:

### R2-T11 Does the flat reach the blast of a projectile form?

- Status: **settled by the wiki (R-F)** as an assumption of the wiki: the perk text raises the weapon's base damage and no page excludes the blast (157; 224).
- Settles: AC-35

Miter form, Swift Sawblades (+77), no channelled ability: explosion 157 (reaches it) or 80 (does not); direct hit 133 (137 before rounding). Strun form with +54: 224 or 170.

- Result:

### R2-T12 Is the forced Impact proc of plain Lex and Latron real? (R2-IN-07)

- Status: **settled by the wiki (R-F)**: `W:Lex_Incarnon_Genesis`, `W:Latron_Incarnon_Genesis` (on every direct hit).
- Settles: AC-177

Lex and Latron form at the base status chance of 22 % / 24 %: the Impact icon must appear on every direct hit (page), or by chance only (module): Latron about 24 % of hits (pure Impact), Lex about 7 % (22 % × 300 / 1,000).

- Result:

## Round two, part 3: Stahlta and Acceltra (CS-T01 to CS-T15)

Source: `research/findings/round2-2026-12-case-studies.md` §6, ids and numbers unchanged.

**Setup.** Simulacrum, ordinary Charger (not the Deimos Charger), any body part, single shots, white numbers unless the test says otherwise.
"3 statuses" = Impact, Puncture and Slash already on the target, put there by another weapon; no knockdown. For Galvanized Aptitude first kill two
enemies with the gun (2 stacks, 20 s). Level 100 or more; Steel Path for the charged shots with Primary Compression. Use a fresh target for every
charged shot, because the Stahlta's explosion can add Radiation as a fourth status (then 8,348 / 4,388 in CS-T02 and 56,429 in CS-T07). Expected numbers
include the Charger's Slash weakness; predictions that end in exactly .5 may show 1 lower. If fewer statuses are up:

| Statuses on the target | Stahlta Auto: multiplies / adds | Stahlta direct hit: multiplies / adds | Acceltra impact: adds 26 / adds 28 / adds 35 / multiplies |
|---|---|---|---|
| 0 | 170 | 1,988 | 93 |
| 1 | 306 / 221 | 3,578 / 2,588 | 114 / 115 / 121 / 167 |
| 2 | 442 / 273 | 5,168 / 3,188 | 134 / 138 / 149 / 241 |
| 3 | **578 / 324** | **6,758 / 3,788** | **155 / 160 / 177 / 315** |

### CS-T01 Does Aptitude multiply or add on automatic fire?

- Status: **answered by a reading of April 2023 (R-G)**: multiplies (578); see T-B.
- Settles: no cluster (the CO behaviour of the Stahlta)
- Setup: Stahlta, Serration + Galvanized Aptitude (2 stacks), 3 statuses, one automatic shot
- Expected: multiplies (wiki, spec): **578**; adds: **324**; no effect: 170
- Result:

### CS-T02 The same for the charged shot; does Aptitude reach the explosion?

- Status: **answered by a reading of April 2023 (R-G)** for the direct hit: multiplies (6,758); the explosion by the CO page's rule and a verdict: none (3,180).
- Settles: the same
- Setup: same build, one charged shot
- Expected: direct hit: multiplies 6,758; adds 3,788; none 1,988. Explosion: none (wiki, spec) **3,180**; adds 6,060; multiplies 10,812
- Result:

### CS-T03 Does Aptitude add or multiply on the rocket impact, and on which base?

- Status: **answered by a reading of April 2023 (R-G)**: adds on 26 (155); see T-A.
- Settles: AC-69
- Setup: Acceltra, Serration + Galvanized Aptitude (2 stacks), 3 statuses, **from less than 7 m**, so that the rocket does not explode and only one number appears
- Expected: adds on 26 (wiki, spec): **155**; adds on 28 (wiki until 2025-05-22): **160**; adds on 35: **177**; multiplies: **315**; multiplies on 26: 258; no effect: 93
- Result:

### CS-T04 Does Aptitude reach the Acceltra's explosion?

- Status: **settled by the wiki (R-F)**: the CO page's rule for projectile explosions (128).
- Settles: no cluster (04 §2.5)
- Setup: as CS-T03 from more than 7 m; read the second number
- Expected: none (wiki, spec): **128**; adds: 243; multiplies: 434
- Result:

### CS-T05 Does a crit multiply the Aptitude part of an adding weapon? (00 OQ-001, IGT-01)

- Status: **answered by readings of April 2023 (R-G)**: yes (434). Critical hits on adding attacks equal (base part + CO part) × crit multiplier: Daikyu 755 × 4.25 × 2 = 6,418, read 6,416 (PB23 r40); Kuva Bramma 2,088, read 2,090 (r66); Dread 1,811, read 1,808 (r47).
- Settles: OQ-001
- Setup: as CS-T03, read the yellow number
- Expected: yes (spec): **434** (base 28: 447); no: 322 (base 28: 327)
- Result:

### CS-T06 Does Compression work on the Stahlta's charged shot, on both hits, and does it multiply?

- Status: **answered by a verdict (R-G)**: the WFCD list has the alt-fire at 100 %, multiplying, ticked as retested for Update 45 (*Compression* r78), as the wiki's row "Alt-Fire + AoE" (13,436; 21,497).
- Settles: AC-07
- Setup: Stahlta, Serration + Primary Compression rank 5, no Aptitude, aimed charged shot
- Expected: direct hit: multiplies (wiki, spec) **13,436**; adds 6,308; none 1,988. Explosion: multiplies **21,497**; adds 10,092; none 3,180
- Result:

### CS-T07 Do both bonuses multiply each other?

- Status: **settled by the wiki (R-F)**: both pages call their bonus multiplicative (45,681).
- Settles: AC-07
- Setup: as CS-T06 plus Aptitude (2 stacks), 3 statuses; direct hit
- Expected: all multiply (spec): **45,681**; Aptitude adds to Serration, Compression multiplies: 25,604; Aptitude and Compression add to each other: 18,206; Compression skips Aptitude: 15,236
- Result:

### CS-T08 On the Acceltra, does Compression skip the Aptitude part, and does the impact get Compression at all?

- Status: **settled by the wiki (R-F)**: the CO page §Math lists Compression among the factors an adding bonus skips (452).
- Settles: AC-07
- Setup: Acceltra, Serration + Aptitude (2 stacks) + Compression rank 5, 3 statuses, aimed, **less than 7 m**
- Expected: Compression skips Aptitude (wiki, spec): **452** (base 28: 457); multiplies it too: 652; Compression adds: 267; impact gets no Compression: 155; everything multiplies: 1,324
- Result:

### CS-T09 Does Compression touch the Stahlta's **automatic** fire?

- Status: **answered by a verdict (R-G)**: no (170). The document of the WFCD list's keeper: the bonus "only applies to hits that have a radial attached to them as far as I can tell". A cheap check, because of its last words.
- Settles: AC-07
- Setup: Serration + Compression, aimed automatic fire
- Expected: no (spec, no source): **170**, 40 shots per magazine; yes: 1,150, or 58 to 59 shots
- Result:

### CS-T10 How many charged shots does a magazine give when the cost does not divide it?

- Status: **settled by the wiki (R-F)**: `W:Ammo` (whole shots) and `W:Quellor` (2 shots).
- Settles: AC-171
- Setup: (a) Magazine Warp (+30 %: 52 rounds), no arcane; (b) no magazine mod, Compression rank 5, aimed
- Expected: (a) 2 shots, reload with 12 rounds left (schedule); a third shot would support the page's 2.6. (b) counter 40, 27, 13, then reload after **2** shots (schedule); 3 shots support the page's 2.93
- Result:

### CS-T11 Does the fire-rate delay follow every charge?

- Status: **settled by the wiki (R-F)**: `W:Damage/Calculation`, charge formula (7.60 s).
- Settles: no cluster (06 E-6.26)
- Setup: unmodded Stahlta, hold the charged fire for three magazines, film it
- Expected: page and spec: 3.10 s between shots, **7.60 s** per magazine and reload; charge time only: 4.60 s
- Result:

### CS-T12 Rounding of damage types and of the crit multiplier

- Status: **settled by the wiki (R-F)**: `W:Damage/Calculation` §Quantization and `W:Critical_Hit` §Quantization (64; 115).
- Settles: AC-186
- Setup: unmodded Stahlta, automatic fire
- Expected: white: 1/32 steps (page, spec) **64**; no rounding 66; old 1/16 steps 67. Yellow: rounded crit multiplier (spec) **115**; exact 1.8: 116
- Result:

### CS-T13 Do armor and type modifier multiply?

- Status: **settled by the wiki (R-F)**: `W:Damage_Reduction` §With Damage Type Modifiers (19).
- Settles: AC-185
- Setup: unmodded Acceltra, less than 7 m, Lancer of level 100, body
- Expected: multiply (spec): **19**; page formula as printed: 13. With Serration: 50 / 34
- Result:

### CS-T14 Base of Aptitude on the Acceltra **Prime** (replaces IGT-61, which lacks the third reading)

- Status: **answered by a verdict (R-G)**: own 44, 222 (WFCD list r7, "100%"). Takes the place of IGT-61.
- Settles: AC-69
- Setup: as CS-T03 with Acceltra Prime
- Expected: own 44 (default of doc 10): **222**; 74.3 % of 44: 195; the same 26: 179 (28: 184); multiplies: 396
- Result:

### CS-T15 Control for the owner's rule: does Aptitude work on a **hitscan** gun?

- Status: **answered by readings of February 2022 (R-G)**: hitscan guns add: Kohm, Kohmak, Twin Kohmak 35 → 147, Tenora charged 251 → 1,068 (PB22 Hitscan r2, r4, r9, r7).
- Settles: AC-60
- Setup: Braton Prime, normal form, Serration + Aptitude (2 stacks), 3 statuses
- Expected: adds (wiki, spec): **229**; no effect: 120; multiplies: 409
- Result:

## Tests from the community spreadsheets (SH-T1 to SH-T3)

Source: `research/findings/round2-2026-12-community-sheets.md` §7; the expected numbers are computed here from the values quoted. Unarmored target
without weakness, no mods unless stated.

### SH-T1 How much Condition Overload does Caustacyst's heavy wave get?

- Status: **needed**: the wiki's tick says multiplicative, the WFCD list says 850 % (r406, "Sludge Trail"), and it is not certain that this row means the wave.
- Settles: AC-66
- Impact: factor 5.6 on the wave
- Setup: Caustacyst heavy attack at close range, Condition Overload, 2 statuses (C = 1.6), no other damage mod. Read the wave's hit (225 Corrosive) and the pool's ticks (98) separately, then without Condition Overload.
- Expected: wave: 585 at 100 %; 3,285 at 850 %; 225 with no effect. Pool: 98 (page: no Condition Overload)
- Result:

### SH-T2 Do the gauge-fed alternate fires hit for five times their listed damage?

- Status: **partly answered (R-G)**: Trumna's grenade contact by a reading of February 2022 (500), Trumna Prime's by a verdict. Still needed for: the explosions, and Mausolon, Cortege and Morgha, because it is not certain that the data module holds the arsenal's numbers.
- Settles: AC-195
- Impact: factor 5 on seven attacks and their explosions
- Setup: no mods, full gauge, one shot at a single target; arch-guns on foot. Read contact and explosion separately and note the arsenal's numbers.
- Expected (module value / five times): Trumna contact 100 / 500, explosion 1,000 / 5,000; Mausolon (Atmosphere) 1,500 / 7,500 and 4,500 / 22,500; Cortege (Atmosphere), each grenade 20 / 100 and 2,000 / 10,000; Morgha (Atmosphere) 200 / 1,000 and 7,200 / 36,000
- Result:

### SH-T3 What does a Chain Shatter detonation of Thalys deal?

- Status: **needed**: `W:Thalys` and the testers' document contradict each other, and neither publishes a reading.
- Settles: AC-194
- Impact: about factor 9 at 1x combo, reversed at high combo
- Setup: Thalys in Incarnon form with Chain Shatter, one shard in the only target, no mods. First heavy attack at 1x combo, then with a new shard at 2x. Count the detonation numbers.
- Expected: wiki: one number of 600 at 1x, 1,200 at 2x. Document: about 1,800 (eight times 225) for each of three hits, the same at 2x
- Result:

## Open questions without a usable test

The audits name these as open but give no expected numbers, or say that no public source can answer them.

- OQ-714: what the stance field `StatusMultiplier` does (Blind Justice, Tranquil Cleave, Decisive Judgement); melee audit, section 6 item 13.
- Whether Tenet Detron's extra pellets get the progenitor bonus; why a given projectile multiplies CO; the CO behaviour of Hate's
  spectral blades; whether the stance CO ratios still hold after U35.5 (co-family audit, end of section 6).
- Whether Melee Careen's ×2.5 applies again to DoT ticks; whether Flashing Bleed's chance doubles below 2.5 attacks per second;
  whether Furis Stormburst's +0.4 multishot is base, relative or final; whether Shotgun Vendetta is additive with multishot mods; the
  Mercy threshold per enemy (weapon-bonuses audit, end of section 6).
