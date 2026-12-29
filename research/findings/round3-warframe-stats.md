Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: working out a warframe's stats from its build

Finding ids: `R3-WS-nn`. Tests: `WS-Tn`. `W:Page` is a page of wiki.warframe.com (cached in `research/external/cache/wiki/`, "/" as "__"); `M:Warframes`, `M:Mods`, `M:Arcane` are the data modules;
`U34` is `W:Update_34:_Abyss_of_Dagath` (DE's patch notes); `calc` is a python3 calculation made for this file.

Contents: 1 Scope and method · 2 Which stats are needed · 3 Formulas · 4 Base values · 5 Sources by stat · 6 Frames that work differently · 7 Three frames worked through · 8 Findings · 9 In-game tests · 10 Open points · 11 Verification · 12 Refuted during verification

---

## 1. Scope and method

**Question.** Can the calculator work out Ability Strength, Efficiency, Duration and Range, maximum energy, shields, health, armor, sprint speed and casting speed from the build, and which of them does a weapon rule read?

**Read.** `W:Abilities`, `W:Ability_Efficiency`, `W:Ability_Duration`, `W:Ability_Range`, `W:Energy_Capacity`, `W:Shield`, `W:Health`, `W:Armor`, `W:Sprint_Speed`, `W:Movement_Speed`, `W:Attributes`, `W:Maximization`, `W:Snapshotting`,
`W:Warframes` §Leveling Up, `W:Archon_Shard` §Shard Buffs, `W:Helminth` §Invigoration, the five Focus pages, `W:Arcane_Helmet`, `W:True_Master's_Font`, `W:Void_Fissure`, `W:Orokin_Moon`, the syndicate effects, and the pages of the mods, arcanes, passives and abilities named below.
In the project: `04`, `09`, `10`, the register, and the round-three files on energy cost (EB), flat damage (FL), augments (AU) and the weapon-bonus audit (WB).

**Tables.** `M:Warframes`, `M:Mods` and `M:Arcane` were loaded with a Lua parser. Sources were found in two ways: by `UpgradeTypes` tag and by the wording of the description, then compared (R3-WS-08). Conclave, Archwing, Plexus and K-Drive records were set aside.
The rank tables of 73 mod pages were compared by script with `x_max · (r + 1) / (R + 1)` (corrected in section 3.2: 118 pages were compared in the verification).

**Checks.** The base values were compared by script with DE's list of 95 entries (94 frames and Sevagoth's Shadow) in U34; 19 results of the formulas were compared with numbers the wiki or DE states (section 3.4).

**Evidence.** Almost everything here is **stated** by a page or a patch note. The only value whose page records a test is the rounding of armor. "Assumed" and UNVERIFIED mark my own readings.

**Not covered.** Archwing and operator stats. Necramechs only in section 6. Health and shield regeneration, damage reduction and shield gating, which no weapon rule reads. Current pools during a fight (energy flow is in EB). Mission modifiers. Community sheets: I did not search them for warframe stats.
I did not start the game.

---

## 2. Which stats are needed

| Stat | Weapon rules that read it | Needed? |
|---|---|---|
| **Ability Strength** | exalted weapons, every `× Str` buff, vulnerability and strip (04 §4.4, §5.6, §5.7); Arcane Expertise turns it into shields | yes |
| **Ability Duration** | drain of channelled weapons (EB §2); buff durations and so uptimes (04 E-4.10 `Dur_e`); **directly as a damage value**: Lavos passive SD +1.00 × Duration, Prismatic Gem SD +1.00 × Duration, Redline, reload speed of the Toxin Elemental Ward (`W:Elemental_Ward` L57, +35 % × Duration) | yes |
| **Ability Efficiency** | cost per cast or shot, drain (EB §2, §3). No damage value reads it | yes, only for the energy model |
| **Ability Range** | reach only: explosions of Glory (2 m), Balefire (3 m) and Whipclaw (5 m, capped at 10 m), ricochet of Neutralizer (10 m), Landslide (4, 6 and 8 m), Shattered Lash (12 m) | only for the multi-target mode (FL §8). It changes no number on a single target |
| **Maximum energy** | Primary Overcharge (0.35 % multishot per point); Violet shard (doubled above 500); Paladin Virtue (Angstrum, Atomos; over 700); Carnage Reign of Dual Toxocyst (hidden condition ≥ 200; the Lato perk of that name has none); Overcharge Blast (Stug, over 700: blast radius +50 %; added by verifier); Trinity's passive; pool of the energy model | yes |
| **Current energy** | Primary Overcharge (≥ 90 %); Secondary Surge (+0.5 % per point left after a cast) | default = maximum; else EB |
| **Maximum shields** | Aegis Gale (15 % × Str added to the base damage, no overshields); pool of Balefire; Parasitic Armor; companion shields through Link Redirection → Reinforced Bond | yes |
| **Current shields, overshields** | Melee Retaliation (steps of 200, overshields at half); Styanax passive (steps of 40, overshields count) | default: maximum shields, overshields 0 |
| **Overshields present** | Cascadia Overcharge; Haven Foray (Angstrum, Furis, Lato); Guardian's Might (Paris); Guardian's Promise (Anku, Skana: heavy attack efficiency +0.80; added by verifier) | condition; impossible without shields |
| **Own shield break** | Hoplite Virtue, Breacher's Opportunity, Steadfast Grit, Melee Assimilation; Shieldmaiden's Rush (Ack & Brunt: combo count chance while blocking; added by verifier) | condition; impossible without shields |
| **Maximum health** | Arcane Bellicose (Strength); Necrophagic Vigor ("based off of maximum health, NOT current health") | yes |
| **Current health** | Dreadful Killshot ("current health, including bonuses, not maximum health") | default = maximum |
| **Armor** | Primary Bulwark (above 1,000, full at 1,500); over 450: Fortress Salvo (Cestra multishot; Boar, Burston, Soma punch-through), Thane's Wrath, Armored Finisher, Templar's Wrath (Ack & Brunt: heavy attack efficiency +0.70; added by verifier), Stalwart Oak (Bo: combo count chance +3.00 while blocking; added by verifier); Arcane Battery (energy) | yes |
| **Sprint speed** | Swift Punishment (Latron), Deadly Pace (Paris): "the effect only requires 1.1 or higher". Speeding Bullet (Bronco, projectile speed +0.60; added by verifier): the text says 1.2, and no note corrects it | yes, one threshold that matters for damage |
| **Casting speed** | cast rhythm of Whipclaw ("affected by Casting Speed") and Shattered Lash ("scaled by Cast Speed, rather than Attack Speed") (AC-105); throw rate of Rumbled (R3-AU-38). Also the attacks of Celestial Clash (`W:Celestial_Clash`: "attacking ... affected by Casting Speed"), an ability of Sirius & Orion that the project does not model (added by verifier) | yes, for the first three |
| Movement speed, parkour, health regeneration, shield recharge, starting energy | no weapon rule found. Shield recharge matters only to Balefire in EB | no |
| Overguard | Secondary Dauntless, Steadfast Grit | typed (SI-01): it comes from abilities and hits, not from the build |

All ten stats of the question are read somewhere, and no eleventh is needed. Range can wait for the multi-target mode.

- Verification: corrected (2026-12-29): every row opened on its page or in the Incarnon catalogue; descriptions of all weapon mods and weapon arcanes in `M:Mods` and `M:Arcane` searched for these stats. No stated effect is wrong. Seven readers were missing and are added (six perks and Celestial Clash); none needs a new stat.

**How often a mod decides the condition** (calc over 121 frames at rank 30):

| Condition | No mods | Flow or Steel Fiber | Primed Flow, or all three Umbral mods |
|---|---|---|---|
| maximum energy > 500 | 0 | 25 | 100 |
| maximum energy > 700 | 0 | 0 | 30 |
| maximum energy ≥ 1,000 (cap of Primary Overcharge) | 0 | 0 | 0 |
| maximum energy ≥ 200 | 84 | – | – |
| armor > 450 | 11 | 51 | 68 |
| armor > 1,000 | 0 | 9 | 20 |
| armor ≥ 1,500 | 0 | 3 | 8 |
| sprint speed ≥ 1.1 | 58 | with Rush, or with Amalgam Serration: all 121 | – |
| health ≥ 1,350 (cap of Dreadful Killshot) | 2 (Inaros, Inaros Prime) | with Vitality 15 | 33 (three Umbral mods) |

The base values alone therefore give the wrong answer for many builds.

- Verification: confirmed (2026-12-29): recounted with a script of my own from `M:Warframes`: every count agrees. The table counts Sirius & Orion once, with the values of Sirius (R3-WS-15).

---

## 3. Formulas

### 3.1 The rule that changed in Update 34

"Health, Shield, Energy, and Armor Mods apply to the stats of Warframes at their current rank" (U34). A percent bonus multiplies the value **at the current rank, rank bonus included**. At rank 30 that is the rank-30 value, not the rank-0 value.
`W:Health` agrees: "Total Health = (Base Health + Warframe Rank Bonuses) × (1 + Modifier from Mods) + Other Bonuses".

- Verification: confirmed (2026-12-29): both quotes read (U34 L97 and L1240).

### 3.2 Proposal

```text
E-WS.1  base at rank 30          X30 = M:Warframes <X>Rank30 if present, else X + (100 health, 100 shield, 50 energy, 0 armor)

E-WS.2  Ability stats            Str = 1 + innate + ΣStr     Dur = 1 + ΣDur     Rng = 1 + ΣRng     Eff = 1 + ΣEff
        Parasitic Link:          Str := Str · (1 + 0.25·Str_Nidus)                                  (04 E-4.10)
        Void Fissure buff:       Str := 2·Str, Rng := 2·Rng, after everything else (Str_Nidus above is then doubled too)
        Arcane Sculptor active:  Eff := 1.25 + 0.10·r   (SET, not added)
        no cap on Str, Dur, Rng; keep Eff uncapped, clamp only inside the cost formulas:
        cost = C0·clamp(2 − Eff, 0.25, 1.75)            drain = M0·clamp((2 − Eff)/Dur, 0.25, 1.75)

E-WS.3  maximum energy           E = E30·(1 + ΣE_rel) + ΣE_flat
E-WS.4  maximum shields          S = [ S30·(1 + ΣS_rel + (Str − 1)·c_Expertise) + ΣS_flat ] · x_Catalyzing
                                 S = 0 with Arcane Persistence          c_Expertise = 0.50 + 0.10·r
E-WS.5  maximum health           H = [ H30·(1 + ΣH_rel)·Π(1 + H_mult) + ΣH_flat ] · (1 + Str_cast if Silken Stride)
E-WS.6  frame facts              S30 = 0 ⇒ S = 0, no flat bonus, no overshields;   E30 = 0 ⇒ E = 0, no flat bonus
E-WS.7  armor                    A = ceil( [ A30·(1 + ΣA_rel) + ΣA_flat ] · Π final )
E-WS.8  sprint speed             V = V_base·(1 + ΣV)            the rank does not matter; movement speed is not part of V
E-WS.9  casting speed            K = 1 + ΣK ;  cast time = base time / K
E-WS.10 overshield maximum       O = 1200·(1 + 1.00·[Harrow] + 0.60·[Sentient Training]);  0 without shields
```

| Part | Source |
|---|---|
| E-WS.1 | `W:Warframes` §Leveling Up: "+100 Health, +100 Shields and +50 Energy capacity at Rank 30"; "a Warframe's base armor doesn't change ... with the exceptions of Nidus, Lavos, and Kullervo" (`W:Armor`); `Module:Warframes` L46-L118 does the same |
| E-WS.2 additive | `W:Ability_Duration`: "Modifiers combine additively"; `W:Archon_Shard`: "Bonus is additive with similar buffs"; `W:Pax_Bolt`: "additive with other mods" |
| Fissure | `W:Void_Fissure` L34-35: "2x multiplier to Ability Strength and Ability Range"; "This affects the total value". It "double dips" on Parasitic Link: 200 % becomes 800 % (`W:Maximization` §Notes; calc: 2·(1 + 0.25·4)·2 = 8; added by verifier) |
| Sculptor | `W:Arcane_Sculptor`: "locked at (not increased by) the stated value"; "It will reduce efficiency if the default efficiency is higher than the Arcane's effect"; no benefit to the cast that triggers it |
| Efficiency limits | `W:Ability_Efficiency`: "abilities cannot consume more than 175% or less than 25% of their base costs"; it also says that the stat can go beyond these limits. Its two formulas write only the floor; the ceiling of the drain is on `W:Channeled_Abilities`: "a floor of -75% and a ceiling of +75%", E "uses the true value before the 175% cap" |
| E-WS.3 | `W:Energy_Capacity`: "Energy_total = Energy_max × (1 + Mod Multiplier) + Flat Bonuses" |
| E-WS.4 | `W:Shield`: "Base Shields × (1 + Relative Mod Bonus + Relative Ability Bonus)"; shards "after all bonuses"; `W:Arcane_Expertise`: "equal to current Ability Strength stat minus 100%", "additive to Redirection", "below 100% will reduce shield maximum". That `x_Catalyzing` also multiplies the flat part is **UNVERIFIED** (WS-T1) |
| E-WS.5 | `W:Health` (above); `W:Strain_Consume`: "scales multiplicatively", "Does not affect flat Maximum Health bonuses"; `W:Silken_Stride` gives the formula with everything inside the bracket. That Undying Rampage also spares the flat part is **UNVERIFIED** (its page: "multiplicative to other sources of health modifiers"; WS-T7) |
| E-WS.7 | `W:Armor`: "Base Armor (1 + Mod Multiplier) + Arcane Bonus"; `W:Ironclad_Charge`: "a final multiplier to your total armor value after mods, arcanes, and abilities"; `W:Renewal`: "applied after all other armor buffs" |
| rounding up of armor | `W:Arcane_Persistence`: "Armor rounds up to the next whole armor value", with the comment "Verified with Warcry subsumed and ~1399.7 armor" (**tested**, no date). The cold example on `W:Elemental_Ward` rounds armor **down** (`floor` of 370 × (1 + 1 + 1.45 × 1.3) = 1,437.45), without a test; the tested statement wins (found by verifier) |
| E-WS.8 | `W:Sprint_Speed`: sprint bonuses "increase the sprint speed stat in the arsenal"; `W:Infested_Mobility`: "stacks additively with other sprint speed modifiers". Movement speed (Speed of Volt, Haste Mote) raises how fast the frame runs, "but not the Sprint Speed stat itself" (`W:Sprint_Speed` §Increasing Movement Speed) |
| E-WS.9 | `W:Abilities` §Casting Speed: "(Base Animation Time) ÷ (1 + Speed Bonus)" |
| E-WS.10 | `W:Shield` §Overshield; `W:Sentient_Training`: Harrow "+160% ... 3120" |

**Rounding elsewhere.** The energy bar "is rounded down" in the display only (`W:Ability_Efficiency`). The examples of `W:Elemental_Ward` round health, shields and armor down; for armor a test says up (table above). No page says what a threshold compares. Proposal: do not round energy, shields and health, round armor up.

**Ranks (corrected by verifier).** I compared 118 rank tables. The ordinary mods follow `x_max·(r + 1)/(R + 1)` within the rounding of the display. The exceptions among the stat sources, from rank 0 up:

| Source | Values by rank |
|---|---|
| Energy Conversion | 9, 18, 26, 34, 42, 50 % |
| Molt Vigor; Arcane Power Ramp per stack | 15, 21, 27, 33, 39, 45 %; 2, 3, 4.5, 6, 7.5, 9 % |
| Rakhali's Charge (health); Peaceful Provocation (Strength) | 10, 12, 13, 15 %; 6, 9, 12, 15 % |
| The Relentless Lost (Strength; Efficiency) | 5, 15, 25, 35 %; 6, 9, 12, 15 % |
| Gourmand; Hallowed Reckoning (armor) | 75, 100, 125, 150; 150, 180, 210, 250 |
| Rousing Plunder (armor); Hysterical Assault (sprint); Savior Decoy (casting, Decoy only) | 20, 30, 40, 50 %; the same; 20, 25, 35, 50 % |
| Range of Swift Bite; Elemental Sandstorm; Magnetized Discharge | 15, 20, 25, 30 %; 20, 30, 40, 50 %; 20, 25, 35, 45 % |
| Amalgam Serration (sprint) | 2.25 % per rank, so **24.75 %** at rank 10; the card shows 25 %, and "This mod shows rounded values ingame" |

The set columns of the Umbral mods are built from the rounded value (rank 4: 45 × 1.8 = 81 %, not 81.8 %). Other rules: Catalyzing Shields ×(0.80 − 0.20·r); Arcane Expertise 0.50 + 0.10·r; Arcane Sculptor 1.25 + 0.10·r; Arcane Intention 40, 80, 120, 160, 200, **250**; Arcane Ice Storm 0.02 per stack at every rank, 10 + 2·r stacks; Arcane Circumvent 0.25 + 0.05·r.

**Floors.** I found none. The lowest values a build can reach are Strength 0.10 (Overextended and Power Donation; `W:Power_Donation` says so), Duration 0.125, Range 0.34, Efficiency 0.45. "Can not be reduced below 11%" on `W:Ability_Duration` is only 0.125 with the 5 or 10 % penalty of a helmet (calc: 0.119 and 0.1125). Rhino with the Vanguard helmet reaches Strength 0.095 (× 0.95).

- Verification: corrected (2026-12-29): every quote of the source table opened. The formulas stand. Corrected: the rank exceptions, the armor example that contradicts the test, the Fissure and link interaction, the place of Undying Rampage (marked UNVERIFIED), movement speed (stated, no longer a gap).

### 3.3 Order of evaluation

Stats feed each other:

```text
armor ─(Arcane Battery)→ energy ─(Trinity)→ health ─(Arcane Bellicose)→ Strength ─(Arcane Expertise)→ shields ─(Parasitic Armor)→ armor
                                             health ←(Elemental Ward, Silken Stride, Vitality Mote)─ Strength
```

Without abilities there is no loop: **armor, energy, health, Strength, shields**. Abilities close it. The game breaks the loop in time, because an ability uses the Strength at its cast ("polled at the moment of casting", `W:Snapshotting`). Proposal:

1. Pass 1: permanent sources and conditional sources other than abilities, in the order above.
2. Ability buffs take Strength and shields from pass 1.
3. Pass 2: the same order with the ability terms added. No further pass. A user who recasts for more can type the Strength at cast (10 §5.1).

Two stated details (added by verifier): a single-use Strength bonus (Energy Conversion and the like) raises shields through Arcane Expertise while it waits, but is "removed **before** the ability is activated", so Parasitic Armor does not get those shields (`W:Arcane_Expertise`). For Aegis Gale its own page says the opposite: "Both the shield and strength bonus will be snapshotted upon casting Aegis Storm" (`W:Aegis_Gale` §Tips); the page of the attack wins.

- Verification: confirmed (2026-12-29): every arrow has its page (Battery, Lifegiver, Bellicose, Expertise, Parasitic Armor, Ward, Silken Stride, Vitality Mote), and the order without abilities has no cycle. The two passes are a proposal, not a sourced rule; "polled at the moment of casting" is on `W:Snapshotting`.

### 3.4 Checks against stated numbers (calc)

| Case | Formula gives | Stated | Where |
|---|---|---|---|
| Volt Prime, Flow | 600 energy | 600 | `W:Energy_Capacity` |
| Volt Prime, Primed Flow | 855 | 855 | same |
| the same + Entropy + Tauforged Azure | 1,005 | 1,005 | same |
| Garuda Prime, Primed Flow | 912 energy | 912 | **DE**, U34 |
| Nidus Prime, Steel Fiber | 1,050 armor | 1,050 | **DE**, U34 |
| Nidus Prime, three Umbral mods | 1,470 armor | 1,470 | **DE**, U34 |
| Excalibur, Vitality | 740 health | 740 | **DE**, U34 |
| Frost Prime, Redirection | 1,300 shields | 1,300 | `W:Redirection` |
| Hildryn, Redirection + Primed Vigor + electric Elemental Ward | 5,429 shields | 5,429 | `W:Shield` |
| Rhino Prime, Steel Fiber; + 2 hits of Ironclad Charge | 580; 1,160 armor | 580; 1,160 | `W:Ironclad_Charge` |
| Inaros Prime, Vitality, full Strain set | 6,375.6 health | same expression | `W:Strain_Consume` |
| highest permanent Strength | 7.20 | 720 % | `W:Maximization` |
| the same on Nidus; with his own link | 7.35; 20.8556 | 735 %; 2,085.5625 % | same |
| highest Duration; highest Range | 6.56; 3.80 | 656 %; 380 % | same |
| highest Range on Loki with his helmet | 3.95 | 395 % | same |
| Wisp, Primed Flow | 855 | **850** | `W:Preparation`: the example is from before U34 (300 + 200 × 2.75 = 850, the old rule on the rank-0 value) |

One of the sixteen rows differs, and that page is out of date.

- Verification: confirmed (2026-12-29): all 19 numbers recomputed, all stated values seen on their pages. Mag with the Coil helmet gives 4.05, also as stated (405 %).

---

## 4. Base values at rank 30

Source: `M:Warframes` (cache of 2026-12-28), 121 frames; six entries marked `_IgnoreEntry` are left out. "Rank" lists what differs from +100 health, +100 shields, +50 energy, +0 armor.
**Check with DE's list in U34** (corrected by verifier; calc): of the 376 rank-30 values of its 94 frames 362 agree; 14 values of ten frames differ. Later patch notes explain eight frames:

| Frames | Changed | Patch note |
|---|---|---|
| Valkyr, Valkyr Prime | health 650 at rank 0, armor 855 and 1,000 | Update 39 |
| Oberon, Oberon Prime | armor 385 (was 185) and 450 (was 240) | Update 40, `W:Oberon/Patch_History` |
| Nidus, Nidus Prime | health 675 and 825 | Update 43, `W:Nidus/Patch_History`. The note compares them with the old rank-30 values (555, 650), but they are rank-0 values: the game data below has 675 and 825 for rank 0, so rank 30 is 775 and 925 |
| Hydroid, Hydroid Prime | health and shields exchanged | Hotfix 44.0.1, `W:Hydroid/Patch_History` |

Revenant (shields 735, list 835) and Xaku (armor 146, list 145) stay without a patch note; Caliban and Mirage differ only in a rank-0 value of the list.
**Second source (added by verifier):** WFCD `Warframes.json` (copied from DE's Public Export; fetched 2026-12-29) has the rank-0 values of all 121 frames: 605 of 605 fields (health, shields, energy, armor, sprint speed) equal the module, Revenant and Xaku included. So the module stands.

| Frame | Health | Shields | Energy | Armor | Sprint | Rank |
|---|---|---|---|---|---|---|
| Ash | 555 | 370 | 150 | 105 | 1.15 |  |
| Ash Prime | 555 | 465 | 150 | 185 | 1.2 |  |
| Atlas | 370 | 370 | 225 | 475 | 0.9 |  |
| Atlas Prime | 650 | 555 | 265 | 500 | 1 |  |
| Banshee | 370 | 370 | 225 | 105 | 1.1 |  |
| Banshee Prime | 370 | 370 | 265 | 135 | 1.15 |  |
| Baruuk | 280 | 370 | 300 | 185 | 1.2 | E +100 |
| Baruuk Prime | 280 | 465 | 300 | 240 | 1.2 | E +100 |
| Brysko | 775 | 300 | 225 | 600 | 1.1 |  |
| Caliban | 370 | 650 | 190 | 290 | 1.1 |  |
| Caliban Prime | 370 | 740 | 225 | 290 | 1.1 |  |
| Chroma | 370 | 370 | 225 | 370 | 1 |  |
| Chroma Prime | 370 | 370 | 300 | 450 | 1 | E +100 |
| Citrine | 500 | 370 | 180 | 265 | 1 |  |
| Citrine Prime | 500 | 370 | 200 | 325 | 1 |  |
| Cyte-09 | 325 | 235 | 230 | 150 | 1.1 |  |
| Dagath | 666 | 250 | 225 | 125 | 1.1 |  |
| Dante | 390 | 240 | 270 | 145 | 1.15 | H +90, S +90, E +70 |
| Ember | 370 | 370 | 225 | 135 | 1.1 |  |
| Ember Prime | 370 | 465 | 225 | 160 | 1.1 |  |
| Equinox | 370 | 370 | 225 | 135 | 1.15 |  |
| Equinox Prime | 465 | 370 | 250 | 160 | 1.15 |  |
| Excalibur | 370 | 370 | 150 | 240 | 1 |  |
| Excalibur Prime | 370 | 370 | 225 | 315 | 1 |  |
| Excalibur Umbra | 370 | 370 | 225 | 315 | 1 |  |
| Follie | 585 | 325 | 225 | 325 | 0.95 |  |
| Frost | 370 | 555 | 150 | 315 | 0.95 |  |
| Frost Prime | 370 | 650 | 150 | 315 | 0.95 |  |
| Gara | 370 | 370 | 225 | 160 | 1.15 |  |
| Gara Prime | 445 | 370 | 225 | 200 | 1.15 |  |
| Garuda | 370 | 370 | 240 | 315 | 1 | E +100 |
| Garuda Prime | 370 | 370 | 320 | 420 | 1 | E +100 |
| Gauss | 370 | 555 | 225 | 185 | 1.4 |  |
| Gauss Prime | 370 | 650 | 225 | 185 | 1.5 |  |
| Grendel | 1295 | 95 | 225 | 370 | 0.95 | H +200, S +0 |
| Grendel Prime | 1295 | 95 | 250 | 400 | 0.95 | H +200, S +0 |
| Gyre | 370 | 650 | 240 | 105 | 1 |  |
| Gyre Prime | 445 | 740 | 240 | 105 | 1.05 |  |
| Harrow | 370 | 555 | 150 | 185 | 1 |  |
| Harrow Prime | 370 | 740 | 190 | 185 | 1 |  |
| Hildryn | 280 | 1780 | **none** | 315 | 1 | S +500, E +0 |
| Hildryn Prime | 370 | 1880 | **none** | 315 | 1.05 | S +500, E +0 |
| Hydroid | 465 | 370 | 190 | 240 | 1.05 |  |
| Hydroid Prime | 650 | 370 | 225 | 290 | 1.05 |  |
| Inaros | 2310 | **none** | 150 | 240 | 1 | H +200, S +0 |
| Inaros Prime | 2415 | **none** | 190 | 240 | 1.05 | H +200, S +0 |
| Ivara | 280 | 370 | 265 | 105 | 1.15 |  |
| Ivara Prime | 280 | 555 | 300 | 135 | 1.2 |  |
| Jade | 465 | 550 | 200 | 135 | 1 |  |
| Khora | 465 | 370 | 190 | 290 | 1.05 |  |
| Khora Prime | 465 | 465 | 225 | 345 | 1.05 |  |
| Koumei | 444 | 222 | 222 | 444 | 1 | E +100 |
| Kullervo | 1205 | **none** | 225 | 650 | 1.1 | H +200, S +0, A +100 |
| Kullervo Prime | 1205 | **none** | 250 | 725 | 1.1 | H +200, S +0, A +100 |
| Lavos | 740 | 370 | **none** | 675 | 1.15 | H +200, E +0, A +100 |
| Lavos Prime | 800 | 410 | **none** | 675 | 1.15 | H +200, E +0, A +100 |
| Limbo | 370 | 280 | 225 | 105 | 1.15 |  |
| Limbo Prime | 370 | 370 | 265 | 135 | 1.15 |  |
| Loki | 280 | 280 | 225 | 105 | 1.25 |  |
| Loki Prime | 280 | 280 | 265 | 135 | 1.25 |  |
| Mag | 280 | 555 | 190 | 105 | 1 |  |
| Mag Prime | 370 | 555 | 265 | 135 | 1 |  |
| Mesa | 465 | 280 | 150 | 105 | 1.1 |  |
| Mesa Prime | 500 | 280 | 190 | 135 | 1.1 |  |
| Mirage | 300 | 300 | 225 | 105 | 1.2 |  |
| Mirage Prime | 300 | 410 | 225 | 185 | 1.2 |  |
| Narin | 370 | 650 | 300 | 165 | 1.1 | E +100 |
| Nekros | 370 | 335 | 150 | 105 | 1.1 |  |
| Nekros Prime | 370 | 555 | 190 | 135 | 1.1 |  |
| Nezha | 465 | 185 | 225 | 200 | 1.15 | S +50 |
| Nezha Prime | 465 | 185 | 225 | 265 | 1.2 | S +50 |
| Nidus | 775 | **none** | 150 | 450 | 1 | S +0, A +100 |
| Nidus Prime | 925 | **none** | 190 | 525 | 1 | S +0, A +100 |
| Nokko | 250 | 400 | 180 | 135 | 1.25 |  |
| Nova | 370 | 280 | 225 | 105 | 1.2 |  |
| Nova Prime | 370 | 370 | 265 | 135 | 1.2 |  |
| Nyx | 370 | 370 | 225 | 105 | 1.1 |  |
| Nyx Prime | 370 | 465 | 225 | 135 | 1.125 |  |
| Oberon | 465 | 370 | 225 | 385 | 1 |  |
| Oberon Prime | 465 | 370 | 265 | 450 | 1 |  |
| Octavia | 370 | 280 | 225 | 160 | 1.05 |  |
| Octavia Prime | 370 | 370 | 265 | 160 | 1.05 |  |
| Oraxia | 675 | 225 | 200 | 125 | 1 |  |
| Protea | 370 | 555 | 225 | 135 | 1.2 |  |
| Protea Prime | 370 | 555 | 250 | 185 | 1.2 |  |
| Qorvex | 700 | 300 | 200 | 875 | 0.9 |  |
| Revenant | 370 | 735 | 190 | 135 | 1 |  |
| Revenant Prime | 370 | 925 | 225 | 135 | 1.1 |  |
| Rhino | 370 | 555 | 150 | 240 | 0.95 |  |
| Rhino Prime | 370 | 555 | 150 | 290 | 1 |  |
| Saryn | 465 | 370 | 225 | 240 | 0.95 |  |
| Saryn Prime | 465 | 370 | 300 | 315 | 1 | E +100 |
| Sevagoth | 370 | 335 | 190 | 160 | 0.95 |  |
| Sevagoth Prime | 370 | 370 | 225 | 185 | 0.95 |  |
| Sirius & Orion (values of Sirius) | 575 | 455 | 250 | 160 | 1.15 |  |
| Orion (added by verifier) | 450 | 370 | 250 | 300 | 1.15 |  |
| Styanax | 370 | 925 | 225 | 265 | 1 |  |
| Styanax Prime | 370 | 1025 | 265 | 265 | 1 |  |
| Temple | 505 | 325 | 215 | 325 | 1 |  |
| Titania | 370 | 370 | 225 | 105 | 1 |  |
| Titania Prime | 465 | 370 | 265 | 135 | 1 |  |
| Trinity | 370 | 370 | 225 | 105 | 1 |  |
| Trinity Prime | 370 | 555 | 225 | 135 | 1.1 |  |
| Uriel | 666 | 666 | 150 | 105 | 1.1 |  |
| Valkyr | 750 | 185 | 150 | 855 | 1.1 | S +50 |
| Valkyr Prime | 750 | 185 | 225 | 1000 | 1.1 | S +50 |
| Vauban | 370 | 280 | 225 | 160 | 1 |  |
| Vauban Prime | 370 | 370 | 225 | 210 | 1 |  |
| Volt | 370 | 555 | 150 | 105 | 1 |  |
| Volt Prime | 370 | 555 | 300 | 135 | 1 | E +100 |
| Voruna | 555 | 370 | 150 | 200 | 0.95 |  |
| Voruna Prime | 555 | 370 | 180 | 265 | 1.2 |  |
| Wisp | 370 | 280 | 300 | 185 | 1.2 | E +100 |
| Wisp Prime | 370 | 370 | 300 | 210 | 1.25 | E +100 |
| Wukong | 555 | 370 | 180 | 265 | 1 |  |
| Wukong Prime | 555 | 445 | 195 | 290 | 1.05 |  |
| Xaku | 359 | 329 | 230 | 146 | 1.02 | H +90, S +90, E +70 |
| Xaku Prime | 359 | 353 | 251 | 167 | 1.07 | H +90, S +90, E +70 |
| Yareli | 370 | 555 | 300 | 105 | 1 | E +100 |
| Yareli Prime | 370 | 650 | 315 | 105 | 1.1 | E +100 |
| Zephyr | 555 | 555 | 150 | 105 | 1.1 |  |
| Zephyr Prime | 555 | 555 | 225 | 135 | 1.15 |  |

Excalibur Umbra has the values of Excalibur Prime. Primes differ only in these numbers, not in the rules.

- Verification: corrected (2026-12-29): table rebuilt from `M:Warframes/data` with my own script: 121 rows, 0 differ, 32 frames with a rank exception. Added: the row of Orion, whose own record in the module has other values (R3-WS-15), and the second source.

---

## 5. Sources by stat

**Class** as in `04` §4.1: `–` permanent; (b) own events; (c) external; (u) switched on by the user. **R** is the maximum rank; values are at that rank. "next cast" means that the bonus is used up by one cast: it reaches a weapon only through a buff or exalted weapon that keeps the Strength of its cast.
"Off-weapon" means that the source sits on another weapon, the Parazon or the companion, which the app does not model.

### 5.1 Ability Strength

The table of AUD-FB-02 holds. All its mod values were found again in `M:Mods`. Complete list, with what FB-02 lacks in bold:

| Source | Value | R | Class, scope |
|---|---|---|---|
| **Nidus, Nidus Prime (innate)** | **+0.15** at rank 30 ("+3% Ability Strength every six ranks, starting at rank 3") | – | – ; `W:Nidus/Abilities/Passive`, `W:Warframes`, `W:Maximization` |
| Intensify; Archon Intensify; Umbral Intensify | +0.30; +0.30; +0.44 (2 Umbral pieces 0.55, 3 pieces 0.77) | 5; 10; 10 | – |
| Archon Intensify, second line | +0.30 for 10 s | 10 | (c) after an ability restores health |
| Transient Fortitude; Blind Rage; Overextended | +0.55; +0.99; −0.60 | 10; 10; 5 | – |
| Augur Secrets; Power Drift; Amar's Hatred | +0.24; +0.15; +0.15 | 5 | – |
| Anchored Glide (Zephyr), Controlled Slide (Nezha), Warrior's Rest (Umbra) | +0.15 | 5 | – |
| Precision Intensify | +0.90 | 5 | 4th ability only. With Arcane Expertise it also raises shields while the 4th ability is **selected** (`W:Arcane_Expertise` §Bugs) |
| Energy Conversion; Power Drain (Parazon); Molt Vigor; Empower | +0.50; +0.50; +0.45; +0.50 | | (c) next cast |
| Pax Bolt (kitgun) | +0.30 | 3 | (c) next cast within 4 s; off-weapon |
| Velox Conclusion; Arcane Camisado; Arcane Power Ramp | up to +0.60; +0.60; +0.36 | | (c) next cast |
| Growing Power; Power Donation | +0.25 for 6 s; own −0.30, others +0.30 | 5 | (b); – |
| Vome Invocation (tome) | +0.04 per hit, 15 stacks, 20 s | 3 | (c); off-weapon |
| Molt Augmented | +0.0024 per kill, 250 stacks (+0.60) | 5 | (c) |
| Arcane Bellicose | `min(0.72, round(6·H/250) %)` | 5 | – ; H from E-WS.5 |
| Arcane Crepuscular; Arcane Ice Storm; Arcane Impetus | +0.30 while invisible; +0.02 × 20; +0.06 per status type | 5 | (c) |
| Crimson shard | +0.10 (+0.15) | – | – |
| Focus: Sling Strength; Overwhelming Power; Hardened Wellspring; Spectral Pages | +0.40; +0.05 per enemy to +0.50; +0.20; +0.10 per page (× 1.40 with Boundless Energy) | | (u) |
| Abilities and passives: Ember, Protea, Provoke, Peaceful Provocation, Power of the Seven, Brightbonnet, Parasitic Link | as FB-02 and 04 §5.6 | | (u) |
| Helminth Invigoration | +2.00 | – | (u) |
| **The Relentless Lost** (Xaku); **Corroding Barrage** (Hydroid) | +0.35 × 3 for The Lost; +1.00 for Tempest Barrage | 3 | named ability only |
| **Void Fissure**, corrupted | × 2 on the total | – | (u) mission |
| Decrees, Lohk Surge and other mode bonuses | not collected | – | (u) mission |
| **Arbitration** frame of the day | +3.00 | – | (u) mission; `W:Arbitrations` L42 |
| **Arcane helmets** Pendragon (Excalibur), Squall (Frost); Storm (Volt); Vanguard (Rhino) | +0.15; +0.10; × 0.95 | – | – ; section 5.10 |

Arcane Impetus: `W:Maximization` counts at most 15 stacks, the arcane's own page 18. The own page wins; the user sets the count. (Only Brysko, Titania and Gara reach 18; "several other Warframes" 15.)

- Verification: confirmed (2026-12-29): all values compared with `M:Mods`, `M:Arcane`, the three Focus pages and the ability pages; the quote on Nidus is there, and `W:Teeming_Virulence` and `W:Parasitic_Link` count the 15 % too. All 35 sources that `W:Abilities` §Ability Strength shows for Warframes outside Conclave are covered.

### 5.2 Ability Efficiency

| Source | Value | R | Class |
|---|---|---|---|
| Streamline | +0.30 | 5 | – |
| Fleeting Expertise | +0.60 (Duration −0.60) | 5 | – |
| Boreal's Hatred | +0.15 | 5 | – |
| Blind Rage | −0.55 | 10 | – |
| Helminth Invigoration | +0.75 | – | (u), "additively stacks" |
| Temple, cast on the Backbeat | +0.50 | – | (c), that cast; `W:Temple/Abilities/Passive` |
| Sirius & Orion | +0.45 for two casts after a switch | – | (c), next casts |
| Arcane Impetus | +0.03 per status type | 5 | (c) 20 s |
| Pax Bolt | +0.30 | 3 | (c) 4 s; off-weapon |
| Netra Invocation (tome) | +0.04 × 15, 20 s | 3 | (c); off-weapon; "Does not affect Channeled Abilities such as Gloom or Hysteria" (§Bugs) |
| Seismic Bond (companion) | +0.03 × 10, 12 s | 5 | (c); off-weapon |
| Arcane Sculptor | **sets** 1.75 | 5 | (c) 12 s after creating an object |
| The Relentless Lost | +0.15 × 3 | 3 | The Lost only |
| Decree Proficient Fighter (Duviri, Circuit; added by verifier) | +0.15, +0.30, +0.45 | – | (u) mission; `W:Omikuji` L92 |
| Inner Might (Zenurik) | one free cast per 60 s | – | (u); not the drain (EB §5.3) |
| Arcane helmets | +0.15 Essence (Loki), Vespa (Nyx); +0.10 Chorus (Banshee); × 0.95 Scorpion (Ash), Meridian (Trinity) | – | – |

There is no Archon shard for Efficiency. Primed Streamline (+0.55) is in `M:Mods` but "currently unavailable publicly" (`W:Primed_Streamline`): leave it out.

- Verification: corrected (2026-12-29): values confirmed; one decree added. A lowered helmet value is stated as multiplying on `W:Arcane_Helmet`; `W:Ability_Efficiency` only says that it "does not appear to follow this formula".

### 5.3 Ability Duration

| Source | Value | R | Class |
|---|---|---|---|
| Continuity; Primed Continuity; Archon Continuity | +0.30; +0.55; +0.55 | 5; 10; 10 | – (one of the three) |
| Constitution; Augur Message; Nira's Hatred | +0.28; +0.24; +0.15 | 3; 5; 5 | – |
| Narrow Minded | +0.99 (Range −0.66) | 10 | – |
| Transient Fortitude; Fleeting Expertise | −0.275; −0.60 | 10; 5 | – |
| Crimson shard | +0.10 (+0.15) | – | – |
| Helminth Invigoration (offense) | +1.00 | – | (u) |
| Molt Efficiency | +0.06 per second to +0.36 | 5 | (c) while shields are up; never on a frame without shields |
| Arcane Concentration | +0.60 for 3 s after a cast | 5 | (c), not for the cast that starts it |
| Arcane Ice Storm | +0.02 × 20, 15 s | 5 | (c) |
| Ris Invocation (tome) | +0.04 × 15, 20 s | 3 | (c); off-weapon |
| Spectral Pages (Zenurik) | +0.10 per page, × 1.40 with Boundless Energy | – | (u) |
| Arcane helmets | +0.25 Aura (Trinity); +0.10 Pulse (Volt); × 0.95 Chlora (Saryn); × 0.90 Gambit (Vauban) | – | – |

- Verification: confirmed (2026-12-29): 11 tagged mods, 3 arcanes, shard, Focus and helmets compared with their pages.

### 5.4 Ability Range

| Source | Value | R | Class |
|---|---|---|---|
| Stretch; Archon Stretch | +0.45 | 5; 10 | – |
| Overextended; Augur Reach; Cunning Drift | +0.90; +0.30; +0.15 | 5 | – |
| Narrow Minded | −0.66 | 10 | – |
| Helminth Invigoration (offense) | +1.00 | – | (u) |
| Spellbound Harvest (Titania) | +0.40 | 3 | (c) next cast |
| Swift Bite, Elemental Sandstorm, Magnetized Discharge | – | 3 | their own ability only |
| Void Fissure | × 2 on the total | – | (u) |
| Arcane helmets | +0.15 Swindle (Loki); +0.25 Coil (Mag) | – | – |

There is no Archon shard and no arcane for Range. Hallowed Reckoning also gives Reckoning +0.40 Range (its own ability only; added by verifier).

- Verification: confirmed (2026-12-29): 7 tagged mods and the augments compared with their pages.

### 5.5 Maximum energy

| Source | Value | Bucket | R | Class |
|---|---|---|---|---|
| Flow; Primed Flow; Archon Flow | +1.00; +1.85; +1.85 | rel | 5; 10; 10 | – (one of the three) |
| Endurance Drift | +0.10 | rel | 5 | – |
| Helminth Invigoration (utility) | +2.00 | rel ("additively stacks") | – | (u) |
| Entropy (syndicate) | +0.25 for 30 s | rel ("calculated similarly to mods like Flow") | – | (c) |
| Lua energy crack | +3.00 for 60 s, "stack additively with other sources" | rel | – | (u), leave out |
| Azure shard | +50 (+75) | flat | – | – |
| Arcane Battery | min(1000, 0.30·A) | flat | 5 | – ; follows armor "dynamically" |
| Arcane Investment | +12 per energy orb, 50 orbs (+600) | flat (assumed) | 5 | (c) |
| Arcane helmets | +0.20 Locust (Ash); +0.10 Reverb (Banshee); +0.25 Phoenix (Ember), Gauss (Mag); +0.10 Esprit (Vauban) | rel | – | – |

That Arcane Battery is flat follows from the tip on `W:Azure_Archon_Shard`: with a full Arcane Battery an armor shard instead of an energy shard loses "5 energy (7.5 for Tauforged)" (150 × 0.3 = 45 against 50).

- Verification: confirmed (2026-12-29): values and quotes found. The inference about Arcane Battery holds: if it were multiplied by Flow, the loss would not be 5.

### 5.6 Maximum shields

| Source | Value | Bucket | R | Class |
|---|---|---|---|---|
| Redirection; Primed Redirection | +1.00; +1.80 | rel | 10 | – |
| Vigor; Primed Vigor | +0.50; +0.75 | rel | 5; 10 | – |
| Augur Accord; Boreal's Hatred | +0.70; +0.65 | rel | 5 | – |
| Arcane Expertise | Str − 1 | rel | 5 | – ; negative below 100 % |
| Shield Charger (sentinel, MOA) | +0.60 for 10 s, cooldown 30 s | rel ("additive") | 5 | (c); off-weapon |
| Elemental Ward, electric (Chroma) | +0.30 × Str | rel | – | (u) |
| True Master's Font, shield blessing | +0.25 | rel ("additively") | – | (u) |
| Sequence (syndicate) | +0.50 for 30 s | rel (assumed; the page says only "Gain +50% Shields") | – | (c) |
| Lua energy crack (added by verifier) | +3.00 for 60 s | rel | – | (u), leave out |
| Azure shard | +150 (+225) | flat | – | – |
| Haven (on allies); Metamorphosis, Night | +500 × Str; +150 × Str, falling to 0 over 25 s | flat | – | (u) |
| Catalyzing Shields | × 0.20 | final | 3 | – |
| Arcane Persistence | = 0 | – | 5 (only its damage cap has a rank table) | – |
| Cryogenic leakage (mission hazard; added by verifier) | "reduces the maximum shield capacity of all Warframes by half" (`W:Shield`) | final | – | (u) mission |
| Arcane helmets | +0.25 Avalon (Excalibur), +0.15 Meridian (Trinity); × 0.95 Phoenix, Squall, Coil, Menticide, Pulse; × 0.90 Esprit | rel; final | – | – |

- Verification: corrected (2026-12-29): values confirmed; the quote given for Sequence is not on its page and is replaced; two mission effects added.

### 5.7 Maximum health

| Source | Value | Bucket | R | Class |
|---|---|---|---|---|
| Vitality; Archon Vitality; Umbral Vitality | +1.00; +1.00; +1.00 (2 pieces 1.30, 3 pieces 1.80) | rel | 10 | – (one of the group) |
| Regenerating Vitality | +0.75 | rel | 10 | – (same group) |
| Vigor; Primed Vigor | +0.50; +0.75 | rel | 5; 10 | – |
| Gladiator Resolve; Nira's Hatred; Carnis, Jugulus and Saxum Carapace | +0.40; +0.35; +0.20 each | rel | 5 | – |
| Physique (aura) | +0.20 per aura, × Coaction Drift (04 E-4.11) | rel | 5 | – |
| Elemental Ward, heat (Chroma) | +0.55 × Str | rel | – | (u) |
| Parasitic Vitality (Nidus) | +0.04 × Str per Mutation, up to 200 (+8.00 × Str), **with Abundant Mutation up to 500** (+20.00 × Str) | rel ("additive") | 3 | (u); cannot be combined with a Vitality mod |
| Rakhali's Charge (Dagath) | +0.15 × Str per stack, 15 stacks | rel ("stacks additively with mods such as Vitality") | 3 | (u) |
| Hirudo, Coda Hirudo (weapon passive; added by verifier) | +0.05 per critical hit, 5 stacks, 15 s | rel ("stacks additively with health mods like Vitality") | – | (b) for the Hirudo itself, else off-weapon |
| Lua energy crack; red orbs of the Three-Eyed Jester on Fornax (added by verifier) | +3.00 each for 60 s | rel (Lua: "stack additively"; Fornax: assumed) | – | (u), leave out |
| Health blessing; Purity (syndicate) | +0.25; +0.25 for 30 s | rel; "base Health" | – | (u); (c) |
| Strain Consume | × (1 + 0.04 per maggot) | mult, not on the flat part | 3 | (c) |
| Undying Rampage (Inaros) | × (1 − 0.02 per stack), 40 stacks | "multiplicative to other sources"; whether the flat part shrinks too is open (WS-T7) | 3 | (c) |
| Azure shard | +150 (+225) | flat | – | – |
| Topaz shard | +1 (+2) per Blast kill, up to +300 (+450) | flat | – | (c) |
| Arcane Blessing | +24 per health orb, 50 orbs (+1,200) | flat | 5 | (c) |
| Arcane Intention | +250 per active channelled ability, at most 4 | flat | 5 | (c); one exalted weapon already gives +250 |
| Helminth Invigoration (utility) | +1,000 | flat ("after all bonuses") | – | (u) |
| Trinity's passive | +50 % of Trinity's maximum energy, for her and allies | flat (assumed) | – | – for Trinity, (u) from an ally |
| Mesa's passive | +50 without a melee weapon | flat (assumed) | – | loadout (SI-04) |
| Vitality Mote (Wisp) | +300 × Str | flat (assumed) | – | (u) |
| **Arbitration** frame of the day; Lohk Surge (added by verifier) | +500 (`W:Arbitrations` L42); +25 per health orb for the rest of the mission | flat (assumed) | – | (u) mission |
| Bleeding Dragon Key (added by verifier) | × 0.25 "after all other calculations" (`W:Health`) | final | – | (u), leave out |
| Silken Stride (Oraxia) | × (1 + Str) on everything | final | – | (u) |
| Arcane helmets | +0.15 Backdraft (Ember); +25 Thrak (Rhino; the page prints no %, but calls it additive with Vitality); × 0.95 Reverb, Avalon, Aurora, Swindle, Flux, Hemlock, Aura | rel; flat; final | – | – |

- Verification: corrected (2026-12-29): 14 tagged mods and every other row compared with their pages. Corrected: the stack limit of Parasitic Vitality and the bucket of Rakhali's Charge (stated, not assumed). Six sources added.

### 5.8 Armor

| Source | Value | Bucket | R | Class |
|---|---|---|---|---|
| Steel Fiber; Umbral Fiber | +1.00; +1.00 (2 pieces 1.30, 3 pieces 1.80) | rel | 10 | – (one of the two) |
| Carnis, Jugulus, Saxum Carapace; Gladiator Aegis; Armored Agility; Amar's Hatred | +0.55 each; +0.40; +0.40; +0.25 | rel | 5 | – |
| Stand United (aura) | +0.25 per aura, × Coaction Drift | rel | 5 | – |
| Mecha Pulse | +0.60 per enemy within 30 m, 20 s | rel ("additive to Steel Fiber") | 3 | (c) |
| Scorn (Vex Armor); Warcry; Metronome; Elemental Ward, cold | +3.50 × Str; +0.50 × Str (× 3 during Hysteria); +0.35 × Str; +1.45 × Str | rel (stated for Scorn, Warcry and the Ward; assumed for Metronome) | – | (u) |
| Justice (syndicate) | +0.15 for 30 s | rel (assumed) | – | (c) |
| Azure shard | +150 (+225) | flat | – | – |
| Stone Skin (Unairu) | +200 | flat ("added after mods and abilities") | – | – when the school is active |
| Tempered Benison (Unairu, Tauron) | +450 per mote, 5 motes (shared limit with Health Conversion) | flat | – | (u) |
| Arcane Guardian; Arcane Reaper; Arcane Tanker; Arcane Ultimatum | +900, 20 s; +660, 10 s; +1,200, 60 s; +1,200, 45 s (two stacks) | flat | 5 | (c) |
| Arcane Circumvent | up to +1,000, 15 s | flat (same rule) | 5 | (c) |
| Melee Fortification | +210 per melee kill, 10 s each, up to 255 stacks | flat ("Armor bonus from Arcanes stack additively after mods", `W:Armor`) | 5 | (c); off-weapon for guns |
| Health Conversion | +450 per health orb, 3 stacks | flat ("does not increase the base armor") | 5 | (c) |
| Evasive Recovery | +450 for 5 s after a parkour move | flat (assumed) | 5 | (c) |
| Helminth Invigoration (utility) | +1,000 | flat ("after all bonuses") | – | (u) |
| Parasitic Armor (Helminth) | + S · Str, and shields are off meanwhile | flat | – | (u) |
| Frame bonuses: Grendel +250 per enemy, 5 (Gourmand +150 more); Atlas's Rubble up to 1,500; Frost +50 per Cold enemy; Defy 100 to 1,500 (subsumed 750); Plunder up to 750 × Str (Rousing Plunder +375 on the cap, not scaled by Strength; added by verifier); **Oberon's Reckoning** +10 × Str per enemy and +5 × Str per Radiation status, up to 1,000, 30 s, and **Hallowed Reckoning** +250 × Str on its patches (both added by verifier); Scarab Shell +350 × Str; Metamorphosis, Night +250 × Str; Sonic Siphon +50 × Str per enemy to 1,500; Bastille to 1,500; Psychic Bolts to 1,000 | | flat (Grendel, Metamorphosis stated; the rest assumed) | – | (u) |
| Decrees Tamm's Fortune, Corrosive Grit, Rain of Vitality (added by verifier) | +500 (× 3 for a Warframe) for 10 s; 60 to 180 per Corrosive stack; 80 to 240 (× 3) | flat (assumed) | – | (u) mission; `W:Omikuji` L94-99 |
| Renewal (Oberon) | × (1 + min(1, 0.50 × Str)); allies get twice the points Oberon gained | final, follows his current armor; flat on allies | – | (u) |
| Ironclad Charge (Rhino) | × (1 + 0.50 × Str per enemy hit) | final | 3 | (u) |
| Effigy (Chroma) | × 0.50 while active | final | – | (u) |
| Arcane helmets | +0.25 Aurora (Frost); × 0.95 Pendragon, Essence, Vespa | rel; final | – | – |

- Verification: corrected (2026-12-29): 14 tagged mods and all rows compared with their pages; values right. Missing were Oberon's Reckoning and Hallowed Reckoning, Rousing Plunder and three decrees. "Assumed" replaced where `W:Armor` states the bucket.

### 5.9 Sprint speed and casting speed

| Source | Sprint | Casting | R | Class |
|---|---|---|---|---|
| Rush; Armored Agility; Amar's Anguish | +0.30; +0.15; +0.15 | – | 5 | – |
| Speed Drift | +0.12 | +0.15 | 5 | – |
| Sprint Boost (aura) | +0.15 per aura | – | 5 | – |
| **Amalgam Serration** (rifle mod) | **+0.2475** (card: 25 %) | – | 10 | – ; works "regardless of whether or not you are holding the weapon"; often on the very weapon that needs it |
| Natural Talent | – | +0.50 | 3 | – |
| Amber shard | – | +0.25 (+0.375) | – | – |
| Power Transfer (Madurai) | – | +0.50 for 20 s | – | (u) |
| Spectral Pages | – | +0.10 per page | – | (u) |
| Redline (Gauss) | – | +0.10 to +0.50 by battery, × Duration (`W:Redline`; added by verifier) | – | (u) |
| Helminth Invigoration (utility) | +0.75 | – | – | (u) |
| Infested Mobility | +0.60 × Str for 8 s | – | – | (u) |
| Runtime (Parazon) | +0.75 for 15 s | – | 0 | (c); off-weapon |
| Hysterical Assault | +0.50 for 5 s | – | 3 | (u) |
| Incarnon forms of melee weapons, Innodem and Praedos | +0.10 to +0.30 (list on `W:Sprint_Speed`) | – | – | off-weapon |
| Lohk Surge; blue orbs of the Three-Eyed Jester (Fornax) | – | value not stated | – | leave out |
| Thrak helmet (Rhino) | × 0.95 | – | – | – |

Fracturing Crush and Savior Decoy speed up one ability only. The Anku Incarnon gives +0.20 on its own page and +0.25 on `W:Sprint_Speed`; the own page wins.

- Verification: corrected (2026-12-29): 8 sprint and 2 casting mods, shard, Focus and passives compared with their pages. Corrected: Amalgam Serration; Redline filled in.

### 5.10 Shards, sets, auras and helmets in one place

- **Shards:** all bonuses add, Tauforged is 1.5 times (Topaz health per kill: twice). Azure bonuses are flat, "after all bonuses are applied"; the armor bonus "can be multiplied by Renewal".
- **Umbral set** (`W:Umbral_Set`, U34): "With 2 equipped, increases the effects of Umbral Vitality and Umbral Fiber by 30%, and Umbral Intensify by 25%. With 3 ... 80% ... 75%." It multiplies the value of the mod at its rank. No other warframe set changes one of these stats.
- **Auras:** Physique, Stand United, Sprint Boost, Growing Power, Power Donation and Sentient Training follow 04 E-4.11 with Coaction Drift.
- **Arcane helmets:** 27 old helmets for 14 frames, still tradable, one worn at a time; "Equipping an Arcane Helmet ... will disable the second Arcane Enhancement slot" (`W:Arcane_Helmet`). Their bonus adds to mods, their penalty multiplies the total.

- Verification: confirmed (2026-12-29): shard table, Umbral set and all 27 helmets compared; the bonuses of the 20 sets in `M:Mods` read: none but the Umbral set changes one of these stats. E-4.11 is the right rule for the auras; whether Coaction Drift also enlarges the wearer's loss from Power Donation is not stated.

---

## 6. Frames that work differently

| Frame | What is different | What follows for weapons |
|---|---|---|
| **Hildryn, Hildryn Prime** | no energy; shields +500 at rank 30; costs are paid in shields; energy orbs give 25 shields | Primary Overcharge, Paladin Virtue, Carnage Reign and the doubling of the Violet shard never apply; no Azure energy, no Arcane Battery, no energy Invigoration |
| **Lavos, Lavos Prime** | no energy, cooldowns instead; health +200, armor +100; Efficiency changes only cooldown reductions | as Hildryn; energy model off |
| **Inaros, Nidus, Kullervo and Primes** | no shields; Azure shields "not eligible"; no Shield Charger, no Haven | Melee Retaliation, Cascadia Overcharge, Haven Foray, Guardian's Might and every "own shield break" effect are 0; Molt Efficiency 0 |
| **Nidus, Nidus Prime** | armor +100 and **Strength +0.15** at rank 30 | R3-WS-03 |
| Harrow | overshield maximum 2,400; starts with full energy | with full overshields Melee Retaliation is full at 1,600 shields, not 2,200 |
| Trinity | health + 50 % of her energy | Bellicose, Dreadful Killshot read energy mods |
| Sirius & Orion | one item, **two frames with their own base values** (section 4) **and their own aura, arcanes and mods**; shards and weapons are shared; two energy pools, the active one steals energy below 50 | R3-WS-15; the energy model needs the second pool as income |
| Sevagoth's Shadow | own entry, `_IgnoreEntry`: health 370, shields 185, energy 150, armor 475, sprint 1.1; **own aura, arcanes and mods**; "Archon Shards and Focus Schools still work normally on the Shadow" (`W:Sevagoth/Abilities/Passive` §Shadow, §Upgrade; answered by verifier) | Shadow Claws scale with **Sevagoth's** Strength, not the Shadow's; conditions on armor, shields and the like read the Shadow (inferred). R3-WS-15 |
| Voidrig, Bonewidow | own stats and mods (Necramech Flow, Streamline, Intensify, Continuity, Stretch, Steel Fiber, Vitality, Redirection); health +1,000, shields +200; maximum rank 40 | rank-30 energy **225** for both (175 at rank 0): U34 §Necramech Stat Changes, "Energy: Base Rank - 175 ... / Max Rank - 225". `M:Warframes` lacks the field (answered by verifier; EB §3.3 assumed the same number) |

Any frame with Arcane Persistence counts as a frame without shields.

- Verification: corrected (2026-12-29): every row opened. Two open cells are answered (Shadow, Necramech energy), one row was incomplete (Sirius & Orion).

---

## 7. Three frames worked through (calc)

All at rank 30, mods at maximum rank, permanent sources only unless named.

**(a) Volt Prime:** Primed Flow, Streamline, Fleeting Expertise, Primed Continuity, Stretch, Vitality, Redirection, Intensify; one Tauforged Azure shard (energy).

| Stat | Calculation | Result |
|---|---|---|
| energy | 300 × 2.85 + 75 | **930** (855 without the shard, as the wiki says) |
| health, shields, armor | 370 × 2; 555 × 2; 135 | 740; 1,110; 135 |
| Strength, Duration, Range | 1.30; 1 + 0.55 − 0.60; 1.45 | 1.30; 0.95; 1.45 |
| Efficiency | 1 + 0.30 + 0.60 | 1.90 (shown as 175 %) |
| cost; drain | clamp(0.10); clamp(0.10 / 0.95) | 0.25; 0.25 |

Read by weapons: Primary Overcharge 0.0035 × 930 = **+3.26** multishot instead of +1.05 from the base value; Violet shard doubled; Paladin Virtue on.

**(b) Nidus Prime:** Umbral Vitality, Umbral Fiber, Umbral Intensify; Arcane Bellicose and Arcane Battery.

| Stat | Calculation | Result |
|---|---|---|
| armor | 525 × 2.80 | **1,470** (DE's number) |
| energy | 190 + 0.30 × 1,470 | 631 |
| health | 925 × 2.80 | 2,590 |
| shields | none | 0 |
| Strength | 1 + 0.15 + 0.77 + min(0.72, round(62.16) %) | **2.54** |

Read by weapons: Primary Bulwark 470 × 0.01 = +4.70; Violet shard doubled; Teeming Virulence 2.00 × 2.54 = +5.08 crit chance (without the innate 0.15: +4.78).

**(c) Hildryn:** Redirection, Primed Vigor, subsumed Elemental Ward (electric) at 100 % Strength.

| Stat | Calculation | Result |
|---|---|---|
| shields | 1,780 × (1 + 1.00 + 0.75 + 0.30) | **5,429** (the wiki's number) |
| energy | none | 0 |
| health, armor | 280 × 1.75; 315 | 490; 315 |

Read by weapons: Melee Retaliation floor(5,429 / 200) = 27 steps, above the 14 of the cap: +4.20; Aegis Gale 500 + 0.15 × 5,429 = **1,314** base damage per shot instead of 767 from the base value; Primary Overcharge 0.

- Verification: confirmed (2026-12-29): all three frames recomputed; every number agrees.

---

## 8. Findings

Severity as in the earlier rounds: critical = wrong for most builds in the default mode; major = clearly wrong for a class of builds or one weapon or frame; minor = small or rare.

### R3-WS-01 (major) The stats are not derived, and the frame record does not hold them
- Spec location: `10` §4.1 (SI-01), §4.2; `04` §4.4, §5.4, §5.5; domain-model §5
- Spec says: "the app does not add up warframe mods" (10 §4.2); "base health, shield and energy are not damage inputs ... and are not stored" (domain-model §5; the change list at the end of 10 already adds the base values, but no formula).
- Evidence: section 2: about 20 effects read a stat. Primed Flow alone decides the > 500 energy condition for 100 of 121 frames.
- Proposed rule: E-WS.1 to E-WS.10, base table of section 4, source rows of section 5. SI-01 becomes the override of a derived value. Default of the current pools: energy, shields and health at their maximum, overshields 0. With a derived value step 4 of E-10.2 ("a fact that settles it") can answer thresholds in every T-02 mode except `none`.
- Confidence: high.
- Verification: confirmed (2026-12-29): the quotes are in 10 §4.2, domain-model §5 (L328) and item 3 of the change list at the end of 10 (L1043); 100 of 121 recounted. "About 20 effects" is the count of 10 §4.2; the perks added in section 2 come on top.

### R3-WS-02 (major) Conditions that a frame can never meet are assumed
- Spec location: `10` E-10.2, SI-06; `04` §4.1 (`while_overshields`, `on_shield_break`, `energy_level`)
- Spec says: under `all_max` every class (c) trigger counts as fired; the only exception named is "a frame without energy".
- Evidence: Inaros, Nidus and Kullervo have no shields and get none from Azure shards (`W:Archon_Shard`); "Having no shields ... also prevents any Overshield gain" (`W:Shield`). The same with Arcane Persistence.
- Proposed rule: S = 0 switches off `while_overshields`, own shield break, `shield_level` and Molt Efficiency, whatever T-02 says; E = 0 the energy conditions. Steadfast Grit stays possible through overguard.
- Effect: Cascadia Overcharge +3.00 crit chance and Melee Retaliation +4.20 are wrongly given to six frames.
- Confidence: high.
- Verification: confirmed (2026-12-29): the pages say it for Azure shards, Haven, Shield Charger ("Will not grant shields if the user does not possess base shields"), overshields and Molt Efficiency. `docs/` has no row for frames without shields; E-10.2 names only the frame without energy.

### R3-WS-03 (major, two frames) Nidus has 15 % more Strength than any mod list gives
- Spec location: AC-42, AUD-FB-02; `10` §5.1
- Evidence: "+3% Ability Strength every six ranks, starting at rank 3" (`W:Nidus/Abilities/Passive`), "+15% ... at Rank 30" (`W:Warframes`); `W:Maximization` has 735 % for Nidus against 720 %. It is not in `M:Warframes`.
- Proposed rule: a field `innate_strength` in the frame record, 0.15 for both, filled by hand.
- Confidence: high.
- Verification: confirmed (2026-12-29): four pages agree (`W:Nidus/Abilities/Passive`, `W:Warframes`, `W:Maximization`, `W:Parasitic_Link`); no field for it in `M:Warframes`; no hit in `docs/`.

### R3-WS-04 (major) The Umbral set multiplies three mods, with two different factors
- Spec location: `04` §9 (line 2054: "no weapon-damage set effect ... Umbral: warframe stats"); AC-42 asks for an exception for Strength only
- Evidence: section 5.10; DE's 1,470 armor for Nidus Prime fits only × 1.80.
- Proposed rule: 2 pieces: Vitality and Fiber × 1.30, Intensify × 1.25; 3 pieces: × 1.80 and × 1.75, on the value at the mod's rank.
- Confidence: high.
- Verification: confirmed (2026-12-29): `W:Umbral_Set`, the rank tables of the three mods (11 ranks, three columns each) and DE's list in U34 ("+130% and +180% with set bonuses") agree.

### R3-WS-05 (major) The utility half of the Invigoration is missing
- Spec location: `10` BI-01; AC-43 (only reload speed is named)
- Evidence: `W:Helminth` §Possible Buffs: utility: armor +1,000 and health +1,000 "after all bonuses"; energy +200 %, Efficiency +75 %, sprint speed +75 % additive. Offense also has Duration +100 % and Range +100 %.
- Effect: +1,000 armor alone gives Primary Bulwark up to its cap of +5.00 on any frame with 500 armor.
- Proposed rule: add these choices to BI-01, with the buckets of section 5. Energy is not offered to Hildryn and Lavos.
- Confidence: high.
- Verification: confirmed (2026-12-29): `W:Helminth` L1300-1330 read. BI-01 and AC-43 already allow one utility choice but name only reload speed. The rest of that column (energy and health regeneration, jumps, parkour, status immunity) is read by no weapon rule.

### R3-WS-06 (major) Stats depend on each other, so the order must be fixed
- Spec location: none
- Evidence: Bellicose, Battery, Expertise, Parasitic Armor, Lifegiver (section 3.3).
- Proposed rule: order of section 3.3, two passes, abilities use the Strength of the first pass.
- Confidence: high for the order without abilities; medium for the two passes (WS-T4).
- Verification: confirmed (2026-12-29): no order in `docs/`; the dependencies are stated on their pages. The two passes remain a proposal.

### R3-WS-07 (major, Latron and Paris) A mod on the weapon can meet the sprint condition
- Spec location: `10` SI-01 (Swift Punishment, Deadly Pace); no document gives Amalgam Serration's second line a use
- Evidence: "Equipping Amalgam Serration will allow any Warframe to reach the threshold" (both Genesis pages). Calc (corrected by verifier): slowest frame 0.9 × 1.2475 = 1.123 ≥ 1.1, from rank 9 of the mod up (rank 8: 119 of 121 frames); this also shows that the threshold is not 1.2 and that it reads the value with bonuses.
- Proposed rule: ΣV includes the mods of the evaluated weapon; threshold V ≥ 1.1.
- Confidence: high.
- Verification: corrected (2026-12-29): both pages read. The value of the mod is 24.75 %; the conclusion stands. The bonus applies whichever weapon is in hand, so it also counts when the evaluated weapon is another one, but the app does not know that mod.

### R3-WS-08 (minor) The tag rule finds the mods, with known errors
- Spec location: `10` §5.1 (tag rule for Strength)
- Evidence (calc): usable mods by tag: Strength 14, Efficiency 7, Duration 11, Range 7, energy 5, shields 9, health 14, armor 14, sprint 8, casting 2. **To remove:** Jahu Canticle and Shield Disruption (shields), Corrosive Projection, Jahu Canticle and Shepherd (armor), Shepherd (health): they act on enemies or companions; and Primed Streamline. The nine Flawed mods are weaker copies, but they still exist ("have returned as purchaseable through Cressa Tal", U34 L386), so leaving them out is a choice, not a fact. **Without a tag:** Catalyzing Shields, Mecha Pulse, Health Conversion, Strain Consume, Energy Conversion, Growing Power, Power Donation, Seismic Bond, Shield Charger, Sentient Training, Warrior's Rest and the ability augments (Anchored Glide and Controlled Slide do have the Strength tag).
- Proposed rule: use tags as a completeness test for hand-written rows, not as the source.
- Confidence: high.
- Verification: corrected (2026-12-29): the ten counts rebuilt from `M:Mods`: all agree. Two statements were wrong: Flawed mods can still be bought, and not all augments lack a tag.

### R3-WS-09 (minor) Efficiency has a source that sets it, and it must stay uncapped
- Spec location: EB §2 and R3-EB-09 (correct on the cap); `10` §5.1
- Evidence: Arcane Sculptor (section 3.2). With Duration below 100 % and Efficiency above 175 % it even raises the drain (`W:Arcane_Sculptor`). Temple's +50 % and the +45 % of Sirius & Orion are not in EB (its §3.1 has only the free Exalted Solo on the Backbeat).
- Proposed rule: E-WS.2. The display may show 175 %, the engine keeps the sum.
- Confidence: high.
- Verification: corrected (2026-12-29): the drain statement is on `W:Arcane_Sculptor`; the sentence about EB made exact.

### R3-WS-10 (minor) Arcane helmets change every one of these stats
- Spec location: `09` EC-09-35, §8 (out of scope)
- Proposed rule: optional field `arcane_helmet` on the warframe; it removes `farcane1`; bonus additive, penalty × (1 − p) on the total.
- Effect: at most +15 % Strength, +25 % energy, Duration, Range, shields or armor; for Strength and Duration `W:Maximization` calls them weaker than the arcane they cost.
- Confidence: high for the values; the multiplying penalty is stated, not tested.
- Verification: corrected (2026-12-29): 27 helmets compared with `W:Arcane_Helmet`; the remark "weaker than the arcane" is made only for Strength and Duration. For all 27 the page states "additive" and "multiplicative" itself; EC-09-35 read.

### R3-WS-11 (minor) Casting speed has no sources in the spec
- Spec location: AC-105 (needs Casting Speed for Whipclaw and Shattered Lash); `04` §5.9 ("Azure, Amber: none on weapon damage")
- Evidence: section 5.9. Natural Talent, Speed Drift and five Tauforged Amber shards give K = 1 + 0.50 + 0.15 + 1.875 = 3.53. Natural Talent does not speed up Blade Storm or Peacemaker (`W:Natural_Talent`).
- Proposed rule: E-WS.9 as the factor of the cycle time. The base cast time stays unknown (AC-105).
- Confidence: high for the sources; medium that the whole cycle scales.
- Verification: confirmed (2026-12-29): K = 3.525 recomputed; no source row for casting speed in `docs/` (only the shard option in 09). Some abilities cap it (`W:Avalanche`: 50 %), none of the three here says so.

### R3-WS-12 (minor) Azure shards and "defensive" rows are damage inputs
- Spec location: `04` §5.9 (Azure: none); round3-augments §2.2 and §2.3 (Parasitic Vitality, Shield Charger, Netra and Ris Invocation: "none: defence or healing", "none: energy economy", "none: duration or reach")
- Proposed correction: mark them as stat sources. An Azure armor shard is worth +1.50 (Tauforged +2.25) base damage with Primary Bulwark between 1,000 and 1,500 armor.
- Confidence: high.
- Verification: confirmed (2026-12-29): the four rows and 04 L1602 read; 150 × 0.01 = 1.50 and 225 × 0.01 = 2.25. The quotes from round3-augments are now exact.

### R3-WS-13 (minor) Reinforced Bond can be answered from the build
- Spec location: `04` §5.11 (Reinforced Bond, condition: companion above 1,200 shields)
- Evidence: `W:Link_Redirection`: companion shields = its base + 1.25 × the warframe's maximum: Adarza 230 + 1.25 × 776 = 1,200; Hound 585 + 1.25 × 492 = 1,200 (calc, both fit).
- Proposed rule: if Link Redirection is declared: `S_comp = base + 1.25·S`, condition **S_comp ≥ 1200**. Overshields can still meet it. Not for sentinels, which cannot equip the mod.
- Confidence: high for the formula; it needs the companion's base shields.
- Verification: corrected (2026-12-29): the draft wrote "> 1200", which its own two examples miss: five worked thresholds on the two pages (776, 492, 960, 740, 568) give exactly 1,200, and `W:Reinforced_Bond` says "to reach at least 1200". The same page also says "over 1200", so the equality case is not settled; it changes nothing else.

### R3-WS-14 (minor) Out-of-date statements on the pages
- `W:Preparation` (Wisp 850 energy), `W:Grendel/Abilities/Passive` and `W:Arcane_Ultimatum` (Steel Fiber 1.1, base 350), `W:Armor` (Rhino 190, Rhino Prime 275) are from before U34. `W:Maximization` multiplies the drain by Duration where every other page divides. `W:Energy_Capacity` gives the Reverb helmet +15, `W:Arcane_Helmet` +10 %.
- Proposed rule: do not take test vectors from these places.
- Confidence: high.
- Verification: confirmed (2026-12-29): all six places read. Two more of the same age: `W:Effigy` (350 armor, Steel Fiber 1.1) and `W:Arcane_Guardian` (Steel Fiber 1.1).

### R3-WS-15 (major, two frames) Sirius & Orion and Sevagoth's Shadow have two sets of stats and mods (added by verifier)
- Spec location: `10` SI-06, domain-model §5 (one frame, one mod loadout); no hit for "Orion" in `docs/mechanics/`
- Evidence: `M:Warframes` has a record for each son: Sirius health 475, shields 355, armor 160; Orion 350, 270, 300 (rank 0; energy 200 and sprint 1.15 for both). "Sirius & Orion utilizes separate Upgrade loadouts from each other, allowing the player to slot in a different Aura, Arcane Enhancements, and Mods"; "Archon Shards and Decrees are shared"; weapons and their mods are shared (`W:Sirius_&_Orion/Abilities/Passive` §Upgrade). Sevagoth's Shadow: "utilizes separate Upgrade loadouts", but "Shadow Claws's base damage scales of Sevagoth's Ability Strength, not the Shadow's" (`W:Sevagoth/Abilities/Passive`; `W:Shadow_Claws` L20 says the same).
- Effect: with Steel Fiber Orion has 600 armor and Sirius 320, so every "armor over 450" perk differs between the two. Strength mods on the Shadow must not raise Shadow Claws.
- Proposed rule: treat Sirius and Orion as two frames, each with its own build, and let the user choose which one holds the weapon. For Shadow Claws take Strength from Sevagoth's build; the other stats belong to the Shadow (inferred, UNVERIFIED), typed by the user until a second loadout exists.
- Confidence: high for the facts; medium for which stats the perks on Shadow Claws read.
- Verification: added (2026-12-29): one pass only; not checked by a second agent.

---

## 9. In-game tests

### WS-T1 Does Catalyzing Shields reduce the shield of an Azure shard?
- Setup: any frame with 370 shields, Catalyzing Shields, one Azure shard (+150). Arsenal value.
- Expected: 104 if the factor acts on everything (E-WS.4), 224 if the shard comes after it.

### WS-T2 What does an energy threshold compare?
- Setup (corrected by verifier): Violet shard (melee critical damage) and a build between 500 and 501 energy: Cyte-09 or Xaku (230) with Primed Flow at rank 6 gives 500.77. Exactly 500: Sirius (250) with Flow at rank 5. Look for the doubling. Low priority. (The example of the draft, 225 energy with Flow and Endurance Drift, reaches only 472.5.)

### WS-T3 Does movement speed count for Swift Punishment and Deadly Pace?
- Setup: Latron or Paris Incarnon on a frame with sprint speed 1.0, no sprint mods; cast Speed (Volt) or take a Haste Mote.
- Expected: no effect: movement speed raises the running speed "but not the Sprint Speed stat itself" (`W:Sprint_Speed`), and the perk names Sprint Speed. Low priority (changed by verifier).

### WS-T4 Does Arcane Bellicose follow health from a buff at once?
- Setup: Chroma, Arcane Bellicose, heat Elemental Ward; read Strength before and after the cast, recast, read again.
- Expected: Strength rises after the first cast; the second cast gives a slightly higher health bonus.

### WS-T5 Which armor bonuses are flat?
- Setup: Steel Fiber on and off with Evasive Recovery, Frost's passive, Rubble, Defy, Plunder, Bastille, Psychic Bolts, Arcane Circumvent.
- Expected: the bonus in points stays the same.

### WS-T6 Do the syndicate bursts add to the mods?
- Setup: Justice with Steel Fiber, Sequence with Redirection, Purity with Vitality: read the maximum during the 30 s.
- Expected: base × (1 + mod + bonus), as Entropy.

### WS-T7 Do Strain Consume and Undying Rampage spare the flat health?
- Setup: Undying Rampage with an Azure health shard; read health at 40 stacks. Expected for E-WS.5: 20 % of the modded part, plus the full 150.

- Verification: corrected (2026-12-29): expected values recomputed (WS-T1: 104 and 224). WS-T2 had a setup that cannot reach 500 energy; WS-T3 is now mostly answered by the wiki. WS-T5 no longer needs Arcane Circumvent (stated for arcanes in general).

---

## 10. Open points

- WS-T1, T2, T4 to T7 (WS-T3 is stated by the wiki). Only WS-T1 changes a permanent stat by much; no weapon rule reads small shields except Styanax's passive and Melee Retaliation.
- Whether thresholds and Primary Overcharge use rounded values of energy and health. The effect is below one point.
- Base cast times of Whipclaw, Shattered Lash and Rumbled (AC-105).
- Values of the Necramechs between rank 30 and 40: no source found. (Their rank-30 energy is answered: 225.)
- Which body's stats the conditions on Shadow Claws read (R3-WS-15). (Its mods are answered: its own.)
- Casting speed of Lohk Surge and of the Fornax orbs: no value on the pages.
- Revenant and Xaku differ from U34's list without a patch note; module and Public Export agree (section 4).
- Decrees: four that change armor or Efficiency are listed now; the whole list was not worked through.
- Whether a companion with exactly 1,200 shields meets Reinforced Bond (R3-WS-13).

- Verification: corrected (2026-12-29): four points answered (Necramech energy, mods of the Shadow, Redline, the patch notes of eight frames), two added.

---

## 11. Verification (2026-12-29)

**Rebuilt by script** (own scripts, from the cached modules and pages):

| What | Rows | Differences |
|---|---|---|
| base table, section 4, against `M:Warframes/data` | 121 frames, 5 values and the rank note | 0 |
| the same rank-0 values against WFCD `Warframes.json` (Public Export) | 605 fields | 0 |
| the same against DE's list in U34 | 376 fields | 14 (draft: 363 agree, 12 frames; now 362 agree, 10 frames) |
| "how often" table, section 2 | 9 conditions | 0 |
| tag counts of R3-WS-08 | 10 counts | 0; two statements around them wrong |
| values of section 5 against `M:Mods` and `M:Arcane` | about 75 mods, 24 arcanes | 1 (Amalgam Serration, 24.75 %) |
| rank tables | 118 pages | 13 sources with an irregular table that the draft did not name (section 3.2) |
| checks of section 3.4 and the builds of section 7 | 19 numbers and 3 builds | 0 |

**Read by hand:** all formula sources of section 3, all rows of sections 2, 5 and 6, the 27 helmets, and the spec passages named in the findings; `docs/mechanics/` and the register searched for every "missing".

**Verdicts.** Findings: 9 confirmed (01 to 06, 11, 12, 14), 5 corrected (07, 08, 09, 10, 13), 1 added (15), 0 refuted as a whole. Sections and tables: 10 confirmed, 11 corrected.

**Not checked:** nothing was tested in the game. The added sources come from a text search over the cached pages, so a source with unusual wording can still be missing. Decrees, Archwing and operator stats were not worked through. The community sheets were searched for these stats by text: no hit.
**Hosts:** `origin.warframe.com` is refused by the proxy; the WFCD copy on GitHub was used instead.

## 12. Refuted during verification

- "363 fields agree. Twelve frames differ", and "no later patch note" for Hydroid, Nidus and Oberon: the notes are in Hotfix 44.0.1, Update 43 and Update 40 (section 4).
- "Hydroid has health and shields exchanged" as a slip in DE's list: the list was right at the time; the values were exchanged on purpose in Hotfix 44.0.1.
- "All 73 compared mod tables follow the rule except Energy Conversion": 13 more sources do not (section 3.2).
- Amalgam Serration +25 % sprint speed: 24.75 %.
- Rank-30 energy of the Necramechs as unknown: DE states 225.
- Parasitic Vitality "up to 200" Mutations as the limit: 500 with Abundant Mutation.
- Rakhali's Charge "assumed" additive: stated.
- `W:Sequence` "increases the base shields": the page does not say this.
- Flawed mods as no longer obtainable; "all augments" without a tag (R3-WS-08).
- Reinforced Bond "> 1200" together with two examples that give exactly 1,200 (R3-WS-13).
- WS-T2: 225 energy with Flow and Endurance Drift between 500 and 501.
- Values of Redline "not collected", mods of Sevagoth's Shadow "not checked": both are on the wiki.
