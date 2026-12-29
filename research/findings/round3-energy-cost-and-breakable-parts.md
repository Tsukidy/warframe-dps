Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: what exalted and ability weapons cost, and enemy parts that break or change

Finding ids: `R3-EB-nn`; tests: `EB-Tn`. `W:Page` is a page of wiki.warframe.com (cached in `research/external/cache/wiki/`, "/" as "__"), `M:` a field of a cached data module, `calc` a python3 calculation
made for this file, "L" a line of the raw page text. Part A is sections 2 to 5 (cost of the weapon), part B sections 6 to 8 (enemy parts).

## 1. Scope and method

**Main results.**

- `06` §11.3 says "Energy is out of scope (overview 1.3), so energy costs never stop the schedule." That is wrong for almost every exalted weapon. Without mods Mesa (rank 30) fires Peacemaker for **8.3 s** of the default 20 s window;
  with Primed Flow 26.8 s; with Primed Flow and the lowest possible drain 112 s. Excalibur's blade lasts 50 s without mods and 674 s with Primed Flow and the lowest drain.
- Not every weapon runs on energy. Three have their own gauge (Lizzie, Desert Wind, Shadow Claws), one spends shields (Balefire Charger), and Enraged turns Hysteria into 15 s on and 15 s off (both times scale with Duration).
- Whether passive energy regeneration works decides most builds: it is **off** during Peacemaker, Exalted Blade, Hysteria, Primal Fury, Razorwing and Glory on High, and **on** during Artemis Bow, Noctua and Corecracker.
- Breakable parts: the spec models them "unbroken" (EC-05-83). For six ordinary enemies that gives a number that is wrong by a large factor in part of the fight: Deimos Saxum (body 0.2x, then 1x), Nox and Scaldra Dedicant (all overguard gone at once),
  Rogue Culverin (dies 3 s after both canisters), Aerolyst (no damage at all until eight canisters are gone), and the Thumpers. The rest are mostly bosses with exposure phases.
- The sources give a health value for only six kinds of part: the Dedicant's ampule (200), Scaldra backpacks (200), the Taro Ranger's jetpack (200), the Ancient Thumper's knee pads (1,000), the Hunhullus' Synovia (7,000) and the heads of Lephantis (1,200). All others need a test or a user input.
- Verification: confirmed (2026-12-29): every number recomputed; the six health values and the regeneration lists seen on their pages. The file does not list every source of energy (5.2) nor every enemy that starts immune (R3-EB-21, -22).

**What I read, part A.** The ability pages of all 36 records with `Class = "Exalted Weapon"` (every line on energy, drain, efficiency, shields and gauges; Exalted Blade, Peacemaker, Artemis Bow, Balefire, Neutralize, Exalted Solo, Noctua, Glory on High and Corecracker in larger parts) and the same lines of the weapon pages; `W:Exalted_Weapon` (rev 2835235, 2026-12-19), `W:Channeled_Abilities` (2821441), `W:Ability_Efficiency` (2821442),
`W:Ability_Duration` (2824208), `W:Energy_Capacity` (2814475), `W:Pickups` (2836730), `W:Snapshotting` (2827258, 2026-12-05) with its edit history, `W:Shield` (2837030); the pages of the augments of these abilities and of the energy sources in section 5.
Data: `M:Ability/data` (cost of every ability), `M:Warframes/data`, `Module:Warframes` (fetched for the rank-30 rule), `M:Mods/data`, `M:Arcane/data` (every description that names energy, efficiency or duration).
`M:Ability/data/stats` still has old internal names and old values (Hysteria drains "2 to 15" there); it was used only as a lead.

**What I read, part B.** `W:Enemy_Body_Parts` (rev 2839221, 2026-12-29) row by row. For the 1,101 records of the 14 enemy modules I resolved the page links: 575 pages exist (462 were not cached; fetched today in batches through the wiki's API),
20 linked titles have no page. A script searched these pages, without their patch histories, for words such as break, destroy, expose, invulnerable, weak point, own health. It returned 943 lines on 285 pages; I read the 278 that also
name a body part and the 213 others that name a weak point, breaking or invulnerability (each cut to about 300 characters), and the fights of the enemies listed below in full. Patch notes: the cached Update pages were searched for the same words, not read through. An enemy whose page words a part differently can be missing.

**Kinds of evidence.** *Tested*: a page or edit comment reports a test. *Stated*: a page or module says it. *Assumed*: my inference, marked so. No sheet covers either topic (searched: no reading of energy or of parts).

**Not covered.** Damage of abilities that are no weapon; energy of the operator and of amps (`round3-amps.md`); Conclave; energy drained by enemies and mission modifiers (listed once in 5.4); the values that adversaries lack (`round3-enemies.md`); destructible objects of
missions. The table of `W:Arcane_Intention` (which abilities count as channelled) was not compared. Nothing was tested in the game.

---

# Part A. What the weapon costs

## 2. How cost and drain are computed

```text
E = Ability Efficiency (1.0 = 100 %), D = Ability Duration, both as fractions, E NOT capped at 1.75
cost of a cast, shot or mark   C = C0 · max(2 − E, 0.25)                    not above 1.75·C0
drain of a channelled ability  M = M0 · clamp((2 − E) / D, 0.25, 1.75)      per second
maximum energy                 E_max = E_rank30 · (1 + Σ mods) + flat       Flow +1.00, Primed Flow and Archon Flow +1.85, Azure shard +50 (+75); also Entropy +0.25 for 30 s, Necramech Flow +1.00
E_rank30                       = EnergyRank30 of the module, else Energy + 50
```

| Rule | Source |
|---|---|
| cost per cast | `W:Ability_Efficiency`: "Final Ability Cost = Ability Cost · max(200% − Ability Efficiency, 25%)" (stated) |
| drain | `W:Channeled_Abilities`: "M = B * (2 - E) * (1 / D)", E "uses the true value before the 175% cap is applied"; "modded channeling cost has a floor of -75% and a ceiling of +75%". Worked example there: base 10, D 1.4, E 1.3 gives 5 (recomputed: 5.0) |
| ceiling | the same page, and `W:Ability_Efficiency`: "abilities cannot consume more than 175% or less than 25% of their base costs". The formula on the second page writes only the floor |
| fractions | "The in-game energy bar display is rounded down to the nearest whole number, but the costs of the abilities are not" (`W:Ability_Efficiency`) |
| rank 30 | `Module:Warframes` L83: `wf.EnergyRank30 or p._statRead(wf, 'Energy') + 50` |
| max energy | `W:Energy_Capacity` §Formula: "Energy_max × (1 + Mod Multiplier) + Flat Bonuses" |
| at the start | base starting energy + 5 × free mod capacity + E_max × (Preparation, Amber shard) (`W:Energy_Capacity` §Starting Energy) |

**Which moment's values count.** The wiki contradicts itself:

| Statement | Page, date | Kind |
|---|---|---|
| "To calculate Energy drain, the Ability Efficiency component is snapshotted, but the Ability Duration component is dynamically updated" | `W:Snapshotting` L16, 2026-12-05; edit comment: "reversed this as it seems to be untrue in every tested case" | tested, cases not named |
| "Energy drain calculation does not snapshot temporary duration or efficiency buffs, and instead updates dynamically"; exception: Hildryn's Haven and Aegis Storm "do snapshot Ability Efficiency **and Ability Duration** for their drains" | `W:Channeled_Abilities`; the sentence is in the page since 2025-11-26, the exception since 2026-08-05 | stated |
| "Testing with Mesa's Peacemaker has shown that it updates its energy consumption according to Ability Efficiency dynamically" | `W:Seismic_Bond` L44, added 2026-01-08 ("been doing some testing"); the same in an edit comment on `W:Snapshotting`, 2026-09-09: "Peacemaker energy drain is updated dynamically" | tested |
| "Testing with Hildryn's Balefire has shown that it snapshots Ability Efficiency on cast" | `W:Seismic_Bond` L43, added 2026-01-08 | tested |
| Aegis Storm "snapshots Efficiency when using Arcane Sculptor" | `W:Snapshotting`, edit of 2026-08-29: "after confirming via testing" | tested |
| Noctua "snapshots Ability Strength and Ability Efficiency on cast" | `W:Snapshotting` L26; `W:Noctua` L30, L57 | stated |
| Pax Bolt: "The bonus Ability Efficiency will be removed and updated the moment that Pax Bolt expires", also on running channelled abilities | `W:Pax_Bolt` L23-24, in the page since 2019-05-08 | stated, old |

Reading by the owner's order (a row for the ability first, then the newer general statement): Duration live for every channelled ability except Haven and Aegis Storm (at cast); Efficiency **live for Peacemaker**, **at cast for Noctua, Balefire and Aegis Storm**, at cast for the rest, flagged (EB-T2).
It matters only with a temporary Efficiency source (Pax Bolt, Seismic Bond, Netra Invocation, Arcane Sculptor, Arcane Impetus).
- Verification: corrected (2026-12-29): formulas, rank-30 rule and the seven example builds recomputed (7 of 7 agree). Corrected: the dates of three statements (the researcher gave the date of the last page revision, not of the statement), the line of `W:Noctua`, and Hildryn's Duration, which is read at cast. The reading stands: the newest tested general statement (2026-12-05) says at cast, the row for Peacemaker says live.

**Common builds** (calc; drain and cost as a share of the base):

| Mods | E | D | Drain | Cost per cast or shot |
|---|---|---|---|---|
| none | 1.00 | 1.00 | 1.00 | 1.00 |
| Streamline | 1.30 | 1.00 | 0.70 | 0.70 |
| Fleeting Expertise | 1.60 | 0.40 | 1.00 | 0.40 |
| Streamline + Fleeting Expertise | 1.90 | 0.40 | **0.25** | **0.25** |
| Streamline + Narrow Minded | 1.30 | 1.99 | 0.352 | 0.70 |
| Blind Rage | 0.45 | 1.00 | 1.55 | 1.55 |
| Blind Rage + Fleeting Expertise | 1.05 | 0.40 | 1.75 (ceiling) | 0.95 |

## 3. The weapons

"Passive" = energy over time (Energy Siphon, Dreamer's Bond, Energy Nexus, Wellspring, Energy Pulse, Archon Stretch and similar); "instant" = orbs, Arcane Energize, Rage and similar (section 5). ε marks Efficiency, δ Duration.

### 3.1 Exalted weapons

| Weapon (module key) | Frame, ability | To switch on | While on | Per attack | Passive income | Instant income | Source |
|---|---|---|---|---|---|---|---|
| Regulators, Regulators Prime | Mesa, Peacemaker | 25 ε | **15/s** ε δ | – | no | yes | `W:Peacemaker` L15, L52-54 |
| Exalted Blade, Exalted Prime Blade, Exalted Umbra Blade | Excalibur, Exalted Blade | 25 ε | **2.5/s** ε δ | **slide attack 25 ε** ("will also drain 25 energy to cast a Judged Severance") | no (names Archon Stretch too) | yes | `W:Exalted_Blade` L16, L25, L42-44 |
| Valkyr Talons, Valkyr Prime Talons | Valkyr, Hysteria | 25 ε | **5/s** ε δ | – | no | yes (the list omits Rage and Hunter Adrenaline) | `W:Hysteria` L17, L28-30 |
| the same with **Enraged** | Valkyr | **50** ε | none | – ; lasts 15 s δ, then an equal cooldown | not stated | yes: "allows you to gain Energy while it's active" (27.5.6) | `W:Enraged` |
| Iron Staff, Iron Staff Prime | Wukong, Primal Fury | 10 ε | **5/s** ε δ | – | no | yes | `W:Primal_Fury` L15, L23-25 |
| Dex Pixia, Diwata (and Primes) | Titania, Razorwing | 25 ε | **5/s** ε δ | – (Dex Pixia also has its 60-round battery) | no | yes | `W:Razorwing` L15, L23-25 |
| Glory | Jade, Glory on High | 25 ε | **5/s** ε δ | **alternate fire 25 ε**, fixed 1.5 s cooldown | no | yes | `W:Glory_on_High` L9, L29-31, L41-43 |
| Artemis Bow, Artemis Bow Prime | Ivara, Artemis Bow | 50 ε | none ("does not have a continuous energy drain") | **15 ε per shot** (all arrows); a Quiver arrow costs what Quiver costs | **yes** (not Energy Vampire, not Squad Energy Restore) | yes | `W:Artemis_Bow` L16, L24-27, L33 |
| Neutralizer | Cyte-09, Neutralize | 5 ε | none | **10 ε per shot**, grenade **20 ε** and 3 rounds; magazine 12, reload 2.25 s | not stated | yes; Sharpshooter +15 per weak-point kill | `W:Neutralize` L15-28 |
| Noctua | Dante, Noctua | 5 ε | none | **2 ε per shot**, alternate fire 2 ε (and its own 60 s meter) | **yes**, "while it is active and while firing" | yes | `W:Noctua` L16-24, L41, L51 |
| Corecracker | Brysko, Corecracker | 5 ε | none | **5 ε per shot**; alternate fire **3 ε per round** (8 rounds = 24); reload 2 s | **yes**, "compatible with all forms of Energy restoration, even while firing" | yes | `W:Corecracker` L10-16, L25, L36 |
| Lizzie | Temple, Exalted Solo | 75 ε, **0** when cast on the Backbeat | none stated | **own gauge**: 275, 1 per flame tick, 2 per sonic wave; +55 per ability cast on the Backbeat | no matter | no matter | `W:Exalted_Solo` L14-32; `M:` `Magazine = 275`, `AmmoCost` 1 and 2 |
| Balefire Charger, Balefire Charger Prime | Hildryn, Balefire | **50 shields** ε | none | **100 shields** ε, full charge **200** ε; Aegis Gale volley 4 × 100 | no energy at all | an energy orb gives 25 shields | `W:Balefire` L17-22; Update 37 patch note (below); `W:Aegis_Gale`; `W:Hildryn/Abilities/Passive` L16 |
| the same in **Aegis Storm** | Hildryn | 100 shields ε, Balefire free | **25 shields/s, +25/s per enemy held** (ε δ, both read at cast: `W:Channeled_Abilities`), 50 per dodge | as above | – | – | `W:Aegis_Storm` L18, L31, L46 |
| Desert Wind, Desert Wind Prime | Baruuk, Serene Storm | no energy: +4 % Restraint | **+0.8 % Restraint/s**, not changed by any mod | – | – | – | `W:Serene_Storm` L22-24 |
| Shadow Claws, Shadow Claws Prime | Sevagoth, Exalted Shadow | Death Well ≥ 75 % | **−1 % of the Death Well/s** | – (the Shadow's own abilities use its own energy) | – | – | `W:Exalted_Shadow` L15 |
| Garuda Talons, Garuda Prime Talons | Garuda, passive | – | – | – **no cost** ("rather than being channeled through an ability") | – | – | `W:Exalted_Weapon` |
| Arquebex | Voidrig, Guard Mode | 50 ε | **5/s** ε δ, "even when not firing" | – | not stated for the ability; of the passive sources a Necramech gets only Wellspring, not Energy Siphon or Rally Point (`W:Necramech` L118-129) | orbs, Emergence Dissipate and Necramech Rage | `W:Guard_Mode` L13-16; `W:Arquebex` L25 |
| Ironbride | Bonewidow, Exalted Ironbride | 25 ε (page) or 50 (`M:Ability/data` `Cost`) | **2.5/s** ε δ | – | as Arquebex | orbs, Emergence Dissipate | `W:Exalted_Ironbride` L15-19 |

**Augments.** I searched the pages of 20 augments of these abilities for energy, drain and cost: only Enraged and Rubble Heap change what is paid; Balefire Surge pays shields back, and Aegis Gale adds a volley at 400 shields. Razorwing Blitz (fire rate, `W:Razorwing_Blitz`) needs four casts of any ability to reach its maximum, so its energy comes on top.

The page value 25 for Ironbride wins as the maintained statement about this ability; the module's 50 is noted. The 100 to 450 of the info box of `W:Balefire` ("Shield Cost per Shot") contradicts the body of the same page (100 and 200), and `W:Balefire_Charger` L40 also has 450. **The patch note of Update 37 settles it** (added by verifier): "It now costs 200 from 400 Shield for the
Max Charged Shot, and now does 1,500 from 1,000 base Damage" (`W:Update_37:_Koumei_&_the_Five_Fates` L1997-1998). The 200 entered the ability page on that day (2024-10-02); both 450 are older (info box 2020-04-18, weapon page 2019-03-19). Use 100 and 200, not flagged.

**Ammo efficiency** (added by verifier). `W:Arcane_Pistoleer` L38: "While it can be triggered by Noctua and Corecracker, their energy consumption per shot is not affected." So free ammo does not make the shot free of energy for these two; for Neutralizer and Artemis Bow the pages say nothing (EB-T3).

- Verification: corrected (2026-12-29): all 19 rows of 3.1 compared with their pages, `AmmoCost`, `Magazine`, `Reload` and `FireRate` with the modules, `Cost` with `M:Ability/data` (22 abilities; only Ironbride differs), and the 20 augment pages searched by script: only Enraged, Rubble Heap, Balefire Surge and Aegis Gale change the cost. No cost or drain was wrong. Corrected: Aegis Storm's drain, the Necramech rows, Balefire's charged cost is settled.

### 3.2 Pseudo-exalted weapons (each attack is a cast)

| Weapon | Ability | Cost of one attack | Notes | Source |
|---|---|---|---|---|
| Shadow Clones, Shadow Clones Prime | Ash, Blade Storm | **12 ε per mark**, 6 ε while invisible; **one mark per enemy**, so 12 ε per cast on one target (Update 38: "Blade Storm now marks each target only once", `W:Update_38:_Warframe:_1999` L4256) | marks removed by leaving the range are refunded, and so are marked targets that are killed (L1966 there); Rising Storm does not change the cost | `W:Blade_Storm` L18-20, L51 |
| Landslide Fists, Landslide Fists Prime | Atlas, Landslide | **25 ε, then 12.5 ε, then 6.25 ε** for the third and every further punch while the combo runs (5 s window) | "keeping the energy discount"; confirmed by `W:Arcane_Steadfast` L41, "For the cost of one cast of Rumblers, Landslide can be cast 12 times in a single combo chain" (calc: 25 + 12.5 + 10 × 6.25 = 100, the cost of Rumblers); refunded if the target dies first; **Rubble Heap: 0** above 1,400 Rubble | `W:Landslide` L14, L25-26, L32, L38 |
| Shattered Lash, Shattered Lash Prime | Gara, Shattered Lash | **25 ε**, thrust and arc alike | Shattered Storm: its page names no change | `W:Shattered_Lash` L14 |
| Whipclaw, Whipclaw Prime | Khora, Whipclaw | **25 ε** | Accumulating Whipclaw: its page names no change | `W:Whipclaw` L15 |
| Exalted Blade family | Excalibur, Slash Dash | **25 ε** per dash, however many enemies it hits | not summoned; the pages of Purging Slash and Surging Dash name no change | `W:Slash_Dash` L13 |

These are bounded by energy per hit, not by time: damage per energy is the useful number, and passive income pauses 1 s after every cast ("Casting an ability will stop the energy generation for 1 second", `W:Energy_Siphon`).
- Verification: corrected (2026-12-29): the five rows compared with their pages and with `M:Ability/data`; costs right. Settled: one mark per enemy for Blade Storm, and the price of the fourth and further punches of Landslide.

### 3.3 How long it lasts (calc)

Full energy bar at rank 30, no income, activation paid. "Floor" is Streamline + Fleeting Expertise (0.25). PF = Primed Flow.

| Weapon, frame | E_max | E_max with PF | Seconds, no mods | PF | Floor | Floor + PF | One 25-energy orb adds (no mods) |
|---|---|---|---|---|---|---|---|
| Regulators, Mesa | 150 | 427.5 | **8.3** | 26.8 | 38.3 | 112.3 | 1.7 s |
| Regulators Prime, Mesa Prime | 190 | 541.5 | 11.0 | 34.4 | 49.0 | 142.7 | 1.7 s |
| Exalted Blade, Excalibur | 150 | 427.5 | 50.0 | 161 | 230 | 674 | 10 s |
| Exalted Prime Blade and Umbra Blade | 225 | 641.3 | 80.0 | 247 | 350 | 1,016 | 10 s |
| Valkyr Talons, Valkyr | 150 | 427.5 | 25.0 | 80.5 | 115 | 337 | 5 s |
| Valkyr Prime Talons | 225 | 641.3 | 40.0 | 123 | 175 | 508 | 5 s |
| Iron Staff, Wukong | 180 | 513 | 34.0 | 101 | 142 | 408 | 5 s |
| Iron Staff Prime | 195 | 555.8 | 37.0 | 109 | 154 | 443 | 5 s |
| Dex Pixia, Diwata, Titania | 225 | 641.3 | 40.0 | 123 | 175 | 508 | 5 s |
| the Primes | 265 | 755.3 | 48.0 | 146 | 207 | 599 | 5 s |
| Glory, Jade (primary fire only) | 200 | 570 | 35.0 | 109 | 155 | 451 | 5 s |
| Arquebex, Voidrig | 225 (rank rule assumed to hold for Necramechs) | 450 (Necramech Flow, +1.00) | 35.0 | 80.0 (Necramech Flow) | – | – | 5 s |
| Ironbride, Bonewidow | 225 (same) | 450 (same) | 80.0 | 170 (same) | – | – | 10 s |

| Weapon | E_max | Energy per second while firing | Shots: no mods | PF | Floor | Floor + PF |
|---|---|---|---|---|---|---|
| Neutralizer (1.0 shot/s) | 230 | 10.0; about 8.4 with reloads | 22 | 65 | 91 | 261 |
| Noctua (1.5/s) | 270 | 3.0 | 132 | 382 | 537 | 1,536 |
| Corecracker primary (1.83/s) | 225 | 9.2; about 6.3 with reloads | 44 | 127 | 179 | 512 |
| Artemis Bow, charged (1.9 s cycle, `06`) | 265 | 7.9; quick shots about 16.7 (0.9 s cycle) | 14 | 47 | 67 | 198 |
| Artemis Bow Prime | 300 | 7.9 | 16 | 53 | 76 | 224 |
| Balefire Charger, Hildryn (1,780 shields) | shields | 83 uncharged, 62 fully charged | 17 or 8 | – | 70 uncharged | – |

Fire-rate mods shorten these times (in proportion for weapons without a reload): "Noctua's per-shot energy consumption scales with fire rate" (`W:Noctua` L54). Drain per second does not change with fire rate.

Gauges (calc): Lizzie 275 at 8 ticks per second = **34.4 s** of flame; one timed cast (55) = 6.9 s, so permanent fire needs a timed cast every 6.9 s. Shadow Claws **75 to 100 s** per use, and the Death Well cannot be refilled meanwhile
("must be directly controlling Sevagoth with Exalted Shadow deactivated", `W:Exalted_Shadow` L49). Desert Wind at most **120 s** from an empty Restraint meter ((100 − 4) / 0.8), longer if Baruuk erodes Restraint with his other abilities in between, which the page allows (L23).
Charging Artemis Bow gives "no changes to damage" without Concentrated Arrow (`W:Artemis_Bow` L29), so the quick shot is the normal way to fire it; the number of shots per bar is the same (added by verifier).
Both Artemis Bow (charged) and Noctua can run for ever on passive income alone: Energy Nexus and Wellspring give 8/s against 7.9/s and 3.0/s (calc; added by verifier).

- Verification: corrected (2026-12-29): both tables rebuilt with a script of my own from `M:Warframes/data` (energy, shields), the costs of 3.1 and `FireRate`: 13 + 6 rows, no number differs beyond rounding. Added: the Necramech Flow values, the reload figure for Neutralizer and the quick shot of Artemis Bow. Gauges recomputed: 34.4 s, 6.9 s, 75 to 100 s, 120 s.

## 4. At zero

| Weapon | What the wiki says | Kind |
|---|---|---|
| all channelled ones (Regulators, Exalted Blade, Talons, Iron Staff, Dex Pixia, Diwata, Glory, Arquebex, Ironbride) | "will remain active until [the frame]'s energy is depleted": the weapon is put away, the normal one returns | stated on each page |
| Regulators, exception | "can remain active after energy is fully depleted if the warframe is occupied with another animation" (`W:Peacemaker` L90, Bugs) | stated |
| Artemis Bow | "will end if Ivara's energy falls below the energy cost per shot" (L24) | stated |
| Neutralizer, Noctua, Corecracker | nothing. Assumed: no shot while energy < cost, the weapon stays in the hand | UNVERIFIED, EB-T1 |
| Lizzie | "Exalted Solo cannot be used if the fuel gauge is empty" (`W:Exalted_Solo` L31) | stated |
| Balefire Charger | **it is put away**: Update 38 patch notes speak of "Balefire is active then deactivating by running out of Shields" (L4729) and "after she runs out of Shields" (L5790). In Aegis Storm: "When shields run out the enemies are smashed into the ground" (description) | stated (corrected by verifier) |
| Shadow Claws | "will deactivate when the Death Well fully depletes" | stated |
| Desert Wind | "Requires Restraint to activate and keep active" (`W:Desert_Wind` L29); activation needs at most 96 % Restraint | the end at 100 % follows from it, loosely worded |

To start again the full activation cost is due. Only Enraged has a cooldown.
- Verification: corrected (2026-12-29): every quote found, except that the rows for Balefire and Desert Wind said the wiki was silent; it is not. The silence on Neutralizer, Noctua and Corecracker is confirmed (their ability, weapon and patch pages searched).

## 5. Energy income

### 5.1 Two classes

`W:Channeled_Abilities` §Energy Regen: "Energy Regen ... is disabled during most channeled abilities. This includes all sources of energy rate regeneration over time"; pulses (Squad Energy Restore, Energy Vampire, Thurible) are blocked too. §Instant Energy: effects "that occur in a single instant" work.

### 5.2 Passive sources (blocked by the channelled weapons of 3.1; they work for Artemis Bow, Noctua, Corecracker)

| Source | Value at maximum rank | Note | Page |
|---|---|---|---|
| Energy Siphon (aura) | 0.6/s, 2.4/s from four players | pauses 1 s after a cast | `W:Energy_Siphon` |
| Dreamer's Bond (aura) | 0.3/s | same | `W:Dreamer's_Bond` |
| Energy Nexus | 3/s | same | `W:Energy_Nexus` |
| Wellspring (Zenurik) | 5/s for 30 s | "not regenerated while using Channeled Abilities" | `W:Focus/Zenurik` L55-58 |
| Energy Pulse (Zenurik) | 50 % of each orb again over 5 s | same; stacks per orb | `W:Focus/Zenurik` |
| Archon Stretch | 2/s for 5 s after ability Electricity damage | Noctua triggers it | `W:Archon_Stretch`, `W:Noctua` L42 |
| Primary Exhilarate | 1.2/s per stack, 3 stacks, 10 s | Impact status of a primary | `W:Primary_Exhilarate` |
| Exodia Brave | 5/s for 4 s, 3 stacks | zaw heavy kill | `W:Exodia_Brave` |
| Xata Invocation | 1/s per enemy hit, at most 10/s, 20 s | tome alternate fire; works with Noctua; blocked for 1 s more after a channelled ability ends | `W:Xata_Invocation` |
| Noctua Swarm | 2/s per living enemy in the zone, at most 20/s | works with Noctua | `W:Noctua_Swarm` |
| Arcane Transposition | 6/s for health above 1,000 | off "while using a Channeled Ability that prevents Energy from being regenerated"; **not** paused by casts | `W:Arcane_Transposition` |
| Rally Point (Styanax) | 3/s × Strength | – | `W:Rally_Point` |
| Rift Plane (Limbo) | 2/s | also 10 per enemy Limbo kills in the Rift | `W:Energy_Capacity` |
| Inspiration (Octavia) | 1/s for 30 s after any cast | (added by verifier) | `W:Energy_Capacity` |
| Cathode Grace (Gyre) | 1.5/s × Strength | – | `W:Cathode_Grace` |
| Squad Energy Restore, large | 100 every 7.5 s, four times | blocked also by Artemis Bow | `W:Squad_Energy_Restore` |

Not in the table, no values collected (added by verifier): Thurible and Warding Thurible (Harrow) and Energy Vampire (Trinity), which count as pulses.

- Verification: corrected (2026-12-29): all rows compared with their pages and `M:Mods/data`, `M:Arcane/data`: 15 of 15 values right. The table is not complete; the row for Octavia and the line above are mine.

### 5.3 Instant sources (work with every energy weapon)

| Source | Value | Page |
|---|---|---|
| Energy orb | small 25, large 50. Enemies drop a small one with "about 15%"; an Eximus always drops one more. A count of 159 kills on the same page found 9.43 % | `W:Pickups` L95-97, L326 |
| Amber Archon Shard | orb +50 % (+75 % Tauforged) | `W:Pickups` L99 |
| Energizing Shot | orbs shot with it +110 %; not on Glory, Balefire, Noctua (38.6); "Regulators cannot shoot Energy Orbs" | `W:Energizing_Shot`; `W:Exalted_Weapon`; `W:Regulators` L45 |
| Nourish | all sources × 2.0 (subsumed × 1.6), with Strength | `W:Nourish` |
| Arcane Energize | on an orb: 60 % chance of 150, 15 s cooldown | `W:Arcane_Energize` |
| Equilibrium | health orbs give 110 % of their value as energy | `W:Equilibrium` |
| Rage, Hunter Adrenaline | 40 % and 45 % of damage taken to health; together 85 % | `W:Rage` |
| Sharpshooter | +15 per weak-point kill (sniper mod; fits Neutralizer) | `W:Sharpshooter` |
| Spellbound Harvest | 50 × Strength when Spellbind hits four enemies | `W:Spellbound_Harvest` |
| Brightbonnet (Nokko) | 15 × Strength per pulse, one pulse every 3 s | `W:Brightbonnet` |
| Emergence Dissipate | 10 per enemy hit | `W:Emergence_Dissipate` |
| Entropy, Blight (syndicate weapons) | 25 % of the rank-0 maximum per burst; Entropy also raises the maximum by 25 % for 30 s | `W:Entropy`, `W:Blight` |
| Death Orb with a Prime frame | 250 | `W:Energy_Capacity` |

Not in the table, no values collected (added by verifier): Razor Gyre (Caliban), Guided Effigy (Chroma), Bloodletting (Garuda), Kinetic Plating (Gauss), Voracious Metastasis (Helminth), Juice (K-Drive), Dagath's passive (35 % chance of +300 % on an orb), and everything that creates orbs (`W:Energy_Capacity` §Creating Energy Orbs).

- Verification: corrected (2026-12-29): all 13 rows compared with their pages; values right. The list is not complete either.

Free or cheaper casts change only the activation, not the drain: Inner Might ("Will only apply to the initial energy cost of Channeled Abilities"), Arcane Steadfast ("Channeled Abilities will only have their initial cast be free").

**What it takes to run for ever** (calc, orbs of 25, no other source): at a drain of 15/s 0.6 orbs per second, which is 4 kills per second at a 15 % drop rate; at the floor (3.75/s) 1 kill per second. At 5/s: 1.33 and 0.33 kills per second; at 2.5/s: 0.67 and 0.17.
Arcane Energize adds on average 150 / (15 + 1 / (0.6 λ)) per second for λ orbs per second: 3.1/s at 0.05, 5.7/s at 0.15.
- Verification: confirmed (2026-12-29): rates and the Energize formula recomputed; Inner Might and Arcane Steadfast quotes found.

### 5.4 What takes energy away

Magnetic status on the player: 120 over 3 s; fields of Energy Leech Eximus 30; Energy Reduction and "Constricted": maximum −75 %; Nightmare Energy Drain 15/s (all `W:Energy_Capacity` §Energy Drain). Mission conditions; leave out.
- Verification: confirmed (2026-12-29): quotes found on `W:Energy_Capacity` L392-407.

### 5.5 Proposed model

```text
E-energy  state: pool e (energy, or shields for Balefire, or the gauge of the weapon), starts at e0 (input, default E_max)
  on activation          e −= C_act
  between events         e += (I_inst + I_pass·[weapon allows passive]) · dt − M·dt        e ≤ E_max
                         I_pass = 0 for 1 s after each cast
  channelled weapon      ends at e = 0
  shot weapon            a shot needs e ≥ C_shot; Artemis Bow ends when e < C_shot, the others wait (assumed)
closed form, constant income, net loss L = M − I (or C_shot·EFR − I):
  L ≤ 0                  runs for ever, ρ_E = 1
  L > 0                  t_on = (e0 − C_act) / L ;    share of a fight of length T:  ρ_E = min(1, t_on / T)
  repeated use           t_off = e_r / I_off ;        ρ_E = t_on(e_r) / (t_on(e_r) + t_off)
```

Example (calc): Peacemaker without efficiency, Primed Flow, Energy Nexus and Wellspring (8/s while off): 26.8 s on, 53.4 s off, ρ_E = 0.33. At the floor: 112.3 s on, 53.4 s off, 0.68. The limits for a large bar are I_off / (I_off + M): 0.35 and 0.68.
- Verification: confirmed (2026-12-29): the closed form re-derived, the example recomputed (26.8, 53.4, 0.33; 112.3, 53.4, 0.68; limits 0.35 and 0.68). For Balefire the shields also recharge (R3-EB-06), so `I` is not 0 there.

---

# Part B. Enemy parts that break or change

## 6. Ordinary enemies

"Before" and "after" are multipliers of `W:Enemy_Body_Parts` (EBP) unless another page is named. Health values are base values.

| Enemy (`id`) | Part | Health or condition | Before | After | Other effect | Source |
|---|---|---|---|---|---|---|
| **Deimos Saxum**, Deimos Saxum Rex (`infestation:`) | two Femurs (shoulders) | unknown | Body **0.2x**, Femur 1x, all status immune | one broken: the other Femur **2x**; both broken: Body **1x**, broken Femurs 2x (module) | status works only after both are broken; then "heavy damage over time in this state, effectively bleeding out", rate unknown; regenerates 2 %/s after 10 s without damage | EBP L715, L727-728; `W:Deimos_Saxum` L14-16; `M:` `Multis`; U29 patch note "Femurs must be destroyed first before Status Effects will affect the Saxum" |
| **Nox** (`grineer:Nox`) | Helmet | unknown | Helmet 2x, overguard up | Head **3x** | "will immediately remove all of their Overguard"; the helmet can be destroyed while overguard is up (patch note 31.6, `W:Overguard` L393) | EBP footnote ²; `W:Nox` L18; `W:Overguard` L60 |
| Demolisher Nox (`grineer:Demolisher Nox`) | Helmet | unknown | as above | as above | excepted from the overguard rule | `W:Overguard` L60 |
| **Scaldra Dedicant** (`scaldra:`) | glass ampule (Abdominal Flask) | **200, scales with level** | 1.5x, +1 crit tier, headcrit, 30 % reduction (effective 1.05x) | no longer a weak point or crit spot; hitbox gone (footnote ⁵, see R3-EB-17) | all overguard removed; +100 % fire rate | `W:Scaldra_Dedicant` L12-17; EBP L933, L951-952 |
| Scaldra Dedicant; Scaldra Screamer | Backpack | **200** (EBP, scaling not stated) | Dedicant: effective 1.05x (1.5 × 0.7). Screamer: EBP gives 1.5x **without** the reduction; its page and the module (1x) imply a lower value while intact | **1.5x** | no visual sign | EBP footnote ⁴; both unit pages ("causing its body part multiplier to become 1.5x"); `M:` "Backpack (intact): 1x", "(damaged): 1.5x" |
| Scaldra Jaeger, Scaldra Barbican | Backpack | 200; "rupture after suffering even slight damage" | 1.5x, +1 crit tier (module: 3x) | not stated (body behind it, 1x, assumed) | – | EBP; `W:Scaldra_Jaeger` L17-18; `W:Scaldra_Barbican` L12-13 |
| Scaldra Barbican | Efervon shield | **5 ranged hits** on its glowing spot | 0x, blocks punch-through | gone | bursts for Blast in about 5 m | EBP footnote ²; `W:Scaldra_Barbican` L10-11 |
| Scaldra TI-92 | Turret | own pool, value unknown | 0.667x, no armor, no crits | – | main body separate | EBP footnote ⁶ |
| **Rogue Culverin**, Elementa Culverin (`themurmur:`) | two arm canisters | unknown; Eximus: only once overguard is gone | 1.5x, +1 crit tier (module: 3x) | the arm and the weak point are gone | **both gone: dies within 3 s**, explodes for 27 % of max health of enemies in 10 m | `W:Rogue_Culverin` L13-17; EBP footnote ² |
| Rogue Voidrig, Rogue Bonewidow, their Deimos, Descendia and Demolisher records | arms, shoulder pads | "enough damage" | arms have weak spots, value unknown | pads gone: "additional weak spots", value unknown | the mech picks its arms up and reattaches them | `W:Necramech_(Enemy)` L72, L100; `W:Rogue_Bonewidow` L20 |
| **Aerolyst** (`sentient:Aerolyst`) | eight canisters | unknown | Canister 1x (non-body), **body and head immune** | Body 1x, Head 1x | open for **10 s**, then the canisters are back and it is immune again. Electricity and Gas status "are extremely effective at destroying the canisters" (L23), so damage over time reaches them. The three Fornax relatives have none | `W:Aerolyst` L12; EBP footnote ¹ |
| Symbilyst, Anu Symbilyst | shield arm | unknown | Shield 1x (non-body), hits near its middle count several times | gone with the arm, grows back "after a short time" | – | EBP footnote ²; `W:Symbilyst` L23 |
| Undying Flyer (and its Ancient and Deimos records) | Head | unknown | 2x | **0x** (the module has 0.0x from the start; the table wins) | toxin cloud; the jetpack is 0x at all times | EBP footnote ¹ (Infested); `M:` `Multis` |
| Techrot Skuzzi | two speakers | unknown | 1x, +1 crit tier (module: 1.5x) | gone | EBP: "disabling Skuzzi abilities"; unit page: its aura shrinks ("massively reduce the radius"), or is cancelled if it runs | EBP footnote ⁴; `W:Techrot_Skuzzi` L17 |
| Ghoul Expired and variants | two bombs | unknown | 1x (non-body) | gone, explodes | **dies when both have exploded** | EBP footnote ¹ (Grineer) |
| Scyto Raknoid | glue sac | bursts at **50 % of the main health** | 2x | Innards 2x | invulnerable for the length of the animation; "It is possible to kill it in a single hit" (L19), so this is no health gate; innate 50 % reduction (L14) | `W:Scyto_Raknoid` L10-19; EBP footnote ² |
| Ambulas (`corpus:Ambulas`), the unit deployed on Pluto and the boss | nine armor plates | unknown | – | exposed area takes direct damage | gun and back drop **by ten when its shields are down**: 0.1x to 0.01x, 0.5x to 0.05x | `W:Ambulas` L47-48; EBP has only the first values |
| **Tusk Thumper**, Bull, Doma (`grineer:`), Narmer Thumper Doma (`narmer:`) | four knee plates, then four leg weak spots | plate unknown; **each weak spot a quarter of the main health**, closes when empty | body immune; the plate counts as a headshot for Incarnon weapons | weak spot, value unknown, no headshot | surplus damage on a finished leg is lost; cannon and autocannon have their own hitpoints | `W:Tusk_Thumper` L12, L15, L63; also `round3-enemies.md` R3-EN-19 |
| Ancient Thumper (`sumpdazannah:`) | four knee pads | **1,000** | – | leg | gates at 75, 50, 25, 1 % | `round3-enemies.md` R3-EN-13 |
| The Severed Warden (`themurmur:`) | three arms | unknown | Arms 1x, body 0x | gone | dies when all three are off, sometimes after one or two; cause unknown | `W:The_Severed_Warden` L12-14 |
| Taro Ranger Crewman (Railjack) | Jetpack | **200** | 1x | gone | "Takes 2 extra hits that bypass shields" | EBP footnote ¹ |
| Outrider (8 records, Railjack) | four red nodes | unknown | 15x | gone | each takes **50 % of the current health**; four together 93.75 % (calc: 50, 75, 87.5, 93.75) | EBP footnote ³; `W:Outrider` L17-19 |
| Skold, Vorac and Orm Crewships (Railjack) | three shield generators, **15x** on the Skold (EBP) | unknown (object health stated only for the Skold) | ship immune | ship takes damage | – | `W:Crewship` L16; EBP L423; `W:Damage/Object` |
| Gokstad Crewships (4 records, Railjack; added by verifier) | engines | unknown | 5x | **0x** | tail end 0.25x (module) | `M:` "Engines: 5.0x", "Destroyed Engine: 0.0x"; EBP L421 |
| Ogma, Tusk Ogma, Ogma Elite (Archwing) | front plate; two arms | unknown | – | sensor array **3x** | – | `W:Ogma` L14-18; `M:` "Machine: 3.0x" |
| Gox (8 records, Archwing) | two arms | unknown | – | gone | explodes "after a couple of seconds" when both are off | `W:Gox` L16-17 |
| Dargyn (Archwing, Plains) | front dome | unknown | – | exposes the pilot | – | `W:Dargyn_(Enemy)` L15 |

**Parts that only show at times**, without breaking: Techrot Matmas gas sacs 1.5x while hovering (`W:Techrot_Matmas` L11-14); Deimos Genetrix eye, value unknown (L23); The Unseeing Herald's orb 2x "only exposed while the Herald is attacking" (L12);
The Fragmented's teal spheres 2x during named attacks; Juggernaut belly 10x "before performing its ground stomp", while the maw takes damage at all times and status only when open (`W:Juggernaut` L32-34); Commandeered Caliban's hand, Ember's flame, Trinity's hand while casting (`W:Commandeered_Prime`).
**Kuva Guardian** (`grineer:Kuva Guardian`): immune to everything until a Void Sling disarms it, and again when it picks up its weapon (`W:Kuva_Guardian` L15-20); the table lists Body 1x and Head 3x. **Conculyst**: 50 % reduction during its whirlwind (L25).

**Break, but no effect on weapon damage:** helmets of Crewman ("No critical headshot bonus, even with exposed face": 3x before and after), Comba and Scrambus (only the aura goes), Optio's jetpack, the Projector Drone of the Nullifier Crewman (its bubble blocks shots from outside), Datalyst (cosmetic).

- Verification: corrected (2026-12-29): all 26 rows of the draft compared with `W:Enemy_Body_Parts` (rev 2839221), the unit pages and the `Multis` of the modules, both parsed by script. 19 rows stand as written; six are corrected (Screamer backpack, Undying Flyer, Skuzzi, Scyto Raknoid, the Thumper ids, the crewships), one is new (Gokstad engines), and the Aerolyst row has an addition.

## 7. Bosses with parts or phases

| Boss (`id`) | Parts | Rule | Carry-over | Source |
|---|---|---|---|---|
| Eidolon Teralyst | 4 Synovia | shield first (operator only), then each Synovia takes **20 %** of max health; body open after all four | none; body has the last 20 % | `W:Eidolon_Teralyst` L123-144 |
| Eidolon Gantulyst, Hydrolyst | 6 Synovia | **1/7** of max health each | none; body has the last 1/7 | `W:Eidolon_Gantulyst` L94-108; `W:Eidolon_Hydrolyst` L88, L98-103 |
| Ropalolyst | 2 Synovia, 1x | one broken opens a 3 s window for a mission laser; whole body open on the third landing | – | `W:Ropalolyst` L72-75 |
| Hunhullus | Synovia on knees and chest | **7,000 base, scaled**; 2x and headcrit 2x; destroying them opens the three health bars; the two on the chest count as one ("Destroying either one will cause the other to shatter", L31) | own pool | `W:Hunhullus` L16, L31 |
| Lephantis | 3 heads, each with a record of 1,200 base health; then phase 2 | body 0x; a head takes damage only while it attacks; the Grineer head's face 2x | own pools | `W:Lephantis` L68-78; `M:enemies/infestation` |
| Hemocyte | 3 heads | the same; "Each head has its own health"; the weak spots are immune to all status (already in `05` §4.4) | own pools | `W:Hemocyte` L19 |
| H-09 Efervon Tank | 8 nodes, 1.5x, +1 crit tier | immune until **6** are gone; then chassis 0.15x; nodes grow back for the second half of the bar | – | `W:H-09_Efervon_Tank` L21-23 |
| H-09 Efervon Tank (Techrot) | Proboscis, 1x, no armor, own pool | each broken one takes **5 % of max health**; 30 s immune after each third | – | EBP footnote ⁷; L26-28 |
| H-04 Efervon Tank | 8 vents | immune until all are gone | – | `W:H-04_Efervon_Tank` L12 |
| Lieutenant Lech Kril | coolant pack (object: no crit, no status), 4 pipes | immune; each pipe opens a short frozen window that ends after "a small amount of damage" or any Heat; open for good after four | – | `W:Lieutenant_Lech_Kril` L41-48; `W:Damage/Object` |
| General Sargas Ruk | 3 exhausts in fixed order | body 0x; each is a third of the bar, open only during attacks | per third | `W:General_Sargas_Ruk` L72-76 |
| Councilor Vay Hek (drone) | face, backpack | open 10 s during a broadcast, closed after 35 % of his health or for 6 s | – | `W:Councilor_Vay_Hek` L95-118 |
| Jackal, Corrupted Jackal, Terra Jackal | 4 legs | body immune; a broken leg opens a Parazon stab, four stabs win | none | `W:Jackal` L33-48 |
| Exploiter Orb | 4 vents (object health), then the hull | iced vents immune; later a third of her health per overheat | per third | `W:Exploiter_Orb` L76-106; `W:Damage/Object` |
| Profit-Taker Orb | legs, pylons (object) | body immune while pylons stand; gates at 75, 50, 25 % | per quarter | `W:Profit-Taker_Orb` L80-90 |
| Orowyrm | 3 rings (object health) | one set per health bar | per bar | `W:Orowyrm` L52 |
| Lynx | the Lynx Ospreys around it | immune until they are destroyed | – | `W:Lynx` L34 |
| Mutalist Alad V | collar | immune while he wears it; Slash, Toxin and Heat status already placed keep working | – | `W:Mutalist_Alad_V` L110-114 |
| Razorback | – | immune until a hacked Bursa hits it, then open for "up to 25% of its health bar"; four rounds | per quarter | `W:Razorback` L84 |

**Missed by the researcher** (added by verifier; found by a keyword scan of all 575 pages, not read in full):

| Enemy | Rule | Source |
|---|---|---|
| Captain Vor (Tolstoj) | four health bars; immune after the first and the third until his guards or batteries are dead | `W:Captain_Vor` L103-109 |
| Kela De Thaym | immune after each third of her health, until the orbital-strike puzzle is solved | `W:Kela_De_Thaym` L94-102 |
| Archons Amar, Boreal, Nira | immune while the summoned Sentients live | `W:Archon_Amar` L36, `W:Archon_Boreal` L31, `W:Archon_Nira` L32 |
| Orphix | after half its health it closes until all Resonators are destroyed | `W:Orphix` L28 |
| Narmer Commander | "complete damage immunity until" its three Vomvalysts are destroyed | `W:Narmer_Commander` L12 |
| Zealoid Prelate | immune outside the light of Arlo's Flame | `W:Zealoid_Prelate` L25, L34 |
| Infested Oni, Dax Equitem, Gruzzling | immune after a health bar (Oni, Dax) or at half health (Gruzzling) | their pages, L13, L13, L6 |
| Manic, Drekar Manic, Nightwatch Manic | one instance takes at most **1/3 of the maximum health**, then it is invincible and cloaked | `W:Manic` L46; R3-EB-22 |

Sprag, Ven'kra Tel (body 0x, head 1.5x, jetpack 1x) and the Raptors (backs immune) only have immune areas; `W:Enemy_Body_Parts` has the first two.

- Verification: corrected (2026-12-29): all 19 rows compared with their pages; 16 stand, three are corrected (Hunhullus, Hemocyte, Razorback). The list was not complete, see the table above; it may still not be.

Damage to one leg, arm or head cannot be split evenly, and surplus is lost where the page says that the part closes. That sets a minimum number of hits: 8 for a Tusk Thumper (4 plates, 4 spots), 5 for a Teralyst.

## 8. What the enemy model in `05` needs

```text
part:   + count                      number of equal parts (8 canisters, 4 legs)
        + hp            {kind: own(base, curve) | share(x of max health) | hits(n) | at_main_health(x) | unknown}
        + on_main       {none | same damage | percent_of_max(x) | percent_of_current(x)}     what breaking or hitting does to the main pool
        + regrow        seconds, or none
state:  list of states; each names the broken parts it needs and overrides fields:
            part P, h, tier_add, part_dr, is_weak_point, exists;   enemy: invulnerable, status_ok, overguard := 0, dot (rate), dies_after (s)
windows: open for t_open, closed for t_closed (optional; else "always open", flagged)
gates:  fractions of max health that one hit or one part cannot pass
input:  enemy_state = intact | broken | fight ;   aim_order = parts first (default where breaking pays) | target part only
```

- **Steady views** (`dps_burst`, `dps_sustained`) use one state. Default: `broken` where breaking is the normal way to kill the enemy (Saxum, Nox, Dedicant, Aerolyst, Thumpers), else `intact`. The other state is one click away and the panel says which one is shown.
- **The layered pass** (TTK) walks the states: own pools are depleted first, with overflow lost, then the state changes. A part without a known health needs a typed value; without it TTK carries the flag "part health unknown".
- Hits on a part with its own pool: whether they also lower the main health is stated only for the Synovia, the Thumper legs, the red nodes and the proboscis. Default for the rest: no (assumed), flagged.

**Example (calc, spec curves, level 100, no Steel Path).** Scaldra Dedicant: health 588,971, overguard 357,680, ampule 58,897. Breaking the ampule costs a sixth of the overguard and saves all of it, 38 % of the total pool (raw pools: armor, the 30 % reduction and the 1.5x of the ampule are left out).
Nox: health 103,070, overguard 81,291. Tusk Thumper: 2,650,369, that is 662,592 per leg.
- Verification: confirmed (2026-12-29): the seven numbers recomputed from `05` E-5.2 (multipliers 294.485 and 16,258.17 at level 100) and the module's base values (2,000, 22, 200, 350, 5, 9,000). The proposal needs two more things: a gate per instance (`max_per_instance`, Manic) and an immunity that depends on other units ("immune until ...").

---

## 9. Findings

No finding is critical by the measure of the earlier rounds (wrong for every weapon). The verdicts stand below the table.

| Id | Severity | Spec location | Problem and evidence | Proposed rule | Confidence |
|---|---|---|---|---|---|
| **R3-EB-01** | major | `06` §11.3 (last paragraph and table), EC-06-54; `00` §1.3; `08` §8.1 | "Energy is out of scope (overview 1.3), so energy costs never stop the schedule", but the list of `00` §1.3 does not name energy at all. Eight abilities drain per second and four weapons pay per shot (3.1); an unmodded Mesa has 8.3 s of the default 20 s window | pool of 5.5 as an optional limit: outputs `time_to_empty`, `net_energy_rate`, `rho_energy`, and `dps_sustained × ρ_E`. Keep today's number as "while active". Needs drain table 3.1 | high for costs; the choice of default is the manager's |
| **R3-EB-02** | major | `04` §5.6 (Enraged), D-413; `08` sustained | Enraged has the bonus +3.50 but no time limit: 15 s on, then a cooldown "equal to the length of time Hysteria was active". No drain, 50 energy | ρ = 0.5 for sustained DPS at any Duration (both times scale with it); buff window 15 s · D | high |
| **R3-EB-03** | major | `06` §11.3 (Lizzie row, "infinite"), OQ-614 | Lizzie has 275 units and stops when they are gone; 55 per timed cast; no energy drain | gauge weapon, 275, cost 1 and 2; refill input "timed casts per minute" (default 0 gives 34.4 s of flame) | high for the gauge; unknown whether magazine mods or ammo efficiency change it |
| **R3-EB-04** | major | `07` §9.8, `01` Table 4.3-A | Shadow Claws last 75 to 100 s and cannot be extended; Desert Wind up to 120 s per use; neither depends on Efficiency or Duration | `t_active_max` per weapon and a statement that energy inputs do not act | high |
| **R3-EB-05** | major | `07` §8.1 (`cycle_loop`, OQ-727), `08` | pseudo-exalted weapons are casts: 25, 25/12.5/6.25, 12 or 6 per mark; Rubble Heap 0 | cost per strike in the attack record; output damage per energy; upper bound of casts from the pool | high |
| **R3-EB-06** | major | `06` §11.3 (Balefire Charger) | infinite in the spec; 100 or 200 shields per shot, 17 or 8 shots from Hildryn's bar. Recharge is 104 shields/s after a 1 s delay, 4 s once the shields were empty (`W:Shield` L94-100: 15 + 5 % of the maximum), but no page says whether spending shields restarts the delay; an energy orb gives 25 shields and resets the delay. At 0 shields the weapon is put away | shield pool, input for recharge while firing (default none); Balefire Surge +250 × Strength per fully charged direct hit pays for itself (cost 200) | high for costs, low for recharge |
| **R3-EB-07** | major | `07` §8.1 (`slide_loop`) for Exalted Blade; `06` for Glory's alternate fire | each slide costs 25 ε extra: one slide per second is 27.5/s instead of 2.5/s. Glory's alternate fire costs 25 ε every 1.5 s, 16.7/s on top of 5/s | extra cost per strike | high |
| **R3-EB-08** | major | `04` §5.4 (Primary Overcharge, "(c) while energy ≥ 90 %") and `10` SI-01 | the arcane counts as permanent under `all_max`, but the weapon that carries it empties the bar: Artemis Bow from a full bar with Primed Flow keeps it for **2 shots**, the Prime for 3, Neutralizer for 7; without mods Artemis Bow never has it, because switching on costs 50 of 265 (calc, no income) | read the condition from the pool when R3-EB-01 is on; same for Secondary Surge (energy left after the cast). Not for effects that ask for the **maximum** energy (Paladin Virtue > 700, Carnage Reign, the violet shard): the pool does not change those | high for the arithmetic; that these weapons accept the arcane is inferred from "can be equipped with primary mods and Arcane Enhancements" |
| R3-EB-09 | minor | `10` §5.1 (snapshot list), new rule | when Efficiency is read: two pages disagree (section 2) | live for Peacemaker; at cast for Noctua, Balefire, Aegis Storm and, flagged, the rest; Duration live, except Haven and Aegis Storm (at cast) | medium |
| R3-EB-10 | minor | `06` §11.3, `M:` import | `AmmoCost` means energy for Artemis Bow (15), shields for Balefire (100) and rounds for the others | field `cost_unit` with the values energy, shield, round, gauge. `06` E-6.7 multiplies `cost0` by (1 − ammo efficiency): that must not touch a cost in energy (stated for Noctua and Corecracker, `W:Arcane_Pistoleer` L38; assumed for the other two) | high; medium for Artemis Bow |
| **R3-EB-11** | major | `05` §4.3, EC-05-83, EC-05-85 | "Breakable parts ... are modelled unbroken; breaking is out of scope (needs an action)". Shooting is the action | states and part pools of section 8 | high for the need |
| **R3-EB-12** | major | `05` §4.3, §4.4 | Deimos Saxum: body 0.2x is only the first phase; five times the damage after both Femurs; the spec has VIR immunity but not the immunity to every status before that | two states; `status_ok = false` in the first | high; Femur health and bleed rate unknown |
| **R3-EB-13** | major | `05` §8, EC-05-24 | Nox and Dedicant lose all overguard when the glass breaks; the spec calls it out of scope. For a Dedicant at level 100 that is 357,680 against an ampule of 58,897 | `on break: overguard := 0`; Nox head 2x to 3x | high for the rule; Nox helmet health unknown |
| **R3-EB-14** | major | `05` §4.3 | Aerolyst has Body 1x and Head 1x and no word of the immunity: the app shows full damage on a target that takes none until eight canisters are gone, then for 10 s | states "closed" (body 0) and "open" (10 s); Canister part as the default target when closed | high; canister health unknown |
| **R3-EB-15** | major | `05` §4.3, `08` §7 | Rogue Culverin (and Ghoul Expired) die from losing two parts, whatever health is left | `dies_after = 3 s` when both are broken; TTK = the smaller of both ways | high; part health unknown |
| **R3-EB-16** | major | `05` §4.3, `08` §7 | parts that hold a share of the main health without carry-over: Tusk Thumpers (4 × 25 %), Eidolons (20 % or 1/7), Ruk, Jackal; parts that take a share: Outrider 50 % of current, proboscis 5 % | `hp = share(x)`, `on_main`, `gates`; extends AC-125 and R3-EN-13, R3-EN-19 | high |
| R3-EB-17 | minor | `05` §4.3 | Dedicant backpack: 1.05x becomes 1.5x after 200 health; the flask stops being a weak point. EBP gives both parts of the Dedicant footnote ⁴ and leaves ⁵ ("destroying all Overguard, removing hitbox") without a row, so the flask should carry ⁵ | two states; the flask by ⁵, flagged as a slip of the table | high |
| R3-EB-18 | minor | `05` §4.3 | Jaeger and Barbican backpack: table 1.5x, module 3x; Culverin canisters 1.5x against 3x; Skuzzi speakers 1x against 1.5x; Undying Flyer head 2x against 0x. The backpacks burst "after even slight damage" | table (already the spec's order); 200 health; then body | high |
| R3-EB-19 | minor | `05` §4.3 | Ambulas gun and back lose a factor of ten when its shields are down | condition `shields_up` on the part | medium (one page) |
| R3-EB-20 | minor | `05` §4.3 | parts exposed only at times are treated as always there (section 6) | flag `exposed_only_when` with its text; no uptime, no source gives one | high |
| R3-EB-21 | minor | `05` §4.3, §4.5 | enemies that start or become immune (H-04 and H-09 tanks, Lech Kril, Lynx, Mutalist Alad V, Razorback, Kuva Guardian, and those in the second table of section 7) read as damageable | flag "immune until ...", shown beside the result | high |
| **R3-EB-22** (added by verifier) | major | `05` §4.5, `08` §7 | Manics take at most a third of their maximum health from one instance and then turn invincible and cloaked (`W:Manic` L46: "Players can only deal 1/3 of their max health before Manics become invincible and cloaked"); `05` knows only their Radiation immunity. A one-shot kill in the TTK is impossible: at least three instances | gate per instance `max_per_instance = 1/3`; ids `grineer:` Grineer Manic, Drekar Manic, Nightwatch Manic; length of the invincible time unknown | medium (one page, no test; whether Manic Bombards share it is not said) |
| R3-EB-23 (added by verifier) | minor | `05` §4.3, §4.5 (row "Scaldra Dedicant, Scaldra Screamer", `part_dr` 0.30) | the current table gives the 30 % reduction only to the Dedicant; the Screamer's row has footnote ¹ alone, and so had the revision of 2026-09-23 | `part_dr` 0.30 for the Dedicant only; Screamer 1.5x, flagged: its page says that a broken backpack becomes 1.5x, which implies less before | medium |

**Verdicts.**

- R3-EB-01. Verification: confirmed (2026-12-29): spec sentence and table read; drains and costs seen on 12 pages; 8.3 s recomputed against `t_win` = 20 (`00` L348). Added: `00` §1.3 does not mention energy, so the reference in `06` is empty.
- R3-EB-02. Verification: confirmed (2026-12-29): `W:Enraged` table and Notes; both columns carry the Duration icon and the cooldown equals the active time, so 0.5 holds for every Duration; `04` L1487 has only the bonus.
- R3-EB-03. Verification: confirmed (2026-12-29): `Magazine` 275, `AmmoCost` 1 and 2, `FireRate` 8 in the module; 55 per timed cast on both pages.
- R3-EB-04. Verification: corrected (2026-12-29): Shadow Claws as written; the end of Desert Wind is not only assumed (`W:Desert_Wind` L29), confidence raised.
- R3-EB-05. Verification: confirmed (2026-12-29): five ability pages, `M:Ability/data`; register AC-10 and AC-105 treat combo and cadence, not cost.
- R3-EB-06. Verification: corrected (2026-12-29): the charged cost of 200 is settled by a patch note; added the 4 s delay after empty shields and that the weapon is put away at 0. 17 and 8 shots recomputed.
- R3-EB-07. Verification: confirmed (2026-12-29): `W:Exalted_Blade` L25, `W:Glory_on_High` L29-31; 27.5/s and 16.7/s recomputed.
- R3-EB-08. Verification: corrected (2026-12-29): shot counts recomputed; Paladin Virtue removed, it asks for the maximum (`10` SI-01; catalogue text "With Energy Max Over 700").
- R3-EB-09. Verification: corrected (2026-12-29): all statements and their edit histories opened; Hildryn's Duration is read at cast.
- R3-EB-10. Verification: corrected (2026-12-29): `AmmoCost` of the 36 records listed by script; added that ammo efficiency must not act on energy. The missing rows for Corecracker in `06` §11.3 are register AC-90.
- R3-EB-11. Verification: confirmed (2026-12-29): EC-05-83 and EC-05-85 read; quote exact.
- R3-EB-12. Verification: confirmed (2026-12-29): page, table footnotes, `Multis` and the Update 29 patch note; `05` §4.4 has only VIR for it.
- R3-EB-13. Verification: confirmed (2026-12-29): `W:Overguard` L60, `W:Nox`, `W:Scaldra_Dedicant`; numbers recomputed; EC-05-24 and `05` L811 call it out of scope.
- R3-EB-14. Verification: confirmed (2026-12-29): `W:Aerolyst` L6, L12, table row; `05` and `02` name the canisters only as non-body hitboxes.
- R3-EB-15. Verification: confirmed (2026-12-29): `W:Rogue_Culverin` L17; Ghoul Expired from the table footnote only.
- R3-EB-16. Verification: confirmed (2026-12-29): Thumper, Eidolon, Ruk, Jackal, Outrider and tank pages; AC-125 and R3-EN-13, -19 read. That surplus damage is lost is a reading of "closing up if its health pool is depleted", not a quote.
- R3-EB-17. Verification: corrected (2026-12-29): holds for the Dedicant; the Screamer moved to R3-EB-23. That the flask should carry footnote ⁵ is inferred from the text ("destroying all Overguard, removing hitbox").
- R3-EB-18. Verification: confirmed (2026-12-29): all pairs compared by script; one more found (Undying Flyer).
- R3-EB-19. Verification: confirmed (2026-12-29): `W:Ambulas` L48; nothing in `05` or the register.
- R3-EB-20. Verification: confirmed (2026-12-29): six unit pages; the Genetrix eye still has no value.
- R3-EB-21. Verification: corrected (2026-12-29): the listed bosses are right; the list was too short (section 7).
- R3-EB-22. Verification: confirmed (2026-12-29): found and sourced in this pass; `05` and the register searched for Manic. No second agent has checked it.
- R3-EB-23. Verification: confirmed (2026-12-29): found in this pass; two revisions of the table compared. No second agent has checked it.

## 10. In-game tests

### EB-T1 What do Neutralizer, Noctua and Corecracker do when energy is below the cost of a shot?
- Settles: section 4, R3-EB-01. Setup: Simulacrum, no energy regeneration, fire until nothing happens.
- Expected: the weapon stays and does not fire, or it is put away (as Artemis Bow).

### EB-T2 Is Efficiency read at cast for Exalted Blade, Hysteria, Primal Fury and Razorwing?
- Settles: R3-EB-09. Setup: E = D = 100 %, switch the weapon on, then gain Pax Bolt (+30 %) or Seismic Bond; time 100 energy.
- Expected: live: Exalted Blade goes from 2.5/s to 1.75/s, Hysteria from 5/s to 3.5/s; at cast: no change. Repeat with the buff before the cast.

### EB-T3 Does ammo efficiency lower the energy cost of a shot?
- For Noctua and Corecracker the wiki answers no (`W:Arcane_Pistoleer` L38, infinite ammo); the test is needed for Artemis Bow and Neutralizer.
- Setup: Artemis Bow and Neutralizer with Energized Munitions (75 %, works on Neutralizer's rounds: `W:Energized_Munitions` L25). Expected: 15 stays 15, or becomes 3.75.

### EB-T4 Balefire Charger: cost by charge, and recharge
- Setup: Hildryn, no Efficiency mods. Read the shields after an uncharged, a half-charged and a full shot, then watch when recharge starts.
- Expected: 100, about 150, 200 (settled by the Update 37 patch note; only the half charge is open); recharge 1 s after the shot, or never while the weapon is out.

### EB-T5 Lizzie's gauge
- Setup: full gauge, hold fire, time it; repeat with a magazine mod and with a fire-rate mod. Expected: 34.4 s; with +55 % magazine 53.3 s or no change.

### EB-T6 Deimos Saxum
- Setup: weapon without status; note the number on the body, on Femur 1, on Femur 2 after the first broke, and on the body after both. Add up the damage on each Femur.
- Expected: 0.2 : 1 : 2 : 1; the sum gives the Femur's health. Then stop shooting and read the bleed rate.

### EB-T7 Nox helmet and Dedicant ampule under overguard
- Setup: any level; shoot only the glass; add up the numbers. Expected: ampule 200 × health multiplier of the level; helmet unknown. Note whether the overguard bar falls while the glass is being hit, and whether the main health does after it.

### EB-T8 Aerolyst canisters and Rogue Culverin canisters
- Setup: add up the damage on one canister at two levels (gives base health and curve); check whether the main health falls with it; time the 10 s and the 3 s.

### EB-T9 Landslide
- Low priority: the wiki settles it (section 3.2).
- Setup: E = 100 %, punch six times without a pause. Expected: 25, 12.5, 6.25, 6.25, 6.25, 6.25; the other reading is 25, 12.5, 6.25, 25, 12.5, 6.25.

## 11. Open points

1. Part health without a source: Femurs, Nox helmet, canisters of Aerolyst and Culverin, Necramech arms, Skuzzi speakers, Symbilyst shield, plates of Ambulas and Tusk Thumpers, all boss parts except the Hunhullus Synovia, Lephantis' heads and the Ancient Thumper's pads. EB-T6 to T8 cover the most important.
2. Multiplier without a source: weak spots under the Necramech shoulder pads, Tusk Thumper leg spots, Genetrix eye.
3. Whether damage to a part with its own pool also lowers the main health (section 8).
4. The 200 health of Scaldra backpacks: fixed or scaled with the level. Only the ampule is said to scale. Whether the Screamer's backpack has the 30 % reduction (R3-EB-23).
5. Passive income during Neutralizer, Enraged, Guard Mode and Exalted Ironbride. `W:Neutralize` does not say; by the general rule a weapon without a drain per second does not block it (assumed yes for Neutralizer; `W:Energy_Siphon` L31 says the same: "Abilities with variable energy drain such as Artemis Bow ... do not interrupt energy siphon").
6. How many enemies die per second near a single target is not a property of the weapon, so orb income cannot be derived; it must be an input.
7. For the manager: is the energy limit on by default? I recommend showing both: DPS "while active" as today, and beside it time to empty and ρ_E, with income 0 until the user enters one.
8. Left out because they are no weapons of the Warframe: companions with own mod pages (Venari, Laika) and the twin Warframe of Sirius and Orion. Venari's claws cost nothing to keep; commanding a target costs 25 ε, an early revival up to 50 ε (`W:Venari` L19, L27).

## 12. Verification (2026-12-29)

- Verification of section 11: confirmed (2026-12-29): the open points are open; I found no source for any of them either. Point 7 is a decision, not a fact.

**Rebuilt by script** (own scripts, modules read with a Lua interpreter):

| What | Rows | Differ |
|---|---|---|
| the 36 exalted records: `Magazine`, `Reload`, `FireRate`, `AmmoCost` | 36 | 0 |
| ability costs against `M:Ability/data` | 22 | 1 (Ironbride 25 or 50, already noted) |
| example builds of section 2 | 7 | 0 |
| duration table and shot table of 3.3 | 13 + 6 | 0 beyond rounding; 4 cells added |
| values of mods and arcanes in 2 and 5 | 25 | 0 |
| orb rates, Energize, model example, level 100 pools | 21 numbers | 0 |
| enemy pages behind the module links | 1,101 records, 575 pages, 20 without a page | 0 |
| `Multis` against the table for the enemies of section 6 | 26 rows | 1 conflict not noted (Undying Flyer) |

**Read by hand:** the ability and weapon pages of 3.1 and 3.2; the energy pages of section 5; every unit and boss page of sections 6 and 7 at the cited lines; the edit histories of `W:Snapshotting`, `W:Channeled_Abilities`, `W:Seismic_Bond`, `W:Pax_Bolt`, `W:Balefire`, `W:Balefire_Charger`, `W:Enemy_Body_Parts`; the spec sections and register rows named in section 9.

**Verdicts of the findings:** 23 findings (two of them new, 22 and 23): 16 confirmed, 7 corrected (04, 06, 08, 09, 10, 17, 21), none refuted as a whole. Refuted parts stand below.

**Not checked:** the researcher's count of hits (943 lines on 285 pages); the pages behind my own keyword scan beyond the lines it printed, so the second table of section 7 can still lack an enemy; the values of the energy sources I only named; anything in the game. The sheets were searched again for energy costs and part names: no reading.

## 13. Refuted during verification

- "same for ... Paladin Virtue" (R3-EB-08): the perk asks for a maximum above 700, not for the current energy.
- "the number of marks one enemy can hold is not on the page" as an open question (3.2): a patch note of Update 38 says one.
- "nothing for single shots" for Balefire at zero shields, and "nothing explicit" for Desert Wind (section 4): patch notes and `W:Desert_Wind` say it.
- "Use 100 and 200, flagged" (3.1): the patch note of Update 37 settles 200; the 450 is older than that change.
- "Duration live for every channelled ability" (section 2): not for Haven and Aegis Storm.
- "effective 1.05x" for the backpack of the Scaldra Screamer (section 6): the table gives it no reduction.
