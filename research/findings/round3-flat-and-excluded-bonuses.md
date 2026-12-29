Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: flat damage, decrees, copies of the player's weapon, and damage to several enemies

Finding ids: `R3-FL-nn`. Tests: `R3-FL-Tn`. `W:Page` is a page of wiki.warframe.com (cached in `research/external/cache/wiki/`, "/" as "__"), `M:` a field of the
cached data modules, `calc` a python3 calculation made for this file.

Contents: 1 Scope and method · 2 Flat damage · 3 Decrees and blessings · 4 Added hits that the spec has no row for · 5 Copies of the player's weapon and abilities fed by it ·
6 Several enemies: rules · 7 Several enemies: tables by weapon · 8 What a multi-target mode needs · 9 Attacks the spec does not schedule · 10 Findings · 11 In-game tests · 12 Open points · 13 Refuted during verification · 14 Verification

---

## 1. Scope and method

**Question.** Which weapon-damage effects does the spec declare out of scope or say it cannot express, what does the wiki say about each, and can today's formulas hold them?

**How the list was made.** A grep over `docs/mechanics/` for "out of scope", "not modelled", "unmodelled", "cannot express", "not scheduled", "unsupported", "multi-target". Rows
that are about archmelee, Necramechs, amps, Conclave, Railjack or damage the player takes were set aside. Then a search for effects nobody had listed: a text search over about 2,200 cached
wiki pages for flat-damage wording, a script over the descriptions of all mods and arcanes in the modules, eleven searches with the wiki's own search, and `W:Weapons/Passives`,
`W:Unattributed_Damage`, `W:Hit_Mechanic`, `W:Extra_Hit`, `W:Decree`, `W:Omikuji`.

**Tables.** The tables of section 7 come from a script that loads the Lua modules (762 records; `M:Weapons/data/*`, cache of 2026-12-28) and, for punch-through and follow-through, compares them with the
wiki's own tables. Numbers marked `calc` were computed; the wiki's own examples were recomputed where it gives one.

**Edits of the day.** `W:Calculating_Bonuses`, `W:Melee`, `W:Area_of_Effect` and `W:Continuous_Weapon` were edited on 2026-12-29. I compared the new text with the cached copy: only `W:Area_of_Effect` (line of
sight, 6.2) and `W:Continuous_Weapon` (the first beam tick, for the ranged topic) change something of substance.

**Evidence.** The wiki shows how a value was obtained for Volt's passive (edit comments of 2025-11-08 to 2025-11-21, among them "Added results from more testing" and "Some inconsistencies found on further CO testing; retracting for now", then "More
corrections, more results"), for the four Butchers of `W:Punch_Through` (a linked test video) and for punch-through chains of the Kuva Nukor (a linked video). Everything else here is **stated**, not measured, unless marked "tested". "Inferred" is my conclusion from a statement. `UNVERIFIED` has no source.

**Not covered.** Archmelee, Necramech weapons and amps (other researchers). Ability damage as such. Companion attacks (other researcher). AI behaviour of specters. Enemy phases and breakable parts.
Mission modifiers of Archimedea and the Circuit. The melee "unique shockwaves" (register AC-99, AC-100). Per-weapon chain rules were read for every weapon whose page speaks of chains, not for weapons whose page is silent.
I did not start the game.

---

## 2. Flat damage

### 2.1 There are four places, not one

`W:Calculating_Bonuses` §Flat Value and Percentage Point Bonuses gives the order of three flats: Ballistic Battery "applied ''after'' base damage bonuses but ''before'' other bonuses/multipliers"; Volt's passive
"''after'' base damage and elemental bonuses but ''before'' critical damage multiplier and Sniper Rifle combo counter"; Energy Channel "''after'' the critical damage multiplier". With the base flats that makes four stages:

| Stage | Meaning | Symbol | Multiplied by | Not multiplied by |
|---|---|---|---|---|
| F0 `base` | part of the weapon's base damage | X (today's `incarnon_flat`) | everything | adding CO, falloff, H_j (01 §4.6) |
| F1 `after_damage_mods` | added to Y0 with the weapon's own composition | Z1 | elements and physical mods, faction, crit, body part | base-damage bucket A |
| F2 `after_elements` | one element beside the composition | Z2 (type ELE) | faction, crit, body part, multiplying CO, Longbow Sharpshot | A, elements, adding CO, Primed/Charged Chamber, Synth Charge, Spring-Loaded Broadhead |
| F3 `after_crit` | added after the crit factor, with the weapon's composition | Z3 | elements | A, crit; the rest is not stated |

- Verification: confirmed (2026-12-29): the three quotes of `W:Calculating_Bonuses` (§Exceptions) read word for word; F0 is E-1.3 of 01 §4.6. "With the weapon's composition" for F3 is an assumption: `W:Energy_Channel` only says that elemental mods amplify it.

### 2.2 Formula that holds all four (proposal)

```text
E-11'  Y1   = Y0 + Z1                                   Y0 = B'·max(0, 1 + A) with X inside B' (F0)
       none, multiplying:  Y = Y1·(1 + ρ_co·C)·G_F      (C = 0 for none)
       adding:             Y = Y1·G_F + κ·B_co·C        (Z1 is not in B_co)
E-12'  W_t(k) = [ q_t·Y·G  +  [t = ELE]·Z2·K2·G2 ]·(1 + F)·Part·c_k  +  q_t·Z3
       K2 = 1 + ρ_co·C on multiplying attacks, else 1
       G2 = Longbow Sharpshot · sniper combo · (other members of G and G_F: UNVERIFIED, see 2.4)
            without Primed/Charged Chamber, Synth Charge, Spring-Loaded Broadhead
E-13'  seed_p = seed of Y (with Z1) + the whole Z2 term  (every status proc of that hit)
       Z1, Z2, Z3 ≠ 0 on exactly one damage instance per discharge (one pellet, one beam tick, one melee hit)
```

Today's E-11 is this formula with Z1 = Z2 = Z3 = 0, so nothing that exists changes. Z1 is what BP-08 `after_damage_mods` (document 10) asks for. BP-08 has **no** value for F2 and F3.

**Worked example** (`calc`): base 100 Impact, Serration +1.65, +90 % Heat (quantized 29/32), faction ×1.3, one crit of ×2, body shot, one hit.

| Case | Damage of the hit | Factor |
|---|---|---|
| no flat | 1,313.4 | 1 |
| X = 36 (Secondary Dauntless at rank 5, if a true base flat) | 1,786.2 | 1.36 |
| Z1 = 5,000 (Ballistic Battery full) | 26,094.7 | 19.9 |
| Z2 = 1,000 (Volt's passive full) | 3,913.4 | 2.98 |
| Z3 = 200 (Energy Channel full) | 1,694.7 | 1.29 |

- Verification: confirmed (2026-12-29): all five cases recomputed (1,313.41; 1,786.23; 26,094.66; 3,913.41; 1,694.66). The formula is a proposal that fits every statement of the four pages; what no page says is listed at the end of 2.4.

### 2.3 Catalogue

| Source | Stage | Value | Which hit | What the page says | Today in the spec |
|---|---|---|---|---|---|
| **Ballistic Battery** (Mesa) | F1 | up to 5,000·Str at rank 3 (2,000 / 3,000 / 4,000); stores 70 %·Str of each instance, at most 140·Str per instance | next gun shot after release; "'''not''' split across multiple projectiles … only a single projectile"; not melee, not gunblades | example "300 × (1 + 1.65) + 5000"; "same damage composition as the equipped weapon"; "Modded Elemental Damage is multiplied against Ballistic Battery as if it were base damage"; faction, crit, headshots and status effects "will factor the increased damage"; recasting before the shot cancels the store (`W:Ballistic_Battery`; element line edited 2026-09-15) | excluded, 00 §1.3 |
| **Avenging Truth** (Silva & Aegis, Prime) | F1 | 50 % of the damage blocked (20 / 30 / 40 / 50); no cap stated | next heavy attack | "[(1590 × (1 + 120%)) + 3000] × (1 + 90%) × 4" = 49,384.8 (recomputed; 26,584.8 without it). 1,590 = 318 × 5, so the heavy multiplier does **not** touch the flat, the combo multiplier does | **missing** (no hit in any spec document) |
| **Plentiful Mayhem** (Miter) | F1 | +20 | every projectile made by multishot, both modes | "'''not''' affected by base damage mods. The bonus '''is''' affected by physical mods, elemental mods, critical hits, etc." (`W:Miter_Incarnon_Genesis`); the WFCD list and Rainy's list agree: "20% multishot dmg evo only adds 20 damage to all attacks" | BP-08, no formula |
| **Volt's passive** (Static Discharge) | F2, ELE | 10 per metre moved on the ground, at most 1,000; not Strength-scaled | next weapon hit or ability; "only a single hit will gain the damage bonus"; a non-projectile attack that hits nothing keeps it | tested, November 2025: works with crits, weak points, sniper combo, faction, Roar, multiplying CO, Longbow Sharpshot; not with base-damage mods, elemental mods, adding CO, Synth Charge, Charged and Primed Chamber, Spring-Loaded Broadhead; "does '''not''' combine"; procs "scaled off the combined total" (`W:Volt/Abilities/Passive`) | excluded, 00 §1.3 |
| … with Transistor Shield | F2 | shield absorbs 300 %·Str of enemy damage into the same pool, cap stays 1,000 | – | `W:Transistor_Shield` | missing |
| … on Mutalist Cernos | F2 | also in its toxin clouds, there without CO and without the arrow's headshot | – | `W:Volt/Abilities/Passive` §Unique Interactions | missing |
| **Storm Caller** (decree) | F2, ELE | 1 per bullet reloaded; magazine +100 / 200 / 300 % | every shot (not stated otherwise) | "does not combine with modded elements"; "added <u>after</u> base damage increases" (`W:Decree`) | excluded, 00 §1.3 |
| **Energy Channel** (melee mod) | F3 | 200 % of energy spent, at most 200 (rank 0 to 3: 50 / 100 / 150 / 200; full after 100 energy at any rank; Streamline lowers what counts) | next melee hit on an enemy, "'''only''' applied to a single target" and "one hit" | "added '''after '''the critical hit multiplier"; "damage done by Elemental Mods … is amplified by this Mod"; "'''not''' amplified by" Pressure Point | 04 §5.3: "out of scope" |
| **Fragile Vanity** (spiteful decree) | **F0** | 0.05 × (0.5 × armor); 1,000 armor → 25 | every shot of primary and secondary | "increase the base damage of your shots"; "Gain primary and secondary base damage equal to '''5%''' of your remaining armor" | listed with the post-A flats, 00 §1.3: **wrong stage** |
| **Secondary Dauntless** | F0 | +6·(r + 1), +36 at rank 5, costs 18 overguard per hit | – | "increase the weapon's base damage by 200% of the consumed Overguard" | register AC-30, IGT-47 |
| **Aegis Gale** (Hildryn, Balefire alternate fire) | F0 | base 500·Str + 0.15·Str·(max shields); 9 / 11 / 13 / 15 % | each of 4 shots | "added to the shot's base damage before weapon mods are applied, and thus can be increased by mods such as Hornet Strike"; snapshot at cast, no overshields; 5 % crit, ×1.5, 10 % status | **missing** |
| Phoenix Talons | – | "added as a flat bonus after physical mods" | – | already 01 E-1.7 | covered |

- (added by verifier) **Ballistic Bullseye** (Mesa augment) gives its +50 %·Str absolute crit chance to **all** projectiles of the boosted shot, and "applies to melees, with some exceptions" (`W:Ballistic_Bullseye`). 04 §5.6 has the row, without the melee part.
- (added by verifier) **Torid's Plentiful Mayhem is not a flat.** Same perk name as Miter's, but "+60%", "multiplicative to base damage bonuses like Serration", and in the Incarnon form "all multishot bonuses are increased by 60%" (`W:Torid_Incarnon_Genesis`). Only Miter's is F1.
- Verification: corrected (2026-12-29): each row read on its page. Avenging Truth recomputed: 49,384.8 against 26,584.8 (×1.858), and `M:HeavyAttack` of Silva & Aegis Prime is 1,590. "18 overguard per hit" for Secondary Dauntless is in `M:Arcane`, not on the page. Added the cancel rule
  and the two notes above. The Miter value is also in the WFCD list (r78) and in Rainy's list. An own search of about 2,850 cached pages and of all 1,628 mod and 179 arcane descriptions for flat damage found no further source that adds to a weapon hit.

Two abilities also call a store a "flat damage bonus" but feed only themselves: Danse Macabre's beams and Discharge. They are ability damage.

### 2.4 Rules per discharge

| Rule | Statement | Source |
|---|---|---|
| One hit | Ballistic Battery, Volt and Energy Channel each reach one instance, whatever the multishot | pages above |
| Beams | Ballistic Battery: "only applied to one Damage hit, but it is not affected by the Beam weapon ramp-up and always applies full Damage" | `W:Mesa/Patch_History`, 22.14 |
| Merged beam ticks | the merge factor b (CD-10) must not multiply Z1 or Z2 | inferred from "one damage hit" |
| Explosive weapons | Ballistic Battery reaches "a weapon's projectile damage in most cases. This includes the Torid, Penta, and Ogris", so the impact and not the blast. `W:Opticor`: the bonus is "spread across the explosion … (requires confirmation)". `W:Purgator_1`: it boosts the gas cloud. `W:Grimoire`: an orb keeps it for all its bolts | pages |
| Syndicate blasts | feed the store, do not take the bonus | `W:Ballistic_Battery` |
| Fill rate, Ballistic Battery | 5,000 / 140 = 35.7, so **36 instances** that each deal 200 damage or more; Strength cancels out. Pellets, DoT ticks and procs count | `calc` |
| Fill rate, Volt | 100 m of ground movement for a full charge; a landing also charges | page |
| Fill rate, Energy Channel | 100 energy | page |

**How much it matters** (`calc`, one full Ballistic Battery per 37 hits: 36 fill it and the 37th carries it while nothing is stored; weapon-side Y per hit, no pause for the two casts):

| Y per hit | 100 (deals ≥ 200 per hit) | 265 | 500 | 1,000 | 5,000 |
|---|---|---|---|---|---|
| average gain | +135 % | +51 % | +27 % | +14 % | +3 % |

It is a large factor for one shot of a sniper (Lanka charged: 525 × 2.65 = 1,391, with the flat ×4.6) and small in sustained fire of a strong weapon.

**Not stated anywhere:** whether Eclipse and the other G_F members multiply Z1; whether Vauban's passive, Mecha Empowered and other G members multiply Z2; whether faction, combo and body part
multiply Z3; whether Z2 changes the weights of the status roll or is quantized. Proposed defaults: Z1 is multiplied by G_F ("before other bonuses/multipliers"); G2 = every member of G and G_F except the four named; Z3 gets
nothing but q_t; Z2 is not quantized and joins the weights as ELE. All UNVERIFIED, tests T1 to T4. `W:Shock` notes 1,098 instead of 1,100 for the 1,000 stacked on 100: some rounding exists on that ability.

- Verification: corrected (2026-12-29): patch note, `W:Opticor`, `W:Purgator_1`, `W:Grimoire` and the Shock note read; 5,000/140 = 35.7 and the 200-damage threshold (140/0.70) recomputed. The gain row used a cycle of 36 hits; it is 37 because the battery is switched off for the shot that carries the bonus. `W:Opticor` also says
  that one Opticor shot can fill the battery; with the cap of 140 per instance that cannot be right (at most 280 for the direct hit and the explosion), so that sentence is out of date. For `W:Coda_Bassocyst` "every tick by the mite is affected", an exception to "one instance", as the Grimoire orb.

---

## 3. Decrees and blessings

### 3.1 They are not only a Duviri matter

The spec leaves decrees out as "mode-specific" (04 §5.11). `W:Omikuji`: Koumei earns decrees with her second ability; they "remain active for the remainder of the mission" in **any** mission, and "This ability can use a total of 44 decrees".
`W:Decree` has a column "Available from Omikuji?": 43 rows read "Yes" and the last row (Sythel's Outburst) too, 44 of 61 normal decrees (`calc`); no spiteful one. So a Koumei build in a normal mission can hold most of the table below.
Outside Duviri "a Decree is selected at random", one per completed challenge, with a cooldown that grows from 5 to 150 s; the 44 decrees have 120 ranks together (`W:Decree`, `W:Omikuji`). So the default is no decree, and the input is the player's own list. In Duviri "all Decrees are available to her".

- Verification: corrected (2026-12-29): counted by script: 61 normal decrees, 44 "Yes", 17 "No", 9 spiteful; ranks of the 44 = 120, the number `W:Omikuji` gives. Added that they are random and slow to collect.

### 3.2 Table

"K" = Koumei can have it anywhere. Values are the ranks. "Place" is where today's spec would hold it; a place marked * is my reading, because the page does not name the bucket.

| Decree | K | Effect on weapon damage | Place | Can the spec hold it? |
|---|---|---|---|---|
| Fearsome Bonanza | no | +20 / 40 / 60 / 80 / 100 % per enemy with a status within 20 m; "additive to other base damage increases" | A, needs the number of enemies | yes, with an input |
| Dominus Temper (spiteful) | no | +10 % per 100 health left after ×0.5; additive to Serration, Pressure Point | A | yes, needs player health |
| Inner Absorption (spiteful) | no | −50 %, additive | A | yes |
| Deadly Decrees (Drifter Combat rank 1) | – | +10 % per decree stack, additive to Serration; `W:Decree` §Notes: "Each Decree stack grants +10% damage" | A | yes; whether it works outside Duviri is not stated |
| Deadly Momentum | yes | +5 / 10 / 15 % per second of movement, at most 50 / 100 / 150 % | A* | yes |
| Between the Eyes | yes | +50 / 100 / 150 % for 3 s after a headshot | A* | yes |
| Kexat's Pounce | yes | +60 / 120 / 180 % while airborne and 2 s after | A* | yes |
| Duelist's Advantage | yes | +200 / 300 / 400 % on the first shot after a reload; not bows | A* or a factor like Primed Chamber | unclear bucket |
| Consuming Rage (spiteful) | no | heavy attacks +300 % | A* (heavy only) | unclear bucket |
| Shattering Frost | yes | +80 / 160 / 240 % vs Cold, "same behavior as Secondary Shiver" | CO family | in the spec |
| Fragile Vanity (spiteful) | no | section 2.3 | X (F0) | yes |
| Storm Caller | yes | section 2.3, and magazine +100 / 200 / 300 % | F2, magazine | needs F2 |
| Majestic Strike | yes | melee: "'''+1''' flat Multishot … additive after mods" (9 × 1.3 + 1); can trigger Melee Duplicate; the extra hit "has Follow Through applied", so on the same enemy it deals **FT** of the first hit (0.4 to 0.9), not a full copy; no extra combo chance | projectiles: absolute multishot after ΣMS; strikes: one more copy in the model of register AC-45 (Blood Gambit) | **no**: E-10 has no absolute term; the strike copy fits AC-45 |
| Churlish Chatter (spiteful) | no | +150 % multishot, +15° spread | ΣMS | yes |
| Royal Wrath | no | +10 / 20 / 30 % crit chance per melee hit, flat after mods, 10 stacks, 3 s | CC_abs | yes |
| Weaponmaster (Drifter Combat rank 7) | – | +20 % crit chance "additively", also Warframes, in Duviri | CC_abs* | yes |
| Critical Roll | yes | +40 / 80 / 120 % crit damage, 4 s after a roll | CD_rel* | yes |
| Rising Agony | yes | +50 / 100 / 150 % crit damage, 7 s after a melee crit | CD_rel* | yes |
| Vicious Barb | yes | "+100% Critical Damage, additive with" Vital Sense | CD_rel +1.00 | yes; the name "doubled" misleads |
| Good Governance (spiteful) | no | own crit chance ×0.5, squad crit damage ×3 | M_cc, M_cdf* | yes, placement open |
| Mercurial Bent (spiteful) | no | status duration −50 %, status chance +200 % | SD, SC_rel* | yes |
| Twofold Torment | yes | "+100% Status Damage, additive with other sources" | A_sd +1.00 | yes |
| Smoldering Strike | yes | melee +70 / 140 / 210 % Heat, not combining; +20 % status chance | η_HEA, SC | yes |
| Sythel's Outburst | yes | after a finisher, 15 s: melee +60 / 120 / 180 % Electricity, not combining; +20 % status chance additive with mods (the page adds "(per rank?)"); +4 m range | η_ELE, SC_rel | yes |
| Irresistible Bombardment | yes | +10 / 20 / 30 % fire rate per shot, at most 100 / 200 / 300 %, 0.5 s | FR | yes |
| Dueler's Outburst, Hammer of Retribution | yes | melee attack speed +30 / 60 / 90 % after a crit (3 s); +25 / 50 / 75 % after a slam (5 s) | AS | yes |
| Nimble Gunner, Grim Armory, Ranger's Reload | yes | 25 / 50 / 75 % ammo efficiency 4 s after a roll; magazine refill on kill 10 / 20 / 30 %; reload by rolling | 06 | yes, by input |
| Critical Frost | yes | on a crit, extra hit of 40 to 200 % Cold with a forced proc | extra hit | **other base**, 3.3 |
| Wyrmling's Aid | yes | every shot, extra hit of 40 to 200 % Corrosive with status | extra hit | base not stated, 3.3 |
| Salted Wound | yes | heavy attacks, extra hit of 60 / 120 / 180 % Corrosive with status | extra hit | **other base**, 3.3 |
| Cloak and Dagger (spiteful) | no | every hit, extra hit of 100 % Slash with status | extra hit | base not stated |
| Venomous Touch | yes | every third melee attack 100 / 200 / 300 % Toxin with status | extra hit* | needs a hit counter |
| Persistent Attrition | no | target takes +10 % per shot; cap and duration not stated | V | yes, by input |
| Baneful Harmony | no | Cold or Toxin procs also give Viral | proc rule | needs a rule like Venato's Tau |
| Close Contagion | no | 50 % to spread a status within 10 m | several enemies | section 6 |
| Luscinia's Suffering, Tumbling Frost, Scornful Cast | no | Cold procs around the player; 2 to 10 Cold after a roll; 2 to 10 Corrosive on a cast | external statuses (T-43) | yes, by input |
| Lodun's Rage | no | enemies hit by its aura take +50 % Heat damage for 3 s | V on HEA | yes |
| Bombastine's Malice | yes | headshot, 30 %: 30 to 150 % Toxin in 10 m, forced proc at 50 % of the weapon's base damage | several enemies | 6.6 |
| Blazing Bombardment | yes | every fifth hit: fireball at a nearby enemy, 80 / 160 / 240 % Heat, only base × (1 + A) | several enemies | 6.6 |
| Sweeping Blow | yes | heavy attack makes a wave of 60 / 120 / 180 %, 30 m/s, 2.5 s, −40 % per second, −20 % per enemy hit | extra projectile, hits the target too | like Exalted Blade waves, 07 E-7.43 |
| Fault Finder, Molten Mettle, Swooping Miasma | yes | weak-point kill: field of 10 / 15 / 20 % of the killing blow per second, 8 s, 10 m; finisher: 20 / 40 / 60 % of maximum health as Heat in 10 m; jump kick: 60 to 300 Viral and 1 to 5 Viral procs | several enemies, or T-43 | 6.6 |

All other decrees (health, energy, movement, ability cost, loot) do not change weapon damage. Brimon's Nerve and Fortified Will change Ability Strength and act through T-20. Evasive Tremors, Serpent's Path and Toxic Approach deal small damage of their own that no weapon stat raises. Corrosive Grit, Tamm's Fortune and
Rain of Vitality give armor, which feeds Fortified Will and Fragile Vanity.

- Verification: corrected (2026-12-29): every row compared with its row on `W:Decree`, Deadly Decrees and Weaponmaster with `W:Drifter/Intrinsics/Combat`. All values and the "K" column are right. Corrected Majestic Strike (the second strike on one enemy is worth FT, shown by the worked example "100, 60, 36 and 22" of the
  same mechanic on `W:Blood_Gambit`), added the open "(per rank?)" of Sythel's Outburst and the last two sentences. `W:Omikuji` lists Swooping Miasma with 300 Viral at every rank; the longer row of `W:Decree` is used.

### 3.3 Decree extra hits use a smaller base than E-14

`W:Decree` for Critical Frost and Salted Wound: "Only considers the base damage of the weapon after base damage increases (such as Serration), Faction damage mods, Critical hits, and body part multipliers. '''Elemental mods do not increase
the damage.'''" The spec's E-14 takes H_w, the parent hit **with** its elements (`W:Extra_Hit` formula). For these two:

```text
XH = Y·(1 + F)·G·Part·c_k·p_xh        without Σq;    H_w = Σq·Y·(1 + F)·G·Part·c_k
```

A weapon with +240 % elements has Σq = 3.4, so E-14 would overstate them 3.4 times. Whether the usual second faction factor applies is not stated. Cold and Corrosive procs deal no damage over time, so only the hit itself is concerned.
For Wyrmling's Aid and Cloak and Dagger only "Considered as an Extra Hit" is stated: take E-14, flagged.

- Verification: confirmed (2026-12-29): both rows read. Salted Wound names "Pressure Point or Condition Overload" as base damage increases, so Y with the CO bonus is right. Critical Frost also triggers on abilities that can crit. The ratio 3.4 is Σq = 1 + 2.4.

### 3.4 Iceblade of Narin blessing

`W:Yuvan_Peak` §The Iceblade of Narin Blessing: "Adds '''3''' extra instances to each melee hit that deal no damage, but instead apply 1 Cold status effect each"; it also acts on Melee Influence hits, on Xata's Whisper hits (3 more Cold) and on each Blast detonation
(3 more); "Melee Duplicate will '''not''' work properly … '''no extra damage'''"; frozen enemies stop Melee Afflictions with Knockdown and Lifted. Any player can receive it in a relay-like hub from a player of rank 30 or more, so it is a normal buff.
Effect in the spec's terms: +3 forced COL procs per melee instance, that is 10 stacks (Frozen: +1.0 crit multiplier, `W:Status_Effect`) after **four hits** (`calc`), and with Melee Careen the ×2.5 against Frozen. The spec excludes it (04 §5.11, EC-04-88).
Limits (added by verifier): Frozen lasts 3 s × duration, takes no further stacks and leaves 3 behind (`W:Damage/Cold_Damage`), so each later freeze needs three hits. Bosses and enemies with overguard hold 4 Cold stacks and never freeze (00 CD-07). It "also applies to companion melee attacks".

- Verification: corrected (2026-12-29): `W:Yuvan_Peak` read, quotes exact; the limits above added.

---

## 4. Added hits that the spec has no row for

These reach the target itself, so they belong to the single-target number too.

| Source | Weapons | Rule | Source of the rule | Spec |
|---|---|---|---|---|
| **Thunderbolt** | bows and crossbows, not Lenz; no effect on Zhuge Prime | 7.5 / 15 / 22.5 / 30 % per arrow: 250 Blast in 10 m, no falloff, through cover; × faction only ("cannot be increased with base damage … and elemental mods"); the page does not say whether it can crit or give a status; it triggers effects "that activate upon damaging enemies" (Evensong's Puncture); radius grows with Firestorm; the arrow "dissolves": no punch-through, no Mutalist Cernos cloud after it | `W:Thunderbolt` | no row |
| **Concealed Explosives** | Despair, Fusilai, Hikou, Kunai, Spira families | 20 / 40 / 60 / 80 % per projectile: 250 Blast in 10 m (more with Fulmination), no crit, no proc, × faction (mods and Roar), not Eclipse; needs line of sight; triggers extra hits. §Bugs: "will '''not''' cause explosions when an enemy is directly hit" | `W:Concealed_Explosives` | only named as a trigger of extra hits (E-14, 04 §6.2) |
| **Entropy Spike** | Bolto | 20 % per projectile at rank max: 250 Blast in 10 m, no crit, no Blast proc, × faction; line of sight not needed; plus Entropy | `W:Entropy_Spike` | no row |
| **Syndicate radial effects** | 12 weapons (table below) and the syndicate weapon augments | when the weapon has earned 1,000 affinity, at most every 30 s: 1,000 damage in 25 m with a guaranteed proc: Truth Gas, Entropy Magnetic, Sequence Radiation, Blight Viral, Purity Corrosive; Justice deals Blast damage and stuns, no Blast proc. Counts as a Warframe ability; Roar raises it, Eclipse does not; can headshot | `W:Syndicate_Radial_Effects` | no row |
| **Static Discharge** (mod) | Prova, Prova Vandal | heavy attack: all enemies within 4 m of the player take 24 % per 0.2 s, then 800 % (started with heavy 1), or 80 % per 0.2 s, then 240 % (started with heavy 2), presumably at rank 5; also a 1-damage Electricity proc at the start of the wind-up, which can trigger Melee Influence | `W:Static_Discharge` | only its rank formula, 09 (0.30 + 0.10·r); no rule in 04 or 07. Not to be confused with Volt's passive |
| **Exodia Force** | zaws | 50 % per status proc: 200 % of melee damage in 6 m **around the player**, falloff to 0; takes combo as 1 + (c − 1)/4, stance multiplier, A, elements, faction; no CO, crit, status, stealth | `W:Exodia_Force` | 04 §5.4 and EC-04-89 call it multi-target, effect on the struck target UNVERIFIED; the target is inside 6 m in melee, so it is hit too (inferred). Factor there 1 − d/6: about 0.6 at 2.5 m |
| **Enkaus execution** | Enkaus | an inked enemy that Enkaus brings below 35 % health dies; not bosses, Thrax, Larvling; area extra hits (Combustion Beam, Blast procs) trigger it too | `W:Enkaus` | ranged audit Table 3.A; time to kill then ends at 65 % of the health pool |

`M:SyndicateEffect`: Justice: Vaykor Hek, Vaykor Marelok. Truth: Telos Boltor, Telos Akbolto. Entropy: Synoid Simulor, Synoid Gammacor. Sequence: Secura Penta, Secura Dual Cestra. Blight: Rakta Cernos, Rakta Ballistica. Purity: Sancti Tigris, Sancti Castanas.
Their damage is at most 1,000 per 30 s; the lasting value is one Viral, Corrosive, Magnetic, Radiation or Gas proc, that is an external status (T-43).

- Verification: corrected (2026-12-29): all seven pages read; the 12 weapons rebuilt from the module, no difference. "No crit, no proc" holds for Concealed Explosives and Entropy Spike only; Thunderbolt's page is silent. Static Discharge has a rank row in 09. `W:Concealed_Explosives` contradicts itself: §Notes "deals 250
  Blast damage to the target and any enemies", §Bugs "will not cause explosions when an enemy is directly hit"; the bug entry is the specific statement. The unobtainable pistol mod Cannonade ("virtually identical to Thunderbolt") can be ignored.

---

## 5. Copies of the player's weapon, and abilities fed by it

The scope of this round is specter damage "only where it changes the player's weapon damage". None of these changes the player's own hit. They are **separate instances that use the player's weapon and mods**, so a user who compares builds
needs them as an optional source. The register (AC-130) already removes Duality and Hall of Mirrors from G_F; that is right, and this section gives what to do with them instead.

### 5.1 Copies

| Source | Hits | Damage factor m | Crit and status chance | Does not get | Gets | CO |
|---|---|---|---|---|---|---|
| **Hall of Mirrors** (Mirage), guns | 2 of 4 clones fire (ranks: 1 / 1 / 2 / 2) | 0.40·Str each (0.05 / 0.20 / 0.225 / 0.40). The arsenal shows 20 %: bug | × min(1, m): reduced "by the same amount as damage, unless the multiplier is pushed to 100%", at 250 % Strength | stacking Galvanized and arcane buffs, Eclipse (unless Total Eclipse), extra hits (`W:Hit_Mechanic`: clones "are not affected by Extra Hit") | mods, permanent arcane lines, most ally buffs (Nourish, Total Eclipse; not Thermal Transfer), Secondary Fortifier ×8; Thunderbolt and Concealed Explosives at full damage; full blast radius when Mirage has Primary Compression | on adding attacks the clone factor skips the CO part (CO page, G_F list) |
| … melee | 4 clones (1 / 2 / 3 / 4) | 0.20·Str each | × min(1, m), full at 500 % Strength | melee combo multiplier; glaive detonation | every melee effect of the weapon | as above |
| … with Hall of Malevolence | – | × (1 + 0.05·kills), at most ×1.5, "multiplicatively", not Str-scaled | – | – | – | – |
| **Duality** (Equinox), guns | 1 specter, 10 s × Duration | ×3 (100 / 150 / 200 / 300 %), not Str-scaled | full | temporary bonuses, Galvanized stacks, self buffs, forced Puncture of Evensong; **Incarnon forms** ("cannot use incarnon modes"; perks of the normal mode work); alternate fire | permanent bonuses, bonuses while aiming (not on snipers, which it fires from the hip), its own sniper combo, Summoner's Wrath as faction bonus +75 % | adding: "90 + 30 * (0.6 * 3) = … 144" (`W:Duality`) |
| … melee | 1, neutral combo only | ×1, but always the stealth bonus +700 % (bug), added to the crit term | full | Blood Rush, Weeping Wounds, Tennokai | own combo counter | full |
| **Celestial Twin** (Wukong) | 1 twin with the **other** weapon type, primary fire or neutral combo | ×0.5; ×3 on a marked target (whether 3 replaces or multiplies 0.5 is not stated) | not stated | Galvanized kill stacks; Archguns; alternate fire | mods; Summoner's Wrath | not stated |

Gain of Hall of Mirrors over the player's own direct hits (`calc`: 2 clones, all shots hit, no buff lost):

| Strength | no crits | 50 % crit, ×3 | 100 % crit, ×5 | melee, 100 % crit, ×5 |
|---|---|---|---|---|
| 100 % | +80 % | +56 % | +42 % | +29 % |
| 200 % | +160 % | +144 % | +134 % | +83 % |
| 250 % | +200 % | +200 % | +200 % | +120 % |
| 250 % with Hall of Malevolence | +300 % | +300 % | +300 % | – |

The clones' missing Galvanized and arcane stacks make the real gain smaller; the engine can compute it by evaluating the same build once more with those effects off, CC and SC scaled by min(1, m), M(c) = 1 and no extra hits.

- Verification: corrected (2026-12-29): the four pages, `W:Hit_Mechanic` and the CO page read; all 13 gains recomputed, no difference. Added what the file missed: Duality's specter never uses an Incarnon form, an important limit for a calculator with many Incarnon weapons; it aims except with snipers. The page of the twin
  does not mention crit and status. Some melee attacks use up to 6 clones (Syam's heavy, `W:Hit_Mechanic`). The gains assume that every clone shot hits.

### 5.2 Abilities that store or copy the damage of the player's weapon

| Ability | Rule | Size | Spec |
|---|---|---|---|
| **Magnetize** (Mag) | the field stores 10 / 15 / 20 / **25 %** of the damage of every redirected projectile and bullet; "All stored damage will be dealt per second in full to all enemies within the field", Magnetic, in half-second steps, 100 % at the centre to 50 % at the edge, for 15 s × Duration. Stored damage is "'''not''' affected by critical hit bonuses", damage type bonuses or on-hit effects; explosive damage, gunblades are not stored | constant fire into a full-length field adds 0.25·T/2 of the non-crit damage: **+188 % at 15 s**, +281 % at 22.5 s (`calc`) | only the ×2.0 vulnerability (04 §5.7) |
| … its explosion (added by verifier) | if the target dies in the field, the field explodes at the end of its duration: 300·Str Blast in 15 m × Range plus "100%" of the stored damage for each tick that hit an enemy; page example 300 + (20 × 1,000 × 0.25) = 5,300 | several enemies | nowhere |
| **Tornado** (Zephyr) | a shot into a tornado gives "'''100%''' total damage (including Critical Hits) and Status Effects … to all enemies trapped"; critical damage "is multiplied by '''2x'''", after mods. 3 tornadoes; Funnel Clouds 11 in total | `W:Hit_Mechanic`: Tornado "adds up to 3", Funnel Clouds "up to 8" hits | 02 §6 lists it as out of scope |
| **Antimatter Drop** (Nova) | absorbs up to 5 hits, at most 25,000 damage, ×8 (2 / 4 / 6 / 8), without crit, combo and status extras; explodes as Blast | at most 200,000·Str | ability damage |
| **Void status and Magnetize with infinite body punch-through** | `W:Exergis`: "causing the pellets to continually rebound towards the center of the bubble" | number of hits per pellet not stated. For the Tetras with Kinetic Ricochet it is: Magnetize lets "each projectile … hit the target all 6 times" (`W:Kinetic_Ricochet`) | nowhere |

Magnetize is the one that changes the ranking of weapons on one target, because the field ticks on the magnetized enemy itself.

- Verification: corrected (2026-12-29): pages read. +188 % and +281 % recomputed as 0.25·T/2; summed tick by tick (1 to 10 shots per second) it is +194 to +200 %. The page's explosion example keeps the store at 250 through 20 ticks "without having any further damage added", so the store is **not used up**: that
  supports the literal reading. What each tick deals to the enemy (125 or 250 per half second) is still open, T7. Up to 3 fields at once; enemies with overguard are not held, but the field moves with them. Antimatter Drop scales with Strength.

### 5.3 Abilities that share the damage of a hit with other enemies (added by verifier)

| Ability | Rule | Not shared | Spec |
|---|---|---|---|
| **Collective Curse** (Kullervo) | "Any weapon or ability damage inflicted by Kullervo himself to a cursed enemy is spread to other cursed enemies" at min(1, 0.50·Str) (ranks 0.20 / 0.30 / 0.40 / 0.50), 25 s × Duration. Dealt as True damage, or Shield Drain damage if shields were hit; "ignores armor". Guns that hit several cursed enemies at once share each hit: "100 damage upon striking 5 cursed enemies at maximum damage redirection will deal 500 damage to each enemy". Slams and multi-hits of melee: "only … once per attack" | status effects; damage to overguard | nowhere |
| **Catenach** (Uriel) | up to 5 enemies chained for 10 s × Duration: "Any damage dealt to an enchained enemy is spread to other enchained enemies at 100 %" | status effects do not transfer, "however they will share any ongoing Status Damage" | nowhere |
| **Takedown** (Brysko) | min(1, 0.50·Str) of the damage of each second again to all lifted enemies | overguard | register AC-54, for the target itself |
| **Strangledome** (Khora) | only Whipclaw: 50 % of its damage to every other enemy in the dome, own crit and status rolls | other weapons | only the ×2 vulnerability, 04 §5.7 |

```text
damage on enemy i = D_i + r·Σ_{j≠i} D_j        r = shared fraction;  one enemy hit: group total 1 + (N − 1)·r;  all N hit by a gun: N·(1 + (N − 1)·r)
```

At r = 1 and N = 5 a single-target weapon deals 5 times and an area weapon 25 times its single-target damage (`calc`). Sources: `W:Collective_Curse`, `W:Uriel/Abilities/Passive`, `W:Infernalis`, `W:Takedown`, `W:Strangledome`. Finding R3-FL-22.

---

## 6. Several enemies: rules

Notation: target 0 is the one aimed at, targets i = 1 … N − 1 are the others, d_i their distance from the point of the effect. W_t is the weapon-side damage of the spec (E-12). Each enemy has its own layers, statuses and body part.

### 6.1 Overview

| Effect | Factor for target i | Who is reached | Limits | Stated or inferred |
|---|---|---|---|---|
| Punch-through (geometry) | 1 (no loss is stated on any page) | enemies in line while the budget lasts, 6.3 | thickness of the bodies | loss: silent, so 1 |
| Infinite body punch-through | 1 | every enemy in the path | not walls | stated |
| Exalted Blade light waves, Caustacyst and Coda Caustacyst waves, Sweeping Blow | 0.8^(i) by order of hits, and 0.5 s less life per hit; also linear loss with distance to 0 at 70 m (Caustacyst 37.5 m) | path | heavy waves of Exalted Blade lose nothing | stated |
| Explosion | Φ(d_i) = 1 − r_f·d_i/R, 6.2 | radius R·(1 + ΣRadius) | some need line of sight | stated |
| Beam chain | f^n or f, 6.4 | chain range from the last or first target | number of chains | stated |
| Ricochet (hitscan) | 1 (no loss stated); **Neutralizer 0.8 per ricochet**; longer falloff on Bronco | one or more enemies in range, "per hit" | 6.4 | stated |
| Bounce (projectile) | 1 (glaives: own bounce explosion ×0.5) | geometry | table in `W:Bounce` | stated |
| Melee strike | FT^(n−1), 6.5 | range and sweep | order of hits | stated |
| Slam | falloff to 50 % (heavy 70 %) | slam radius | – | stated |
| Electricity proc | the same tick on all within 3 m | every enemy near the host | 6 ticks | stated |
| Gas proc | the same tick on all in the cloud | radius 3 m + 0.3 m per further stack, at most 6 m | stays after the host's death | stated |
| Blast detonation | 10 times the host's part, 6.6 | 5 m, no falloff | 10 stacks (4 on bosses) or death | stated |
| Spread effects | 6.6 | – | – | stated |

Every enemy hit by one area attack "gets their own status roll" (`W:Area_of_Effect` §Other Traits). For crits only one page says it ("Will roll a separate critical hit chance per enemy", `W:Secondary_Irradiate`); own rolls for all attacks are my default, UNVERIFIED, and do not
change expected values.

- Verification: corrected (2026-12-29): each row traced to its page. Neutralizer loses 20 % per ricochet (`W:Neutralizer`), the plain Caustacyst has the same wave as the Coda (`W:Caustacyst`), and all these waves also lose damage with distance. The 0.8 per enemy of the Exalted Blade waves is already in 07 (§9, EC-07-50). Bounce explosions
  at half the recall explosion checked in the module (25 pairs: 0.5 in all but Halikar's quick throw, 1.0, which looks like a data slip, and Cerata's charged throw, 0.505).

### 6.2 Explosions

`Φ(d) = 1 − r_f·max(0, d − d_s)/(R − d_s)` with the module's `Reduction` r_f; radius mods lengthen R, so they also raise Φ at a fixed distance (`W:Firestorm`: "lessens the damage falloff"). Range of the area attacks on guns: section 7.1.
Mean over enemies spread evenly over the full disc: `1 − 2·r_f/3`; over a disc of radius ρ ≤ R around the centre: `1 − 2·r_f·ρ/(3·R)` (`calc`, checked by simulation):

| r_f | 0 | 0.2 | 0.3 | 0.5 | 0.7 | 0.9 | 1 |
|---|---|---|---|---|---|---|---|
| mean over the full disc | 1.00 | 0.87 | 0.80 | 0.67 | 0.53 | 0.40 | 0.33 |
| mean over half the radius | 1.00 | 0.93 | 0.90 | 0.83 | 0.77 | 0.70 | 0.67 |
| at the edge | 1.00 | 0.80 | 0.70 | 0.50 | 0.30 | 0.10 | 0 |

- An explosion multiplies headshots by 1 and "cannot trigger headshot conditions" (`W:Area_of_Effect`).
- Line of sight: since 2026-12-29 the page says "Most explosions also bypass Line of Sight"; those that check it can still hit through cover by punch-through (Lenz, Glory).
- Hitscan explosions give the CO bonus only on the target hit directly (04 §2.9). So the primary and the others need different C.
- Primary Compression at rank 5 leaves 20 % of the radius: a multi-target mode shows its price, a single-target number cannot.
- Secondary explosions (bomblets) start at the point of the first one; their spread is not stated.
- Verification: confirmed (2026-12-29): live page read (edit of 2026-12-29 00:52); the means recomputed and simulated (r_f 0.7: 0.533). CO also reaches the enemy a cloud is embedded in and the direct target of a slam, but no other enemy in the radius (CO page §Attacks That Don't Apply CO).

### 6.3 Punch-through

"Each pierced target subtracts the value of the remaining Punch Through" (`W:Punch_Through`). The page's test gives the body thickness: a shot of 1.2 m hits three Butchers in a row, 2.1 m hits all four; its rank table needs +0.5 m for a humanoid (0.4 is not enough) and
+1.0 m for a quadruped (0.8 is not enough). So:

```text
targets hit in line = min(N, 1 + floor(PT / t_body)),    t_body = 0.5 m humanoid, 1.0 m quadruped     (derived; fits all entries of both tables)
```

| Punch-through | 0 | 0.5 | 1.0 | 1.2 | 2.0 | 2.2 | 3.0 | 5.0 |
|---|---|---|---|---|---|---|---|---|
| humanoids in line | 1 | 2 | 3 | 3 | 5 | 5 | 7 | 11 |
| quadrupeds in line | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 6 |

Projectile weapons with an area effect cannot be given punch-through; the stat is locked (`W:Punch_Through` §Locked). Explosive hitscan weapons keep it.

Punch-through that is on no weapon record (added by verifier, `W:Punch_Through`): Qorvex's passive +3 m on all weapons; Cyte-09's Seek 10 m × Range through bodies, infinite through terrain; Nagantaka with Garuda +1 m; Incarnon perks: Boar, Boltor, Soma, Strun +4 m, Dual Toxocyst and Gorgon +3 m, Onos +2.5 m, Burston and Vectis +2 m.

- Verification: confirmed (2026-12-29): both tables of the page rebuilt: the formula fits every entry (humanoid passes at 0.5 m and not at 0.4; quadruped at 1.0 and not at 0.8). The thickness is only known to lie above 0.4 and up to 0.5 m for humanoids, above 0.8 and up to 1.0 m for quadrupeds; the page says "Average data, result
  will differ due to width variances". Only the Butcher row is a linked test. The list of extra sources is new.

### 6.4 Beam chains, ricochets, extra beams

"Most chaining beams produce a linear chain … each target receiving a reduced factor of the previous target's damage. Enemies cannot be targeted more than once in a single chain" (`W:Continuous_Weapon`). A second kind starts every chain at the first target.

| Weapon | Kind | Chains | Range | Factor | Sum on a full group | Notes |
|---|---|---|---|---|---|---|
| Amprex | linear | 3 | 10 m | 0.5^n | 1.875 | |
| Atomos | linear | 3 | 7 m | 0.75^n | 2.734 | |
| Basmu alternate fire (2 beams) | linear | 5 | 7 m | 0.5^n | 1.969 per beam | |
| Boar Incarnon (up to 3 beams) | linear | 2 | 10 m | 0.8^n | 2.44 per beam | |
| Gaze (secondary) | linear | 2 | 5 m | 0.2^n | 1.24 | |
| Larkspur, Larkspur Prime | linear | 3 | 6 m on foot, 30 m in Archwing | 0.8^n | 2.952 | adding CO "Respects chain falloff" (WFCD list r459, r461) |
| Tenet Glaxion | linear | 3 | 8 m | 0.5^n | 1.875 | |
| Torid Incarnon | linear | 5 | 7 m | 0.75^n | 3.288 | starts from **each** target in the 2.3 m impact radius; chains from enemies that the beam itself did not strike get no multishot; adding CO "Respects chain falloff" (Rainy's list, tab 32.2.10, supporting only) |
| Tazicor (companion) | linear | 3 | 5 m | 0.5^n | 1.875 | |
| Kuva Nukor | from the first target | 2 | 9 m | 0.5 each | 2.0 | |
| Tenet Cycron | from the first target | 2 | 7 m | 0.6 each | 2.2 | |
| Vermisplicer (primary) | from the first target | 3 | 6 m | 0.7 each | 3.1 | with punch-through only the furthest target that can chain does so, and chains "will not target an enemy that has already been hit by the primary beam": **no gain on the first target** |
| Grimoire alternate fire (orb) | linear, full damage | 2, +1 per 33.3 % multishot | 6 m | 1 | 3 and more | every second for 6 s, forced Electricity |
| Vadarya Prime, Noctua | separate strikes | up to 3 strikes; 4 fragments | 10 m; 20 m | 1; own data | – | register AC-84, AC-74 |
| Ocucor | up to 4 tendrils after kills | – | 20 m, 40° | 1 each | – | tendrils on the main target "are only cosmetic" |
| Tenet Diplos, Sepulcrum, Haalvu burst | lock-on | 8 / 5 / 4 targets | 60 / 80 / 10 m | 1 | – | |

Chains: headshots on the first target do not carry over; chains use no ammo; Beam Length does not change their range; corpses conduct.

**Chains change the single-target number.** "These chains follow the same rules, and can link to other targets hit by the initial beam … As such Punch Through can increase single-target damage on chaining weapons" (`W:Continuous_Weapon`; Amprex, Atomos, Kuva Nukor, Tenet Cycron, Larkspur pages:
the chain from the second target "can deal damage to the first target"). With two targets in line, Amprex deals 1 + 0.5 = 1.5 times to each (`calc`), Tenet Cycron 1.6 times. Exception: the primary Vermisplicer.

Ricochet (hitscan, `W:Ricochet`): Bronco 6 m, Bronco Prime 8 m, Dual Toxocyst 5 m, Lato and Lato Vandal 10 m, Lato Prime 12 m, Sicarus pair 6 m, all in Incarnon form; Neutralizer 10 m × Range, on weak-point hits, up to 4 times with 20 % loss each. "Per hit": every pellet and every pierced enemy starts one. The plain Bronco ricochets only with 50 % chance; a target with Void status stops Bronco's ricochets (`W:Bronco_Incarnon_Genesis`).

- Verification: corrected (2026-12-29): every row read on its weapon page; the sums recomputed (1.875, 2.734, 1.969, 2.44, 1.24, 2.952, 3.288), no difference; WFCD list r459, r461 and Rainy's Torid row found. Corrected: Vermisplicer's exception, Torid's multishot, Neutralizer's loss, Bronco's 50 %.

### 6.5 Melee follow-through

`share of the n-th enemy = FT^(n−1)`, sum `(1 − FT^N)/(1 − FT)` (`W:Melee` §Follow Through).

| FT | 0.4 | 0.5 | 0.55 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|---|
| sum for 3 enemies | 1.56 | 1.75 | 1.85 | 1.96 | 2.19 | 2.44 | 2.71 | 3 |
| sum for 5 enemies | 1.65 | 1.94 | 2.11 | 2.31 | 2.77 | 3.36 | 4.10 | 5 |
| limit | 1.67 | 2.00 | 2.22 | 2.50 | 3.33 | 5.00 | 10.0 | – |

- Does not apply to slams, projectiles and area damage. **Slides:** the attribute list at the top of `W:Melee` says "excludes Slam Attacks and Slide Attacks", the exclusion list of the section itself names slams, projectiles and area damage but not slides. The sentence is old (it stood there as "excludes jump attacks and slide attacks" before) and was kept by the editor who wrote the section's list half an hour later (2025-11-30, 21:35 and 22:08). An explicit statement beats an omission: no loss on slides, flagged.
- The value is per weapon in `M:FollowThrough` (all 253 records of the melee module have it; zaws are not among them, and `W:Zaw` gives none). Records that differ from the page's class table: 7.3.
- Changes: Gauss with Kinetic Plating and Redline above 80 % → 1.0; Dorrclave +0.5 for 10 attacks after 10 kills (→ 1.0); Crushing Verdict on Magistar → 0.8; Lone Blade on Nami Solo → 1.0; Volnus 0.6 → 0.4 with a stance.
- Not stated: whether each hand of a dual weapon counts on its own, whether FT also cuts the seed of procs and the CO part. Default: it multiplies the whole hit, procs included (G member), UNVERIFIED.
- n counts **hits, not enemies**, when a strike hits twice: with Blood Gambit at 100 % and FT 0.6 two enemies take "4 damage instances of 100, 60, 36 and 22" (`W:Blood_Gambit`; added by verifier). So melee multishot (AC-45, Majestic Strike) and several enemies share one exponent.
- Combo rises for every enemy struck (07 §6), so N enemies also raise M(c) and Blood Rush on the first one.
- Verification: corrected (2026-12-29): formula and sums recomputed, no difference; the five changes read under `W:Melee` §Exceptions, Dorrclave and Nami Solo also on their pages (Nami Solo's needs the melee equipped, not a quick melee). The page history was read for the slide question. Added the zaws and the count of n.

### 6.6 Statuses and spread effects

**Electricity and Gas in a group.** Both pages say the tick goes "to all enemies" within the radius, and each proc is its own instance. If a weapon puts procs on every one of N enemies who stand within 3 m of each other, each enemy takes the ticks of all N hosts. So damage per enemy
grows with N and the total with **N²**: 9 times the single-target value for 3 enemies, 25 times for 5 (inferred from the stated rule, `calc`). The aimed target gets N times its single-target Electricity and Gas damage, which no single-target number shows.

- Seeds carry the CO bonus of the **host** ("generated based on the bonus to the initial target, but carry that proc damage to their radius", `W:Condition_Overload_(Mechanic)`).
- The cloud and the chain hit body parts of their own at 1×, "increased with the use of mods such as Target Acquired", sniper zoom bonuses and the Deadhead arcanes (`W:Damage/Electricity_Damage`, `W:Damage/Gas_Damage`), and count Sonar twice (`W:Sonar`: "able to double-dip"). The spec counts this once on the host (03 §12, OQ-025); on the other enemies it is an extra factor.
- Only the host is stunned. Whether the others count as "affected by Electricity" for CO is not stated; default no.
- Gas radius: "0.3 meters up to 6 meters … after 10 stacks"; 3 + 9 × 0.3 is 5.7. Use min(6, 3 + 0.3·(n − 1)), and 6 at 10 stacks. (03 §12 records the same contradiction.)
- Verification: confirmed (2026-12-29): both pages and the CO sentence read. The N² total follows from the two stated rules; no page shows a test with several hosts (T8).

**Blast.** Host: 0.3·H per stack. Others within 5 m: one instance of 3·ΣH, no falloff, when the host reaches 10 stacks or dies with at least one stack; "Killing blows that inflict at least 1 Blast proc will still activate the full" explosion (`W:Damage/Blast_Damage`). H includes crit, weak point
and faction twice. Per stack a neighbour takes **10 times** what the host takes; with an area weapon and five enemies in range each takes 0.3 + 4 × 3 = 12.3·H per stack against 0.3 alone, 41 times (`calc`, if all reach 10 stacks). Firestorm does not change the radius. A kill by a detonation sets off the
stacks of the killed enemy (inferred).

- Verification: confirmed (2026-12-29): `W:Damage/Blast_Damage` read, 12.3 and 41 recomputed. The host's 0.3·H per stack at a detonation is itself a decision between two pages (03 §11, D-306); if the host takes nothing, the comparison changes and the neighbours' 3·ΣH does not.

| Spread effect | Rule | Source |
|---|---|---|
| Melee Influence | buff 18 s after 20 % on a melee Electricity proc; then every elemental proc of a direct melee strike goes to all enemies within 20 m: damage = the quantized damage **of that element** in the hit (with CO of the struck target, crit) × (1 + F), plus the proc, whose DoT has faction three times. Not physical, Void, Tau; not a hit that kills in one blow; not secondary effects such as the Magnetic break or Dual Ichor's toxin fields. Glaive throws, gunblades and slams with a forced Electricity proc do work. The 18 s cannot be refreshed. Range and time by rank 10 to 20 m, 3 to 18 s. Check: 100 base, +90 %, +55 % faction: hit 294.5, own tick 228.2, spread tick 353.8 (`calc`; page 294, 228, 353) | `W:Melee_Influence` |
| Secondary Irradiate | target with 10 Radiation: 180 % of the hit to others within 7 m (80 % / 4.5 m at rank 0); multishot is folded in as a factor; one proc per instance; elemental mods 33 % weaker; no Galvanized Shot; own crit roll; no weak points; line of sight. On projectile weapons the share is "inconsistent": Epitaph Prime 84 %, Kuva Seer 260 % of the hit; Xata's Whisper doubles it | `W:Secondary_Irradiate` |
| Shivering Contagion | Cold procs of the primary go to all within 6 m (17 to 100 % by rank); bug: on the player's primary it also spreads the Cold of Melee Careen | page |
| Secondary Cryogenic | on Puncture 3 Cold on targets within 15 m (primary target in the spec) | `M:Arcane` |
| Close Contagion | decree, 3.2 | page |
| Mecha set | killing the marked target spreads its statuses to 7.5 / 15 / 22.5 / 30 m (mark 3 / 6 / 9 / 12 s every 60 / 45 / 30 / 15 s; Kubrow or Predasite). Needs one live DoT. One proc per type, but each DoT is based on the **sum of all DoT** on the dead enemy: Bleed 100/s and Poison 400/s give (100 + 400) × 0.35 and × 0.5 per second, × faction again; every tick applies every transferred status anew | `W:Mecha_Set` |
| Amalgam Furax Body Count | melee kill: Blast proc on enemies within 15 m | `M:Mods` |
| Dual Coda Torxica | spores to 3 enemies within 20 m: Cold per second, ×1.5 damage (register AC-50) | `W:Weapons/Passives` |
| Decrees Bombastine's Malice, Fault Finder | base × (1 + A)·(1 + F)·Part·c_k × percentage, no elements; forced proc ticks at 50 % of the weapon's base without mods for status damage, faction or element | `W:Decree` |
| Blazing Bombardment | base × (1 + A) × percentage only | `W:Decree` |

**Explosions on death.** They reach only the others. "Cannot crit" is stated for Acid Shells and Spinnerex and follows for Combustion Beam; the other pages are silent.

| Source | Damage | Radius | Falloff | Line of sight | Takes |
|---|---|---|---|---|---|
| Acid Shells (Sobek pair) | 450 Corrosive + 45 % of maximum health as Blast | 10 m | 100 → 0 % | yes | faction, Roar; no proc |
| Thermagnetic Shells (Detron family) | 80 Magnetic + 40 % | 6 m | 100 → 0 % | yes | not stated |
| Vulcan Blitz (Jat Kittag) | 300 Blast + 60 % | 6 m | 100 → 0 % | yes | faction, stealth ×8 |
| Entropy Detonation (Obex pair), lethal ground finisher | 1,000 + 20 % Blast | 10 m | not stated | yes | – |
| Combustion Beam (primary beams, Tenet Flux Rifle, Panthera; not Torid's Incarnon form) | 600 Blast | 18 m | 100 → 0 % | yes | faction, vulnerability, extra hits |
| Spinnerex passive | 480 Toxin with forced proc, 10 % per Toxin stack on the killed enemy | 10 m | yes | – | A, elements, faction; no CO |
| Saxum set (lifted enemy; 6 s cooldown in `M:Mods`) | 10 / 20 / 30 % of maximum health as Impact | 4 / 8 / 12 m | none | – | – |

The health part of Acid Shells uses health **without** the Steel Path factor: "In SP it will only deal 18% of max hp" (0.45 / 2.5 = 0.18, `calc`), "as low as 0.11" in ExA and 0.05 in Icebind. For the others this is not stated; the same rule is my assumption. Explosive Demise is Conclave only (`W:Explosive_Demise`): 04 §5.3 names it as if it were a normal mod.

- Verification: corrected (2026-12-29): all pages of both tables read; Melee Influence recomputed (294.5; 228.24; 353.77). "Not glaives, slam secondaries" for Melee Influence was wrong. Corrected the crit claim, the Steel Path claim and the Mecha set, added the unstable share of Secondary Irradiate on projectiles.
  Also missing here (added by verifier): Detonation Injector (`M:Mods`: Parazon mercy kill, 9 m, 45 % of the remaining health as Blast).

---

## 7. Several enemies: tables by weapon

### 7.1 Area attacks of guns: radius in m / reduction at the edge

From `M:Range` and `M:Falloff.Reduction`; "–" is not in the data. Except on Arbucep the radius equals the falloff's end. Only two start later than 0: Evensong 0.9 m; Corecracker 4 m (no falloff). 159 weapons, 225 attacks.
Arbucep's `Falloff` (1,500 to 2,003 m, in atmosphere 200 to 270 m, reduction 1) is the distance falloff of the shot, not of the blast: inside its 4 m the data has no reduction. Left out: Necramech Arquebex, amps, Thermian RPG.

| Weapon | Attack: radius / reduction (duration) |
|---|---|
| Acceltra | Rocket Explosion 4 / 0.5 |
| Acceltra Prime | Rocket Explosion 5 / 0.5 |
| Aegrit | Detonation 9 / 0.7 |
| Aeolak | Alt-Fire Explosion 7 / 0.5 |
| Afentis | Radial Attack 3 / 0.2 |
| Afentis Prime | Radial Attack 5.5 / 0.5 |
| Akarius | Rocket Detonation 7.2 / 0.7 |
| Akarius Prime | Rocket Detonation 7.8 / 0.7 |
| Alternox, Alternox Prime | Alt-Fire Damage over Time 6 / 0.6 (10 s); Alt-Fire Explosion 6 / 0.6 |
| Ambassador | Charged AoE 6 / 0.5 |
| Angstrum, Prisma Angstrum | Single Rocket Explosion 3.6 / 0.4 |
| Arbucep, Arbucep (Atmosphere) | 1st Attack Radial Attack 4 / –; 2nd Attack Radial Attack 4 / –; 3rd Attack Radial Attack 4 / –; 4th Attack Radial Attack 4 / –; 5th Attack Radial Attack 4 / –; 6th Attack Radial Attack 4 / – |
| Artemis Bow, Artemis Bow Prime | Concentrated Arrow Uncharged Headshot Explosion 7 / 0; Concentrated Arrow Charged Headshot Explosion 7 / 0 |
| Astilla, Astilla Prime | Glass Explosion 2.4 / 0.3 |
| Atomos | Incarnon Form Radial Attack 7.9 / 0.8 |
| Balefire Charger, Balefire Charger Prime | Uncharged Shot 3 / 0; Charged Shot 3 / 0; Alt Fire Shot 3 / 0 |
| Basmu | Radial Attack 1.7 / 0.2 |
| Battacor | Secondary Fire AoE 3.4 / 0.4 |
| Braton, Braton Prime, Braton Vandal, Mk1-Braton | Incarnon Form AoE 3 / 0.1 |
| Bubonico, Coda Bubonico | Radial Attack 7 / 0.5 |
| Burston | Incarnon Form Radial Attack 2 / 0 |
| Burston Prime | Incarnon Form Radial Attack 2 / 1 |
| Carmine Penta, Penta | Grenade Detonation 4 / 0.5 |
| Castanas, Sancti Castanas | Embedded Detonation 3.6 / 0.4; Mid-Flight Detonation 3.6 / 0.4 |
| Catabolyst | Partial Reload Explosion 5 / 0.5; Reload From Empty Explosion 7 / 0.5 |
| Cedo, Cedo Prime | Glaive Radial Attack 6 / 0 |
| Coda Catabolyst | Partial Reload Explosion 3 / 0.5; Reload From Empty Explosion 5 / 0.5 |
| Coda Pox | Poison Cloud 2.8 / 0 (5 s) |
| Coda Sporothrix | AoE 2 / 0.1 |
| Coda Tysis, Tysis | Corrosive DoT – / – (2 s) |
| Corecracker | Alt-Fire Radial Attack 4 / 0 |
| Corinth | Air Burst Explosion 9.4 / 0.9 |
| Corinth Prime | Air Burst Explosion 9.8 / 0.9 |
| Cortege, Cortege (Atmosphere) | Radial Attack 4 / 0.3 |
| Cryotra | Cold Field 1.5 / 0.7 (5 s) |
| Cyanex | Projectile Explosion 0.7 / 0.2 |
| Despair | Incarnon Form Radial Attack 4 / 0.2 |
| EFV-8 Mars | Alt-Fire AoE 3 / 0.8 |
| Enkaus | Alt-Fire Radial Attack 8 / 0.5 |
| Epitaph | Uncharged AoE 8 / 0.8 |
| Epitaph Prime | Uncharged AoE 10 / 0.8 |
| Evensong | Charged Radial Attack 4 / 0.7 |
| Ferrox | Radial Attack 3.6 / 0.4; Attraction Field 10 / – (30 s) |
| Gammacor, Synoid Gammacor | Incarnon Form Radial Attack 5 / 0.3 |
| Gaze (Primary) | Area of Effect 3 / 0 |
| Glory | Normal Attack 2 / 1; Alternate Fire 4 / – |
| Gorgon, Gorgon Wraith, Prisma Gorgon | Incarnon Form AoE 5 / 0.1 |
| Grattler, Grattler (Atmosphere), Kuva Grattler, Kuva Grattler (Atmosphere) | Explosion 9 / 0.7 |
| Grimoire | Normal Radial Attack 1 / 0.8; Active Radial Attack 6 / 0.8 |
| Helstrum | Explosion 3 / – |
| Javlok | Projectile Explosion 2.4 / 0.3; Spear Throw Explosion 6 / 0.6 |
| Komorex | 3.5x Zoom Radial Attack 3.6 / 0.4 |
| Kompressa | Explosion 2.4 / 0.2 |
| Kompressa Prime | Explosion 2.8 / 0.2 |
| Kulstar | Rocket Explosion 3.9 / 0.4; Cluster Bomb Explosion 3.9 / 0.4 |
| Kuva Ayanga | Explosion 9 / 0.3 |
| Kuva Ayanga (Atmosphere) | Explosion 6 / 0.5 |
| Kuva Bramma | Radial Attack 8.3 / 0.9; Cluster Bomb Explosion 3.5 / 0.5 |
| Kuva Chakkhurr | Explosion 2.9 / 0.3 |
| Kuva Ogris | Rocket Explosion 7.9 / 0.8 |
| Kuva Seer | Explosion 2.3 / 0.3 |
| Kuva Tonkor, Tonkor | Grenade Explosion 7 / 0.7 |
| Kuva Zarr | Cannon Mode Explosion 7 / 0.7; Cannon Mode Cluster Bomb Explosion 3 / 0.1 |
| Laetum | Auto Radial Attack 2 / 0.2 |
| Larkspur, Larkspur (Atmosphere), Larkspur Prime, Larkspur Prime (Atmosphere) | Explosion 9.6 / 0.6 |
| Latron, Latron Prime, Latron Wraith, Mk1-Strun, Strun, Strun Prime, Strun Wraith | Incarnon Form AoE 4 / 0.2 |
| Lenz, Prisma Lenz | Initial Blast 7.2 / 0.7; Bubble Collapse 7.2 / 0.7 |
| Mausolon | Auto Radial Attack 1.8 / 0.1; Charged Shot Explosion 8 / 0.4 |
| Mausolon (Atmosphere) | Auto Radial Attack 1.8 / 0.2; Charged Shot Explosion 8 / – |
| Miter | Incarnon Form Radial Attack 3 / 0.2 |
| Morgha | Auto Burst Explosion 3 / 0.3; Charged Shot Explosion 20 / 0.6 |
| Morgha (Atmosphere) | Radial Attack 3 / 0.3; Charged Shot Explosion 12 / 0.6 |
| Multron | Radial Attack 3.5 / 0.5 |
| Mutalist Cernos | Toxin Cloud 2.5 / 0 (10 s) |
| Mutalist Quanta | Orb Explosion 4.4 / 0.5; Infested Orb 2 / 0 (9 s) |
| Neutralizer | Cryo Grenade 10 / – |
| Ogris | Rocket Explosion 7.1 / 0.8 |
| Onos | Incarnon Form Charge Radial Attack 3 / 0.3 |
| Opticor | Charged Shot AoE 6 / 0.6; Quick Shot AoE 6 / 0.6 |
| Opticor Vandal | Charged Shot AoE 4.6 / 0.6; Quick Shot AoE 4.6 / 0.6 |
| Panthera Prime | Radial Attack 1.6 / 0.2 |
| Paracyst | Infested Harpoon Contact – / – (5 s) |
| Phantasma, Phantasma Prime | Plasma Bomb Explosion 4.8 / 0.5; Cluster Bombs Explosion 2 / – |
| Pox | Poison Cloud 2.5 / 0 (5 s) |
| Proboscis Cernos | Appendages 9 / 0; Charged Shot Explosion 7 / 0.5 |
| Quanta, Quanta Vandal, Tenet Quanta | Cube Explosion 0.5 / 0; Cube (shot by player) 6 / 0 |
| Riot-848 | Radial Attack 1.5 / 0.5 |
| Scourge | Explosion 1.7 / 0.3; Spear Throw Explosion 7 / 0.6 |
| Scourge Prime | Explosion 1.7 / 0.3; Spear Explosion 7 / 0.6 |
| Scyotid | Semi – / – |
| Secura Penta | Grenade Detonation 6 / 0.6 |
| Sepulcrum | Radial Attack 1.6 / 0.2; Lock-On Radial Attack 3 / 0.2 |
| Shedu | Radial Attack 6.6 / 0.6 |
| Simulor | Orb Merging Damage 4 / –; Orb Explosion 5 / 0.6 |
| Sonicor | Explosion 5 / – |
| Sporelacer (Primary) | Explosion 2.1 / 0.2 |
| Sporelacer (Secondary) | Explosion 4.7 / 0.5; Bomblet Explosion 2.1 / 0.8 |
| Sporothrix | AoE 1.7 / 0.1 |
| Stahlta | Alt-Fire AoE 7.2 / 0.7 |
| Staticor | Uncharged Explosion 2.4 / 0.3; Fully Charged Explosion 9.6 / 0.9 |
| Stinger | Toxin Embed – / – (3 s) |
| Stug | Blob Embed 2 / 1; Blob Explosion 0.3 / 0.3; Incarnon Form Blob Embed 2 / 1; Incarnon Form Blob Explosion 0.3 / 0.3; Incarnon Form Bounce Explosion 1.5 / 0 |
| Synoid Simulor | Orb Merging Damage 4 / 0; Orb Explosion 5 / 1; Fully Stacked Orb Singularity 5 / 0 (20 s) |
| Talons | Mid-Flight Detonation 4 / 0.5; Embedded Detonation 4 / 0.5 |
| Tenet Envoy | Rocket Explosion 8 / 0.8 |
| Tenet Ferrox | Radial Attack 4 / 0.3; Attraction Field 10 / – (30 s) |
| Tenet Plinx | Alt-Fire AoE 6 / 0.4 |
| Tenet Spirex | Explosion 2 / 0.2 |
| Tenet Tetra | Grenade AoE 8 / 0.6 |
| Tombfinger (Primary) | Quick Shot Explosion 1.7 / 0.25; Charged Shot Explosion 6.2 / 0.7 |
| Tombfinger (Secondary) | Explosion 1.9 / 0.3 |
| Torid | Poison Cloud 3 / 1 (10 s) |
| Trumna, Trumna Prime | Auto AoE 1.6 / 0.15; Grenade Bounce AoE 6 / 0.4 |
| Vectis, Vectis Prime | Incarnon Form Headshot AoE 6.7 / 0; Incarnon Form Embed AoE 0.15 / 0 |
| Vulcax | Radial Attack 5 / 0.5 |
| Zakti | Gas Cloud 3.5 / 0 |
| Zakti Prime | Gas Cloud 3.8 / 0 |
| Zarr | Cannon Mode Explosion 4.9 / 0.5; Cannon Mode Cluster Bomb Explosion 3 / 0.9 |
| Zhuge Prime | Arrow Explosion 2.6 / 0.3 |
| Zylok, Zylok Prime | Incarnon Form Radial Attack 6 / 0.6 |
| Zymos | Radial Attack 3.3 / 0.3; Headshot Explosion 3.3 / 0.3; Homing Spore Explosion 3.3 / 0.3 |

Melee: 243 of 243 slams have a reduction of 0.5 and 243 of 243 heavy slams 0.3. Others: glaive recall explosions 0; bounce explosions 0.4 (Cerata 0.3, Pathocyst pair 0.5, Xoris 0.7); Vitrica "Glass Explosion" 6 m / 0.9; Argo & Vel 3 m / 0.4; Edun 4 m / 0.3; Korumm 10 m / 0; Zenistar disc 4 m / 0 (aura and explosion); Sigma & Octantis throw 4 m / 1; Vinquibus gunshot 4 m / 0.3; Incarnon projectiles: Ack & Brunt 5 m / 0.3, Hate 3 m / 0.3, Okina pair 4 m / 0, Ceramic Dagger 4 m / 0.3. Recall explosions 4 to 9 m.

- Verification: corrected (2026-12-29): rebuilt by an own script from the cached modules. 217 attacks have `ShotType` "AoE", 209 of them on the 152 weapons listed here, the other 13 of the 222 rows carry another or no type. 210 rows agree; the 12 Arbucep values were wrong, and three area attacks typed "Projectile" were missing (Castanas pair, Mutalist Quanta; now in). Slams: 243 and 243, no
  difference; the melee list lacked the six entries after "Sigma & Octantis".

### 7.2 Punch-through in metres

`M:PunchThrough`, "Normal Attack" where nothing is said.

| m | Weapons |
|---|---|
| 0.2 | Akjagara Prime; Kuva Karak |
| 0.3 | Kuva Hek (Alt-Fire) |
| 0.4 | Lato (Incarnon Form) |
| 0.5 | Cyanex (Burst Mode); Exergis; Flux Rifle; Gotva Prime; Kuva Brakk; Kuva Quartakk (Burst-Fire While Aiming); Quartakk (Burst-Fire); Quellor (Auto); Spectra; Spectra Vandal |
| 0.6 | Boltor (Incarnon Form); Convectrix (Alt-Fire, Normal Attack); Telos Boltor (Incarnon Form) |
| 0.8 | Cedo; Cedo Prime; Lato Vandal (Incarnon Form); Soma (Incarnon Form); Strun Prime |
| 0.9 | Catabolyst (Primary); Coda Catabolyst (Primary) |
| 1 | Aeolak; Artemis Bow (Base Charged Shot, Base Uncharged Shot); Artemis Bow Prime (Base Charged Shot, Base Uncharged Shot); Ballistica Prime (Charged Shot); Cerata (Charged Throw); Cernos (Charged Shot); Cernos Prime (Charged Horizontal/Vertical Shot); Cycron; Enkaus (Alt-Fire, Alt-Fire Radial Attack); Falcor (Charged Throw); Gaze (Secondary); Glaive (Charged Throw); Glaive Prime (Charged Throw); Halikar (Charged Throw); Halikar Wraith (Charged Throw); Kestrel (Charged Throw); Kestrel Prime (Charged Throw); Lato Prime (Incarnon Form); Mutalist Cernos (Charged Shot); Opticor (Charged Shot); Opticor Vandal (Charged Shot); Perigale; Perigale Prime; Rakta Cernos (Charged Shot); Redeemer (Ranged Attack); Redeemer Prime (Ranged Attack); Rubico; Rubico Prime; Stradavar Prime (Semi-Auto Mode); Tenet Cycron; Tenet Diplos; Tenora (Charged Attack); Tenora Prime (Charged Attack); Vectis; Vectis Prime; Vermisplicer (Secondary); Vulkar; Vulkar Wraith |
| 1.1 | Purgator 1 |
| 1.2 | Coda Synapse; Dual Decurion; Dual Decurion (Atmosphere); Imperator (Atmosphere); Imperator Vandal (Atmosphere); Phaedra (Atmosphere); Prisma Dual Decurions; Prisma Dual Decurions (Atmosphere); Stahlta (Auto) |
| 1.3 | Arum Spinosa (First Heavy Attack - Toxic Spines, Second Heavy Attack - Toxic Spines); Vastilok (Ranged Attack) |
| 1.4 | Cantare; Corvas Prime (Atmosphere) (Charged Shot, Uncharged Shot); Lex (Incarnon Form); Lex Prime (Incarnon Form); Lizzie (Cold Wave, Corrosive Wave, Magnetic Wave, Viral Wave); Noctua (Active Attack); Nunchasa (Charged Shot) |
| 1.5 | Cyngas (Atmosphere); Drakgoon (Uncharged Shot); Ferrox (Charged Shot); Kohm (Fully Spooled, Single Pellet); Kohmak (Single Pellet); Kuva Drakgoon (Charged Shot); Kuva Kohm (Fully Spooled, Single Pellet); Lanka (Partially Charged Shot); Tenet Ferrox (Charged Shot); Twin Kohmak (Single Pellet); Vulklok |
| 1.6 | Kuva Zarr (Barrage Mode); Scyotid (Auto); Zarr (Barrage Mode) |
| 1.9 | Coda Bubonico (Auto) |
| 2 | Athodai (Alt-Fire); Athodai Prime (Alt-Fire); Battacor (Secondary Fire); Drakgoon (Charged Shot); Epitaph (Charged Shot); Epitaph Prime (Charged Shot); Higasa (Charged Shot); Mk1-Paris (Charged Shot); Nunchasa (Alt-Fire); Paris (Charged Shot); Quassus (First Heavy Attack - Ethereal Daggers, Second Heavy Attack - Ethereal Daggers); Quassus Prime (First Heavy Attack - Ethereal Daggers, Second Heavy Attack - Ethereal Daggers); Vulcax (Impact) |
| 2.4 | Corvas (Atmosphere) (Charged Shot, Uncharged Shot); Mandonel (Charge); Mandonel (Atmosphere) (Charge) |
| 2.5 | Dread (Charged Shot); Miter (Charged Shot); Neutralizer; Snipetron |
| 3 | Daikyu (Charged Shot); Daikyu Prime (Charged Shot, Quick Shot); Dera (Incarnon Form); Dera Vandal (Incarnon Form); Paris Prime (Charged Shot); Phenmor (Incarnon Form); Snipetron Vandal |
| 5 | Lanka (Charged Shot); Onos (Incarnon Form Held Damage); Velocitus (Charged Shot); Velocitus (Atmosphere) (Charged Shot, Uncharged Shot) |
| 99999 | Zenith (Semi-Auto Mode) |
| ∞ | Fluctus; Fluctus (Atmosphere) |

**Infinite through bodies** (`W:Punch_Through`; the data has no field for it): Alternox pair primary fire, Arca Plasmor pair, Catchmoon (both), Cinta perfect shot, Coda Bassocyst, Dread and Paris Incarnon, Exergis, Felarx, Fulmin pair semi-auto, Ignis pair, Lanka, Nataruk charged and perfect, Nunchasa
alternate fire, Phantasma pair primary, Purgator 1, Quellor alternate fire, Steflos pair, Athodai pair alternate fire, Ballistica and Lex Incarnon, Cyanex alternate fire, Grimoire and Noctua alternate fire, glaives' charged throws (Cerata, Falcor, Glaive, Halikar, Kestrel), Coda Caustacyst wave, Corufell pair, Destreza Incarnon,
Nepheri, Stropha, Syam, Tenet Agendus, Verdilac, Cortege, Corvas pair on foot, Grattler pair, Mandonel, Velocitus, Vulklok.

**Page and data disagree.** On the page only: Bubonico primary 1.9 m (data 0; Coda Bubonico has 1.9), Cinta charged 2.0, Komorex first zoom 2.0, Nagantaka with Garuda 1.0, Innodem 21, Sarpa 1.0, Multron 0.1, Exalted Blade waves 40, Desert Wind 20. Different values: Fluctus 275 m (data ∞), Prisma Dual Decurions 1.4 (data 1.2). In the data only: Artemis Bow pair (page lists the ability weapon under another name), Arum Spinosa 1.3, Quassus pair 2.0,
secondary Gaze and Vermisplicer (named by another title), glaives 1.0 (page: infinite).

- Verification: corrected (2026-12-29): rebuilt by script: 127 weapons with punch-through in the data (without the amp Pencha), all values and attack names agree. The infinite list agrees with all entries of the page. The comparison of page and data lacked four entries, now added. `W:Bubonico` states 1.9 m twice (infobox override and notes): the page wins, 1.9.

### 7.3 Follow-through: records that differ from the class table of `W:Melee`

| Weapon | Data | Class value | Remark |
|---|---|---|---|
| Landslide Fists, Shadow Clones, Shattered Lash, Whipclaw (and Primes) | 0.5 | 1.0 (Exalted) | the other 13 exalted records have 1.0 |
| Sun & Moon | 0.55 | 0.6 (Dual Nikanas) | |
| Vinquibus (melee) | 0.4 | 0.5 (Bayonet) | |
| Volnus, Volnus Prime | 0.6 | 0.4 (Hammer) | page: 0.6, but 0.4 with a stance |

All others follow the class: 0.4 hammers, heavy scythes; 0.5 blade and whip, dual swords, gunblades, nunchaku, staves, whips; 0.6 heavy blades, polearms, scythes, swords, sword and shield, tonfas; 0.7 glaives, machetes, nikanas, rapiers, two-handed nikanas, warfans; 0.8 claws, dual daggers; 0.9 daggers, fists, sparring;
1.0 assault saws. For the four rows with one weapon value against a class value, the weapon's own value wins (R-F (b)).

- Verification: confirmed (2026-12-29): rebuilt by script over 253 records: exactly these 12 differ (8 exalted, Sun & Moon, Vinquibus, the Volnus pair); the class table read at `W:Melee`.

---

## 8. What a multi-target mode needs

- Verification: corrected (2026-12-29): this section is a design proposal; its rules were checked in sections 5 to 7. The default layout and "3 enemies per swing" have no source and need the owner's or manager's decision. Added in 8.4: shared damage (5.3), the distance loss of the waves, the hit count of melee copies, Neutralizer's loss.

### 8.1 Inputs

| Input | Values | Default | Used by |
|---|---|---|---|
| N, number of enemies | 1 … 20 | **1** (nothing changes) | all |
| Layout | `stacked` (all within every radius, d = 0) · `disc(ρ)` (even spread, radius ρ) · `line(s)` (spacing s along the shot) · `manual` (positions) | `disc(3 m)` | falloff, chains, 3 m and 5 m statuses |
| Body thickness | humanoid 0.5 m, quadruped 1.0 m, or number | from the enemy | punch-through |
| Enemies in the line of fire | 1 … N | 1; N for `line` | punch-through, chain starts |
| Enemies reached by a melee strike | 1 … N | min(N, 3) (my proposal, no source) | follow-through |
| The other enemies | same as the target, or a second scenario enemy | same | layers, factions |
| Aim point of area weapons | on the target, or centre of the group | on the target | Φ |
| Hit fraction on the others | 0 … 1 | 1 | bounces, homing, bomblets |
| Cover | on / off | off | effects that need line of sight |
| Killing order | all alive in the window (steady numbers) · kill as damage arrives | all alive | on-death effects, Blast on death, chain of kills |

The data build needs per attack: `body_punch_through_infinite` (from the page list), `chain {kind, count, range, factor}` (6.4), `ricochet {range, max}`, `bounces`, `needs_line_of_sight`, `loss_per_enemy` (0.2 for the waves) and per melee weapon `FollowThrough`. Radius, reduction, punch-through and follow-through are in the modules;
the others need a hand table of about 40 rows (6.4, 7.2).

### 8.2 Outputs

1. **Group DPS**: sum over all enemies, burst, sustained and window, split into direct, area, chain, DoT, detonation, spread and on-death damage.
2. **DPS on the aimed enemy inside the group**: it is higher than the single-target number for Electricity, Gas, Blast, chains with punch-through, combo and Fearsome Bonanza.
3. **DPS per other enemy** (mean, or a list for `manual`).
4. **Enemies hit per shot** and **enemies to break even**: from which N this build beats the one it is compared with. That answers "single-target or crowd build" in one number.
5. **Time to clear**: until the last of N is dead, and the time to kill of the first; with on-death effects only in the second killing order.
6. Statuses per enemy for the primary and for the others.

### 8.3 How the engine can do it cheaply

With `stacked` and `disc` the other enemies are alike, so two target timelines are enough (the aimed one and "one of the others"), each with multiplicity 1 and N − 1; Φ is the mean of 6.2. Radiating ticks arrive from (N − 1) like hosts. `line` and `manual` need one timeline per enemy.
For N = 1 every term vanishes and the result must equal today's single-target result: that is the first test vector. The mean of Φ is exact for damage, not for the time to kill (each enemy has its own Φ) nor for armor floors: a flagged approximation.

### 8.4 Formulas in one place

```text
direct, enemy j in line (0-based)   W_t                     j ≤ floor(PT/t_body), or infinite;  waves: W_t·0.8^j·Φ_w(d)·(life left > 0)
strike, n-th hit (copies count)     W_t·FT^(n−1)            not slams, slides (flagged), projectiles, area
ricochet k (Neutralizer)            W_t·0.8^k               other ricochets: W_t
shared damage (5.3)                 D_i + r·Σ_{j≠i} D_j     True or Shield Drain, no armor, no status, not on overguard (Collective Curse)
area child                          W_t·Φ(d_i)              C_i per 04 §2.9; own status roll
chain n                             W_t(Part = 1)·f^n  or  W_t(Part = 1)·f       from every enemy struck by the main beam
ELE, GAS tick on i                  Σ_hosts h with |x_i − x_h| ≤ r_h of tick_h    r_ELE = 3 m;  r_GAS = min(6, 3 + 0.3·(n_h − 1)) m
Blast detonation of host h on i     3·Σ_q H_q               |x_i − x_h| ≤ 5 m, no falloff
Part = 1 on chains, area, clouds unless a spot (Sonar) reaches them; every enemy side as in E-12 with its own state
```

---

## 9. Attacks the spec does not schedule

06 §9.1, §9.4 and EC-06-88 call these unsupported because "the data give no timing". The pages do.

| Attack | Rule from the page | Proposal |
|---|---|---|
| Quanta, Quanta Vandal, Tenet Quanta "Cube (shot by player)" (600 Blast, 6 m) | a cube bursts at 0.5 m on contact or 8 s after it stops (`W:Quanta` §Notes; the head of the page says 9 s); shot by any weapon or by another cube it uses the 6 m record. 10 ammo, 4 per second, no limit on the number | option on the alternate fire: `contact` (records 2 + 3: 100 + 150) or `detonated` (record 4: 600). One extra primary tick per volley sets it off |
| Alternox pair "Alt-Fire Damage over Time" | one pulse per second for 10 s in 6 m, then the explosion; one sphere at a time, a second trigger pull detonates it (`W:Alternox`) | E-6.25 with D_e 10, FireRate 1, `max_active` 1 (AC-82). The data has `EffectDuration` 10, so the general rule already fits |
| Simulor, Synoid Simulor | the orb's direct hit deals nothing; merging deals "Orb Merging Damage"; an orb value of 4 makes a singularity: 50 Magnetic every 0.25 s in 5 m, no crit, no status, 20 s, at most 3 at once (Synoid record 4; the plain Simulor has no such record); alternate fire detonates all orbs with a forced Electricity proc. `W:Synoid_Simulor`: each merge deals "typically 125 Magnetic damage in a 4m radius with 0% falloff"; two orbs of value 2 deal "150 damage in 5 meters"; at most 4 orbs; unmerged orbs live 1 s; at a multishot value of 5 or more orbs no longer stack. Spontaneous Singularity (+90 % damage, 18 % chance of a 5 s singularity instead of the explosion, no merging) is in no document | plan "4 orbs → 3 merges at 125 → singularity" for the Synoid; plain Simulor 100 per merge by its record, growth not given (tips say "~60 vs ~170"): UNVERIFIED |
| Azima turret | shoots the whole magazine in a cross shape for about 10 s, faster with fire rate, longer with ammo efficiency (cap 30 s), several at once, one per multishot; then "Turret Expiry" 75 Blast; no CO (tested, CO catalogue) | how many bullets of the rotating cross hit one enemy is geometry: T-41 hit fraction, UNVERIFIED |
| Bubonico pair alternate fire, "+9 s" | "Bonus is applied '''before''' other percentage sources of status duration" (`W:Bubonico`) | answers 03 OQ-318: D0 = base duration of the status + 9 s (15 s for a 6 s status such as Viral), × (1 + SD), for procs of the explosion; same sentence on `W:Coda_Bubonico` |
| Synth Charge on the "free" shots of Dual Toxocyst, Akmagnus Prime, Fusilai, Cantare (EC-06-77) | listed by `W:Synth_Charge` | not researched further; needs a flag "last shot stays last" |

- Verification: corrected (2026-12-29): the pages and module records read. Simulor's merge damage was called "not given in numbers"; `W:Synoid_Simulor` gives it. Bubonico's rule is general, not only for 6 s. Azima: "no CO" is in three versions of the CO list and on the CO page; its turret bullets are not pulled in by Magnetize. Quanta:
  "8 seconds after stopping" and "left alone for 9 seconds" both stand on the page; neither matters if cubes are shot. That a tick of the primary fire sets off a whole volley is an assumption (cubes within 6 m of each other do set each other off).

---

## 10. Findings

Severity as in the earlier rounds. None is critical: the default single-target number of a normal build stays right. "Confidence" is about the proposed rule.

| Id | Severity | Spec location | Finding and evidence | Proposed rule | Confidence |
|---|---|---|---|---|---|
| **R3-FL-01** | major | 00 §1.3, §3.3 (E-11), §3.4, §3.5; 01 §4.6, OQ-120, EC-01-56; 04 §5.3 (Energy Channel); 10 BP-08 | "No stage can express" a flat after the base bucket. The wiki orders the flats exactly, in four stages (2.1). BP-08 has two of them and no formula | E-11', E-12', E-13' of 2.2; BP-08 gets `after_elements` and `after_crit`; sources as in 2.3 | high for the stages; medium for the factors named in 2.4 |
| **R3-FL-02** | major | 04 §4 (events), 08 | Ballistic Battery, Volt's passive, Energy Channel and Avenging Truth fire once and must be refilled; a permanent bonus would be wrong by a factor of 37 and more | "one instance per discharge" and a rate input; Ballistic Battery's rate can be computed (36 instances of ≥ 200 damage, then the shot that carries it); report damage per discharge and the average | high |
| **R3-FL-03** | major | 04 §3.2 | Volt's flat skips four members of G: Primed Chamber, Charged Chamber, Synth Charge, Spring-Loaded Broadhead (tested list on the page). One scalar G for the whole hit cannot do that | separate factor G2 (2.2) | high |
| **R3-FL-04** | major | 04 §5.3, 07 | Avenging Truth is in no document. Up to thousands of flat damage on a heavy attack; page example ×1.86 | F1 on the next heavy attack; not × H_j, × M_h | high |
| **R3-FL-05** | minor | 00 §1.3; 01 OQ-120, EC-01-56 | Fragile Vanity is listed with the post-bucket flats; the page says base damage. Aegis Gale's base flat (15 % of maximum shields) is missing | both F0 (X); Aegis Gale: `500·Str + 0.15·Str·shields` | high; whether adding CO skips them as it skips the Incarnon flat: UNVERIFIED |
| **R3-FL-06** | major | 04 §5.11, EC-04-88; 01 §4.10 | Decrees are excluded as mode-specific, but Koumei can use 44 of them in every mission | catalogue rows of 3.2, class (u), under "Koumei" and "Duviri"; 9 of them have no bucket on the page and stay flagged | high for access; low for the starred buckets |
| **R3-FL-07** | major | 00 E-14; 04 §6 | Critical Frost and Salted Wound do not take elemental mods; E-14 would overstate them by Σq (3.4 times at +240 %) | `xh_base = no_elements` per source (3.3) | high; second faction factor open |
| **R3-FL-08** | major | 04 §5.11, EC-04-88 | The Iceblade of Narin blessing puts 3 Cold procs on every melee hit: Frozen after four hits, Melee Careen ×2.5, +1.0 crit multiplier, and it breaks Melee Duplicate | T-02 class (u) buff: +3 forced COL per melee instance, Blast detonation and Xata hit; Duplicate adds no damage | high |
| **R3-FL-09** | major | 04 §5.3; 06 §9 | Thunderbolt, Concealed Explosives and Entropy Spike have no row: 250 Blast by chance, also on the target. Concealed Explosives' own page says it fails on direct hits (bug) | child attack of 250 Blast, chance per projectile, only × (1 + F), no crit, no proc (stated for two; for Thunderbolt assumed); Concealed Explosives default 0 on a direct hit | high; medium for the bug and for Thunderbolt's crit and proc |
| **R3-FL-10** | minor | 04 §5.3, 09 | Syndicate radial effects are nowhere, though 12 weapons have them built in | per weapon and augment: 1,000 damage and one proc at most every 30 s; default off, input "procs per minute" ≤ 2 | high |
| **R3-FL-11** | major | 04 §3.1 (AC-130) | Copies of the player's weapon have complete formulas on the wiki and can be worth +42 to +300 %. The spec holds them as a user factor, which would also scale the player's own hits | optional sources "clone", "specter": second evaluation of the same build with the changes of 5.1 (Duality: normal form only, never Incarnon); off by default, upper bound flag | high for Hall of Mirrors and Duality; low for the twin's 0.5 and 3 |
| **R3-FL-12** | major | 04 §5.7 (Magnetize) | Only the ×2 vulnerability is modelled. The field also stores 25 % of each bullet's damage and deals the store every second: +188 % of non-crit direct damage over 15 s of fire | lingering source: store S(t) = 0.25·Σ non-crit damage of redirected shots; tick 0.5·S every 0.5 s, MAG, falloff to 0.5; explosive weapons 0 | medium: "in full per second" read literally; test T7 |
| **R3-FL-13** | major | 00 §1.3, CD-11; 02 §6; 08 | There is no multi-target mode, and the formulas are scattered: chains, ricochet, body thickness and infinite punch-through are recorded nowhere. This decides which weapon looks better | sections 6 and 8 | high for the formulas; the defaults of 8.1 are proposals |
| **R3-FL-14** | major | 03 §12 | In a group every host's Electricity and Gas ticks reach every enemy near it, so the total grows with N², and the aimed enemy takes N times its own DoT | 8.4 | medium (follows from stated rules, no test on a page) |
| **R3-FL-15** | minor | 03 §11 | The spec has the 3·ΣH rule and its three triggers (03 §11, EC-03-23) but does not evaluate them for other enemies. A neighbour takes ten times the host's part | evaluate 03 §11 in the multi-target mode; 6.6 | high |
| **R3-FL-16** | major | 06 EC-06-64 | Twelve chaining weapons have factors 0.2 to 0.8 and two chain kinds; none is in the spec. With punch-through the chains hit the first target again (not on the primary Vermisplicer) | table 6.4 as attack data | high |
| **R3-FL-17** | minor | 07 L1289, EC-07-57 | Follow-through: the page contradicts itself on slides; 12 records differ from its class table; Gauss's 1.0 is new (page edit 2026-12-07) | weapon record wins; slides without loss, flagged; Gauss row | high; slides medium |
| **R3-FL-18** | minor | – | Punch-through as a number of enemies has no rule | `1 + floor(PT/0.5)` humanoid, `/1.0` quadruped | medium (derived from the page's tests) |
| **R3-FL-19** | minor | 04 §5.3, §5.4 (EC-04-89) | Spread and on-death effects are named, mostly without formulas (only Secondary Irradiate has its share and radius, 04 §5.4 and 09); Explosive Demise is Conclave only | tables of 6.6 | high |
| **R3-FL-20** | minor | 06 §9.1, §9.4, EC-06-88; 03 OQ-318, EC-03-56 | Quanta cubes and Alternox pulses can be scheduled; Bubonico's +9 s goes before the percentages, so D0 = base + 9 s (15 s for Viral); the Synoid Simulor's merges and singularity have numbers | section 9 | high; plain Simulor and Azima low |
| **R3-FL-21** | minor | 02 E-10 | Majestic Strike adds 1 to multishot after mods; E-10 has no absolute term. On strikes the second hit carries follow-through | projectiles: `MS = max(1, MS0·(1 + ΣMS)) + ΣMS_abs`; strikes: one more copy at FT, by the model of AC-45 | high |
| **R3-FL-22** (added by verifier) | major | 04 §5.6, §5.7; register AC-54 | Collective Curse (Kullervo) and Catenach (Uriel) pass on up to 100 % of every hit to all linked enemies, past armor. The effect is larger than chains or punch-through (5 enemies: ×5, with an area weapon ×25) and is in no document | 5.3 and the "shared damage" line of 8.4; input: ability active, enemies linked | high for the rules as stated; the damage type and the overguard exception of Catenach are not stated |

**Verification of the findings** (2026-12-29)

- R3-FL-01 – Verification: confirmed (2026-12-29): the order of the flats on `W:Calculating_Bonuses`; 00 §1.3, 01 OQ-120 and EC-01-56, 04 §5.3 and BP-08 read: two values, no formula.
- R3-FL-02 – Verification: corrected (2026-12-29): "one hit" stated on the three pages; cycle 37 instead of 36 hits. For Avenging Truth "next heavy attack" is stated, "one hit of it" is not.
- R3-FL-03 – Verification: confirmed (2026-12-29): the four exclusions and Longbow Sharpshot stand on `W:Volt/Abilities/Passive`, last edited 2025-11-21, before Updates 44 and 45.
- R3-FL-04 – Verification: confirmed (2026-12-29): example recomputed (×1.858); no hit for "Avenging" in `docs/`. The page's numbers date from 2021 (value 1,590 still right today).
- R3-FL-05 – Verification: confirmed (2026-12-29): both pages read; 00 §1.3 names Fragile Vanity among additions "after the base bucket". No hit for Aegis Gale in `docs/`; the Balefire rows of 01, 04 and 06 cover the other two fires.
- R3-FL-06 – Verification: confirmed (2026-12-29): counts by script. Outside Duviri the decrees come at random, so the default is none.
- R3-FL-07 – Verification: confirmed (2026-12-29): `W:Decree` read; E-14 takes H_w with elements.
- R3-FL-08 – Verification: confirmed (2026-12-29): `W:Yuvan_Peak`; no freeze on bosses and through overguard.
- R3-FL-09 – Verification: corrected (2026-12-29): Thunderbolt's page does not say "no crit, no proc". Found independently in `round3-augments.md` (R3-AU-03) with the same reservation.
- R3-FL-10 – Verification: confirmed (2026-12-29): page and 12 module records; no row in `docs/`. Also R3-AU-24.
- R3-FL-11 – Verification: corrected (2026-12-29): AC-130 read; gains recomputed; Duality cannot use Incarnon forms. Also R3-AU-17.
- R3-FL-12 – Verification: confirmed (2026-12-29): 04 §5.7 has only the ×2.0. The page's explosion example shows that the store is not used up; the size of a tick stays open (T7).
- R3-FL-13 – Verification: confirmed (2026-12-29): 00 §1.3 and CD-11 exclude it; no hit for ricochet, chain factors, body thickness or infinite body punch-through in 00 to 10. Follow-through, Blast, wave loss and radius already are there as stored formulas or data.
- R3-FL-14 – Verification: confirmed (2026-12-29): as an inference; 03 §12 has the rules for one host only.
- R3-FL-15 – Verification: corrected (2026-12-29): the spec does have the triggers; see "Refuted".
- R3-FL-16 – Verification: corrected (2026-12-29): 12 rows read; exception for the primary Vermisplicer.
- R3-FL-17 – Verification: corrected (2026-12-29): 12 records by script; Gauss's line added to the page on 2026-12-07; the default for slides stands for a better reason (6.5). 07 already has the exceptions of Volnus, Magistar, Nami Solo, Dorrclave and Ironbride.
- R3-FL-18 – Verification: confirmed (2026-12-29): fits all entries of the page's tables; "average data".
- R3-FL-19 – Verification: corrected (2026-12-29): 04 and 09 do hold the share and radius of Secondary Irradiate; Explosive Demise is a Conclave mod (`{{PvPItem}}`, `M:Conclave` true).
- R3-FL-20 – Verification: corrected (2026-12-29): general form of Bubonico's rule; numbers for the Synoid Simulor.
- R3-FL-21 – Verification: corrected (2026-12-29): the strike copy is worth FT, not 1.
- R3-FL-22 – Verification: added by the verifier (2026-12-29) from the four pages; not checked by anyone else.

---

## 11. In-game tests

Simulacrum, level 30, unarmored target without shields, no Steel Path, unless stated. Pick a weapon without crits or note only white numbers.

| Id | Question | Setup | Reading A / reading B |
|---|---|---|---|
| **T1** (01, 02) | Do Eclipse and other G_F members multiply Ballistic Battery's flat? | Mesa with Eclipse from the Helminth (+30 %): one full charge with and without Eclipse, then the same shot without a charge; subtract. Repeat with a falloff weapon at maximum falloff | the added part is 5,000·Σq·1.3 / 5,000·Σq |
| **T2** (01) | Is the flat in the CO base? | Secondary Shiver or Galvanized Shot on an adding pistol, enemy with 1 status, with and without a full charge | difference between the two = 5,000·Σq either way if not; larger if the CO also multiplies the flat |
| **T3** (01) | Does Energy Channel take faction, combo and headshots? | melee of known damage, 200 stored, once with Smite against its faction, once at 12× heavy, once on the head | extra = 200·Σq in all cases / 200·Σq·(1 + F), ·12, ·3 |
| **T4** (01) | Volt's 1,000: quantized, and does it change the status roll? | Volt, weapon with 100 % status chance and only Impact, 1,000 charged, 50 single shots | 0 Electricity procs / mostly Electricity procs; the yellow total also shows whether exactly 1,000 is added |
| **T5** (07) | Second faction factor on Critical Frost | Koumei, crit weapon, Primed Bane | extra hit ratio 1.55 / 2.40 |
| **T6** (09) | Does Concealed Explosives fire on a direct hit? | Hikou Prime, rank 3, 50 hits on one enemy | no 250 numbers / about 40 |
| **T7** (12) | Magnetize: is the whole store dealt every second? | Mag, 100 % Strength, one single shot of 1,000 non-crit damage into the field, then stop | 125 every half second for the rest of the field / a sum of 250 |
| **T8** (14) | Do Electricity ticks from several hosts add up? | two enemies within 3 m, Electricity weapon with 100 % status, one proc on each | each takes two ticks (or one doubled number) per second / one |
| **T9** (17) | Follow-through on slides | Skana (0.6), slide through two enemies | same number / ×0.6 on the second |
| **T10** (17) | Does follow-through cut the proc of the second enemy? | Slash weapon, forced Bleed, two enemies | second Bleed ×0.6 / equal |
| **T11** (18) | Damage behind a pierced enemy | rifle with Metal Auger, two enemies in line | equal / lower |
| **T12** (11) | Twin's multiplier on a marked target | Wukong with a gun of known damage | ×3 / ×1.5 |
| **T13** (09, added by verifier) | Can Thunderbolt's explosion crit or give a Blast proc? | Attica with full crit chance, 50 shots at the floor next to an enemy | only 250 / also 250 × CDM, or Blast icons |

- Verification: corrected (2026-12-29): expected values recomputed (T5: 1.55 and 2.40; T7: 125 per half second). Two cautions: in T7 the magnetized target also takes the ×2 vulnerability, so read the number on a second enemy in the centre of the field, or expect double; in T1 the subsumed Eclipse is +30 % at 100 % Strength (`W:Eclipse`). Added T13.

---

## 12. Open points

1. Whether Eclipse, Vauban's passive, Mecha Empowered and Navigator multiply F1 and F2 flats (T1; `W:Azima` says Navigator does not reach its disc, `W:Coda_Bassocyst` says both Ballistic Battery and Navigator reach one mite).
2. The bucket of Deadly Momentum, Between the Eyes, Kexat's Pounce, Duelist's Advantage, Consuming Rage, Critical Roll, Rising Agony, Mercurial Bent and Good Governance: no page names it.
3. Storm Caller: whether the bonus lasts, adds up over several reloads, or has a cap.
4. Avenging Truth: a cap and the number of heavy hits that get the bonus.
5. Whether the enemies around an Electricity or Gas host count as having the status for Condition Overload.
6. Crit rolls per enemy for area and pierced hits (no effect on averages).
7. Persistent Attrition: cap and duration. Venomous Touch: whether it is an extra hit.
8. The number of times an infinite-punch-through pellet hits one enemy inside a Magnetize or Void bubble (known only for the Tetras with Kinetic Ricochet: 6).
9. Growth of the **plain** Simulor's damage per merge (the Synoid's is known, section 9); hits of the Azima turret on one enemy.
10. Closed: Bubonico has 1.9 m of punch-through (its page states it twice; the module's 0 loses to the page).
11. Whether the Drifter's Deadly Decrees bonus works outside Duviri with Koumei's decrees.
12. Other abilities that take weapon damage into a store (for example Absorb, Vex Armor, Shatter Shield) raise ability damage or a buff that 04 already has; I did not search all warframes for a second Magnetize. (Verifier: a text search over all cached ability pages for shared, spread or stored weapon damage found the four of 5.3 and nothing else that stores it.)
13. (added by verifier) Whether Catenach's shared damage ignores armor and overguard; whether Collective Curse takes the damage before or after the first target's own mitigation; follow-through of zaws.

- Verification: corrected (2026-12-29): points 8, 9, 10 and 12 updated, 13 added; the others remain open: no cached page answers them.

---

## 13. Refuted during verification

- "Melee Influence: not glaives, slam secondaries" (6.6). The page says that thrown weapons "greatly benefit" and lists Xoris, Falcor and many slams among its triggers. "Does not work with Glaive" belongs to projectiles that pass through Electric Shield.
- "Ricochet: 1; full stats" as a general rule (6.1). Neutralizer loses 20 % per ricochet.
- "Explosions on death: none can crit" (6.6) as a statement of the pages. Only two pages say it.
- Health parts of all explosions on death ignore the Steel Path factor (6.6). Stated only for Acid Shells.
- "Arbucep radial attacks 4 m, reduction 1" and "in all of them the radius equals the falloff's end" (7.1). The 12 records carry the distance falloff of the shot.
- "Merge growth of the damage is not given in numbers" (9) for the Synoid Simulor. The page gives 125 and 150.
- R3-FL-15, "the spec has the 3·ΣH rule, but not its triggers": 03 §11 lists the cap, death with a live stack and the killing blow with a proc.
- Static Discharge (mod) "no row": 09 has its rank formula.
- "No crit, no proc" for Thunderbolt (R3-FL-09): the page is silent.
- Average gain of Ballistic Battery over 36 hits (2.4): the cycle has 37.
- Majestic Strike as a full second hit on strikes (3.2, R3-FL-21): the second hit is worth the follow-through value.

## 14. Verification

One pass on 2026-12-29 by a second agent; nothing was tested in the game.

**Rebuilt by script** (own Lua loader over the cached modules, own parsers of the wiki pages)

| What | Rows | Differed |
|---|---|---|
| Area attacks of guns (7.1) | 222 | 12 wrong (Arbucep), 3 missing |
| Slams and other melee area attacks (7.1) | 486 slams | 0; 6 entries missing |
| Punch-through (7.2) against data | 127 weapons | 0 |
| Punch-through, page against data | 120 weapons on the page | 4 missing from the comparison |
| Infinite body punch-through | all entries of 5 tabs | 0 |
| Follow-through (7.3) | 253 records | 0 |
| Syndicate weapons (4) | 12 | 0 |
| Decree counts (3.1) | 61 + 9 | 0 |
| Punch-through formula against the page's tables | 5 mod rows, 2 body types, Butcher test | 0 |

**Recomputed:** the worked example, Avenging Truth, fill rates and gains of Ballistic Battery, 13 clone gains, Magnetize, chain and follow-through sums, disc means (also simulated), Blast ratios, Melee Influence, test values. One difference (the 37-hit cycle).

**Read by hand:** the pages named in the findings and tables (long pages by the section or the lines that name the subject); the page histories of Volt's passive, Ballistic Battery, Energy Channel, Avenging Truth, Magnetize, Tornado, Miter and Melee; the spec sections and register rows named in the findings (AC-30, AC-45, AC-50, AC-54, AC-74, AC-82, AC-84, AC-99, AC-100, AC-130).

**Verdicts on the 21 findings:** 12 confirmed (01, 03, 04, 05, 06, 07, 08, 10, 12, 13, 14, 18), 9 corrected (02, 09, 11, 15, 16, 17, 19, 20, 21), none refuted as a whole; one added (22).

**Could not be checked**

- Every bucket marked `*`, every "UNVERIFIED" and every "inferred": no page answers them.
- The two linked videos (Butchers, Kuva Nukor): only the text that cites them was read.
- The statement in section 1 that only two of the four pages edited on 2026-12-29 changed in substance: for `W:Area_of_Effect` and `W:Continuous_Weapon` confirmed from the edits, for the other two only the edit comments were read.
- Mechanics that no cached page describes. The search for further shared-damage or flat-damage sources is a text search and can miss unusual wording.
