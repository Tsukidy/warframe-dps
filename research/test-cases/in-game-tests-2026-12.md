Status: draft (tests proposed 2026-12-28; no results yet)

# In-game tests proposed by the 2026-12 audits

**Why these tests matter.** They are now the main independent check of our calculations: since the owner's decision of 2026-12-28
the game is the only standard, and our numbers are no longer compared with another calculator. Rules that had only the inspiration
as a source will be added here by the spec tickets (sessions 16 to 18). Where an "Expected" line below names the inspiration, it is
one possible explanation, not evidence.

**For the person running the tests.** Run each test in the Simulacrum unless it says otherwise. Fill in the "Result:" line with
the date, the game version (hotfix number), the exact build (weapon, mods with ranks, arcanes, frame and Ability Strength), the
enemy with its level and options, and the raw numbers you read, not only which hypothesis won. Say how many repeats you made,
and note anything that differed from the setup. If the numbers fit no hypothesis, write them down anyway: that is a result too.
When a result is in, the spec's source order (00 §1.4) puts it above every other source.

Unless a test says otherwise: one target, unarmored, of a type that is neutral to the damage used, no weak-point hit, non-critical
numbers, before display rounding. "2 statuses" means two different statuses applied beforehand by another source; C is the
Condition Overload sum. "Spec" is what the damage spec does today, "page" is a wiki page.

83 tests in 15 sessions, merged from the 96 proposals in section 6 of the eight audit files. Sessions, and tests inside a session, are
ordered roughly by how much the answer changes damage numbers and how many weapons it affects; each session groups tests that
share weapons or targets. `AC-nn` is a cluster of the
[register](../../docs/mechanics/audit-2026-12-register.md). "Source" names the audit and the number of the proposal in its section 6
(CO co-family, DP direct-pipeline, DE dot-enemy, FB frame-buffs, GC game-changes, ML melee, RG ranged, WB weapon-bonuses).

## Session 1: Condition Overload basics (rifles and pistols with a Galvanized mod)

Needs: Any adding-CO weapon with a Galvanized mod, Scourge, Vadarya Prime, Kuva Ogris or another untested projectile weapon; two different statuses applied beforehand by another source.

### IGT-01 Does the body-part multiplier apply to the CO part of a hit on an adding weapon?

- Settles: AC-69; OQ-001
- Impact: every head or weak-point hit on every adding-CO attack
- Setup: Any weapon whose CO behaviour is adding, Galvanized mod at full stacks. One head hit and one body hit, each with CO and without CO.
- Expected:
  - spec: the CO part scales with the head multiplier
  - Innodem page formula: the CO part does not scale with it
- Source: CO 11
- Result:

### IGT-02 Does a projectile weapon without any CO evidence add or multiply?

- Settles: AC-60, AC-114; OQ-409
- Impact: factor 1.6 to 1.9; 26 attacks without evidence, about one gun projectile in three
- Setup: Kuva Ogris rocket impact, Coda Tysis, Riot-848 or another weapon of the list in finding AUD-CO-14. Serration or Hornet Strike plus the Galvanized mod at full stacks, 2 statuses.
- Expected:
  - rifle (C = 1.6): 4.25 × base if adding, 6.89 × base if multiplying
  - pistol (C = 2.4): 5.6 × base if adding, 10.88 × base if multiplying
- Source: CO 10
- Result:

### IGT-03 Does the Scourge primary fire add or multiply CO?

- Settles: AC-69
- Impact: factor 1.62 on Scourge and Scourge Prime (manager ruling R-B keeps adding until this is measured)
- Setup: Scourge primary fire direct hit (70 base), Serration, Galvanized Aptitude at 2 stacks, 2 statuses. Repeat with the spear throw (150 base).
- Expected:
  - primary fire adding: 297.5; multiplying: 482.3
  - spear throw adding: 637.5; multiplying: 1,033.5
- Source: CO 3
- Result:

### IGT-04 Does Vadarya Prime's own shot receive CO?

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

- Settles: AC-02, AC-04
- Impact: factor 1.5 on every Tau + physical build against a faction with a physical modifier
- Setup: Pure-Impact weapon (Desert Wind without augments, or a slam), Heavy Trauma + Sensate Strike, unarmored Grineer target.
- Expected:
  - Bind is neutral: 3.406 × Y0
  - Bind keeps Impact's ×1.5: 5.109 × Y0
- Source: DP Q-2
- Result:

### IGT-06 Does Tau raise the same weapon's own status chance?

- Settles: AC-03, AC-123; OQ-311
- Impact: up to factor 2 on rolled status chance in every build with a Tau mod
- Setup: Weapon with only a Tau source and 100 % status chance; ten hits on one target. Count Tau stacks and later procs per hit.
- Expected:
  - self-applying: procs per hit rise towards 2
  - not self-applying: they stay at 1
- Source: DE 14
- Result:

### IGT-07 Which physical type combines when one mod gives two?

- Settles: AC-02
- Impact: the damage type and the Slash procs of every build with Rending Strike and a Tau mod
- Setup: Lesion or any melee weapon with all three physical types; only Rending Strike and Sensate Strike. Read the arsenal.
- Expected:
  - Marrow (last listed line first; wiki)
  - Rend (inspiration)
- Source: GC 2; DP Q-1
- Result:

### IGT-08 How do riven physical traits, positive and negative, take part in the Tau combination?

- Settles: AC-02
- Impact: damage type of every riven build with a Tau mod
- Setup: (a) Riven with two physical traits plus a Sensate mod. (b) Riven with a −146 % to −178 % physical curse plus a Sensate mod, then with an offsetting physical mod that lifts the total above −100 %. (c) Two physical types with the first one below −100 %. Read the arsenal.
- Expected:
  - (a) the last displayed trait wins, as for riven elements, or the first
  - (b) plain Tau with the curse alone; the combined type with the offsetting mod
  - (c) the second type combines, or none does
- Source: GC 3; DP Q-3
- Result:

### IGT-09 What is left of Phoenix Talons when its type is merged into Bind?

- Settles: AC-21
- Impact: up to 30 % of base on physical melee builds with Phoenix Talons and Tau
- Setup: Fragor Prime (IMP 189, PUN 40.5, SLA 40.5), Heavy Trauma + Sensate Strike, Phoenix Talons on and off, neutral target.
- Expected:
  - the +30 % is lost completely
  - only the Impact-weighted share is lost
  - it is spread over Puncture and Slash
- Source: GC 4
- Result:

### IGT-10 Does Melee Doughty give nothing when Puncture became Marrow?

- Settles: AC-57, AC-146
- Impact: the whole Melee Doughty bonus on Puncture melee builds with Tau
- Setup: Destreza Prime, Auger Strike, Sensate Strike, Melee Doughty. Compare the critical multiplier with and without Sensate Strike.
- Expected:
  - the bonus drops to 0
  - the bonus stays
- Source: DP Q-9
- Result:

### IGT-11 How long does a Bind proc last?

- Settles: AC-03
- Impact: uptime of one status for the CO count
- Setup: Bind proc without duration mods; read the status icon timer.
- Expected:
  - 7 s (Bind page)
  - 8 s (`Status_Effect` table)
- Source: GC 9; DE 11
- Result:

### IGT-12 Is Lesion's attack-speed buff multiplicative?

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

- Settles: AC-11; OQ-009, OQ-010, OQ-501
- Impact: up to factor 2.76 on the health of Eximus units with a base level above 1 (76 records)
- Setup: Eximus Heavy Gunner, normal path. Read its health at level 58 and at level 30.
- Expected:
  - level 58: 113,998 (base level 1); 86,694 (absolute step, L − 8 curve); 82,305 (current spec)
  - level 30: 11,192; 6,480; 4,061 (same order)
- Source: DE 1; DE 2
- Result:

### IGT-14 Which level-scaling class do Sump Dazannah and Fornax Drowners use?

- Settles: AC-14
- Impact: factor 2.33 on the health of 40 enemy records
- Setup: Level 100, no Steel Path, not Eximus. Read the health of a Sump Marauder (base 325) and a Drowner Clotholyst (base 375).
- Expected:
  - Sump Marauder: 35,033 (Default); 81,537 (Orokin, as the Anarchs)
  - Drowner Clotholyst: 40,423 (Default); 94,082 (Orokin)
- Source: GC 1
- Result:

### IGT-15 Does damage that breaks an enemy's overguard carry over?

- Settles: AC-17; OQ-011
- Impact: time to kill of every overguarded enemy, largest with heavy single hits
- Setup: Eximus with a known overguard remainder X and no shield. One non-critical hit worth about 3X overguard damage.
- Expected:
  - carry over: health drops by the excess
  - discard (current spec): health untouched
- Source: DE 3
- Result:

### IGT-16 Is `EximusHealth` of the new factions already increased?

- Settles: AC-16
- Impact: 10.7 % on 17 enemy records
- Setup: Sump Arcus Eximus, level 50, normal path. Read its health.
- Expected:
  - 43,724 (`Health` 150 is the base)
  - 48,388 (`EximusHealth` 262 is the base)
- Source: DE 13
- Result:

### IGT-17 Do Sentient bonuses reach the Drowners, and does any faction mod reach the Dazannah?

- Settles: AC-04, AC-12
- Impact: the faction multiplier on 40 enemy records, twice on DoT
- Setup: Bane-type mod, Roar and a Kinbound mod against a Drowner Clotholyst; any faction mod against a Sump Bushi.
- Expected:
  - Sentient bonuses apply to the Drowner
  - no faction mod applies to the Sump Bushi
- Source: DE 12
- Result:

### IGT-18 Does a Hokra brother cap damage per hit?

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

- Settles: AC-47
- Impact: up to factor 2 on every extra hit while Viral builds up
- Setup: Clean unarmored target, weapon with a forced or > 100 % Viral status, one pellet. Record the first hit and the first extra hit, for Toxic Lash, Xata's Whisper and Sangodae. The extra hit's type must be neutral on the target. H = parent health damage without Viral, p = fraction.
- Expected:
  - before the parent's procs: p·H (Toxic Lash 30, Xata's Whisper 26, Sangodae 50 per 100)
  - after them: 2·p·H (60, 52, 100)
- Source: FB T1
- Result:

### IGT-22 Which debuffs raise damage to the overguard layer?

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

- Settles: AC-140; OQ-417
- Impact: 33 % on every hit into a Magnetize bubble at that Strength
- Setup: Magnetize on one target at 200 % Strength.
- Expected:
  - ×4.0 (Strength multiplies the factor)
  - ×3.0 (Strength multiplies the bonus)
- Source: FB T3
- Result:

### IGT-25 Does Splinter Storm raise weapon damage?

- Settles: AC-141
- Impact: 35 % for every weapon with that debuff
- Setup: Gara, Splinter Storm on an enemy at 100 % Strength; one shot before and after.
- Expected:
  - ×1.35 (raises weapon damage; current decision)
  - ×1.00
- Source: FB T4
- Result:

### IGT-26 Is Takedown's pulse taken from damage before or after armor?

- Settles: AC-54
- Impact: up to the enemy's armor reduction on the echoed half
- Setup: Takedown on one armored enemy at 100 % Strength. Compare the pulse with the displayed damage.
- Expected:
  - 50 % of the displayed damage
  - 50 % of the damage before armor
- Source: FB T6
- Result:

### IGT-27 Can Sangodae and Resupply be active together?

- Settles: AC-46
- Impact: one extra hit more or less for Narin with Cyte-09
- Setup: Pick up a Sangodae rune while Resupply Heat is active.
- Expected:
  - both extra hits appear
  - only one appears (shared slot)
- Source: FB T7
- Result:

### IGT-28 Which buckets do Zid-An Asheir and Blazing Glory use?

- Settles: AC-32, AC-44
- Impact: status chance 40 % or 310 % on low-status weapons
- Setup: (a) Zid-An Asheir at +300 % on a weapon with 10 % status chance. (b) Blazing Glory on a melee weapon with a Cold mod.
- Expected:
  - (a) 40 % if relative, 310 % if absolute
  - (b) Blast if its Heat combines, separate Heat if not
- Source: FB T8
- Result:

### IGT-29 Do several Elemental Focus auras add up in a squad?

- Settles: AC-27
- Impact: 0.12 relative status chance per extra aura
- Setup: Two Elemental Focus auras in a squad; read the status chance.
- Expected:
  - +12 %
  - +24 %
- Source: FB T10
- Result:

### IGT-30 Do Grave Spirit's two values add up on Doomed targets?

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

- Settles: AC-20
- Impact: up to 5.9 % average damage in the spec's example build
- Setup: Rifle with a low critical chance and Piercing Caliber, target kept at 6 Puncture stacks, hitscan body hits, 1,000 hits.
- Expected:
  - weapon chance + 30 points
  - weapon chance + 25 points
- Source: DP Q-8
- Result:

### IGT-33 Does a negative damage type subtract from the hit?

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

- Settles: AUD-DE-04 (register section 4.1); OQ-307
- Impact: up to one extra tick per Electricity or Gas proc (9 instead of 8 at +45 %), also the Magnetic break proc
- Setup: Weapon with one Electricity source, no crit, Fanged Fusillade (+45 % status duration), one proc. Count the ticks. Repeat with Slash.
- Expected:
  - Electricity 9 (ceil; inspiration)
  - Electricity 8 (floor; spec)
  - Slash 8 in both cases
- Source: DE 4
- Result:

### IGT-35 Do the Slash procs of one shot share one tick and one "+1"?

- Settles: AC-18
- Impact: up to 8 % at this low seed, 4.3 % for a hundred stacks of seed 20; also the count of damage instances
- Setup: Weapon that lands 8 pellets, all proccing Slash on one shot, seed 10 each.
- Expected:
  - one number (80 + 1) × 0.35 = 28.35
  - eight numbers of 3.85
- Source: DE 6
- Result:

### IGT-36 Is status damage applied before or after the "+1"?

- Settles: AC-18; OQ-301
- Impact: below 1 % for normal seeds
- Setup: No elemental or faction bonus. (a) Toxin, seed 10, +165 % status damage. (b) Slash, seed 100, +180 % status damage. (Seed 40 with +90 % shows the same rounded number under both rules, so it does not decide.)
- Expected:
  - (a) new formula 13.75, shown as 14; old 14.575, shown as 15
  - (b) new 98.35, shown as 98; old 98.98, shown as 99
- Source: GC 8; DE 5
- Result:

### IGT-37 Is the health deducted per instance a whole number?

- Settles: AC-19
- Impact: at most 0.5 per instance; visible only on fast, low-damage weapons
- Setup: Enemy with known health and a weapon that deals a small fractional amount per hit (raw 1.4, or any value ending in .4), many hits.
- Expected:
  - rounded: health falls by 1 per hit of 1.4
  - not rounded: health falls by 1.4 per hit
- Source: DE 7; DP Q-10
- Result:

### IGT-38 Do two Electricity procs of one weapon tick on a shared pulse?

- Settles: AC-18
- Impact: tick times and the number of "+1" terms
- Setup: Two Electricity procs 0.5 s apart from the same weapon.
- Expected:
  - one number per second (shared pulse)
  - two numbers per second
- Source: DE 8
- Result:

### IGT-39 Does a Magnetic shield break deal an extra immediate packet?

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

- Settles: AC-35, AC-94; OQ-725
- Impact: up to 50 % on strikes of 300 %; 24 Genesis melee records
- Setup: Skana Incarnon Genesis with an Evolution II perk (X = 100, B = 120), form off, one 200 % strike of a Sword stance. Repeat with Ack & Brunt (B = 149, X = 150).
- Expected:
  - Skana: 440 if multiplied (spec), 340 if not
  - Ack & Brunt: 598 if multiplied, 448 if not
- Source: ML 1
- Result:

### IGT-41 Do melee damage mods reach the spectral daggers, and does CO multiply on them?

- Settles: AC-66, AC-93
- Impact: factor 1.6 to 2.65 on the projectiles of four Incarnon families
- Setup: (a) Okina Incarnon "Spectral Dagger" (140) with Primed Pressure Point and Condition Overload, 2 statuses. (b) Ceramic Dagger in Incarnon form without mods, then with Primed Pressure Point.
- Expected:
  - (a) 364 (pages: universal only, CO multiplying); 595 (spec)
  - (b) unchanged (pages); ×1.825 if the form's +100 % also applied; ×2.65 if it did not (spec)
- Source: CO 6; WB 3
- Result:

### IGT-42 Do melee damage mods and the combo multiplier reach the Tenet Agendus disk, and do mods reach Tatsu's souls?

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

- Settles: AC-69, AC-110
- Impact: factor 17.6 on one attack
- Setup: Zenistar disc contact (75), Condition Overload, 2 statuses.
- Expected:
  - none (weapon page): 75
  - row 169: 1,323
- Source: CO 7
- Result:

### IGT-44 Do the Obex and Destreza flat perks do anything?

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

- Settles: AC-10
- Impact: factor 2 on the first cast, up to 12x in a sustained loop; 8 pseudo-exalted records
- Setup: Landslide with Corrupt Charge, first cast. Blade Storm: read the counter after one enemy hit.
- Expected:
  - Landslide: 700 (2x) or 350 (1x; spec)
  - Blade Storm: 3 or 20
- Source: ML 7
- Result:

### IGT-46 How much combo does one gunblade shot give, and do Sarpa's ten-bullet stance attacks deal full damage per bullet?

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

- Settles: AC-96
- Impact: factor 1.40 on the Block loop
- Setup: Verdilac, Block combo waves.
- Expected:
  - 852, 426 and 1,065
  - 213 each (spec)
- Source: ML 2
- Result:

### IGT-51 Does Argo & Vel's heavy glaive have its 3x multiplier?

- Settles: AC-97
- Impact: factor 3 on the glaive hit
- Setup: Argo & Vel heavy attack, thrown glaive.
- Expected:
  - 600
  - 200 (spec)
- Source: ML 2
- Result:

### IGT-52 Does the Korumm Block shockwave hit the struck target, and what does Azothane's deal?

- Settles: AC-100
- Impact: factor 1.8 on the unmodded Korumm Block loop
- Setup: Korumm Block combo on one target, then with Seismic Wave. Azothane Block combo shockwave.
- Expected:
  - Korumm: a third number of 1,040, and 3,120 with Seismic Wave; or no third number
  - Azothane: 85 or 170
- Source: ML 10
- Result:

### IGT-53 Do warfan slams hit twice, and with which combo multiplier?

- Settles: AC-106
- Impact: factor 2 on normal slams, 1.67 on heavy slams; 6 warfans
- Setup: Gunsen (160): normal slam at the centre, then a heavy slam. Repeat with Quassus Prime.
- Expected:
  - normal slam: two numbers of 320, or one
  - heavy slam: 480 and 320, or 480 alone
- Source: ML 8
- Result:

### IGT-54 Is the Machete first heavy 5x or 6x?

- Settles: AC-98
- Impact: 20 % on the first heavy of 10 machetes and machete zaws
- Setup: Prisma Machete (193), first heavy attack.
- Expected:
  - four numbers of 241.25 (sum 965)
  - four numbers of 289.5 (sum 1,158; spec)
- Source: ML 4
- Result:

### IGT-55 Which heavy-only bonuses reach heavy projectiles?

- Settles: AC-101; OQ-717
- Impact: 1.5 times the critical chance on Syam waves; Killing Blow on five weapon families
- Setup: Arum Spinosa first heavy with and without Killing Blow. Syam wave critical rate with True Steel (critical chance 0.22).
- Expected:
  - Arum Spinosa: the spines gain Killing Blow, or do not
  - Syam: 0.748 (doubled True Steel) or 0.484
- Source: ML 11
- Result:

### IGT-56 Does one Corufell heavy fire one or two projectiles?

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

- Settles: AC-64; OQ-212
- Impact: 25 % on nine of ten pellets, 35 % on extra pellets
- Setup: Tenet Detron primary, one multishot mod, Galvanized Shot at 3 stacks, 2 statuses (C = 2.4), no damage mod, progenitor bonus counted out. Note the critical rate of the extra pellets (4 % expected).
- Expected:
  - innate pellets 88.4, extra pellets 102.4 (page)
  - 66.6 for pellet 2 and up (spec)
- Source: CO 4
- Result:

### IGT-58 Which base does CO use on the Zylok Incarnon radial?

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

- Settles: AC-61, AC-69
- Impact: factor 1.94 on two weapons
- Setup: Ballistica Incarnon (640), Hornet Strike (2.2), Galvanized Shot at 3 stacks, 2 statuses.
- Expected:
  - adding: 3,584
  - multiplying: 6,963.2 (family rule)
- Source: CO 8
- Result:

### IGT-60 Do Vondar's and Grimoire's alternate fires take the Galvanized bonus?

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

- Settles: AC-74
- Impact: up to factor 5
- Setup: One enemy only, one primary shot; repeat with a second enemy 5 m away.
- Expected:
  - 1 number (fragments ignore the struck enemy)
  - up to 5 equal numbers (all return)
- Source: RG 1
- Result:

### IGT-63 Does Tombfinger primary have a separate explosion?

- Settles: AC-09; OQ-617
- Impact: up to factor 11.8 on five kitgun grips
- Setup: Tombfinger primary per grip, quick shot and full charge; arsenal and damage numbers.
- Expected:
  - Brash: direct 38, explosion 30 (quick) and 412 (charged)
  - a single number of 38 (spec)
- Source: RG 5
- Result:

### IGT-64 Does Dread double its damage after consecutive hits?

- Settles: AC-08
- Impact: factor 2 (3 after 90 hits)
- Setup: Uncharged Dread shots at a high-health target, 3 s apart, then a pause of 6 s.
- Expected:
  - shot 1: X; shot 2 or 3: 2X; X again after the pause
  - always X (spec)
- Source: RG 2
- Result:

### IGT-65 How is Vondar's gauge filled, what is its falloff, and how often does its alt-fire hit a lone target?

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

- Settles: AC-87
- Impact: factor 8 on the status chance of two pistols
- Setup: Knell at 3 stacks without status mods; count the procs over 200 shots.
- Expected:
  - about 65 % (absolute)
  - about 8 % (relative; spec)
- Source: RG 8
- Result:

### IGT-68 Does Onos' held beam ramp to 2.5×, and does a 20 % start exist?

- Settles: AC-79; OQ-616
- Impact: factor 2.5 on the beam part
- Setup: Onos Incarnon beam: tick damage at the start and just before the charged shot, and the time between them.
- Expected:
  - ratio 2.5 (page, no 20 % start)
  - ratio 12.5 (both)
- Source: RG 14
- Result:

### IGT-69 Does Phenmor's form spool down?

- Settles: AC-76
- Impact: up to 55 % overstated DPS on one weapon
- Setup: Hold the trigger for 10 s and read the charge counter.
- Expected:
  - 133 rounds used (no spool-down; spec)
  - about 92 (linear to 60 %)
- Source: RG 3
- Result:

### IGT-70 Do crossbows get doubled fire-rate mods?

- Settles: AC-77; OQ-613
- Impact: 38 % more fire rate with Speed Trigger; five crossbows
- Setup: Attica with Speed Trigger rank 5; empty the 20-round magazine.
- Expected:
  - 19 intervals in 3.24 s at ×1 (spec)
  - 2.35 s at ×2 (pages)
- Source: RG 7
- Result:

### IGT-71 Do Riot-848's lodged rounds explode in the enemy on reload?

- Settles: AC-86
- Impact: 80 % of the listed damage of one weapon
- Setup: Fire 16 rounds into an enemy, then reload.
- Expected:
  - 16 explosions of 48
  - none
- Source: RG 12
- Result:

### IGT-72 Does the Bubonico battery recharge faster when emptied?

- Settles: AC-81
- Impact: 14 % sustained DPS on two weapons
- Setup: Time from the last shot of a full magazine to a full battery.
- Expected:
  - 3.1 s (page exception)
  - 4.5 s (spec)
- Source: RG 11
- Result:

### IGT-73 Does Kuva Nukor use half a round per tick?

- Settles: AC-160
- Impact: about 11 % sustained DPS on one weapon
- Setup: Magazine 77, hold until empty.
- Expected:
  - 7.7 s (cost 1; module)
  - 15.4 s (cost 0.5; page)
- Source: RG 9
- Result:

### IGT-74 Does Phage's multishot scale from 6 or 7 beams?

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

- Settles: AC-117
- Impact: up to factor 2 on six beam weapons with a blast
- Setup: Ignis on one target, close and at maximum range.
- Expected:
  - one number per tick
  - two numbers per tick
- Source: DP Q-7
- Result:

### IGT-77 At what share does a beam start its ramp?

- Settles: AC-78; OQ-013
- Impact: below 0.5 % of window DPS, up to 12.5 % in the first 0.6 s; 13 weapons
- Setup: Ignis Wraith and Embolist on a fresh unarmored target; first damage number against the plateau.
- Expected:
  - 0.20 (patch note)
  - Ignis Wraith 0.35, Embolist 0.45 (pages)
- Source: RG 4
- Result:

## Session 15: Conditional mods and perks

Needs: Flux Rifle, Sporothrix, Cestra, Dual Toxocyst, a rifle with Primary Acuity, a melee weapon with 25 % critical chance; unarmored level 30 target.

### IGT-78 Do Exploitation and Primary Acuity add, and at which health does the bonus start?

- Settles: AC-28
- Impact: factor 2.4 on weak-point hits with both mods
- Setup: Rifle with and without Primary Acuity against a target below its Mercy threshold, weak-point hits. Note the health share at which the bonus starts.
- Expected:
  - additive: weak-point bonus +6.50 (3.50 + 3.00)
  - multiplicative: 4.50 × 4.00 = ×18
- Source: WB 10
- Result:

### IGT-79 What does Cestra's Steadfast Grit ("x3 Critical Damage") do?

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

- Settles: AC-38
- Impact: 31 % more procs on one weapon
- Setup: Flux Rifle with rank 5 Flux Overdrive and one +90 % status mod. Read the arsenal while not firing, then count procs per tick over 60 s.
- Expected:
  - page: arsenal 81.6 %, mean about 122.7 % (if the swing is linear)
  - spec: mean 93.6 %
- Source: WB 1
- Result:

### IGT-81 Does Volatile Variant's status bonus sit on the explosion or on the barb?

- Settles: AC-39
- Impact: which half of the weapon gains 50 % status chance
- Setup: Sporothrix with and without the mod; compare the share of impacts and explosions that proc.
- Expected:
  - page: impact 53 %, explosion 79.5 %
  - spec: the reverse
- Source: WB 2
- Result:

### IGT-82 Does Neurotoxin's Toxin combine with modded elements?

- Settles: AC-34
- Impact: damage and status types of one weapon for 3 s after a headshot
- Setup: Dual Toxocyst with a Cold mod: headshot, then a body shot within 3 s.
- Expected:
  - combines: the Viral share grows
  - separate: a Toxin number or Toxin procs appear
- Source: WB 8
- Result:

### IGT-83 Is the Gladiator set 10 % × (M − 1) or 10 % × M?

- Settles: AC-169
- Impact: 5 % critical chance with one mod
- Setup: Weapon with 25 % critical chance, one Gladiator mod, combo 12×; arsenal or stat screen.
- Expected:
  - 52.5 % (25 % × 2.10; spec)
  - 55 % (25 % × 2.20; edited page)
- Source: WB 7
- Result:

## Open questions without a usable test

The audits name these as open but give no expected numbers, or say that no public source can answer them.

- OQ-714: what the stance field `StatusMultiplier` does (Blind Justice, Tranquil Cleave, Decisive Judgement); melee audit, section 6 item 13.
- Whether Tenet Detron's extra pellets get the progenitor bonus; why a given projectile multiplies CO; the CO behaviour of Hate's
  spectral blades; whether the stance CO ratios still hold after U35.5 (co-family audit, end of section 6).
- Whether Melee Careen's ×2.5 applies again to DoT ticks; whether Flashing Bleed's chance doubles below 2.5 attacks per second;
  whether Furis Stormburst's +0.4 multishot is base, relative or final; whether Shotgun Vendetta is additive with multishot mods; the
  Mercy threshold per enemy (weapon-bonuses audit, end of section 6).
