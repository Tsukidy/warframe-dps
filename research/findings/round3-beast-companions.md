Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: beast companions and their claws

## 1. Scope and method

**How to use this file.** Section 2.1 has one row per claw weapon, 2.2 every mod that fits the claws, 2.3 the damage formula, 2.4 the bonuses from outside the claws, 2.5 the player
buffs, 2.6 the special attacks, 2.7 timing, 2.8 which rules of `round3-companion-weapons.md` (here "RCW") carry over, 2.9 two worked examples, 2.10 what the calculator needs. Section 3 has the
findings, section 4 the tests, section 5 the open points.

**What I read.** `W:Claws_(Beast)` (rev 2743179), `W:Beast`, `W:Companion`, `W:Kubrow`, `W:Kavat`, `W:Predasite`, `W:Vulpaphyla`, the pages of the 15 beasts of the companion slot (above the patch history), `W:Venari` and
`W:Khora/Abilities/Passive`; the pages of all 32 claw mods, of the precepts in 2.6 and of the companion mods in 2.4; the pages of the Hunter, Mecha, Strain and Tek sets; `W:Mod`,
`W:Mod/Compatibility`; the beast lines of Update 37 to 37.0.9 and Update 45. I searched every cached wiki page for lines that name a beast or a companion together with a damage word
(247 lines, read cut to 330 characters) and ran nine wiki searches for tests of attack rate and buckets. Data: `Module:Weapons/data/companion` (rev 2839257, 2026-12-29; its history searched for five weapons), `Module:Mods/data`
(pinned copy and the live copy of today: the claw, beast, Kubrow, Kavat and general companion mods are equal), `Module:Companions/data`, the cached Public Export (weapons and upgrades), and all cached community sheets.

**How the tables were built.** A script wrote table 2.1 from the module and checked that all 17 `Slot = Beast` records have one attack and `FireRate = 1`. Mod values are the module's at maximum rank; a script compared
the 32 claw mods with the Public Export (numbers of the card, drain, ranks): no difference. The rows of 2.2 to 2.8 are by hand. All effects are python3 calculations without the 1/32 rounding and without armor.

**Kinds of evidence.** *Tested*: the page or its edit comment says that it was tested. *Stated*: a page or patch note says it. *Inference*: mine. *Decision*: what I suggest where no source answers. "Since" gives the date of the
sentence, found by a search through the page history, not of the page revision.

**Abbreviations.** `W:` wiki page, `M:` wiki module, PE Public Export, A base-damage bucket, C Condition Overload bucket, E element bucket, F faction bucket, G own factor, CC and CD crit chance and multiplier, n number of
status types on the target, M the player's melee combo multiplier.

**Not covered.** In-game tests; videos; the behaviour of the AI (how often a beast really hits); damage of precepts that do not use the claws (listed in 2.6 only); defensive and loot mods; the Warframe summons that are not companions
(for example the Swarm Kavats of Inaros, `W:Scarab_Swarm` L21). Laika (Stena-Zix) is a hound and is in RCW 2.2.4.

## 2. Results

### 2.1 The 17 claw weapons

Each has one attack, "Normal Attack", without a `ShotType`, `Class = "Claws (Beast)"`, `FireRate = 1` (see 2.7). "Mean" is one unmodded hit with average crits. The next column is CC and CD with a rank 10 Bite alone.
The table of `W:Claws_(Beast)` agrees with every number.

| Weapon | Companion | Mod group | Damage | Total | CC | CD | Status | Mean | With Bite: CC / CD | Note |
|---|---|---|---|---|---|---|---|---|---|---|
| Chesa Claws | Chesa Kubrow | Kubrow | IMP 275 | 275 | 15 % | 1.5x | 15 % | 295.625 | 64.5 % / 4.8x | – |
| Huras Claws | Huras Kubrow | Kubrow | SLA 350 | 350 | 20 % | 3.5x | 5 % | 525 | 86 % / 11.2x | – |
| Raksa Claws | Raksa Kubrow | Kubrow | PUN 250 | 250 | 7.5 % | 2.5x | 20 % | 278.125 | 32.25 % / 8x | – |
| Sahasa Claws | Sahasa Kubrow | Kubrow | IMP 300 | 300 | 10 % | 3x | 5 % | 360 | 43 % / 9.6x | – |
| Sunika Claws | Sunika Kubrow | Kubrow | SLA 550 | 550 | 7.5 % | 3.5x | 7.5 % | 653.125 | 32.25 % / 11.2x | – |
| Helminth Claws | Helminth Charger | Helminth | SLA 200, TOX 50 | 250 | 7.5 % | 2.5x | 25 % | 278.125 | 32.25 % / 8x | R3-BC-11: the Toxin is a trait |
| Medjay Claws | Medjay Predasite | Kubrow | SLA 175, VIR 175 | 350 | 10 % | 3x | 20 % | 420 | 43 % / 9.6x | – |
| Pharaoh Claws | Pharaoh Predasite | Kubrow | PUN 162, GAS 162 | 324 | 7.5 % | 2.5x | 25 % | 360.45 | 32.25 % / 8x | – |
| Vizier Claws | Vizier Predasite | Kubrow | IMP 150, COR 150 | 300 | 5 % | 3x | 30 % | 330 | 21.5 % / 9.6x | patch text says 2x: R3-BC-10 |
| Adarza Claws | Adarza Kavat | Kavat | PUN 45, SLA 45 | 90 | 30 % | 2.5x | 5 % | 130.5 | 129 % / 8x | – |
| Smeeta Claws | Smeeta Kavat | Kavat | SLA 80 | 80 | 20 % | 2x | 7.5 % | 96 | 86 % / 6.4x | – |
| Vasca Claws | Vasca Kavat | Kavat | SLA 110 | 110 | 15 % | 2x | 25 % | 126.5 | 64.5 % / 6.4x | – |
| Crescent Claws | Crescent Vulpaphyla | Kavat | PUN 50, ELE 50 | 100 | 22.5 % | 2x | 17.5 % | 122.5 | 96.75 % / 6.4x | – |
| Panzer Claws | Panzer Vulpaphyla | Kavat | SLA 45, TOX 45 | 90 | 25 % | 2x | 12.5 % | 112.5 | 107.5 % / 6.4x | – |
| Sly Claws | Sly Vulpaphyla | Kavat | IMP 40, MAG 40 | 80 | 20 % | 2x | 20 % | 96 | 86 % / 6.4x | – |
| Venari Claws | Venari | Kavat | SLA 40 | 40 | 20 % | 2x | 20 % | 48 | 86 % / 6.4x | patch text says 30 %: R3-BC-09 |
| Venari Prime Claws | Venari Prime | Kavat | SLA 55 | 55 | 20 % | 2x | 20 % | 66 | 86 % / 6.4x | patch text says 30 %: R3-BC-09 |

"Mod group" follows the module's tags: Predasites count as Kubrows (`KUBROW_WEAPON`), Vulpaphylas as Kavats (`KAVAT_WEAPON`), as `W:Mod/Compatibility` §Beast Claws Weapons shows. The beasts are not in the Public Export (0 of 17 records),
so the wiki is the only source of these numbers.

**Slots.** "Beast Claws have 8 general slots and a Posture slot" (`W:Mod` L162). No exilus slot and no arcane slot is named. Each has "a built-in Orokin Catalyst" (`W:Claws_(Beast)`). A rank 3 posture gives 5 capacity, doubled by the matching Penjaga
polarity (the default of the slot, `W:Posture_Mods`), so 60 + 10 = 70. No rivens ("cannot generate an associated Riven Mod", `W:Kubrow` §Beast Claws). No Umbra Forma and no stance Forma (Hotfixes 37.0.2, 37.0.4).

- Verification: confirmed (2026-12-29): table rebuilt with an own script from the live module (rev 2839257) and compared with the 17 rows here and the 17 rows of `W:Claws_(Beast)`: no difference in damage, crit, status, mean, Bite columns or mod group. `M:Companions/data` gives the same 17 sets. No `BeastWeapons` record in the Public Export. The quotes on slots, Catalyst, rivens, Forma and posture capacity were opened.

### 2.2 The 32 mods of the claws

Values at maximum rank. "All" = every beast, Venari included. "Bucket" uses the terms of 2.3.

| Mod | Drain at rank 0, max rank | Fits | Effect | Bucket | Evidence for the bucket |
|---|---|---|---|---|---|
| Maul | 4, 10 | all | +3.30 melee damage | A | stated: `W:Hunter_Set`, `W:Strain_Fever` |
| Brute, Disabling, Precision Conditioning | 4, 10 | all, one of the three | +3.85 melee damage; converts all base physical damage to Impact, Puncture, Slash | A, and a step on the base | stated: "Damage bonus is multiplicative to base damage mods like Maul, Precision Conditioning" (`W:Tandem_Bond`); not exclusive with Maul |
| Strain Fever | 6, 3 | Helminth Charger | +0.40 per cyst, up to 8, which are reached only at the end of a cycle (R3-BC-12) | A | stated: "stacks additively with Maul" (since 2018-12-28) |
| Cull the Weak | 4, 5 | all | +0.60 melee damage per status type; non-critical hits +2.40 | C, and G on hits with crit tier 0 | C stated (page links the Condition Overload mechanic); how it adds and the +2.40: inference, R3-BC-04 |
| Bite | 6, 10 | all | +3.30 CC, +2.20 CD | CC and CD, relative | stated: `W:Hunter_Synergy`: "10% (Base) + 10% x 330% (Bite) + 30% (Hunter Synergy) = 73%" |
| Hunter Synergy | 4, 5 | all | +0.30 × the total CC of the player's primary | CC, absolute | stated, same example |
| Mecha Overdrive | 6, 5 | Kubrows, Predasites; not Helminth | +0.60 × the total status chance of the player's primary; +0.90 status duration | status chance, absolute; duration | inference from a stated case: it raises a shockwave with 0 % status (`W:Seismic_Bond`) |
| Burning, Chilling, Sepsis, Shocking Claws | 4, 10 | all, one of the four | +3.30 Heat, Cold, Toxin, Electricity; +3.30 status chance; converts the other basic elements | E; status chance relative; a step on the elements | stated, R3-BC-06 |
| Flame Gland, Frost Jaw, Venom Teeth, Shock Collar | 4, 3 | all | +0.60 Heat, Cold, Toxin, Electricity; +0.60 status chance | E, relative | stated: together "240%" status chance |
| Radon Claws | 4, 3 | all | +0.60 Radiation; +0.80 CD | E, does not combine; CD relative | module |
| Magnetic Claws | 4, 3 | all | +0.60 Magnetic; +0.40 status duration | E, does not combine | module |
| Caustic Bloodlust (Update 45) | 4, 3 | all | +0.60 Corrosive; +0.10 attack speed | E, does not combine; speed: 2.7 | module |
| Sensate Claws (Update 45) | 4, 5 | all | +0.90 Tau | the Tau term of AC-02, R3-BC-20 | module |
| Bell Ringer | 4, 3 | all | +4 Impact procs per hit, knockdown | forced procs | stated |
| Magnetic Strike | 2, 3 | all | a Magnetic proc with every Impact proc (100 %) | extra proc | stated; includes the procs of Bell Ringer (`W:Magnetic_Strike` §Tips) |
| Immunity Resistance | 4, 3 | all | +0.50 status damage | status damage; times F | stated: `W:Summoner's_Wrath` (since 2026-07-26) |
| Bloodthirst | 4, 3 | all | heals 100 per Slash stack | none | – |
| Swipe | 2, 3 | Kavats, Vulpaphylas | +4 targets, +2 m | none on one target | – |
| Assassin Posture | −2, 3 | all | +3.00 damage to overguard | G, only on overguard | stated: Unleashed "stacks multiplicatively with Maul and Assassin Posture" (since 2026-10-25) |
| Persistent Posture | −2, 3 | all | +0.40 Impact; stays on one target | physical mod | stated as "Impact damage"; acts on base Impact only by the general rule (inference) |
| Protector Posture | −2, 3 | all | +4 Puncture procs per hit | forced procs | stated |
| Frenzied Posture | −2, 3 | all | +0.80 status duration; changes target after each hit | duration | stated |
| Balanced Posture | −2, 3 | all | staggers within 2 m | none | – |
| Elusive Posture | −2, 3 | all | the beast does not attack | no DPS, except clones of Duplex Bond | stated |

There is no faction mod for claws, no multishot, and the only claw mod with attack speed is Caustic Bloodlust. Player melee mods do not fit: apart from four player stances (R3-BC-19) the module has no other mod of the types Claws, Kubrow Claws and Kavat Claws.

- Verification: corrected (2026-12-29): all 32 mods taken from the live `M:Mods/data` and compared by script with the Public Export (numbers of the card, drain, ranks): 32 of 32 equal; effects, drain and "fits" checked against the table; 20 mods without `UpgradeTypes` confirmed, and the entry of Caustic Bloodlust lacks its attack speed (added by verifier). The bucket quotes were opened. Changed: the date of the Strain Fever sentence, the number of stances. `Type = Claws` has 33 mods = 29 of this table + 4 stances; Swipe, Mecha Overdrive and Strain Fever have types of their own.

### 2.3 The damage of one claw hit

The order of the spec's stages stays. New are the conversion steps, the two link stats and two own factors.

```text
B        base damage per type (2.1)
B1       physical part all into one type, if a Conditioning mod is equipped; elements in the base stay
A        3.30 Maul + 3.85 Conditioning + 0.40·cysts + 0.25·N_Hunter (Slash status on target) + Arcane Rapport 3.00 + ...
C        0.60·n (Cull the Weak), adding
E        elements on the total base; basic elements converted if one of the four conversion claws is equipped
G        (1 + 0.30·M) Tandem Bond  ·  (1 + 2.00·k) Fear Sense, k casts on the target  ·  buffs of 2.5
F        Roar + Summoner's Wrath (one sum); again on DoT ticks
CC       CC0·(1 + 3.30) + 0.30·CC_primary + absolute bonuses (Covenant, Puncture status, Cat's Eye)
CD       CD0·(1 + 2.20 + 0.80)
tier 0   × (1 + 2.40) with Cull the Weak
hit      = B1·(1 + A + C)·(elements)·G·(1 + F)·crit
```

**One bucket or two?** A sentence of `W:Fear_Sense` separates "base damage" from "melee damage bonuses (such as Maul)" (since 2025-10-06), as the spec does for thrown glaives. Two others put weapon damage into Maul's bucket: Strain Fever (its upgrade type in the
module is `WEAPON_DAMAGE_AMOUNT`, Maul's is `WEAPON_MELEE_DAMAGE`) "stacks additively with Maul", and the Hunter set is "additive with other sources of base damage (e.g.: Maul)" (since 2026-12-22). Decision: one bucket, and Fear Sense as its own factor. Test R3-BC-T4.

**What the decision leaves open (added by verifier).** The full sentence of `W:Fear_Sense` L28 is: the bonus "is additive with other sources of base damage, but is multiplicative to both melee damage bonuses (such as Maul) and faction damage bonuses". Read literally there are two
buckets, (1 + base damage) · (1 + melee damage), and Fear Sense sits in the first one. With Maul, the Conditioning mods and Fear Sense alone this equals the own factor used here. It differs as soon as another "base damage" bonus is active, first of all Arcane Rapport ("additive to base damage
bonuses from mods like Serration or Hornet Strike"): Maul, Arcane Rapport and one cast give 7.30 · 3 = 21.9 in the block above and 4.30 · (1 + 3.00 + 2.00) = 25.8 in the literal reading. The Hunter set page names Maul itself as "base damage", so the wiki's words are not used consistently.

- Verification: corrected (2026-12-29): every line of the block traced to 2.2 and 2.4; the three sentences on buckets opened and their dates checked in the page history (Fear Sense 2025-10-06, Hunter set 2026-12-22, Strain Fever 2018-12-28). Added: the first half of the Fear Sense sentence, which the draft left out, and the case in which it matters. The place of Astral Bond, Arcane Rapport and Trample in A, and G for Ensnare, are inferences.

### 2.4 Bonuses from the companion, the sets and the player's build

| Source | Effect on the claws | Bucket | Fits | In the spec today | Source |
|---|---|---|---|---|---|
| Tandem Bond | +0.30 × M for 30 s after a heavy attack that hits; not from heavy slams or glaive recall explosions. The hits also give the player +6 combo | G: "multiplicative to base damage mods" (since 2026-06-12) | beasts only | 07 has the combo, not the damage; timer: R3-BC-21 | `W:Tandem_Bond` (rev 2784436) |
| Fear Sense | +2.00 for 25 s; stacks with itself: "3x with 1 cast, 5x with 2 casts, 7x on 3 casts"; cooldown 10 s | G: times melee damage and times faction | Kavats, Vulpaphylas | no | `W:Fear_Sense` (rev 2803121) |
| Hunter set | +0.25 per piece against targets with a Slash status, 6 pieces +1.50 | A | all but Venari, who neither gets it nor counts | 04 §5.11 "out of scope" | `W:Hunter_Set` (rev 2836827), `W:Khora/Abilities/Passive` |
| Strain set | gives the cysts: 2 per piece, 4 pieces 8 cysts; they grow one per 3 s and "erupt every 25s" (PE `ExportModSet`), so 8 is the peak, not the average: R3-BC-12 | input of Strain Fever | Helminth Charger | 04 §9 | `W:Strain_Set` |
| Mecha set | marks a target; its kill spreads statuses | none on one target | Kubrows, Predasites | 04 §9 | `W:Mecha_Set` |
| Tek set | a zone of 50, 100, 150, 200 Slash damage per second (1 to 4 pieces); 4 pieces: about 10 s on, 5 s off | separate damage, not claws | Kavats, Vulpaphylas | 04 §9, without the zone's own damage | `W:Tek_Set` |
| Trample | +0.10 melee damage per enemy hit for 5 s | A (inference) | Helminth Charger | no | `M:Mods/data` |
| Astral Bond | +0.60 damage and +0.30 Void for 10 s | Void in E; the +0.60 in A (inference, as in RCW) | all | no (R3-RB-12) | `W:Astral_Bond` |
| Momentous Bond | +1.20 of a random element, 30 s; several at once; "Bonus only applies on companion's normal attack" and on shadow Kavats | E, combines with nothing and is not converted (tested, 2024-11-20) | all | no (R3-RB-12) | `W:Momentous_Bond`, `W:Burning_Claws` |
| Seismic Bond | 4 m shockwave of 0.30 of the melee damage, Impact, 0 % status, needs a channeled ability; not through overguard | extra hit; scales with A, not with E | all | no (R3-RB-12) | `W:Seismic_Bond` |
| Vicious Bond | −0.15 armor per hit | target | all | AC-135 | `W:Vicious_Bond` |
| Duplex Bond | up to 3 clones for 30 s: "They can use all the claw mods and deal full damage with them"; postures apply; not Momentous, Astral, Vicious, Seismic or Tandem Bond, nor Arcane Rapport | number of attackers | all but Venari | no (R3-RB-12) | `W:Duplex_Bond` (rev 2832144) |
| Contagious Bond | spreads statuses on a kill | other targets | all | no | `W:Contagious_Bond` |
| Tenacious Bond | nothing for the claws; +1.2 final CD for the **player** if the beast has CC ≥ 0.50 | – | all | 04 §5.11, incomplete: R3-BC-17 | `W:Tenacious_Bond` |
| Arcane Rapport | +3.00 for 5 s after ability Blast damage | A: "additive to base damage bonuses" | "Companion Weapon damage" | AC-26 | `W:Arcane_Rapport` |
| Theorem Infection | +0.24 per second up to +3.60 of the zone's element | E; two zones can combine | all, Venari named | no (R3-RB-12) | `W:Theorem_Infection` |
| Summoner's Wrath | +0.75 (+0.992 for the owner with Coaction Drift) | F, twice on DoT; that it adds to Roar on beasts follows from the general line L29, the explicit line L37 speaks of "non-beast companions" | all, Venari named | 04 §5.13 | `W:Summoner's_Wrath` (rev 2831455) |
| Full Moon (Titania) | ×1.75; "currently only 50%" by the bug note | G; not added to Summoner's Wrath | "Companions" | no (R3-RB-12) | `W:Tribute` L27, L45 |
| Ensnare (Khora) | "150% damage from Venari"; tested 2025-02-21 on an unmodded Snare (35 against 53 on a Heavy Gunner, edit comment of rev 2666006); the tips of the page still say "double damage" | G ×1.5 (the test does not show the bucket: inference) | Venari only | no | `W:Ensnare` L27, `W:Khora/Abilities/Passive` |

- Verification: corrected (2026-12-29): the pages of all rows read (of Tribute only the lines on Full Moon, of Ensnare those on Venari), values compared with the module cards, "in the spec today" checked by searching 00 to 10 and the register for every name. Manifold Bond is rightly absent: its module type is Robotic. Changed: Strain set (growth), Ensnare (it is tested, and what the test does not show), Summoner's Wrath (what is said about Roar). Clones under Theorem Infection stay in conflict: `W:Duplex_Bond` L30 says yes, `W:Theorem_Infection` L75 says no.

### 2.5 Player buffs

Table 2.6 of RCW holds, because its sources say "Companions" and not "robotic weapons". What is special to beasts:

| Buff | Reaches the claws? | Source |
|---|---|---|
| Roar, Covenant, Vector-Overdrive Pad, Total Eclipse, Nourish, Anabolic Pollination | yes, as in RCW 2.6. Anabolic Pollination "Affects ... the Pharaoh Predasite itself" and does not combine | the pages; `W:Anabolic_Pollination` |
| Parasitic Link (+0.25 weapon damage) | yes for a beast; not for a Vulpaphyla in its larval state | `W:Parasitic_Link` L14, L56 |
| Cat's Eye (+0.60 absolute CC, 10 s) | yes for the Adarza itself: it "can satisfy the critical chance requirement *without* Bite" (30 % + 60 %; since 2026-08-26). A relative +60 % would give only 48 %, below the threshold of 50 %, so the sentence also confirms "absolute". Uptime at most 10 s of 30 (`W:Cat's_Eye` L37). RCW had no source for companions; other companions stay an inference from "allies" | `W:Tenacious_Bond` |
| Arcane Avenger | no: it "does not contribute" to the beast's crit chance | `W:Tenacious_Bond` |
| Warcry, Haste Mote (attack speed) | the buff reaches companions; whether claws speed up is not said: 2.7 | `W:Warcry` L21, `W:Reservoirs` L42 |
| Eclipse without the augment, Prismatic Gem, Harmony, Mecha Empowered | no | RCW 2.6 |
| Steel Charge and other class auras; warframe arcanes, shards, focus | no source for companions. Decision as in RCW: off, with a switch | – |
| Crimson shards, scopes and other crit or status bonuses of the **primary** | yes, through Hunter Synergy and Mecha Overdrive | `W:Hunter_Synergy` "including temporary buffs like Galvanized Scope"; `W:Crimson_Archon_Shard` L34 |
| Strangledome | target side: "double damage from abilities and weapons". That Venari also gets it is said only in a tip | `W:Strangledome` L50, L53 |
| Puncture status | target side: up to +0.25 CC on "weapon damage"; Protector Posture keeps it at the cap | `W:Damage/Puncture_Damage` L20 |

- Verification: corrected (2026-12-29): the quoted lines opened, RCW 2.6 read. Changed: line number of Strangledome; uptime of Cat's Eye added. Arcane Camisado and Master's Summons, which name companions or Venari, give Ability Strength, speed and healing only, no claw damage (added by verifier). I went through 409 lines of the cached wiki that name a companion together with a damage word (own search, cut to 330 characters) and found no further buff on claw damage.

### 2.6 Special attacks (precepts)

Values at maximum rank. "Claws" says whether the page or patch note ties the attack to the claw weapon.

| Precept | Beast | Attack | Cooldown | Claws |
|---|---|---|---|---|
| Sharpened Claws | Kavats, Vulpaphylas | 300 % damage, "multiplicative to all other damage increases"; −120 % armor, once per target | 4 s | yes |
| Pounce | Kavats, Vulpaphylas | 90 % "of Modded Damage", stuns | ~8 s | yes |
| Territorial Aggression | Kavats, Vulpaphylas | for 15 s each enemy within 6 m has a 30 % chance per second to be hit by a shadow Kavat "that does the same damage as your real Kavat" | not given | yes; Momentous Bond applies, Tandem Bond gets combo |
| Draining Bite | Vasca | 150 % damage with 5 Slash stacks; crit, status, elements and duration of the claws ("tested", 2025-12-31) | 20 s | yes |
| Hunt | Huras | 120 % damage, "uses the pet's weapon damage" | 10 s | yes |
| Savagery | Sunika | up to 8 enemies in 10 m, the damage is "exact to one normal attack of the Kubrow" | ~20 s | yes |
| Unleashed | Sunika | +300 % damage to overguard, times Maul and Assassin Posture | – | yes |
| Ferocity | Sahasa | a finisher with +300 % crit chance, only on targets open to finishers | – | not said |
| Trample | Helminth Charger | 160 Toxin damage, forced Toxin proc, can hit several times; "only affected by Base damage mods" | ~8 s | partly |
| Paralytic Spores | Medjay | 160 damage; Update 37: "now scales off the pet's equipped weapon" | ~20 s | partly |
| Infectious Bite | Medjay | finisher with +200 % finisher damage, then pustules | – | not said |
| Crescent Charge | Crescent | 200 Puncture, then 20 % of the thrown enemy's health; Update 37 adds "the Vulpaphyla's weapon damage" | – | partly |
| Viral Quills | Panzer | 6 quills of 60 Viral, 24 % crit, 2.2x, 2.2 % status; crit, element, status and conversion mods apply, base damage is not named | 4 s | partly |
| Acidic Spittle | Vizier | 120 Corrosive; elements and status mods, not Maul or Bite; Update 37: "always applies Corrosion status to its target now" (forced proc, added by verifier) | 5 s | partly |
| Endoparasitic Vector | Pharaoh | 20 Viral per second, end explosion Blast; elements, not Maul or Bite | ~11 s | partly |
| Volatile Parasite | Predasites | 400 Viral plus absorbed damage | 15 s | no |
| Snare | Venari (Attack posture) | 5 hits of 350 Slash × Strength, forced Slash; Maul, elements and status chance apply; 0 % crit, no Bite or Hunter Synergy | 3 s, none with a mark | yes |
| Proboscis (added by verifier) | Helminth Charger | pulls an enemy, 100 damage | ~8 s | not said |
| Strain Eruption, maggots (added by verifier) | Helminth Charger | each maggot that dies: 4 % of an enemy's current health as Corrosive within 8 m, forced Corrosive | one eruption per 25 s | no |
| Reflect (added by verifier) | Adarza | 40 % chance to reflect a hit it takes, +60 % | – | no |
| Crescent and Panzer Devolution (added by verifier) | Crescent, Panzer, when downed | larva for 30 s: charge of 100 Puncture; quills of 60 Viral | – | not said |

- Verification: corrected (2026-12-29): all rows compared with the pages, the module cards and the lines of Update 37: values right. Five attacks were missing (four rows) and one forced proc; added. The WF sheet r483 says of precepts "Doesn't get any mods", but tests only the hound's Synergized Prospectus ("Likely the same for all the other precepts, I just don't care to test"); the pages of the beasts' precepts are specific and win.

### 2.7 Attack timing

- **Rate.** The module gives `FireRate = 1` for all 17 records. The records were added on 2025-03-10 (rev 2669659; Panzer Claws as a trial on 2025-03-01); PE has no beasts, so the value has no outside source. No page gives a hit rate, and nine wiki searches found no test. Treat 1 per second as a placeholder.
- **Attack speed.** `W:Caustic_Bloodlust` states "+10% Attack Speed" of Beast Claws, and `W:Warcry` L21 names companions. Against it, `W:Akaten`, `W:Batoten` and `W:Lacerten` say that attack speed mods have no effect on hounds, and ground companions "share similar behavior and animation" (`W:WARFRAME_Wiki:Research` L64). Unresolved.
- **Combo.** No page names an own combo counter, heavy attacks or slams of a beast; the player's counter matters only through Tandem Bond.
- **Uptime.** Fear Sense: with 25 s duration and a 10 s cooldown that runs from the cast, 3 casts overlap half of the time and 2 the other half: ×6 on average on a target that stays in range. That the cooldown runs from the cast is an inference from the page's "7x on 3 casts".

- Verification: confirmed (2026-12-29), one date corrected: history of the module read by script (77 revisions): `FireRate` was 1 from the first record on and never changed. I ran twelve further wiki searches (attack rate, attack speed, headshots, buckets) and searched all cached sheets for Kavat, Kubrow and Beast: no measurement. ×6 for Fear Sense recomputed (2.5 active casts on average).

### 2.8 Which rules of `round3-companion-weapons.md` apply

| Rule there | For claws |
|---|---|
| Mods of the weapon's class | does not apply: claws take only the 32 mods of 2.2 |
| Mode of Condition Overload: tested rows | none for claws. The WF sheet has rows 471 to 485 for companion weapons, none for beasts; the wiki checklist has none either. By rule R4a (melee strike without `ShotType`) `adding`; Hound Melees "Adds" (WF r478) is the nearest tested relative |
| Galvanized stacks only through the player (R3-RB-04) | not needed, no such mod fits |
| "When aiming", first and last shot, magazine, ammunition, buffing fields | not needed |
| Summoner's Wrath in F (R3-RB-11) | applies; Venari is named, and the page speaks of beasts: Immunity Resistance multiplies with it |
| Buff table and `reaches_companion` (R3-RB-03) | applies, with 2.5 |
| Missing sources (R3-RB-12) | applies to all but Diversified Denial and Fired Up |
| `companion_loop` (R3-RB-01) | applies in the form for hounds: one hit per 1 / FireRate, no stance, no combo, no heavies. Attack speed differs: 2.7 |
| "Active weapon" of set counting (R3-RB-10) | applies; the claws and the beast add their own pieces |
| Rule M2, two buckets (R3-RB-13) | the class is not Glaive, so M4 `standard` answers; see 2.3 |
| On-kill mods, headshots | no on-kill claw mod exists. Weak-point hits by companions are stated in general (`W:Arcane_Precision` L45); the multiplier is not |

- Verification: confirmed (2026-12-29): rows 471 to 485 of the WF sheet read (no beast; r478 "Hound Melees | 100% | Adds | 100%"), rules R4a and M4, RCW findings 01, 03, 04, 10, 11, 12 and 13 opened. The word "tested" for r478 holds as a reading of the sheet's owner without numbers in the row.

### 2.9 Worked examples

**Huras Claws** (350 Slash, 20 %, 3.5x): Maul, Precision Conditioning, Bite, Sepsis Claws, Venom Teeth; one neutral, unarmored target.

| Step | Value |
|---|---|
| Base | 350 · (1 + 3.30 + 3.85) = 2,852.5 |
| Elements | 1 + 3.30 + 0.60 = 4.90 → 13,977 non-critical |
| Crit | CC 0.86, CD 11.2 → 9.772 |
| Mean hit | **136,586** (at the module's 1 per second, also per second) |

Each source alone on top of that:

| Added | Factor | Added | Factor |
|---|---|---|---|
| Tandem Bond at 12x combo | 4.60 | Hunter Synergy, primary with 100 % CC | 1.31 |
| Total Eclipse (+2.00) | 3.00 | Radon Claws | 1.40 |
| Summoner's Wrath | 1.75 | Arcane Rapport | 1.37 |
| Summoner's Wrath and Roar (+0.50) | 2.25 | Puncture status at 5 stacks | 1.26 |
| Full Moon at 0.75 / 0.50 | 1.75 / 1.50 | Cull the Weak, 3 statuses | 1.26 |
| Theorem Infection, full | 1.73 | Momentous Bond, one element | 1.24 |
| Covenant (+0.50) | 1.52 | Hunter set, 6 pieces | 1.18 |

**Smeeta Claws** (80 Slash), same mods: 80 · 8.15 · 4.90 = 3,194.8; CC 0.86, CD 6.4 → 5.644; mean 18,031. With Fear Sense at 1, 2, 3 casts: 54,094, 90,157, 126,220.

- Verification: corrected (2026-12-29): all steps and the 14 factors recomputed with python3 and equal to the digits shown; four rounded values of Smeeta were one too high.

### 2.10 What the calculator needs to offer claws as a weapon

1. **Equipment.** Weapon class `beast` with 17 weapons chosen through the companion; 8 general slots and a posture slot, no exilus, arcane or riven; capacity 60 plus posture. Venari is a second companion item next to the normal one, for Khora only.
2. **Mod data.** The 32 mods with hand-written effects: 20 of them have no `UpgradeTypes` in the module, among them the four conversion claws, the Conditioning mods, Cull the Weak and all postures.
3. **Inputs.** The primary weapon the player carries, with its build (Hunter Synergy, Mecha Overdrive); combo multiplier of the last heavy attack and uptime (Tandem Bond); casts of Fear Sense; number of cysts (8 as the peak, about 3.7 as the average of a cycle: R3-BC-12); Hunter pieces; clones 0 to 3; posture; the attack rate, editable, with the note that 1 per second is not measured.
4. **Rules.** Two conversion steps, two absolute link stats, tier-0 factor, forced procs per hit, overguard factor, `companion_loop`.
5. **Output.** Damage per hit first, DPS second, because only the first is sourced.

- Verification: corrected (2026-12-29): follows from 2.1 to 2.9 as corrected; average number of cysts added. Mecha Overdrive on the Helminth can be refused by the tag of the companion record instead of by hand (R3-BC-19).

## 3. Findings

Twenty-one findings: one critical, fourteen major, six minor. None is in the register unless the text says so.

### R3-BC-01 Beast claws are excluded, and the exclusion no longer has a basis
- Severity: critical (17 weapons and 32 mods without any answer)
- Spec location: 00 §1.2, §1.3; 01 §4.4, EC-01-40, EC-01-56; 04 §5.11; 05 §11, EC-05-25; 09 E-9.1, E-9.2, E-9.4, E-9.8; pipeline.md L209; register AC-116
- Evidence: 09 E-9.1 "beast ... out of scope"; 00 §1.3 excludes "companion ... AI damage". `W:Claws_(Beast)`: every beast "possesses a unique weapon", with 8 slots and its own mods since Update 37. decisions.md §3 (2026-12-29): "Nothing that changes weapon damage is out of scope".
- Proposed correction: put class `beast` in scope as a theoretical upper bound like the robotic weapons, with 2.1, 2.2, 2.3 and 2.10. E-9.8 must let a posture fit `cls = beast` and only there.
- Confidence: high
- Verification: confirmed (2026-12-29): every cited place opened (00 L126, 01 L244-249, EC-01-40, EC-01-56, 04 L1639 and L1652, 05 L1075, E-9.1, L509 "a beast posture, never fits", pipeline.md L209, AC-116), and the decision of 2026-12-29 read. All of them still exclude claws.

### R3-BC-02 A formula for claws: one base bucket, and Tandem Bond and Fear Sense as own factors
- Severity: major
- Spec location: 04 §3.2, §3.4 (rule M4), §5.11; 01 Table 4.8-A
- Evidence: 2.3 and 2.4. 04 §3.4 gives `standard` to every melee attack that is not named, so Arcane Rapport, Astral Bond, Strain Fever and the Hunter set add to Maul. `W:Fear_Sense` alone speaks of two buckets.
- Effect: with Maul and a Conditioning mod Arcane Rapport is ×1.37 in one bucket and ×4.00 as a second one.
- Proposed correction: adopt the block of 2.3. Mark the bucket of Arcane Rapport and Astral Bond on claws as inferred.
- Confidence: high for Strain Fever and the Hunter set; medium for the others (test R3-BC-T4)
- Verification: confirmed (2026-12-29), with one addition: M4 and the five pages read, ×1.37 and ×4.00 recomputed. The literal reading of `W:Fear_Sense` (2.3) is the alternative; it changes a number only when Arcane Rapport or another "base damage" bonus runs together with Fear Sense (25.8 against 21.9).

### R3-BC-03 Fear Sense multiplies the claws of every Kavat and Vulpaphyla by 3, 5 or 7
- Severity: major
- Spec location: 04 §3.2, §5.11 (no row)
- Evidence: `W:Fear_Sense` §Notes: "'additive' with other sources of 'base damage', but is 'multiplicative' to both 'melee damage' bonuses (such as Maul) and 'faction damage' bonuses"; "3x with 1 cast, 5x with 2 casts, 7x on 3 casts". Module: "For 25s, its attacks deal +200% damage". The name occurs in none of 00 to 10 and not in the register.
- Effect: ×3 to ×7. Put into Maul's bucket by the default rule of 04 §3.2, one cast would give only ×1.25 (with A = 7.15).
- Proposed correction: G factor 1 + 2.00·k, k ∈ 0 to 3, class (c), default 1 in the maximum mode with the alternative 3 offered; gate `KAVAT_WEAPON`. The bonus belongs to the marked target.
- Confidence: high for the factor of one cast; medium for the stacking (one editor, no numbers)
- Verification: corrected (2026-12-29): page, history (stacking 2025-10-02, buckets 2025-10-06; no edit comment names a test) and module read; the name is in no document of `docs/mechanics/`; ×1.25 recomputed (1.245). The draft had cut the first half of the sentence; it is restored, and its consequence is in 2.3. The page writes "7x on 3 casts, etc.", so 3 is the most that 25 s and a 10 s cooldown allow, not a stated cap.

### R3-BC-04 Cull the Weak: Condition Overload for claws, plus a bonus on non-critical hits
- Severity: major
- Spec location: 04 §2.1, §2.13; document 10 §3.4 (R4a); 02 E-2.19; register AC-116 ("beast-claw mods are out of scope")
- Evidence: module: "+60% Melee Damage per Status Type affecting the target / Non-Critical hits deal +240% damage". The page links the first part to the Condition Overload mechanic. No page or sheet says how either part stacks. The nearest relative of the second part, Devouring Attrition ("on non-critical hits"), is "multiplicative to base damage bonuses" (`W:Phenmor`, 04 §3.2).
- Effect of the open choice: on Sunika Claws without Bite (7.5 % crit) the second part is ×2.87 as an own factor and ×1.23 inside A. With Bite on Huras it is ×1.03 against ×1.004, and at 100 % crit chance it is nothing.
- Proposed correction: first part `adding`, 0.60·n, level `rule` by R4a. Second part: g(0) = 3.40, g(k ≥ 1) = 1 in E-2.19, level `inferred`, alternative "in A". Replace AC-116.
- Confidence: medium for the first part, low for the second (tests R3-BC-T2, R3-BC-T3)
- Verification: confirmed (2026-12-29): card, page, Update 37 L2251 and `W:Phenmor` L131 read; ×2.87, ×1.23, ×1.03 and ×1.004 recomputed (the ×1.23 and the values for Huras hold with Maul and a Conditioning mod; with Maul alone the ×1.23 is ×1.43). Neither part has a test, so both buckets stay inferred.

### R3-BC-05 Hunter Synergy and Mecha Overdrive read the player's primary weapon
- Severity: major
- Spec location: 04 §5.11 ("companion AI damage: out of scope"), §9; 09 (no second weapon in the scenario)
- Evidence: `W:Hunter_Synergy`: the *total* crit chance of the primary, "including temporary buffs"; "This bonus stacks after other mods"; Incarnon form does not raise it on the claws (but does for Tenacious Bond); bows use the Quick Shot value (since 2026-12-24). `W:Mecha_Overdrive`: total modded status chance "before Multishot", and here the Incarnon form **does** count. Its absolute place follows from `W:Seismic_Bond`: a shockwave with "0% Status Chance" gains status through it.
- Effect: Huras with a primary of 100 % CC: ×1.31. On a 5 % status beast (Huras, Sahasa) a primary with 100 % status gives +60 points, against +16.5 from a conversion claw.
- Proposed correction: `cc_abs += 0.30·CC_primary` and `sc_abs += 0.60·SC_primary`, evaluated on the player's primary build with its scenario state (per-pellet status chance, no multishot), with the two different Incarnon rules.
- Confidence: high for crit; medium for the absolute place of status
- Verification: confirmed (2026-12-29): both pages, `W:Seismic_Bond` L35-38 (there "been doing some testing", 2026-01-08) and 04 §5.11 read, ×1.31 and 16.5 points recomputed. Added: Update 45 (L3900) "Fixed most Primary projectile weapons (notably Acceltra, Simulor, Tenet Envoy, etc.) not triggering Hunter Synergy's Critical Chance bonus for Companion Beast Claws", so there is no exception for projectile weapons any more.

### R3-BC-06 The conversion claws: basic elements become one, combined elements stay
- Severity: major
- Spec location: 01 §4.4 (physical conversion hook, D-009), §4.10 (element combination: no conversion)
- Evidence: `W:Burning_Claws` §Notes: "Only converts *primary* elemental damage; secondary elemental damage like Radiation from Radon Claws and Magnetic from Magnetic Claws will not be converted"; "Does not convert or mix elemental damage from Momentous Bond" (edit comment: "Did some testing"). Update 37: Frost Jaw and Venom Teeth with a conversion mod give no Viral: "all elemental damage be converted to Heat damage instead". Conditioning: Hotfix 37.0.9 "only convert base physical damage"; the innate Viral, Gas or Corrosive of a Predasite stays.
- Effect: total damage does not change, only the types: Frost Jaw 0.60, Venom Teeth 0.60 and Burning Claws 3.30 are 4.50 Heat, not 1.20 Viral and 3.30 Heat. The status weights and the DoTs follow.
- Proposed correction: (1) before the physical mods: all of IMP + PUN + SLA into the target type, adding (this also settles the case D-009 left open). (2) in the combination step: Σ of the basic elements of mods, and innate basic elements, into the target element; no combination. Combined-element mods and Momentous Bond are left alone. Inference: innate Toxin (Panzer) and Electricity (Crescent) are converted too, since the card says "all elemental damage from these claws".
- Confidence: high for mods; medium for innate basic elements; Theorem Infection and the Helminth trait: unknown
- Verification: corrected (2026-12-29): the four pages, Update 37 L2226, Hotfix 37.0.9 and 01 §4.4 read. "Tested" holds for Momentous Bond only (edit comment of 2024-11-20); the sentence on primary and secondary elements came on 2025-01-02 without a comment and is *stated*. That an innate Viral, Gas, Corrosive or Magnetic base stays under a conversion claw is an inference from that sentence; Hotfix 37.0.9 shows it only for the Conditioning mods. Test R3-BC-T6 covers it.

### R3-BC-07 Forced procs on every hit
- Severity: major
- Spec location: 02 E-2.16; 03; T-43
- Evidence: Bell Ringer "+4 Impact Status Effects", Magnetic Strike "100% Chance to apply a Magnetic status effect when inflicting an Impact status effect" and its tip on Bell Ringer, Protector Posture "+4 Puncture Status Effects".
- Effect: at one hit per second the target permanently holds Impact, Magnetic and Puncture at or near their caps. That is n + 3 for Cull the Weak (+1.80) and for the player's own Condition Overload mods, up to +0.25 CC for all weapon hits, and Magnetic's bonus against shields and overguard.
- Proposed correction: φ_IMP += 4, φ_PUN += 4 per hit; φ_MAG += (number of Impact procs of the hit) with Magnetic Strike. One proc per Impact proc is an inference; the card says "a". Offer "companion keeps these statuses up" as a preset of T-43 for the player's weapons.
- Confidence: high for Bell Ringer and the posture; medium for the count of Magnetic procs
- Verification: confirmed (2026-12-29): cards, pages and Update 37 L2215, L2247, L2249 read. The patch text ("100% chance to inflict an additional Magnetic status on the target when applying Impact status") does not settle the count either.

### R3-BC-08 The attack rate of claws has no source
- Severity: major
- Spec location: 07 §8.1 (`companion_loop` of R3-RB-01)
- Evidence: 2.7.
- Effect: every DPS number of a beast is proportional to an unmeasured value.
- Proposed correction: `companion_loop`, one hit per 1 / FireRate at 100 %; the rate is a user input with default 1.0, level `guess`; show the damage per hit first. Attack speed: apply Caustic Bloodlust's +0.10 and the buffs that reach companions, flagged, because a page of the claws states it; the statement about hounds is not about beasts.
- Confidence: high that the value is unsourced; low for 1.0 and for attack speed (test R3-BC-T1)
- Verification: confirmed (2026-12-29): no rate found in the module history, the Public Export, the sheets or twelve further searches; see 2.7.

### R3-BC-09 Venari Claws: 20 % on the wiki, 30 % by a hotfix
- Severity: major for Khora (1.5 times the procs)
- Spec location: data (`M:Weapons/data/companion`, both Venari records)
- Evidence: Hotfix 37.0.4 in `W:Khora/Patch_History` L163 and `W:Update_37:_Koumei_&_the_Five_Fates` L844: "Fixed Khora's Venari Claws (base and Prime) having 20% Status Chance instead of the intended 30%." The module has had 0.2 since the records were added on 2025-03-10, five months after the hotfix (2024-10-10). The same first version had 5 % for Medjay Claws, which Hotfix 37.0.7 had also already raised to 20 %; that was corrected only on 2026-12-23. So at least one value of the module was a launch value that a hotfix had already replaced. `W:Claws_(Beast)`, `M:Companions/data` and `W:Tenacious_Bond` repeat the module's figures.
- Proposed correction (changed by verifier): keep 0.20 as the default, flagged, with 0.30 as the offered alternative, and settle it with R3-BC-T5 (one look at the arsenal) before data is written. The rules leave no other default: decisions.md 2.1 (c) "a current page beats an old patch note", and 2.4 "Never override a wiki entry because its evidence looks weak. Only a tested result does that."
- Confidence: high that the sources conflict; the evidence favours 30 %, but nothing tested says so
- Verification: corrected (2026-12-29): both patch texts, the page, both modules and all 77 revisions of the weapon module read; later updates (38 to 45) do not mention the value. The evidence of the draft holds; its default broke the owner's source rule and is reversed (see "Refuted during verification").

### R3-BC-10 Vizier Claws: 3x or 2x critical damage
- Severity: minor
- Spec location: data
- Evidence: Update 37: "Vizier Predasite: Damage 300, Status 30%, Critical 5%/2x". Module, `M:Companions/data` and `W:Claws_(Beast)`: 3x. No later patch note changes it.
- Effect: ×1.44 with Bite and Hunter Synergy at +30 points (65,042 against 45,298 per hit, with Maul, a Conditioning mod and +3.90 of elements).
- Proposed correction: keep 3x (the maintained page, R-F (c)), flagged, alternative 2x.
- Confidence: medium
- Verification: corrected (2026-12-29): patch text (L156 and L2067), module history (3 from the first record on) and page read; both hit values recomputed, and the mods behind them completed (the draft named only part of them). Here R-F (c) gives 3x, as proposed.

### R3-BC-11 The Toxin of the Helminth Claws is a trait, not a base type
- Severity: minor (one weapon, up to 19 %)
- Spec location: 01 §4.10; the pipeline (the module lists Toxin 50 as base damage)
- Evidence: `W:Helminth_Charger` §Notes (since 2026-12-26): "the unique trait 'Toxin Injection', which grants it 25% Toxin damage that is independent of other damage types and does not combine with modded elements". Update 37: "200 Slash damage plus an additional non-combining 50 Toxin damage". The Artax has the same kind of trait (R3-RB-06), and its page says that it adds to other elemental bonuses.
- Effect: with +3.90 of elements 200 · (1 + 0.25 + 3.90) = 1,030 as a trait, 250 · 4.90 = 1,225 as base damage: 19 % more.
- Proposed correction: base Slash 200, E[Toxin] += 0.25, non-combining, always on. Either way it must not combine with modded elements.
- Confidence: high that it does not combine; medium that the elemental mods scale with 200
- Verification: confirmed (2026-12-29): page (sentence of 2026-12-26, no test named), Update 37 L2076 and RCW R3-RB-06 read; 1,030, 1,225 and 19 % recomputed (18 % for the arsenal reading of R3-BC-T5). `W:Claws_(Beast)` and the module list the 50 Toxin in the total, which fits both readings.

### R3-BC-12 Strain Fever: +0.40 per cyst, so +3.20 at 8 cysts
- Severity: major for the Helminth Charger
- Spec location: 04 §9 (the Strain row has the cysts and Strain Infection, not Strain Fever)
- Evidence: module "+40% Damage per Cyst"; Update 37: "Now properly gives +40% damage per each cyst". `W:Strain_Set`: 2, 4, 6, 8 cysts for 1 to 4 pieces. The notes of `W:Strain_Fever` still say "+240%" and "570%" with Maul; the sentence is from 2018-12-28, when the card said 30 % (Update 37: "Also fixed the Mod description listing the buff as +30%, when it actually was +40%"). By R-F (c) the newer statement wins.
- Effect: 1 + 3.30 + 3.20 = 7.50 against 6.70, ×1.12.
- The peak is not the average (added by verifier): the set "Grows up to 8 Cysts over 24s that erupt every 25s" (PE `ExportModSet`; 2, 4, 6 cysts over 6, 12, 18 s). If all cysts erupt together, a cycle of 25 s holds on average 1.64, 2.80, 3.48 or 3.68 cysts with 1 to 4 pieces: +1.47 instead of +3.20, a factor 5.77 against 7.50 with Maul (×0.77). If each cyst has its own 25 s, the count stays near the maximum. No source says which. The same holds for Strain Infection on the player's melee weapon (04 §9, up to +1.60).
- Proposed correction: A += 0.40·cysts, cysts = 2·N_Strain at the peak (maximum mode), with the average above as the sustained alternative, flagged. Strain Infection is a melee mod and counts only while the melee weapon is active (09 E-9.40), so 6 cysts otherwise.
- Confidence: high
- Verification: corrected (2026-12-29): card, Update 37, set page, PE set text and page history read; 7.50, 6.70 and ×1.12 recomputed. The +0.40 per cyst stands (confidence high); the date of the old sentence was wrong, and the growth of the cysts was missing (confidence low for the average, test R3-BC-T10).

### R3-BC-13 Tandem Bond is the largest lasting bonus that every beast can have, and only half in the spec
- Severity: major
- Spec location: 07 §6.3 (combo only); 04 §5.11 (no row)
- Evidence: module: "Heavy Attacks increase Companion melee damage by 30% multiplied by your combo multiplier for 30s"; page: multiplicative to Maul and Precision Conditioning, "can be refreshed", the heavy attack must hit, bug with heavy slams and glaive recall.
- Effect: ×4.60 at a 12x combo, ×1.60 at 2x.
- Proposed correction: G factor 1 + 0.30·M_h, M_h = combo multiplier of the last heavy attack (input, default 12 in the maximum mode), uptime input; gate `cls = beast`; not on clones.
- Confidence: high
- Verification: corrected (2026-12-29): card, page and history read (bucket sentence of 2026-06-12, "clarify/add dmg bonus notes", no test named), 07 §6.3 and 04 §5.11 searched, ×4.60 and ×1.60 recomputed. The title said "largest single bonus"; Fear Sense with three casts gives ×7 on Kavats and Vulpaphylas. Added: heavy attacks of Excalibur Umbra's Sentience do not trigger it (`W:Excalibur/Umbra` L143). Whether it multiplies or adds with Fear Sense is not said; the product is an inference.

### R3-BC-14 Overguard: two companion multipliers are declared out of scope
- Severity: major against Eximus
- Spec location: 05 §11, EC-05-25
- Evidence: `W:Overguard` L20-21 lists both; `W:Unleashed` (since 2026-10-25): "stacks multiplicatively with Maul and Assassin Posture". Update 37: "Increases damage to Overguard done by your pet by 300%".
- Effect: ×4 with Assassin Posture, ×16 with both on Sunika. For Unleashed, Update 37 says "doing 300% damage" and the card "+300% Damage": ×3 or ×4.
- Proposed correction: M_OG gets the factors 1 + 3.00 (Assassin Posture, all beasts, clones too) and 1 + 3.00 (Unleashed, Sunika).
- Confidence: high for the posture; medium for Unleashed (×4 by the card)
- Verification: confirmed (2026-12-29): `W:Overguard` L20-21, both cards, `W:Unleashed` L30, Update 37 L2201 and L2221 and 05 L1075 read. Hotfix 37.0.1 repeats "It also deals 300% damage against Overguard"; the card, the current page and `W:Overguard` ("increases ... by 300%") are the maintained texts, so ×4 stays the default and ×3 the alternative.

### R3-BC-15 Set counting with a beast
- Severity: minor
- Spec location: 04 §5.11, §9; 09 E-9.40, E-9.41
- Evidence: `W:Hunter_Set`: 1 Warframe, 2 primary and 3 beast mods. Hunter Recovery and Hunter Command sit on the beast, Hunter Synergy on the claws. `W:Khora/Abilities/Passive`: Venari can carry the mods, "but they do *not* activate the set bonus"; `W:Venari`: they "do not count".
- Effect: 6 pieces give +1.50 in A. Pieces of a holstered weapon do not count since Update 38.5, so the two primary pieces need the primary in hand.
- Proposed correction: pieces = warframe + active weapon + beast + claws, without duplicates; Venari contributes 0 and receives 0. Remove "out of scope" from the Hunter row; condition: a Slash status on the target.
- Confidence: high
- Verification: confirmed (2026-12-29): the set page, both Khora pages, the module types (Hunter Synergy Claws, Recovery and Command Beast) and 09 E-9.40 read.

### R3-BC-16 Which buffs reach a beast
- Severity: major
- Spec location: 04 §5.6 to §5.11 (field `reaches_companion` of R3-RB-03)
- Evidence: 2.5. New against RCW: Cat's Eye reaches the Adarza itself; Arcane Avenger does not reach companions; Ensnare gives ×1.5 to Venari.
- Effect: Cat's Eye on Adarza Claws with Bite: CC 1.29 to 1.89, ×1.42.
- Proposed correction: fill the field from RCW 2.6 and 2.5; Cat's Eye `yes` for the Adarza, `unknown` for other companions.
- Confidence: high for the rows with a quote
- Verification: confirmed (2026-12-29): quotes opened, ×1.42 recomputed. Ensnare's ×1.5 is tested on Snare, not on a claw hit (2.4).

### R3-BC-17 Tenacious Bond counts twice for Khora, and the claws decide whether it is on
- Severity: major (it changes the **player's** weapons)
- Spec location: 04 §5.11 (L1636); 02 §4.2 (ΣCD_abs)
- Evidence: `W:Tenacious_Bond` §Tips (since 2026-12-23): Khora "can equip the mod on both her regular companion and Venari to double the bonus"; edit comment: "you can check ingame, khora's tenacious buff goes to 240% but brysko's stays at 120%". The buff is on at CC ≥ 0.50, not above it.
- Effect: a player weapon with 4.4x: 5.6x with one, 6.8x with two.
- Proposed correction: ΣCD_abs += 1.2 per qualifying companion, at most 2, the second only for Khora with Venari. If the companion build is known, evaluate the condition: with a rank 10 Bite alone it holds for all Kavats and Vulpaphylas, Huras (86 %) and Chesa (64.5 %). The others need Hunter Synergy and a primary with at least 23.3 % (Sahasa, Medjay), 59.2 % (Raksa, Sunika, Helminth, Pharaoh) or 95 % (Vizier) crit chance.
- Confidence: high
- Verification: confirmed (2026-12-29): page, edit comment of 2026-12-23 (a reading of the game's own display, so tested for the doubling) and 04 L1636 read; 5.6x, 6.8x and the needed crit chances (23.3, 59.2, 95 %) recomputed.

### R3-BC-18 Clones and shadow Kavats are extra attackers
- Severity: minor
- Spec location: 04 §5.11; 08 (outputs)
- Evidence: 2.4 and 2.6. The input "clones" of R3-RB-12 fits: claw mods and posture apply, Tandem Bond does not. Whether Fear Sense raises the clones is not said.
- Effect: up to 4 attackers. Territorial Aggression: +0.3 hits per second for 15 s.
- Proposed correction: clones as in R3-RB-12, without Tandem, Momentous and Astral Bond and Arcane Rapport; shadow Kavat as an optional extra hit rate of 0.30 per second with uptime input.
- Confidence: high for clones; medium for the shadow Kavat
- Verification: confirmed (2026-12-29): `W:Duplex_Bond` L29-48 (its list of mods is marked "Tested examples"), Update 37 L2195 and the pages of Momentous and Tandem Bond read.

### R3-BC-19 Legality and data details
- Severity: minor
- Spec location: 09 E-9.4, E-9.5, E-9.8; pipeline
- Evidence and proposed correction:
  1. Groups by weapon tag: `KUBROW_WEAPON` (Kubrows, Predasites, Helminth), `KAVAT_WEAPON` (Kavats, Vulpaphylas, Venari), `HELMINTH_WEAPON`. Mecha Overdrive excludes Helminth with the tag `HELMINTH_MOD`, which no weapon carries: E-9.5 alone would allow it. The tag stands on the companion: `M:Companions/data` gives the Helminth Charger `HELMINTH_MOD` and both Venari `VENARI_MOD` (added by verifier). So check the tags of the companion record as well; no hand mapping is needed.
  2. Strain Fever has the module type "Helminth Charger", but PE says "Helminth Claws", and Update 37 moved it to the claws.
  3. `Type = "Claws"` also holds the stances Four Riders, Malicious Raptor, Vermillion Storm and the Conclave stance Scarlet Hurricane; the tag `CLAWS_STANCE_STANCE` separates them (09 has the rule for the player's side).
  4. Exclusive groups: the 3 Conditioning mods; the 4 conversion claws. Maul fits next to a Conditioning mod.
  5. Not on Venari: Duplex Bond (no tag in the module) and the Retriever mods; other Kavats' own precepts.
  6. The record of Crescent Claws has `Users = "Cresent Vulpaphyla"` (typing error); `Link` is right.
- Confidence: high
- Verification: corrected (2026-12-29): tags of all weapon modules and of the companion module, types, PE `compatName` and exclusive lists compared by script. In point 1 the draft had missed the tag on the companion record, point 3 lacked a fourth stance; the other points hold.

### R3-BC-20 Tau on claws: the Conditioning mods count as physical mods
- Severity: minor
- Spec location: AC-02 (E-1.16)
- Evidence: Update 45: "you will need to pair Sensate Claws with one of the following Mods: Brute Conditioning, Disabling Conditioning, or Precision Conditioning in order to create the new combined damage type"; the three pages: "Counts as an Impact [Puncture, Slash] mod". `W:Persistent_Posture` (since 2026-12-20) says that its +40 % Impact makes Bind too.
- Effect: Bind, Marrow or Rend instead of plain Tau. Rule AC-02 looks for a mod with a physical bonus; a Conditioning mod has none, so the rule would miss it.
- Proposed correction: in E-1.16 a Conditioning mod is an active physical mod of its target type. For the posture, the posture slot counts; where it stands in the order next to a Conditioning mod is open.
- Confidence: high for the Conditioning mods; medium for the posture
- Verification: corrected (2026-12-29): Update 45 L3189, the three pages, the posture page with its history and AC-02 read; only the date was wrong. Update 45 names the three Conditioning mods as the only partners, the posture page is newer and says otherwise, so it wins by R-F (c).

### R3-BC-21 Hits of a beast with Tandem Bond do refresh the player's combo timer
- Severity: major for a player melee build that uses Tandem Bond (the combo multiplier can be held without own hits)
- Spec location: 07 §6.3 (external gain sources: "they add points but do not refresh the timer", Decision, UNVERIFIED)
- Evidence: `W:Tandem_Bond` §Notes: "Companion melee attacks reset the combo timer" (since 2026-06-08, in an edit that says it rechecked the mod's bugs). The spec's decision rests on `W:Weeping_Wounds` L48 (since 2026-05-14): "Combo timer for weeping wounds/bloodrush isn't updated when your companion has tandem bond equipped and hits an enemy". The sentence on the mod's own page is newer and more specific, so it wins by R-F (b) and (c). The older line speaks of the two mods, so both could be true.
- Proposed correction: Tandem Bond hits refresh the timer; flagged, with the old reading as the alternative for Blood Rush and Weeping Wounds.
- Confidence: medium (test R3-BC-T9)
- Verification: confirmed (2026-12-29): both pages and their histories read, 07 L509 opened. The edit of 2026-06-08 names the bugs that it rechecked, not the timer, so the sentence is *stated*, not tested. The page says "reset"; read as "refresh", as `W:Weeping_Wounds` uses the word.

## 4. In-game tests

Numbers are provisional. Common setup: Simulacrum, enemy AI paused, damage numbers of allies on, a target without armor and with neutral types, no auras. "Impact" is the factor between the possible answers.

### R3-BC-T1 How often do claws hit, and does attack speed matter?
- Settles: R3-BC-08
- Impact: the base rate itself; 1.10 for Caustic Bloodlust
- Setup: Persistent Posture. Smeeta (Kavat), Huras (Kubrow), Vizier (Predasite), Sly (Vulpaphyla), no precepts: count hits in 60 s; note hits of different size. Then Caustic Bloodlust, then Valkyr's Warcry.
- Expected: 60 if the module's rate is real; 66 with Caustic Bloodlust if attack speed works; one damage value if there is no hidden multiplier (Smeeta 80, 160 on a crit).
- Result:

### R3-BC-T2 Where does the per-status bonus of Cull the Weak go?
- Settles: R3-BC-04, first part
- Impact: 1.40 at one status
- Setup: Smeeta, Maul and Cull the Weak; 1 status from the player's weapon; read a **critical** body hit (Slash).
- Expected: 80 · (1 + 3.30 + 0.60) · 2 = 784 adding; 80 · 4.30 · 1.60 · 2 = 1,101 multiplying.
- Result:

### R3-BC-T3 Where does the +240 % on non-critical hits go?
- Settles: R3-BC-04, second part
- Impact: 2.18
- Setup: as T2 without a status; read a **non-critical** hit.
- Expected: 80 · 4.30 · 3.40 = 1,169.6 as an own factor; 80 · (1 + 3.30 + 2.40) = 536 inside A.
- Result:

### R3-BC-T4 One or two damage buckets, and what is Fear Sense?
- Settles: R3-BC-02, R3-BC-03
- Impact: 2.36 for Arcane Rapport, 2.05 for one cast of Fear Sense
- Setup: Smeeta with Maul only. (a) Arcane Rapport at max rank active. (b) One, two and three casts of Fear Sense. (c) both. Non-critical hits.
- Expected: (a) 584 with one bucket, 1,376 with two. (b) 1,032, 1,720, 2,408 as own factor; 504 for one cast inside Maul's bucket. (c) 1,752 if they multiply; 2,064 with two buckets, Fear Sense and Arcane Rapport adding in the first (added by verifier).
- Result:

### R3-BC-T5 Arsenal values
- Settles: R3-BC-09, R3-BC-10, R3-BC-11
- Impact: 1.5 (Venari's procs), 1.44 (Vizier), 1.18 (Helminth)
- Setup: read the arsenal without mods: status chance of Venari Claws and Venari Prime Claws; critical multiplier of Vizier Claws; damage of Helminth Claws with Burning Claws only.
- Expected: 30 % or 20 %; 3x or 2x; a total of 910 as a trait (200 · 4.55) or 1,075 as base damage.
- Result:

### R3-BC-T6 What do the conversion claws do with an innate element?
- Settles: R3-BC-06
- Impact: none on the total, all on the types
- Setup: arsenal: Panzer Claws and Crescent Claws with Burning Claws; Helminth Claws with Burning Claws; Medjay Claws with Burning Claws.
- Expected: Panzer and Crescent show only a physical type and Heat; Medjay keeps Viral.
- Result:

### R3-BC-T7 How many Magnetic procs come with Bell Ringer?
- Settles: R3-BC-07
- Impact: 4 procs or 1 per hit
- Setup: Sahasa with Bell Ringer and Magnetic Strike; read the stack counts after one hit.
- Expected: 4 Impact and 4 Magnetic, or 4 and 1 (one more of each if the hit also rolls Impact).
- Result:

### R3-BC-T8 Does Steel Charge reach claws?
- Settles: row "class auras" of 2.5; with R3-T5 of RCW
- Impact: 1.6 without damage mods
- Setup: Smeeta without mods, Steel Charge on the warframe.
- Expected: 80 without effect, 128 with it.
- Result:

### R3-BC-T9 Do hits of the beast keep the combo timer up?
- Settles: R3-BC-21
- Impact: whether the combo multiplier survives without own hits
- Setup: any beast with Tandem Bond, melee weapon with Blood Rush and a base combo duration of 5 s. Build 2x, then stop attacking for 20 s while the beast hits. Then strike once and read the crit colour.
- Expected: the counter rises by 6 per hit and does not drop; if the older line is right for Blood Rush, its bonus is gone although the counter stands.
- Result:

### R3-BC-T10 How many cysts does a Helminth Charger hold over time? (added by verifier)
- Settles: R3-BC-12 (average), also Strain Infection in 04 §9
- Impact: 0.77 on the claws with Maul
- Setup: Helminth Charger with all four Strain mods; watch the buff of Strain Fever in the HUD for 75 s.
- Expected: it climbs to 8 and falls to 0 every 25 s (average about 3.7), or stays near 8 after 24 s.
- Result:

- Verification of the tests: corrected (2026-12-29): every expected value of T1 to T9 recomputed; one impact (T5) changed, one answer (T4 c) and T10 added.

## 5. Open points

1. The real hit rate of every beast, hidden multipliers of single swings, and whether attack speed works (R3-BC-T1). The same gap as for the hounds in RCW.
2. Both buckets of Cull the Weak (R3-BC-T2, T3): no test on the wiki or in a sheet.
3. Whether claws have one or two damage buckets (R3-BC-T4); `W:Fear_Sense` and `W:Hunter_Set` disagree in wording.
4. Whether the cooldown of Fear Sense runs from the cast; if from the end of the effect, no two casts of one Kavat overlap, against the page.
5. Venari's status chance and Vizier's crit multiplier (R3-BC-T5).
6. Whether Theorem Infection's element and the Toxin trait of the Helminth Charger are converted by the conversion claws.
7. Whether hits with Tandem Bond refresh the timer of Blood Rush and Weeping Wounds (R3-BC-T9). Whether Persistent Posture's +40 % Impact counts on a Slash beast after Brute Conditioning.
8. Full Moon at 75 % or 50 %, and Theorem Infection on clones: as in RCW section 6.
9. Headshot multiplier and stealth bonus of companions: no source.
10. How precepts share time with normal attacks: the pages give cooldowns, not animation times, so table 2.6 cannot be turned into DPS. Whether Sharpened Claws' "Each swipe" is one or several hits is not said either.
11. `W:Sharpened_Claws` strips "additively with Corrosive Projection": OQ-508, unchanged.
12. Whether the cysts of the Strain set erupt together or one by one (R3-BC-T10; added by verifier).

- Verification: confirmed (2026-12-29): points 1 to 11 are open in the sources I read; 12 added.

## Refuted during verification

1. "Venari Claws: 30 % status chance, not 20 %" as the default (R3-BC-09). The conflict is real, but the owner's rules give the maintained wiki value until a test says otherwise. Default 0.20, alternative 0.30, both shown.
2. "The sentence is from 2019, when a cyst gave 30 %" (R3-BC-12). It is from 2018-12-28; the card said 30 %.
3. "Tandem Bond is the largest single bonus for claws" (R3-BC-13). Three casts of Fear Sense give ×7 against ×4.60.
4. "Apart from three player stances" (2.2, R3-BC-19). There are four.
5. That 8 cysts describe a sustained state (2.2, R3-BC-12 as written). They are the peak of a 25 s cycle; the average is open.

## Verification

One verifier pass, 2026-12-29.

**Rebuilt by script.** Table 2.1: 17 rows against the live module, the page's table and `M:Companions/data`, 0 rows differ. Table 2.2: 32 mods, module against Public Export, 0 differ; membership (33 mods of type Claws, less 4 stances, plus 3) right. Module history: 77 revisions. Dates of about 40 sentences in 23 page
histories: 3 wrong (Strain Fever, Persistent Posture, the module's records). Calculations: all values of 2.7, 2.9, the findings and the tests; 4 rounded values, 1 impact figure and 1 incomplete set of conditions corrected.

**Read by hand.** The pages of the 32 mods, the sources of 2.4, the precepts of 2.6, the set pages, Khora's pages, the beast lines of Update 37 to 37.0.9 and Update 45, the cited lines of 00 to 10, the register, pipeline.md, decisions.md and `round3-companion-weapons.md`.

**Verdicts.** Findings: 12 confirmed (01, 02, 04, 05, 07, 08, 11, 14, 15, 16, 17, 18), 21 confirmed as *stated* only, 8 corrected (03, 06, 09, 10, 12, 13, 19, 20). Sections 2.1 to 2.10: 3 confirmed (2.1, 2.7 with one date, 2.8), 7 corrected. Severities unchanged.

**Not checked.** Anything in the game; videos; the researcher's count of 247 lines; the parts of Update 38 to 44 that are not cached as full text (their lines appear in the patch histories of the pages that I read); the overview pages of the 15 beasts beyond the lines that name damage.
