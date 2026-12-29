Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: the weapons of robotic companions

## 1. Scope and method

**How to use this file.** Section 2.1 and 2.2 have one record per weapon. Section 2.3 answers, rule by rule, what applies to a robotic weapon; 2.4 does the
same for the melee ones; 2.5 lists the companion mods and arcanes that change their damage, 2.6 the player buffs that reach them. 2.7 works out two weapons end
to end. Section 3 lists where the spec is wrong or silent, section 4 the tests.

**What I read.** The pages of the 25 weapons; `W:Robotic_Weapon`, `W:Sentinel`, `W:MOA_(Companion)`, `W:Hound_(Companion)`, `W:Companion`, `W:Set_Mods`,
`W:Galvanized_Mods`, `W:Condition_Overload_(Mechanic)` with its Testing page, `W:Riven_Mods` (companion parts), `W:Brysko/Abilities/Passive`, `W:Umbra_Forma`,
`W:Fire_Rate`, `W:Buffing_Fields`, the pages of the companion mods, auras and arcanes named in 2.5, and Update 45. In the 2,000 cached wiki pages I
searched every line that names a companion, sentinel, robotic weapon, MOA or hound together with a damage word (548 lines, cut to 330 to 600 characters) and read those about weapons,
buffs, kills, headshots and crits. The verifier repeated that search and found several lines it had missed; they are marked "(added by verifier)". Data: `Module:Weapons/data/companion` (pinned copy and revision 2839257 of 2026-12-29), `Module:Mods/data`,
`Module:Arcane/data`, `Module:Stances/data`, the cached Public Export file `ExportWeapons_en.json` (2026-12-28), and the community sheet "WF" (rows given by
the number the sheet shows).

**How the tables were built.** A script read the module and wrote the attack tables of 2.1 and 2.2 (25 records, 34 attacks: slot Robotic 21, Hound 4). The CO column and
the notes are by hand. A second script compared the module with the Public Export (section 5). All effects are python3 calculations without the
1/32 rounding of damage and without enemy armor.

**Kinds of evidence.** *Tested*: the wiki's attack table or a first-hand sheet verdict. *Stated*: a page says it. *Assumed* or *inference*: mine, or a page's "likely".
"No source" means that I looked and found nothing. "Decision" marks what I suggest the spec should do where no source answers.

**Abbreviations.** `W:` wiki page, `M:` wiki module, PE Public Export, WF the WFCD sheet, A base-damage bucket, C Condition Overload bucket, E element bucket,
F faction bucket, n number of statuses on the target, AS attack speed.

**Not covered.** Beast claws; damage of the companion's own abilities (precepts) and of a MOA's kicks (Hard Engage); how often a companion shoots or hits; the videos
that the hound pages cite. No in-game test was possible.

## 2. Records

### 2.1 Robotic weapons (slot Robotic), 21 records

#### 2.1.1 Artax

- **Data:** slot Robotic, class Rifle, trigger Held, magazine 100, reload 1.5 s, riven disposition 1.2. Source: module; `W:Artax` rev 2838890.
- **Page notes:** "Possesses the unique trait Chill Reactor, which grants it 20% Cold damage that is independent of other damage types ... does not combine with modded elements ... stacks additively with other elemental bonuses such as Cryo Rounds, granting 1 extra base damage to the weapon's initial 5" (§Characteristics). Module: only `DefaultUpgrades = GremlinColdMod`, without a value. See R3-RB-06. Sentinels and MOAs with it "will switch to another target once their current target reaches 10 Cold status stacks" (§Notes): the continuous-fire bound is far from the game on one target.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | COL 5 | 5 | 2 % | 1.5x | 35 % | 16.67 | ammo cost 0.5 | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.2 Burst Laser

- **Data:** slot Robotic, class Pistol, trigger Burst, magazine 15, reload 0.01 s, riven disposition 1.2. Source: module; `W:Burst_Laser` rev 2682842.
- **Page notes:** "Actual fire rate of this weapon is not affected by fire rate mods. Instead, these mods affect delay between bursts" (§Notes; register AC-159). Reload 0.01 s: "not affected by magazine capacity or reload speed mods". Synth Charge may be equipped (`W:Synth_Charge` L28).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | IMP 2, SLA 1, PUN 17 | 20 | 15 % | 2x | 10 % | 1.5 | burst 3, delay 0.4 s | multiplying 100 % | tested: CO page §Robotic; WF r471 |

#### 2.1.3 Burst Laser Prime

- **Data:** slot Robotic, class Pistol, trigger Burst, magazine 15, reload 0.01 s, riven disposition 1.2. Source: module; `W:Burst_Laser_Prime` rev 2838811.
- **Page notes:** "Multishot does NOT generate more projectiles, instead, every single original projectile has a chance to cause an aditional hit": same mean damage, no change to the spec. Fixed burst delay: `W:Weapons/Passives` (rev 2836434, line added 2026-12-19) states it for all three Burst Lasers, so it is no longer only an analogy (added by verifier; AC-159).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | IMP 2.5, SLA 1.25, PUN 21.25 | 25 | 20 % | 2.3x | 15 % | 1.5 | burst 5, delay 0.2 s | multiplying 100 % | tested: CO page §Robotic (25 → 25); WF r473 |

#### 2.1.4 Cryotra

- **Data:** slot Robotic, class Rifle, trigger Semi-Auto, magazine 3, reload 5 s, riven disposition 1.2. Source: module; `W:Cryotra` rev 2772361.
- **Page notes:** Field "with a 1.5m radius that last for 5 seconds". "does not seem to be affected by Firestorm".

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Direct Hit | Projectile | IMP 10 | 10 | 10 % | 1.75x | 10 % | 0.667 | forced Cold | multiplying 100 % | tested: CO page §Robotic (10 → 10); WF r474 |
| Cold Field | DoT | COL 20 | 20 | 10 % | 1.75x | 30 % | 1 | lasts 5 s; radius 1.5 m; falloff 0–1.5 m, reduction 0.7 | none | tested: CO page: "CO does not apply to the AoE" |

#### 2.1.5 Deconstructor

- **Data:** slot Robotic, class Glaive, trigger Auto, magazine 6, reload 3 s, riven disposition 1.2. Source: module; `W:Deconstructor` rev 2836726.
- **Page notes:** Only on Helios and Helios Prime. Three attacks in fixed order: "a normal magazine of 6 shots will use the damage types I > P > S > I > P > S" (§Notes). Crit chance 0 %: crit mods do nothing. No own combo counter. "consistently scores headshots". "Power Throw can be equipped despite not having any effect (no punchthrough or damage is added)" (§Bugs, added 2026-12-17). Does not benefit from buffing fields (`W:Buffing_Fields` L34, L227). Targeting Receptor throws at up to three different targets; "Additional targets will consume additional ammo": no gain on one target.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| First Attack | Projectile | IMP 130 | 130 | 0 % | 1x | 25 % | 1.33 | – | **adding** 100 % | tested (sheet verdict): WF r475 "Adds"; checklist "Likely Multiplicative", no tick (R3-RB-02) |
| Second Attack | Projectile | PUN 130 | 130 | 0 % | 1x | 25 % | 1.33 | – | **adding** 100 % | tested (sheet verdict): WF r475 "Adds"; checklist "Likely Multiplicative", no tick (R3-RB-02) |
| Third Attack | Projectile | SLA 130 | 130 | 0 % | 1x | 25 % | 1.33 | – | **adding** 100 % | tested (sheet verdict): WF r475 "Adds"; checklist "Likely Multiplicative", no tick (R3-RB-02) |

#### 2.1.6 Deconstructor Prime

- **Data:** slot Robotic, class Glaive, trigger Auto, magazine 6, reload 3 s, riven disposition 1.2. Source: module; `W:Deconstructor_Prime` rev 2836725.
- **Page notes:** As Deconstructor (its §Notes is transcluded). Only on Helios and Helios Prime.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| First Attack | Projectile | IMP 160 | 160 | 0 % | 1x | 25 % | 1.33 | – | **adding** 100 % | tested (sheet verdict): WF r476 "Adds"; checklist "Likely Multiplicative", no tick (R3-RB-02) |
| Second Attack | Projectile | PUN 160 | 160 | 0 % | 1x | 25 % | 1.33 | – | **adding** 100 % | tested (sheet verdict): WF r476 "Adds"; checklist "Likely Multiplicative", no tick (R3-RB-02) |
| Third Attack | Projectile | SLA 160 | 160 | 0 % | 1x | 25 % | 1.33 | – | **adding** 100 % | tested (sheet verdict): WF r476 "Adds"; checklist "Likely Multiplicative", no tick (R3-RB-02) |

#### 2.1.7 Deth Machine Rifle

- **Data:** slot Robotic, class Rifle, trigger Auto-Spool, magazine 100, reload 2 s, riven disposition 1.2. Source: module; `W:Deth_Machine_Rifle` rev 2677614.
- **Page notes:** "requires a short spool-up time before reaching its full firing speed"; no page and no module field gives the numbers.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | IMP 1.5, SLA 12.75, PUN 0.75 | 15 | 5 % | 2x | 1 % | 8.33 | – | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.8 Deth Machine Rifle Prime

- **Data:** slot Robotic, class Rifle, trigger Auto-Spool, magazine 100, reload 2 s, riven disposition 1.2. Source: module; `W:Deth_Machine_Rifle_Prime` rev 2642321.
- **Page notes:** Trigger Auto-Spool without a `Spool` field, as the normal version.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | IMP 2, SLA 17, PUN 1 | 20 | 10 % | 2x | 4 % | 10 | – | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.9 Helstrum

- **Data:** slot Robotic, class Rifle, trigger Burst, magazine 80, reload 2 s, riven disposition 1.2. Source: module; `W:Helstrum` rev 2706754.
- **Page notes:** "The delay in seconds between the first shot of each burst = 4 / (modified firing rate) ... The default rate is one burst every 4.4 seconds" (§Notes); the spec computes 4.3 s. The page derives 4.4 from the displayed rate ("4/(0.91 x (1 + 0.6))"), it is not a measurement (R3-RB-05). "Initial hit and explosion apply status separately."

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | IMP 4.95, PUN 4.05 | 9 | 5 % | 1.5x | 30 % | 0.25 | burst 4, delay 0.1 s | multiplying 100 % | tested: CO page §Robotic (9 → 9); WF r477 (23 % = 9/39 of the whole shot) |
| Explosion | AoE | IMP 6, HEA 24 | 30 | 5 % | 1.5x | 30 % | 0.25 | radius 3 m | none | stated: CO page §Mechanics: projectile explosion |

#### 2.1.10 Laser Rifle

- **Data:** slot Robotic, class Rifle, trigger Auto, magazine 20, reload 1 s, riven disposition 1.2. Source: module; `W:Laser_Rifle` rev 2677618.
- **Page notes:** §Notes "Magazine Warp only increases magazine by 2 rounds" is from the time of the 5-round magazine.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | IMP 4.5, SLA 4.5, PUN 36 | 45 | 17 % | 1.75x | 7.5 % | 5 | – | multiplying 100 % | tested: CO page §Robotic (45 → 45); WF r479 |

#### 2.1.11 Multron

- **Data:** slot Robotic, class Rifle, trigger Burst, magazine 3, reload 3 s, riven disposition 1.2. Source: module; `W:Multron` rev 2677624.
- **Page notes:** Explodes 1.5 s after embedding (module `ExplosionDelay`). Update 38: "Fixed Multron not using additional magazine capacity from mods to shoot more bursts between reloading."

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Projectile Impact | Projectile | PUN 10 | 10 | 15 % | 2x | 22 % | 2.5 | burst 3, delay 0.4 s | multiplying 100 % | tested: CO page §Robotic (10 → 10); WF r481 (9 % = 10/110) |
| Radial Attack | AoE | BLA 100 | 100 | 15 % | 2x | 22 % | 2.5 | explodes after 1.5 s; radius 3.5 m; falloff 0–3.5 m, reduction 0.5 | none | stated: CO page §Mechanics: projectile explosion |

#### 2.1.12 Prime Laser Rifle

- **Data:** slot Robotic, class Rifle, trigger Auto, magazine 20, reload 1 s, riven disposition 1.2. Source: module; `W:Prime_Laser_Rifle` rev 2677619.
- **Page notes:** The patch text of Update 37 has fire rate 3, magazine 15, reload 1.2; module and Public Export agree on 5, 20 and 1 today.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | IMP 5.5, SLA 11, PUN 38.5 | 55 | 20 % | 2x | 10 % | 5 | – | multiplying 100 % | tested: CO page §Robotic (55 → 55); WF r480 |

#### 2.1.13 Prisma Burst Laser

- **Data:** slot Robotic, class Pistol, trigger Burst, magazine 15, reload 0.01 s, riven disposition 1.2. Source: module; `W:Prisma_Burst_Laser` rev 2677620.
- **Page notes:** "Its reload time of 0.0 seconds means that the Prisma Burst Laser takes no breaks from firing" (§Notes). Fixed burst delay: stated for all three Burst Lasers in `W:Weapons/Passives` (added by verifier; AC-159).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | IMP 2.2, SLA 1.1, PUN 18.7 | 22 | 18 % | 2.15x | 10 % | 1.5 | burst 4, delay 0.3 s | multiplying 100 % | tested: CO page §Robotic; WF r472 |

#### 2.1.14 Stinger

- **Data:** slot Robotic, class Rifle, trigger Semi-Auto, magazine 4, reload 1.2 s, riven disposition 1.2. Source: module; `W:Stinger` rev 2697627.
- **Page notes:** Embedded dart: "dealing 3 ticks of 15 Toxin damage over 2 seconds (the first tick happens immediately on hit)"; ticks have the weapon's crit, status and modded elements and "do not have a guaranteed Toxin proc" (§Notes). This is what 06 E-6.25 computes.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | TOX 15 | 15 | 2.5 % | 1.5x | 20 % | 3.33 | forced Toxin | adding 100 % | tested: CO page §Robotic (15 → 15); WF r482 (25 % = 15/60) |
| Toxin Embed | DoT | TOX 15 | 15 | 2.5 % | 1.5x | 20 % | 1 | lasts 3 s | none | tested: CO page: "Does not apply to embedded DoT"; WF r482 "Does not apply to tick damage despite being embedded" |

#### 2.1.15 Sweeper

- **Data:** slot Robotic, class Shotgun, trigger Auto, magazine 10, reload 2.3 s, riven disposition 1.2. Source: module; `W:Sweeper` rev 2677613.
- **Page notes:** Falloff in the module: 200 to 300 m, `Reduction` 0.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | IMP 29.75, SLA 3.5, PUN 1.75 | 35 | 10 % | 1.75x | 4.5 % | 1 | 6 pellets; falloff 200–300 m, reduction 0 | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.16 Sweeper Prime

- **Data:** slot Robotic, class Shotgun, trigger Auto, magazine 20, reload 2 s, riven disposition 1.2. Source: module; `W:Sweeper_Prime` rev 2677621.
- **Page notes:** Falloff in the module: 20 to 30 m, `Reduction` 0. It was 200 to 300 m until 2026-12-29 (rev 2839257: "Sweeper Prime's damage falls off from 20 to 30 m"); the pinned copy of the project has the old value.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | IMP 38.25, SLA 4.5, PUN 2.25 | 45 | 10 % | 2.25x | 5 % | 1 | 6 pellets; falloff 20–30 m, reduction 0 | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.17 Tazicor

- **Data:** slot Robotic, class Rifle, trigger Held, magazine 40, reload 2 s, riven disposition 1.2. Source: module; `W:Tazicor` rev 2718068.
- **Page notes:** "Beam can chain up to 3 nearby enemies within 5 meters of each other, with each chain doing 50% of the previous chain's damage": other targets only.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | ELE 5 | 5 | 5 % | 1.5x | 25 % | 12 | ammo cost 0.5 | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.18 Verglas

- **Data:** slot Robotic, class Rifle, trigger Held, magazine 80, reload 2.2 s, riven disposition 1.2. Source: module; `W:Verglas` rev 2783325.
- **Page notes:** "Verglas is a sentinel version of this weapon with identical stats" (`W:Glaxion` L55).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | COL 26 | 26 | 8 % | 2x | 34 % | 12 | – | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.19 Verglas Prime

- **Data:** slot Robotic, class Rifle, trigger Held, magazine 80, reload 1.6 s, riven disposition 1.2. Source: module; `W:Verglas_Prime` rev 2822584.
- **Page notes:** –

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Hit-Scan | COL 32 | 32 | 14 % | 2.2x | 36 % | 12 | – | adding 100 % | assumed: checklist "Likely Additive", no tick; WF r4 "Most Hit-Scan Weapons ... Adds" |

#### 2.1.20 Vulcax

- **Data:** slot Robotic, class Rifle, trigger Charge, magazine 1, reload 3 s, riven disposition 1.2. Source: module; `W:Vulcax` rev 2677935.
- **Page notes:** Charge time 1.0 s only in `W:Fire_Rate` (already in 06 §4.2). Innate punch through 2 m.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Impact | Hit-Scan | HEA 500 | 500 | 20 % | 2.5x | 10 % | 1 | punch through 2 m | adding 100 % | tested: CO page §Robotic (500 + 100 → 1000 together); WF r484: factor 100 %, whole shot 167 % |
| Radial Attack | AoE | BLA 100 | 100 | 20 % | 2.5x | 20 % | 1 | radius 5 m; falloff 0–5 m, reduction 0.5 | adding 500 % of its own 100 (= the parent's 500), direct target only | inferred, and the same pattern as 7 other hitscan explosions of the sheet: R3-RB-07 |

#### 2.1.21 Vulklok

- **Data:** slot Robotic, class Sniper Rifle, trigger Auto, magazine 10, reload 2 s, riven disposition 1.2. Source: module; `W:Vulklok` rev 2823009.
- **Page notes:** Sniper Rifle class: takes rifle and sniper mods. The module gives it no `SniperComboMin`, so 06 E-6.16 gives no sniper combo. "Charged Chamber and Primed Chamber have no effect" (§Bugs).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | Projectile | ELE 175 | 175 | 35 % | 2.5x | 25 % | 0.15 | punch through 1.5 m | multiplying 100 % | tested: CO page §Robotic (175 → 175); WF r485 |

### 2.2 Hound weapons (slot Hound), 4 records

#### 2.2.1 Akaten

- **Data:** slot Hound, class Melee, trigger – (melee), riven disposition 1.2. Source: module; `W:Akaten` rev 2834294.
- **Page notes:** "only uses standard melee attacks ... nor does it have its own combo counter" (§Notes). "Attack speed mods have no effect." (§Notes) The module gives all three Sister hounds `Magazine = 6` without a reload; the Public Export has neither, so the engine must ignore the field (added by verifier). Range: this page (2026-12-18) says "Range mods like Reach have no effect", Batoten, Lacerten and `W:Hound_(Companion)` say they do increase it. No effect on single-target damage at distance 0.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | melee | PUN 150, SLA 150 | 300 | 10 % | 3x | 15 % | 1 | – | adding 100 % | tested (sheet verdict): WF r478 "Hound Melees"; checklist "Likely Additive", no tick |

#### 2.2.2 Batoten

- **Data:** slot Hound, class Melee, trigger – (melee), riven disposition 1.2. Source: module; `W:Batoten` rev 2797895.
- **Page notes:** As Akaten: no own combo counter, "Attack speed mods have no effect" (§Notes).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | melee | IMP 150, PUN 150 | 300 | 10 % | 3x | 15 % | 1 | – | adding 100 % | tested (sheet verdict): WF r478 "Hound Melees"; checklist "Likely Additive", no tick |

#### 2.2.3 Lacerten

- **Data:** slot Hound, class Melee, trigger – (melee), riven disposition 1.2. Source: module; `W:Lacerten` rev 2797894.
- **Page notes:** As Akaten: no own combo counter, "Attack speed mods have no effect" (§Notes).

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | melee | IMP 150, SLA 150 | 300 | 10 % | 3x | 15 % | 1 | – | adding 100 % | tested (sheet verdict): WF r478 "Hound Melees"; checklist "Likely Additive", no tick |

#### 2.2.4 Stena-Zix

- **Data:** slot Hound, class Melee, trigger – (melee), riven disposition none. Source: module; module only.
- **Page notes:** Belongs to Laika, Brysko's own hound. `W:Stena-Zix` redirects to `W:Laika`, that to `W:Brysko/Abilities/Passive` (rev 2837666), section "Upgrade". "Brysko can equip a Companion and Laika simultaneously, due to Laika occupying her own loadout slot". "Stena-Zix, like other Hound weapons, uses Melee mods", but "cannot generate an associated Riven Mod" (also `W:Update_45:_Tau` L755). Laika cannot take Duplex Bond or Diversified Denial. Not in the Public Export file of 2026-12-28; the module is the only source of the numbers. Tag `NO_HEAVY_ATTACK`.

| Attack | Kind | Damage | Total | Crit chance | Crit mult. | Status | Fire rate | Other | CO type bonus | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| Normal Attack | melee | IMP 75, SLA 225, PUN 75 | 375 | 30 % | 3x | 25 % | 1 | – | adding 100 % | assumed: newer than WF r478 and not on the checklist; by analogy with the other three |

### Verification of 2.1 and 2.2

  - Verification: confirmed (2026-12-29): my own parser of the module gives the same 25 records and 34 attacks; name, kind, damage per type, total, crit, status, fire rate, class, trigger, magazine, reload and disposition compared: 0 differences. "Other" column read by hand: right.
  - Verification: confirmed (2026-12-29): CO column against the CO page table and checklist and against WF r4, r471 to r482, r484, r485: 0 differences. "Tested" stands only on ticked or tabled rows and on first-hand sheet verdicts; the sheet gives no readings for these weapons.
  - Verification: confirmed (2026-12-29): the 38 pages cited with a revision id are at that revision in the live wiki today. All quotes found in the pages, except the changes listed in "Verification".

### 2.3 Rules for every robotic weapon

"Holds" means that the rule of the player's weapons applies unchanged.

| Rule | Answer | Kind | Source | What the spec should do |
|---|---|---|---|---|
| Mods of the weapon's class | Holds. "All Robotic weapons are assigned a weapon type (i.e., Rifle, Sniper Rifle, Shotgun, Pistol or Melee), and can use weapon mods for that type"; "Most mods work as normal, including mods that affect Fire Rate, base damage, Multishot, Critical Hits, Elemental Damage, Magazine Size, Reload Speed and Status Chance" | stated | `W:Sentinel` §Robotic Weapons (rev 2834824), same text `W:MOA_(Companion)` | keep 09 E-9.4 |
| Mods excluded from Robotic weapons | Module tag `SENTINEL_WEAPON`: 45 mods. 32 of them also carry `HOUND_WEAPON` (list below); 13 carry only `SENTINEL_WEAPON`: eight more Amalgam mods and five thrown-melee mods (list below) | stated | `M:Mods/data` `IncompatibilityTags` (rev 2839015) | 09 E-9.5 does this |
| Mods excluded from Hound weapons | `HOUND_WEAPON`: 34 mods, the 32 shared ones plus Sacrificial Steel and Sacrificial Pressure | stated | idem | 09 E-9.5 does this |
| Excluded, but without a tag | The 7 Tennokai mods (Update 36: "Fixed being able to equip Tennokai Mods onto Sentinel weapons such as Akaten") and Focused Defense (Update 30.5 list) | stated | `W:Akaten`, `W:Deconstructor` §Patch History | R3-RB-09 |
| Same mod on the player's weapon and the robotic weapon | Allowed: "A weapon mod can be used in both a player's active weapon and their sentinel's active weapon" | stated | `W:Sentinel` | 09 D5 agrees |
| Exilus, stance, arcane slots | None: "Robotic weapons do not possess an Exilus slot and cannot equip Arcane Enhancements"; 8 general slots. A stance slot is named nowhere; the hound and Deconstructor pages say they use "standard melee attacks" only | stated; stance: inference | `W:Sentinel`; `W:Mod` L159 | 09 E-9.2 agrees |
| Set mods | A ranged robotic weapon can hold them and they count once with a copy on the player's weapon. Hound weapons cannot. Deconstructor: "cannot equip any Set Mods" on its page, but the Sacrificial pair is allowed by the module and by `W:Umbra_Forma`, whose sentence is the newest of the three (R3-RB-09) | stated, in conflict | `W:Set_Mods` L230-232; `W:Umbra_Forma` L70 (rev 2836439) | R3-RB-09, R3-RB-10 |
| Does a set bonus raise the robotic weapon's own damage? | "Set mods equipped on Sentinel or MOA's Robotic Weapons will apply set effects" and "will confer the set bonus effects to the player". A page that keeps the two apart: Proton Jet on a sentinel rifle "will grant the Proton Set bonus to the player", while the mod's own crit and status bonus goes to the sentinel rifle (added by verifier) | stated for the player; for the weapon itself no source | `W:Set_Mods` L230, `W:Sentinel`, `W:Proton_Jet` L28-29 (rev 2757623) | Decision: only the player's weapons (test R3-T7) |
| Rivens | Robotic and hound weapons have them, disposition 1.2, "base values of their associated weapon class". Not Stena-Zix | stated | `W:Riven_Mods` L921; `W:Update_45:_Tau` L755 | R3-RB-09 for Stena-Zix |
| Warframe ability buffs | Differs per buff: table 2.6 | – | – | R3-RB-03 |
| Summoner's Wrath | Applies, +0.75 at max rank, in the faction bucket: "stacks additively with other faction multiplier bonuses like Roar and Bane melee mods in the case of non-beast companions with melee weapons"; "applies a second time to Damage over Time". Coaction Drift: ×1.3225 | stated | `W:Summoner's_Wrath` §Notes (rev 2831455) | R3-RB-11 |
| Class auras: Rifle Amp, Dead Eye, Shotgun Amp, Pistol Amp, Steel Charge | No source for companions. A parallel: Umbra when AI-controlled is not affected by "Stand United or Steel Charge", "but squad-wide or enemy/companion auras like Corrosive Projection or Summoner's Wrath will work" | no source | `W:Excalibur/Umbra` L153 | Decision: off, with a switch (test R3-T5) |
| Auras and abilities that weaken the enemy | They change the target, so they count for every attacker | inference | – | Decision: apply |
| Warframe arcanes, shards, focus passives with weapon bonuses | Several arcanes can be **triggered** by a companion ("Can be triggered by critical hits from almost any source, including ... sentinel attacks"). That the bonus reaches the robotic weapon is said nowhere, except for the arcanes of 2.5. Two lines speak against it (added by verifier): Hotfix 31.6.4 "Fixed the Cascadia Empowered Arcane buffs applying to Companion or Sentinel weapons", and Arcane Avenger "does not contribute" to the companion's crit chance for Tenacious Bond | against it: stated for two arcanes; the rest inference | `W:Arcane_Acceleration` L41, `W:Arcane_Velocity` L40, `W:Arcane_Fury` L40, `W:Arcane_Tempo` L38; `W:Cascadia_Empowered` L70; `W:Tenacious_Bond` §Notes | Decision: do not apply |
| Faction mods (Bane, Expel, Cleanse, Smite) | Hold: sentinel weapons are "moddable with Heat damage and faction damage mods" | stated | `W:Damage/Heat_Damage` L89; `W:Summoner's_Wrath` | none |
| Condition Overload mods | Equippable (no tag). Mode per attack: 2.1 and 2.2. Statuses from any source count | stated; mode per attack | `W:Condition_Overload` §Notes; CO page §Robotic; WF r471 to r485 | R3-RB-02 |
| On-kill stacks of Galvanized mods | The companion's own kills give none: "the player has to build stacks for the mods on the companion's behalf ... the player will need to use a rifle equipped with the same mod and achieve a kill for the companion to receive a stack" | stated | `W:Galvanized_Mods` L42 (rev 2745813) | 04 L1214 has the rule; the default mode ignores it: R3-RB-04 |
| Other on-kill mods (Berserker Fury ...) | No source | no source | – | Decision: as the Galvanized mods |
| Whose kill counts for the **player's** effects | "Companion kills count as user kills" (Combat Discipline); included for Molt Augmented; companions with melee weapons, "Deconstructor or any of the Hound weapons", trigger the melee-kill condition of Primary and Secondary Dexterity; not for Primary Blight and Guardian Armor | stated | `W:Combat_Discipline` L35, `W:Molt_Augmented` L43, `W:Primary_Dexterity` L32, `W:Primary_Blight` L32, `W:Guardian_Armor` L28 | relevant only for triggers; no rule needed |
| Headshots | They happen: "Fixed the Dual Toxocyst getting 'excited' from Sentinel headshots"; Arcane Precision counts "companion attacks ... that can hit weak points"; Deconstructor "consistently scores headshots". That the multiplier is the usual one is said nowhere | stated that they happen; multiplier: inference | `W:Dual_Toxocyst` §Patch History, `W:Arcane_Precision` L45, `W:Deconstructor` | keep the normal head multiplier |
| "When aiming" and "on headshot" mods (Argon Scope, Galvanized Scope, Bladed Rounds ...) | No source for aiming. The one conditional mod with a source, Proton Jet ("During a Wall Latch"), does work on a sentinel rifle that carries it, and only the player can latch (added by verifier) | no source; the parallel is stated | `W:Proton_Jet` L28-29 | R3-RB-08 |
| First shot in the magazine | No effect: "Charged Chamber does not work with Sentinel weapons (you can fit it but there is no bonus damage)"; Primed Chamber is stated only for the Vulklok, which is the only robotic weapon that can hold it | stated | `W:Charged_Chamber` L27, `W:Primed_Chamber` §Bugs | 06 E-6.13 agrees |
| Last shot in the magazine | Synth Charge fits the three Burst Lasers "and will apply its set bonus effects"; its +200 % on the last shot is neither confirmed nor denied | no source for the damage | `W:Synth_Charge` L28 | Decision: apply |
| Ammunition | Unlimited reserve; Ammo Maximum mods do nothing. Magazine and reload count, and their mods work | stated | `W:Sentinel` | 06 §11.4 agrees |
| Ammo efficiency from the player | No source | no source | – | Decision: do not apply |
| Buffing fields (Electric Shield ...) | Companions that use projectiles benefit when "standing inside or close to a buffing field"; Deconstructor throws do not | stated | `W:Buffing_Fields` L34, L38-39, L227 | table 2.6 |
| Sniper combo (Vulklok) | The module has no `SniperComboMin` for it and its page names no combo | inference | `M:Weapons/data/companion` | 06 E-6.16 already gives ×1 |

**The 32 mods with both tags:** Amalgam Organ Shatter, Blood Rush, Body Count, Carnis Mandible, Corrupt Charge, Dispatch Overdrive, Drifting Contact, Enduring
Strike, Energy Channel, Finishing Touch, Flawed Parry, Focus Energy, Gladiator Might, Gladiator Rush, Gladiator Vice, Guardian Derision, Jugulus Barbs, Killing
Blow, Life Strike, Maiming Strike, Motus Impact, Parry, Proton Snap, Quickening, Reflex Coil, Relentless Combination, Saxum Thorax, Seismic Wave, Strain
Infection, Tek Gravity, True Punishment, Weeping Wounds. They are the Update 30.5 list, plus Flawed Parry, minus Focused Defense.
  - Verification: confirmed (2026-12-29): counts 45, 34, 32, 13 and both lists rebuilt from the module, no name differs. The seven Tennokai mods carry `NO_HEAVY_ATTACK`, no robotic tag.

**The 13 mods with `SENTINEL_WEAPON` only:** Amalgam Argonak Metal Auger, Amalgam Barrel Diffusion, Amalgam Daikyu Target Acquired, Amalgam Furax Body Count,
Amalgam Javlok Magazine Warp, Amalgam Ripkas True Steel, Amalgam Serration, Amalgam Shotgun Barrage, Combo Fury, Combo Killer, Mark of the Beast, Volatile Quick
Return, Volatile Rebound.

  - Verification of table 2.3: corrected (2026-12-29): each row's source opened. Changed: set conflict (dates of the sentences), set bonus, player arcanes, aiming (rows marked above). "No source" for the class auras, other on-kill mods, ammo efficiency and the Synth Charge shot: my own search of the cached pages found none either.

### 2.4 Melee robotic weapons: how they attack

| Question | Deconstructor, Deconstructor Prime | Akaten, Batoten, Lacerten, Stena-Zix |
|---|---|---|
| Which attacks | Three thrown projectiles in fixed order, one damage type each (I, P, S) | "only uses standard melee attacks"; the module has one attack. The history of `W:Akaten` (rev 2797896) speaks of a "single swipe" and a "double swipe", so the module's single hit may be a simplification |
| Damage multiplier | 100 % of the module value; no page names a multiplier. No stance multipliers, because there is no stance and the attacks are not the glaive swings (inference) | 100 % (inference, same reason) |
| Speed | Fire rate 1.3333 (PE; module 1.33), magazine 6, reload 3 s: a gun's cycle. 6 / (6/1.3333 + 3) = 0.8 throws per second | Module and PE: 1 per second. No page gives a measured rate. The module's `Magazine = 6` has no reload and no counterpart in PE: ignore it (added by verifier) |
| Attack speed bonuses | No page of the weapon says anything. `W:Sentinel`: mods "that affect Fire Rate" work "as normal", with the Deconstructor in the same list of weapons. Inference: AS scales the fire rate, not the reload | "Attack speed mods have no effect" (all three pages and `W:Hound_(Companion)` L75) |
| Heavy wind-up speed | No heavy attacks | `W:Akaten` until 2026-08-11 (rev 2705900) said that wind-up speed raised the attack speed; rev 2797896 removed it as "misinformation". Do not use |
| Combo counter | None of its own (page). Whether hits read or feed the player's counter: no source, except that no equippable mod reads it | None of its own (pages) |
| Heavy, slam, slide, finisher, block | None: "since Companions do not have these features" (Update 30.5 note) | None |
| Mods that do nothing although they fit | Crit mods (0 % crit chance, 1x), Power Throw (bug), heavy efficiency and wind-up parts, Covert Lethality, Galvanized Reflex, "x2 for Heavy Attacks" parts | Fury, Primed Fury, Berserker Fury, the speed part of Spoiled Strike and Magnetic Rush; heavy, finisher and initial-combo parts |
| Critical chance mods | No effect | True Steel, Galvanized Steel (+1.10; stacks as in 2.3) work as ordinary mods |
| Damage buckets | Class Glaive with `ShotType` Projectile falls under rule M2 of 04 §3.4 (two buckets). No source says that for a robotic weapon: R3-RB-13 (added by verifier) | one bucket |
| Projectile rules | CO adds (WF r475, r476). Rebound and Quick Return change bounces: other targets only | CO adds (WF r478) |

  - Verification: confirmed (2026-12-29): the five weapon pages, Update 30.5, 36 and 37, the history of `W:Akaten` (revisions 2705900 and 2797896) and the stance module read. The rows marked "inference" have no source, as stated. One row added.

### 2.5 Companion mods, auras and arcanes that change the damage of a robotic weapon

"In spec" says where 00 to 10 or the register have it today.

| Source | Effect on the robotic weapon | Bucket | Condition | Fits | In spec | Source |
|---|---|---|---|---|---|---|
| Summoner's Wrath (aura) | +0.75 | F, twice on DoT | – | all; Laika named | 04 §5.13, UNVERIFIED | `W:Summoner's_Wrath` |
| Full Moon (Titania's Tribute) | ×1.75; "currently only 50%" by the page's bug note | own factor: with Summoner's Wrath "they stack multiplicatively" | aura of Titania | all | no | `W:Tribute` L27, L44-45 (rev 2821454) |
| Arcane Rapport | +3.00 | A: "additive to base damage bonuses from mods like Serration" | 5 s after ability Blast damage; not on clones | all | AC-26, without the bucket | `W:Arcane_Rapport` (rev 2838897) |
| Theorem Infection (arcane) | +0.24 per second in the zone, 15 stacks, +3.60 | E of the zone's element (Heat, Cold, Electricity, Toxin): "stacks additively with elemental bonuses modded onto Companion weapons"; two zones can combine. Whether it combines with modded elements is not said here; by its twin Theorem Demulcent it does (inference, added by verifier) | Residual zone of a kitgun or zaw arcane; 20 s | all, Laika named in `W:Brysko/Abilities/Passive`; clones in conflict | no (only its twin Theorem Demulcent) | `W:Theorem_Infection` (rev 2721086) |
| Fired Up (sentinel mod) | +0.05 per hit, 20 stacks, +1.00 | E Heat, combines; also counts DoT ticks as hits | resets after 5 s without a hit | sentinels only | AC-32 | `W:Fired_Up` (rev 2813480) |
| Momentous Bond | +1.20 of one of 10 random elements, 30 s; several at once | E, "do not combine with existing elements" | Eximus kill by player or companion | all | no | `W:Momentous_Bond` (rev 2696379) |
| Astral Bond | +0.60 "damage" and +0.30 Void, 10 s | Void: E (inference); the +0.60: bucket not stated | damage dealt with an Amp or Void Sling | all | no | `W:Astral_Bond` (rev 2821082) |
| Seismic Bond | shockwave of 0.30 of the melee damage, 4 m, Impact, 0 % status; "unaffected by damage conversion and elemental damage bonuses"; not through overguard | extra hit | channeled ability active; melee weapons only | Deconstructor, hounds | no | `W:Seismic_Bond` (rev 2814627). Whether the struck enemy itself takes it: not stated |
| Vicious Bond | −0.15 armor per melee hit | target side | melee weapons only | Deconstructor, hounds | AC-135 | `W:Vicious_Bond` (rev 2696072) |
| Tandem Bond | multiplies melee damage | – | – | beasts only (`Type` Beast) | 07 for the player's combo | `W:Tandem_Bond` |
| Duplex Bond | up to 3 clones for 30 s, which attack with the same weapon; "benefit from companion bonuses such as Summoner's Wrath", not from the other Bond mods or Fired Up | number of attackers | 100 energy spent per clone | all except Laika and Venari | no | `W:Duplex_Bond` (rev 2832144) |
| Diversified Denial (hound precept; added by verifier) | hides the hound and sends 3 specters for 30 s, "each dealing a percentage of the Hound's damage": 85 % at max rank, 15 s cooldown; with Shattering Impact "each specter's attack reduces enemy armor", so they use the weapon's mods | number of attackers: 3 × 0.85 = 2.55 hounds while up (inference) | not under Summoner's Wrath or Theorem Infection, which name it under "not affected" | hounds with it, not Laika | no | `W:Diversified_Denial` (rev 2696134); `W:Summoner's_Wrath` |
| Proton Jet (rifle set mod; added by verifier) | +1.20 crit chance, +1.20 status chance if it sits on the sentinel rifle itself | CC and SC, additive with mods | the player's wall latch | rifle-class robotic weapons | 04 §5.3 for the player's rifle | `W:Proton_Jet` (rev 2757623) |
| Manifold Bond, Contagious Bond | status effects from precepts at "1 damage per damage tick"; spread to other enemies | status count n only | – | – | no | `W:Manifold_Bond` L39, `W:Contagious_Bond` |
| Tenacious Bond, Reinforced Bond | nothing for the robotic weapon; they raise the **player's** weapons | – | robotic crit chance ≥ 50 % for Tenacious Bond | all | 04 §5.11 | `W:Tenacious_Bond` L30 |
| Hunter set bonus | +0.25 per piece vs enemies with a Slash status; works again since Update 39.1 | A: "additive with other sources of base damage" | pieces a user of a robotic weapon can have: Hunter Adrenaline (warframe), Hunter Munitions, Hunter Track (primary or robotic weapon) = 3, +0.75. The other three are beast mods; Brysko can bring a beast companion next to Laika, so 6 pieces (+1.50) look possible for Stena-Zix (inference, added by verifier) | all (the page says "Companions"; robotic weapons by inference) | 04 §5.11, marked "out of scope", which is wrong for robotic weapons | `W:Hunter_Set` L2, L18; `W:Set_Mods` §Patch History |

  - Verification: corrected (2026-12-29): the pages read (of Manifold, Contagious and Reinforced Bond only the lines on this subject) and the module descriptions compared; every value and bucket quote is right. Changed: Astral Bond's trigger and what is inferred about its Void damage, Theorem Infection's combining, Laika; two rows added. I went through every mod of the module whose type or text names a companion: posture, claw and beast mods do not fit these weapons, and the other precepts are abilities.

### 2.6 Player buffs: which reach a robotic weapon

| Buff | Reaches it? | Source |
|---|---|---|
| Roar | yes | `W:Roar` L22 "applied to Rhino, allied Warframes, Companions ..." (rev 2834850) |
| Eclipse | **no**; yes with the augment Total Eclipse | `W:Eclipse` L24 "Companions ... do not normally gain Eclipse's damage bonus"; `W:Total_Eclipse` L29 |
| Covenant (absolute crit chance) | yes | `W:Covenant` L21 "Protection and Retaliation buffs affect both players and their Companions" |
| Vector-Overdrive Pad (Vauban), ×1.25; the spec has it as "Overdriver" (04 §3.1, G_F) | yes | `W:Minelayer` L45-46 "stacks multiplicatively with other damage buffs", "also affects your and allies' Companion" |
| Parasitic Link (+0.25 weapon damage) | MOA and hound yes, sentinel no (linked target) | `W:Parasitic_Link` L14 "(excluding Sentinels)", L16 |
| Warcry (attack speed) | yes, but hound weapons ignore attack speed | `W:Warcry` L21 |
| Haste, Shock, Vitality Mote | yes, if the companion plucks it | `W:Reservoirs` L42 |
| Nourish (Viral) | yes | `W:Duplex_Bond` "buffed by external sources (e.g. Nourish)"; `W:Nourish` "all allies" |
| Anabolic Pollination (Pharaoh Predasite of the player or a squadmate), Toxin +1.00 at max rank, 15 s, does not combine (added by verifier; not in the spec) | yes | `W:Anabolic_Pollination` L39 "affects all players' weapons ... all players' companions, summons" (rev 2823858) |
| Fireball Frenzy (Heat); Shock Trooper, Freeze Force, Venom Dose, Smite Infusion by analogy | yes | `W:Theorem_Infection` "elemental buffs that can be applied to allied units, such as Fireball Frenzy"; the other four only "nearby allies" |
| Electric Shield, Conductive Sphere | projectile weapons yes, with position; Deconstructor no; hitscan companions not named | `W:Buffing_Fields` L34, L38 |
| Prismatic Gem (status) | **no** | `W:Prismatic_Gem` L25 "Companions and allied NPCs do not benefit from status bonuses" |
| Harmony's status duration | **no** | `W:Harmony` L15 "Does not affect Companions" |
| Mecha Empowered (aura) | **no** | `W:Mecha_Empowered` L31 "Companion damage is unaffected" |
| Growing Power (aura) | triggered by it; raises Ability Strength only | `W:Growing_Power` L33 |
| Vex Armor, Elemental Ward, Speed, Cat's Eye | "allies"; companions not named | the ability pages: no source |
| Every buff the spec marks "self only" (Xata's Whisper, Toxic Lash, Grave Spirit, frame passives ...) | no (inference from "self only"); no page names companions | 04 §5.6 |

  - Verification: corrected (2026-12-29): all quotes opened and right. Changed: the pad's name in the spec; Anabolic Pollination added. `W:Buff_&_Debuff/Buffs/Offense` L186 supports the row of the elemental buffs in general: "Some elemental damage bonuses can be applied to Companions". The four augments "by analogy" stay an inference.

### 2.7 Two weapons worked out

Mean damage of one hit on an unarmored body part. A = base bucket, E = element factor, F = faction, crit = 1 + CC·(CDM − 1).

**Prime Laser Rifle** (55 damage, 20 %, 2x, fire rate 5, magazine 20, reload 1 s) with Serration +1.65, Galvanized Chamber +0.80, Galvanized Aptitude, Point Strike
+1.50, Vital Sense +1.20, Hellfire +0.90, Primed Bane of Grineer 1.55, against a Grineer with 3 statuses.

| Step | Value |
|---|---|
| Shots per second | 20 / (20/5 + 1) = 4.0 |
| Crit | CC 0.50, CDM 4.4 → 2.70 |
| No Galvanized stacks (the companion's own kills) | 55 · 2.65 · 1.90 · 2.70 · 1.55 · 1.80 pellets = 2,086.1 per shot, 8,344 per second |
| With Summoner's Wrath, F = 1 + 0.55 + 0.75 = 2.30 | 3,095.5 per shot, 12,382 per second |
| Also full stacks from the player's rifle: C = 0.4 · 2 · 3 = 2.40, multiplying (CO page); pellets 3.3 | 19,295 per shot, 77,180 per second: ×6.23 |

**Deconstructor Prime** (160 per throw, 25 % status) with Primed Pressure Point +1.65, Condition Overload +0.80 per status, Primed Fever Strike +1.65, Voltaic Strike
+0.60, Primed Smite Grineer 1.55, Summoner's Wrath, 3 statuses.

| Step | Value |
|---|---|
| Throws per second | 6 / (6/1.3333 + 3) = 0.8 |
| Base with CO adding | 160 · (1 + 1.65 + 2.40) = 808 |
| Elements | the physical part 1.00 + Corrosive 2.25 = 3.25; the physical part is Impact, Puncture, Slash in turn |
| Hit | 808 · 3.25 · 2.30 = 6,039.8; no crits |
| Per second | 4,831.8. With CO multiplying (rule R6 today) 8,620.8 |

**Akaten**, same mods plus True Steel +1.20 and Organ Shatter +0.90: 300 · 5.05 · 3.25 · 2.30 = 11,324.6; crit 1 + 0.22 · 4.7 = 2.034 → 23,034 per hit and, at the module's one
hit per second, per second.

  - Verification: confirmed (2026-12-29): all three recomputed from the module and the mod values: 2,086.1, 8,344, 3,095.5, 12,382, 19,295, 77,180 and ×6.23; 808, 6,039.8, 4,831.8 and 8,620.8; 11,324.6, 2.034 and 23,034. The inputs taken from open rules are marked there: attack speed, one hit per second, one bucket.

## 3. Findings

Thirteen findings: eight major, five minor (R3-RB-01 lowered from critical, R3-RB-13 added by the verifier). None is in the register unless the text says so.

### R3-RB-01 Melee robotic weapons have no attack rule, and the existing rules give the wrong one
- Severity: major (the researcher had critical)
- Spec location: 07 §4.2 (E-7.0b), §5.2, §8.1; 06 §11.4
- Evidence: 07 never names these weapons. `W:Deconstructor` §Notes (rev 2836726): "only uses standard melee attacks ... nor does it have its own combo counter", "a normal magazine of 6 shots"; Update 37 on the same
  page: "Fire Rate 1.33, Magazine 6/Reload 3". `W:Akaten`, `W:Batoten`, `W:Lacerten` §Notes: no combo counter, "Attack speed mods have no effect". Module: Deconstructor `Class = Glaive`, three attacks "First Attack" to "Third
  Attack" with `ShotType = Projectile`; the hounds `Class = Melee`, a class without a stanceless table in `M:Stances/data`.
- Effect: a Deconstructor makes 0.8 throws per second. 07 §8.1 sends only "Normal Attack" to a stance loop, and these attacks are named "First Attack" to "Third Attack", so reading (b) or an undefined `glaive_cycle` (no `WindUp` in the data) is the literal one; (a) is the worst case. (a) Read as a glaive light combo, E-7.0b gives it the stanceless combo (200, 300, 440, 400 %): 2.707 strikes per second at a mean of 335 %, a factor 11.3 too much. (b) Read as `data_attack_loop`
  (T_cyc = 1 / FireRate) there is no magazine: 1.67 times too much. Hounds fall to `cycle_loop` with E-7.2, where Primed Fury gives 1.55 times too much.
- Proposed correction: a new plan `companion_loop` in 07 §8.1, chosen for `cls = robotic` before E-7.0b. (1) Slot Robotic, class Glaive: the schedule of 06 (AUTO) with FR0 = 80/60, Mag 6, reload 3 s; shot i uses attack (i mod 3) + 1, continued across magazines; one hit per throw
  at 100 %; ΣAS acts as ΣFR (inference). (2) Slot Hound: one hit of the only attack every 1 / FireRate seconds, ΣAS ignored, no magazine (the `Magazine = 6` of the module is not used). (3) Both: no combo counter (M = 1 everywhere, no gain), no heavy, slam, slide, finisher or Tennokai; stance ratio 1.
- Confidence: high for no combo, no heavies, magazine and hounds ignoring attack speed; medium for 100 % per hit; low for the hounds' one hit per second and for attack speed on the Deconstructor (tests R3-T1, R3-T2)
- Verification: corrected (2026-12-29): pages, module, 07 §4.2, §5.2 and §8.1 read; 07 has no word on these weapons. 2.707 per second, 335 %, 11.3, 1.67 and 1.55 recomputed. Severity lowered, because the literal reading of 07 gives 1.67, not 11.3; the hounds' magazine field added.

### R3-RB-02 Condition Overload adds on both Deconstructors; the rule that guesses "multiplying" is wrong
- Severity: major
- Spec location: document 10 §3.4, rule R6; 04 §2.14 (no row). For the hounds rule R4a already says `adding`; only the evidence level rises
- Evidence: WF, tab "CO sheet", r475 "Deconstructor 100% Adds 100%", r476 "Deconstructor Prime 100% Adds 100%", r478 "Hound Melees 100% Adds 100%", all in black text (gold marks second-hand rows). The changelog lists "All Archguns and Companion
  weapons" under "U39.1.3 sheet additions". The wiki checklist (rev 2838568) has "Likely Multiplicative" for the Deconstructors and "Likely Additive" for the hounds, all without the tick for "Tested by the community". By R-G the sheet's first-hand verdict wins over an unticked guess.
- Effect: multiplying instead of adding with Primed Pressure Point and Condition Overload is 1.38, 1.62, 1.78, 1.99 times too much at 1, 2, 3, 5 statuses.
- Proposed correction: records `adding` 1.0, level `verdict`, date Update 39.1.3, for the 6 Deconstructor attacks and the "Normal Attack" of Akaten, Batoten, Lacerten; `inferred` for Stena-Zix. Every other projectile robotic weapon has a tested row, so R6 has nothing left to
  decide today. Do not delete it, but limit it to robotic weapons of a ranged class: 9 of the 10 ranged ones multiply (Stinger is the exception), so `multiplying`, `guess` stays the better default for a new one. A new robotic projectile of class Glaive falls to R7, `adding`.
- Confidence: high for the evidence order; medium for the value (no reading published)
- Verification: corrected (2026-12-29): r475, r476, r478 and the changelog read in the cached sheet; the names are in black, not gold; checklist without a tick. R-G applies as described. Factors 1.38, 1.62, 1.78 and 1.99 recomputed. Changed: R6 is narrowed, not deleted, because the tested ranged weapons support it.

### R3-RB-03 The buff tables do not say which buffs reach a companion
- Severity: major
- Spec location: 04 §5.6, §5.8 to §5.11; 00 §2.4
- Evidence: table 2.6: Roar, Covenant, Nourish and the Vector-Overdrive Pad reach a companion; Eclipse, Prismatic Gem, Harmony and Mecha Empowered do not. The pad is in the spec as "Overdriver". The spec has the word "companions" only in the rows of Eclipse and Covenant and has no field for it.
- Effect: applied to a robotic weapon by mistake, Eclipse at 100 % Strength is a factor 3.0; Prismatic Gem adds a status chance bonus of +1.00 that does not exist for it.
- Proposed correction: a field `reaches_companion` ∈ {yes, no, unknown} on every row of 04 §5.4 to §5.11, filled from table 2.6; `no` for everything marked "self only", for the player's own arcanes, shards, focus and passives; `unknown` counts as no, is flagged and can
  be switched on. Effects on the target always count.
- Confidence: high for the rows with a quote; the defaults are a Decision
- Verification: confirmed (2026-12-29): all pages of table 2.6 opened; grep of 04 finds companions as receivers only in the rows of Eclipse and Covenant (and Summoner's Wrath, which is for them). ×3.0 is 1 + 2.00. The pad's spec name added.

### R3-RB-04 The default mode gives a robotic weapon Galvanized stacks it cannot earn
- Severity: major
- Spec location: 04 §5.2 (L1214) with the mode `all_max` of T-02 (00 §6.2; 04 §4.1)
- Evidence: 04 already says that robotic weapons "gain stacks only from the player's kills with a weapon carrying the same mod" (`W:Galvanized_Mods` L42 agrees), but `all_max`, the default, assumes that every trigger has fired and nothing ties it to the player's weapon.
- Effect: Prime Laser Rifle of 2.7: ×6.23 (Galvanized Chamber and Aptitude, 3 statuses).
- Proposed correction: for `cls = robotic`, an on-kill stack of a weapon mod is 0 in every mode unless the scenario says that the player carries the same mod on a weapon of the matching class (new input, `player_carries_same_mod`, per mod, default off). `simulated` never adds stacks from the robotic weapon's own kills.
- Confidence: high for the rule; the default is a Decision
- Verification: confirmed (2026-12-29): `W:Galvanized_Mods` L42 (one uncited editor note of 2026-03-24, so "stated"), 04 L1214 and 00 T-02 and §6.2 read; `all_max` has no exception. ×6.23 recomputed. The same page says that only the weapon with the mod gives stacks, which fits.

### R3-RB-05 The burst cycle: the Public Export counts one more burst delay than the spec and the wiki formula
- Severity: major, for all burst weapons, not only robotic ones
- Spec location: 06 §6.4 (E-6.12 BURST), §10.1
- Evidence: the spec and `W:Fire_Rate` use a cycle of 1/FR + (BC − 1)·BD. `W:Helstrum` §Notes (rev 2706754): "one burst every 4.4 seconds" = 1/0.25 + 4 · 0.1, not 4.3; but the page computes this from the displayed rate ("4/(0.91 x (1 + 0.6))", line of 2021-02-20), so it repeats the Public Export and is no second witness. The `fireRate` of the Public Export equals BC / (1/FR + BC·BD) for all 5 robotic burst weapons and for 31 of the 33 weapon
  records whose default attack has a burst delay and that join to it (to seven digits, so this is the formula behind DE's displayed rate; the exceptions are Ballistica and Rakta Ballistica); it never equals the wiki formula. The `W:Fire_Rate` formula is backed by the comment "There will not be a Burst Delay at the end of burst", not by a measurement. The page itself had the longer cycle until 2024-04-18 (rev 2615140, "corrected one off error ... because there isn't a burst delay at end of burst"). Its edit of 2026-12-29 (rev 2839208) gives no test either.
- Effect: if the longer cycle is right, the spec is too fast by 2.3 % (Helstrum), 13.6 % (Burst Laser Prime), 19.1 % (Prisma), 27.3 % (Burst Laser), and for other weapons for example 14.3 % (Burston Prime), 25 % (Hema, Harpak). Multron with its 3-round magazine and 3 s reload: 9.5 %.
- Proposed correction: keep the wiki formula as the default (R-F: the maintained general statement), flag it, and settle it with test R3-T3, which needs one minute. For Helstrum alone the weapon page is the more specific statement by R-F (b), weak as it is: cycle 4.4 s, scaled by fire rate ("4 / (modified firing rate)").
- Confidence: high that the two disagree; which one the game follows is open
- Verification: corrected (2026-12-29): 33 records rebuilt from all weapon modules: 31 match the longer cycle with a relative error of at most 1.2e-7, none the wiki formula. All percentages recomputed. Changed: Helstrum's page is not independent; the count holds for default attacks only (alternative and Incarnon bursts have no rate of their own in the export); page history added. Which cycle the game runs stays open.

### R3-RB-06 The Artax lacks its 20 % uncombined Cold
- Severity: minor
- Spec location: 01 §4.10 (innate elements); 06 §11.4; the data pipeline (`DefaultUpgrades` is not read)
- Evidence: `W:Artax` §Characteristics (rev 2838890), quoted in 2.1.1; Hotfix 37.0.2 on the same page: "20% of its Cold Damage does not combine with other Elemental Damage types. This is so that it can always inflict Cold Status Effects". Module: `GremlinColdMod` without a value. "Chill Reactor" is in no spec document.
- Effect: +20 % damage unmodded, +9.1 % with two 60 % elements, +4.3 % with four 90 % elements; and a Cold share in every mix, so status n rises by one.
- Proposed correction: a hand record for Artax: E[Cold] +0.20, non-combining, additive with other elemental bonuses, always on.
- Confidence: high
- Verification: confirmed (2026-12-29): page, Hotfix 37.0.2 and module read; `W:Weapons/Passives` says the same ("does not combine with other elements"). +20, +9.1 and +4.3 % recomputed. The spec has neither the name nor a use of `DefaultUpgrades` for it. That n rises by one holds only when the mods leave no other Cold.

### R3-RB-07 Vulcax: the CO bonus sits half on the beam and half on the explosion
- Severity: minor
- Spec location: 04 §2.14 row 197, EC-04-25, OQ-425; document 10 §3.4 (note in W3, "Vulcax AoE is `none` by row")
- Evidence: CO page: "500 + 100 → 1000, 167 %" for hit and explosion together. WF r484 gives two numbers: CO factor 100 % and single-target value 167 %. Its second column is the CO base over the whole shot: Cryotra 33 % = 10/30, Helstrum 23 % = 9/39, Multron 9 % = 10/110, Stinger 25 % = 15/60. With a factor of
  100 % on the 500 beam, the other 500 can only come from the explosion, which is what the general rule for hitscan explosions says (parent's damage, directly hit target only). The spec's factor 2.0 on the beam contradicts the sheet's 100 %.
- Effect: the total is the same (3,990 per shot before crit with Serration and C = 2.40). The split moves from 3,725 and 265 to 2,525 and 1,465, which changes the damage types (Heat to Blast), the status chance of the CO part (10 % to 20 %) and falloff.
- Proposed correction: "Impact" `adding` 1.0; "Radial Attack" `adding`, `co_ref = parent`, ratio 5.0, `direct_target_only`. Vulcax then follows W3 and needs no exception; OQ-425 can be closed.
- Confidence: high for the pattern, no reading for Vulcax itself (test R3-T6 as a check)
- Verification: confirmed, confidence raised (2026-12-29): CO page, WF r484 and 04 §2.14 read; 3,990, 3,725 / 265 and 2,525 / 1,465 recomputed. The rule "sheet value = 2 · hit / (hit + explosion)" reproduces all 7 comparable rows of the sheet (Opticor 143 %, Opticor Vandal 133 %, Ferrox 156 %, Tenet Ferrox 154 %, Trumna 124 %, Trumna Prime 126 %, Ambassador 86 %), whose notes say that the explosion scales off the direct damage on the struck target; Vulcax 167 % is the same.

### R3-RB-08 Bonuses "when aiming" and "on headshot" are on by default for a weapon that nobody aims
- Severity: major
- Spec location: 00 §6.1 (T-38, default aiming); 04 §5.3; 09 (no rule)
- Evidence: Argon Scope, Galvanized Scope, Bladed Rounds and similar mods carry no `SENTINEL_WEAPON` tag, so 09 allows them. No page says whether they work on a robotic weapon. T-38 is a state of the player. One parallel speaks the other way: Proton Jet, whose condition is the player's wall latch, does give its bonus to a sentinel rifle that carries it (`W:Proton_Jet` L28-29).
- Effect: Argon Scope (+1.35) on the Prime Laser Rifle of 2.7: ×1.34.
- Proposed correction (Decision): `while_aiming` is false by default for `cls = robotic`, with a scenario switch, because the game may read the player's aim; the mods stay legal and are reported as "no known effect on companions". `on_headshot` triggers without the aiming clause follow the normal headshot settings.
- Confidence: low, nothing but the absence of an aim state (test R3-T4)
- Verification: corrected (2026-12-29): tags of the mods and T-38 checked, ×1.34 recomputed; still no source on aiming. Added the Proton Jet parallel, which makes "off" less certain, hence the switch.

### R3-RB-09 Five errors in the legality rules
- Severity: minor (wrong refusals and wrong permissions, not wrong formulas)
- Spec location: 09 §2.2 (E-9.1, "Hound 3"), E-9.5, E-9.41, E-9.50, §3.1
- Evidence and proposed correction:
  1. E-9.41 demands `companion_kind ∈ {sentinel, hound}` for a robotic-weapon set piece. MOAs use robotic weapons too (`W:MOA_(Companion)` L132) and "Set mods equipped on Sentinel or MOA's Robotic Weapons will apply set effects" (`W:Set_Mods` L230). Correct: {sentinel, moa}; hounds cannot hold set mods at all.
  2. E-9.41 refuses set mods on the Deconstructors. The module blocks Sacrificial Pressure and Steel only with `HOUND_WEAPON`, and `W:Umbra_Forma` L70 says that the two weapons "are the only Companion Weapons able to utilize Umbra Mods"; 09 L695 already allows the Umbra Forma. Correct: the Sacrificial pair is legal there.
  3. The 7 Tennokai mods and Focused Defense need a hand exclusion for `cls = robotic`, because the module has no tag for them (Updates 36 and 30.5). Stena-Zix is covered by `NO_HEAVY_ATTACK`.
  4. E-9.50: `riv_class(Stena-Zix) = none` ("cannot generate an associated Riven Mod"; Update 45 L755). The Hound count is 4.
  5. Which companion carries which weapon: Deconstructors only Helios and Helios Prime; the three hound weapons only hounds; Stena-Zix only Laika with Brysko, who may bring a second companion; the other 19 any sentinel or MOA. Fired Up only on sentinels, Duplex Bond not on Laika.
- Effect: none on numbers of a legal build. Sacrificial Pressure in the set gives +1.375 against +1.65 of Primed Pressure Point, so the refusal costs damage only against Sentients.
- Confidence: high. Point 2: `W:Set_Mods` L232 and the Deconstructor page say the opposite, but their sentences date from 2024-09-24 and 2021-07-26, the one of `W:Umbra_Forma` from 2025-01-27, so it wins by R-F (c), and the module agrees
- Verification: corrected (2026-12-29): E-9.1, E-9.5, E-9.41, E-9.50, L695 and the module tags read; all five points hold. Changed: the dates in point 2 were those of the page revisions, not of the sentences; with the right dates the conclusion is firmer. +1.375 recomputed (1.10 · 1.25).

### R3-RB-10 "Active weapon" is undefined when the robotic weapon is the one evaluated
- Severity: minor
- Spec location: 09 E-9.40 ("active weapon item = the weapon of the evaluated attack")
- Evidence: `W:Set_Mods` §Patch History, Update 38.5: "Set Bonuses are now calculated based on the Active Weapon"; L230-231: the robotic weapon counts in addition, a duplicate once. A robotic weapon is never the weapon in the player's hands.
- Effect: the count N_S of a set loses the pieces on the player's weapon, up to 4 of 6 for Vigilante.
- Proposed correction: for a robotic attack, pieces = warframe + the player's active weapon (a second item of the scenario, default empty) + the robotic weapon, without duplicates. Whether a set bonus then raises the robotic weapon's own damage is unsourced; Decision: it does not.
- Confidence: medium
- Verification: confirmed (2026-12-29): E-9.40 and `W:Set_Mods` read. `W:Proton_Jet` L28 supports that the set bonus goes "to the player".

### R3-RB-11 Summoner's Wrath is settled, and its place next to Full Moon is new
- Severity: minor
- Spec location: 01 Table 4.12 and OQ-114, EC-01-52; 04 §5.13
- Evidence: 2.3 and 2.5. The page names melee robotic companions explicitly, "Companion's Duplex Bond" and Laika in its list, and gives Coaction Drift ×1.3225 for the owner. For ranged robotic weapons there is no separate sentence, but the mod's text is "Companion and Summon Damage" and no exception is listed.
- Effect: F = 1 + 0.55 + 0.75 = 2.30 with a primed faction mod; as an own factor it would be 2.71 (18 % too much). With Coaction Drift +0.992.
- Proposed correction: remove UNVERIFIED and close OQ-114 with yes. Add the note that Galvanized and Melee Elementalist multiply with it on hounds, as status damage bonuses do anyway.
- Confidence: high for melee, medium for ranged
- Verification: confirmed (2026-12-29): page read; the sentence on melee companions dates from 2026-07-26. F = 2.30, 2.71 (18 %) and +0.992 recomputed. OQ-114 and EC-01-52 are still open in the spec. Ranged weapons are covered by the general wording only, as stated.

### R3-RB-12 Large companion-only damage sources are missing
- Severity: major
- Spec location: 04 §5.5, §5.6, §5.11
- Evidence: table 2.5. No spec document names Theorem Infection, Full Moon, Momentous Bond, Astral Bond, Seismic Bond, Duplex Bond, Diversified Denial or Anabolic Pollination. (The researcher also listed the Vector-Overdrive Pad; 04 §3.1 and §5.6 have it as "Overdriver", only its reach is missing: R3-RB-03.) Arcane Rapport (AC-26) and Fired Up (AC-32) are planned, but AC-26 does not give the bucket. 04 §5.11 marks the Hunter set bonus "companion only (out of scope)", although robotic weapons are in scope.
- Effect, each alone on the Prime Laser Rifle of 2.7: Arcane Rapport ×2.13, Theorem Infection ×2.89, Momentous Bond ×1.63 per element, Full Moon ×1.50 or ×1.75, Anabolic Pollination ×1.53, Hunter set with 3 pieces ×1.28 (on Slash-affected targets), Astral Bond's Void ×1.16 (×1.42 with the +0.60 in A). Duplex Bond: up to 4 attackers instead of 1; Diversified Denial: 2.55 instead of 1 for 30 of every 45 s or more.
- Proposed correction: one row each with the bucket of table 2.5, class (u) or (c), gate `cls = robotic`. Full Moon: 0.50 by the bug note, 0.75 as the alternative value. Duplex Bond: an input "clones, 0 to 3", default 0, shown separately and without the Bond mods, Fired Up and Arcane Rapport on the clones. Astral Bond's +0.60: in A, flagged. Diversified Denial: like Duplex Bond, input "specters, 0 to 3" at 0.85, without Summoner's Wrath, replacing the hound.
- Confidence: high that they exist and for the stated buckets; low for Astral Bond's +0.60; Theorem Infection on clones is contradicted (section 6)
- Verification: corrected (2026-12-29): every name searched in 00 to 10 and the register, all pages read, all factors recomputed. Removed the pad (it is in the spec); added Diversified Denial and Anabolic Pollination.

### R3-RB-13 Rule M2 turns the Deconstructor into a two-bucket glaive projectile (added by verifier)
- Severity: major
- Spec location: 04 §3.4, rule M2 (and E-4.5); 07 §9.4
- Evidence: M2 gives `two_bucket` to "weapon class Glaive ... every non-slam attack whose `ShotType` is `Projectile`". Both Deconstructors have `Class = Glaive` and `ShotType = Projectile` (module), so all six attacks match. The sources of §3.4 speak of the player's glaive throws; none names a robotic weapon. `W:Arcane_Rapport`: "Companion Weapon damage is additive to base damage bonuses from mods like Serration or Hornet Strike", which is one bucket.
- Effect: Arcane Rapport (+3.00) with Primed Pressure Point: 2.65 · 4.00 = 10.60 instead of 5.65, 1.88 times too much, and 2.51 times with Condition Overload at 3 statuses. Eclipse through Total Eclipse would count twice: ×9 instead of ×3.
- Proposed correction: M2 excludes `cls = robotic`; the Deconstructors get `standard` (one bucket, every factor once).
- Confidence: medium (the arcane's sentence names gun mods, not Pressure Point; test R3-T9)
- Verification: confirmed (2026-12-29): found, sourced and calculated by the verifier, so not seen by a second person.

## 4. In-game tests

Numbers "R3-T" are provisional. "Impact" is the factor between the possible answers.

### R3-T1 How fast do a hound and a Deconstructor attack, and does attack speed matter?
- Settles: R3-RB-01
- Impact: Deconstructor 1.27 with Primed Fury; hound: the base rate itself
- Setup: Simulacrum, one paused high-level target, damage numbers of allies on, recording. (a) Hound with Akaten, no mods: count hits in 60 s and note whether single and double swipes differ. (b) Deconstructor without mods, then with Primed Fury: count throws in 60 s.
- Expected: (a) 60 if the module's 1 per second is the real rate. (b) 48 throws; with Primed Fury 61 if attack speed is fire rate, 48 if it does nothing.
- Result:

### R3-T2 Is every hit 100 % of the listed damage?
- Settles: R3-RB-01
- Impact: up to 3 to 4 if a stance multiplier applies
- Setup: the recordings of R3-T1 without mods, a target without armor and with neutral types, body hits.
- Expected: Akaten 300 (900 on a crit); Deconstructor 130 on each throw. Another value on the second swipe means a hidden multiplier.
- Result:

### R3-T3 Does a burst cycle contain a burst delay at its end?
- Settles: R3-RB-05
- Impact: 1.02 to 1.27; 31 weapon records
- Setup: Burst Laser on a sentinel or, easier, Hind (fire rate 5, delay 0.12, 5 shots) with a held trigger, recorded at 60 frames per second. Time from the first shot of one burst to the first of the next, over 10 bursts within the magazine.
- Expected: Hind 0.68 s (wiki formula) or 0.80 s (Public Export); Burst Laser 1.467 s or 1.867 s.
- Result:

### R3-T4 Do "when aiming" mods work on a sentinel weapon?
- Settles: R3-RB-08
- Impact: 1.34 for Argon Scope
- Setup: Vulklok (35 % crit chance) with Argon Scope only, then without, against a target whose head it hits; 100 shots each. Then with the player aiming all the time (the Proton Jet parallel makes this case the likely one if the mod works at all).
- Expected: share of crits 35 % without effect, 82 % with it.
- Result:

### R3-T5 Do class auras and the player's arcanes reach a robotic weapon?
- Settles: rows "Class auras" and "Warframe arcanes" of 2.3
- Impact: 1.10 (Rifle Amp with Serration) to 1.6 (Steel Charge without mods)
- Setup: Akaten without mods, Steel Charge on the warframe; then Verglas with Rifle Amp.
- Expected: Akaten 300 without effect, 480 with it; Verglas 26 or 33.
- Result:

### R3-T6 Where does Vulcax put its CO bonus?
- Settles: R3-RB-07, OQ-425
- Impact: none on the total, the split changes damage types
- Setup: Vulcax with Galvanized Aptitude at 2 stacks (built with a rifle carrying the same mod), target with 2 statuses, C = 1.6; read both numbers.
- Expected: 1,300 and 900 (this file) or 2,100 and 100 (spec).
- Result:

### R3-T7 Does a set bonus raise the robotic weapon's own damage?
- Settles: R3-RB-10
- Impact: up to 0.30 of a crit tier with 6 Vigilante pieces
- Setup: all Vigilante pieces on warframe and primary, one on Vulklok; 200 hits of the Vulklok.
- Expected: no orange crits without effect (35 % crit chance); about 10 % of all hits orange with it.
- Result:

### R3-T8 Does Synth Charge raise the last shot of a Burst Laser?
- Settles: the row "Last shot" of 2.3
- Impact: ×3 on 1 of 15 shots, 13 % on average
- Setup: Burst Laser with Synth Charge only; read 30 body hits.
- Expected: one hit in 15 with 60 instead of 20, or none.
- Result:

### R3-T9 Do weapon damage and melee damage share a bucket on the Deconstructor? (added by verifier)
- Settles: R3-RB-13
- Impact: 1.88
- Setup: Deconstructor with Primed Pressure Point only, Arcane Rapport at max rank active (ability Blast damage), a target without armor and with neutral types, body hits.
- Expected: 734.5 with one bucket, 1,378 with two.
- Result:

  - Verification of section 4: corrected (2026-12-29): every expected number recomputed (48 and 61 throws, 0.68 and 0.80 s, 1.467 and 1.867 s, 82 %, 480, 33, 1,300 / 900 and 2,100 / 100, 10 %, 13 %): right. One test added, one setup extended.

## 5. Checked and found correct

- **Module against Public Export.** 24 of the 25 records are in the file (Stena-Zix is not). Damage, crit chance, crit multiplier, status chance, magazine, reload and fire rate of the non-burst weapons agree. PE's higher totals are sums of parts: Cryotra 30 = 10 + 20, Helstrum 39 = 9 + 30, Stinger 30 = 15 + 15.
  PE has no magazine and reload for the Deconstructors and no magazine for Helstrum (its reload, 2 s, is there and agrees); the Update 37 text confirms the module's values (6 and 3 s; 80 and 2 s). The burst rates differ as R3-RB-05 says.
- 06 §11.4: unlimited reserve, continuous-fire upper bound, no first-shot bonus from Charged Chamber.
- 06 §4.2: Vulcax charge 1.0 s. 06 E-6.25: Stinger, 3 ticks at 0, 1 and 2 s.
- 06 §7.2: no sniper combo for the Vulklok (no `SniperComboMin`).
- 04 rows 190 to 196 and 198: modes, bases and exclusions as on the CO page (rev 2838812) and in WF r471 to r482, r485.
- 04 L1214: Galvanized stacks only through the player. 04 L1434 and L1459: Eclipse and Covenant.
- 09 E-9.2: 8 general slots, no exilus, stance or arcane slot. 09 E-9.40: set mods of the robotic weapon count, duplicates once. 09 E-9.50: Deconstructor uses the melee riven column.
- AC-159 (fixed burst delay of the Burst Laser), AC-135 (Vicious Bond, melee robotic weapons included). For its two variants AC-159 says UNVERIFIED; `W:Weapons/Passives` now states it for all three (added by verifier). The same entry gives all three a 3-round burst, which is wrong for the Prime (5) and Prisma (4), so it is stated, but weak.

  - Verification: corrected (2026-12-29): 24 records compared with the export by script. Changed: Helstrum's reload is in the export. The spec lines named here were read and say what the list claims.

## 6. Open points

1. The real attack rate of the hounds, and whether a double swipe is two hits (R3-T1).
2. Attack speed on the Deconstructor: only the general sentence of `W:Sentinel`.
3. Theorem Infection and Duplex Bond clones: `W:Duplex_Bond` says that clones benefit (sentence of 2025-11-10), `W:Theorem_Infection` lists them under "do not count as summons" (2025-06-17). The newer sentence wins by R-F (c).
4. Full Moon: 75 % or the "currently only 50%" of the same page (bug note of 2025-02-06, no test named).
5. Spool values of the two Deth Machine Rifles are on no page; 06 treats them as fully spooled.
6. Range mods on hound weapons: Akaten (2026-12-18) against three other pages. No effect at distance 0.
7. Sweeper Prime's new falloff range (2026-12-29) has `Reduction` 0. The ranged audit reads 0 with a range as a placeholder, so the real loss at 30 m is unknown. The pinned data snapshot should be refreshed.
8. Whether the 10 per second cap of semi-automatic weapons and the Cannonade mods (legal by tag on Stinger and Cryotra) apply to an AI user: no source. Neither weapon comes near the cap.
9. Whether Seismic Bond's shockwave also hits the struck enemy, and where Astral Bond's +60 % goes.
10. The `W:Fire_Rate` edits of 2026-12-29 (burst delay divided by the fire rate bonus) cite the page itself and mod cards, not a test, so they do not confirm 06 E-6.5 independently.
11. (added by verifier) Whether the game reads the player's aim for "when aiming" mods on a robotic weapon, as Proton Jet suggests (R3-T4), and whether the Deconstructor has one or two damage buckets (R3-T9).

  - Verification: corrected (2026-12-29): points 3 and 4 dated by the sentence, one point added; the others stand.

## Refuted during verification

No finding was refuted as a whole. Refuted statements inside findings:

- "Read as a glaive, a Deconstructor comes out 11.3 times too high" as the spec's present result (R3-RB-01): 07 §8.1 uses the stance loop only for "Normal Attack", which this weapon does not have. The literal result is 1.67 times.
- "Delete rule R6 and let a new robotic projectile fall to adding" (R3-RB-02): 9 of the 10 tested ranged robotic projectiles multiply.
- "No spec document names the Vector-Overdrive Pad" as a missing source (R3-RB-12): 04 §3.1 and §5.6 have it as "Overdriver".
- "The Helstrum page also says 4.4 s" as separate evidence for the longer burst cycle (R3-RB-05): the page divides 4 by the displayed rate 0.91.
- "The Public Export has no reload for Helstrum" (section 5): it has 2 s.
- "`W:Umbra_Forma` (2026-12-21) against `W:Set_Mods` (2026-12-09)" and "`W:Duplex_Bond` (2026-12-15) against `W:Theorem_Infection` (2026-01-09)": these are dates of the page revisions, not of the sentences. Both conclusions survive with the right dates.

## Verification

Pass 2, 2026-12-29, by a second agent. No in-game test was possible.

**By script (own parser and formulas).**

- Module `Weapons/data/companion`: 25 records (21 Robotic, 4 Hound), 34 attacks, 0 differences.
- Public Export: 24 records joined, all fields agree but the burst rates; one statement about Helstrum's reload corrected.
- Burst rates: 33 default attacks in all weapon modules; 31 match the longer cycle, 0 the wiki formula.
- `IncompatibilityTags`: 45, 34, 32 and 13 mods; both name lists equal.
- Quotes: 135 quoted strings searched in the cached pages, sheets and spec; 125 found by script, the other 10 checked by hand (7 are typography, summaries of a table row or edit comments, 3 are not quotes).
- Revision ids: 38 pages compared with the live wiki, all current.
- Dates of 15 sentences found by a search through the page histories.
- All calculations of sections 2.7, 3 and 4.

**By hand.** The CO table, checklist and sheet rows; the pages behind tables 2.3 to 2.6; the spec sections named in the findings; a second search for companion lines in the cached pages, which gave Proton Jet, Cascadia Empowered, Weapons/Passives, Anabolic Pollination, Diversified Denial and the sentence on elemental buffs.

**Verdicts on the 13 findings.** 6 confirmed (03, 04, 06, 07, 10, 11), 6 corrected (01, 02, 05, 08, 09, 12), 1 added (13, checked by its author only), 0 refuted.

**Not checked.** The two videos linked in the history of the hound pages; whether the sheet's verdicts on the Deconstructors and hounds were made with numbers (none are published); pages that are not in the cache and that no cached page names; the real attack rate of any companion.
