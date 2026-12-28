Status: cross-checked (2026-12-28, one verifier pass)

# Worked case studies: Stahlta and Acceltra, against the wiki's own formulas (round 2, 2026-12-28)

## 1. Scope and method

**What this file answers.** What our damage specification says about two real guns, on what evidence, and what number the game
should show if we are right. Section 2 shows how the wiki page `Damage/Calculation` was used. Sections 3 and 4 are the two guns:
every attack, every bonus, every rule. Section 5 is the calculation done twice, once with the wiki page's formulas and once with
ours. Section 6 is the list of tests that settle what the sources do not.

**Main results.**

- On both guns Galvanized Aptitude works on the direct hit and not on the explosion, as the owner says. On the Stahlta it **multiplies** with
  Serration, on the Acceltra it **adds**, and there on a base of 26 instead of 35. The wiki's checklist marks both guns as tested by the
  community; no page shows the readings, and the same wiki row gave the Acceltra's base as 28 until 2025-05-22 (section 4.3).
  - Verification: confirmed, with the history of the 28 added by the verifier (2026-12-28): CO catalogue, Testing page and the edit history of the CO page.
- The Stahlta's charged direct hit has three separate damage factors (Serration 2.65, Aptitude 3.40, Compression 6.76): 60.9 times base
  damage before crit, against 10.8 times if they all added.
  - Verification: confirmed as arithmetic and as what the sources state (2026-12-28): 60.91 and 10.81 recomputed. The Aptitude factor is marked tested; for Compression on the direct hit no reading is shown (R2-CS-02, R2-CS-06).
- The spec reproduces the wiki's formulas for both guns except for three causes; in two of them the wiki page is the one that simplifies, in the third the
  spec has an error of its own (R2-CS-01: a "share of time spent shooting" of 119 %).
  - Verification: confirmed (2026-12-28): both methods rewritten from the page and the spec; all 488 numbers of section 5.4 agree.

**Kinds of evidence**, kept apart in every table:

- **tested**: a wiki table or page says it was tested, or gives measured numbers;
- **stated**: a page, a data field or a patch note says it, without a test;
- **assumed**: a default, a pattern, or the absence of an entry.

**Read for this file.** Wiki pages (raw text): `Damage/Calculation` (all 787 lines), `Stahlta`, `Acceltra`, `Acceltra Prime`,
`Condition Overload (Mechanic)` with `/Testing` and `/Trivia`, `Primary Compression`, `Galvanized Aptitude`, and the relevant
sections of `Multishot`, `Area of Effect`, `Damage Falloff`, `Fire Rate`, `Reload`, `Ammo`, `Punch Through`, `Snapshotting`,
`Trigger Type`, `Critical Hit`, `Armor`, `Enemy Body Parts`, `Internal Bleeding`, `Hunter Munitions`, `Synth Charge`, `Quellor`,
the primary arcane pages, and `Update 45: Tau` lines 3900 to 3905. Data modules: weapons (primary), mods, arcanes, enemies
(Grineer, Infestation). Spec: 00 §2 and §3; the parts of 01, 02, 03, 04, 05, 06, 08 and 10 that these two guns touch; the register's
rows for them.

**Freshness.** On 2026-12-28 the five main pages, `Acceltra Prime` and the primary weapon module were downloaded again and were
byte-identical to the cached copies. The edit histories were read to date the key rows (section 3.3 and 4.3).

**Calculation.** Python 3, double precision; the critical multiplier in single precision as `W:Critical_Hit` §Quantization
requires; enemy scaling from spec 05 E-5.2 (checked against the worked example of 00 §3.8: armor 1355, 1 − DR = 0.362426). In
section 5, "page" is the wiki method and "spec" is ours, with the register's corrections applied where a cluster touches the
gun (AC-07 only: Primary Compression). AC-18 (the damage-over-time formula) is used in section 5.6.

**Notation.** `W:` wiki page, `D:` data module, A = sum of base-damage bonuses, C = sum of Condition Overload type bonuses, DR =
damage reduction by armor. "CO" = Condition Overload type bonus; on rifles that is Galvanized Aptitude. "Explosion" = the radial
part of an attack.

**Not covered.** No in-game measurement was possible. The community spreadsheets the wiki cites (Google Docs) were not opened.
Neither gun has an Incarnon form, so nothing here tests Incarnon rules. Status damage is not in the DPS tables, because the wiki's
DPS formulas exclude it ("without accounting for status effects"); section 5.6 checks one status case by hand. Head hits, rivens,
warframe buffs and Steel Path are not in the builds.

## 2. Coverage map of `Damage/Calculation`

**Was the page used?** Yes. The topic documents name it 77 times (01: 16, 03: 19, 06: 22, 00: 10, 08: 5, 05: 4, 02: 1; counted with
grep). The table goes through the page in its own order. Result: of 34 rules or formulas, **20 are the same** in the spec
(row 10, the arsenal total, among them, although the spec never outputs that number), **13 differ** (in 10 of them the spec departs on purpose: rows 7, 14, 16, 17, 20, 22 and 32 follow
another wiki page, row 5 follows the page's own newer grid, row 26 is a finer model, and the share part of row 33 is an unverified choice of
ours; 2 are open corrections of the register, 1 is a new error of ours: row 23), and **1 is not in the spec** (row 34,
lifetime damage, a recorded decision).

- Verification: corrected (2026-12-28): the page was read in full against the cited equations; the count of 77 and the 20 / 13 / 1 split are right. The reason given
for the ten deliberate differences was too favourable to the spec and is corrected above; rows 7 and 23 are extended.

| # | Page section and rule | Spec equation | Verdict | Difference and consequence |
|---|---|---|---|---|
| 1 | Quantization: scale = modded base / 32, each type rounded with floor(x + 0.5) | 00 E-3, 01 E-1.10 | same | – |
| 2 | Adding physical and elemental mods: physical scales its own type, elements use the full base, one final element is summed first and rounded once | 00 E-2, 01 E-1.6 to E-1.9 | same | the page's Nagantaka Prime example (951.5) is spec test TV-01-03 |
| 3 | "any other multipliers only multiply final quantized values" | 00 CD-02 | same | the page's own conflict box describes two views that give equal numbers |
| 4 | Trivia: hitscan does not quantize against Object health | 01 EC-01-11 | same | recorded, object targets out of scope |
| 5 | Trivia: Galatine's 2.5 % Impact rounds to 0 | 01 EC-01-03 | differs | true on the old 1/16 grid; on the 1/32 grid of row 1 it rounds to 1/32. The page contradicts itself |
| 6 | Unarmored: damage × (1 + health-type modifier) | 00 E-12, 05 E-5.1 | same | – |
| 7 | Armored: DM = 1 − 0.9 √(AR / 2700) | 00 E-12, 05 E-5.18 | differs | read literally the page drops the type modifier on armored targets; the spec multiplies both. **Up to 50 % on Impact against Grineer** (section 5.5, D2). The page also omits the branch above 2,700 armor and the minimum of 1 per type, which `W:Armor` gives and the spec has. (added by verifier) `W:Damage_Reduction` §With Damage Type Modifiers states the product of both with a worked example, so the wiki itself settles this for the spec |
| 8 | Toxin bypasses shields, except Treasurer and Hounds; armor does not protect shields | 05 E-5.15, 00 E-12 | same | – |
| 9 | Modded stat = base × (1 + bonuses); times = base / (1 + bonuses) | 00 E-4, E-5, E-8; 06 E-6.4, E-6.9 | same | the spec adds the parts the page leaves out: flat additions, floors, caps |
| 10 | Arsenal total damage (not quantized, with multishot, without faction) | E-1, E-2, E-10 (no output) | same | every factor is in 00 E-1, E-2 and E-10, but **no spec output reproduces the arsenal number**: R2-CS-08 |
| 11 | Total inflicted = Σ damage of type × modifier of type | 00 E-12 | same | – |
| 12 | Normal shot (floor of crit chance), critical shot (ceiling) | 00 E-6, 02 E-2.6 | same | as bounds; 08 EC-08-28 |
| 13 | Average shot = total × (1 + CC × (CM − 1)) | 00 E-6, 08 | same | linear in CC as on the page; the spec adds tier promotion |
| 14 | Crit multiplier used in rows 12 and 13 | 00 E-4 | differs | the page uses 1.8, the spec 1.797314: `W:Critical_Hit` §Quantization rounds the base multiplier, and the page's own damage-over-time section does the same. −0.15 % to +0.02 % (D1) |
| 15 | Direct hit and explosion are two hits, added | 06 E-6.23, E-6.24; 00 CD-12 | same | the page names the CO exception: "There are some bonuses that only affect direct hit and not AoE such as Condition Overload" |
| 16 | The same average-shot formula, with multishot, for the explosion | 06 E-6.24 | differs | equal for projectiles (both guns here). For the explosion of a **hitscan** shot the spec applies no multishot, after other wiki statements (Opticor, Ambassador, Trumna). The conflict with this page is not recorded: R2-CS-11 |
| 17 | Weak point: × (weak-point multiplier + bonus) | 02 E-2.10 | differs | the spec weights the bonus by 1.5 on heads and keeps headshot-multiplier bonuses apart, after `W:Enemy_Body_Parts`; recorded as 02 EC-02-46 |
| 18 | 1× headshot weapons and explosions: no weak-point bonus | 02 E-2.10, 06 §9.6 | same | – |
| 19 | Burst DPS = average shot × effective fire rate | 08 E-8.14 | same | for the direct part; the spec adds status damage |
| 20 | Effective fire rate of automatic, semi, held and spooled guns; Duplex | 06 E-6.26 | differs | same for Auto, Held and Spool; the spec caps semi-auto at 10/s and gives Duplex two shots per sequence (06 D-608) |
| 21 | Charge: 1 / (charge time + 1 / fire rate) | 06 E-6.26 | same | independent check: Quellor, 1 / (1.2 + 1 / 1) = 0.4545, and `W:Primary_Plated_Round` says "0.45 shots/sec" |
| 22 | Burst: count / (1 / FR + (count − 1) × delay) | 06 E-6.26, E-6.5 | differs | same formula, but the spec also shortens the burst delay with fire-rate mods (`W:Fire_Rate`), marked UNVERIFIED there |
| 23 | Shots per magazine = magazine / ammo cost | 06 E-6.27 | differs | the spec copies the formula **and** has a schedule that fires whole shots; the two disagree when the division is not even. **New error: R2-CS-01**. (added by verifier) `W:Ammo` has the same quotient and adds that the real count is "either the Floor or the Ceiling of this value" |
| 24 | Incarnon form: shots = maximum charge, cost 1 | 06 E-6.6, E-6.7 | same | – |
| 25 | Shooting share = shots / (EFR × reload + shots); sustained = burst × share | 06 E-6.28, E-6.29; 08 E-8.14 | same | identical when row 23 gives a whole number; the Vectis "−1" is in 06 E-6.10 |
| 26 | Melee: average hit × combo average, × attack speed / combo length | 07 E-7.37 | differs | the spec evaluates every hit of the combo with its own multiplier instead of a combo average |
| 27 | Damage over time is not quantized and inherits the hit's crit multiplier | 00 E-13, 03 §9.1 | same | – |
| 28 | Tick = max(1, (1 + Σ seeds) × C) × M, "+1" once per tick group | 00 E-13, 03 E-3.4, E-3.5 | differs | register AC-18: the spec puts status damage outside the bracket and lacks the floor of 1. No effect without status-damage mods |
| 29 | Health damage is rounded to whole numbers | 00 U-5 | differs | register AC-19: the spec rounds only what is shown |
| 30 | Blast: 0.3 per stack at expiry, 3 × the sum to others at detonation, 10 stacks (bosses 4) | 03 §11 | same | register AC-121: the page now agrees with the spec |
| 31 | Damage over time: coefficients 0.35 and 0.5, element bonus of the own element, faction twice | 00 E-13 | same | – |
| 32 | Ticks × (1 + status duration) | 03 E-3.1, CD-06 | differs | the spec floors the number of ticks (`W:Lasting_Sting`), so +50 % on 6 ticks is 9 in both, +30 % is 7 instead of 7.8 |
| 33 | Share of each status = damage type / total damage; DoT on weak points × WP × (1 + bonus) | 02 E-2.13; 02 EC-02-46 | differs | the spec takes the shares after rounding (D-024, UNVERIFIED): Stahlta Auto in build 2, Slash 28.33 % against 28.42 %. The weak-point form contradicts row 17 of the same page |
| 34 | Lifetime damage = shots of magazine and reserve | – | not in the spec | recorded as a decision, 06 EC-06-35 |

**The other direction: what the spec's direct-hit and damage-over-time pipeline has and the page does not.** The page says of itself
that armor, damage reduction, faction, body parts, critical hits and stealth "are ignored in this article", and asks in its header for
"a more nuanced look at damage when accounting for status chance and status effects". It is therefore not enough to compute either
gun with mods and arcanes.

| Stage of the spec | Where | What the page has | Matters for these guns |
|---|---|---|---|
| Condition Overload type bonuses, adding or multiplying per attack | 00 E-11, 04 §2 | one sentence and a link | **yes, the largest factor**: × 3.40 on Stahlta |
| Multipliers that an adding CO term skips (Primary Compression, Eclipse ...) | 00 G_F, 04 §3.1 | nothing | **yes**: Acceltra impact 452 against 652 |
| Independent multipliers (Primed Chamber, Synth Charge, beam ramp, sniper combo ...) | 00 G, 04 §3.2 | nothing | none of these fits these two rifles: Synth Charge is a pistol mod (`D:Mods`, Type "Pistol") |
| Faction bonus on the direct hit | 00 F, 01 §4.15 | excluded in the introduction; used in the DoT part | with a bane mod |
| Kuva, Tenet, Coda and Incarnon additions to base damage | 00 E-1 | nothing | no |
| Crit tiers from enemy parts, head-crit factor, stealth | 02 | nothing | head hits |
| Multishot minimum and Acuity lock; one crit and status roll per projectile | 00 E-10 | total per shot only | Primary Acuity |
| Target debuffs: Viral, Magnetic, Corrosive, Heat strip, Cold, Puncture | 00 E-12, 03 | nothing (its own to-do note) | yes, in any status build |
| Status stacks, caps and durations; forced procs | 02, 03 | nothing | forced Impact on both guns |
| Vulnerability, enemy damage reduction, attenuation, overguard, shield gate | 05 | nothing | by enemy |
| Falloff, travel time, explosion delay, number of children per shot | 06 | nothing | explosions |
| Ammo efficiency and ammo debt | 06 E-6.7, E-6.8 | nothing | yes, with Primary Compression |
| Extra hits (Xata's Whisper, Toxic Lash) | 00 E-14 | nothing | with those buffs |

## 3. Stahlta: full record

Assault rifle with a charged second fire mode; both modes draw from one magazine. `D:Stahlta`: magazine 40, reserve 300, reload
1.4 s, no Incarnon form, riven disposition 1.2.

### 3.1 Attacks

| Attack | Hits as | Base damage | Crit | Status | Rate | Ammo | Range and falloff | Source |
|---|---|---|---|---|---|---|---|---|
| Auto | projectile, 120 m/s | 52 (Impact 7.28, Puncture 16.64, Slash 28.08) | 24 %, 1.8× | 22 % | 6.0 /s, automatic | 1 | no falloff listed; punch through 1.2 m | `D:Stahlta` attack 1 |
| Alt-Fire, direct hit | projectile, 300 m/s | 600 (Impact 120, Puncture 180, Slash 300) | 40 %, 3.0× | 32 %, plus one forced Impact | charge 1.6 s, fire rate 0.667: one shot every 3.10 s | 20 | no punch through; "limited range of 400m" | attack 2; `W:Stahlta` §Characteristics |
| Alt-Fire, explosion | radial, 0.36 s after the impact | 1,200 Radiation | 40 %, 3.0× | 50 % | with the direct hit | – | radius 7.2 m, 100 % at the centre to 30 % at the edge | attack 3; same page |

Other mechanics stated on the page: the charge is automatic ("does not need to be held down"); direct hit and explosion "apply
status separately"; the explosion needs no line of sight, "has a headshot multiplier of 1x and cannot trigger headshot
conditions", and "can benefit from Firestorm"; "Despite what the in-game UI says, the Alt-Fire AoE status chance is **50%**".

### 3.2 Which bonus applies to which attack, and how

"Adds" = added inside the bucket named; "multiplies" = a factor of its own.

| Bonus | Auto | Alt-Fire, direct hit | Alt-Fire, explosion | Bucket in the spec | Source | Evidence |
|---|---|---|---|---|---|---|
| Base-damage mods (Serration +165 %) | yes | yes | yes | A; adds with the other members of A | `W:Damage/Calculation` §Total Damage | stated |
| **Galvanized Aptitude**, +40 % per stack and status type, 2 stacks | **multiplies**, base 52 | **multiplies**, base 600 | **does not apply** | C: factor (1 + C) beside (1 + A) | CO catalogue: "Stahlta, Auto, Projectile, Multiplying, 52, 52, 100%" and "Alt-Fire, Projectile, Multiplying, 600, 600, 100%"; `W:Stahlta` §Known Bugs: "Galvanized Aptitude is multiplicative to base damage sources on direct hits in both firing modes"; Testing page: tested, Multiplicative. Explosion: CO page, "Projectile Explosion Radius" does not apply CO; Update 30.9: "This mod never worked on AoE" | **tested** (direct hits); stated (explosion) |
| **Primary Compression**, rank 5, aiming | none | **multiplies** × 6.76 | **multiplies** × 6.76 | G_F: a factor of its own | `W:Primary_Compression` table: "Stahlta, Alt-Fire + AoE, 100%, Multiplicative, Snapshot, 7.2 m, +576%"; Update 45: "fixed Primary Compression not applying on weapons with an area of effect Alt-Fire (ex: Stahlta and Tenet Tetra)" | alt-fire: **stated** (patch note and table; the row was changed on 2026-12-09 with the comment "short retest post u45 release", which does not say whether this gun was retested, see R2-CS-06); auto: assumed (no row) |
| Primary Compression, ammo efficiency 5.5 % per metre lost | none | 31.68 %: 20 becomes 13.664 rounds | – | 06 ΣAE (AC-07) | "Ammo Efficiency is always granted based on radius lost" | stated; auto assumed |
| Primary Compression, radius | – | – | 7.2 m becomes 1.44 m | falloff range | "reduces the explosion radius ... by 80% while aiming" | stated |
| Primary Merciless (12 × 30 %), Deadhead, Dexterity (up to +360 % each); Plated Round (+212 % on a magazine of 40) | yes | yes | yes | A; adds with Serration | each arcane's page: "stacks additively with other damage mods like Serration" (Plated Round: "additive to base damage sources") | stated; that it reaches explosions follows from A |
| Primary Frostbite, Primary Blight | yes | yes | yes | crit damage and multishot; add with the mods | arcane pages | stated (the bonuses); assumed (that they add with the mods: neither page says it) |
| Multishot | own projectile, own rolls | own projectile | one explosion per projectile | ST-1 count, E-10, E-6.24 | `W:Multishot`: "each projectile has an independent chance"; explosion per projectile: 06 §9.2 marks it "implied, UNVERIFIED" | stated; explosion assumed |
| Crit chance and crit damage mods | yes | yes | yes, own roll | E-4, E-5 | `W:Damage/Calculation` | stated |
| Elemental mods | yes | yes | yes; Radiation is already combined, so a new element stays separate | E in ST-2 | same page, §Quantization | stated |
| Physical mods | yes | yes | no: the explosion has no physical damage | P in ST-2 | `W:Calculating_Bonuses` L225 | stated |
| Status chance | yes | yes, forced Impact on top | yes, base 50 % | E-8, E-9 | `D:Stahlta`, `W:Stahlta` | stated |
| Internal Bleeding on Impact procs | 35 % | 35 % or **70 %** | no Impact | 02 E-2.15 (70 %: the attack's own rate, 0.667) | `W:Internal_Bleeding`: listed "(alt-fire direct hit)"; "This chance is doubled when the weapon's fire rate is below 2.5" | stated; which of the gun's two fire rates counts is not said: UNVERIFIED |
| Hunter Munitions, 30 % per crit | yes | yes | yes, a separate roll | 02 E-2.15 | "On direct hit, AoE weapons can potentially trigger Hunter Munitions twice" | stated |
| Faction mods (×1.55) | multiplies | multiplies | multiplies | F | `W:Damage/Calculation` §Quantization | stated |
| Headshot and weak-point bonuses | yes | yes | never | ST-6 | `W:Damage/Calculation`: "AoE damage also cannot headshot"; Update 32: "Explosive projectiles themselves can still land headshots". Stahlta is not on the list of 1×-headshot weapons | stated (explosion); assumed (direct hits) |
| Punch through | 1.2 m innate; more targets, not more damage on one | 0 | none | none | `D:Stahlta`, `W:Punch_Through` | stated. What the explosive bolt does with a punch-through mod: UNVERIFIED |
| Firestorm +24 %, Primed +44 % | none | none | larger radius; raises Compression to +829 % | ΣRadius | `W:Stahlta`; Compression table | stated |
| Galvanized Aptitude, unconditional +80 % status chance (added by verifier) | yes | yes | yes | E-8 | `D:Mods`: "+80% Status Chance" above the on-kill part | stated; that it reaches the explosion is assumed (the AoE exclusion is stated for the damage part) |

### 3.3 How sure we are about the multiplying Aptitude

Three wiki places agree: the CO catalogue (rows in the page since its first version, 2023-07-29, with the same values as today), the weapon page
(added 2026-01-10, edit comment "Based on a comment by ArbitraryMary", the author of one of the test lists the CO page cites), and the
Testing checklist. They are **not three independent tests**: the checklist's "Multiplicative" column was added on 2026-12-22 by the main editor of the
catalogue, and all three can go back to the same community lists. The first two name the two attacks, the checklist only the gun; no page
shows the damage numbers that were read. The checklist also gives the gun's types as "Hitscan/Projectile/AoE", while `D:Stahlta` has both
fire modes as projectiles. This is the best-supported exotic rule of
either gun. Test CS-T01 checks it with one number, 578 against 324.

**The "odd multipliers" of the Stahlta, in one line:** the charged direct hit is base × (1 + base damage) × (1 + Aptitude) ×
(1 + Compression) × crit × faction: three separate damage factors where an ordinary rifle has one. In build 3 they are 2.65 × 3.40 ×
6.76 = **60.9 times** the base damage before crit and multishot. If Aptitude and Compression both simply added to Serration, it would be 1 + 1.65 +
2.4 + 5.76 = 10.8 times.

- Verification: corrected (2026-12-28): stat rows of 3.1 compared field by field with `D:Stahlta` (0 differences); every row of 3.2 checked at its source: one row
removed (Synth Charge), one added, two evidence levels lowered. Dates and authors from the edit histories.

## 4. Acceltra: full record

Automatic micro-rocket launcher. `D:Acceltra`: magazine 48, reserve 96, reload 2.0 s, no Incarnon form, disposition 1.2.

### 4.1 Attacks

| Attack | Hits as | Base damage | Crit | Status | Rate | Ammo | Range and falloff | Source |
|---|---|---|---|---|---|---|---|---|
| Rocket Impact | projectile, 70 m/s | 35 Impact | 32 %, 2.8× | 6 %, plus one forced Impact | 12 /s, automatic | 1 | no falloff listed; no punch through | `D:Acceltra` attack 1 |
| Rocket Explosion | radial | 44 (Puncture 35.2, Slash 8.8) | 32 %, 2.8× | 6 % | with the impact | – | radius 4 m, 100 % to 50 % at the edge | attack 2 |
| *Acceltra Prime*, Rocket Impact | projectile | 44 Impact | 34 %, 3.0× | 18 %, forced Impact | 10 /s | 1 | – | `D:Acceltra Prime` |
| *Acceltra Prime*, Rocket Explosion | radial | 53 (Puncture 42.4, Slash 10.6) | 34 %, 3.0× | 18 % | – | – | 5 m, to 50 % | same |

Other mechanics stated on the page: rockets "have a minimum arming distance of 7 meters, meaning that they will not explode if they
make contact with objects or enemies within that range"; arming distance is unaffected by projectile speed; impact and explosion
"apply status separately"; sprinting gives +25 % reload speed (+50 % with Gauss); the explosion cannot headshot.

### 4.2 Which bonus applies to which attack, and how

| Bonus | Rocket Impact | Rocket Explosion | Bucket in the spec | Source | Evidence |
|---|---|---|---|---|---|
| Base-damage mods | yes | yes | A | `W:Damage/Calculation` | stated |
| **Galvanized Aptitude** | **adds**, on a base of **26** instead of 35 (74.3 %) | **does not apply** | C: + 26 × C beside base × (1 + A) | CO catalogue: "Acceltra, Rocket Impact, Projectile, Adding, 35, 26, 74.3%"; Testing page: tested, Additive. Explosion: as for Stahlta | **tested** (impact); stated (explosion) |
| **Primary Compression**, rank 5, aiming | **multiplies** × 4.20, but **not the Aptitude part** | **multiplies** × 4.20 | G_F | table: "Acceltra (Prime), Primary Fire + AoE, 100%, Multiplicative, Snapshot, 4.0 m (5.0 m), +320% (+400%)"; CO page §Math lists "Primary Compression on projectile weapons" among the effects "ignored with Additive Stacking CO-like bonuses" | stated: the row read "Untested" until 2026-06-26 and "100%, Multiplies" from 2026-06-27 (edit comment "updated"); no reading shown. The omission is stated |
| Compression, ammo efficiency | 17.6 %: 0.824 rounds per rocket | – | 06 ΣAE | as above | stated |
| Compression, radius | – | 4.0 m becomes 0.8 m | falloff range | as above | stated |
| Damage arcanes (Merciless, Deadhead, Dexterity, Plated Round) | yes | yes | A | arcane pages | stated |
| Primary Frostbite, Primary Blight | yes | yes | crit damage, multishot | arcane pages | stated (the bonuses); assumed (that they add with the mods) |
| Multishot | one more rocket with its own rolls | one explosion per rocket | E-10, E-6.24 | `W:Multishot` | stated; explosion assumed |
| Crit chance, crit damage | yes | yes, own roll | E-4, E-5 | – | stated |
| Elemental mods | yes | yes | E in ST-2 | – | stated |
| Physical mods | Impact only | Puncture, Slash | P in ST-2 | `W:Calculating_Bonuses` L225 | stated |
| Status chance | yes, forced Impact on top | yes | E-8, E-9 | `D:Acceltra` | stated |
| Internal Bleeding | 35 % on the forced Impact of every rocket | no Impact | 02 E-2.15 | listed on `W:Internal_Bleeding` | stated |
| Hunter Munitions | yes | yes, separate roll | 02 E-2.15 | `W:Acceltra` §Tips recommends it | stated |
| Faction mods | multiplies | multiplies | F | – | stated |
| Headshots | yes | never | ST-6 | Update 32 note on `W:Acceltra`; not on the 1× list | stated (explosion); assumed (impact) |
| Punch through | none in the data | none | none | `D:Acceltra` | stated. With a punch-through mod: UNVERIFIED |
| Firestorm, Primed Firestorm | none | radius; Compression +460.8 % with Primed | ΣRadius | Compression table | stated |

### 4.3 How sure we are about the 26

The behaviour (adds) is marked tested; the **base is less certain than the table looks**. The row "26 of 35" was entered on 2025-05-22 by
ArbitraryMary, without an edit comment. (added by verifier) From 2023-07-29 until that edit the page had two rows instead: "Blue Rocket, 35, 28, 80%,
Adds" and "Red Rocket, 28, 28, 100%, Multiplies", with the note "For some reason CO-bonus uses the "Red Rocket" damage value". The edit
replaced both; no page says why, or whether a game change or a better reading was behind it. Test CS-T03 tells 26 from 28 (155 against 160).

The CO trivia page offers an explanation, in a section the wiki itself marks as **speculation**: CO reads a second, hidden damage value of the
projectile. It says Update 31.1 fixed this, "but other CO-bonus issues still exist". The Prime version has the behaviour "Additive" on the
Testing page, but **no ratio was ever recorded for it**. Three readings are open for the Prime: its own 44, the same share (32.7), or the same
hidden 26 (test CS-T14).

The Acceltra is also the counter-example to a simple rule: it **is** a projectile weapon, and Aptitude works on its direct hit, but by
adding, not by multiplying.

- Verification: corrected (2026-12-28): 4.1 compared with `D:Acceltra` and `D:Acceltra Prime` (0 differences); 4.2 checked at the sources; the history of the row
rebuilt by bisection over the 210 revisions of the CO page.

## 5. The calculation, twice

### 5.1 Builds, targets and the two methods

| Build | Content (max rank) | Sums |
|---|---|---|
| 1 | no mods | – |
| 2 | Serration +165 %, Split Chamber +90 %, Point Strike +150 %, Vital Sense +120 %, Stormbringer +90 % Electricity (`D:Mods`) | A = 1.65, multishot 1.9, crit chance × 2.5, crit damage × 2.2 |
| 3 | build 2, Galvanized Aptitude with 2 kill stacks, Primary Compression rank 5 while aiming; target already carries Impact, Slash and Electricity | C = 0.40 × 2 × 3 = 2.4; Compression 1 + 0.8 × radius |

The three statuses were chosen because none of them changes direct damage. The count stays at 3 on purpose: a Puncture proc of the
gun itself would add a fourth type (C = 3.2) and 5 % crit chance per stack.

| Target | Why | Base | At level 100 |
|---|---|---|---|
| Charger (Infested) | no armor; the enemy of the page's own quantization example; its head is 1×, so aim does not matter | health 80, level 1 | health 35,298; Slash and Heat × 1.5 |
| Lancer (Grineer) | armored; the enemy of 00 §3.8 | health 100, armor 100, level 1 | health 29,449; armor 1,355; DR 63.7574 %; Impact and Corrosive × 1.5 |

Hits land on the body, the explosion at its centre (falloff 1). The rockets have travelled more than 7 m.

**Page method:** §Quantization for each type, §Unarmored or §Armored Enemies as printed, §Average Shot, §Effective Fire Rate, §Number of
Shots Per Magazine, §Average Sustained DPS. The page has no formula for Aptitude or Compression, so in build 3 the formulas of the pages
it points to are used: `W:Condition_Overload_(Mechanic)` §Math and `W:Primary_Compression`; ammo cost from `W:Ammo`. **Spec method:** 00
E-1 to E-12, 06 E-6.11 (schedule), 04 §3.1.

### 5.2 Step by step up to the enemy

**Stahlta Auto** (listed: IMP 7.28, PUN 16.64, SLA 28.08; crit 24 %, 1.8x)

| Step | Bucket of the spec | Build 1 | Build 2 | Build 3 |
|---|---|---|---|---|
| Base damage B' | ST-1 | 52 | 52 | 52 |
| × (1 + base-damage mods) = Y0 | A | 52 × 1 = 52 | 52 × 2.65 = 137.80 | 137.80 |
| Galvanized Aptitude, C = 0.4 × 2 × 3 = 2.4 | C | – | – | 137.80 × (1 + 2.4) = 468.52 |
| Primary Compression | G_F | – | – | does not apply |
| Scalar Y | E-11 | 52.00 | 137.80 | **468.52** |
| Shares of base r_t | ST-2 | IMP 0.14, PUN 0.32, SLA 0.54 | IMP 0.14, PUN 0.32, SLA 0.54, ELE 0.9 | as build 2 |
| Rounded to 32nds | ST-3 | IMP 4, PUN 10, SLA 17 | IMP 4, PUN 10, SLA 17, ELE 29 | as build 2 |
| Sum of rounded shares (unrounded) | ST-3 | 0.96875 (1) | 1.875 (1.9) | as build 2 |
| Weapon-side hit, no crit | ST-5 | 50.38 | 258.37 | 878.47 |
| Crit chance | E-5 | 24 % | 60 % | 60 % |
| Crit multiplier, page | – | 1.8 | 3.96 | as build 2 |
| Crit multiplier, spec | E-4 | 1.797314 | 1.797314 × 2.2 = 3.954090 | as build 2 |
| Average crit factor, page / spec | E-6 | 1.192000 / 1.191355 | 2.776000 / 2.772454 | as build 2 |
| Multishot | E-10 | 1 | 1.9 | 1.9 |

**Stahlta Alt-Fire, direct hit** (listed: IMP 120, PUN 180, SLA 300; crit 40 %, 3x)

| Step | Bucket of the spec | Build 1 | Build 2 | Build 3 |
|---|---|---|---|---|
| Base damage B' | ST-1 | 600 | 600 | 600 |
| × (1 + base-damage mods) = Y0 | A | 600 × 1 = 600 | 600 × 2.65 = 1,590.00 | 1,590.00 |
| Galvanized Aptitude, C = 0.4 × 2 × 3 = 2.4 | C | – | – | 1,590.00 × (1 + 2.4) = 5,406.00 |
| Primary Compression | G_F | – | – | 1 + 0.8 × 7.2 × 1.00 = 6.76; 5,406.00 × 6.76 = 36,544.56 |
| Scalar Y | E-11 | 600.00 | 1,590.00 | **36,544.56** |
| Shares of base r_t | ST-2 | IMP 0.2, PUN 0.3, SLA 0.5 | IMP 0.2, PUN 0.3, SLA 0.5, ELE 0.9 | as build 2 |
| Rounded to 32nds | ST-3 | IMP 6, PUN 10, SLA 16 | IMP 6, PUN 10, SLA 16, ELE 29 | as build 2 |
| Sum of rounded shares (unrounded) | ST-3 | 1 (1) | 1.90625 (1.9) | as build 2 |
| Weapon-side hit, no crit | ST-5 | 600.00 | 3,030.94 | 69,663.07 |
| Crit chance | E-5 | 40 % | 100 % | 100 % |
| Crit multiplier, page | – | 3 | 6.6 | as build 2 |
| Crit multiplier, spec | E-4 | 3.000733 | 3.000733 × 2.2 = 6.601612 | as build 2 |
| Average crit factor, page / spec | E-6 | 1.800000 / 1.800293 | 6.600000 / 6.601612 | as build 2 |
| Multishot | E-10 | 1 | 1.9 | 1.9 |

**Stahlta Alt-Fire, explosion** (listed: RAD 1200; crit 40 %, 3x)

| Step | Bucket of the spec | Build 1 | Build 2 | Build 3 |
|---|---|---|---|---|
| Base damage B' | ST-1 | 1200 | 1200 | 1200 |
| × (1 + base-damage mods) = Y0 | A | 1200 × 1 = 1200 | 1200 × 2.65 = 3,180.00 | 3,180.00 |
| Galvanized Aptitude, C = 0.4 × 2 × 3 = 2.4 | C | – | – | does not apply |
| Primary Compression | G_F | – | – | 1 + 0.8 × 7.2 × 1.00 = 6.76; 3,180.00 × 6.76 = 21,496.80 |
| Scalar Y | E-11 | 1,200.00 | 3,180.00 | **21,496.80** |
| Shares of base r_t | ST-2 | RAD 1 | RAD 1, ELE 0.9 | as build 2 |
| Rounded to 32nds | ST-3 | RAD 32 | RAD 32, ELE 29 | as build 2 |
| Sum of rounded shares (unrounded) | ST-3 | 1 (1) | 1.90625 (1.9) | as build 2 |
| Weapon-side hit, no crit | ST-5 | 1,200.00 | 6,061.88 | 40,978.28 |
| Crit chance | E-5 | 40 % | 100 % | 100 % |
| Crit multiplier, page | – | 3 | 6.6 | as build 2 |
| Crit multiplier, spec | E-4 | 3.000733 | 3.000733 × 2.2 = 6.601612 | as build 2 |
| Average crit factor, page / spec | E-6 | 1.800000 / 1.800293 | 6.600000 / 6.601612 | as build 2 |
| Multishot | E-10 | 1 | 1.9 | 1.9 |

**Acceltra Rocket Impact** (listed: IMP 35; crit 32 %, 2.8x)

| Step | Bucket of the spec | Build 1 | Build 2 | Build 3 |
|---|---|---|---|---|
| Base damage B' | ST-1 | 35 | 35 | 35 |
| × (1 + base-damage mods) = Y0 | A | 35 × 1 = 35 | 35 × 2.65 = 92.75 | 92.75 |
| Galvanized Aptitude, C = 0.4 × 2 × 3 = 2.4 | C | – | – | added last: + 26 × 2.4 = 62.40 |
| Primary Compression | G_F | – | – | 1 + 0.8 × 4 × 1.00 = 4.2; 92.75 × 4.2 = 389.55 |
| Scalar Y | E-11 | 35.00 | 92.75 | 92.75 × 4.2 + 62.40 = **451.95** |
| Shares of base r_t | ST-2 | IMP 1 | IMP 1, ELE 0.9 | as build 2 |
| Rounded to 32nds | ST-3 | IMP 32 | IMP 32, ELE 29 | as build 2 |
| Sum of rounded shares (unrounded) | ST-3 | 1 (1) | 1.90625 (1.9) | as build 2 |
| Weapon-side hit, no crit | ST-5 | 35.00 | 176.80 | 861.53 |
| Crit chance | E-5 | 32 % | 80 % | 80 % |
| Crit multiplier, page | – | 2.8 | 6.16 | as build 2 |
| Crit multiplier, spec | E-4 | 2.797558 | 2.797558 × 2.2 = 6.154628 | as build 2 |
| Average crit factor, page / spec | E-6 | 1.576000 / 1.575219 | 5.128000 / 5.123702 | as build 2 |
| Multishot | E-10 | 1 | 1.9 | 1.9 |

**Acceltra Rocket Explosion** (listed: PUN 35.2, SLA 8.8; crit 32 %, 2.8x)

| Step | Bucket of the spec | Build 1 | Build 2 | Build 3 |
|---|---|---|---|---|
| Base damage B' | ST-1 | 44 | 44 | 44 |
| × (1 + base-damage mods) = Y0 | A | 44 × 1 = 44 | 44 × 2.65 = 116.60 | 116.60 |
| Galvanized Aptitude, C = 0.4 × 2 × 3 = 2.4 | C | – | – | does not apply |
| Primary Compression | G_F | – | – | 1 + 0.8 × 4 × 1.00 = 4.2; 116.60 × 4.2 = 489.72 |
| Scalar Y | E-11 | 44.00 | 116.60 | **489.72** |
| Shares of base r_t | ST-2 | PUN 0.8, SLA 0.2 | PUN 0.8, SLA 0.2, ELE 0.9 | as build 2 |
| Rounded to 32nds | ST-3 | PUN 26, SLA 6 | PUN 26, SLA 6, ELE 29 | as build 2 |
| Sum of rounded shares (unrounded) | ST-3 | 1 (1) | 1.90625 (1.9) | as build 2 |
| Weapon-side hit, no crit | ST-5 | 44.00 | 222.27 | 933.53 |
| Crit chance | E-5 | 32 % | 80 % | 80 % |
| Crit multiplier, page | – | 2.8 | 6.16 | as build 2 |
| Crit multiplier, spec | E-4 | 2.797558 | 2.797558 × 2.2 = 6.154628 | as build 2 |
| Average crit factor, page / spec | E-6 | 1.576000 / 1.575219 | 5.128000 / 5.123702 | as build 2 |
| Multishot | E-10 | 1 | 1.9 | 1.9 |

### 5.3 One case written out: Stahlta Alt-Fire, direct hit, build 3, against the Lancer (spec)

1. Base 600 × 2.65 = 1,590.
2. Aptitude multiplies: 1,590 × 3.4 = 5,406.
3. Compression multiplies: 0.8 × 7.2 m = 5.76 m lost, + 576 %: 5,406 × 6.76 = 36,544.56.
4. Types in 32nds: Impact 6, Puncture 10, Slash 16, Electricity 29. One 32nd is 36,544.56 / 32 = 1,142.02.
5. Impact 6 × 1,142.02 × 1.5 (Grineer) × 0.362426 (armor) = 3,725.08; Puncture 10 × 1,142.02 × 0.362426 = 4,138.97; Slash 6,622.36;
   Electricity 12,003.02. Sum 26,489.43.
6. Crit chance 40 % × 2.5 = 100 %: every hit is a yellow crit, × 6.601612 = **174,872.95**.
7. Two projectiles in 9 of 10 shots: × 1.9 = 332,258.60 per shot; the explosions add 186,284.70: 518,543.30 per trigger pull.

### 5.4 Results per hit

These are the numbers of one projectile, before the display rounds them. A star marks a non-critical number that cannot occur
because the crit chance is 100 %.

**Charger, level 100 (Infested, no armor; Slash × 1.5)**

| Attack | Build | No crit, page | No crit, spec | Crit, page | Crit, spec | Average hit, page | Average hit, spec | Spec / page |
|---|---|---|---|---|---|---|---|---|
| Stahlta Auto | 1 | 64.19 | 64.19 | 115.54 | 115.37 | 76.51 | 76.47 | 0.9995 |
| Stahlta Auto | 2 | 294.98 | 294.98 | 1,168.11 | 1,166.37 | 818.86 | 817.81 | 0.9987 |
| Stahlta Auto | 3 | 1,002.93 | 1,002.93 | 3,971.59 | 3,965.66 | 2,784.12 | 2,780.57 | 0.9987 |
| Stahlta Alt-Fire, direct hit | 1 | 750.00 | 750.00 | 2,250.00 | 2,250.55 | 1,350.00 | 1,350.22 | 1.0002 |
| Stahlta Alt-Fire, direct hit | 2 | 3,428.44* | 3,428.44* | 22,627.69 | 22,633.21 | 22,627.69 | 22,633.21 | 1.0002 |
| Stahlta Alt-Fire, direct hit | 3 | 78,799.21* | 78,799.21* | 520,074.77 | 520,201.78 | 520,074.77 | 520,201.78 | 1.0002 |
| Stahlta Alt-Fire, explosion | 1 | 1,200.00 | 1,200.00 | 3,600.00 | 3,600.88 | 2,160.00 | 2,160.35 | 1.0002 |
| Stahlta Alt-Fire, explosion | 2 | 6,061.88* | 6,061.88* | 40,008.38 | 40,018.15 | 40,008.38 | 40,018.15 | 1.0002 |
| Stahlta Alt-Fire, explosion | 3 | 40,978.28* | 40,978.28* | 270,456.62 | 270,522.67 | 270,456.62 | 270,522.67 | 1.0002 |
| Acceltra Rocket Impact | 1 | 35.00 | 35.00 | 98.00 | 97.91 | 55.16 | 55.13 | 0.9995 |
| Acceltra Rocket Impact | 2 | 176.80 | 176.80 | 1,089.12 | 1,088.17 | 906.65 | 905.89 | 0.9992 |
| Acceltra Rocket Impact | 3 | 861.53 | 861.53 | 5,307.02 | 5,302.39 | 4,417.92 | 4,414.22 | 0.9992 |
| Acceltra Rocket Explosion | 1 | 48.12 | 48.12 | 134.75 | 134.63 | 75.84 | 75.81 | 0.9995 |
| Acceltra Rocket Explosion | 2 | 233.20 | 233.20 | 1,436.51 | 1,435.26 | 1,195.85 | 1,194.85 | 0.9992 |
| Acceltra Rocket Explosion | 3 | 979.44 | 979.44 | 6,033.35 | 6,028.09 | 5,022.57 | 5,018.36 | 0.9992 |

**Lancer, level 100 (Grineer, armor 1355, 1 − DR = 0.362426; Impact × 1.5)**

| Attack | Build | No crit, page | No crit, spec | Crit, page | Crit, spec | Average hit, page | Average hit, spec | Spec / page |
|---|---|---|---|---|---|---|---|---|
| Stahlta Auto | 1 | 18.26 | 19.44 | 32.86 | 34.93 | 21.76 | 23.15 | 1.0639 |
| Stahlta Auto | 2 | 93.64 | 96.76 | 370.82 | 382.61 | 259.95 | 268.27 | 1.0320 |
| Stahlta Auto | 3 | 318.38 | 329.00 | 1,260.80 | 1,300.88 | 883.83 | 912.12 | 1.0320 |
| Stahlta Alt-Fire, direct hit | 1 | 217.46 | 237.84 | 652.37 | 713.70 | 391.42 | 428.19 | 1.0939 |
| Stahlta Alt-Fire, direct hit | 2 | 1,098.49* | 1,152.52* | 7,250.05 | 7,608.46 | 7,250.05 | 7,608.46 | 1.0494 |
| Stahlta Alt-Fire, direct hit | 3 | 25,247.74* | 26,489.43* | 166,635.08 | 174,872.95 | 166,635.08 | 174,872.95 | 1.0494 |
| Stahlta Alt-Fire, explosion | 1 | 434.91 | 434.91 | 1,304.74 | 1,305.05 | 782.84 | 782.97 | 1.0002 |
| Stahlta Alt-Fire, explosion | 2 | 2,196.98* | 2,196.98* | 14,500.09 | 14,503.64 | 14,500.09 | 14,503.64 | 1.0002 |
| Stahlta Alt-Fire, explosion | 3 | 14,851.61* | 14,851.61* | 98,020.64 | 98,044.58 | 98,020.64 | 98,044.58 | 1.0002 |
| Acceltra Rocket Impact | 1 | 12.68 | 19.03 | 35.52 | 53.23 | 19.99 | 29.97 | 1.4993 |
| Acceltra Rocket Impact | 2 | 64.08 | 80.89 | 394.72 | 497.82 | 328.60 | 414.44 | 1.2612 |
| Acceltra Rocket Impact | 3 | 312.24 | 394.14 | 1,923.41 | 2,425.79 | 1,601.17 | 2,019.46 | 1.2612 |
| Acceltra Rocket Explosion | 1 | 15.95 | 15.95 | 44.65 | 44.61 | 25.13 | 25.12 | 0.9995 |
| Acceltra Rocket Explosion | 2 | 80.56 | 80.56 | 496.23 | 495.79 | 413.09 | 412.75 | 0.9992 |
| Acceltra Rocket Explosion | 3 | 338.34 | 338.34 | 2,084.15 | 2,082.33 | 1,734.98 | 1,733.53 | 0.9992 |

Per damage type, spec method, no crit:

| Attack | Build | Charger | Lancer |
|---|---|---|---|
| Stahlta Auto | 1 | IMP 6.50, PUN 16.25, SLA 41.44 | IMP 3.53, PUN 5.89, SLA 10.01 |
| Stahlta Auto | 2 | IMP 17.22, PUN 43.06, SLA 109.81, ELE 124.88 | IMP 9.36, PUN 15.61, SLA 26.53, ELE 45.26 |
| Stahlta Auto | 3 | IMP 58.56, PUN 146.41, SLA 373.35, ELE 424.60 | IMP 31.84, PUN 53.06, SLA 90.21, ELE 153.88 |
| Stahlta Alt-Fire, direct hit | 1 | IMP 112.50, PUN 187.50, SLA 450.00 | IMP 61.16, PUN 67.95, SLA 108.73 |
| Stahlta Alt-Fire, direct hit | 2 | IMP 298.12, PUN 496.88, SLA 1,192.50, ELE 1,440.94 | IMP 162.07, PUN 180.08, SLA 288.13, ELE 522.23 |
| Stahlta Alt-Fire, direct hit | 3 | IMP 6,852.11, PUN 11,420.18, SLA 27,408.42, ELE 33,118.51 | IMP 3,725.08, PUN 4,138.97, SLA 6,622.36, ELE 12,003.02 |
| Stahlta Alt-Fire, explosion | 1 | RAD 1,200.00 | RAD 434.91 |
| Stahlta Alt-Fire, explosion | 2 | RAD 3,180.00, ELE 2,881.88 | RAD 1,152.52, ELE 1,044.47 |
| Stahlta Alt-Fire, explosion | 3 | RAD 21,496.80, ELE 19,481.48 | RAD 7,791.01, ELE 7,060.60 |
| Acceltra Rocket Impact | 1 | IMP 35.00 | IMP 19.03 |
| Acceltra Rocket Impact | 2 | IMP 92.75, ELE 84.05 | IMP 50.42, ELE 30.46 |
| Acceltra Rocket Impact | 3 | IMP 451.95, ELE 409.58 | IMP 245.70, ELE 148.44 |
| Acceltra Rocket Explosion | 1 | PUN 35.75, SLA 12.38 | PUN 12.96, SLA 2.99 |
| Acceltra Rocket Explosion | 2 | PUN 94.74, SLA 32.79, ELE 105.67 | PUN 34.34, SLA 7.92, ELE 38.30 |
| Acceltra Rocket Explosion | 3 | PUN 397.90, SLA 137.73, ELE 443.81 | PUN 144.21, SLA 33.28, ELE 160.85 |

DPS (all projectiles hit; no status damage; no sprinting for the Acceltra's reload). Fire rate: Auto 6 /s; Alt-Fire 1 / (1.6 + 1 / 0.667) =
0.322659 /s; Acceltra 12 /s.

| Attack | Build | Target | Shot, page | Shot, spec | Burst DPS, page | Burst DPS, spec | Shots per magazine, page / spec | Shooting share, page / spec | Sustained DPS, page | Sustained DPS, spec | Spec / page |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Stahlta Auto | 1 | Charger | 76.51 | 76.47 | 459 | 459 | 40.00 / 40.00 | 0.8264 / 0.8264 | 379 | 379 | 0.9995 |
| Stahlta Auto | 1 | Lancer | 21.76 | 23.15 | 131 | 139 | 40.00 / 40.00 | 0.8264 / 0.8264 | 108 | 115 | 1.0639 |
| Stahlta Auto | 2 | Charger | 1,555.83 | 1,553.85 | 9,335 | 9,323 | 40.00 / 40.00 | 0.8264 / 0.8264 | 7,715 | 7,705 | 0.9987 |
| Stahlta Auto | 2 | Lancer | 493.91 | 509.72 | 2,963 | 3,058 | 40.00 / 40.00 | 0.8264 / 0.8264 | 2,449 | 2,528 | 1.0320 |
| Stahlta Auto | 3 | Charger | 5,289.83 | 5,283.07 | 31,739 | 31,698 | 40.00 / 40.00 | 0.8264 / 0.8264 | 26,231 | 26,197 | 0.9987 |
| Stahlta Auto | 3 | Lancer | 1,679.28 | 1,733.04 | 10,076 | 10,398 | 40.00 / 40.00 | 0.8264 / 0.8264 | 8,327 | 8,594 | 1.0320 |
| Stahlta Alt-Fire, direct + explosion | 1 | Charger | 3,510.00 | 3,510.57 | 1,133 | 1,133 | 2.00 / 2.00 | 0.8158 / 0.8158 | 924 | 924 | 1.0002 |
| Stahlta Alt-Fire, direct + explosion | 1 | Lancer | 1,174.26 | 1,211.15 | 379 | 391 | 2.00 / 2.00 | 0.8158 / 0.8158 | 309 | 319 | 1.0314 |
| Stahlta Alt-Fire, direct + explosion | 2 | Charger | 119,008.52 | 119,037.58 | 38,399 | 38,409 | 2.00 / 2.00 | 0.8158 / 0.8158 | 31,324 | 31,332 | 1.0002 |
| Stahlta Alt-Fire, direct + explosion | 2 | Lancer | 41,325.27 | 42,012.99 | 13,334 | 13,556 | 2.00 / 2.00 | 0.8158 / 0.8158 | 10,877 | 11,058 | 1.0166 |
| Stahlta Alt-Fire, direct + explosion | 3 | Charger | 1,502,009.63 | 1,502,376.45 | 484,636 | 484,755 | 2.93 / 2.00 | 0.8663 / 0.8158 | 419,850 | 395,440 | 0.9419 |
| Stahlta Alt-Fire, direct + explosion | 3 | Lancer | 502,845.87 | 518,543.30 | 162,248 | 167,312 | 2.93 / 2.00 | 0.8663 / 0.8158 | 140,558 | 136,486 | 0.9710 |
| Acceltra, impact + explosion | 1 | Charger | 131.00 | 130.94 | 1,572 | 1,571 | 48.00 / 48.00 | 0.6667 / 0.6667 | 1,048 | 1,048 | 0.9995 |
| Acceltra, impact + explosion | 1 | Lancer | 45.12 | 55.09 | 541 | 661 | 48.00 / 48.00 | 0.6667 / 0.6667 | 361 | 441 | 1.2209 |
| Acceltra, impact + explosion | 2 | Charger | 3,994.76 | 3,991.41 | 47,937 | 47,897 | 48.00 / 48.00 | 0.6667 / 0.6667 | 31,958 | 31,931 | 0.9992 |
| Acceltra, impact + explosion | 2 | Lancer | 1,409.21 | 1,571.65 | 16,910 | 18,860 | 48.00 / 48.00 | 0.6667 / 0.6667 | 11,274 | 12,573 | 1.1153 |
| Acceltra, impact + explosion | 3 | Charger | 17,936.94 | 17,921.90 | 215,243 | 215,063 | 58.25 / 58.25 | 0.7082 / 0.7082 | 152,439 | 152,311 | 0.9992 |
| Acceltra, impact + explosion | 3 | Lancer | 6,338.70 | 7,130.68 | 76,064 | 85,568 | 58.25 / 58.25 | 0.7082 / 0.7082 | 53,870 | 60,601 | 1.1249 |

How much depends on the open rules (build 3, burst DPS, spec method):

| Reading | Charger | Lancer |
|---|---|---|
| Stahlta Auto, Aptitude multiplies (used above) | 31,698 | 10,398 |
| Stahlta Auto, Aptitude adds | 17,767 | 5,828 |
| Stahlta Alt-Fire, Aptitude multiplies (used above) | 484,755 | 167,312 |
| Stahlta Alt-Fire, Aptitude adds and Compression multiplies the sum (added by verifier) | 344,590 | 120,194 |
| Stahlta Alt-Fire, Aptitude adds and is skipped by Compression, as on the Acceltra | 272,208 | 95,862 |
| Acceltra, Aptitude adds with base 26 (used above) | 215,063 | 85,568 |
| Acceltra, Aptitude adds with base 28, the wiki's value until 2025-05-22 (added by verifier) | 216,132 | 86,057 |
| Acceltra, Aptitude adds with base 35 | 219,873 | 87,769 |
| Acceltra, Aptitude multiplies | 409,363 | 174,459 |
| Acceltra, Compression reaches only the explosion | 148,969 | 55,331 |

- Verification: confirmed (2026-12-28): sections 5.2 to 5.4 recomputed with a new script from the data-module values: 135 numbers of the step tables, 488 of the
result, per-type and DPS tables and 16 of the table above; 0 differ.

### 5.5 Reconciliation: every difference and its cause

The page method was written a second time, separately, straight from the page's text. With causes D1 and D2 removed it gives the spec's
non-critical, critical and average numbers in all 30 per-hit cases (largest relative difference below 1e-14); with D3 also removed the
18 DPS cases agree, because the remaining rate formulas are the same.

| Id | Cause | Where | Size | Who is right |
|---|---|---|---|---|
| D1 | The spec rounds the **base crit multiplier** to steps of 32 / 4095 (1.8 → 1.797314, 2.8 → 2.797558, 3.0 → 3.000733); the page's shot formulas do not | every crit and average | −0.15 % to +0.02 % on a crit and on the average | spec: `W:Critical_Hit` §Quantization, and the damage-over-time section of the same page. Test CS-T12. R2-CS-10 |
| D2 | The page's **armor formula leaves out the type modifier** | Lancer, attacks with Impact | Acceltra impact +50 % (build 1), +26 % (builds 2, 3); Stahlta direct hit +9.4 % / +4.9 %; Auto +6.4 % / +3.2 % | spec: a Grineer weakness to Impact would have no effect on armored Grineer otherwise, and `W:Damage_Reduction` §With Damage Type Modifiers multiplies armor and type modifier in a worked example (Puncture against Corpus health with 100 armor). Test CS-T13 is a check only. R2-CS-09 |
| D3 | **Shots per magazine** when the ammo cost does not divide the magazine: page 40 / 13.664 = 2.93, spec schedule 2 | Stahlta Alt-Fire, build 3 | −5.8 % sustained DPS | the schedule is better supported (`W:Quellor`: "Attempting to Alternate Fire with 49 ammo or less will cause the weapon to pause briefly, then reload"), **but the spec's own closed formula gives a third, impossible number**. Test CS-T10. R2-CS-01 |

(added by verifier) On D3 the wiki also speaks the other way: `W:Ammo` gives "Magazine / Modified Ammo Cost" with a count that switches between floor
and ceiling through ammo debt. Debt needs a last shot fired from between 0 and 1 rounds; here 12.67 rounds remain, so the same page also leads to 2 shots.

D1 and D2 are errors or simplifications of the page, not of the spec. D3 exposes an error of the spec.

A fourth difference lies inside the page itself: its arsenal formula ignores the rounding to 32nds. Unmodded, the Stahlta's automatic
fire shows 52 in the arsenal and deals 50.375 (−3.1 %) on a neutral target, because 4 + 10 + 17 = 31 of 32 parts.

| Arsenal total by the page's formula (one trigger pull, no crit) | Build 1 | Build 2 | Build 2 after rounding |
|---|---|---|---|
| Stahlta Auto | 52 | 497.46 | 490.91 |
| Stahlta Alt-Fire, direct hit | 600 | 5,739.90 | 5,758.78 |
| Stahlta Alt-Fire, explosion | 1,200 | 11,479.80 | 11,517.56 |
| Acceltra Rocket Impact | 35 | 334.83 | 335.93 |
| Acceltra Rocket Explosion | 44 | 420.93 | 422.31 |

- Verification: confirmed, D2 strengthened (2026-12-28): causes and sizes recomputed; arsenal table (15 numbers) recomputed, 0 differ.

### 5.6 One status check: damage over time of the Stahlta's automatic fire, build 2

Modded base damage 52 × 2.65 = 137.8, no faction bonus, no status damage, Charger. Slash ignores armor and has no type modifier as
a bleed; Electricity is neutral on Infested.

| Quantity | Page, "Avg DoT" formula | Page, tick formula | Spec E-13 | Spec with AC-18 |
|---|---|---|---|---|
| Slash tick, no crit | 0.35 × 137.8 = 48.23 | 0.35 × (137.8 + 1) = 48.58 | 48.58 | 48.58 |
| Slash tick, crit | 48.23 × 3.96 = 190.99 | 0.35 × (137.8 × 3.95409 + 1) = 191.06 | 191.06 | 191.06 |
| Electricity tick, no crit | 0.5 × 1.9 × 137.8 = 130.91 | 131.86 | 131.86 | 131.86 |
| Electricity tick, crit | 518.40 | 518.58 | 518.58 | 518.58 |
| Share of Slash / Electricity among procs | 28.42 % / 47.37 % | – | 28.33 % / 48.33 % | same |
| Status damage per second of fire (22 % status, 1.9 projectiles, 6 ticks) | 3,163.0 | – | 3,218.3 | same |

The spec is 1.7 % higher in total: +1.6 % because it takes the proc shares after rounding (00 D-024, marked UNVERIFIED), +0.3 % from
the "+1", −0.1 % from the crit rounding. The total gives each proc its own "+1"; projectiles that proc on the same pulse would share it.

- Verification: confirmed (2026-12-28): all four columns and the shares of the difference (+1.61 %, +0.26 %, −0.13 %) recomputed.

## 6. In-game tests

**Common setup.** Simulacrum, Charger (if it is not offered there, another unarmored enemy with the Infested type modifiers), any body part (a Charger's
head is 1×). Fire single shots. Read the **white** (non-critical) number unless the test says otherwise. "3 statuses" = Impact,
Puncture and Slash already on the target, put there by another weapon. The Acceltra and the Stahlta's automatic fire and charged direct hit deal
only these three types, so the count stays 3. **The Stahlta's explosion does not** (corrected by verifier): it deals Radiation with 50 % status chance,
so a second charged shot at the same target can meet 4 statuses (direct hit in CS-T02: 8,348 / 4,388 instead of 6,758 / 3,788; CS-T07: 56,429). Use a fresh
target for every charged shot, or check the status icons. Knockdown and Lifted also count as statuses (`W:Galvanized_Aptitude`), without an icon, so
do not knock the target down. Impact and Slash last 6 s, Puncture 10 s: shoot at once. Bleed ticks of the applied Slash show as extra, small numbers.
Take the ordinary Charger, not the Deimos Charger (another faction, without the Slash weakness). For Galvanized Aptitude first kill two enemies with the gun (2 stacks, 20 s). Expected numbers include the Charger's
Slash weakness and are rounded as the game shows them. Use level 100 or more; for the charged shots with Primary Compression use Steel Path
(88,246 health) so that the target survives both hits. If fewer statuses are up, use this table:

| Statuses on the target | Stahlta Auto: multiplies / adds | Stahlta direct hit: multiplies / adds | Acceltra impact: adds 26 / adds 28 / adds 35 / multiplies |
|---|---|---|---|
| 0 | 170 | 1,988 | 93 |
| 1 | 306 / 221 | 3,578 / 2,588 | 114 / 115 / 121 / 167 |
| 2 | 442 / 273 | 5,168 / 3,188 | 134 / 138 / 149 / 241 |
| 3 | **578 / 324** | **6,758 / 3,788** | **155 / 160 / 177 / 315** |

(with Serration and Galvanized Aptitude at 2 stacks only. Predictions that end in exactly .5, such as 6,757.5, 13,435.5 or 6,307.5, may show 1 lower.)

- Verification: corrected (2026-12-28): every number of this table and of the 15 tests recomputed, 0 wrong; the setup was wrong about the status count for charged shots, and the
reading "base 28" was missing in CS-T03, CS-T05, CS-T08 and CS-T14.

| Test | Question | Build and action | Expected number under each reading |
|---|---|---|---|
| **CS-T01** (first for the Stahlta) | Does Aptitude multiply or add on automatic fire? | Stahlta, Serration + Galvanized Aptitude (2 stacks), 3 statuses, one automatic shot | multiplies (wiki, spec): **578**; adds: **324**; no effect: 170 |
| CS-T02 | The same for the charged shot; does Aptitude reach the explosion? | same build, one charged shot | direct hit: multiplies 6,758; adds 3,788; none 1,988. Explosion: none (wiki, spec) **3,180**; adds 6,060; multiplies 10,812 |
| **CS-T03** (first for the Acceltra) | Does Aptitude add or multiply on the rocket impact, and on which base? | Acceltra, Serration + Galvanized Aptitude (2 stacks), 3 statuses, **from less than 7 m**, so that the rocket does not explode and only one number appears | adds on 26 (wiki, spec): **155**; adds on 28 (wiki until 2025-05-22): **160**; adds on 35: **177**; multiplies: **315**; multiplies on 26: 258; no effect: 93 |
| CS-T04 | Does Aptitude reach the Acceltra's explosion? | as CS-T03 from more than 7 m; read the second number | none (wiki, spec): **128**; adds: 243; multiplies: 434 |
| CS-T05 | Does a crit multiply the Aptitude part of an adding weapon? (00 OQ-001, IGT-01) | as CS-T03, read the yellow number | yes (spec): **434** (base 28: 447); no: 322 (base 28: 327) |
| CS-T06 | Does Compression work on the Stahlta's charged shot, on both hits, and does it multiply? | Stahlta, Serration + Primary Compression rank 5, no Aptitude, aimed charged shot | direct hit: multiplies (wiki, spec) **13,436**; adds 6,308; none 1,988. Explosion: multiplies **21,497**; adds 10,092; none 3,180 |
| CS-T07 | Do both bonuses multiply each other? | as CS-T06 plus Aptitude (2 stacks), 3 statuses; direct hit | all multiply (spec): **45,681**; Aptitude adds to Serration, Compression multiplies: 25,604; Aptitude and Compression add to each other: 18,206; Compression skips Aptitude: 15,236 |
| CS-T08 | On the Acceltra, does Compression skip the Aptitude part, and does the impact get Compression at all? | Acceltra, Serration + Aptitude (2 stacks) + Compression rank 5, 3 statuses, aimed, **less than 7 m** | Compression skips Aptitude (wiki, spec): **452** (base 28: 457); multiplies it too: 652; Compression adds: 267; impact gets no Compression: 155; everything multiplies: 1,324 |
| CS-T09 | Does Compression touch the Stahlta's **automatic** fire? | Serration + Compression, aimed automatic fire | no (spec, no source): **170**, 40 shots per magazine; yes: 1,150, or 58 to 59 shots |
| CS-T10 | How many charged shots does a magazine give when the cost does not divide it? | (a) Magazine Warp (+30 %: 52 rounds), no arcane; (b) no magazine mod, Compression rank 5, aimed | (a) 2 shots, reload with 12 rounds left (schedule); a third shot would support the page's 2.6. (b) counter 40, 27, 13, then reload after **2** shots (schedule); 3 shots support the page's 2.93 |
| CS-T11 | Does the fire-rate delay follow every charge? | unmodded Stahlta, hold the charged fire for three magazines, film it | page and spec: 3.10 s between shots, **7.60 s** per magazine and reload; charge time only: 4.60 s |
| CS-T12 | Rounding of damage types and of the crit multiplier | unmodded Stahlta, automatic fire | white: 1/32 steps (page, spec) **64**; no rounding 66; old 1/16 steps 67. Yellow: rounded crit multiplier (spec) **115**; exact 1.8: 116 |
| CS-T13 | Do armor and type modifier multiply? | unmodded Acceltra, less than 7 m, Lancer of level 100, body | multiply (spec): **19**; page formula as printed: 13. With Serration: 50 / 34 |
| CS-T14 | Base of Aptitude on the Acceltra **Prime** (replaces IGT-61, which lacks the third reading) | as CS-T03 with Acceltra Prime | own 44 (default of doc 10): **222**; 74.3 % of 44: 195; the same 26: 179 (28: 184); multiplies: 396 |
| CS-T15 | Control for the owner's rule: does Aptitude work on a **hitscan** gun? | Braton Prime, normal form, Serration + Aptitude (2 stacks), 3 statuses | adds (wiki, spec): **229**; no effect: 120; multiplies: 409 |

CS-T01, CS-T03 and CS-T15 together take a few minutes and test the rule the owner cares about most.

## 7. Findings

No finding here is critical. Severity as in the register: major = a wrong number on normal builds.

### R2-CS-01 Shots per magazine: the closed formula contradicts the schedule, and sustained DPS can exceed burst DPS
- Severity: major. Kind: flaw.
- Spec location: 06 E-6.27, E-6.29 (and the paragraph after E-6.28); 00 §2.4 `shots_per_mag`; 08 `dmg_per_mag`.
- Evidence: E-6.27 sets N_mag = Mag / c; E-6.29 divides by T_cyc of the schedule E-6.11, which fires whole shots and refills the
  remainder (`a := Mag + min(0, a_left)`). Only "ammo debt" switches the formula to simulated averages; here no debt arises. Computed:

  | Attack | Magazine | Shots, E-6.27 | Shots, schedule | ρ as printed | ρ from the schedule |
  |---|---|---|---|---|---|
  | Stahlta Alt-Fire, Compression (cost 13.664) | 40 | 2.927 | 2 | **1.194** | 0.816 |
  | Stahlta Alt-Fire, Magazine Warp | 52 | 2.600 | 2 | **1.060** | 0.816 |
  | EFV-5 Jupiter "Buckshot" (cost 15), no mods | 65 | 4.333 | 4 | 0.697 | 0.643 |
  | Quellor Alt-Fire (cost 50), Magazine Warp | 390 | 7.800 | 7 | 0.885 | 0.794 |

  A share above 1 is impossible. The page `Damage/Calculation` has the same formula, but uses it consistently, so it errs less (0.866 for
  the first row). `W:Quellor`: "Attempting to Alternate Fire with 49 ammo or less will cause the weapon to pause briefly, then reload."
- Consequence: the optimizer would overrate magazine mods and Primary Compression on every fire mode that costs several rounds, by up to 46 %.
- Proposed correction: N_mag = mean number of shots per magazine of the walked schedule, always; keep Mag / c only as a shortcut when it is
  a whole number. Add a check that ρ never exceeds 1.
- Confidence: high for the contradiction; medium for two shots instead of three in the game (CS-T10).
- Verification: confirmed (2026-12-28): E-6.8, E-6.11, E-6.27 to E-6.29 read; all four rows recomputed (1.194, 1.060, 0.697, 0.885 against 0.816, 0.816, 0.643, 0.794). `W:Ammo` prints the same quotient, but its own debt rule gives 2 shots here.

### R2-CS-02 Primary Compression on the direct hit: no rule says which radius it reads
- Severity: major. Kind: gap.
- Spec location: 04 §3.1; register AC-07 (`R_read`, "default the attack's own modded radius"); 10 BP-03 rules C2 to C4, BP-04.
- Evidence: the wiki rows cover both hits ("Alt-Fire + AoE", "Primary Fire + AoE"), and TV-04-15 gives the Acceltra's impact × 4.2. But an
  impact has no radius of its own, so the corrected rule read literally gives it nothing; rules C3 and C4 speak only of the "AoE child".
- Consequence: Stahlta's charged direct hit loses × 6.76, Acceltra's impact × 4.2 (burst 148,969 instead of 215,063 in build 3).
- Proposed correction: R_read of a parent attack = the modded radius of its explosion child, and the parent takes the child's mode, for listed
  and unlisted attacks. Fire modes without an explosion child, such as Stahlta's Auto, get none.
- Confidence: medium. That both hits profit is the table's wording, not a shown measurement (CS-T06, CS-T08).
- Verification: confirmed as a gap, evidence corrected (2026-12-28): AC-07, BP-03 and BP-04 read. The table's wording is weaker than it looks: the rows read "Alt-Fire AoE" and
  "Primary Fire AoE" until one editor changed them all to "... + AoE" on 2026-07-02 ("attack clarity"). Better support (added by verifier): the CO page lists
  Compression among the multipliers an adding CO term omits, which only has a meaning if direct hits receive Compression.

### R2-CS-03 The Acceltra's Compression and Aptitude: right by the CO page, but the other reading is 44 % higher
- Severity: minor. Kind: needs-in-game-test.
- Spec location: 00 E-11, 04 §3.1, TV-04-15.
- Evidence: CO page §Math lists "Primary Compression on projectile weapons" among the ignored multipliers; the Compression page does not mention
  it. 451.95 against 651.63 per impact with Serration.
- Proposed correction: none. Add CS-T08 and quote it at TV-04-15.
- Confidence: medium-high.
- Verification: confirmed, title corrected (2026-12-28): list on the CO page and both numbers checked (651.63 / 451.95 = 1.442).

### R2-CS-04 Arming distance: a target closer than 7 m is still hit by the Acceltra's explosion
- Severity: minor (none at the default distance setting; the whole explosion, 53 to 58 % of the damage of a shot on a Charger, at 1 to 6 m). Kind: gap.
- Spec location: 06 §8.2, E-6.24; 10 BP-16.
- Evidence: `W:Acceltra` and `W:Acceltra_Prime` §Notes: rockets "will not explode if they make contact with objects or enemies within that range"
  (7 m). BP-16 holds only Corinth and Morgha, where direct hit and burst exclude each other; here the impact stays and the explosion is lost.
- Proposed correction: a per-attack field `arming_distance`, Acceltra pair 7 m: explosion off when 0 < T-27 < 7 m, on when T-27 is 0 ("not
  given"). Not affected by projectile speed. Akarius does not need it ("Removed Akarius arming distance from projectiles").
- Confidence: high.
- Verification: confirmed (2026-12-28): both weapon pages and the Akarius patch line read; no arming distance for the Acceltra in docs/mechanics, the register or the audits (their arming rule names Corinth, Morgha, Kuva Grattler and Mutalist Cernos); explosion shares 57.9 %, 56.9 % and 53.2 %.

### R2-CS-05 Acceltra Prime: a third reading of the CO base is missing
- Severity: minor. Kind: gap.
- Spec location: 10 §3.4 (record "adding, ratio 1.0, alternative ratio 0.743"); IGT-61; register AC-69.
- Evidence: the CO trivia page explains the odd bases, in a section marked as speculation, by a hidden absolute value of the projectile. If the Prime inherited it, the base is 26,
  a ratio of 0.591.
- Proposed correction: add the alternative; replace IGT-61 by CS-T14.
- Confidence: low which reading holds; high that it is open.
- Verification: confirmed (2026-12-28): 10 §3.4, IGT-61 and the trivia page read; 26 / 44 = 0.591.

### R2-CS-06 The Stahlta's Compression row does not show whether it was measured
- Severity: minor. Kind: flaw.
- Spec location: 10 BP-03 rule C1 (level `measured`, with a list of exceptions that omits Stahlta).
- Evidence: the row changed from "Doesn't Work" to 100 % on 2026-12-09, comment "short retest post u45 release, only ag i tested was morgha so
  ill test others later if no one else confirms". "ag" most likely means arch-guns, seven of whose entries changed in the same edit (with Stahlta and Komorex, nine changes), so the untested
  group is the arch-guns, and the Stahlta may be part of the "short retest". The comment does not say. The patch note names the gun.
- (added by verifier) The Tenet Tetra row, which the first version of this file left unchecked, reads 100 % since 2026-06-26, although the Update 45 note
  says Compression did not work on that gun before: the table and the note disagree about the time before the update.
- Proposed correction: level `stated` for Stahlta until CS-T06.
- Confidence: medium.
- Verification: corrected (2026-12-28): the two revisions compared line by line. The first version said the row "is not a measurement" and that the multiplying is "the
  editor's assumption"; the source supports neither (see "Refuted during verification").

### R2-CS-07 Compression shrinks the explosion, but the falloff formula does not know it
- Severity: minor (no effect while the explosion is assumed to be centred on the target). Kind: gap.
- Spec location: 06 E-6.20 (d_e × (1 + ΣRadius)), §8.2.
- Evidence: radius × 0.2 while aiming. On the Stahlta the falloff range becomes 1.44 m. Half a metre from the centre the explosion keeps 95 % without the
  arcane and 76 % with it; the Stahlta's bolt explodes 0.36 s late, and the page warns that enemies may "move out of the explosion range".
- Proposed correction: d_e × (1 + ΣRadius) × 0.2 when Compression is active and reduces that attack's radius.
- Confidence: high for the radius; whether falloff shrinks with it is a reading.
- Verification: confirmed (2026-12-28): E-6.20 and §8.2 read, no shrinking anywhere in 06 or AC-07; 95.1 % and 75.7 % recomputed.

### R2-CS-08 The spec does not output the arsenal's damage number
- Severity: minor. Kind: gap.
- Spec location: 08 §8 (outputs); 00 §4.
- Evidence: `W:Damage/Calculation` §Total Damage gives the exact arsenal formula. It is the one number a player can compare with our program without a
  test, and grep finds no arsenal output in 00 or 08.
- Proposed correction: a display-only output per attack by that formula (no rounding to 32nds, no faction, multishot included), labelled as the
  arsenal value. Section 5.5 holds ten reference values.
- Confidence: high that it is missing. Which conditional bonuses the arsenal shows is not on the page: UNVERIFIED.
- Verification: confirmed (2026-12-28): the word arsenal does not occur in 00 or 08; the ten reference values recomputed.

### R2-CS-09 The page's armor formula leaves out the type modifier
- Severity: minor (the spec is right). Kind: contradiction.
- Spec location: 00 E-12, 05 E-5.18.
- Evidence: section 5.5, D2: up to 50 % on Impact against Grineer. (added by verifier) `W:Damage_Reduction` §With Damage Type Modifiers multiplies
  "Total Damage Multiplier from Armor" by "Total Damage Multiplier from Damage Type Modifiers", with an example; `W:Damage_Type_Modifier`: "Damage type
  modifiers are independent of sources of Damage Reduction". (The example still uses the older armor curve; the product is what matters.)
- Proposed correction: record the conflict at E-5.18 and cite `W:Damage_Reduction` for the product; CS-T13 is a check, not a decision. No change of the formula.
- Confidence: high.
- Verification: corrected (2026-12-28): the page does leave the modifier out; the statement that no page shows both together was wrong.

### R2-CS-10 The page's shot formulas use the crit multiplier without rounding
- Severity: minor (the spec is right). Kind: contradiction.
- Spec location: 00 E-4, 02 E-2.5.
- Evidence: D1; 115 against 116 on the Stahlta's yellow number.
- Proposed correction: record at E-2.5; use CS-T12 as the check.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Critical_Hit` §Quantization read; 1.797314, 2.797558, 3.000733 and 115.37 / 115.54 recomputed.

### R2-CS-11 Multishot on explosions of hitscan shots: the page and the spec disagree and nobody wrote it down
- Severity: minor (does not touch these two guns). Kind: contradiction.
- Spec location: 06 E-6.24.
- Evidence: the page tells the reader to use "same average shot formulas", which contain multishot, for the explosion; E-6.24 gives hitscan
  explosions none, on the statements of individual weapon pages. Per-weapon statements rank higher, so the spec's choice stands.
- Proposed correction: name the page in E-6.24's sources as the losing side.
- Confidence: high.
- Verification: confirmed (2026-12-28): E-6.24 with its sources and the page's AoE section read; the page is not named there.

### R2-CS-12 One magazine, two fire modes
- Severity: minor. Kind: gap (extends 06 EC-06-89, OQ-628).
- Spec location: 06 EC-06-89.
- Evidence: with Compression two charged shots leave 12.67 of 40 rounds, which a player spends on automatic fire; the spec schedules each mode "as if fired
  alone, no shared magazine".
- Proposed correction: keep the decision; tell the user in the interface that the modes are evaluated separately. A fire pattern such as "2 charged, 12
  automatic" would be a later feature.
- Confidence: high.
- Verification: confirmed (2026-12-28): EC-06-89 and OQ-628 read; 40 − 2 × 13.664 = 12.672.

### R2-CS-13 The Acceltra's CO base was 28 on the wiki until 2025-05-22 (added by verifier)
- Severity: minor (0.5 % of the shot in build 3; 3 % of an impact with Serration and Aptitude only). Kind: needs-in-game-test.
- Spec location: 04 §2.14 row 1 (35 / 26 / 0.7429); 10 BP-02.
- Evidence: revisions 2594349 (2023-07-29) to 2682162 (2025-05-22) of the CO page, quoted in section 4.3.
- Proposed correction: keep 26 (newest value), record 28 as the alternative, and decide it with CS-T03.
- Confidence: high for the history, none for the cause of the change.
- Verification: added by the verifier, not checked by a second person (2026-12-28): row followed by bisection over the 210 revisions with a script.

## 8. Other guns that would repay the same treatment

| Gun | Why |
|---|---|
| Trumna, Trumna Prime | hitscan main fire whose explosion takes CO from another base (82 of 50), a grenade that multiplies CO, and Primary Compression listed as "Bugged" on both modes |
| Aeolak | CO multiplies on both fire modes (bases 60 and 97), Compression multiplies on a 7 m radius, 10 rounds per charged shot |
| Quellor | charged shot of 1,400 with multiplying CO, forced Impact only within 18 m, 50 rounds per shot (R2-CS-01) |
| Tenet Plinx | the alternate fire is multiplied by the magazine size, and that multiplies again with CO; Synth Charge was restricted there |
| Battacor | CO multiplies on the primary fire; the alternate fire's Compression adds and is checked constantly, and its table row holds an arithmetic error |
| Latron Incarnon | multiplying CO, a per-status perk in the same bucket, a headshot perk and a Compression explosion on one form: the best Incarnon case |
| Torid | the cloud multiplies CO only on the enemy it sticks to; Compression raises the cloud's damage but not its size; its Incarnon form is a beam that Compression does not touch |
| Opticor, Opticor Vandal | CO "scales from the quick shot damage even if using the charged shot"; Compression adds; hitscan explosion without multishot |
| Kuva Bramma | bomblets take CO from the arrow's damage by the CO page's prose; 187 for 49 is our own computation (04 row 202), no wiki row or test gives it, arrow and bomblets differ on Compression |
| Phenmor | Devouring Attrition: +2,000 % on half of the hits that do not crit, multiplying Serration, so crit chance can lower the damage |
| Mausolon | the wiki pages disagree on its CO; Compression reads the radius of the other fire mode while aiming |
| EFV-5 Jupiter | 15 rounds per shot from a magazine of 65: sustained DPS is 8 % wrong today even without mods (R2-CS-01) |

- Verification: corrected in one row (2026-12-28): the CO and Compression entries, costs and radii named here checked in the tables and the module. The Battacor error is 3.4 m × 80 % = 272 %,
where the page prints 208 %. The Bramma row is corrected. Not checked: Mausolon's disagreeing pages (taken from AC-69).

## 9. Open points

1. All of section 6. The most valuable are CS-T01, CS-T03 and CS-T15 (the owner's rule), then CS-T06 and CS-T08 (Compression), then CS-T10.
2. Does the Stahlta's automatic fire get anything from Compression while aiming? No page says (CS-T09).
3. Why the Acceltra's value is 26 is unknown, and so is why the wiki changed it from 28 on 2025-05-22.
4. What a punch-through mod does to the Stahlta's explosive bolt and to the Acceltra's rockets: not found on any page read.
5. Whether multishot copies of an explosive projectile each explode is "implied, UNVERIFIED" in 06 §9.2; the number of radial hits seen in CS-T06 with a
   multishot mod answers it.
6. Whether the 70 % rule of Internal Bleeding reads the attack's fire rate (0.667) or the gun's (6): not stated for guns with two modes.
7. How far the explosion's centre is from a directly hit enemy: the spec assumes 0 m. If the explosion shows less than 3,180 in CS-T02, the assumption is wrong.
8. Proc shares before or after rounding to 32nds (00 D-024): 1.6 % of the status damage in section 5.6.

## Refuted during verification

- **"Synth Charge +200 % on the last shot" applies to all three Stahlta attacks** (3.2, and "Synth Charge" as relevant to these guns in section 2).
  Synth Charge is a pistol mod (`D:Mods`: Type "Pistol"; `W:Synth_Charge` compares it with Hornet Strike). It cannot be put on either rifle.
- **"The Stahlta's Compression row is not a measurement; that the factor multiplies is the editor's assumption"** (R2-CS-06). The edit comment opens with
  "short retest post u45 release", and "only ag i tested was morgha" most likely speaks of arch-guns. Whether the Stahlta was measured is open, not settled.
- **"No page shows a worked example with both" armor and type modifier** (5.5 D2). `W:Damage_Reduction` does.
- **"Both guns deal only these three physical types in the tests, so the count stays 3"** (section 6). The Stahlta's explosion deals Radiation.

## Verification

One pass on 2026-12-28 by a second agent, with its own scripts (the first author's scripts were not used).

| What | How | Size | Differences |
|---|---|---|---|
| Stats of Stahlta, Acceltra, Acceltra Prime (3.1, 4.1), Braton Prime, Quellor, EFV-5 Jupiter; mods, arcanes, Charger, Lancer | extracted from the data modules by script, compared by eye | 10 attacks, 12 mods, 7 arcanes, 2 enemies | 0 in the numbers; 1 mod that does not fit the gun |
| CO and Compression rows of both guns, with history | bisection over the 210 CO revisions by script (a change that was undone between two compared revisions would be missed); selected Compression and Testing revisions | 5 rows | 0 in the current values; 1 change of value not reported (28 to 26) |
| Step tables (5.2) | recomputed and compared by script | 135 numbers | 0 |
| Results, per type, DPS (5.4) | recomputed and compared by script | 63 rows, 488 numbers | 0 |
| Open rules, arsenal, DoT (5.4 to 5.6), findings | recomputed, compared by eye | about 70 numbers | 0 |
| Tests (section 6) | recomputed, compared by eye | 15 tests and the status table | 0 wrong numbers; 1 setup error; 1 missing reading in 4 tests |
| Coverage map (section 2) | page read in full, equations looked up | 34 rows | 0 verdicts; 3 texts corrected |
| Quotes and statements | opened by hand at the source | all that carry a finding or a test | 4 statements refuted |

Findings: 12 checked, 9 confirmed (R2-CS-03 with a new title), 3 corrected (R2-CS-02 in its evidence, R2-CS-06, R2-CS-09), none dropped; 1 added.

**Could not be checked.** The community spreadsheets (Google Docs) behind the CO and Compression tables were not opened, so no original
reading was seen by either agent; "tested" means that the wiki says so. The byte-for-byte freshness check of the first author was not repeated. Nothing was
measured in the game.
