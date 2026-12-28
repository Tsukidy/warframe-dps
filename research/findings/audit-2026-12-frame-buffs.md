Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: warframe-side and external buffs

## 1. Scope and method

**Read in the spec.** `04` §3, §4.1-§4.4, §5.5-§5.13, §6, §7, §10 and its open questions; `00` §1.2-§1.3, §3.4-§3.6, §6.1-§6.3; the parts of `01`, `02`, `03` (§7.1), `07` and `09` (E-9.32, E-9.40) that grep showed to own a buff. Line numbers are those of the working tree on 2026-12-28.

**Completeness search.** I parsed `Module:Ability/data` (344 current abilities), `Module:Mods/data` (227 records with `IsAbilityAugment = true`, 43 auras, all warframe mods) and `Module:Arcane/data` (71 warframe arcanes, 23 operator arcanes, 5 Tektolyst records). I fetched the wiki page of nearly all of them, plus every available `<Frame>/Abilities/Passive` page, into the shared cache (`/` in a page name becomes `__` in the file name). Then I listed every name that does not occur anywhere in `docs/mechanics/`, filtered those pages and descriptions by keywords (weapon damage, crit, status, multishot, fire rate, reload, Strength, vulnerability), and read the hits. "Not in the spec" below means: `grep` of the name over all of `docs/mechanics/*.md` returned nothing, unless stated otherwise.

**Correctness.** For the buffs in `04` §5.5-§5.11 I compared values, Strength scaling and stacking statements with the current pages.

**Citation keys.** `W:Page` = wiki page (raw text, cached 2026-12-28), with the section named. `MD`, `AD`, `RD` = `Module:Mods/data`, `Module:Ability/data`, `Module:Arcane/data`. `U45` = `W:Update_45:_Tau` (patch notes). `[Str]`, `[Dur]` in quotes stand for the page's Ability Strength and Ability Duration icons.

**Not covered.** The weapon-side parts of U45 (Tau, Bind, Marrow and Rend damage, IPS mod rework, weapon arcanes, weapon mods): other audits own them. Decrees, Railjack and Archwing abilities, Necramech abilities, ability damage. Missing pages are listed in §6. No in-game test was possible; every number is from a page, a module, or a calculation shown here.

## 2. Findings

### AUD-FB-01 The baseline predates Update 45 (new warframe, aura, arcanes, augments and fixes)
- Severity: major
- Kind: outdated
- Spec location: `00` §1.1 (line 89); consequences in `04` §5.5-§5.8
- Spec says: "The spec targets Warframe Hotfix 44.1.4 / 44.1.4.1".
- Evidence: `U45` intro: "released on December 9, 2026"; its newest entry is "Tau: Hotfix 45.0.5 + 5.1", December 17, 2026. Frame-side items introduced or changed there and absent from the spec:

| Item | What it changes | Handled in |
|---|---|---|
| Brysko (Blood Gambit, Takedown, Corecracker) | multishot, damage echo, exalted secondary | FB-04, FB-06, FB-17 |
| Arcane Thermodynamic, Elemental Focus (aura) | weapon Heat and Cold, weapon status chance | FB-05 |
| Blazing Glory (Jade), Undying Rampage (Inaros) | melee Heat, melee damage | FB-04 |
| "Fixed Mecha Empowered not counting toward the Mecha Set Bonus." | set count | FB-23 |
| "Fixed Garuda's Talons not benefitting from Elemental Augment mod buffs." | scope of the six elemental augments | FB-24 |
| Arcane Rapport, Arcane Glacier | companion damage, ability damage only | out of scope (`00` §1.3) |

- Proposed correction: move the baseline to 45.0.5.1 and add the rows named in the last column.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Update_45:_Tau` gives December 9, 2026 and Hotfix 45.0.5 + 5.1 (December 17); all listed items and both "Fixed …" lines are there; `00` §1.1 still says 44.1.4.

### AUD-FB-02 `T-33 = derive` cannot derive Strength: no Strength mod is in the catalogue
- Severity: major (in `derive` mode every Strength-scaled exalted weapon and buff gets the wrong Strength; the default mode is `manual`, where the user types the total)
- Kind: gap
- Spec location: `04` §4.4 (lines 1111-1147, "Strength sources are additive" at 1135); `00` §6.1 T-33
- Spec says: "`derive` takes 1 + the Strength sources of §5 in the build (additive), with Parasitic Link multiplicative."
- Evidence: §5 lists arcanes, two auras, one shard bonus, focus nodes and a few abilities as Strength sources. The Strength mods are not in §5: `Transient Fortitude`, `Archon Intensify`, `Umbral Intensify`'s value, `Blind Rage`, `Augur Secrets`, `Overextended` have no row; `Intensify` occurs only inside examples. Values from `MD` descriptions:

| Mod | Strength at max rank | Condition or scope |
|---|---|---|
| Intensify | +0.30 | – |
| Umbral Intensify | +0.44 (up to 0.77 with a full Umbral set, `W:Archon_Intensify` §Tips) | set count |
| Archon Intensify | +0.30, and +0.30 for 10 s after an ability restores health | second half is class (c) |
| Transient Fortitude | +0.55 (Duration −0.275) | – |
| Blind Rage | +0.99 | – |
| Overextended | −0.60 | – |
| Augur Secrets | +0.24 | – |
| Power Drift, Amar's Hatred | +0.15 each | – |
| Anchored Glide (Zephyr), Controlled Slide (Nezha), Warrior's Rest (Excalibur Umbra) | +0.15 | frame |
| Precision Intensify | +0.90 | "for your 4th Ability" only |
| Energy Conversion | +0.50 | next cast only |
| Flawed Intensify | +0.12 | – |
| Power Drain (Parazon) | +0.50 | next cast after a Mercy Kill |
| Vome Invocation (tome mod) | +0.04 × up to 15, 20 s | tome alt-fire hits |
| Velox Conclusion (Velox) | +0.006 per hit, max +0.60 | next cast |

  Non-mod sources that are also missing:

| Source | Strength | Evidence |
|---|---|---|
| Brightbonnet (Nokko; subsumable) | +0.30 × Str (subsumed +0.20 × Str), 5 s after each 3 s pulse, cap 1.50 (subsumed 1.00); doubled value and cap when Invigorated; reaches allies; strongest wins | `W:Brightbonnet` strength, misc, §helminth |
| Provoke (Equinox) | +0.20 × Str, max 0.50, caster and allies in range | `W:Pacify_&_Provoke`: "an additional [Str]5% / 10% / 15% / 20% Ability Strength"; "maximum bonus of 50% Ability Strength at 250% Ability Strength" |
| Peaceful Provocation (Equinox augment) | up to +0.15 × Str, cap 0.30 | `W:Peaceful_Provocation` §Stats, §Notes |
| Empower (Helminth) | +0.50, next ability cast | `W:Empower`: "granting it a 20% / 30% / 40% / 50% additive Ability Strength bonus" |
| Ember passive | +0.05 per burning enemy in Affinity Range | `W:Ember/Abilities/Passive` |
| Protea passive | +1.00 on every 4th cast | `W:Protea/Abilities/Passive` |
| Helminth Invigoration | +2.00 | FB-03 |
| Boundless Energy (Zenurik) | Spectral Pages values (in `04` §5.10) × 1.40 | `W:Focus/Zenurik`: "granted by spectral pages increased by 25 / 30 / 35 / 40%" |

  Related: `04` §9 (line 2054) gives the Umbral set "no weapon-damage set effect"; that needs a Strength exception, because the set raises Umbral Intensify and so every Strength-scaled value.
- Proposed correction: add a "Strength sources" table to §5 with these rows and the fields `scope` (all abilities, 4th ability, next cast, named frame). Most mods can be found by rule: `UpgradeTypes` contains `AVATAR_ABILITY_STRENGTH` (18 records in `MD`; exclude Archwing and Necramech mods by `Type`, and `Conclave = true` records such as Final Act; Vome Invocation has `Type = "Tome"`). The rule finds the mod, not its condition or scope (P1 in §4).
- Confidence: high for the values and for the gap.
- Verification: corrected (2026-12-28): all mod values match `MD` and all non-mod values match their pages; none of the names occurs in `04` §5 (Precision Intensify only in `01` line 78, Intensify only in examples). Changed: severity critical to major, because T-33 defaults to `manual`; removed Final Act, which is a Conclave-only mod (`MD` `Conclave = true`); narrowed the detection rule. The Penance and Razorwing Blitz pages also name the Void Fissure corruption buff as a temporary Strength source (value not looked up).

### AUD-FB-03 Helminth Invigorations are missing
- Severity: major
- Kind: gap
- Spec location: `04` §5.6 (none); `09` §10 (none)
- Spec says: nothing ("Invigorat" does not occur in `docs/mechanics/`).
- Evidence: `W:Helminth` §Possible Buffs, offense column: "Ability Strength +200%", "Primary Crit Chance +200%", "Primary Damage +250%", "Secondary Crit Chance +200%", "Secondary Damage +250%", "Melee Crit Chance +200%", "Melee Damage +250%"; utility column: "Reload Speed +75%". Footnotes: the weapon buffs affect "Exalted Weapons of the appropriate class"; "Additively stacks with bonuses of the same type". One offense and one utility buff per frame, seven days. Size: with Serration only, `(1 + 1.65 + 2.50)/(1 + 1.65) = 1.943`.
- Proposed correction: add a warframe-level field "Invigoration" with one offense and one utility choice. Buckets: A +2.50 (primary, secondary or melee), CC_rel +2.00 (per class), Str +2.00, RL +0.75. Exalted weapons of the class included. Class (u), no Strength scaling.
- Confidence: high for values and bucket.
- Verification: confirmed (2026-12-28): `W:Helminth` lines 1300-1330 give every value, the exalted footnote and "Additively stacks with bonuses of the same type" (the asterisk is missing only on Primary Crit Chance); no "Invigorat" in the spec; 1.943 recomputed.

### AUD-FB-04 Self buffs from abilities, passives and augments that the catalogue does not contain
- Severity: major
- Kind: gap
- Spec location: `04` §5.6 (table, lines 1430-1495), §5.11
- Spec says: nothing on any row below.
- Evidence and proposed rows (max rank):

| Buff | Bucket and value | Scope | Cap, duration | Source quote |
|---|---|---|---|---|
| Blood Gambit (Brysko) | MS +0.75 × Str; +1.50 × Str on Corecracker | all his weapons, melee included (FB-06) | cap 2.00 (4.00 Corecracker), 30 s × Dur | `W:Blood_Gambit`: "stacks additively with multishot mods such as Barrel Diffusion"; "capped at 200% (400% for Corecracker), achieved at 267%" Strength |
| Cathode Grace (Gyre) | CC_rel +0.50 × Str on weapons | caster | 8 s × Dur, extended by kills; Strength snapshotted | `W:Cathode_Grace`: "additive to the bonus from mods such as Point Strike, Pistol Gambit, and True Steel" |
| Penance (Harrow) | FR and AS +0.35 × Str, RL +0.70 × Str | caster | – | `W:Penance` strength line |
| Speed (Volt) | AS +0.75 × Str, RL +0.25 × Str | caster and allies in 25 m | 12 s × Dur | `W:Speed`: attack speed and reload "stacks additively with other" modifiers |
| Demonium rune, fire-rate half (Uriel) | FR +0.30 × Str | primary and secondary, also Incarnon forms (melee and archguns "unaffected"); allies can collect it; stays at 0.30 and 10 s if Demonium is subsumed over | 10 s × Dur | `W:Demonium`: "Fire rate bonus is additive to modded fire rate"; `W:Uriel/Abilities/Passive`: "increases Fire Rate by [Str]30%"; "Weapons in Incarnon Form only receive the fire rate buff" |
| Thrall Pact (Revenant) | A +0.25 × Str per thrall | primary | user count | `W:Thrall_Pact`: `100 × (1 + 0.25 × 1.3 × 4 + 1.65) = 395` |
| Airburst Rounds (Zephyr) | A +0.40 × Str per enemy hit; twice for an enemy struck by both projectile and explosion | secondary; exalted list in §3 | cap +5.00 not Str-scaled, 14 s × Dur | `W:Airburst_Rounds` §Notes: "additively stacks with base damage mods" |
| Undying Rampage (Inaros) | A +0.20 per melee kill, 40 stacks (+8.00) | melee | – | `W:Undying_Rampage`: `100 × (1 + 1.2 + 8) = 1020` |
| Critical Surge (Wisp) | CC_rel +0.10 × Str per metre teleported | primary | cap +2.50, 9 s × Dur; effective minimum +1.00 at Str 1 | `W:Critical_Surge`: "Additively stacks with … Point Strike" |
| Teeming Virulence (Nidus) | CC_rel +2.00 × Str | primary, not archguns | 15 s × Dur | `W:Teeming_Virulence`: `30% × (1 + 150% + 200%)`; "Archguns are not considered Primary Weapons" |
| Tharros Lethality (Styanax) | CD_rel +1.00 × Str vs struck enemies; ×2 for spearguns | all weapons | 10 s × Dur | `W:Tharros_Lethality`: "additive with Vital Sense, Target Cracker, Organ Shatter" |
| Elusive Retribution (Baruuk) | AS and melee CD_rel +0.05 × Str per stack, 6 stacks | melee | 6 s × Dur, `shared_lose_one` | `W:Elusive_Retribution`: "one stack is lost and the buff duration resets"; the page does not say that it is additive with mods (UNVERIFIED) |
| Razorwing Blitz (Titania) | FR and AS +0.25 × Str per cast, max +1.00 × Str | Dex Pixia, Diwata | 8 s per cast, up to 32 s (the page's table marks it `[Dur]`, its notes `[Str]`: UNVERIFIED); Strength is the one Razorwing was cast with | `W:Razorwing_Blitz`: "stacks additively with … Gunslinger and Fury" |
| Blazing Glory (Jade) | melee E[HEA] +0.10 × Str per Glory kill, max +2.50, forced Heat proc on hit | melee | 25 s × Dur | `W:Blazing_Glory` §Notes; whether it combines with modded elements is not stated |
| Rapid Glory (same augment) | FR +0.10 × Str per melee kill, max +2.50 | Glory only | 25 s × Dur | idem |
| Rousing Plunder (Hydroid) | raises the Plunder cap by +1.00, not Str-scaled | as Plunder | – | `W:Rousing_Plunder`: "flat 100%, applied after Ability Strength modifiers" |
| Untime Rift (Xaku) | second instance of the ×1.5 Void vulnerability: V_VOI 2.25 | target | – | `W:Untime_Rift`: "enemies take 125% more Void damage". Bug on the page: an enemy linked after the cast takes 200 % more (V_VOI 3.00) |
| Primal Forces (Wukong passive) | "300% Elemental Damage for 60 seconds" | element and scope not stated | random, after a death save | `W:Wukong/Abilities/Passive` |
| Koumei passive | "randomized Status Effects when dealing Damage" on one random weapon slot for 1 minute | rate not stated | – | `W:Koumei/Abilities/Passive` |
| Magus Aggress (operator arcane) | CD_rel +3.00 for 4 attacks, 20 s cooldown | heavy blades and hammers; not exalted, Ghoulsaw or heavy scythes | – | `W:Magus_Aggress`: "additive to mods such as Organ Shatter" |
| Zid-An Asheir (Tektolyst) | status chance +0.06 per enemy hit by Tauron Strike, max +3.00, 30 s | "all Warframe weapons"; relative or absolute not stated | – | `RD` description; the page notes are empty; its U42 patch line speaks of an "Operator OR Tauron Strike kill", so the trigger is also unclear |
| Void Fuel (Madurai) | ammo efficiency +0.40 while Void Strike is active | warframe weapons | – | `W:Focus/Madurai`: "10 / 20 / 30 / 40% Weapon Efficiency for Operator and Warframe" |

- Size, for scale: one Blood Gambit at Str 1 on a rifle with Split Chamber (+0.90): `2.65/1.90 = 1.395`; Teeming Virulence on a 30 % rifle with Point Strike: 75 % → 135 % crit chance; Undying Rampage at cap with Pressure Point: `10.2/2.2 = 4.64`.
- Proposed correction: add these as class (u) rows (Blood Gambit, Critical Surge and similar need no T-02 behaviour). Leave Primal Forces, Koumei and Zid-An Asheir as rows with "form UNVERIFIED".
- Confidence: high for rows with a formula on the page; low for the three named above.
- Verification: corrected (2026-12-28): opened the page or `RD` record of every row; no name occurs in the spec as this buff; values, caps and the four size figures hold. Changed details: Demonium source and scope, Airburst double hit, Elusive Retribution bucket not stated, Razorwing Blitz duration icon conflict and Strength snapshot, Untime Rift bug case, Zid-An Asheir trigger.

### AUD-FB-05 Arcane Thermodynamic and Elemental Focus are missing
- Severity: major
- Kind: gap
- Spec location: `04` §5.5 (line 1398), §5.8 (line 1558); `01` Table 4.10-B
- Spec says: nothing on either.
- Evidence: `W:Arcane_Thermodynamic` §Notes: "Heat and Cold bonuses do not combine with any damage types already present on the weapon, nor do they combine with each other"; "additive to elemental mods like Heated Charge"; "Each stack of the buff has its own timer that decays individually. New stacks beyond the maximum will replace the oldest"; "increases the Heat status effect damage"; "The buffs apply to (pseudo-)Exalted weapons". Value: 0.24 per orb, 10 stacks (+2.40) each for Heat and Cold, 20 s; Energy Orb = Cold, Health Orb = Heat, Universal Orb = both. `W:Elemental_Focus`: "+12%"; "additive with other status chance mods"; "affect all weapon types". The inspiration already has both: JS(v5.07) L7108-7114 (`status_chance: 0.12`, tagged for rifle-type primaries and archguns only) and L7508-7513 (`addHeatNotCombined: 2.4, addColdNotCombined: 2.4` under `WITH_COND`).
- Proposed correction: §5.5 row: E[HEA] and E[COL] +0.24 per stack, 10 stacks each, `combines` false, `dot_scaling` true, `stack_timer` independent, 20 s, class (c), scope all weapons including exalted. §5.8 row: SC_rel +0.12, scope all weapon types, not Coaction-exempt (E-4.11 applies). Several Elemental Focus auras in one squad: not stated on the page (UNVERIFIED).
- Confidence: high. Size: a weapon with +180 % modded elements goes from `1 + 1.8` to `1 + 1.8 + 4.8`, ×2.71, and its status weights shift to Heat and Cold.
- Verification: confirmed (2026-12-28): both pages, the module values and JS(v5.07) L7108-7114 and L7508-7513 read; 7.6 / 2.8 = 2.714; neither name in the spec.

### AUD-FB-06 "Melee strikes have no multishot" is no longer true
- Severity: major
- Kind: outdated
- Spec location: `07` §1 (line 77), EC-07-76 (line 1578), D-707 (line 1603)
- Spec says: "Melee strikes have no multishot: MS ≡ 1 for every light, slide, aerial, wall and heavy strike and for slams".
- Evidence: `W:Blood_Gambit`: "Multishot bonus also applies to melee hits, giving a chance for the melee attack to hit the same enemy a second time"; "the damage will be reduced by the weapon's Follow Through stat. For example with the multishot bonus at 100% a weapon with 60% follow through hitting an enemy for 100 damage will produce a second hit dealing 60 damage. Hitting two enemies will produce 4 damage instances of 100, 60, 36 and 22. Secondary hits will roll for crit and status separately." It also applies to gunblades and Tenet Agendus heavy attacks, and "Does not apply to thrown Glaives or Exodia Contagion projectiles".
- Proposed correction: keep MS ≡ 1 as the default and add an external melee multishot `m = min(2.00, 0.75·Str)` from Blood Gambit. Copies: `floor(m)`, plus one with probability `frac(m)`. Copy i of a single-target hit deals `f^i` of the hit, f = the weapon's `FollowThrough`, with its own crit and status rolls. For m = 1 and f = 0.6 the single-target total is 1.60. The page does not show m > 1; the geometric continuation (m = 2: 1 + 0.6 + 0.36 = 1.96) follows from the two-enemy series and from the general rule `FT^(n-1)` of `W:Melee` §Follow Through, but is UNVERIFIED for copies. Slams: not stated, and `W:Melee` says Follow Through does not affect slam attacks (its glossary line also excludes slide attacks), so f is undefined there (UNVERIFIED; proposal: no copies on slams until T2 is run). `07` line 302 marks `FollowThrough` "multi-target and display only" and must change too.
- Confidence: high that the rule is wrong for Brysko; medium for the formula at m > 1. Data support: `FollowThrough` exists on all 253 records of `Module:Weapons/data/melee`.
- Verification: corrected (2026-12-28): quote confirmed word for word; `07` lines 77, 1578, 1603 say MS ≡ 1; 253 of 253 melee records have `FollowThrough`. Added the Follow Through rule of `W:Melee`, its slam exclusion and the second spec line to change.

### AUD-FB-07 Extra-hit ammo buffs override each other; the spec lets them add up
- Severity: major
- Kind: gap
- Spec location: `04` §6.1 (lines 1705-1713)
- Spec says: seven independent sources, no exclusion rule.
- Evidence: `W:Silken_Stride`: "The buff will override the elemental damage bonus of Cyte-09's Resupply, and the Heat damage bonus of the Reconifex and Uriel's Demonium." `W:Resupply`: "Elemental bonus does not override the Toxin damage bonus from Oraxia's Silken Stride"; "Elemental bonus can be overridden by the Heat damage bonus from Uriel's Demonium, and vise versa"; "Reload clears the effect" (description).
- Proposed correction: put Silken Stride, Resupply, Demonium rune and Reconifex Active Reload in one slot `magazine_element` with at most one active entry: Silken Stride beats the other three; between Resupply and Demonium the latest applied wins (user choice in the calculator; after a reload clears Resupply, a Demonium buff that is still running returns). How Reconifex Active Reload interacts with Resupply or Demonium is not documented (UNVERIFIED; default: same slot). Sangodae is described as "elemental Magazine ammo" too, so it probably shares the slot (UNVERIFIED). Xata's Whisper, Toxic Lash and Gastroparesis are not named in these statements and stay independent. One exception inside Resupply: "upon expending at least one ammo, a weapon that already has one of Resupply's elemental bonuses can gain an additional bonus by looting" a pack.
- Confidence: high for the named pairs.
- Verification: corrected (2026-12-28): `W:Silken_Stride`, `W:Resupply`, `W:Uriel/Abilities/Passive` and `W:Reconifex` confirm the named pairs; `04` §6.1 has no exclusion rule. Changed: "latest wins" was generalised to Reconifex, for which no source exists; added the Demonium return after a reload.

### AUD-FB-08 An extra hit is evaluated before its parent's procs, but a page says after
- Severity: major
- Kind: contradiction
- Spec location: `03` §7.1 step P4a (lines 443 ff.), used by `04` §6.2
- Spec says: "Derived and child instances are instances of S: they see σ_S", the target state "before any proc of S".
- Evidence: `W:Narin/Abilities/Passive`: "The Extra Hit lands after the triggering hit's own status effects, so a Viral status inflicted by that projectile already increases it." On a clean target with a forced Viral proc and a 100-damage hit, Sangodae's health damage is 50 under the spec and `50 × Vir(1) = 100` under the page (`00` line 289: Vir(1) = 2).
- Proposed correction: for Sangodae, evaluate the extra hit against σ_S plus the procs of its own parent instance. Whether the rule holds for every extra hit is not stated on `W:Extra_Hit`; propose it as the general rule with a per-source flag `xh_sees_parent_procs`, default on for Sangodae and UNVERIFIED for the rest. It matters only while stacks are building.
- Confidence: high for the quote, medium for generalising. Test T1 in §6 settles it.
- Verification: confirmed (2026-12-28): sentence is on `W:Narin/Abilities/Passive`; `03` §7.1 P4a says derived instances "see σ_S", before any proc of S; `W:Extra_Hit` is silent on order. The general rule stays UNVERIFIED (T1).

### AUD-FB-09 Two operator-only effects are listed as weapon buffs
- Severity: major
- Kind: flaw
- Spec location: `04` §5.10 (line 1625, Temporal Shot) and §5.7 (line 1536, Contamination Wave); OQ-415
- Spec says: Temporal Shot is "+1.00 headshot damage … (`sum_hs_mult` UNVERIFIED)"; Contamination Wave is a vulnerability of type `all`.
- Evidence: `W:Focus/Zenurik` §Temporal Shot: "Despite the description suggesting otherwise, Temporal Shot applies only to Operator damage". `W:Focus/Madurai`: Contamination Wave makes enemies "20 / 30 / 40 / 50% more vulnerable to Operator Damage". `02` line 1452 already calls Temporal Shot "amp only", so `02` and `04` contradict each other.
- Proposed correction: delete both rows (operator damage is out of scope, `00` §1.3).
- Confidence: high.
- Verification: confirmed (2026-12-28): both Focus pages say operator damage only; `02` line 1452 already excludes Temporal Shot as "amp only"; both rows are in `04` §5.7 and §5.10.

### AUD-FB-10 Vulnerability values recorded as "not researched" are documented; Demonium is in the wrong group
- Severity: major
- Kind: gap, and flaw for Demonium
- Spec location: `04` §5.7 (lines 1532-1536), OQ-417
- Spec says: "value not researched (user value)"; Demonium "mult (default)".
- Evidence and proposed rows:

| Source | Value | Group | Type | Duration | Source |
|---|---|---|---|---|---|
| Demonium (Uriel) | +0.50 × Str (ranks 0.35 / 0.40 / 0.45 / 0.50) | **add** | all | until death | `W:Demonium` strength line, "lasting indefinitely until death"; `W:Damage_Vulnerability` §Notes lists Demonium among those that "stack additively with each other" |
| Jade's Judgments | +0.50, not Str-scaled | add | all | 10 s | `W:Jade/Abilities/Passive` |
| Prey of Dynar | +0.50 × Str, one marked enemy, all ranks | add | all | while marked | `W:Prey_of_Dynar` §Stats |
| Atomi-Barrage (Atomicycle) | +2.00 | add | all | 9 s | `W:Atomi-Barrage` |
| Beguiling Lantern | +1.00 × Str, weapon damage | mult | all | while attracted | `W:Beguiling_Lantern`; see FB-12 |
| Lull | +1.00 | mult | FIN | while asleep | `W:Lull` misc |
| Sling Stun | +0.30 | mult | FIN | permanent | `W:Focus/Naramon` |
| Savage Silence, Radiant Finish | +3.00 × Str each | mult | FIN | – | the pages' §Stats; Radiant Finish: "at 100% strength this gives 4x finisher damage. At 200% Strength this grants 7x" |

  The group of the FIN rows is the default; `W:Damage_Vulnerability` does not list them as additive. Stinkbrain (Nokko) also gives "100% Finisher damage vulnerability" (`W:Stinkbrain` misc) and is not in the spec.
- Proposed correction: the table above; close the matching part of OQ-417. For Strangledome, the text says "+100% Damage Vulnerability" and that it "results in Strangledome dealing double damage", which fits 1.00; the infobox "200%" is then the total factor.
- Confidence: high.
- Verification: confirmed (2026-12-28): every value opened on its page (Savage Silence rank 3 = +300 %); `W:Damage_Vulnerability` §Notes lists Demonium among the additive effects, and the `04` paragraph that copies that list leaves it out.

### AUD-FB-11 Dual Coda Torxica's spore debuff is a weapon-side factor that double-dips
- Severity: major (one weapon)
- Kind: flaw
- Spec location: `04` §5.7 (line 1536)
- Spec says: a multiplicative vulnerability in V, value unknown.
- Evidence: `W:Dual_Coda_Torxica`: "50% Damage Vulnerability lasting for 20 seconds"; "only applies to damage inflicted by the Dual Coda Torxica"; "behaves like a faction damage mod as it is applied twice to status effects. It is however a unique modifier and multiplicative to faction damage mods or other damage vulnerability sources."
- Proposed correction: move it to `04` §3.2 as a member of G with factor 1.5 vs spore-affected targets and a second factor in `M_tick`, exactly as Mecha Empowered. A DoT tick then carries `1.5² = 2.25`. Class (c): the spores come from kills of other enemies. The page also gives affected enemies a forced Cold proc each second.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Dual_Coda_Torxica` lines 8-9, 27, 36 say this; `04` puts it in V, which by its own intro does not double-dip.

### AUD-FB-12 Beguiling Lantern does not raise DoT, and its overguard behaviour is disputed
- Severity: major
- Kind: flaw
- Spec location: `04` §5.7 (line 1536; intro rule "vulnerability is evaluated when each tick lands")
- Spec says: layers OG, SH, HP; no DoT exclusion.
- Evidence: `W:Beguiling_Lantern` §Notes: "Does not affect damage over time (except for Blast)"; §Bugs: "Does not work on Overguard despite it not blocking the attraction". The U37 patch line on the same page says it does apply to overguard. It applies to Dex Pixia, Diwata and Razorflies.
- Proposed correction: add a field `dot_mask` to vulnerability records (default: applies to ticks) and set it to "BLA only" here. For overguard, `00` §1.4 has to decide between a patch note and a bug line; I would default to not applying and record the conflict. It should share a toggle with FB-13.
- Confidence: high for DoT, low for overguard.
- Verification: confirmed (2026-12-28): §Notes, §Bugs and the U37 patch line read as quoted; `04` lists the layers OG, SH, HP and has no DoT exclusion.

### AUD-FB-13 Three debuffs reach overguarded targets, the spec masks them to health
- Severity: minor
- Kind: ambiguity
- Spec location: `04` §5.7 (lines 1519 Paralysis, 1527 Sea Snares; Sentient Wrath)
- Spec says: layer mask `{HP}`, because the U37 patch list does not name them.
- Evidence: `W:Paralysis`: "Enemies with Overguard are affected by the Melee Vulnerability, but not by the slow." `W:Sea_Snares`: "Enemies protected by Overguard are still targeted by Sea Snares, which inflicts all of its effects except crowd control immobilization." `W:Sentient_Wrath`: overguard "prevents Sentient Wrath's raising, but its other ability effects persist". None says outright that the overguard layer itself takes more damage. The frames released after U37 (Oraxia, Uriel, Narin) have no statement at all.
- Proposed correction: set the mask to `{OG, SH, HP}` for Paralysis; mark the others UNVERIFIED and expose the mask as the per-debuff switch of §5.
- Confidence: medium.
- Verification: confirmed (2026-12-28): the three quotes are on the pages; what they imply for the overguard layer stays open (T5).

### AUD-FB-14 The spec does not say when Strength is read: many buffs keep the Strength of the cast, some follow it live
- Severity: major
- Kind: gap
- Spec location: `04` §4.4 E-4.10
- Spec says: `value_e = listed_e · Str_e` with Str_e = the build's Strength; no statement on when Strength is read. Growing Power, Molt Augmented and others are conditional and follow T-02.
- Evidence: `W:Snapshotting` §Definition: abilities use the stats "of the Warframe that cast them, polled at the moment of casting"; an Exalted Blade cast at 120 % "will be online at 120% Strength even after the buff expires". Named: Vex Armor, Peacemaker ("for the innate damage boost added to the Regulators"), Noctua, Elude with Elusive Retribution. `W:Cathode_Grace` and `W:Silken_Stride` ("calculated on ability cast, and doesn't change") say the same.
  The same page (§Behavior) also names exceptions: "The base damage stats of most Exalted Weapons snapshot Ability Strength at cast, but weapon buffs like Wrathful Advance or Shock Trooper are dynamically updated." Vex Armor is mixed: a recast uses the current Strength only for buffs below their limit.
- Proposed correction: add a field `str_read` = `snapshot | dynamic | unknown` to each buff. `snapshot`: exalted weapons, Cathode Grace, Silken Stride, Penance (keeps the first cast's value on recast), Vex Armor, Peacemaker, Noctua, Elusive Retribution, Razorwing Blitz, Blazing Glory. `dynamic`: Wrathful Advance, Shock Trooper; probably the other elemental augments (UNVERIFIED). All other buffs: `unknown`, evaluated as `snapshot` (Decision needed). For `snapshot` entries define `Str_cast` per buff and per exalted weapon, fixed for the window; `dynamic` entries use the current Strength, so a next-cast bonus presumably does not last for them (UNVERIFIED). For `snapshot` entries next-cast sources (Molt Vigor, Power Ramp, Energy Conversion, Empower, Power Drain, Camisado, Velox Conclusion) contribute to it fully when the user marks them as used for that cast; they never apply as a time average. Precision Intensify contributes only when the ability is the frame's 4th (`AD` field `Key = 4`), which includes most exalted weapons. The page warns that its list "is not comprehensive".
- Confidence: high for the named entries, low for unlisted buffs.
- Verification: corrected (2026-12-28): the quotes are right, but the same page says weapon buffs like Wrathful Advance and Shock Trooper are dynamically updated, which contradicts a fixed `Str_cast` for every buff. The rule is now per buff, and the title was changed to match.

### AUD-FB-15 G_F contains two effects that do not change the player's own weapon; Furious Javelin has a value
- Severity: minor
- Kind: flaw
- Spec location: `04` §3.1 (line 801), `00` line 304
- Spec says: "Equinox Duality augment, Excalibur Furious Javelin, Mirage Hall of Mirrors damage modifier | user value (not researched …)".
- Evidence: `W:Duality` intro: her "opposite form" splits off, "creating a Specter armed with the weapon"; the ×3 is the specter's. Hall of Mirrors is clone damage (the spec says so itself). `W:Furious_Javelin`: "+15%" per enemy hit at max rank, `[Str]`, 16 s × Dur; "stacks multiplicatively with other sources of Melee Damage"; `Base × (1 + Damage Mods) × (1 + Furious Javelin Bonus × (1 + Ability Strength) × #Enemies Hit)`; "Does not multiply with Condition Overload's bonus when additive"; "applies to Exalted Blade and its waves". Check: 5 enemies, Str 1.3, Pressure Point: `100 × 2.2 × (1 + 0.15 × 1.3 × 5) = 434.5`.
- Proposed correction: G_F member "Furious Javelin: `1 + 0.15·Str·N`, melee only, N = enemies hit (user count)". Remove Duality and Hall of Mirrors from the weapon factors (specter and clone damage are out of scope) or keep them only as a note.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Duality` (specter), `W:Hall_of_Mirrors` (hologram damage) and `W:Furious_Javelin` (15 %, 16 s, formula, CO note) read; 434.5 recomputed.

### AUD-FB-16 Toxic Lash hits twice on Spore-infected targets
- Severity: major
- Kind: gap
- Spec location: `04` §5.6 (Toxic Lash), §6.1 (line 1705)
- Spec says: one extra hit per parent instance; Spores are not mentioned.
- Evidence: `W:Toxic_Lash` info: "A Spore-afflicted enemy will take TWO Extra Hits from Toxic Lash, though the target will receive only one stack of Toxin status."
- Proposed correction: a T-16 sub-option "target has Spores": the direct extra hit counts twice, the forced Toxin proc once.
- Confidence: high for the statement; the page gives no numbers.
- Verification: confirmed (2026-12-28): `W:Toxic_Lash` line 34 as quoted; "Spores" does not occur in the spec.

### AUD-FB-17 Damage echoes on the same target have no stage
- Severity: major
- Kind: gap
- Spec location: `04` §6 (none), `00` §1.2 ("damage dealt … to one target enemy")
- Spec says: nothing on Takedown or Marked for Death.
- Evidence: `W:Takedown` (Brysko): damage to levitated enemies "is accumulated over 1 second at [Str]20% / 30% / 40% / 50% of the original damage instance, then pulsed to the original targets"; "capped at 100%"; "even when only affecting a single enemy, effectively causing Takedown to act as a damage multiplier"; the pulse is "True Damage or Shield Drain Damage", "ignores armor, but is still affected by units with innate Damage Reduction"; enemies with overguard "cannot share or receive damage". `W:Marked_For_Death` (Helminth): 0.75 × Str (cap 1.50) of the next damage instance, "calculated after all other bonuses and reductions, except multishot"; "The marked target is also dealt damage from the explosion".
- Proposed correction: a new class "echo": for Takedown `D_echo = min(1, 0.50·Str)·Σ D` over each second, dealt to the same layer, no armor, no status, not on overguard. The page does not say whether ΣD is the damage before or after mitigation. Marked for Death is a single event per cast and belongs in the burst metric at most. Breach Surge sparks and Collective Curse go to *other* enemies ("seeks another enemy", "spread to other cursed enemies"), so they belong to a later multi-target mode.
- Confidence: high that the effect exists, medium for the formula.
- Verification: confirmed (2026-12-28): `W:Takedown` and `W:Marked_For_Death` read as quoted; neither name is in the spec. The formula's mitigation stage stays UNVERIFIED (T6).

### AUD-FB-18 T-13 to T-17 accept only a finished number
- Severity: minor (no wrong number if the user types correctly, but it blocks automation)
- Kind: ambiguity
- Spec location: `00` §6.1 T-13…T-17; `04` lines 1119-1121; `docs/architecture/domain-model.md` `BuffPick`
- Spec says: the values are "final (value is final, already Strength-scaled)", in every T-33 mode.
- Evidence: with `T-33 = derive` the engine knows Strength, yet Roar, Eclipse, Xata's Whisper, Toxic Lash and Nourish still take a typed value, while the other buffs of §5.6 scale by themselves. The defaults (0.30, 0.30, 0.26, 0.30, 0.45) are the subsumed values for Roar, Eclipse and Nourish; native Rhino (0.50), Mirage (2.00) and Grendel (0.75) need different ones. For Eclipse that is a factor of 1.30 against 3.00.
- Proposed correction: give each of the five a value mode `auto | manual`. `auto` = `listed(native or subsumed, rank) × Str_cast`. Native if the frame identity is the owner, subsumed otherwise. For an ally's Roar, the caster Strength input. Manual stays for link import.
- Confidence: high.
- Verification: confirmed (2026-12-28): `00` T-13 to T-17, `04` lines 1119-1121 and the `BuffPick` comment in `domain-model.md` say final values; the defaults are the subsumed ones.

### AUD-FB-19 T-18 adds melee-only crit chance to guns
- Severity: minor (opt-in toggle with a typed value; `04` §5.6 and `02` line 317 already scope the catalogue entry to melee)
- Kind: flaw
- Spec location: `00` §6.1 T-18 (`flat`)
- Spec says: "Flat crit chance (~Kullervo, Harrow)", "`flat`: `sum_cc_abs += value`", no weapon gate.
- Evidence: Wrathful Advance is "+ 50 / 100 / 150 / 200 % **melee** final critical chance" (`W:Wrathful_Advance`), and `04` §5.6 itself says "melee only".
- Proposed correction: split T-18 into `covenant` (all weapons), `wrathful_advance` (melee and exalted melee, 2.00 × Str native, 1.00 × Str subsumed) and `custom flat` (user-chosen scope).
- Confidence: high.
- Verification: corrected (2026-12-28): the T-18 `flat` definition has no weapon gate and the page says melee, so the claim holds; severity lowered from major to minor, reason in the Severity line.

### AUD-FB-20 Resupply has no toggle, and the inspiration now has one
- Severity: minor
- Kind: gap
- Spec location: `00` §6.1
- Spec says: no toggle for Resupply; it is only a catalogue row.
- Evidence: JS(v5.07) L7886 (`resupply = { is_set, val: 25, element: "heat", useReload }`), `canUseResupply` L17711-17717 (primaries and secondaries only); `index.html` has "Resupply (Cyte-09)" with an element list, a value and "Use ability to reload". `W:Resupply` adds rules the scope columns need: archguns and battery weapons get nothing; sniper rifles ×2; "Neutralizer is a sniper rifle, and thus receives the doubled damage bonus".
- Proposed correction: add a toggle with element, value mode as FB-18, and "recast as reload". Set the ×2 also for Neutralizer.
- Confidence: high.
- Verification: confirmed (2026-12-28): JS(v5.07) `resupply` and `canUseResupply`, the `index.html` control and the `W:Resupply` rules read.

### AUD-FB-21 E-4.16 disagrees with the overview on rank-40 weapons
- Severity: minor
- Kind: contradiction
- Spec location: `04` §7.1 E-4.16 (lines 1894, 1903); `00` line 307 and T-08
- Spec says: `04` gives only `SDB = 1 + 0.2·min(rank, 30)` and calls the rank-40 form a proposal (OQ-407); the overview has adopted `1 + 0.15·rank` for weapons with maximum rank 40.
- Evidence: `W:Finisher` §Stealth Attack: "Weapons with a maximum rank of 40 … instead use … 1 + 0.15 × Weapon Rank". At rank 30 of 40 the two forms give 7.0 and 5.5.
- Proposed correction: copy the overview's two-case formula into E-4.16 and close that part of OQ-407.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Finisher` line 103 and `00` line 307 agree on 0.15 per rank; `04` E-4.16 still has the single form; 7.0 and 5.5 recomputed.

### AUD-FB-22 Armor strips missing from the list
- Severity: minor
- Kind: gap
- Spec location: `04` §5.7 (lines 1550-1556)
- Spec says: a list of 22 ability strips; "all `× Str`".
- Evidence: Vicious Bond (companion mod) 0.15 per companion melee hit, no Strength icon (`W:Vicious_Bond`; also in `W:Armor`); Gravitic Slash (Orion) 0.50 × Str armor and shields, "requiring only two casts at base strength to fully strip" (`W:Gravitic_Slash`); Wrecking Wall (Qorvex augment) 0.50 × Str armor and shields (`W:Wrecking_Wall`); Nurinarim (Narin) 0.05 × Str of maximum armor per Cold status on the target per slash (`W:Nurinarim`).
- Proposed correction: add the four; Vicious Bond as "not Str-scaled", with a hit count.
- Confidence: high.
- Verification: confirmed (2026-12-28): all four pages read; none of the names is in the spec. Nurinarim's strip happens before each slash deals damage.

### AUD-FB-23 Mecha Empowered now counts for the Mecha set
- Severity: minor
- Kind: outdated
- Spec location: `09` E-9.40 (line 959, `set_noncounting = { Mecha Empowered }`); `04` OQ-439
- Spec says: the aura "gives no set bonus".
- Evidence: `U45` §Top Fixes: "Fixed Mecha Empowered not counting toward the Mecha Set Bonus." The page's §Bugs line that the spec cites is older than the fix.
- Proposed correction: empty `set_noncounting` and close OQ-439.
- Confidence: high.
- Verification: confirmed (2026-12-28): the U45 fix line is there; `09` E-9.40, EC-09-70 and the `04` §9 Mecha row all follow the old bug and need the change.

### AUD-FB-24 Garuda Talons receive the elemental augments
- Severity: minor
- Kind: ambiguity
- Spec location: `04` §5.6 (six rows: "not exalted weapons or abilities"); `01` EC-01-62
- Spec says: the scope excludes exalted weapons. Garuda Talons are not exalted in the spec (`09` line 251), so they are included only by implication, while other rules group them with exalted weapons (`09` line 860).
- Evidence: `U45`: "Fixed Garuda's Talons not benefitting from Elemental Augment mod buffs." In the data they are `Class = "Claws"` without `POWER_WEAPON`.
- Proposed correction: state the scope as "every weapon whose `Class` is not `Exalted Weapon`" and add a test for Garuda Talons.
- Confidence: high.
- Verification: confirmed (2026-12-28): U45 line 3891; `Class = "Claws"` in the melee module; `01` line 212 already notes they are not exalted.

### AUD-FB-25 Brysko is missing from the Helminth host list
- Severity: minor
- Kind: outdated
- Spec location: `09` E-9.32 H3; EC-09-37 ("the 9 host frames")
- Spec says: nine hosts.
- Evidence: `W:Helminth` §Damage buff restrictions lists ten, the first being "Brysko's Blood Gambit". The Roar page agrees; the Eclipse and Xata's Whisper pages have not been updated.
- Proposed correction: add `Brysko: Blood Gambit`.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Helminth` lines 268-277 list ten hosts, Brysko first; `09` H3 has nine.

### AUD-FB-26 Allies can carry Sangodae and Demonium; Gastroparesis has a cap
- Severity: minor
- Kind: gap
- Spec location: `04` §6.1 (lines 1708-1710)
- Spec says: "Narin passive", "Uriel passive", "0.15 per enemy consumed".
- Evidence: `W:Narin/Abilities/Passive`: runes "can be collected separately by Narin herself and allied Warframes", "lasts a fixed 15 seconds"; `W:Uriel/Abilities/Passive`: "Uriel's allies may collect Demonium Runes"; `W:Gastroparesis`: "15% - 75% of the initial hit's damage", so at most 5 enemies.
- Proposed correction: allow `caster = ally` for the first two (Demonium with the caster's Strength); cap Gastroparesis at 0.75.
- Confidence: high.
- Verification: confirmed (2026-12-28): the three quotes are on the pages.

### AUD-FB-27 Presets for external statuses (T-43)
- Severity: minor
- Kind: gap
- Spec location: `00` §6.1 T-06, T-43
- Spec says: the user types stack counts per status.
- Evidence: Arcane Truculence: "applies max Viral Status stacks" when gaining 3,000 Overguard (`RD`; page: "10 stacks of Viral damage"); Nourish: 10 Viral stacks per explosion, 1 when subsumed (`W:Nourish`); Piercing Roar: 5 Puncture stacks, "a flat +25%" crit chance (`W:Piercing_Roar`); Banshee passive: 5 Puncture (already in `04`); Neote (Narin): maximum Cold and Puncture (`W:Neote`); Fangs of Raksh (Voruna): 5 random statuses, 10 stacks each (`W:Fangs_of_Raksh` misc); Damage Decoy (Loki): 5 random statuses (`MD`).
- Proposed correction: a preset list that fills T-43 from the selected frame, augment or arcane. The values depend on recasting inside the status duration, so keep them editable.
- Confidence: high for the counts.
- Verification: confirmed (2026-12-28): counts read on the pages; Damage Decoy's text gives no stack count.

### AUD-FB-28 Small corrections that close open questions
- Severity: minor
- Kind: ambiguity
- Spec location: as listed
- Spec says / Evidence / Proposed correction:
  - Absorb (`04` line 1446, OQ-415, "unit UNVERIFIED"): `W:Absorb` gives the example 130 % Strength and 20,000 absorbed damage, `sqrt(0.025% × 130% × 20,000) = 2.55` = +255 %. The result is a fraction, capped at 4.00, reached at 64,000 absorbed damage at Str 1.
  - Biting Frost (`04` line 1641, "condition … UNVERIFIED"): `W:Biting_Frost`: "enemies frozen by 10 Cold status effects"; additive with Point Strike and Vital Sense; all weapon types; not Str-scaled; no effect on overguarded or status-capped enemies. Use the class (a) trigger `target_frozen`.
  - Lethal Levitation (`04` line 1623): applies to "all equipped weapons (Primary, Secondary, Melee, Amp) as well as Archguns and Exalted Weapons" (`W:Focus/Naramon`), unlike Void Strike ("Does not work on Archguns").
  - Provoked (`04` line 1644): works only in bleedout (`MD`: "Damage during Bleedout"), where "You can only use your secondary weapon". Default it to off and secondary only.
  - Seek (`02` line 616, "+0.75"): the value is `[Str]`-scaled and needs a scanned enemy (`W:Seek`). Write `+0.75 × Str`.
  - Magnetize (`04` line 1516): the page puts the Strength icon before "1.25x / 1.5x / 1.75x / 2x Damage Vulnerability" and gives no example, so `2·Str` and `1 + Str` both remain possible (at Str 2: ×4 or ×3). OQ-417 stays open for this row.
- Confidence: high, except Magnetize.
- Verification: confirmed (2026-12-28): all six items read; Absorb recomputed (2.55; cap at 64,000). Magnetize stays open.

### AUD-FB-29 Splinter Storm as a weapon vulnerability rests on conflicting pages
- Severity: minor
- Kind: contradiction
- Spec location: `04` §5.7 (line 1521 and the paragraph below the table)
- Spec says: applied to weapon damage (Decision, UNVERIFIED).
- Evidence: `W:Splinter_Storm`: "Damage vulnerability affects Splinter Storm's damage per second". `W:Damage_Vulnerability` lists it as a general source, and the U37 patch line names it with general ones. The spec already records this; nothing new was found.
- Proposed correction: keep the decision, but expose it as a switch (§5) and test it (§6, T4).
- Confidence: low.
- Verification: confirmed (2026-12-28): both page statements exist and conflict; the decision stays UNVERIFIED (T4).

### AUD-FB-30 Zid-An Haras and Zid-An Uskos have no catalogue row (added by verifier)
- Severity: minor
- Kind: gap
- Spec location: `04` §5 (none); `09` line 885 and OQ-925 (Uskos only)
- Spec says: `09` proposes that `04` catalogue Zid-An Uskos; `04` has no row. Zid-An Haras occurs nowhere.
- Evidence: `RD` description of Zid-An Haras: "48% Warframe Ammo Efficiency for 30s after executing Tauron Strike"; `W:Zid-An_Haras` §Notes: "Both Ammo Efficiency bonuses are additive to other sources of Ammo Efficiency". `W:Zid-An_Uskos`: 2.4 % Heat per operator or Tauron Strike kill, 105 kills to the cap of 250 %, "does NOT combine with other elements on secondary weapons", exalted secondaries included since 41.0.3.
- Proposed correction: add both rows, class (u): Haras ammo efficiency +0.48 for 30 s (cap 0.75 per `06` EC-06-29; with Void Fuel +0.40 the sum 0.88 exceeds it); Uskos E[HEA] up to +2.50, non-combining, secondaries. The other two records are irrelevant here: Osbok is amp damage and overguard strip, Sek-Eel is invisibility.
- Confidence: high.
- Verification: added by the verifier (2026-12-28) from the sources named above.

## 3. Per-weapon and per-attack exceptions

| Weapon / attack | Behaviour | Source | Detection from data | In the spec today? | Verified 2026-12-28 |
|---|---|---|---|---|---|
| Melee strikes with Blood Gambit | copies at `FollowThrough^i` | `W:Blood_Gambit` | `Slot = "Melee"`, field `FollowThrough` | no; `07` line 77 says the opposite | confirmed (see FB-06 for slams) |
| Glaive throws, Exodia Contagion with Blood Gambit | no multishot | idem | class Glaive and `ShotType` Projectile; arcane name | no | confirmed |
| Corecracker | Blood Gambit doubled (+1.50 × Str, cap 4.00); damage multiplier 1.25 × Str "additive with damage bonuses like Hornet Strike" | `W:Blood_Gambit`, `W:Corecracker` | `Name = "Corecracker"` | no; belongs in `01` Table 4.3-A, model 2, with Neutralizer and Lizzie | confirmed |
| Corecracker alt-fire direct hit | "Galvanized Shot is multiplicative to base damage sources on direct hits in alt fire" | `W:Corecracker` bugs | attack name "Alt-Fire" | no | confirmed |
| Airburst Rounds on exalted secondaries | applies to Balefire Charger, Noctua, Glory, Corecracker; not to Regulators, Dex Pixia | `W:Airburst_Rounds` | name list | no | confirmed |
| Spearguns with Tharros Lethality | +2.00 × Str instead of +1.00 × Str | `W:Tharros_Lethality` | `Class = "Speargun"` (7 records) | no | confirmed |
| Spearguns with Styanax's passive | ×2 | `04` §5.6 | `Class = "Speargun"`: the data also has Scourge and Scourge Prime, which the spec's list omits | partly: the page says "doubled on Speargun primary Weapons, such as" Afentis, Ferrox and Javlok, so the names are examples and the class predicate, Scourge included, is the right rule | corrected |
| Archguns | not "primary" for Teeming Virulence; excluded from Void Strike, Resupply, Silken Stride, Demonium; included in Lethal Levitation, Xata's Whisper, Toxic Lash | pages cited above | `Slot` starts with `Archgun` | partly | confirmed |
| Battery weapons | no Resupply | `W:Resupply` | battery flag of `06` | yes, `04` §6.1 | confirmed |
| Neutralizer | counts as a sniper rifle for Resupply | `W:Resupply` | name | no | confirmed |
| Incarnon forms | no Resupply, Silken Stride, Demonium extra hit; Demonium fire rate still applies | `W:Extra_Hit`, `W:Uriel/Abilities/Passive` | Incarnon form flag | fire-rate part no | confirmed |
| Dual Coda Torxica | own ×1.5, twice on DoT | FB-11 | name | wrong stage | confirmed |
| Garuda Talons | take the six elemental augments | FB-24 | `Class = "Claws"`, name | by implication | confirmed |
| Heavy blades and hammers | Magus Aggress; not Ghoulsaw, not heavy scythes | `W:Magus_Aggress` | `Class` Heavy Blade (18) or Hammer (16) | no | confirmed; Ghoulsaw is `Class = "Assault Saw"` and heavy scythes `Heavy Scythe`, so the predicate already excludes them |

## 4. Detection patterns

Counts are from the wiki modules (690 weapon records over 7 files, 36 of them `Class = "Exalted Weapon"`). The verifier recounted the 36 exalted weapons, 7 spearguns, 18 heavy blades and 16 hammers, not the 690.

| # | Predicate → behaviour | Covers | Wrong or silent for | Verified 2026-12-28 |
|---|---|---|---|---|
| P1 | mod `UpgradeTypes` has `AVATAR_ABILITY_STRENGTH`, `Type` is `Warframe`, `Tome` or the current frame, not `Conclave = true` → additive Strength source | 18 records before the filters, 14 after them | Energy Conversion, Growing Power, Power Donation, Warrior's Rest and augments (no such tag); Archon Intensify's conditional half; Vome Invocation's stack count; Precision Intensify needs the 4th-ability rule | corrected: `Conclave` and `Tome` handling added |
| P2 | aura `UpgradeTypes` has a `WEAPON_…` tag other than `WEAPON_AMMO_RETRIEVED` (the four ammo auras) → weapon-side aura | Dead Eye, Elemental Focus, Pistol Amp, Rifle Amp, Steel Charge, Ready Steel, Swift Momentum | Shotgun Amp, Holster Amp, Worthy Comradery, Empowered Blades, Mecha Empowered have no such tag | corrected: ammo auras excluded |
| P3 | `IsAbilityAugment = true` → read by hand | 227 augments; none has `UpgradeTypes` | cannot be classified by a field; the description text finds candidates only | confirmed (227, none tagged) |
| P4 | ability stats `Modifier = "AVATAR_ABILITY_STRENGTH"` → the value is Str-scaled | `Module:Ability/data/stats` | the module is stale: it still has Eclipse Helminth value 150 and cap 95 (see `wiki-warframe-side-buffs.md` §13); use it for the flag, never for the value | confirmed (Eclipse Helminth value 150) |
| P5 | `AD` `Subsumable = true` → offer in the Helminth slot | 81 matching lines in the file, archived entries included | reduced values exist for only 7 stat rows (`HelminthValues`); take them from `W:Helminth` | confirmed (81; 7) |
| P6 | `Class = "Exalted Weapon"` → excluded from the six elemental augments; included in Invigorations, Arcane Thermodynamic, Crimson and Violet shards, Smoke Shadow, Lethal Levitation, Furious Javelin | 36 records | per-buff exceptions: Airburst Rounds (§3); Magus Aggress excludes them | confirmed on the pages for each named buff; for Furious Javelin the page names only Exalted Blade; note that archon shards say "of the appropriate class" |
| P7 | an equipped augment's `Type` is a frame name, or a native ability buff is selected → frame identity | all 227 augments | subsumed abilities can carry their augment on another frame, so it is a suggestion. The inspiration does this check in `frameModsFit`, JS(v5.07) L9834-9851 | confirmed (JS(v5.07) L9834-9851) |

Precedence: a named exception (§3) beats a class rule (P6), which beats the universal-weapon default of `04` §3.2. A description that names a weapon class ("Primary Weapon", "Melee Damage") limits the buff to that class; "weapon damage" without a class is universal (`W:Universal_Weapon_Bonuses`).

Verification of the precedence rule (2026-12-28): it is a proposal of this file, not a sourced rule; the exceptions in §3 are consistent with it.

## 5. Toggle candidates

These are proposals; the verifier checked the findings behind them, not the defaults themselves.

**Can be derived from the build (no typing):** Strength from mods, arcanes, shards, Invigoration (P1, FB-02, FB-03); native or subsumed value of each ability buff from the frame identity (FB-18); shard, aura and arcane values; the Host rule; Saryn's, Ash's, Zephyr's and similar passives from the frame identity; Garuda Talons and exalted scope.

**Must be typed or accepted as a default:** enemy and stack counts, uptimes, Vex Armor charge, Absorb damage, Amp sound level, metres teleported, shield value, an ally's Strength, whether a next-cast Strength source was used.

| # | Toggle | Scope | Default | How to set the default automatically |
|---|---|---|---|---|
| TC-1 | Value mode `auto / manual` for T-13…T-17 and Resupply | global, per buff | auto | `listed(native / subsumed) × Str_cast`; native if the frame owns the ability |
| TC-2 | "Cast Strength" per snapshotting self-cast buff (FB-14) and exalted weapon, with switches for next-cast sources and for conditional sources active at the cast | per buff | derived Strength without next-cast sources | sum of the build's sources; Precision Intensify if `Key = 4` |
| TC-3 | Invigoration: offense and utility choice | global | none | cannot be derived (random weekly offer) |
| TC-4 | Blood Gambit multishot, with melee copies on or off | global; melee part per attack | off; on when Brysko is the frame | `min(2.00, 0.75·Str)` (Corecracker `min(4.00, 1.50·Str)`) |
| TC-5 | Magazine-element slot: none / Silken Stride / Resupply / Demonium / Reconifex (perhaps Sangodae) | global, primaries and secondaries | none | the frame's own ability if it has one |
| TC-6 | Extra hit sees its parent's procs | global, advanced | on for Sangodae; test T1 decides the rest | per-source flag |
| TC-7 | Toxic Lash: target has Spores | global | off (Saryn's rotation decides) | suggest on when the frame is Saryn and Spores is not replaced |
| TC-8 | Split of T-18: Covenant / Wrathful Advance (melee only) / custom with scope | global, custom part per weapon class | off | from the frame identity or subsumed ability |
| TC-9 | Vulnerability applies to overguard; applies to DoT | per debuff, advanced | §5.7 mask; Beguiling Lantern: no DoT, no overguard | from the debuff record |
| TC-10 | Splinter Storm raises weapon damage | per debuff | on (current decision) | – |
| TC-11 | Takedown echo on the target | global | off | `min(1, 0.50·Str)` when Brysko is the frame |
| TC-12 | External status presets for T-43 | global | none | from equipped Arcane Truculence, Piercing Roar, Nourish, frame |
| TC-13 | Stack or count inputs: thralls, Airburst hits, Undying Rampage kills, Furious Javelin hits, orb stacks (Thermodynamic), Blazing Glory kills | per buff | maximum where a cap exists, otherwise 1 | caps in FB-04 |

T-14 to T-16 being self-only (T-37) is confirmed. The missing cases in existing toggles are: T-13…T-17 (native value), T-16 (Spores), T-18 (melee gate), T-20/T-33 (Strength mods, cast time, 4th ability), T-43 (presets).

## 6. Open questions for in-game testing

- **T1 (FB-08).** Any extra hit, clean unarmored target in the Simulacrum, a weapon with a forced or >100 % Viral status and one pellet. Record the first hit and the first extra hit. With parent health damage H (no Viral) and fraction p: first extra hit = `p·H` if it is evaluated before the parent's procs, `2·p·H` if after. Repeat for Toxic Lash (0.30: 30 vs 60 per 100), Xata's Whisper (26 vs 52) and Sangodae (50 vs 100). Damage type modifiers of the extra hit's type must be neutral on the target.
- **T2 (FB-06).** Brysko at 267 % Strength (cap +200 %), a melee weapon with `FollowThrough` 0.6, one target, no crits. Expected instances: 100, 60, 36 if geometric; 100, 60, 60 if each copy uses f once; 100, 60 if at most one copy exists. Repeat with a slam.
- **T3 (FB-28).** Magnetize on one target at 200 % Strength: ×4.0 if Strength multiplies the factor, ×3.0 if it multiplies the bonus.
- **T4 (FB-29).** Gara, Splinter Storm on an enemy at Str 1, one shot before and after: ×1.35 if it raises weapon damage, ×1.00 if not.
- **T5 (FB-12, FB-13).** Overguarded Eximus, one shot on the overguard with and without Beguiling Lantern (×2 or ×1), Paralysis with a melee hit (×1.5 or ×1), Sea Snares (×2 or ×1), Webbed Embrace and Demonium (×1.5 or ×1).
- **T6 (FB-17).** Takedown on one armored enemy at Str 1: compare the pulse with 50 % of the displayed damage and with 50 % of the damage before armor.
- **T7 (FB-07).** Pick up a Sangodae rune while Resupply Heat is active: do both extra hits appear?
- **T8 (FB-04).** Zid-An Asheir on a weapon with 10 % status chance at +300 %: 40 % if relative, 310 % if absolute. Blazing Glory with a Cold-modded melee weapon: Blast or separate Heat.
- **T9.** Grave Spirit vs Doomed (OQ-440): the page lists both values (50 % and 100 %) and does not say whether they add. Still open.
- **T10.** Two Elemental Focus auras in a squad: +12 % or +24 %.

Pages that do not exist or were not found, so nothing could be checked: passives of Ash (`W:Ash/Abilities` is cited in the spec), Sirius and Orion as separate pages (their joint page was read), Voidrig, Bonewidow and the Archwings.

## 7. Checked and found correct

The verifier did not re-check this list.

- Roar: +0.50 × Str, subsumed +0.30 × Str, faction bucket, additive with bane mods; strongest overwrites (`W:Roar`, `W:Helminth`).
- Eclipse: +2.00 × Str, subsumed +0.30 × Str; separate multiplier; not applied to additive CO (`W:Eclipse`).
- Xata's Whisper 0.26 × Str, faction and body part twice; Toxic Lash 0.30 × Str, melee ×2, faction three times on the DoT; Resupply, Silken Stride, Demonium, Gastroparesis, Sangodae fractions and scope columns (`W:Extra_Hit` table).
- Nourish +0.75 / +0.45 × Str, additive with elemental and IPS mods.
- Vex Armor +2.75 × Str, Elemental Ward +0.35 × Str, Amp up to +2.00 × Str, Forte +0.30 × Str, Shooting Gallery +0.25 × Str, Deathbringer +1.00 × Str, Metamorphosis +0.25 × Str (not melee), Rift Torrent +0.30 × Str: all additive base damage.
- Parasitic Link: damage and Strength both ×(1 + 0.25·Str); not applied to additive CO. Vauban's passive ×1.25, second factor on DoT while incapacitated. Overdriver ×(1 + 0.25·Str).
- Garuda's passive: 0.05 per kill, max 1.00, decay 1 % per 2 s after 5 s, separate multiplier.
- Wrathful Advance 2.00 / 1.00 × Str; Covenant 0.05 + 0.015 per 100 damage, ×4 on weak points, caps 0.50 / 2.00; Prismatic Gem, Warcry 0.50 / 0.30, Haste Mote 0.30 / 0.20, Redline fire-rate and attack-speed ranges (its reload range was not compared).
- The six elemental augments: +1.00 × Str (Thermal Transfer +0.75), non-combining, not on exalted weapons.
- Smoke Shadow, Champion's Blessing, Shadow Haze, Ballistic Bullseye, Merulina Guardian, Enraged, Primal Rage, Valence Formation, Conductive Sphere, Empowered Quiver, Tek Collateral: values match the pages' tables.
- Zephyr, Nyx, Yareli, Styanax, Mesa, Dante, Cyte-09, Excalibur and Banshee passives.
- Warframe arcanes in `04` §5.5: all values that also appear in `Module:Arcane/data` match (Avenger, Fury, Strike, Blade Charger, Primary Charger, Rage, Rise, Awakening, Precision, Arachne, Acceleration, Velocity, Tempo, Momentum, Pistoleer, Hot Shot, Crepuscular, Molt Augmented, Molt Vigor, Bellicose, Demulcent, Contagion).
- Auras in §5.8 (except the missing Elemental Focus) and the archon shard table of §5.9, including E-4.12: `2 × (0.45 + 0.15 × 5) = 2.40` and 6.00 for five Tauforged.
- Vulnerabilities: Molecular Prime 1.00, Blazing Chakram 1.00 × Str, Rage 0.50 × Str, Razorwing 1.00, Mass Vitrify 0.50 × Str, Reap and Death's Harvest 0.50 × Str, The Vast Untime 0.50 (Void), Sentient Wrath 0.35 × Str, Webbed Embrace 0.50 × Str, Sea Snares 1.00 × Str, Firing Line 1.5, Hakchum 1.50 × Str (Cold), Petrify 0.50, Containment Wall 0.25.
- The strip values that `W:Armor` §Removing Enemy Armor lists agree with §5.7, apart from the omissions in FB-22.
- Charm is a floor at 200 % ("sets minimum Critical Chance on weapons to 200%"); Cat's Eye +0.60 absolute; Tenacious Bond +1.2 final at companion crit chance ≥ 50 %.
- Mecha Empowered: ×2.5, twice on DoT ("6.25 times damage").
- Void Strike: +0.10 per 1 % energy, additive base damage, not on archguns.
- Volt's passive (Static Discharge, up to +1000 flat Electricity) is excluded on purpose in `00` §1.3. The page confirms that it ignores base-damage and elemental mods, which is why no existing stage fits.

## 8. Refuted during verification

No finding was refuted as a whole. These parts were removed or replaced:

- **Final Act as a Strength source (FB-02, P1).** It is a Conclave-only mod (`MD` `Conclave = true`; `W:Final_Act`: "a Conclave exclusive Warframe mod").
- **"Strength-scaled buffs keep the Strength they were cast with" as a rule for every buff (FB-14).** `W:Snapshotting` §Behavior: "weapon buffs like Wrathful Advance or Shock Trooper are dynamically updated".
- **"Among the others the latest applied wins" for Reconifex Active Reload (FB-07).** The pages state this only for Resupply and Demonium.
- **Styanax's passive on Scourge as UNVERIFIED (§3).** The page's rule is the speargun class; its weapon names are examples.
