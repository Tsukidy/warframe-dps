Status: cross-checked (2026-12-29, one verifier pass)

# Archwing melee and Necramech weapons (round 3, 2026-12-29)

## 1. Scope and method

**What this file answers.** Which weapons the spec left out under "archmelee" and "Necramech exalted weapons" (00 §1.3, 01 Table 4.3-A, 07 OQ-737),
their attacks and stats, what changes their damage and in which bucket, and which existing rule covers each point.

**Main results.**

- There are 11 weapons: 8 archmelee weapons, the two Necramech exalted weapons (Ironbride, Arquebex), and the Necramech's own melee attack
  "Pugil", which the spec never names. An arch-gun held by a Necramech is a twelfth case: it needs a third mode beside space and ground.
- The damage formula needs no new bucket. Archmelee mods map onto existing buckets; no weapon here can carry a riven, a Condition Overload-type mod or (except the
  arch-gun in a Necramech) an arcane. Koumei's decree Shattering Frost on archmelee is open (section 5).
- What is missing is data and gates: an archmelee heavy row (default 1.0 × weapon damage, UNVERIFIED: the field looks like an unset default, R3-AN-02), Strength ranks for Ironbride, a "held by a
  Necramech" buff gate, Railjack Intrinsics, the 1/11 factor of Empyrean space combat, and six Necramech mods.
- The sources contradict each other or are silent on five numbers that matter: Ironbride's status chance (15 %, 60 % or 100 %), Ironbride's damage
  types and possible second component, whether Ability Strength scales Arquebex, whether an arch-gun in a Necramech got the doubled ground damage of
  Update 35 (R3-AN-10), and the heavy multiplier of archmelee. Each has a default below and a short in-game test.
- Verification: confirmed after corrections (2026-12-29): the two last points of the previous line were added or changed by the verifier; the rest was
  re-derived from the module, PE and the pages.

**Kinds of evidence**, kept apart below: **tested** (a page or edit note says it was tested in the game), **stated** (a page, data field or patch
note says it), **assumed** (our default, marked UNVERIFIED). `W:` is a wiki page, `D:` a wiki data module, `PE` the DE Public Export.

**Read.** Wiki raw text: `Archmelee`, `Archwing`, `Archwing Maneuvers`, `Archgun`, the 8 weapon pages, `Ironbride`, `Exalted Ironbride`, `Arquebex`,
`Guard Mode`, `Necramech`, `Voidrig` and `Bonewidow` (main page and patch history), all their ability pages, `Exalted Weapon`, the archmelee
mod pages with notes, the damage-relevant Necramech mod pages, `Mod/Compatibility`, `Railjack/Intrinsics/Gunnery`, `Damage` (Empyrean),
`Buffing Fields`, `Condition Overload (Mechanic)` and `/Testing`, `Weapons/Passives`, `Melee`, `Melee Combo`, `Power Donation`, `Steel Charge`,
`Arcane Strike`, `Arcane Hot Shot`, `Holster Amp`, `Vigorous Swap`, `Focus/Madurai`, `Focus/Zenurik`, all warframe passives that mention
Archwing, and every cached page that names one of these weapons or "Necramech". Patch notes: Updates 15, 26, 27, 29, 30, 31, 38, 40, 44, 45 (searched
by keyword). Modules: weapons (archwing, misc and the others searched for these names), mods, stances, abilities, warframes, enemies.
PE: `ExportWeapons_en.json` downloaded 2026-12-28 (Update 45) and WFCD v1.1276.51 (44.1.4); they agree on all nine melee records.
Community sheets: searched for every weapon name.

**How the tables were built.** A python3 script read the Lua modules and the PE and printed them side by side. Edit histories were read for
`Ironbride`, `Exalted Ironbride`, `Guard Mode`, `Arquebex`, `Archmelee`, `Archwing` and the archwing weapon module.

**Freshness.** The archwing weapon module was edited on 2026-12-29 at 10:56 (revision 2839256), after the project's cached copy
(2838305). The new copy is saved as `wiki-modules/raw/Module_Weapons_data_archwing@2839256.lua`; the old one was not overwritten. See R3-AN-17.

**Not covered.** Damage of Necramech and Archwing abilities themselves (Meathook, Gravemines, Necraweb, Seeking Fire and so on); space enemies as targets;
player defence; damage of the "rented" fallen Necramechs. Old PE versions could not be read (the GitHub API refused the repository),
so the date at which PE's Ironbride status chance became 100 % is unknown.

## 2. The weapons

### 2.1 Archmelee (`Slot = Archmelee`, `Class = Archmelee`)

One attack each in the module, "Normal Attack". Types are IMP / PUN / SLA. Crit is chance and multiplier. PE and module agree except where noted.

| Weapon | Damage | Types | Crit | Status | Attack speed (PE) | PE heavy / slide | PE range | Polarity, MR | Σq (E-3), unmodded hit |
|---|---|---|---|---|---|---|---|---|---|
| Agkuza | 436 | 65.4 / 305.2 / 65.4 | 5 %, 1.5 | 15 % | 1.0 | 436 / 934 | 2.5 m | Vazarin, 3 | 32/32, 436 |
| Centaur | 376 | 37.6 / 75.2 / 263.2 | 25 %, 2.0 | 20 % | 65/60 (module 1.08) | 376 / 806 | 2.5 m | Madurai, 8 | 31/32, 364.25 |
| Kaszas | 392 | 19.6 / 313.6 / 58.8 (module 19.7 / 313.6 / 58.7) | 15 %, 2.0 | 20 % | 1.0 | 392 / 784 | 2.5 m | Vazarin, 4 | 33/32, 404.25 |
| Knux | 445 | 400.5 / 22.25 / 22.25 | 13 %, 2.0 | 30 % | 1.0 | 445 / 954 | 2.5 m | Vazarin, 7 | 33/32, 458.91 |
| Onorix | 412 | 123.6 / 82.4 / 206 | 15 %, 1.25 | 5 % | 1.0 | 412 / 883 | 2.5 m | Madurai, 1 | 32/32, 412 |
| Prisma Veritux | 394 | 59.1 / 59.1 / 275.8 | 30 %, 2.0 | 20 % | 1.0 | 394 / 788 | 3.0 m | Vazarin, 8 | 32/32, 394 |
| Rathbone | 450 | 360 / 67.5 / 22.5 | 20 %, 2.0 | 12 % | 55/60 (module 0.917) | 450 / 964 | 2.0 m | Madurai, 6 | 33/32, 464.06 |
| Veritux | 470 | 70.5 / 70.5 / 329 | 5 %, 1.5 | 10 % | 50/60 (module 0.833) | 470 / 940 | 3.0 m | Vazarin, 0 | 32/32, 470 |

All eight: follow-through 0.7, combo duration 5 s, blocking angle 90°, no `windUp` field (PE); silent (module). The last column is our quantization rule
applied to the table (calculation), usable as test vectors before crit and enemy.
- Verification: confirmed (2026-12-29): all 8 rows rebuilt from the module (revision 2839256) and PE with a separate script; 0 values differ; the Σq column recomputed.

Ratios from PE (calculation):

| Field | Ratio to weapon damage | Note |
|---|---|---|
| `heavyAttackDamage` | 1.0 on all eight | ordinary classes have 4 to 15 in 07 Table 9-A, glaives 2 and 3. The same 1.0 stands in PE on Diwata, which has no heavy attack, and on 12 glaives and the two Corufells, whose heavies are not 1.0: see R3-AN-02 |
| `slideAttack` | 2.0 on Kaszas, Veritux, Prisma Veritux; 15/7 = 2.143 on the other five | 15/7 fits all five within rounding |
| `slamAttack`, `slamRadialDamage`, `heavySlamAttack` | 1.0, 2.0, 1.0 | unusable: "Jump Attacks and Wall Attacks are also unavailable" (`W:Archwing` §Combat) |

- Verification: confirmed, note to the heavy row corrected (2026-12-29): ratios recomputed from PE; 15/7 gives 934.3, 805.7, 953.6, 882.9 and 964.3 against 934, 806, 954, 883 and 964.

### 2.2 Necramech weapons

| Weapon | User | Attack | Damage | Crit | Status | Rate | Other | Source |
|---|---|---|---|---|---|---|---|---|
| Ironbride | Bonewidow, ability 4 | Normal Attack | 1,500: 225 / 225 / 1,050 | 45 %, 3.0 | 60 % tested; module 15 %, PE 100 % | 50/60 | range 3 m, follow-through 0.7, wind-up 0.7 s, slam radius 10 m, heavy slam 12 m, block 90° | `D:Ironbride`; PE; `W:Ironbride` |
| Ironbride | | Heavy Attack | 5 × = 7,500, a projectile that explodes | as above | as above | wind-up 0.7 s | "hurl a projectile that travels a short distance, exploding on impact" | PE 2350 / 470; `W:Ironbride` §Characteristics |
| Ironbride | | Slide / Slam radial / Heavy slam radial | 2 × / 2 × / 3 × = 3,000 / 3,000 / 4,500 | | | | | PE 940, 940, 1410 over 470. The module's heavy slam fields are 300 and 300, 1 × its base of 300, so the 3 rests on PE alone (added by verifier) |
| Arquebex | Voidrig, ability 4 | Normal Attack | 10 IMP | 50 %, 3.0 | 50 % | 200/60 | projectile 60 m/s, spread 4 to 8 | `D:Arquebex`; PE |
| Arquebex | | Radial Attack | 9,000 BLA + 3,000 HEA | 50 %, 3.0 | 50 % | 200/60 | 6 m, no falloff (`Reduction = 0`) | `D:Arquebex`; PE total 12,010 |
| Pugil | both, without an exalted weapon | Normal Attack | 250: 83.3 each | 50 %, 2.0 | 0 % | 1.0 | range 1 m, follow-through 0.9, forced Ragdoll | `D:Pugil` (module `misc`, `Slot = "Nech-Melee"`) |
| Pugil | | Slide / Heavy / Slam / Heavy slam | 500 / 250 / 500 / 1,000 | | | | slam forces Blast, radii 8 and 9 m | `D:Pugil` |

Arch-guns: Necramechs may use any of the 20 (`W:Necramech` §Combat: "any Archgun (with no need for a Gravimag)"). See R3-AN-10.

"Necramechs are currently not capable of wielding Archmelees (with the exception of Bonewidow's Ironbride)" (`W:Necramech` §Trivia).
- Verification: confirmed (2026-12-29): all rows rebuilt from modules `archwing` and `misc` and PE; 0 values differ; the heavy slam note was added. There are 20 arch-guns with a pair of records.

### 2.3 Where each can be used

| Weapon | Missions | Source |
|---|---|---|
| Archmelee | Archwing missions and Empyrean space; Submersible missions disputed, see below | `W:Archmelee`: "In space (Archwing and Railjack missions)"; `W:Archwing` §Combat |
| Necramech | open landscapes, grounded Empyrean, Conjunction Survival, Albrecht's Laboratories | `W:Necramech` §Owned; not in Tau (`W:Update 45: Tau`: "Origin System vehicles cannot be used in Fornax and Perita missions") |

Submersible missions (corrected by verifier). Against Archwing weapons there: `W:Archwing` §Combat, "Submersible and Free Roam missions, however, still use the Warframe's primary and
secondary weapons", and the U27 patch note, "Submersible Archwing now uses your weapons like open world Archwing does" (`W:Archgun` §Patch History). For them: `W:Archwing` §Trivia (added
2026-09-09), "Unlike space environments and submersible environments, terrestrial Archwing deployment does not give players access to their Archgun and Archmelee weapon"; `W:Archgun`
§Archwing (edit of 2022-11-23, "Submersible missions use archguns"). The later edits say yes, for arch-guns and archmelee alike. No damage number depends on it, so the calculator needs no rule.
- Verification: corrected (2026-12-29): the first version said that only `W:Archwing` speaks for archmelee and that it excludes Submersible missions; its Trivia section says the opposite. The Necramech row is confirmed.

## 3. What changes their damage

### 3.1 Archmelee mods (22 in `D:Mods`, `Type = Archmelee`), all at maximum rank

The bucket names are those of 00 §3.1a. Archmelee takes only these; Ironbride "can equip Archmelee mods" (`W:Mod/Compatibility`).

| Bucket | Mods |
|---|---|
| A (base damage) | Cutting Edge +1.10, Caustic Severity +0.40 |
| P_t (physical) | Meteor Crash IMP +1.50, Nebula Bore PUN +1.50, Astral Slash SLA +1.50 |
| E_t (primary element) | Blazing Steel HEA, Glacial Edge COL, Conductive Blade ELE, Poisonous Sting TOX, each +1.20; Searing Steel HEA, Cryo Coating COL, Ion Infusion ELE, Infectious Injection TOX, each +0.60 |
| E_t (combined or Tau) | Critical Meltdown RAD +0.60, Magnetized Core MAG +0.60, Caustic Severity COR +0.60, Sensate Edge TAU +1.20 |
| CC_rel | Tempered Blade +1.50, Critical Meltdown +0.60 |
| CD_rel | Bleeding Edge +1.10, Magnetized Core +0.40 |
| SC_rel | Sudden Impact, Searing Steel, Cryo Coating, Ion Infusion, Infectious Injection, each +0.60 (additive: `W:Sudden Impact` §Notes) |
| AS | Furor +0.10 |
| Range | Extend +3 m, and +100 m attraction in space only |
| none | Astral Autopsy |

No archmelee mod touches combo, heavy attacks, wind-up, slams or slides (searched in all 22 descriptions). `Magnetized Core` has no `UpgradeTypes` in the
module, so 01 R4 applies (bucket from the description).
- Verification: confirmed (2026-12-29): all 22 records read by script; every value, bucket and the count agree.

### 3.2 Necramech mods that change weapon damage

| Mod | Value | Ironbride | Pugil | Arch-gun, Arquebex | Bucket | Source |
|---|---|---|---|---|---|---|
| Necramech Pressure Point | +0.60 | yes | yes | no | A, additive with Cutting Edge | `W:Necramech Pressure Point`: "Additively stacks with Cutting Edge"; U29.5.7 |
| Necramech Fury | +0.40 | yes | yes | no | AS, additive with Furor | `W:Necramech Fury`: "Additively stacks with Furor" |
| Necramech Reach | +1 m | yes | yes | no | range | `W:Necramech Reach` |
| Necramech Intensify | +0.30 Strength | yes | no source | see R3-AN-08 | Str | `W:Ironbride` §Notes |
| Necramech Seismic Wave | +0.45 slam | no ("Does not apply to Bonewidow's Ironbride combos with slam attacks") | yes | no | M_slam | `W:Necramech Seismic Wave` |
| Necramech Blitz | +0.80 slide | open | yes | no | slide damage | `D:Mods`; not named in U29.5.7 |

The other 21 Necramech mods do not change weapon damage; Necramech Rebuke deals its own 300 Electricity. The six cost 9 + 7 + 7 + 11 + 11 + 9 = 54 at
maximum rank, a Necramech has 12 slots and capacity 80 (`W:Necramech` §Ranking and Modding), so they always fit together: no build rule is needed.
- Verification: confirmed (2026-12-29): 27 Necramech records read by script, 6 of them change weapon damage; costs recomputed (54); each mod page read.

### 3.3 Ability Strength of a Necramech

Str = 1 + sum of:

| Source | Value | Evidence |
|---|---|---|
| Necramech Intensify | +0.30 | `D:Mods` |
| Power Donation, own or a squad mate's | +0.30 each | `W:Power Donation`: "your mech will be treated as an Ally even while you are piloting it, and it will receive the +30 % Ability Strength Bonus … additive with Necramech Intensify" |
| Hardened Wellspring | +0.20 | `W:Necramech` §Combat: "Necramechs are also affected by Hardened Wellspring's Ability Strength bonus"; value `W:Focus/Zenurik` |
| Growing Power | 0 | `W:Shield Maiden`: "affected by Power Donation, but not Growing Power or Stand United" (stated for that ability only) |

The Strength of the warframe itself plays no part. No page says what Coaction Drift does to the Power Donation a mech receives.
Since the mech counts as an ally, 04 E-4.11 would give 0.30 × 1.15 = +0.345 when the wearer has Coaction Drift (inference, UNVERIFIED; added by verifier).
- Verification: confirmed (2026-12-29): each quote found. "Additive" is stated for Power Donation with Necramech Intensify only; for Hardened Wellspring it is assumed. `W:Shield Maiden` also computes with 1.6 for
  Intensify and Power Donation together.

### 3.4 Which buffs reach which weapon

"Archwing" means a weapon used in Archwing flight; "Necramech" means any weapon of a mech.

| Source | Archmelee | Archwing arch-gun | Necramech | Evidence |
|---|---|---|---|---|
| Warframe mods | no, except auras, Coaction Drift, Preparation, Vigorous Swap | same | no | `W:Archwing` §Combat: "Most Warframe mods do not carry over"; `W:Vigorous Swap` |
| Steel Charge | yes, A +0.60 | – | open, default no | `W:Steel Charge`: "Melee ability weapons, thrown glaives, and Archwing melee weapons all benefit from this mod". Ironbride is both an ability weapon and an archmelee, and Power Donation shows that an aura can reach a mech, so "yes" is possible for Ironbride (added by verifier); no page names it, T-9 |
| Holster Amp, Vigorous Swap | open, default no (normal melee is excluded, 04 EC-04-62) | yes, A | no | both pages: "Archwing weapons can trigger the mod, and are affected by its buff" |
| Arcane Strike | yes, AS +0.60 | – | open | `W:Arcane Strike`: "Affects Archmelee in Archwing missions" |
| Arcane Hot Shot | open | yes | no | `W:Arcane Hot Shot`: "does not apply to Necramech weapons, but does apply to Archguns when wielded by Archwings" |
| other warframe arcanes | open | open | open | `W:Arcane Enhancement`: "do not always carry over to Archwing mode" |
| Garuda's passive | yes, G_F up to ×2 | yes | no | `W:Garuda/Abilities/Passive`: "Necramechs will not charge or benefit" |
| Dante's passive | yes, status chance ×1.5 on scanned enemies | yes | open | "Works in Archwing missions" |
| Styanax's passive | yes, CC_rel +0.01 per 40 shields | yes | open | "applies to all weapon types including primary, secondary, and melee … Works in Archwing missions" |
| Nyx's passive | no ("primary and secondary weapon") | open | open | passive page; `W:Archwing` §Notes says only "weapon" |
| Hydroid, Koumei, Saryn passives | yes | yes | open | "Works in Archwing missions" on each page |
| Ash's bleed (+25 % damage, +50 % duration) | yes | yes | open | `W:Archwing` §Notes (added 2026-12-28, mostly from a 2022 forum document) |
| Kullervo's heavy attack efficiency +0.75 | yes | – | no source | "Heavy Attack Efficiency bonus works in Archwing missions" |
| Roar, Speed, Rally Point, Wisp's motes, team consumables | – | – | no | `W:Necramech` §Combat: "They do not benefit from gear item consumables or Warframe abilities, such as …" |
| Total Eclipse (Mirage) | – | – | no | patch note: "Fixed Mirage's Total Eclipse Augment Mod buff being shared with Necramechs" |
| Electric Shield (Volt) | no (melee) | through the field | arch-gun yes; Arquebex explosion no; Ironbride only the heavy projectile | `W:Necramech` §Combat; `W:Buffing Fields` tables |
| Energy Shell (Odonata), HEA +0.50 and ×2 crit damage | no (melee) | yes | – | `W:Energy Shell` |
| Phoenix Talons | no source | no source | yes | `W:Focus/Madurai`: "Works on Necramechs" |
| Void Strike | – | no ("Does not work on Archguns") | open for Ironbride | same page |
| Firing Line (Bonewidow), ×1.5 on Lifted targets | – | – | yes, "from all sources" | `W:Firing Line`; shields and overguard too since U37 |
| Weapon arcanes | no slot | 2 slots | 2 slots on an arch-gun; none on Arquebex and Ironbride | R3-AN-09, R3-AN-11 |
| Galvanized Steel, Elementalist, Reflex | stacks gained, "but the bonus does not apply" | – | – | the three pages |

General rule for arch-guns in a mech (added by verifier): "Necramech's Archguns cannot receive buffs from Warframes or Arcanes" (`W:Profit-Taker Orb` §Tips, on the page by 2025-01-24).

Phoenix Talons adds only physical damage and nothing to an attack without a physical part (01 EC-01-35): on Arquebex it touches the 10 Impact only (added by verifier).

Effects on the enemy (status, armor strip, vulnerability) are properties of the target and stay as they are (assumed for Necramechs; no source says otherwise).
- Verification: confirmed with additions (2026-12-29): every row's page opened and its quote found, including the warframe passives and the U29.3 note on Total Eclipse; three additions marked above.

### 3.5 Railjack Intrinsics

They work outside Empyrean too ("Applies to the use of Archwings outside of Empyrean missions", the same for Necramechs, `W:Railjack/Intrinsics/Gunnery`).

| Rank | Effect | Reaches | Bucket |
|---|---|---|---|
| Gunnery 4, Archwing Fury | melee damage +0.20, range +0.75 m, attraction +25 m | archmelee | A by analogy with rank 8 (UNVERIFIED) |
| Gunnery 5, Necramech Fury | gun damage +0.20 | arch-gun held by a Necramech; Arquebex UNVERIFIED | A by analogy (UNVERIFIED) |
| Gunnery 8, Vengeful Archwing | damage +0.25 | Archwing arch-gun; archmelee UNVERIFIED | A, stated: "additive with weapon mods such as Rubedo-Lined Barrel" |

The Gunnery page says "Damage +25%" for rank 8, `W:Archwing` says "Gun damage increased by 25%"; the default is guns only. Razorwing gets none of them (U27 patch note: "These only apply to your true Archwing, not tiny fairy mode"; `W:Razorwing`).
- Verification: confirmed (2026-12-29): the three ranks and both "outside of Empyrean missions" notes read on the page; the U27 patch note found in `W:Update 27`.

## 4. How the attacks work

### 4.1 Archmelee

| Topic | What the sources say | Rule |
|---|---|---|
| Stance | "There are currently no Stance mods for Archmelee weapons" (`W:Archmelee`); no table in `D:Stances` | no stance slot, no stance multipliers |
| Light combo | 6 inputs, "EEE E(3X) E E", on Agkuza, Rathbone and Centaur ("a powerful six-hit combo"); 5 inputs on Veritux; Agkuza, Onorix and Rathbone "all share an attack combo" | multipliers and durations of the inputs are in no source. "3X" means three hits: in `W:Template:Keybind/doc` "The superscript and subscript refers to the damage dealt and the amount of hits respectively", and 3X is the subscript. So these combos have 8 hits in 6 inputs; the Centaur page's prose says "six-hit" (corrected by verifier) |
| Loop delay | Veritux and Prisma Veritux "possess delay between combo looping"; Agkuza, Centaur, Onorix, Rathbone "no delay" | length of the delay in no source |
| Combo counter | combo duration 5 s (PE); Kullervo's heavy efficiency works in Archwing | the ordinary counter (07 §6), gain 1 per 100 % hit by the general rule |
| Heavy attack | "Heavy Attacks can be performed" (`W:Archwing`); PE 1.0 × | 1.0 × B × M(c) as a default, UNVERIFIED (R3-AN-02) |
| Slide | "a swirling slash that deals higher damage" (`W:Archwing`) | PE ratio 2.0 or 15/7 |
| Slam, wall, aerial, finisher | slams and walls "unavailable" | none |
| Attack speed | general formula | E-7.2 with PE `fireRate` |
| Range | base 2 to 3 m, Extend +3 | additive metres; no effect on one target |
| Attraction | 140 m base since U27.4, +100 Extend, +25 Gunnery 4 | movement only, no damage |

**What a heavy attack adds depends on the unknown multiplier H** (corrected by verifier). Gain of one heavy per cycle over light hits only, if a heavy takes as long as one hit and each hit gives one
combo point: (need + H·M) / (need + 1) − 1, with need = 20·(M − 1) hits, or a quarter of it for Kullervo (calculation).

| H | Gain at tiers 2 to 12 |
|---|---|
| 1 (PE) | 4.8 % to 5.0 %; Kullervo 17 % to 20 % |
| 2 | 14.3 % falling to 10.4 % |
| 5 | 42.9 % falling to 26.7 % |

The light loop stays the default because H, the wind-up and the heavy's duration are unknown, not because heavies are shown to be weak.
- Verification: corrected (2026-12-29): the H = 1 numbers are right, but the first version concluded from them that a heavy "is worth little". The other rows of the table were checked against the pages; "3X" was corrected.

### 4.2 Ironbride

- The normal chain has three strikes; since U29.5.6 the third adds a "radial ragdoll … with the ability to Critical hit" (patch note). Its damage is in no source.
- No combo counter is shown: "there is no combo counter displayed in the UI while using Ironbride, and thus no way to easily check" (`W:Swift Momentum`).
- Swift Momentum "does not affect the Heavy Attack Wind up Speed of Exalted Ironbride" (same page).
- "Bonewidow's Slide gains Ironbride's damage" (`W:Exalted Ironbride`).
- Extend's attraction range "does not apply to Bonewidow's Ironbride" (`W:Extend`); the +3 m does, by the same sentence read as written.
- Follow-through 0.7 is listed under `W:Melee` §Exceptions (already in 07 EC-07-57).
- Verification: confirmed (2026-12-29): each quote found on its page or in `W:Bonewidow/Patch History`.

### 4.3 Arquebex

- "Does not consume ammunition for shots; therefore does not reload" (`W:Arquebex`). The data `Magazine = 10`, `Reload = 3` must be ignored.
- "Initial hit and explosion apply status separately"; "Explosion cannot headshot"; "No Damage Falloff".
- "No zoom, thus cannot benefit from Critical Focus or Marked Target."
- "Incapable of penetrating the armor on the Profit-Taker Orb." Orphixes take damage only from direct hits of area weapons (`W:Orphix (Mission)`).
- Verification: confirmed (2026-12-29): each quote found.

### 4.4 Worked numbers (calculation, expected damage per hit before the enemy, not quantized)

| Case | Result |
|---|---|
| Prisma Veritux unmodded | 394 × (1 + 0.30 × 1.0) = 512.2 |
| Prisma Veritux with Cutting Edge, Tempered Blade, Bleeding Edge, Critical Meltdown, Magnetized Core, Searing Steel, Infectious Injection, Furor | CC 0.93, CDM 5.0, SC 0.44, AS 1.10: 394 × 2.1 × 3.4 × 4.72 = 13,278 per hit, 14,606 per s with `cycle_loop` |
| the same mods on the others, per s | Centaur 13,117; Rathbone 11,274; Knux 9,129; Kaszas 8,805; Onorix 6,433; Agkuza 4,884; Veritux 4,387 |
| Ironbride unmodded, Str 1.0 / 1.3 / 1.6 | 2,850 / 3,705 / 4,560 |
| Ironbride with Necramech Pressure Point and Cutting Edge, Str 1.6 | 1500 × 1.6 × 2.7 × 1.9 = 12,312 |
| Arquebex unmodded | 12,010 × 2.0 = 24,020 per shot, 80,067 per s |
| Arquebex with Primed Rubedo-Lined Barrel, Sabot Rounds, Primed Combustion Rounds, Primed Dual Rounds, Parallax Scope, Hollowed Bullets, Automatic Trigger | CC 1.0, CDM 5.4, MS 2.1, 5.33 shots per s: 645,337 per explosion, 7,233,794 per s |

- Verification: confirmed (2026-12-29): all numbers recomputed from the module and the mod values; 0 differ. They are expected values under the defaults of this file, not game readings.

## 5. Condition Overload-type bonuses

No mod or arcane of this kind can act on archmelee, Ironbride or Arquebex (sourced). One decree is open, see below the table:

| Weapon | Why |
|---|---|
| Archmelee, Ironbride | they take archmelee mods only, no arcane slot; of the sources listed in `W:Condition Overload (Mechanic)` §Sources only the decree Shattering Frost is not tied to a mod, arcane or other weapon |
| Arquebex | the CO page knows two sources for arch-guns, "Secondary Shiver and Shattering Frost on Koumei"; Arquebex has no arcane slot. The WFCD sheet (row 446): "Not currently possible to test … DE just didn't give Arquebex arcane slots" |
| Arch-gun held by a Necramech | Secondary Shiver can be equipped; use the arch-gun rows of 04 §2.14 with the attack behaviour of the ground record (AC-63; R3-AN-10) |

The CO page's exalted and arch-gun sections have no row for Ironbride or Arquebex. The rows that round two gave Arquebex (`Normal Attack` additive, assumed;
`Radial Attack` none) stay as defaults without effect. Primary Compression on Arquebex: "Unequippable" (`W:Primary Compression`).
Shattering Frost (+80 / 160 / 240 % against Cold, in 04 §2.1 already; added by verifier): the CO page says it also acts on arch-guns, amps and non-exalted abilities and names no archmelee. For Koumei with an archmelee it is
therefore open, default off (UNVERIFIED). On a Necramech's weapons the default is off too, because warframe buffs do not reach them (section 3.4).
- Verification: confirmed for mods and arcanes, corrected for the decree (2026-12-29): the first version said that no listed source fits. The source list was read in full; Arquebex is "not testable" in three tabs of two sheets.

## 6. Existing rules and new ones

| Rule | Covered by | New |
|---|---|---|
| Composition, quantization, element order, crit, status | 01 E-1.6 to E-1.9, E-3; 02 | – |
| Innate Blast and Heat of Arquebex | 01 E-1.8, EC-01-24 (names Arquebex already) | – |
| Archmelee and Necramech mod values | 01 R1 to R4 by `UpgradeTypes` | catalogue rows in 04 |
| Mod class, slots, no rivens, no arcanes | 09 E-9.1, E-9.2, E-9.4, E-9.30, E-9.50 | OQ-906 can be closed for Arquebex |
| Strength on Ironbride | 01 E-1.1 model 1 | a table row |
| Arquebex Strength | 01 E-1.1 `none` | a table row |
| Attack speed, combo counter, efficiency | 07 E-7.2, §6 | – |
| Archmelee heavy | 07 E-7.40 | a row in Table 9-A, value flagged UNVERIFIED, with an override |
| Archmelee slide | 07 §9.3 uses the class Slide combo, which does not exist here | PE ratio |
| Cadence without a stance | 07 `cycle_loop` | archmelee, Ironbride, Pugil added to its list |
| Arquebex ammunition | 06 §11.3 | a table row |
| Arch-gun in a Necramech | 06 §11.2 has two modes | a third mode |
| Who gets which buff | 04 `weapon_class_scope` | a `wielder` gate: warframe, Archwing, Necramech |
| Intrinsics, Necramech Strength | – | inputs and catalogue rows |
| Empyrean space targets | excluded in 00 §1.3 | factor and proc table (R3-AN-14) |

- Verification: confirmed (2026-12-29): the rows for 01, 04, 06, 07 and 09 compared with the spec text; `docs/mechanics/` and the register have no rule for the "New" column (searched for archmelee, necramech, ironbride, arquebex, pugil, intrinsic, gunnery, empyrean).

## 7. Findings

### R3-AN-01 Eight archmelee weapons can be added with existing formulas
- Severity: major
- Spec location: 00 §1.3; 07 §1, §8.1, OQ-737; 01 §4.8 (the note that archmelee mods are not mapped)
- Evidence: sections 2.1, 3.1 and 4.1. PE and module agree on every damage total.
- Proposed rule: put archmelee in scope. Record = module `archwing`, `Slot = Archmelee`; class gate `archmelee`; mods by `UpgradeTypes`; MS = 1; no stance, arcane, riven,
  slam, wall, aerial or finisher.
- Confidence: high.
- Verification: confirmed (2026-12-29): data totals, mod buckets and spec locations (00 §1.3, 01 §4.8 R2, 07 §8.1, OQ-737) checked. Archmelee has no riven (09 E-9.50) and no arcane slot (`W:Arcane Enhancement` line 22).

### R3-AN-02 The multiplier of an archmelee heavy attack is not known; the data field says 1.0
- Severity: major
- Spec location: 07 §9.1, Table 9-A, E-7.40 ("σ_h = 1 if the class has no row" needs a stance table, which archmelee lacks)
- Evidence for 1.0: PE `heavyAttackDamage` equals `totalDamage` on all eight. For single-strike melee classes this field does give the class multiplier (07 §9.1).
- Evidence against reading it as a multiplier (added by verifier): 24 PE records have the ratio 1.0. Ten of them have no `windUp` field: the eight archmelee weapons, Diwata and Diwata Prime. Diwata has no heavy attack
  at all (`W:Melee`: "With the exception of Diwata, most Exalted Weapons can perform Heavy attacks"), and the archmelee records also fill the slam fields although slams are unavailable. The other 14
  are 12 glaives (class table 2 × and 3 ×) and the two Corufells. So 1.0 may simply be the value of an unset field.
- `W:Archwing` §Combat says heavy attacks exist and names no multiplier; `W:Melee` §Heavy Attack Damage has no archmelee row; §Heavy Attack calls a heavy one "that deals significantly more damage".
- Proposed rule: heavy 1 = heavy 2 = 1.0 as a flagged default with an override, no forced proc, wind-up 0 (no PE field), times M(c), counter spent as usual.
- Confidence: low. Test T-5.
- Verification: partly confirmed (2026-12-29): the field is 1.0 on all eight; that this is the heavy's multiplier is not shown. Title, evidence and confidence changed.

### R3-AN-03 The archmelee light loop has no published multipliers or duration
- Severity: major
- Spec location: 07 §8.1 (`cycle_loop`), OQ-727
- Evidence: section 4.1. The 3X mark on the fourth of six inputs means three hits by the template's documentation, so 8 hits per 6 inputs on Agkuza, Rathbone and Centaur.
  Onorix shares that combo ("all share an attack combo"); for Kaszas and Knux no page describes one.
- Proposed rule: `cycle_loop`, one 100 % hit per 1/AS, flagged UNVERIFIED; note the loop delay of the two Veritux in the result.
  If an input took 1/AS, 8 hits per 6 inputs would give 1.33 times the default on those four weapons (calculation, hit multipliers unknown).
- Confidence: low on the cadence; no source gives one.
- Verification: confirmed, evidence corrected (2026-12-29): the eight weapon pages and both template pages read; no multiplier or duration found, and `D:Stances` has no archmelee table.

### R3-AN-04 `MeleeRange` of archmelee in the module is not the reach
- Severity: minor
- Spec location: docs/data/pipeline.md (melee fields)
- Evidence: the module has 142, 142.5 and 143; PE `range` has 2, 2.5 and 3; the difference is always 140, the attraction range of U27.4 ("Increased base Melee magnetism range from 100 to 140m").
- Proposed rule: range from PE, attraction 140 m as a separate field.
- Confidence: high (calculation on all eight).
- Verification: confirmed (2026-12-29): the difference is 140 on all eight; the patch note is in `W:Archmelee` (U27.4).

### R3-AN-05 Ironbride: base 1,500, scaled by Strength
- Severity: major
- Spec location: 01 Table 4.3-A
- Evidence for 1,500: U29.5.2 "Exalted Ironbride now has a base damage value of 1500 at Max Rank"; `D:Ironbride` 225 / 225 / 1,050; `W:Ironbride` §Bugs "Arsenal displays a base damage of 300, but it is actually
  1,500". Ranks 800 / 1000 / 1250 / 1500 with the Strength icon (`W:Exalted Ironbride`). Strength: `W:Ironbride` §Notes.
- Conflicts: PE has 470 (the Veritux numbers; the shown 300 was the Veritux's damage before U27.4), so PE must not supply the base. `W:Exalted Ironbride` calls the 1,500 "Blast & Heat damage"
  and since 2026-02-26 adds that it "seem to be derived from the ability itself and is not visible in the modding interface", while `W:Ironbride` says "primarily Slash".
  The edit note of 2026-02-26 reads "Specifiying the source of heat and blast damage that people don't seem to realize (it's there, but does not appear in the modding interface for the weapon)",
  and `W:Ironbride` §Notes separates "the ability damage from Exalted Ironbride, and the damage from Ironbride itself as a weapon" (both added by verifier).
  Three readings fit: 1,500 physical only; 1,500 physical and 1,500 Blast and Heat (twice the damage); 300 physical as displayed and the rest Blast and Heat. No source gives amounts for the last two.
- Proposed rule: model 1, s = 800 / 1000 / 1250 / 1500, types from the module (the row for the attack, R-F (a)). Alternative with a second Blast and Heat component kept as a flagged option.
- Confidence: high for 1,500 as the ability's base and for Strength; low for the types and for the total if a second part exists. Test T-2.
- Verification: confirmed, confidence lowered for the types (2026-12-29): U29.5.2, the module, PE and both pages read. That a hidden Blast and Heat part exists is a stated observation newer than the last edit of `W:Ironbride` (2025-05-28), and an interface-based module row cannot refute it. The default stays because no amount is given.

### R3-AN-06 Ironbride's status chance: 60 %, not 15 %
- Severity: major (four times the procs)
- Spec location: 02 (base status chance); data pipeline
- Evidence, tested: `W:Ironbride` §Bugs "while status chance appears as 15% it's actual value seems to be 60%"; edit note of 2024-08-27: "tested in game using a 60/60 status mod and rank 1 sudden impact, pushing it to rarely
  deal 2 status effects; then only a 60/60 to consistently get only one status each hit". That fits 0.60 × 1.6 = 0.96 and 0.60 × 1.8 = 1.08 (calculation); 0.15 gives 0.24 and 0.27.
  Data: module 0.15; PE `procChance` 1.0 in 44.1.4 and 45, which would give 1.6 and 1.8, against the test unless the game changed since.
- Proposed rule: SC0 = 0.60 (R-G: a dated test beats untested fields), flagged; the tester asked for confirmation himself.
- Confidence: medium. Test T-1.
- Verification: confirmed (2026-12-29): edit note of 2024-08-27 (revision 2637995) read word for word; it says "either 60% or very close to it". Products recomputed. PE `procChance` is 1 in both versions. No patch note in the pages read changes it after the test.

### R3-AN-07 Ironbride's heavy, slide and slam fields in the module belong to a base of 300
- Severity: major (a factor of 5)
- Spec location: 07 §9.1 to §9.3, §4.3
- Evidence: module `HeavyAttack` 1500, `SlideAttack` 600, `SlamAttack` 600 are 5, 2 and 2 times 300, the displayed base; PE 2350, 940, 940 are 5, 2 and 2 times 470; `heavySlamRadialDamage` 1410 is 3 times, while the module's `HeavyRadialDmg` 300 is 1 times its base.
- Proposed rule: use the ratios on 1,500 × Str: heavy 5, slide 2, slam 2, heavy slam 3. Wind-up 0.7 s, not changed by Swift Momentum. The heavy is a projectile with an explosion; whether its damage sits on the direct hit or
  the explosion is unknown (default: one instance).
  Combo multiplier 1 for heavies, because no counter is shown (UNVERIFIED), with an override. Light chain: `cycle_loop` at 100 %.
- Confidence: high on the ratios 5 / 2 / 2, medium on the heavy slam's 3, low on the combo counter. Test T-3.
- Verification: confirmed with an addition (2026-12-29): all ratios recomputed; heavy, slide and slam agree between module and PE, the heavy slam radial does not (PE 3, module 1).

### R3-AN-08 Arquebex: fixed 12,010, and two pages disagree about Strength
- Severity: major
- Spec location: 01 Table 4.3-A; 00 §1.3
- Evidence: module and PE give 10 IMP plus 9,000 BLA and 3,000 HEA. `W:Voidrig` §Trivia explains the size ("its damage numbers were dramatically increased for the Tennocon demo"). `W:Guard Mode` says shots inflict "150 / 250 / 350 / 500 Blast and Heat damage" with
  the Strength icon, 24 times less than the data. `W:Necramech Intensify` §Notes: "Depicts Voidrig using Arquebex despite power strength not affecting the ability."
- Proposed rule: base from the data at every ability rank, model `none`. The `Guard Mode` paragraph is contradicted by the attack rows on the amount, so it is weak evidence for its Strength icon.
- Confidence: high on the base, medium to high on Strength. Test T-4.
- Verification: confirmed (2026-12-29): data, both page statements and the Voidrig trivia read. The `Necramech Intensify` note has stood since 2020-12 and was kept in the edits of 2025. `Guard Mode` itself said until its rewrite of 2023-02-06 (revision 2569947): "Unlike most Exalted Weapons, the Arquebex damage is NOT affected by Ability Strength through Necramech Intensify" (added by verifier). The rewrite put the Strength icon there with the wrong amounts and no edit note, so two explicit statements stand against one icon and `none` is well supported.

### R3-AN-09 Arquebex: gates
- Severity: major
- Spec location: 04 §5.3 (Critical Focus, Marked Target, Deadly Efficiency), 06 §11.3, 09 OQ-906
- Evidence: section 4.3; `W:Critical Focus` and `W:Marked Target`: "this mod has no effect when equipped on Arquebex"; `W:Arquebex` §Notes: "Despite being an Archgun, Arquebex lacks Arcane Enhancement slots"; `W:Buffing Fields`: "The AoE does not benefit".
- Proposed rule: infinite ammunition, no reload; Critical Focus, Marked Target, both Deadly Efficiencies, magazine, ammo and reload mods without effect; no arcanes (closes OQ-906 for Arquebex); buffing fields act on the 10-damage direct hit only; no weak-point multiplier on the explosion.
- Confidence: high. Deadly Efficiency is inferred from "does not reload".
- Verification: confirmed (2026-12-29): each quote found; `W:Primed Deadly Efficiency` has the same sentence as the unprimed mod. For Ironbride OQ-906 is answered by the general sentence only ("Archmelees, and Necramechs do not have associated Arcanes and slots").

### R3-AN-10 An arch-gun held by a Necramech is a third mode
- Severity: major (picking the wrong record changes the damage by a factor of 1.5 to 2 on most guns)
- Spec location: 06 §11.2; 00 §1.3
- Evidence, ammunition: `W:Archgun` §Necramech: "While they act mostly similar to Warframe ground combat Archguns, Necramech-wielded Archguns use the regenerating ammunition system from zero-gravity Archwing
  combat." U29.0.7: "Fixed Necramech Ammo regeneration speed not changing per weapon equipped."
- Evidence, the two records: on 19 of 20 guns the space record has 48 % to 67 % of the ground damage per shot (only Corvas Prime is equal), for example Imperator 50 against 100, Mausolon 120 against 180. Corvas must be
  compared per shot: 440 in one projectile against 11 pellets of 80.
- Evidence, damage in a Necramech (added by verifier): the difference comes from Update 35, "most Heavy Weapons (a.k.a. Archguns when used via the Archgun Deployer) have had their damage doubled … these apply only to Archgun
  Deployer versions of these weapons unless otherwise specified". A Necramech's gun is not called by the Deployer. Before that, both records were equal (U27.4: "space combat now uses ground “Heavy Weapon” stats").
  The sentence "mostly similar to Warframe ground combat Archguns" was already on the page on 2023-06-08 (revision 2588885), half a year before Update 35, so it says nothing about the doubled numbers.
- Proposed rule: damage, magazine, `ReloadDelay`, `ReloadRate`, `ReloadStyle` from "X"; `ShotType`, pellets and falloff from "X (Atmosphere)" ("mostly similar", UNVERIFIED). In practice: the ground attack scaled so
  that its damage per shot equals the space record's. Offer the full ground damage as an override until T-7 is done.

  | Gun | Uptime on the ground | Uptime on a Necramech (E-6.9, unmodded) |
  |---|---|---|
  | Imperator | 0.857 | 0.738 |
  | Kuva Grattler | 0.812 | 0.730 |
  | Mausolon | 0.947 | 0.868 |

  Critical Focus and Marked Target work while aiming, and also when "firing your gun while Hovering" (U29.5.7); Archgun Ace works (U30.5); Deadly Efficiency never does ("does not trigger in space combat or when driving a Necramech").
- Confidence: high for the ammunition, low to medium for the damage. Dual Decurions use "only a single Decurion"; no source says whether damage or rate changes (UNVERIFIED, no change assumed). Test T-7.
- Verification: damage rule refuted and replaced, the rest confirmed (2026-12-29): all 20 pairs compared by script with multishot; uptimes recomputed; patch notes of U27.4 and U35 and the old page revision read.

### R3-AN-11 Buffs need a gate for who holds the weapon
- Severity: major
- Spec location: 04 §4.2, §5.5 to §5.10, §6
- Evidence: section 3.4. In addition U45: "Fixed Vehicles not being able to trigger Mods, Arcanes, Archon Mods, and more — notably this affected … Necramechs", so arcanes on a mech's arch-gun can now stack.
- Proposed rule: a field `wielder` (warframe, Archwing, Necramech). For a Necramech all warframe ability buffs, warframe mods, archon shards and auras are off except those named in 3.2 to 3.4; the arch-gun's own arcanes are on; target debuffs stay on.
- Confidence: high for the named buffs and the warframe buffs in general, low to medium for the gun's own arcanes.
- Verification: confirmed, with a conflict added (2026-12-29): the general rule is also stated by `W:Profit-Taker Orb` §Tips ("Necramech's Archguns cannot receive buffs from Warframes or Arcanes"). That line is older (by 2025-01-24) than the arch-gun arcane slots of U40 and the U45 fix (2026-12-09), so the gun's own arcanes stay on by default; no source shows one working on a mech.

### R3-AN-12 Necramech mods and Necramech Strength are missing
- Severity: major
- Spec location: 04 §5; 09 §2.2; domain model (no Necramech item)
- Evidence: sections 3.2 and 3.3.
- Proposed rule: six catalogue rows and a small Necramech panel instead of a full 12-slot build (they always fit). Str from 3.3, separate from the warframe's Str.
- Confidence: high.
- Verification: confirmed (2026-12-29): mods and costs by script, Strength sources by page; Coaction Drift inference added in 3.3.

### R3-AN-13 Railjack Intrinsics raise Archwing and Necramech damage in every mission
- Severity: major
- Spec location: nowhere (no spec file contains the word)
- Evidence: section 3.5.
- Proposed rule: one input "Gunnery rank" (default 10), adding +0.20 to A for archmelee at rank 4, +0.20 to A for mech guns at rank 5, +0.25 to A for Archwing guns at rank 8. With Primed Rubedo-Lined Barrel and Sabot Rounds (A = 2.47) +0.20 is worth 5.8 %.
- Confidence: high that they apply; medium for the bucket of ranks 4 and 5.
- Verification: confirmed (2026-12-29): page read; 3.67 / 3.47 = 1.058; no spec file contains "intrinsic" or "gunnery".

### R3-AN-14 Space targets in Empyrean take one eleventh
- Severity: major for that scenario
- Spec location: 00 §1.3 ("Railjack and Empyrean damage" out of scope)
- Evidence: `W:Damage` §Empyrean: "Archguns and Archmelees deal 90.91% (10/11ths) reduced damage to space enemies"; the procs of seven types are replaced: Impact Concuss, Puncture Decompress (shields −8.5 %, current armor −9 %, 20 s, stacks multiplicatively), Slash Tear (+7.5 % damage taken, 20 s, stacks multiplicatively),
  Cold Immobilize, Electricity Scramble, Heat Sear (damage over 5 s), Toxin Intoxicate; combined-element procs "do not exist" there and do not enter the proc weights, but their damage counts. On-foot enemies are normal.
- Proposed rule: a target flag `space_empyrean` with the factor 1/11 in G and the proc table. Archwing missions outside Empyrean: no factor (no source gives one).
- Confidence: high for the factor. The size of Sear's damage is in no source read.
- Verification: confirmed, count corrected (2026-12-29): table of `W:Damage` §Empyrean read; it has seven rows, not six.

### R3-AN-15 Pugil exists and the Necramech page contradicts itself on its damage
- Severity: minor
- Spec location: none
- Evidence: `W:Necramech` §Combat prose: swipes and slams "deal no damage"; the infobox on the same section and `D:Pugil` give 250 and 500; `W:Necramech Seismic Wave`: "Slam attacks have a base damage of 500, with evenly distributed Impact, Puncture, and Slash" (the module forces Blast).
  The attack rows win over prose (R-F (a)). Two more statements that it does damage (added by verifier): `W:Necramech` §Mobility: "Sliding ragdolls and damages enemies in its path"; `W:Orphix (Mission)` §Tips: Resonators (3,000 health) "can be
  instantly destroyed with the Operator's Amp or Necramech's Melee, Slide, and Slam Attack".
- Proposed rule: optional weapon, 250 at 1/AS, crit 50 % and 2.0, no status, takes Necramech Pressure Point, Fury, Blitz, Seismic Wave; no mods of its own ("cannot be modded").
- Confidence: medium.
- Verification: confirmed (2026-12-29): module record and pages read; the case for damage is stronger than first written. The type of the slam (physical or Blast) stays in conflict.

### R3-AN-16 Buffs on archmelee in 04 are correct but incomplete
- Severity: minor
- Spec location: 04 line 1404 (Arcane Strike), line 1562 (Steel Charge, already names archmelee), line 798 (Garuda)
- Proposed rule: add archmelee to Arcane Strike and the passives of section 3.4; keep Holster Amp and Vigorous Swap off normal swings.
- Confidence: high for Arcane Strike and Garuda.
- Verification: confirmed (2026-12-29): 04 lines 798, 1404 and 1562 and EC-04-62 read; `W:Arcane Strike` and the passive pages say so.

### R3-AN-17 The archwing weapon module changed today
- Severity: minor
- Spec location: data snapshot (docs/data/pipeline.md)
- Evidence: revision 2839256 (2026-12-29): Corvas Prime charged shot status 20 % to 30 % (both modes), Onorix crit multiplier 1.3 to 1.25 ("Public Export; 1.3x is that, rounded"), charge triggers on Mausolon's laser, shot type on Morgha's mortar.
- Proposed correction: refresh the snapshot; Corvas Prime's charged shot applies 1.5 times as many procs as in the old copy.
- Confidence: high (diff of the two copies).
- Verification: confirmed (2026-12-29): field-by-field diff of the two copies: 7 changed fields (Corvas Prime 2, Mausolon 2, Morgha 2, Onorix 1), nothing else; PE has 0.30 and 1.25.

### R3-AN-18 Deadly Efficiency lacks its gate
- Severity: minor
- Spec location: 04 lines 1237 and 1284
- Evidence: `W:Deadly Efficiency`: "As Archguns only reload when used on foot with a Gravimag, this mod does not trigger in space combat or when driving a Necramech."
- Proposed rule: active only for ground arch-guns held by a warframe. The Primed version has the same sentence on its own page.
- Confidence: high.
- Verification: confirmed, one assumption replaced by a source (2026-12-29): both mod pages read; 04 lines 1237 and 1284 have no such gate.

## 8. In-game tests

| Id | Question | Setup | Reading |
|---|---|---|---|
| T-1 | Ironbride status chance | Bonewidow, Ironbride with no status mod, 50 hits on an enemy that survives; count status numbers per hit | 60 %: about 30 procs; 100 %: one per hit; 15 %: about 8 |
| T-2 | Ironbride damage types | the same hits, non-critical: total damage per hit, and do Heat or Blast procs appear without elemental mods? | any Heat proc proves the second part; 1,500 or 3,000 per hit gives its size |
| T-3 | Ironbride heavy and combo | unmodded: one light hit, one heavy at once, then 25 light hits and one heavy | heavy / light = 5; the second heavy doubled means a hidden counter |
| T-4 | Arquebex and Strength; Ironbride and Strength | non-crit numbers with and without Necramech Intensify | Arquebex ×1.0 or ×1.3; Ironbride ×1.3 (×1.69 would mean "applies twice") |
| T-5 | Archmelee heavy and combo | Archwing mission, unmodded Veritux: light hit, heavy at once, heavy after 25 hits | the first ratio is H (1 if PE is right); the second is 2 × H |
| T-6 | Archmelee light combo | film 5 loops of Agkuza and Veritux, note damage per input and time per loop | multipliers, time per input, loop delay |
| T-7 | Mech gun record | Imperator held by Voidrig, unmodded, on an unarmored target, Gunnery below 5 or known | 100 per shot is the ground record, 50 the space record (120 and 60 with Gunnery 5); decides R3-AN-10 |
| T-8 | Gunnery 5 on Arquebex; bucket | same mech with and without a base-damage mod, players with rank 4 and 5 | 12,010 or 14,412; additive or multiplicative with the mod |
| T-9 | Steel Charge on Ironbride and Pugil | with and without the aura | ×1.6 or no change |
| T-10 | Pugil damage | swipe and slam on a weak enemy | 250 and 500, or nothing |

T-1 to T-4 and T-8 to T-10 need a Necramech, so a landscape rather than the Simulacrum (`W:Simulacrum` does not mention Necramechs or Archwings).
- Verification: confirmed (2026-12-29): expected readings recomputed; T-2, T-5, T-6 and T-7 reworded.

## 9. Open points

- Ironbride: status chance, damage types, combo counter, damage of the third strike's radial hit, whether Necramech Blitz raises its slide (T-1 to T-3).
- Arquebex: Strength (T-4) and Gunnery 5 (T-8); whether ability rank changes the damage.
- Arch-gun in a Necramech: space or ground damage (T-7).
- Archmelee: the heavy multiplier (T-5); multipliers and time of the light combo (T-6); forced procs of the heavy; time of a slide.
- Archmelee: which warframe arcanes besides Arcane Strike apply; whether Arcane Fury does (no source either way).
- Necramech: damage auras other than Power Donation (T-9); effect of the single Decurion on its rate; Coaction Drift on Power Donation.
- Phoenix Talons in Archwing: `W:Focus` says "Focus cannot be used during Archwing segments"; whether the passive node counts is not stated. Default off.
- Which weapons Submersible missions use (no effect on damage).
- Heat's Sear damage and the space enemies' own data for an Empyrean target mode.

- Verification: confirmed (2026-12-29): still open. Searched again: Ironbride, Arquebex, the arch-gun damage in a Necramech, Submersible missions, Arcane Fury, Coaction Drift. The other points were accepted as open from the pages read, without a new search.

## 10. Refuted during verification

- "Attacks, `ShotType` and falloff [of an arch-gun in a Necramech] from 'X (Atmosphere)'", as far as the damage is concerned, and "a user who picks the space record gets half the damage on most guns". The doubling of
  Update 35 was given to the Archgun Deployer versions only (R3-AN-10).
- "A heavy attack is worth little" (archmelee). It holds only if the multiplier is 1.0, which is not shown (section 4.1, R3-AN-02).
- "'3X' is not explained." The template's documentation explains it as the number of hits (section 4.1).
- "For archmelee only `W:Archwing` speaks", read as excluding Submersible missions. That page says both things (section 2.3).
- "Six procs are replaced" in Empyrean: seven (R3-AN-14).

## 11. Verification

One pass, 2026-12-29.

**Rebuilt by script** (own python3 reader of the Lua modules and PE): the 8 archmelee rows and their quantization; the ratios of section 2.1; Ironbride, Arquebex and Pugil; 22 archmelee and 27 Necramech mods; 20 pairs of arch-gun
records; the diff of the two module revisions; all worked numbers, uptimes and the heavy-cycle gain. No table value differed. The heavy and slide ratios were also computed for every melee record in PE, which showed that 1.0 is not
a safe heavy multiplier.

**Read by hand:** the pages behind every finding, the edit histories of twelve pages and modules, and old revisions of `Archgun`, `Guard Mode`, `Exalted Ironbride`, `Necramech Intensify`, `Ironbride` and `Profit-Taker Orb`. The only
test in the file is the status chance of Ironbride (2024-08-27); everything else is stated or calculated.

**Verdicts on the 18 findings:** 16 confirmed, some with corrections or additions; 1 partly confirmed (02); 1 with its main rule refuted and replaced (10).

**Not checked:** the list of pages in section 1 as such (only pages behind a statement were opened), old PE versions (GitHub API refused), the forum document behind the passive list of `W:Archwing`, videos, and anything in the game. Patch notes were read through the wiki.
